//! **A wheel arms its scroll-end even when its consumer already took an
//! event in the same pump** — M95/T95.10 (R-i-frame-5).
//!
//! The driver armed `Event::ScrollEnd` (M57/B40) from the nodes the
//! wheel appended to `Consumed`. That set de-duplicates, so a repeater
//! with `hover_rows` that took the `Hover` of a move earlier in the same
//! pump appended nothing for the wheel, and no scroll-end clock started:
//! the gesture never ended, the "stays armed" shape B40 fixed.
//!
//! The deadline is the clock's own: `SCROLL_END_MS` (150) for a wheel,
//! `LINGER_MS` (500) for the hover intent a move starts. The other
//! direction, in the same file: a wheel nothing takes arms nothing.

use fulgurite::event::{LINGER_MS, SCROLL_END_MS};
use fulgurite::prelude::*;
use fulgurite::repeat::Repeat;
use fulgurite::style::{Length, Patch, Rule, Selector};
use fulgurite::Event;
use fulgurite_shell::Host;
use fulgurite_widgets::prelude::*;

fn bind(r: &mut Label<String>, i: usize, _: &()) {
    r.set(format!("row {i}"));
}

#[derive(StaticTree)]
#[widget(column, spacing = 4.0)]
struct Ui {
    #[widget_id("list")]
    list: Repeat<Label<String>, ()>,
}

impl Default for Ui {
    fn default() -> Self {
        let mut list = Repeat::new(100, 20.0, bind);
        list.hover_rows = true;
        Ui { list }
    }
}

#[derive(DeriveApp, Default)]
struct A {
    #[tree]
    ui: Ui,
}

static SHEET: &[Rule] = &[Rule::new(Selector::Id("list"), Patch::new().height(Length::Fixed(100.0)).width(Length::Fixed(200.0)))];

fn host() -> (Host<A>, f32, f32) {
    let mut h: Host<A> = Host::new(A::default(), 300, 200);
    h.set_stylesheet(SHEET);
    h.pump();
    let i = fulgurite::style::index_of_wid(<Ui as Widget>::SUB_TABLE, "list").unwrap();
    let s = h.states[i];
    (h, s.pos.x + 20.0, s.pos.y + 30.0)
}

#[test]
fn a_wheel_after_a_hover_in_one_pump_arms_its_scroll_end() {
    let (mut alone, x, y) = host();
    alone.post(Event::PointerMove { x, y });
    alone.pump();
    alone.post(Event::Scroll { x, y, dx: fulgurite::event::Pan::ZERO, dy: -10.0 });
    let a = alone.pump();
    let (mut both, x, y) = host();
    both.post(Event::PointerMove { x, y: y + 25.0 });
    both.post(Event::Scroll { x, y: y + 25.0, dx: fulgurite::event::Pan::ZERO, dy: -10.0 });
    let b = both.pump();
    let (da, db) = (alone.next_deadline_ms(), both.next_deadline_ms());
    println!("wheel alone: handled {a}, deadline {da:?}; move and wheel in one pump: handled {b}, deadline {db:?} (scroll-end {SCROLL_END_MS}, linger {LINGER_MS})");
    assert!(a && b, "setup: a wheel was not taken");
    assert_eq!(da, Some(SCROLL_END_MS), "setup: a wheel alone did not arm its scroll-end");
    assert_eq!(db, Some(SCROLL_END_MS), "a wheel whose consumer took the move's hover in the same pump armed no scroll-end");
}

/// The other direction: a wheel at the list's top that scrolls up is
/// declined by everything, and arms no scroll-end.
#[test]
fn a_wheel_nothing_takes_arms_nothing() {
    let (mut h, x, y) = host();
    h.post(Event::Scroll { x, y, dx: fulgurite::event::Pan::ZERO, dy: 10.0 });
    let handled = h.pump();
    let d = h.next_deadline_ms();
    println!("declined wheel: handled {handled}, deadline {d:?}");
    assert!(!handled, "setup: a wheel up at the top was taken");
    assert_ne!(d, Some(SCROLL_END_MS), "a wheel nothing took armed a scroll-end");
}
