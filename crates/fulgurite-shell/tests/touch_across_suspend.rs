//! **A touch does not outlive the surface it landed on** — M102/T102.19,
//! found while chasing R-g-close-71 and **not that finding's cause**.
//!
//! The driver promotes one touch at a time to the pointer: a `Begin` is
//! taken only while no touch is primary, and the primary is cleared by its
//! own `End` or `Cancel`. A suspend takes the window away, so a lift that
//! arrives around it reaches no window: the primary stayed latched and
//! **every later tap was a second finger**, dropped. The panic screen's
//! recovery already forgot the touch for the same reason (M91/T91.37); the
//! lifecycle path did not.
//!
//! R-g-close-71 (a tap lost after the emulator's HOME round trip) looked
//! like this, and is not: the lost tap never reached the app at all.
//! Android drops a touch during the activity's opening transition, and the
//! drive did not recognise every way it says so (`docs/plan-cleanup-m102.md`,
//! T102.19).
//!
//! Here: a touch begins on the button, the activity suspends before its
//! lift, and resumes; a fresh tap must click.

use fulgurite::event::{EventCtx, TouchPhase};
use fulgurite::prelude::*;
use fulgurite::Event;
use fulgurite_shell::program::{application, Lifecycle, Program};
use fulgurite_widgets::prelude::*;

#[derive(StaticTree, Default)]
#[widget(column, spacing = 8.0)]
struct Ui {
    #[widget_id("button")]
    button: Button<Count>,
}

#[derive(Default)]
struct Count {
    clicks: u32,
}

#[derive(DeriveApp, Default)]
struct App {
    #[tree]
    ui: Ui,
    #[state]
    count: Count,
}

fn program() -> Program<App> {
    application(|| {
        let mut a = App::default();
        a.ui.button.label = "tap";
        a.ui.button.on_click = Some(|c: &mut Count, _: &EventCtx| c.clicks += 1);
        a
    })
    .size(300, 200)
}

fn centre(h: &fulgurite_shell::Host<App>) -> (f32, f32) {
    let i = fulgurite::style::index_of_wid(<Ui as fulgurite::widget::Widget>::SUB_TABLE, "button").unwrap();
    let s = &h.states[i];
    (s.pos.x + s.size.w / 2.0, s.pos.y + s.size.h / 2.0)
}

fn tap(h: &mut fulgurite_shell::Host<App>, id: u32) {
    let (x, y) = centre(h);
    h.post(Event::Touch { id, x, y, phase: TouchPhase::Begin });
    h.pump();
    h.post(Event::Touch { id, x, y, phase: TouchPhase::End });
    h.pump();
}

#[test]
fn a_tap_after_a_suspend_that_swallowed_a_lift_counts() {
    let mut h = program().host();
    h.pump();
    // Setup: a tap counts at all.
    tap(&mut h, 1);
    assert_eq!(h.app.count.clicks, 1, "setup: an ordinary tap did not click");
    // A touch begins, and the activity goes away before its lift.
    let (x, y) = centre(&h);
    h.post(Event::Touch { id: 2, x, y, phase: TouchPhase::Begin });
    h.pump();
    h.lifecycle(Lifecycle::Suspended);
    h.lifecycle(Lifecycle::Resumed);
    h.pump();
    // A fresh tap, with the next id winit's sequence gives.
    tap(&mut h, 3);
    println!("touch-across-suspend: clicks {} after the round trip (want 2)", h.app.count.clicks);
    assert_eq!(h.app.count.clicks, 2, "a tap after a suspend that swallowed a lift was a second finger");
}

/// The other direction: a touch the suspend did not interrupt still
/// clicks once, and a tap in progress across nothing is untouched.
#[test]
fn a_suspend_with_no_touch_down_changes_nothing() {
    let mut h = program().host();
    h.pump();
    h.lifecycle(Lifecycle::Suspended);
    h.lifecycle(Lifecycle::Resumed);
    h.pump();
    tap(&mut h, 1);
    tap(&mut h, 2);
    assert_eq!(h.app.count.clicks, 2, "two taps after a clean round trip");
}
