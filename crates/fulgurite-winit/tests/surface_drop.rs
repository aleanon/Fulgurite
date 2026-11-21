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
//!
//! **And the raster follows the frame's damage, the copy the buffer's
//! age** — M92/T92.66 (R-g-desk-1, R-g-mob-6). The same chain with one to
//! three buffers, and one whose buffers are always age 0 (softbuffer's on
//! Android and macOS): every presented buffer is byte-equal to a full
//! render of the frame, and what the renderer draws for a caret is the
//! caret's region at every age.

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
    field: TextInput<String>,
}

#[derive(DeriveApp)]
struct App {
    #[tree]
    ui: Ui,
    #[bind(ui.value, "clicked {} times")]
    count: i64,
}

const W: u32 = 200;
const H: u32 = 140;
const PAGE: Color = Color(255, 255, 255, 255);

/// Buffers in memory, cycled; each reports how many presents ago it
/// was last presented (0 for never), as softbuffer's do. `fail` names a
/// call to refuse once. `amnesic` reports age 0 for every buffer, as
/// softbuffer's Android and CoreGraphics back ends do.
struct Chain {
    bufs: Vec<Vec<u32>>,
    ages: Vec<u8>,
    next: usize,
    fail: Option<&'static str>,
    presented: Vec<u32>,
    amnesic: bool,
}

impl Chain {
    fn new(n: usize) -> Chain {
        Chain { bufs: vec![Vec::new(); n], ages: vec![0; n], next: 0, fail: None, presented: Vec::new(), amnesic: false }
    }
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
        if self.chain.amnesic {
            0
        } else {
            self.chain.ages[self.i]
        }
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
        self.chain.next = (self.i + 1) % self.chain.bufs.len();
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
/// after it is copied whole into a buffer that reports itself two presents
/// old, and holds the whole frame. Copied, not drawn, since M92/T92.66:
/// the renderer's own pixels are current, and only the buffer is unknown.
#[test]
fn a_failed_surface_call_drops_one_frame_and_the_next_is_whole() {
    for call in ["buffer", "present"] {
        let mut s = session();
        let mut canvas = Canvas::new(W, H);
        let mut surface = Surface::over(Chain::new(2));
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
             {} px copied (want {full}, the whole surface; {} px rastered), its buffer the whole frame: {same}",
            failed.dropped, next.dropped, next.copied_px, next.damaged_px
        );
        assert!(failed.dropped, "a failed `{call}` was not reported as a dropped frame");
        assert!(!next.dropped, "the frame after a dropped `{call}` was dropped too");
        assert!(age > 0, "setup: the next buffer reports age 0, so a whole frame proves nothing");
        assert_eq!(next.copied_px, full, "after a dropped `{call}` the next frame was not copied whole");
        assert!(same, "after a dropped `{call}` the presented buffer does not hold the whole frame");
    }
}

/// **The accept direction**: with nothing failing, a click's frame is
/// presented and damages only part of the surface.
#[test]
fn with_nothing_failing_a_frame_is_presented_in_part() {
    let mut s = session();
    let mut canvas = Canvas::new(W, H);
    let mut surface = Surface::over(Chain::new(2));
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

/// A whole render of the session's current list into a canvas of its own:
/// what every presented buffer must hold, byte for byte.
fn full_render(s: &Local<App, Crashing>) -> Vec<u32> {
    let mut c = Canvas::new(W, H);
    fulgurite::Renderer::render_scene(
        &mut c,
        fulgurite::Scene {
            list: &s.host.list,
            width: W,
            height: H,
            damage: fulgurite::retain::Damage::All,
            page: Some(PAGE),
            images: None,
            text: None,
        },
    );
    whole(&mut c)
}

/// Focus the field, so its caret is shown.
fn focus_field(s: &mut Local<App, Crashing>) {
    let f = s.host.states[s.host.states.len() - 1];
    let (x, y) = (f.pos.x + f.size.w / 2.0, f.pos.y + f.size.h / 2.0);
    s.post(Event::PointerDown { x, y, button: fulgurite::PointerButton::Left, clicks: 1 });
    s.post(Event::PointerUp { x, y, button: fulgurite::PointerButton::Left });
}

/// What one run through a chain read: per change, the pixels rastered and
/// copied, and the buffer's age.
struct Run {
    rastered: Vec<u64>,
    copied: Vec<u64>,
    ages: Vec<u8>,
}

/// Quiet frames until every buffer has been presented, then three changes (a click that rewrites the label,
/// the field focused so its caret shows, a second click), each followed
/// by a quiet frame, through a chain of `n` buffers. Every presented
/// buffer is held to a full render of the frame.
fn run(n: usize, amnesic: bool) -> Run {
    let mut s = session();
    let mut canvas = Canvas::new(W, H);
    let mut chain = Chain::new(n);
    chain.amnesic = amnesic;
    let mut surface = Surface::over(chain);
    let mut out = Run { rastered: Vec::new(), copied: Vec::new(), ages: Vec::new() };
    let label = if amnesic { "always age 0".to_string() } else { format!("{n} buffer(s)") };
    // `n` quiet frames first, so every buffer has been presented once.
    let warm = n.max(2);
    for step in 0..warm + 6 {
        match step.checked_sub(warm) {
            Some(0) | Some(4) => click(&mut s),
            Some(2) => focus_field(&mut s),
            _ => {}
        }
        s.frame(0.0, W, H);
        let chain = surface.inner();
        let age = if chain.amnesic { 0 } else { chain.ages[chain.next] };
        let f = surface.present(&mut s, &mut canvas, None, None, PAGE, Instant::now());
        assert!(!f.dropped, "setup: a frame was dropped with nothing failing");
        let stale = surface.inner().presented.iter().zip(full_render(&s)).filter(|(a, b)| **a != *b).count();
        println!(
            "{label}, step {step}: buffer age {age}, {} px rastered, {} px copied of {}, {stale} px unlike the frame (want 0)",
            f.damaged_px,
            f.copied_px,
            W * H
        );
        assert_eq!(
            stale, 0,
            "{label}, step {step}: the buffer presented at age {age} is not the frame rendered whole (a stale buffer)"
        );
        if step >= warm && (step - warm).is_multiple_of(2) {
            out.rastered.push(f.damaged_px);
            out.copied.push(f.copied_px);
            out.ages.push(age);
        }
    }
    assert_eq!(s.host.app.count, 2, "setup: the clicks did not land");
    assert!(s.host.input.focus.is_some(), "setup: the field was not focused");
    out
}

/// **A caret at age 0 rasters the caret, not the window** — M92/T92.66
/// (R-g-desk-1), and R-g-mob-6's mechanism: softbuffer's Android and
/// CoreGraphics back ends report age 0 for every buffer. Red before
/// T92.66: the raster took its region from the buffer's age, so every
/// frame drew all 28,000 px. The copy is still whole, because the buffer
/// holds nothing known.
#[test]
fn a_caret_at_age_0_rasters_only_what_changed() {
    let full = (W * H) as u64;
    let r = run(1, true);
    let one = run(1, false);
    for k in 0..3 {
        println!(
            "change {k}: at age 0 {} px rastered (bound: {} px, the same change at age 1) and {} px copied (want {full})",
            r.rastered[k], one.rastered[k], r.copied[k]
        );
        assert!(r.rastered[k] > 0, "setup: change {k} damaged nothing");
        assert_eq!(r.rastered[k], one.rastered[k], "change {k} at age 0 rastered {} px, not its own damage's {}", r.rastered[k], one.rastered[k]);
        assert!(r.rastered[k] < full, "change {k} at age 0 rastered the whole surface");
        assert_eq!(r.copied[k], full, "change {k} at age 0 was not copied whole into a buffer that holds nothing");
    }
}

/// **The copy follows the buffer's age, and the raster does not** —
/// M92/T92.66. One, two and three buffers, so a change is copied into
/// buffers of ages 1, 2 and 3: each presented buffer is the frame
/// rendered whole (in `run`), and the pixels rastered for each change
/// are the same at every age. Before T92.66 a buffer of age 2 rastered
/// two frames' damage.
#[test]
fn every_buffer_of_a_chain_is_the_frame_and_the_raster_is_ages_free() {
    let one = run(1, false);
    for n in 2..=3usize {
        let r = run(n, false);
        for k in 0..3 {
            println!(
                "{n} buffers, change {k}: buffer age {}, {} px rastered (want {}, as at age 1), {} px copied (at age 1 {})",
                r.ages[k], r.rastered[k], one.rastered[k], r.copied[k], one.copied[k]
            );
            assert_eq!(r.ages[k] as usize, n, "setup: with {n} buffers change {k} met a buffer of age {}", r.ages[k]);
            assert_eq!(r.rastered[k], one.rastered[k], "{n} buffers: change {k} at age {} rastered {} px, not its own damage's {}", r.ages[k], r.rastered[k], one.rastered[k]);
            assert!(r.copied[k] >= one.copied[k], "{n} buffers: change {k} copied less than its own damage");
        }
    }
}

/// **What T92.66 saves, timed** — not a gate (`#[ignore]`): a 1920 x 1080
/// window whose buffers are always age 0, as on Android, and 200 frames
/// that each show or hide the field's caret (the field focused, then the
/// button pressed). Prints the median and the spread of the present call
/// (raster and copy), in microseconds. Run under the bench lock,
/// `--release`, one binary per side: `docs/results-frame-cost.md`
/// ("Raster follows the frame's damage") has the figures.
#[test]
#[ignore]
fn timing_a_caret_at_age_0_on_a_1080p_window() {
    let (w, h) = (1920u32, 1080u32);
    let mut app = App { ui: Ui::default(), count: 0 };
    app.ui.button.label = "go";
    app.ui.button.on_click = Some(|a: &mut App, _: &EventCtx| a.count += 1);
    let mut s = Local::from_host(Host::<App>::new(app, w, h), "surface-timing", PAGE, Crashing);
    let mut canvas = Canvas::new(w, h);
    let mut chain = Chain::new(1);
    chain.amnesic = true;
    let mut surface = Surface::over(chain);
    s.frame(0.0, w, h);
    surface.present(&mut s, &mut canvas, None, None, PAGE, Instant::now());
    let mut us = Vec::new();
    let mut rastered = 0;
    for k in 0..200u32 {
        if k.is_multiple_of(2) { focus_field(&mut s) } else { click(&mut s) }
        s.frame(0.0, w, h);
        let t = Instant::now();
        let f = surface.present(&mut s, &mut canvas, None, None, PAGE, Instant::now());
        us.push(t.elapsed().as_secs_f64() * 1e6);
        rastered += f.damaged_px;
    }
    us.sort_by(f64::total_cmp);
    println!(
        "timing: present at age 0, 1920x1080, caret shown or hidden: median {:.1} us (min {:.1}, max {:.1}), {} px rastered a frame",
        us[us.len() / 2],
        us[0],
        us[us.len() - 1],
        rastered / 200
    );
}
