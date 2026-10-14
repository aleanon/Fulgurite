//! M27/T27.8 — `#[widget(wrap)]` and `#[widget(grid, columns = N)]`.
//!
//! A fourth and fifth container mode, and **one lowering, not two**: a
//! grid is a wrap whose line break is a *count* instead of a width, and
//! everything else — measuring loosely, accumulating a line, carrying
//! the tallest child down — is identical. Two lowerings would have been
//! two places for the cross-axis arithmetic to disagree.
//!
//! The property that matters and is easy to get wrong: **`place` must
//! produce the same lines `layout` did.** `place` has no `LayoutCx` and
//! re-runs the break test against the sizes already in `NodeState`; if
//! the two ever disagreed, children would be drawn outside the box their
//! container reported.

use fulgurite::prelude::*;
use fulgurite_widgets::prelude::*;
use fulgurite::widget::Node;
use fulgurite::{Constraints, NodeState, Point};

/// A fixed box, so every size in these tests is exact rather than
/// font-dependent.
fn cell(w: f32, h: f32) -> Fixed {
    Fixed { w, h }
}

#[derive(StaticTree, Default)]
#[widget(wrap, spacing = 10.0)]
struct Wrapped {
    #[widget_id("a")]
    a: Fixed,
    #[widget_id("b")]
    b: Fixed,
    #[widget_id("c")]
    c: Fixed,
    #[widget_id("d")]
    d: Fixed,
}

#[derive(StaticTree, Default)]
#[widget(grid, columns = 2, spacing = 10.0)]
struct Grid2 {
    #[widget_id("a")]
    a: Fixed,
    #[widget_id("b")]
    b: Fixed,
    #[widget_id("c")]
    c: Fixed,
    #[widget_id("d")]
    d: Fixed,
}

fn lay<W: Widget + Node + Default>(w: &mut W, max_w: f32) -> Vec<NodeState> {
    let styles = fulgurite::pass::default_styles(w);
    let mut st = vec![NodeState::default(); <W as Widget>::NODE_COUNT];
    let view = Constraints { min_w: 0.0, max_w, min_h: 0.0, max_h: 400.0 };
    let mut m = fulgurite::cx::BlockMetrics;
    {
        let mut cx = fulgurite::LayoutCx::new(&mut m);
        Node::layout(w, &mut cx, view, &styles, &mut st, 0);
    }
    Node::place(w, Point { x: 0.0, y: 0.0 }, &styles, &mut st, 0);
    st
}

/// Four 60 px cells with 10 px gaps in a 200 px box: 60,70,70 fits three
/// (60 + 10 + 60 + 10 + 60 = 200), so the fourth wraps.
#[test]
fn a_wrap_breaks_the_line_when_the_next_child_would_not_fit() {
    let mut w = Wrapped {
        a: cell(60.0, 20.0),
        b: cell(60.0, 20.0),
        c: cell(60.0, 20.0),
        d: cell(60.0, 20.0),
    };
    let st = lay(&mut w, 200.0);
    let y: Vec<f32> = (1..=4).map(|k| st[k].pos.y).collect();
    assert_eq!(
        (y[0], y[1], y[2]), (0.0, 0.0, 0.0),
        "the first three should share a line: {y:?}"
    );
    assert_eq!(y[3], 30.0, "the fourth should be on the next line (20 tall + 10 gap): {y:?}");
    let x: Vec<f32> = (1..=4).map(|k| st[k].pos.x).collect();
    assert_eq!(x, vec![0.0, 70.0, 140.0, 0.0], "x positions are {x:?}");
    // And the container reports a box that holds them.
    assert_eq!(st[0].size.h, 50.0, "two lines of 20 with a 10 gap is 50, got {}", st[0].size.h);
}

/// **The container's reported size contains its children.** This is the
/// property a `place` that disagreed with `layout` would break, and it
/// cannot be checked by looking at either one alone.
#[test]
fn every_child_lands_inside_the_box_the_container_reported() {
    let mut w = Wrapped {
        a: cell(90.0, 20.0),
        b: cell(90.0, 30.0),
        c: cell(90.0, 20.0),
        d: cell(90.0, 20.0),
    };
    let st = lay(&mut w, 200.0);
    let box_ = fulgurite::ops::rect_of(&st[0]);
    for (k, child) in st.iter().enumerate().take(5).skip(1) {
        let r = fulgurite::ops::rect_of(child);
        assert!(
            r[0] >= box_[0] - 0.01 && r[1] >= box_[1] - 0.01
                && r[2] <= box_[2] + 0.01 && r[3] <= box_[3] + 0.01,
            "child {k} at {r:?} escapes its container {box_:?}"
        );
    }
    // The tallest child on a line sets that line's height: 30, not 20.
    assert_eq!(st[3].pos.y, 40.0, "the second line starts at {} — 30 + 10", st[3].pos.y);
}

/// A grid breaks on the **count**, whatever the width allows.
#[test]
fn a_grid_breaks_every_n_children_however_wide_the_box() {
    let mut g = Grid2 {
        a: cell(20.0, 20.0),
        b: cell(20.0, 20.0),
        c: cell(20.0, 20.0),
        d: cell(20.0, 20.0),
    };
    // 2000 px wide: a wrap would put all four on one line.
    let st = lay(&mut g, 2000.0);
    let y: Vec<f32> = (1..=4).map(|k| st[k].pos.y).collect();
    assert_eq!(
        y, vec![0.0, 0.0, 30.0, 30.0],
        "a 2-column grid in a 2000 px box put its children at {y:?} — \
         a wrap would have read [0, 0, 0, 0]"
    );
}

/// And the same grid in a *narrow* box keeps its columns rather than
/// wrapping early — the other direction, which a width-based break
/// would fail.
#[test]
fn a_grid_keeps_its_columns_in_a_narrow_box() {
    let mut g = Grid2 {
        a: cell(60.0, 20.0),
        b: cell(60.0, 20.0),
        c: cell(60.0, 20.0),
        d: cell(60.0, 20.0),
    };
    let st = lay(&mut g, 80.0);
    let y: Vec<f32> = (1..=4).map(|k| st[k].pos.y).collect();
    assert_eq!(
        y, vec![0.0, 0.0, 30.0, 30.0],
        "the grid wrapped on width instead of on its column count: {y:?}"
    );
}

/// A hit reaches the child under the point, including one on a wrapped
/// line — which a walk that stopped at the first line would miss.
#[test]
fn a_hit_finds_a_child_on_the_second_line() {
    let mut w = Wrapped {
        a: cell(60.0, 20.0),
        b: cell(60.0, 20.0),
        c: cell(60.0, 20.0),
        d: cell(60.0, 20.0),
    };
    let st = lay(&mut w, 200.0);
    let hit = Node::hit(&w, &st, 0, 10.0, 35.0).expect("nothing under the second line");
    assert_eq!(hit.node, 4, "the point landed on node {}, not the fourth child", hit.node);
}

// ---- M57/A19: a grid's columns line up; a wrap's lines follow `align` --

#[derive(StaticTree, Default)]
#[widget(grid, columns = 3, spacing = 10.0)]
struct Grid3 {
    a: Fixed,
    b: Fixed,
    c: Fixed,
    d: Fixed,
    e: Fixed,
    f: Fixed,
}

/// **Unequal cells, the case `Grid2` above never built** — its cells were
/// all equal, and so were the showcase demo's badges, which is how a grid
/// whose column x depended on the cells before it on the line shipped
/// (`docs/widget-audit.md`, Grid). Widths 20/60/40 over 50/10/30: every
/// cell in column k must share an x, and the grid is as wide as its
/// columns.
#[test]
fn a_grid_of_unequal_cells_keeps_its_columns() {
    let mut g = Grid3 {
        a: cell(20.0, 10.0),
        b: cell(60.0, 10.0),
        c: cell(40.0, 10.0),
        d: cell(50.0, 10.0),
        e: cell(10.0, 10.0),
        f: cell(30.0, 10.0),
    };
    let st = lay(&mut g, 400.0);
    let xs: Vec<f32> = (1..=6).map(|k| st[k].pos.x).collect();
    println!("cell x: {xs:?}");
    for c in 0..3 {
        assert_eq!(xs[c], xs[c + 3], "column {c}: row 1 at x {}, row 2 at x {}", xs[c], xs[c + 3]);
    }
    // Columns 50, 60, 40 wide and two 10 px gaps: the last column ends at
    // 170 in both rows. (The container itself fills its offer.)
    assert_eq!(st[3].pos.x + 40.0, 170.0, "the third column does not end where the columns do");
}

#[derive(StaticTree, Default)]
#[widget(wrap, spacing = 10.0)]
struct Centred {
    a: Fixed,
    b: Fixed,
}

/// And a wrap follows `align`: centred, a 90 px line sits in the middle of
/// a 200 px box. It was always packed from the left, which put the
/// showcase's wrap demo 31 px off-centre.
#[test]
fn a_centred_wrap_centres_its_lines() {
    let mut w = Centred { a: cell(40.0, 10.0), b: cell(40.0, 10.0) };
    let mut styles = fulgurite::pass::default_styles(&w);
    styles[0].align = fulgurite::Align::Center;
    styles[0].width = fulgurite::Length::Fixed(200.0);
    let mut st = vec![NodeState::default(); <Centred as Widget>::NODE_COUNT];
    let view = Constraints { min_w: 0.0, max_w: 400.0, min_h: 0.0, max_h: 400.0 };
    let mut m = fulgurite::cx::BlockMetrics;
    let mut cx = fulgurite::LayoutCx::new(&mut m);
    Node::layout(&mut w, &mut cx, view, &styles, &mut st, 0);
    Node::place(&mut w, Point::default(), &styles, &mut st, 0);
    println!("line starts at {} in a {} px box", st[1].pos.x, st[0].size.w);
    assert_eq!(st[1].pos.x, 55.0, "a 90 px centred line in 200 px starts at 55");
}

// ---- M91/T91.20, R-macros-7: an empty column takes no gap -------------

#[derive(StaticTree, Default)]
#[widget(grid, columns = 3, spacing = 8.0)]
struct Spaced3 {
    a: Fixed,
    b: Fixed,
    c: Fixed,
}

/// **`place` must skip the gap after an empty column, as `layout` does.**
/// `layout` sizes a grid from its non-empty columns and their gaps; `place`
/// added a gap after every column, so 0/50/50 at spacing 8 put the last
/// column's end at 116 in a grid 108 wide, outside its own box.
#[test]
fn a_grid_with_an_empty_column_places_its_cells_inside_its_box() {
    let mut g = Spaced3 { a: cell(0.0, 10.0), b: cell(50.0, 10.0), c: cell(50.0, 10.0) };
    let mut styles = fulgurite::pass::default_styles(&g);
    styles[0].width = fulgurite::Length::Shrink;
    let mut st = vec![NodeState::default(); <Spaced3 as Widget>::NODE_COUNT];
    let view = Constraints { min_w: 0.0, max_w: 400.0, min_h: 0.0, max_h: 400.0 };
    let mut m = fulgurite::cx::BlockMetrics;
    let mut cx = fulgurite::LayoutCx::new(&mut m);
    Node::layout(&mut g, &mut cx, view, &styles, &mut st, 0);
    Node::place(&mut g, Point::default(), &styles, &mut st, 0);
    let end = st[3].pos.x + st[3].size.w;
    println!("0/50/50 at spacing 8: grid {} wide, last column ends at {end}, cells at {:?}", st[0].size.w, [st[1].pos.x, st[2].pos.x, st[3].pos.x]);
    assert_eq!(st[0].size.w, 108.0, "setup: the grid is two 50 px columns and one gap wide");
    assert!(end <= st[0].size.w, "the last column ends at {end}, past the grid's {} px", st[0].size.w);
    assert_eq!((st[2].pos.x, st[3].pos.x), (0.0, 58.0), "the non-empty columns are not where layout counted them");
}
