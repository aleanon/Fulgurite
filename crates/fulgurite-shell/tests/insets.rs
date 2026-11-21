//! **Insets: the root is laid out where the platform does not cover the
//! surface** — M92/T92.53 (R-g-mob-5).
//!
//! A phone's surface runs under its status bar, its cutout and its soft
//! keyboard. `Session::set_insets` says how much of each edge is covered,
//! in physical pixels, and the root is laid out in the rest and placed at
//! its top-left corner — so every position read afterwards (a pointer's
//! hit, a caret, the agent's bounds, a popup's clamp) already includes the
//! offset, and the page colour is all that is drawn under the insets.
//!
//! At insets (0, 48, 0, 96) on a 400 × 600 surface. Each quantity is
//! printed beside its bound. Injection (recorded in the commit): the root
//! placed at the origin while its limits are reduced, which is the shape
//! a fix that forgot `place` would have; the click and the inset pixel go
//! red.

use fulgurite::event::EventCtx;
use fulgurite::prelude::*;
use fulgurite::{Color, Event, Key};
use fulgurite_shell::session::{Crashing, FrameSource, Local, Offscreen, Screen, Session};
use fulgurite_shell::Host;
use fulgurite_widgets::prelude::*;
use fulgurite_widgets::{Anchor, Popup};
use serde_json::Value;

#[derive(StaticTree, Default)]
#[widget(column, spacing = 8.0)]
struct Ui {
    #[widget_id("first")]
    first: Button<App>,
    #[widget_id("field")]
    field: TextInput,
    #[widget_id("top")]
    top: Popup<Label>,
    #[widget_id("low")]
    low: Popup<Label>,
}

#[derive(DeriveApp, Default)]
struct App {
    #[tree]
    ui: Ui,
    clicks: u32,
}

const W: u32 = 400;
const H: u32 = 600;
const INSETS: [u32; 4] = [0, 48, 0, 96];
const PAGE: Color = Color(255, 255, 255, 255);

struct Blind;

impl Screen for Blind {
    fn present(&mut self, _src: &mut dyn FrameSource, _page: Color) -> fulgurite_shell::session::FrameTimes {
        Default::default()
    }
    fn frame_rgba(&mut self) -> Option<(u32, u32, &[u8])> {
        None
    }
    fn fetch_rgba(&mut self) -> Option<(u32, u32, Vec<u8>)> {
        None
    }
}

fn ask(s: &mut Local<App, Crashing>, method: &str, params: &str) -> Value {
    let req = format!(r#"{{"jsonrpc":"2.0","id":1,"method":"{method}","params":{params}}}"#);
    let r: Value = serde_json::from_str(&s.agent(&req, &mut Blind)).expect("the reply is JSON");
    assert!(r.get("error").is_none(), "{method} failed: {r}");
    r["result"].clone()
}

fn session(insets: [u32; 4]) -> Local<App, Crashing> {
    let mut app = App::default();
    app.ui.first.label = "first";
    app.ui.first.on_click = Some(|a: &mut App, _: &EventCtx| a.clicks += 1);
    app.ui.top.content.set("pinned to the window's top");
    app.ui.top.anchor = Anchor::At { x: 200, y: 0 };
    app.ui.low.content.set("pinned to the window's bottom");
    app.ui.low.anchor = Anchor::At { x: 200, y: H as i32 };
    let host: Host<App> = Host::new(app, W, H);
    let mut s = Local::from_host(host, "insets", PAGE, Crashing);
    fulgurite_shell::fonts::lend(&mut s);
    s.set_insets(insets);
    s.frame(0.0, W, H);
    s.agent_frame_done(Default::default());
    s
}

fn bounds(s: &mut Local<App, Crashing>, sel: &str) -> [f32; 4] {
    let b = ask(s, "ui.resolve", &format!(r##"{{"selector":"{sel}"}}"##))["bounds"].clone();
    let v: Vec<f32> = b.as_array().expect("bounds").iter().map(|x| x.as_f64().unwrap() as f32).collect();
    [v[0], v[1], v[2], v[3]]
}

#[test]
fn the_root_is_laid_out_inside_the_insets_and_everything_moves_with_it() {
    let [l, t, r, b] = INSETS.map(|v| v as f32);
    let mut s = session(INSETS);

    // 1. The root's rect: at (left, top), under limits of the rest.
    let root = s.host.states[0];
    let c = root.constraints;
    println!(
        "root at ({}, {}), size {} x {}, limits {} x {} (want at ({l}, {t}), limits {} x {})",
        root.pos.x, root.pos.y, root.size.w, root.size.h, c.max_w, c.max_h, W as f32 - l - r, H as f32 - t - b
    );
    assert_eq!((root.pos.x, root.pos.y), (l, t), "the root is not placed at the top-left inset");
    assert_eq!((c.max_w, c.max_h), (W as f32 - l - r, H as f32 - t - b), "the root's limits are not the surface less its insets");

    // 2. The agent's bounds include the offset, and a click where the
    // button must be drawn -- below the top inset -- lands.
    let first = bounds(&mut s, "#first");
    let (cx, cy) = ((first[0] + first[2]) / 2.0, t + (first[3] - first[1]) / 2.0);
    println!("#first's bounds {first:?} (want top >= {t}); a click at ({cx}, {cy}), the centre of where it must be drawn");
    assert!(first[1] >= t, "the agent's bounds for #first start at {} inside the top inset {t}", first[1]);
    s.post(Event::PointerDown { x: cx, y: cy, button: fulgurite::PointerButton::Left, clicks: 1 });
    s.post(Event::PointerUp { x: cx, y: cy, button: fulgurite::PointerButton::Left });
    s.frame(0.0, W, H);
    println!("clicks after it: {} (want 1)", s.host.app.clicks);
    assert_eq!(s.host.app.clicks, 1, "a click at the button's place below the inset did not land");

    // 3. The caret is placed below the inset too.
    while s.host.input.focus != Some(2) {
        s.post(Event::Key { key: Key::Tab, down: true });
        s.post(Event::Key { key: Key::Tab, down: false });
        s.frame(0.0, W, H);
        assert!(s.host.input.focus.is_some_and(|f| f <= 2), "setup: Tab never reached #field");
    }
    let caret = s.caret_rect().expect("setup: the focused field has no caret");
    println!("caret {caret:?} (want y0 >= {t})");
    assert!(caret[1] >= t, "the caret rect is inside the top inset");

    // 4. A popup pinned to the window's corners stays inside the rest.
    // Opened only now: a click outside an open popup dismisses it.
    s.host.app.ui.top.open = true;
    s.host.app.ui.low.open = true;
    s.host.invalidate_all();
    s.frame(0.0, W, H);
    s.agent_frame_done(Default::default());
    let top = bounds(&mut s, "#top > label");
    let low = bounds(&mut s, "#low > label");
    println!("popup at the top {top:?} (want y0 >= {t}); at the bottom {low:?} (want y1 <= {})", H as f32 - b);
    assert!(top[1] >= t, "a popup pinned to the window's top is drawn under the top inset");
    assert!(low[3] <= H as f32 - b, "a popup pinned to the window's bottom is drawn under the bottom inset");

    // 5. Under the insets the page is all that is drawn: the pixel in the
    // top inset above the button's centre, and the same pixel with no insets.
    let px = |s: &mut Local<App, Crashing>, x: u32, y: u32| {
        let mut screen = Offscreen::for_session(W, H, s);
        s.repaint_all();
        screen.present(s, PAGE);
        let (w, _, rgba) = screen.frame_rgba().expect("pixels");
        let i = ((y * w + x) * 4) as usize;
        [rgba[i], rgba[i + 1], rgba[i + 2]]
    };
    let (x, y) = (cx as u32, (t / 2.0) as u32);
    let inset = px(&mut s, x, y);
    let mut bare = session([0; 4]);
    let bare_px = px(&mut bare, x, y);
    println!("pixel ({x}, {y}): {inset:?} with insets (want the page, [255, 255, 255]), {bare_px:?} without (the button, the control)");
    assert_ne!(bare_px, [255, 255, 255], "setup: without insets the button does not cover ({x}, {y}), so the pixel proves nothing");
    assert_eq!(inset, [255, 255, 255], "something is drawn under the top inset");
}

/// **Zero insets change nothing**: the root at the origin under the whole
/// surface, as before T92.53.
#[test]
fn no_insets_is_the_whole_surface() {
    let mut s = session([0; 4]);
    let root = s.host.states[0];
    println!("root at ({}, {}), limits {} x {}", root.pos.x, root.pos.y, root.constraints.max_w, root.constraints.max_h);
    assert_eq!((root.pos.x, root.pos.y), (0.0, 0.0));
    assert_eq!((root.constraints.max_w, root.constraints.max_h), (W as f32, H as f32));
    let _ = bounds(&mut s, "#first");
}
