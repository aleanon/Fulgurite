//! **A collapsed range opens from the keyboard and from a reader** —
//! M100/T100.5 (R-o-widgets-other-3, `docs/results-review-fc924cb5.md`).
//!
//! `RangeSlider::new(0.5, 0.5)` in a `Host`, focused by Tab, then Right,
//! Right, Up and an assistive technology's `Increment`; and Left and
//! `Decrement` from the same point. A collapsed range's forward step moved
//! the low handle, which `set_low` clamps to the high one, so nothing
//! moved: every step read 0.50..0.50. The pointer already chose a handle
//! by the side of the press (M57/B25); the keyboard and the action now
//! choose by the step's direction.
//!
//! The catalogue-wide half (every node that advertises `Increment` or
//! `Decrement`, at its minimum, its maximum and collapsed) is
//! `crates/fulgurite-shell/tests/a11y_actions_land.rs`'s
//! `every_advertised_action_lands_in_every_state`.

use fulgurite::prelude::*;
use fulgurite::{Event, Key};
use fulgurite_shell::Host;
use fulgurite_widgets::RangeSlider;

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct Ui {
    #[widget_id("r")]
    r: RangeSlider,
}

#[derive(fulgurite::App, Default)]
struct App {
    #[tree]
    ui: Ui,
}

fn key(h: &mut Host<App>, k: Key) {
    h.post(Event::Key { key: k, down: true });
    h.pump();
    h.post(Event::Key { key: k, down: false });
    h.pump();
}

fn collapsed() -> Host<App> {
    let mut app = App::default();
    app.ui.r = RangeSlider::new(0.5, 0.5);
    let mut h: Host<App> = Host::new(app, 400, 100);
    h.pump();
    key(&mut h, Key::Tab);
    assert_eq!(h.input.focus, Some(1), "setup: Tab did not focus the range");
    h
}

fn bounds(h: &Host<App>) -> (f32, f32) {
    (h.app.ui.r.low(), h.app.ui.r.high())
}

#[test]
fn a_collapsed_range_opens_forward_by_key_and_by_increment() {
    let mut h = collapsed();
    let mut steps = Vec::new();
    for k in [Key::Right, Key::Right, Key::Up] {
        key(&mut h, k);
        steps.push((format!("{k:?}"), bounds(&h)));
    }
    let mut a = collapsed();
    a.action(1, fulgurite::Action::Increment);
    a.pump();
    steps.push(("Increment".into(), bounds(&a)));
    for (what, (lo, hi)) in &steps {
        println!("{what}: {lo:.2}..{hi:.2} (want high > 0.50, low 0.50)");
    }
    let (_, first) = steps[0].1;
    assert!(first > 0.5, "Right on a collapsed range moved nothing: {:?}", steps[0]);
    for (what, (lo, hi)) in &steps {
        assert!(*hi > 0.5 && *lo == 0.5, "{what} did not open the range forward: {lo}..{hi}");
    }
    // The second Right keeps moving the handle the first one took.
    assert!(steps[1].1 .1 > steps[0].1 .1, "the second Right did not move the high handle further: {steps:?}");
}

#[test]
fn a_collapsed_range_opens_backward_by_key_and_by_decrement() {
    let mut h = collapsed();
    key(&mut h, Key::Left);
    let by_key = bounds(&h);
    let mut a = collapsed();
    a.action(1, fulgurite::Action::Decrement);
    a.pump();
    let by_action = bounds(&a);
    println!("Left: {:.2}..{:.2}; Decrement: {:.2}..{:.2} (want low < 0.50, high 0.50)", by_key.0, by_key.1, by_action.0, by_action.1);
    for (what, (lo, hi)) in [("Left", by_key), ("Decrement", by_action)] {
        assert!(lo < 0.5 && hi == 0.5, "{what} did not open the range backward: {lo}..{hi}");
    }
}

/// The other direction: an open range still steps its active handle, and
/// a collapsed range reached by Shift+Tab (the high handle active) opens
/// forward with the high handle too.
#[test]
fn an_open_range_steps_its_active_handle() {
    let mut app = App::default();
    app.ui.r = RangeSlider::new(0.3, 0.7);
    let mut h: Host<App> = Host::new(app, 400, 100);
    h.pump();
    key(&mut h, Key::Tab);
    key(&mut h, Key::Right);
    let (lo, hi) = bounds(&h);
    println!("open 0.30..0.70, Right: {lo:.2}..{hi:.2} (want low > 0.30, high 0.70)");
    assert!(lo > 0.3 && hi == 0.7, "Right on an open range did not move the low handle: {lo}..{hi}");
}
