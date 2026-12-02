//! **A range slider keeps its grip, reaches its ends, and pages** —
//! M94/T94.19, R-h-widgets-3 (`docs/results-review-282f4ac4.md`).
//!
//! `Slider` took three fixes in M57/B14 (`tests/slider_grip.rs`): a press
//! on the knob keeps where it was grabbed, the pointer maps over the span
//! the knob's centre travels, and Up/Down/PageUp/PageDown step it.
//! `RangeSlider` took none of them. It painted each handle clamped half a
//! knob in and mapped the pointer over the whole width, so a press on the
//! drawn centre of the low handle at 0 moved it; and it holds the arrows
//! (`owns_arrows`) while answering only Left and Right, so Up, Down and
//! the page keys were swallowed and did nothing. These are `tests/slider_grip.rs`'s
//! three tests, for the range's two handles.

use fulgurite::event::Key;
use fulgurite::style::{Length, Patch, Rule, Selector};
use fulgurite::{App as DeriveApp, Event, StaticTree, Widget};
use fulgurite_shell::Host;
use fulgurite_widgets::RangeSlider;

#[derive(StaticTree, Default)]
#[widget(column)]
struct Ui {
    #[widget_id("r")]
    r: RangeSlider,
}

#[derive(DeriveApp, Default)]
struct App {
    #[tree]
    ui: Ui,
}

fn host(low: f32, high: f32) -> Host<App> {
    let mut app = App::default();
    app.ui.r = RangeSlider::new(low, high);
    let mut h = Host::new(app, 300, 100);
    h.set_stylesheet(&[Rule::new(Selector::Id("r"), Patch::new().width(Length::Fixed(200.0)))]);
    h.pump();
    h
}

fn box_of(h: &Host<App>) -> (f32, f32, f32, f32) {
    let i = fulgurite::style::index_of_wid(<Ui as Widget>::SUB_TABLE, "r").unwrap();
    let s = h.states[i];
    (s.pos.x, s.pos.y, s.size.w, s.size.h)
}

fn press(h: &mut Host<App>, x: f32) -> bool {
    let (_, y, _, hh) = box_of(h);
    h.post(Event::PointerDown { x, y: y + hh / 2.0, button: fulgurite::PointerButton::Left, clicks: 1 });
    h.pump()
}

fn release(h: &mut Host<App>, x: f32) {
    let (_, y, _, hh) = box_of(h);
    h.post(Event::PointerUp { x, y: y + hh / 2.0, button: fulgurite::PointerButton::Left });
    h.pump();
}

/// A press on either handle, centred or off-centre, moves nothing; a drag
/// from there keeps the grip.
#[test]
fn a_press_on_a_handle_does_not_move_it() {
    // The review's case: both handles at their ends, each drawn half a
    // knob in from its end.
    let mut h = host(0.0, 1.0);
    let (x0, _, w, hh) = box_of(&h);
    let d = hh * 0.75;
    let took = press(&mut h, x0 + d / 2.0);
    let (lo, hi) = (h.app.ui.r.low(), h.app.ui.r.high());
    println!("box {w}x{hh}, knob {d}; press at the low handle's drawn centre {}: handled={took}, low {lo} high {hi}", x0 + d / 2.0);
    assert!(took, "setup: the press did not land on the range");
    assert_eq!((lo, hi), (0.0, 1.0), "a press on the low handle's drawn centre moved it");
    release(&mut h, x0 + d / 2.0);
    press(&mut h, x0 + w - d / 2.0);
    release(&mut h, x0 + w - d / 2.0);
    assert_eq!((h.app.ui.r.low(), h.app.ui.r.high()), (0.0, 1.0), "a press on the high handle's drawn centre moved it");

    // Off-centre, mid-track, and a drag that keeps the grip.
    let mut h = host(0.25, 0.75);
    let (x0, _, w, hh) = box_of(&h);
    let d = hh * 0.75;
    let centre = x0 + d / 2.0 + (w - d) * 0.25;
    press(&mut h, centre + 6.0);
    let lo = h.app.ui.r.low();
    println!("low handle centre {centre}, press at +6: low {lo}");
    assert_eq!(lo, 0.25, "a press six px right of the low handle's centre moved it");
    h.post(Event::PointerMove { x: centre + 26.0, y: 0.0 });
    h.pump();
    let moved = h.app.ui.r.low();
    let want = 0.25 + 20.0 / (w - d);
    println!("dragged 20 px: {moved}, expected {want}");
    assert!((moved - want).abs() < 1e-3, "the drag lost the grip: {moved} against {want}");
    release(&mut h, centre + 26.0);
    assert_eq!(h.app.ui.r.high(), 0.75, "dragging the low handle moved the high one");
}

/// A press on the track half a knob in from either end is that end, as
/// on `Slider`: the handle's centre can go no further.
#[test]
fn both_ends_are_reachable_under_the_pointer() {
    let mut h = host(0.4, 0.6);
    let (x0, _, w, hh) = box_of(&h);
    let d = hh * 0.75;
    press(&mut h, x0 + d / 2.0);
    release(&mut h, x0 + d / 2.0);
    press(&mut h, x0 + w - d / 2.0);
    release(&mut h, x0 + w - d / 2.0);
    let (lo, hi) = (h.app.ui.r.low(), h.app.ui.r.high());
    println!("ends: {lo} {hi}");
    assert_eq!((lo, hi), (0.0, 1.0), "an end is not where a handle's centre can go");
}

#[test]
fn up_down_and_page_keys_move_the_active_handle() {
    let mut h = host(0.3, 0.6);
    let i = fulgurite::style::index_of_wid(<Ui as Widget>::SUB_TABLE, "r").unwrap();
    h.input.focus = Some(i as u32);
    let key = |h: &mut Host<App>, k: Key| {
        h.post(Event::Key { key: k, down: true });
        let took = h.pump();
        h.post(Event::Key { key: k, down: false });
        h.pump();
        (took, h.app.ui.r.low())
    };
    let up = key(&mut h, Key::Up);
    let down = key(&mut h, Key::Down);
    let page = key(&mut h, Key::PageUp);
    let back = key(&mut h, Key::PageDown);
    println!("low after Up {up:?}, Down {down:?}, PageUp {page:?}, PageDown {back:?}; high {}", h.app.ui.r.high());
    assert!(up.0 && (up.1 - 0.35).abs() < 1e-5, "Up did not step the low handle: {up:?}");
    assert!(down.0 && (down.1 - 0.3).abs() < 1e-5, "Down did not step it back: {down:?}");
    // Ten steps from 0.3 is 0.8, clamped to the high handle at 0.6.
    assert!(page.0 && (page.1 - 0.6).abs() < 1e-5, "PageUp is not ten steps, clamped: {page:?}");
    assert!(back.0 && (back.1 - 0.1).abs() < 1e-5, "PageDown is not ten steps: {back:?}");
    assert_eq!(h.app.ui.r.high(), 0.6, "a key on the low handle moved the high one");
}
