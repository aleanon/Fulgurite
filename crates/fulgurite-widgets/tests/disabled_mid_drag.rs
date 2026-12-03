//! **A control disabled mid-drag stops following the pointer** —
//! M95/T95.10 (R-i-frame-4).
//!
//! M57/A16 says a disabled control takes nothing, and C5 already drops
//! focus from a node disabled since it was focused. The capture block
//! ended a capture only when its node was gone, never when it was
//! disabled, so a `Slider` disabled while held kept every move until the
//! release, changing a value nobody could change.
//!
//! Under both strategies. The other direction: a slider that stays
//! enabled keeps following its drag.

use fulgurite::invalidate::{Boundaries, Everything, Invalidation};
use fulgurite::retain::Incremental;
use fulgurite::style::{Length, Patch, Rule, Selector};
use fulgurite::{App as DeriveApp, Event, StaticTree, Widget};
use fulgurite_shell::Host;
use fulgurite_widgets::slider::Slider;

#[derive(StaticTree, Default)]
#[widget(column, spacing = 4.0)]
struct Ui {
    #[widget_id("s")]
    s: Slider,
}

#[derive(DeriveApp, Default)]
struct A {
    #[tree]
    ui: Ui,
}

static LIVE: &[Rule] = &[Rule::new(Selector::Id("s"), Patch::new().width(Length::Fixed(200.0)))];
static OFF: &[Rule] = &[Rule::new(Selector::Id("s"), Patch::new().width(Length::Fixed(200.0)).disabled(true))];

/// Press the slider near its start, swap in `mid` and pump, then move
/// along the track: the value before and after the move, and whether
/// the capture survived.
fn drag<I: Invalidation>(name: &str, mid: &'static [Rule]) -> (f32, f32, bool) {
    let mut h: Host<A, Incremental, I> = Host::new(A::default(), 300, 100);
    h.set_stylesheet(LIVE);
    h.pump();
    let i = fulgurite::style::index_of_wid(<Ui as Widget>::SUB_TABLE, "s").unwrap();
    let s = h.states[i];
    let y = s.pos.y + s.size.h / 2.0;
    h.post(Event::PointerMove { x: s.pos.x + 10.0, y });
    h.post(Event::down(s.pos.x + 10.0, y));
    h.pump();
    assert_eq!(h.input.capture, Some(i as u32), "{name}: setup: the press did not capture");
    let v0 = h.app.ui.s.value();
    h.set_stylesheet(mid);
    h.pump();
    assert_eq!(h.states[i].disabled, mid == OFF, "{name}: setup: the disabled bit is not what the sheet says");
    h.post(Event::PointerMove { x: s.pos.x + 180.0, y });
    let handled = h.pump();
    let v1 = h.app.ui.s.value();
    println!("{name}: disabled {}: a move after: handled {handled}, value {v0} -> {v1}, capture {:?}", mid == OFF, h.input.capture);
    (v0, v1, h.input.capture.is_some())
}

#[test]
fn a_slider_disabled_mid_drag_stops_boundaries() {
    let (v0, v1, held) = drag::<Boundaries<256>>("boundaries", OFF);
    assert_eq!(v0, v1, "boundaries: a disabled slider kept following a drag begun before it was disabled");
    assert!(!held, "boundaries: a disabled slider kept the pointer capture");
}

#[test]
fn a_slider_disabled_mid_drag_stops_everything() {
    let (v0, v1, held) = drag::<Everything>("everything", OFF);
    assert_eq!(v0, v1, "everything: a disabled slider kept following a drag begun before it was disabled");
    assert!(!held, "everything: a disabled slider kept the pointer capture");
}

/// The other direction: still enabled, the drag goes on.
#[test]
fn an_enabled_slider_keeps_its_drag() {
    let (v0, v1, held) = drag::<Boundaries<256>>("enabled", LIVE);
    assert!(v1 > v0, "an enabled slider stopped following its drag: {v0} -> {v1}");
    assert!(held, "an enabled slider lost its capture mid-drag");
}
