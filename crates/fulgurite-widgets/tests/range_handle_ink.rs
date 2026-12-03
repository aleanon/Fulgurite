//! **A `RangeSlider`'s focused handle inks inside its own box** —
//! M95/T95.11 (R-i-widgets-7).
//!
//! The handle the keyboard moves is drawn 1.25 times larger while focused
//! (M57/B25), about the same centre, which sits half a knob in from the
//! end. At value 0 (or 1 for the high handle) it reached 0.125 of a knob
//! past the box: 2.25 px at the default 24 px height, ink a parent's clip
//! cuts and no hit test can reach.
//!
//! Through a `Host`, focused by Tab (the low handle) and Tab again (the
//! high one). The other direction: an unfocused slider's handles touch
//! the box's ends, so the check is not met by a box with room to spare.

use fulgurite::display::Cmd;
use fulgurite::style::{Length, Patch, Rule, Selector};
use fulgurite::{App as DeriveApp, Event, Key, StaticTree, Widget};
use fulgurite_shell::Host;
use fulgurite_widgets::RangeSlider;

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct Ui {
    #[widget_id("range")]
    range: RangeSlider,
}

#[derive(DeriveApp, Default)]
struct App {
    #[tree]
    ui: Ui,
}

static SHEET: &[Rule] = &[Rule::new(Selector::Id("range"), Patch::new().width(Length::Fixed(200.0)))];

fn host() -> (Host<App>, usize) {
    let mut app = App::default();
    app.ui.range = RangeSlider::new(0.0, 1.0);
    let mut h: Host<App> = Host::new(app, 300, 100);
    h.set_stylesheet(SHEET);
    h.pump();
    (h, fulgurite::style::index_of_wid(<Ui as Widget>::SUB_TABLE, "range").unwrap())
}

fn tab(h: &mut Host<App>) {
    h.post(Event::Key { key: Key::Tab, down: true });
    h.post(Event::Key { key: Key::Tab, down: false });
    h.pump();
}

/// The handles' rects (the `RoundedRect`s as tall as a knob) and the box.
fn handles(h: &Host<App>, i: usize) -> (Vec<[f32; 4]>, [f32; 4]) {
    let s = h.states[i];
    let b = [s.pos.x, s.pos.y, s.pos.x + s.size.w, s.pos.y + s.size.h];
    let knob = s.size.h * 0.75;
    let v = h
        .list
        .cmds
        .iter()
        .filter_map(|c| match c {
            Cmd::RoundedRect { rect, .. } if rect[3] - rect[1] >= knob - 0.01 => Some(*rect),
            _ => None,
        })
        .collect();
    (v, b)
}

fn outside(v: &[[f32; 4]], b: [f32; 4]) -> Vec<[f32; 4]> {
    v.iter().copied().filter(|r| r[0] < b[0] - 1e-3 || r[2] > b[2] + 1e-3 || r[1] < b[1] - 1e-3 || r[3] > b[3] + 1e-3).collect()
}

#[test]
fn the_focused_handle_inks_inside_the_box() {
    let (mut h, i) = host();
    tab(&mut h);
    assert_eq!(h.input.focus, Some(i as u32), "setup: Tab did not focus the range slider");
    let (low, b) = handles(&h, i);
    tab(&mut h);
    assert_eq!(h.input.focus, Some(i as u32), "setup: the second Tab left the slider instead of moving to its high handle");
    let (high, _) = handles(&h, i);
    println!("box {b:?}; low active: {low:?}; high active: {high:?}");
    assert_eq!((low.len(), high.len()), (2, 2), "setup: two handles were not drawn");
    let (ol, oh) = (outside(&low, b), outside(&high, b));
    assert!(ol.is_empty(), "the focused low handle at 0 inks {ol:?} outside the box {b:?} (left by {})", b[0] - ol.first().map_or(b[0], |r| r[0]));
    assert!(oh.is_empty(), "the focused high handle at 1 inks {oh:?} outside the box {b:?}");
    // Both are still drawn larger than the other handle.
    let w = |r: &[f32; 4]| r[2] - r[0];
    assert!(w(&low[0]) > w(&low[1]) && w(&high[1]) > w(&high[0]), "the active handle is no longer drawn larger");
}

/// The other direction: unfocused, the handles touch the ends.
#[test]
fn unfocused_handles_touch_the_ends() {
    let (h, i) = host();
    let (v, b) = handles(&h, i);
    println!("unfocused: box {b:?}, handles {v:?}");
    assert_eq!(v.len(), 2, "setup: two handles were not drawn");
    assert!((v[0][0] - b[0]).abs() < 1e-3 && (v[1][2] - b[2]).abs() < 1e-3, "an unfocused handle at an end does not reach it");
}
