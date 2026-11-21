//! **An idle pump does nothing** — M53/T53.0, the gate for T53.3 (R6-F1,
//! `docs/plan-frame-cost.md` §1.3).
//!
//! `pump_with` has no idle check. Under `Boundaries` — the default for
//! every `Host` and every window since M34/T34.2 — layout skips a clean
//! tree, but `place`, paint through `Recording`, and `finish` run on
//! every pump. `docs/results-competitive.md` §5b calls an idle frame "the
//! 0.01 µs row", and that row times layout alone.
//!
//! Counts, not clocks (`Host::pass_counts`): 40 pumps with nothing
//! posted, nothing marked and nothing bound changing must run 0 place
//! and 0 paint passes and report damage `None`.

use fulgurite::invalidate::Boundaries;
use fulgurite::prelude::*;
use fulgurite::retain::{Damage, Incremental};
use fulgurite_shell::Host;
use fulgurite_widgets::prelude::*;

#[derive(StaticTree, Default)]
#[widget(column, spacing = 2.0)]
struct Ui {
    #[widget_id("title")]
    title: Label,
    #[widget_id("value")]
    value: Label<String>,
    go: Button<Still>,
}

#[derive(DeriveApp, Default)]
struct Still {
    #[tree]
    ui: Ui,
    #[bind(ui.value, "count: {}")]
    count: i64,
}

fn host() -> Host<Still, Incremental, Boundaries<256>> {
    let mut h: Host<Still, Incremental, Boundaries<256>> = Host::new(Still::default(), 320, 200);
    for _ in 0..3 {
        h.pump();
    }
    h
}

/// Red until T53.3 at 40 place and 40 paint passes per 40 idle pumps.
#[test]
fn an_idle_pump_places_and_paints_nothing() {
    let mut h = host();
    let before = h.pass_counts();
    let mut quiet = 0;
    for _ in 0..40 {
        h.pump();
        if h.damage() == Damage::None {
            quiet += 1;
        }
    }
    let d = h.pass_counts().since(before);
    println!(
        "40 idle pumps: {} place passes, {} paint passes (bound 0 each); damage None on {quiet}/40",
        d.places, d.paints
    );
    assert_eq!(quiet, 40, "an idle pump reported damage");
    assert_eq!((d.places, d.paints), (0, 0), "an idle pump placed or painted");
}

/// **The other direction, green today and after T53.3:** a pump after
/// `invalidate` still lays out, places and paints, and a bound value
/// that changed still reaches the screen.
#[test]
fn a_pump_after_invalidate_or_a_change_still_paints() {
    let mut h = host();
    let before = h.pass_counts();
    assert!(h.invalidate("title"), "setup: #title is on the table");
    h.pump();
    let d = h.pass_counts().since(before);
    println!("after invalidate: {} place, {} paint (bound >= 1 each)", d.places, d.paints);
    assert!(d.places >= 1 && d.paints >= 1, "a pump after invalidate did not paint");

    let before = h.pass_counts();
    h.app.count = 7;
    h.pump();
    let d = h.pass_counts().since(before);
    println!("after a bound change: {} paint, value {:?}, damage {:?}", d.paints, h.app.ui.value.as_str(), h.damage());
    assert_eq!(h.app.ui.value.as_str(), "count: 7", "setup: the binding did not write");
    assert!(d.paints >= 1 && h.damage() != Damage::None, "a changed frame did not paint");
}

// ---- M92/T92.62 (a): a hover nothing shows — R-g-frame-3 -------------
//
// The host marks the old and the new hovered node whenever the pointer
// crosses from one to another, so the frame lays out, places and paints
// though no node involved can show hover: a plain `Label` has
// `hover_dim` 0. The idle skip should take that frame. The accepting legs
// beside it are the four the plan names: two `Button`s (a hover shade), a
// `Tooltip` over a plain `Label` (it reads its content's `hovered`), a
// transition (it blends the shade), and the agent's `hovered` after a
// skipped frame.

#[derive(StaticTree, Default)]
#[widget(column, spacing = 4.0)]
struct Plain {
    #[widget_id("a")]
    a: Label,
    #[widget_id("b")]
    b: Label,
}

#[derive(DeriveApp, Default)]
struct PlainApp {
    #[tree]
    ui: Plain,
}

/// The centre of `#wid`.
fn centre<A: fulgurite::event::App>(h: &Host<A, Incremental, Boundaries<256>>, wid: &str) -> (f32, f32) {
    let i = fulgurite::style::index_of_wid(<A::Tree as fulgurite::Widget>::SUB_TABLE, wid).expect("the id exists");
    let s = &h.states[i];
    (s.pos.x + s.size.w / 2.0, s.pos.y + s.size.h / 2.0)
}

/// Move onto `#from`, pump, then onto `#to`, pump: the second pump's
/// passes, and whether `#to` holds the hover bit after it.
fn hover_across<A: fulgurite::event::App>(h: &mut Host<A, Incremental, Boundaries<256>>, from: &str, to: &str) -> (fulgurite_shell::frame_cost::PassCounts, bool) {
    let (x, y) = centre(h, from);
    h.post(fulgurite::Event::PointerMove { x, y });
    h.pump();
    let table = <A::Tree as fulgurite::Widget>::SUB_TABLE;
    let (fi, ti) = (
        fulgurite::style::index_of_wid(table, from).expect("from"),
        fulgurite::style::index_of_wid(table, to).expect("to"),
    );
    assert!(h.states[fi].hovered, "setup: the move did not land on #{from}");
    let before = h.pass_counts();
    let (x, y) = centre(h, to);
    h.post(fulgurite::Event::PointerMove { x, y });
    let handled = h.pump();
    assert!(!handled, "setup: a move between {from} and {to} must be unhandled, or the handled mark decides it");
    assert!(!h.states[fi].hovered, "setup: #{from} kept the hover bit");
    (h.pass_counts().since(before), h.states[ti].hovered)
}

#[test]
fn a_hover_between_two_plain_labels_is_an_idle_frame() {
    let mut a = PlainApp::default();
    a.ui.a.set("first");
    a.ui.b.set("second");
    let mut h: Host<PlainApp, Incremental, Boundaries<256>> = Host::new(a, 320, 200);
    for _ in 0..3 {
        h.pump();
    }
    let (d, on) = hover_across(&mut h, "a", "b");
    println!(
        "a hover between two plain labels: {} place, {} paint, {} skipped (bound 0, 0, 1); #b hovered {on}",
        d.places, d.paints, d.skipped
    );
    assert!(on, "the hover bit did not move to #b");
    assert_eq!((d.places, d.paints, d.skipped), (0, 0, 1), "a hover no node can show laid out, placed or painted");
}

// The accepting legs. Each drives the same moves under `Boundaries` and
// `Everything` and holds the frames equal, and asserts that the frame the
// hover produced was laid out and painted.

#[derive(StaticTree, Default)]
#[widget(column, spacing = 4.0)]
struct Shades {
    #[widget_id("a")]
    a: Button<ShadeApp>,
    #[widget_id("b")]
    b: Button<ShadeApp>,
    /// A plain label styled with a transition, for the third leg.
    #[widget_id("c")]
    c: Label,
    /// A plain label: each leg starts here, so the only node that can
    /// make its frame paint is the one the leg moves onto.
    #[widget_id("p")]
    p: Label,
    /// The tooltip's content is a plain label: nothing in its own style
    /// shows hover, and the tooltip reads its bit.
    #[widget_id("tip")]
    tip: fulgurite_widgets::Tooltip<Label>,
}

#[derive(DeriveApp, Default)]
struct ShadeApp {
    #[tree]
    ui: Shades,
}

fn shades<I: fulgurite::invalidate::Invalidation>() -> Host<ShadeApp, Incremental, I> {
    let mut a = ShadeApp::default();
    a.ui.a.label = "first";
    a.ui.b.label = "second";
    a.ui.c.set("blends");
    a.ui.p.set("plain");
    a.ui.tip = fulgurite_widgets::Tooltip::new(Label::default(), "explains");
    a.ui.tip.content.set("tipped");
    let mut h: Host<ShadeApp, Incremental, I> = Host::new(a, 320, 300);
    h.set_stylesheet(&[fulgurite::style::Rule::new(
        fulgurite::style::Selector::Id("c"),
        fulgurite::style::Patch::new().hover_dim(0.0).transition_ms(200),
    )]);
    for _ in 0..3 {
        h.pump();
    }
    h
}

/// The centre of node `i`.
fn at<I: fulgurite::invalidate::Invalidation>(h: &Host<ShadeApp, Incremental, I>, i: usize) -> (f32, f32) {
    let s = &h.states[i];
    (s.pos.x + s.size.w / 2.0, s.pos.y + s.size.h / 2.0)
}

/// What one step does before its pump.
#[derive(Clone, Copy)]
enum Step {
    Move((f32, f32)),
    Tick(f32),
    Nothing,
}

/// One step on both hosts, then the frames must agree. The bounded
/// host's passes for the step are returned.
fn both(
    b: &mut Host<ShadeApp, Incremental, Boundaries<256>>,
    e: &mut Host<ShadeApp, Incremental, fulgurite::invalidate::Everything>,
    what: &str,
    step: Step,
) -> fulgurite_shell::frame_cost::PassCounts {
    let before = b.pass_counts();
    match step {
        Step::Move((x, y)) => {
            b.post(fulgurite::Event::PointerMove { x, y });
            e.post(fulgurite::Event::PointerMove { x, y });
        }
        Step::Tick(dt) => {
            b.tick(dt);
            e.tick(dt);
        }
        Step::Nothing => {}
    }
    b.pump();
    e.pump();
    let d = b.pass_counts().since(before);
    for (k, (sb, se)) in b.states.iter().zip(&e.states).enumerate() {
        assert_eq!((sb.size, sb.pos, sb.bg, sb.hovered), (se.size, se.pos, se.bg, se.hovered), "{what}: node {k} differs (Boundaries, Everything)");
    }
    assert_eq!(b.list.hash_from(0), e.list.hash_from(0), "{what}: the display lists differ");
    d
}

#[test]
fn a_hover_something_shows_still_repaints_under_both_strategies() {
    let table = <Shades as fulgurite::Widget>::SUB_TABLE;
    let id = |w: &str| fulgurite::style::index_of_wid(table, w).expect("the id exists");
    let (ia, ib, ic, ip, itip) = (id("a"), id("b"), id("c"), id("p"), id("tip"));
    let mut b = shades::<Boundaries<256>>();
    let mut e = shades::<fulgurite::invalidate::Everything>();
    let (pa, pb, pc, pp, ptip) = (at(&b, ia), at(&b, ib), at(&b, ic), at(&b, ip), at(&b, itip + 1));
    let mv = Step::Move;
    both(&mut b, &mut e, "onto #a", mv(pa));
    let rest = b.states[ib].bg;

    // Leg 1: two buttons. The shade moves from one to the other.
    let d = both(&mut b, &mut e, "#a to #b", mv(pb));
    println!("button to button: {} paint, #b hovered {}, #b {:?} at rest {rest:?}", d.paints, b.states[ib].hovered, b.states[ib].bg);
    assert!(b.states[ib].hovered, "setup: the move did not reach #b");
    assert_ne!(b.states[ib].bg, rest, "setup: #b shows no hover shade, so this leg cannot fail");
    assert_eq!(d.paints, 1, "a hover a button shows was not painted");

    // Leg 3: a transition on a label with no hover shade of its own,
    // from a plain label, so only #c can make the frame paint.
    both(&mut b, &mut e, "#b to #p", mv(pp));
    let d = both(&mut b, &mut e, "#p to #c", mv(pc));
    println!("button to a transitioning label: {} paint", d.paints);
    assert!(b.states[ic].hovered, "setup: the move did not reach #c");
    assert_eq!(d.paints, 1, "a hover onto a node with a transition was not painted");

    // Leg 2: the tooltip's plain content. The tooltip reads the bit.
    both(&mut b, &mut e, "#c to #p", mv(pp));
    let d = both(&mut b, &mut e, "#p to the tip's content", mv(ptip));
    println!("onto a tooltip's plain label: {} paint, {} layout", d.paints, d.layouts);
    assert!(b.states[itip + 1].hovered, "setup: the move did not reach the tooltip's content");
    assert_eq!(d.paints, 1, "a hover onto a tooltip's content was not laid out");
    for _ in 0..3 {
        both(&mut b, &mut e, "resting on the tip", Step::Tick(300.0));
    }
    println!("after resting: open {} (Boundaries), {} (Everything)", b.app.ui.tip.tip.open, e.app.ui.tip.tip.open);
    assert!(b.app.ui.tip.tip.open, "setup: the tip did not open on a rest");
    // And off it again, onto the plain label: it closes.
    both(&mut b, &mut e, "off the tip", mv(pp));
    for _ in 0..2 {
        both(&mut b, &mut e, "after leaving", Step::Nothing);
    }
    println!("after leaving: open {} (Boundaries), {} (Everything)", b.app.ui.tip.tip.open, e.app.ui.tip.tip.open);
    assert_eq!(b.app.ui.tip.tip.open, e.app.ui.tip.tip.open, "the tip's state differs between the strategies");
}
