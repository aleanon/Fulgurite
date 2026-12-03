//! **Hover follows content that scrolls under a still pointer** —
//! M95/T95.10 (R-i-frame-3).
//!
//! Hover was re-tracked only on a pointer move, press or leave. A wheel
//! that scrolled a `ScrollView` under a pointer that did not move left
//! the hover on the node that scrolled away: the node now under the
//! pointer had no hover shade, and the one gone from under it kept its
//! bit. The host now re-asks the hover at the pointer on the frame after
//! one that consumed a wheel or a key, once the layout has moved the
//! content.
//!
//! The other direction: with no pointer in the window, a wheel posted by
//! a host (an agent's `input.scroll`) hovers nothing.

use fulgurite::event::EventCtx;
use fulgurite::invalidate::{Boundaries, Everything, Invalidation};
use fulgurite::retain::Incremental;
use fulgurite::style::{Length, Patch, Rule, Selector};
use fulgurite::{App as DeriveApp, Event, StaticTree, Widget};
use fulgurite_shell::Host;
use fulgurite_widgets::scroll::ScrollView;
use fulgurite_widgets::Button;

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct Rows {
    #[widget_id("b0")]
    b0: Button<W>,
    #[widget_id("b1")]
    b1: Button<W>,
    #[widget_id("b2")]
    b2: Button<W>,
    #[widget_id("b3")]
    b3: Button<W>,
}

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct Ui {
    #[widget_id("scroll")]
    scroll: ScrollView<Rows>,
}

#[derive(DeriveApp, Default)]
struct W {
    #[tree]
    ui: Ui,
    clicks: u32,
}

fn idx(wid: &str) -> usize {
    fulgurite::style::index_of_wid(<Ui as Widget>::SUB_TABLE, wid).unwrap()
}

fn host<I: Invalidation>() -> Host<W, Incremental, I> {
    let mut w = W::default();
    let r = &mut w.ui.scroll.content;
    for b in [&mut r.b0, &mut r.b1, &mut r.b2, &mut r.b3] {
        b.label = "row";
        b.on_click = Some(|a: &mut W, _: &EventCtx| a.clicks += 1);
    }
    let mut h: Host<W, Incremental, I> = Host::new(w, 200, 300);
    let mut rules = vec![Rule::new(Selector::Id("scroll"), Patch::new().height(Length::Fixed(100.0)))];
    for id in ["b0", "b1", "b2", "b3"] {
        rules.push(Rule::new(Selector::Id(id), Patch::new().height(Length::Fixed(60.0)).width(Length::Fixed(150.0))));
    }
    h.set_stylesheet(Box::leak(rules.into_boxed_slice()));
    h.pump();
    h.pump();
    h
}

fn run<I: Invalidation>(name: &str) {
    let mut h = host::<I>();
    let (b0, b1) = (idx("b0"), idx("b1"));
    let s = h.states[b0];
    let (x, y) = (s.pos.x + 20.0, s.pos.y + 30.0);
    h.post(Event::PointerMove { x, y });
    h.pump();
    assert_eq!(h.input.hovered, Some(b0 as u32), "{name}: setup: not hovering b0");
    h.post(Event::Scroll { x, y, dx: fulgurite::event::Pan::ZERO, dy: -60.0 });
    let handled = h.pump();
    h.pump();
    let under = fulgurite::pass::hit_test(&h.app.ui, &h.states, x, y).map(|hh| hh.node);
    println!(
        "{name}: wheel handled {handled}; b0 y {} -> {}; hovered {:?}; under the pointer {under:?} (b1 = {b1}); bits b0 {} b1 {}",
        s.pos.y,
        h.states[b0].pos.y,
        h.input.hovered,
        h.states[b0].hovered,
        h.states[b1].hovered
    );
    assert!(handled, "{name}: setup: the wheel was not taken");
    assert_eq!(under, Some(b1 as u32), "{name}: setup: b1 did not scroll under the pointer");
    assert_eq!(h.input.hovered, under, "{name}: hover is stale after a wheel under a still pointer");
    assert!(h.states[b1].hovered && !h.states[b0].hovered, "{name}: the hovered bits did not follow the content");
}

#[test]
fn hover_follows_a_wheel_boundaries() {
    run::<Boundaries<256>>("boundaries");
}

#[test]
fn hover_follows_a_wheel_everything() {
    run::<Everything>("everything");
}

/// A key that scrolls (PageDown from a focused button, bubbling to the
/// scroller) moves the content under the pointer just as a wheel does.
#[test]
fn hover_follows_a_paging_key() {
    let mut h = host::<Boundaries<256>>();
    let s = h.states[idx("b0")];
    let (x, y) = (s.pos.x + 20.0, s.pos.y + 30.0);
    h.post(Event::PointerMove { x, y });
    h.post(Event::Key { key: fulgurite::Key::Tab, down: true });
    h.post(Event::Key { key: fulgurite::Key::Tab, down: false });
    h.pump();
    h.post(Event::Key { key: fulgurite::Key::PageDown, down: true });
    h.post(Event::Key { key: fulgurite::Key::PageDown, down: false });
    h.pump();
    h.pump();
    let under = fulgurite::pass::hit_test(&h.app.ui, &h.states, x, y).map(|hh| hh.node);
    println!("PageDown: scroll {}, hovered {:?}, under the pointer {under:?}", h.app.ui.scroll.scroll, h.input.hovered);
    assert!(h.app.ui.scroll.scroll > 0.0, "setup: PageDown did not scroll");
    assert_ne!(under, Some(idx("b0") as u32), "setup: b0 is still under the pointer");
    assert_eq!(h.input.hovered, under, "hover is stale after a key scrolled the page under a still pointer");
}

/// The other direction: no pointer in the window, nothing hovered.
#[test]
fn a_wheel_with_no_pointer_hovers_nothing() {
    let mut h = host::<Boundaries<256>>();
    let s = h.states[idx("b0")];
    let (x, y) = (s.pos.x + 20.0, s.pos.y + 30.0);
    h.post(Event::Scroll { x, y, dx: fulgurite::event::Pan::ZERO, dy: -60.0 });
    let handled = h.pump();
    h.pump();
    println!("no pointer: wheel handled {handled}; hovered {:?}", h.input.hovered);
    assert!(handled, "setup: the wheel was not taken");
    assert_eq!(h.input.hovered, None, "a wheel with no pointer in the window hovered {:?}", h.input.hovered);
}

mod rows {
    //! The sibling: a repeater's lit row (`hover_rows`) is the row under
    //! the pointer after a wheel, not the data row that scrolled away.
    use fulgurite::repeat::Repeat;
    use fulgurite::style::{Length, Patch, Rule, Selector};
    use fulgurite::{App as DeriveApp, Event, StaticTree, Widget};
    use fulgurite_shell::Host;
    use fulgurite_widgets::Label;

    fn bind(r: &mut Label<String>, i: usize, _: &()) {
        r.set(format!("row {i}"));
    }

    #[derive(StaticTree)]
    #[widget(column, spacing = 0.0)]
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

    #[test]
    fn a_repeaters_lit_row_follows_a_wheel() {
        let mut h: Host<A> = Host::new(A::default(), 300, 200);
        h.set_stylesheet(SHEET);
        h.pump();
        let i = fulgurite::style::index_of_wid(<Ui as Widget>::SUB_TABLE, "list").unwrap();
        let s = h.states[i];
        let (x, y) = (s.pos.x + 20.0, s.pos.y + 30.0);
        h.post(Event::PointerMove { x, y });
        h.pump();
        let before = h.app.ui.list.hot();
        h.post(Event::Scroll { x, y, dx: fulgurite::event::Pan::ZERO, dy: -20.0 });
        h.pump();
        h.pump();
        let after = h.app.ui.list.hot();
        println!("repeater: lit row {before:?} -> {after:?} after a one-row wheel");
        assert_eq!(before, Some(1), "setup: the pointer does not light row 1");
        assert_eq!(after, Some(2), "a repeater's lit row stayed on the data row that scrolled away");
    }
}
