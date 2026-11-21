//! **A surface that fails drops a frame; it does not end the process** —
//! M92/T92.54 (R-g-desk-9, R-g-robust-3, R-g-mob-12).
//!
//! The software present path `expect`ed every softbuffer call, so a
//! surface the platform took away for a moment -- a suspended Android
//! activity while events still arrive, a display server going -- was a
//! panic, where the GPU backend dropped the frame. Here the window's own
//! present path ([`Surface::present`], the function `Software::present`
//! calls) runs over a second [`PresentSurface`]: a swap chain in memory,
//! two buffers with their ages, that fails when told to. The quantity
//! printed beside each bound is what the frame reports and what the
//! presented buffer holds.

use std::time::Instant;

use fulgurite::event::EventCtx;
use fulgurite::prelude::*;
use fulgurite::{Color, Event};
use fulgurite_shell::backend::Raster;
use fulgurite_shell::session::{Crashing, Local, Session};
use fulgurite_shell::software::Canvas;
use fulgurite_shell::Host;
use fulgurite_widgets::prelude::*;
use fulgurite_winit::surface::{PresentBuffer, PresentSurface, Surface, SurfaceError};

#[derive(StaticTree, Default)]
#[widget(column, spacing = 8.0)]
struct Ui {
    value: Label<String>,
    button: Button<App>,
}

#[derive(DeriveApp)]
struct App {
    #[tree]
    ui: Ui,
    #[bind(ui.value, "clicked {} times")]
    count: i64,
}

const W: u32 = 200;
const H: u32 = 100;
const PAGE: Color = Color(255, 255, 255, 255);

/// Two buffers in memory, cycled; each reports how many presents ago it
/// was last presented (0 for never), as softbuffer's do. `fail` names a
/// call to refuse once.
struct Chain {
    bufs: [Vec<u32>; 2],
    ages: [u8; 2],
    next: usize,
    fail: Option<&'static str>,
    presented: Vec<u32>,
}

struct Buf<'a> {
    chain: &'a mut Chain,
    i: usize,
}

impl std::ops::Deref for Buf<'_> {
    type Target = [u32];
    fn deref(&self) -> &[u32] {
        &self.chain.bufs[self.i]
    }
}

impl std::ops::DerefMut for Buf<'_> {
    fn deref_mut(&mut self) -> &mut [u32] {
        &mut self.chain.bufs[self.i]
    }
}

impl PresentBuffer for Buf<'_> {
    fn age(&self) -> u8 {
        self.chain.ages[self.i]
    }
    fn present(self) -> Result<(), SurfaceError> {
        if self.chain.fail == Some("present") {
            self.chain.fail = None;
            return Err(SurfaceError { call: "present", reason: "the surface was lost".into() });
        }
        for (k, a) in self.chain.ages.iter_mut().enumerate() {
            *a = if k == self.i { 1 } else if *a == 0 { 0 } else { a.saturating_add(1) };
        }
        self.chain.presented = self.chain.bufs[self.i].clone();
        self.chain.next = 1 - self.i;
        Ok(())
    }
}

impl PresentSurface for Chain {
    type Buffer<'a> = Buf<'a>;
    fn resize(&mut self, w: std::num::NonZeroU32, h: std::num::NonZeroU32) -> Result<(), SurfaceError> {
        let n = (w.get() * h.get()) as usize;
        for b in &mut self.bufs {
            b.resize(n, 0);
        }
        Ok(())
    }
    fn buffer_mut(&mut self) -> Result<Buf<'_>, SurfaceError> {
        if self.fail == Some("buffer") {
            self.fail = None;
            return Err(SurfaceError { call: "buffer", reason: "no buffer could be acquired".into() });
        }
        let i = self.next;
        Ok(Buf { chain: self, i })
    }
}

fn session() -> Local<App, Crashing> {
    let mut app = App { ui: Ui::default(), count: 0 };
    app.ui.button.label = "go";
    app.ui.button.on_click = Some(|a: &mut App, _: &EventCtx| a.count += 1);
    let host: Host<App> = Host::new(app, W, H);
    Local::from_host(host, "surface-drop", PAGE, Crashing)
}

/// A click on the button, so the next frame's damage is the label's.
fn click(s: &mut Local<App, Crashing>) {
    let b = s.host.states[2];
    let (x, y) = (b.pos.x + b.size.w / 2.0, b.pos.y + b.size.h / 2.0);
    s.post(Event::PointerDown { x, y, button: fulgurite::PointerButton::Left, clicks: 1 });
    s.post(Event::PointerUp { x, y, button: fulgurite::PointerButton::Left });
}

/// The canvas's pixels as 0RGB, which is what a whole present must hold.
fn whole(canvas: &mut Canvas) -> Vec<u32> {
    let (_, _, px) = canvas.rgba();
    px.chunks(4).map(|p| (p[0] as u32) << 16 | (p[1] as u32) << 8 | p[2] as u32).collect()
}

/// One failing call of each kind: the frame is dropped, and the frame
/// after it is drawn whole into a buffer that reports itself two presents
/// old, and holds the whole frame.
#[test]
fn a_failed_surface_call_drops_one_frame_and_the_next_is_whole() {
    for call in ["buffer", "present"] {
        let mut s = session();
        let mut canvas = Canvas::new(W, H);
        let mut surface = Surface::over(Chain {
            bufs: [Vec::new(), Vec::new()],
            ages: [0, 0],
            next: 0,
            fail: None,
            presented: Vec::new(),
        });
        // Two frames, so both buffers have been presented and report ages.
        for _ in 0..2 {
            s.frame(0.0, W, H);
            let f = surface.present(&mut s, &mut canvas, None, None, PAGE, Instant::now());
            assert!(!f.dropped, "setup: a frame was dropped with nothing failing");
        }
        // A click, then a frame whose `call` fails.
        click(&mut s);
        s.frame(0.0, W, H);
        assert_eq!(s.host.app.count, 1, "setup: the click did not land");
        surface.inner().fail = Some(call);
        let failed = surface.present(&mut s, &mut canvas, None, None, PAGE, Instant::now());
        // The next frame: nothing new has changed, and its buffer is old.
        s.frame(0.0, W, H);
        let chain = surface.inner();
        let age = chain.ages[chain.next];
        let next = surface.present(&mut s, &mut canvas, None, None, PAGE, Instant::now());
        let full = (W * H) as u64;
        let same = surface.inner().presented == whole(&mut canvas);
        println!(
            "{call} failed: dropped {} (want true); the next frame into a buffer of age {age}: dropped {} (want false), \
             {} px damaged (want {full}, the whole surface), its buffer the whole frame: {same}",
            failed.dropped, next.dropped, next.damaged_px
        );
        assert!(failed.dropped, "a failed `{call}` was not reported as a dropped frame");
        assert!(!next.dropped, "the frame after a dropped `{call}` was dropped too");
        assert!(age > 0, "setup: the next buffer reports age 0, so a whole frame proves nothing");
        assert_eq!(next.damaged_px, full, "after a dropped `{call}` the next frame was not drawn whole");
        assert!(same, "after a dropped `{call}` the presented buffer does not hold the whole frame");
    }
}

/// **The accept direction**: with nothing failing, a click's frame is
/// presented and damages only part of the surface.
#[test]
fn with_nothing_failing_a_frame_is_presented_in_part() {
    let mut s = session();
    let mut canvas = Canvas::new(W, H);
    let mut surface =
        Surface::over(Chain { bufs: [Vec::new(), Vec::new()], ages: [0, 0], next: 0, fail: None, presented: Vec::new() });
    for _ in 0..2 {
        s.frame(0.0, W, H);
        surface.present(&mut s, &mut canvas, None, None, PAGE, Instant::now());
    }
    click(&mut s);
    s.frame(0.0, W, H);
    let f = surface.present(&mut s, &mut canvas, None, None, PAGE, Instant::now());
    println!("a click's frame: dropped {}, {} px damaged of {}", f.dropped, f.damaged_px, W * H);
    assert!(!f.dropped);
    assert!(f.damaged_px > 0 && f.damaged_px < (W * H) as u64, "a click's frame damaged {} px", f.damaged_px);
    assert_eq!(surface.inner().presented, whole(&mut canvas), "a partial present left the buffer unlike the frame");
}
