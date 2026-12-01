//! **`justify-content` and the line gap** — M64/T64.9
//! (`docs/plan-lss-parity.md`).
//!
//! A derived row or column spreads the main-axis space its children leave
//! free by its [`Justify`]; a wrap or grid leaves its [`LineGap`] between
//! lines, `spacing` staying the gap along one. Every position below is
//! computed by hand in the comment beside it, and printed beside what the
//! layout answered.
//!
//! **The plan's injection** is to distribute before a `Fill` child takes its
//! share: a row with a fill has no free space, so its children must sit
//! where `Start` puts them whatever the justify
//! (`a_fill_child_leaves_nothing_to_justify`).
//!
//! Needs `rich-style`, which stores the two bytes (`ops::HONOURS_JUSTIFY`);
//! a build without it lays every row out as `Start`.

#![cfg(feature = "rich-style")]

use fulgurite::style::{Edges, Fields, Justify, Length, Patch, Rule, Selector, Style, Stylesheet};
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
#[widget(wrap, spacing = 4.0)]
struct Wrap3 {
    #[widget_id("a")]
    a: Fixed,
    #[widget_id("b")]
    b: Fixed,
    #[widget_id("c")]
    c: Fixed,
}

#[derive(StaticTree, Default)]
#[widget(grid, columns = 2, spacing = 4.0)]
struct Grid3 {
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

const OFFER: Constraints = Constraints { min_w: 0.0, max_w: 1000.0, min_h: 0.0, max_h: 1000.0 };

/// `ui` laid out with every box 40x20 and `sheet` after, placed at the
/// origin: its states.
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

/// The main-axis starts of `#a`, `#b` and `#c`.
fn starts<W: Widget>(st: &[NodeState], row: bool) -> [f32; 3] {
    ["a", "b", "c"].map(|w| {
        let p = st[at::<W>(w)].pos;
        if row {
            p.x
        } else {
            p.y
        }
    })
}

fn close(a: [f32; 3], b: [f32; 3]) -> bool {
    a.iter().zip(b).all(|(x, y)| (x - y).abs() < 0.01)
}

/// A row 216 px wide with 10 px of padding on the left and 6 on the right:
/// a 200 px content box, three 40 px boxes and two 4 px gaps, so 72 px free.
#[test]
fn each_justify_places_a_row_where_the_hand_computation_does() {
    let pad = Patch::new().width(Length::Fixed(216.0)).padding(Edges { left: 10.0, right: 6.0, top: 0.0, bottom: 0.0 });
    let cases = [
        (Justify::Start, [10.0, 54.0, 98.0]),
        // 72 / 2 = 36 before the first.
        (Justify::Center, [46.0, 90.0, 134.0]),
        (Justify::End, [82.0, 126.0, 170.0]),
        // 72 / 2 = 36 more in each gap.
        (Justify::SpaceBetween, [10.0, 90.0, 170.0]),
        // 72 / 3 = 24 around each: 12 before the first, 24 more per gap.
        (Justify::SpaceAround, [22.0, 90.0, 158.0]),
        // 72 / 4 = 18 at both ends and in each gap.
        (Justify::SpaceEvenly, [28.0, 90.0, 152.0]),
    ];
    for (j, want) in cases {
        let st = run::<Row3>(&[Rule::new(Selector::Kind("Row3"), pad.justify(j))]);
        let got = starts::<Row3>(&st, true);
        println!("row {j:?}: x {got:?}, hand-computed {want:?}");
        assert!(close(got, want), "row justify {j:?}: x {got:?}, want {want:?}");
        assert_eq!(st[0].size.w, 216.0, "setup: the row is not its fixed width");
    }
}

/// A column 120 px tall: three 20 px boxes and two 4 px gaps, 52 px free.
#[test]
fn each_justify_places_a_column_where_the_hand_computation_does() {
    let tall = Patch::new().height(Length::Fixed(120.0));
    let third = 52.0 / 3.0;
    let cases = [
        (Justify::Start, [0.0, 24.0, 48.0]),
        (Justify::Center, [26.0, 50.0, 74.0]),
        (Justify::End, [52.0, 76.0, 100.0]),
        (Justify::SpaceBetween, [0.0, 50.0, 100.0]),
        (Justify::SpaceAround, [third / 2.0, third / 2.0 + 24.0 + third, third / 2.0 + 48.0 + 2.0 * third]),
        (Justify::SpaceEvenly, [13.0, 50.0, 87.0]),
    ];
    for (j, want) in cases {
        let st = run::<Col3>(&[Rule::new(Selector::Kind("Col3"), tall.justify(j))]);
        let got = starts::<Col3>(&st, false);
        println!("column {j:?}: y {got:?}, hand-computed {want:?}");
        assert!(close(got, want), "column justify {j:?}: y {got:?}, want {want:?}");
    }
}

/// **A fill takes the free space first** — the plan's injection target. In a
/// 200 px row, `#b` filling takes 200 - 80 - 8 = 112 px, so nothing is free
/// and every justify places the three where `Start` does.
#[test]
fn a_fill_child_leaves_nothing_to_justify() {
    let want = [0.0, 44.0, 160.0];
    for j in Justify::ALL {
        let st = run::<Row3>(&[
            Rule::new(Selector::Kind("Row3"), Patch::new().width(Length::Fixed(200.0)).justify(j)),
            Rule::new(Selector::Id("b"), Patch::new().width(Length::FillPortion(1))),
        ]);
        let got = starts::<Row3>(&st, true);
        let b = st[at::<Row3>("b")].size.w;
        println!("row with a fill, {j:?}: x {got:?} (b {b} px wide), want {want:?}");
        assert_eq!(b, 112.0, "setup: #b did not fill");
        assert!(close(got, want), "justify {j:?} moved a row whose fill left no space: x {got:?}, want {want:?}");
    }
}

/// A hidden child takes no share of the spread and no gap: with `#b`
/// hidden, two 40 px boxes and one gap leave 200 - 84 = 116 px, so `Center`
/// starts `#a` at 58 and `#c` at 102.
#[test]
fn a_hidden_child_is_left_out_of_the_spread() {
    let st = run::<Row3>(&[
        Rule::new(Selector::Kind("Row3"), Patch::new().width(Length::Fixed(200.0)).justify(Justify::Center)),
        Rule::new(Selector::Id("b"), Patch::new().visible(false)),
    ]);
    let (a, c) = (st[at::<Row3>("a")].pos.x, st[at::<Row3>("c")].pos.x);
    println!("hidden #b, Center: a at {a}, c at {c} (want 58, 102)");
    assert_eq!((a, c), (58.0, 102.0));
}

/// **The line gap moves the second line and not the first item.** A 100 px
/// wrap holds `#a` and `#b` on its first line (40 + 4 + 40) and `#c` on the
/// second: 24 px down by `spacing`, 35 with a 15 px line gap; `#b` stays 44
/// px along its line, because `spacing` is still the gap there. A grid of two
/// columns breaks at the same place.
#[test]
fn the_line_gap_moves_the_second_line_and_not_the_first() {
    fn check<W: Widget + Node + Default>(kind: &'static str) {
        let base = Patch::new().width(Length::Fixed(100.0));
        let before = run::<W>(&[Rule::new(Selector::Kind(kind), base)]);
        let after = run::<W>(&[Rule::new(Selector::Kind(kind), base.line_gap(15.0))]);
        let p = |st: &[NodeState], w: &str| st[at::<W>(w)].pos;
        println!(
            "{kind}: #c at y {} -> {} (want 24 -> 35); #a {:?} -> {:?}; #b x {} -> {}; height {} -> {} (want 44 -> 55)",
            p(&before, "c").y,
            p(&after, "c").y,
            p(&before, "a"),
            p(&after, "a"),
            p(&before, "b").x,
            p(&after, "b").x,
            before[0].size.h,
            after[0].size.h,
        );
        assert_eq!((p(&before, "c").y, p(&after, "c").y), (24.0, 35.0), "{kind}: the second line");
        assert_eq!(p(&before, "a"), p(&after, "a"), "{kind}: the first item moved");
        assert_eq!((p(&before, "b").x, p(&after, "b").x), (44.0, 44.0), "{kind}: the gap along a line moved");
        assert_eq!((before[0].size.h, after[0].size.h), (44.0, 55.0), "{kind}: the flow's height");
    }
    check::<Wrap3>("Wrap3");
    check::<Grid3>("Grid3");
}

/// `0px` is a gap, not "as `spacing`": the second line sits directly under
/// the first.
#[test]
fn a_zero_line_gap_is_a_gap_of_zero() {
    let st = run::<Wrap3>(&[Rule::new(Selector::Kind("Wrap3"), Patch::new().width(Length::Fixed(100.0)).line_gap(0.0))]);
    assert_eq!(st[at::<Wrap3>("c")].pos.y, 20.0);
}

/// The derived kinds declare what they honour: a row and a column the
/// justify, a wrap and a grid the line gap, a stack neither
/// (`style_reads.rs` measures every kind against its mask).
#[test]
fn the_derived_seeds_declare_the_two_bits_by_axis() {
    let r = |s: &[fulgurite::style::Seed]| s[0].reads;
    for (kind, reads, j, g) in [
        ("row", r(Row3::SEEDS), true, false),
        ("column", r(Col3::SEEDS), true, false),
        ("wrap", r(Wrap3::SEEDS), false, true),
        ("grid", r(Grid3::SEEDS), false, true),
        ("stack", r(Stack2::SEEDS), false, false),
    ] {
        assert_eq!(reads.contains(Fields::JUSTIFY), j, "{kind}: JUSTIFY");
        assert_eq!(reads.contains(Fields::LINE_GAP), g, "{kind}: LINE_GAP");
    }
    // And a stored byte is a byte: every justify round-trips through `Style`.
    for j in Justify::ALL {
        let mut s = Style::default();
        Patch::new().justify(j).apply_to(&mut s, &fulgurite::style::Palette::LIGHT);
        assert_eq!(s.arrange.justify(), j);
    }
}
