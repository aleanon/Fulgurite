//! **`align-self`** — M64/T64.10 (`docs/plan-lss-parity.md`).
//!
//! A child's own cross alignment overrides its parent's `align` in a
//! derived row, column and stack, in `layout` (an `align-self: fill` child
//! is offered the container's cross extent as its minimum, so it stretches)
//! and in `place` (an `end` child is placed at the far edge). Its siblings
//! keep the parent's.
//!
//! **The plan's injection** is to let the stretch ignore the override: the
//! `fill` child then keeps its content height, and
//! `fill_stretches_only_that_child` fails naming it.
//!
//! Needs `rich-style`, which stores the bits, and the core's opt-in
//! `margin` feature, which honours them (`ops::HONOURS_ALIGN_SELF`: K64.2
//! fired with them on by default); `dev-shape` runs it so, and the
//! manifest refuses to build it without.

#![cfg(feature = "rich-style")]

use fulgurite::style::{Align, Fields, Length, Patch, Rule, Selector, SheetIssue, Stylesheet};
use fulgurite::widget::{Node, Widget};
use fulgurite::{Constraints, NodeState, Point, StaticTree};
use fulgurite_widgets::ops::Fixed;

#[derive(StaticTree, Default)]
#[widget(row, spacing = 4.0)]
struct Row3 {
    #[widget_id("a")]
    a: Fixed,
    #[widget_id("b")]
    b: Fixed,
    #[widget_id("c")]
    c: Fixed,
}

#[derive(StaticTree, Default)]
#[widget(column, spacing = 4.0)]
struct Col3 {
    #[widget_id("a")]
    a: Fixed,
    #[widget_id("b")]
    b: Fixed,
    #[widget_id("c")]
    c: Fixed,
}

#[derive(StaticTree, Default)]
#[widget(stack)]
struct Stack2 {
    #[widget_id("a")]
    a: Fixed,
    #[widget_id("b")]
    b: Fixed,
}

#[derive(StaticTree, Default)]
#[widget(wrap, spacing = 4.0)]
struct Wrap2 {
    #[widget_id("a")]
    a: Fixed,
    #[widget_id("b")]
    b: Fixed,
}

const OFFER: Constraints = Constraints { min_w: 0.0, max_w: 1000.0, min_h: 0.0, max_h: 1000.0 };

/// Every box 40x20 unless a later rule says otherwise, the container's
/// rule after; laid out and placed at the origin.
fn run<W: Widget + Node + Default>(sheet: &[Rule]) -> Vec<NodeState> {
    let mut ui = W::default();
    let mut styles = fulgurite::pass::default_styles(&ui);
    let mut rules = vec![Rule::new(Selector::Kind("fixed"), Patch::new().width(Length::Fixed(40.0)).height(Length::Fixed(20.0)))];
    rules.extend_from_slice(sheet);
    fulgurite::style::cascade_deep(&mut ui, Stylesheet::new(&rules), &mut styles);
    let mut st = vec![NodeState::default(); W::NODE_COUNT];
    let mut m = fulgurite::cx::BlockMetrics;
    {
        let mut cx = fulgurite::LayoutCx::new(&mut m);
        Node::layout(&mut ui, &mut cx, OFFER, &styles, &mut st, 0);
    }
    Node::place(&mut ui, Point { x: 0.0, y: 0.0 }, &styles, &mut st, 0);
    st
}

fn at<W: Widget>(wid: &str) -> usize {
    fulgurite::style::index_of_wid(W::SUB_TABLE, wid).expect("a node")
}

/// A 60 px tall row aligned `start`: `#b` with `align-self: end` sits at
/// y 40 (60 - 20), `center` at 20, and `#a` and `#c` stay at 0. A column
/// 100 px wide does the same across: x 60 and 30.
#[test]
fn align_self_overrides_the_parents_align_in_a_row_and_a_column() {
    for (a, want) in [(Align::End, 40.0), (Align::Center, 20.0), (Align::Start, 0.0)] {
        let st = run::<Row3>(&[
            Rule::new(Selector::Kind("Row3"), Patch::new().height(Length::Fixed(60.0)).align(Align::Start)),
            Rule::new(Selector::Id("b"), Patch::new().align_self(a)),
        ]);
        let y = |w| st[at::<Row3>(w)].pos.y;
        println!("row, #b align-self {a:?}: a y {}, b y {} (want {want}), c y {}", y("a"), y("b"), y("c"));
        assert_eq!((y("a"), y("b"), y("c")), (0.0, want, 0.0), "row: align-self {a:?}");
    }
    for (a, want) in [(Align::End, 60.0), (Align::Center, 30.0)] {
        let st = run::<Col3>(&[
            Rule::new(Selector::Kind("Col3"), Patch::new().width(Length::Fixed(100.0)).align(Align::Start)),
            Rule::new(Selector::Id("b"), Patch::new().align_self(a)),
        ]);
        let x = |w| st[at::<Col3>(w)].pos.x;
        println!("column, #b align-self {a:?}: a x {}, b x {} (want {want}), c x {}", x("a"), x("b"), x("c"));
        assert_eq!((x("a"), x("b"), x("c")), (0.0, want, 0.0), "column: align-self {a:?}");
    }
    // And the other way: an `end` row with one `start` child.
    let st = run::<Row3>(&[
        Rule::new(Selector::Kind("Row3"), Patch::new().height(Length::Fixed(60.0)).align(Align::End)),
        Rule::new(Selector::Id("b"), Patch::new().align_self(Align::Start)),
    ]);
    let y = |w| st[at::<Row3>(w)].pos.y;
    assert_eq!((y("a"), y("b"), y("c")), (40.0, 0.0, 40.0), "an end row's start child");
}

/// **`fill` stretches only that child**: in a 60 px `start` row whose
/// boxes shrink to their 20 px content, `#b` with `align-self: fill` is 60
/// tall and `#a` and `#c` stay 20.
#[test]
fn fill_stretches_only_that_child() {
    let st = run::<Row3>(&[
        Rule::new(Selector::Kind("Row3"), Patch::new().height(Length::Fixed(60.0)).align(Align::Start)),
        Rule::new(Selector::Kind("fixed"), Patch::new().height(Length::Shrink)),
        Rule::new(Selector::Id("b"), Patch::new().align_self(Align::Fill)),
    ]);
    let h = |w| st[at::<Row3>(w)].size.h;
    println!("row, #b align-self Fill: heights a {}, b {} (want 60), c {}", h("a"), h("b"), h("c"));
    assert!(h("a") < 60.0, "setup: #a is {} tall, so a stretch could not show", h("a"));
    assert_eq!(h("b"), 60.0, "the `fill` child #b kept its content height {} -- the stretch ignored its align-self", h("b"));
    assert_eq!((h("a"), h("c")), (h("a"), h("a")), "a sibling stretched");
    // A main-axis fill is laid out in scan 2 (`ops::round_limits`), which
    // must honour the override too.
    let st = run::<Row3>(&[
        Rule::new(Selector::Kind("Row3"), Patch::new().width(Length::Fixed(200.0)).height(Length::Fixed(60.0)).align(Align::Start)),
        Rule::new(Selector::Kind("fixed"), Patch::new().height(Length::Shrink)),
        Rule::new(Selector::Id("b"), Patch::new().width(Length::FillPortion(1)).align_self(Align::Fill)),
    ]);
    let (hb, wb) = (st[at::<Row3>("b")].size.h, st[at::<Row3>("b")].size.w);
    println!("row, #b filling the main axis and align-self Fill: b {wb}x{hb} (want 112x60)");
    assert_eq!((wb, hb), (112.0, 60.0), "the main-axis fill #b did not stretch across by its align-self");
}

/// A stack's child is aligned on both axes by its own `align-self`: in a
/// 100x100 stack aligned `start`, `#b` centred sits at (30, 40), `#a` at
/// the origin.
#[test]
fn align_self_overrides_a_stacks_align() {
    let st = run::<Stack2>(&[
        Rule::new(Selector::Kind("Stack2"), Patch::new().width(Length::Fixed(100.0)).height(Length::Fixed(100.0))),
        Rule::new(Selector::Id("b"), Patch::new().align_self(Align::Center)),
    ]);
    let (a, b) = (st[at::<Stack2>("a")].pos, st[at::<Stack2>("b")].pos);
    println!("stack: a {a:?}, b {b:?} (want 30, 40)");
    assert_eq!((a.x, a.y, b.x, b.y), (0.0, 0.0, 30.0, 40.0));
}

/// **The lint judges `align-self` by the matched node's parent**, as it
/// judges a margin: a row's child is not reported, a wrap's is, naming the
/// field; and the seeds declare the bit by axis.
#[test]
fn the_lint_judges_align_self_by_the_parent() {
    fn lint<W: Widget + Node + Default>() -> Vec<SheetIssue> {
        let sheet = [Rule::new(Selector::Id("b"), Patch::new().align_self(Align::End))];
        let mut found = Vec::new();
        fulgurite::style::lint_sheet_deep(&mut W::default(), Stylesheet::new(&sheet), &mut |f| found.push(f.issue));
        found
    }
    let (in_row, in_wrap) = (lint::<Row3>(), lint::<Wrap2>());
    println!("lint: #b in a row {in_row:?}; #b in a wrap {in_wrap:?}");
    assert!(in_row.is_empty(), "align-self on a row's child was reported: {in_row:?}");
    assert_eq!(in_wrap, [SheetIssue::Unread(Fields::ALIGN_SELF)], "align-self in a wrap was not reported");
    for (kind, reads, want) in [
        ("row", Row3::SEEDS[0].reads, true),
        ("column", Col3::SEEDS[0].reads, true),
        ("stack", Stack2::SEEDS[0].reads, true),
        ("wrap", Wrap2::SEEDS[0].reads, false),
        ("a leaf", Row3::SEEDS[1].reads, false),
    ] {
        assert_eq!(reads.contains(Fields::ALIGN_SELF), want, "{kind}: ALIGN_SELF");
    }
}
