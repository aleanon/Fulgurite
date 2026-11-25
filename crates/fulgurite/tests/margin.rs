//! **Margin is space the parent leaves around a child** — M63/T63.2
//! (`docs/plan-style-capabilities.md` §2.2, §8.3 item 15).
//!
//! A derived `row`, `column`, `wrap`, `grid` and `stack` each reserve a
//! child's margin, and place the child inside it; the child's own box is
//! unchanged, so it still lies inside its parent and **a click in the
//! margin reaches the parent**. The plan's injection is to offset the child
//! by its margin without the parent reserving it: the child then overlaps
//! the sibling after it, and every case below fails by the overlap, printed
//! in px² beside its bound of 0.
//!
//! Also here: a `Fill` child's share is its margin box, a hidden child
//! takes no margin, a repeater row's inner margin is honoured, a negative
//! margin is repaired and reported (`W1012`), and the sheet lint judges a
//! margin by the matched node's parent (`W1010`).

use fulgurite::display::{Cmd, Color, DisplayList};
use fulgurite::repeat::Repeat;
use fulgurite::style::{Edges, Fields, Length, Patch, Rule, Selector, SheetIssue, Style, Stylesheet};
use fulgurite::widget::{Node, Widget};
use fulgurite::{Constraints, Either, NodeState, Point, StaticTree};
use fulgurite_widgets::ops::Fixed;

/// Three 40x20 boxes in a row, the middle one `#b`.
#[derive(StaticTree, Default)]
#[widget(row, spacing = 0.0)]
struct Row3 {
    #[widget_id("a")]
    a: Fixed40,
    #[widget_id("b")]
    b: Fixed40,
    #[widget_id("c")]
    c: Fixed40,
}

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct Col3 {
    #[widget_id("a")]
    a: Fixed40,
    #[widget_id("b")]
    b: Fixed40,
    #[widget_id("c")]
    c: Fixed40,
}

#[derive(StaticTree, Default)]
#[widget(wrap, spacing = 0.0)]
struct Wrap3 {
    #[widget_id("a")]
    a: Fixed40,
    #[widget_id("b")]
    b: Fixed40,
    #[widget_id("c")]
    c: Fixed40,
}

/// Two columns: `a b` over `c`, so the margin moves `b` along its line and
/// `c` onto the line below.
#[derive(StaticTree, Default)]
#[widget(grid, columns = 2, spacing = 0.0)]
struct Grid3 {
    #[widget_id("a")]
    a: Fixed40,
    #[widget_id("b")]
    b: Fixed40,
    #[widget_id("c")]
    c: Fixed40,
}

#[derive(StaticTree, Default)]
#[widget(stack)]
struct Stack2 {
    #[widget_id("a")]
    a: Fixed40,
    #[widget_id("b")]
    b: Fixed40,
}

/// Every box is 40x20, from the sheet's first rule ([`run`]).
type Fixed40 = Fixed;

const MARGIN: Edges = Edges { left: 5.0, right: 6.0, top: 7.0, bottom: 8.0 };

fn offer(w: f32, h: f32) -> Constraints {
    Constraints { min_w: 0.0, max_w: w, min_h: 0.0, max_h: h }
}

/// `ui` laid out under `limits` with `sheet` and placed at the origin: its
/// styles and states.
fn run<W: Widget + Node>(ui: &mut W, limits: Constraints, sheet: &[Rule]) -> (Vec<Style>, Vec<NodeState>) {
    let mut styles = fulgurite::pass::default_styles(ui);
    // Containers shrink to their content, so a reserved margin shows in
    // their size; every box is 40x20.
    // The caller's `*` rules go before the kind rule, for the cascade's
    // specificity order.
    let any = |r: &&Rule| matches!(r.selector, Selector::Any);
    let mut rules = vec![Rule::new(Selector::Any, Patch::new().width(Length::Shrink).height(Length::Shrink))];
    rules.extend(sheet.iter().filter(any));
    rules.push(Rule::new(Selector::Kind("fixed"), Patch::new().width(Length::Fixed(40.0)).height(Length::Fixed(20.0))));
    rules.extend(sheet.iter().filter(|r| !any(r)));
    fulgurite::style::cascade_deep(ui, Stylesheet::new(&rules), &mut styles);
    let mut st = vec![NodeState::default(); W::NODE_COUNT];
    let mut m = fulgurite::cx::BlockMetrics;
    {
        let mut cx = fulgurite::LayoutCx::new(&mut m);
        Node::layout(ui, &mut cx, limits, &styles, &mut st, 0);
    }
    Node::place(ui, Point { x: 0.0, y: 0.0 }, &styles, &mut st, 0);
    (styles, st)
}

fn at<W: Widget>(wid: &str) -> usize {
    fulgurite::style::index_of_wid(W::SUB_TABLE, wid).expect("a node")
}

fn rect(s: &NodeState) -> [f32; 4] {
    [s.pos.x, s.pos.y, s.pos.x + s.size.w, s.pos.y + s.size.h]
}

/// The area two rects share.
fn overlap(a: [f32; 4], b: [f32; 4]) -> f32 {
    (a[2].min(b[2]) - a[0].max(b[0])).max(0.0) * (a[3].min(b[3]) - a[1].max(b[1])).max(0.0)
}

/// The three boxes of `W`, `#b` styled with [`MARGIN`]: every pair's
/// overlap summed with the area of `#b` outside the container, the root's
/// size, and `#b`'s box.
fn three<W: Widget + Node + Default>(b: Patch) -> (f32, (f32, f32), [f32; 4]) {
    let mut ui = W::default();
    let (_, st) = run(&mut ui, offer(500.0, 400.0), &[Rule::new(Selector::Id("b"), b)]);
    let r: Vec<[f32; 4]> = ["a", "b", "c"].iter().map(|w| rect(&st[at::<W>(w)])).collect();
    // What of `#b` lies outside the container: the other way a margin that
    // was not reserved shows, where no sibling follows on its line.
    let area = (r[1][2] - r[1][0]) * (r[1][3] - r[1][1]);
    let outside = area - overlap(r[1], rect(&st[0]));
    let o = overlap(r[0], r[1]) + overlap(r[1], r[2]) + overlap(r[0], r[2]) + outside;
    (o, (st[0].size.w, st[0].size.h), r[1])
}

/// **Every flow container reserves the margin** — the plan's gate. `b` sits
/// inset by its left and top margin, nothing overlaps, and the container
/// grows by exactly the margin.
fn reserves<W: Widget + Node + Default>(name: &str, grow: (f32, f32), b_at: (f32, f32)) {
    let (o0, size0, b0) = three::<W>(Patch::new());
    let (o, size, b) = three::<W>(Patch::new().margin(MARGIN));
    println!(
        "{name}: overlap and overrun {o} px² (bound 0); size {size0:?} -> {size:?} (grows by {grow:?}); #b at ({}, {}) (want {b_at:?})",
        b[0], b[1]
    );
    assert_eq!(o0, 0.0, "{name}: setup: the boxes overlap with no margin");
    assert_eq!(b[2] - b[0], b0[2] - b0[0], "{name}: the margin changed #b's own width");
    assert_eq!(b[3] - b[1], b0[3] - b0[1], "{name}: the margin changed #b's own height");
    assert_eq!(o, 0.0, "{name}: #b overlaps its siblings or leaves its parent by {o} px²: its margin was not reserved");
    assert_eq!((size.0 - size0.0, size.1 - size0.1), grow, "{name}: the container did not grow by the margin");
    assert_eq!((b[0], b[1]), b_at, "{name}: #b is not inset by its margin");
}

#[test]
fn a_row_reserves_a_childs_margin() {
    reserves::<Row3>("row", (11.0, 15.0), (45.0, 7.0));
}

#[test]
fn a_column_reserves_a_childs_margin() {
    reserves::<Col3>("column", (11.0, 15.0), (5.0, 27.0));
}

#[test]
fn a_wrap_reserves_a_childs_margin() {
    reserves::<Wrap3>("wrap", (11.0, 15.0), (45.0, 7.0));
}

#[test]
fn a_grid_reserves_a_childs_margin() {
    // `b`'s column widens by 11 and its line deepens by 15; `c` moves down.
    reserves::<Grid3>("grid", (11.0, 15.0), (45.0, 7.0));
}

/// **A stack insets a child inside the box its children share**: `#b`'s
/// margin moves it, and grows the stack by it, while `#a` stays at the
/// origin. A stack's children overlap by design, so this checks the inset.
#[test]
fn a_stack_insets_a_child_by_its_margin() {
    let mut ui = Stack2::default();
    let (_, st) = run(&mut ui, offer(500.0, 400.0), &[Rule::new(Selector::Id("b"), Patch::new().margin(MARGIN))]);
    let (a, b) = (rect(&st[at::<Stack2>("a")]), rect(&st[at::<Stack2>("b")]));
    println!("stack: #a {a:?}, #b {b:?}, stack {:?}", st[0].size);
    assert_eq!(a, [0.0, 0.0, 40.0, 20.0], "#a moved");
    assert_eq!(b, [5.0, 7.0, 45.0, 27.0], "#b is not inset by its margin");
    assert_eq!((st[0].size.w, st[0].size.h), (51.0, 35.0), "the stack did not reserve #b's margin");
    // A `Fill` child fills the shared box less its margin.
    let fill = Patch::new().margin(MARGIN).width(Length::FILL).height(Length::FILL);
    let sheet = [Rule::new(Selector::Any, Patch::new()), Rule::new(Selector::Id("b"), fill)];
    let mut ui = Stack2::default();
    let (_, st) = run(&mut ui, Constraints { min_w: 200.0, max_w: 200.0, min_h: 100.0, max_h: 100.0 }, &sheet);
    let b = rect(&st[at::<Stack2>("b")]);
    println!("stack, Fill #b in 200x100: {b:?}");
    assert_eq!(b, [5.0, 7.0, 194.0, 92.0], "a Fill child of a stack does not fill the box less its margin");
}

/// **A `Fill` child's share is its margin box**: in a 200 px row, a `Fill`
/// child with 10 px each side is 180 wide at x = 10.
#[test]
fn a_fill_childs_share_includes_its_margin() {
    let sheet = [
        Rule::new(Selector::Id("b"), Patch::new().width(Length::FILL).margin(Edges { left: 10.0, right: 10.0, top: 0.0, bottom: 0.0 })),
    ];
    let mut ui = Row3::default();
    let (_, st) = run(&mut ui, Constraints { min_w: 200.0, max_w: 200.0, min_h: 0.0, max_h: 100.0 }, &sheet);
    let b = rect(&st[at::<Row3>("b")]);
    let c = rect(&st[at::<Row3>("c")]);
    println!("Fill #b in a 200 px row: {b:?}, #c {c:?}");
    assert_eq!((b[0], b[2] - b[0]), (50.0, 100.0), "the Fill child's share did not leave its margin");
    assert_eq!(c[0], 160.0, "#c does not follow #b's right margin");
}

/// **A cross-`Fill` child is stretched to its container less its margin**:
/// a column's `place` stretches a `Fill`-width child to the column's
/// settled width, 40 here (its other two boxes), and the margin must come
/// off that, or the child is 40 wide at x = 10 and overruns the column.
#[test]
fn a_cross_fill_child_is_stretched_less_its_margin() {
    let side = Edges { left: 10.0, right: 10.0, top: 0.0, bottom: 0.0 };
    let sheet = [Rule::new(Selector::Id("b"), Patch::new().width(Length::FILL).margin(side))];
    let mut ui = Col3::default();
    let (_, st) = run(&mut ui, offer(500.0, 400.0), &sheet);
    let b = rect(&st[at::<Col3>("b")]);
    println!("a Fill-width #b in a 40 px column: {b:?}, the column {:?}", st[0].size);
    assert_eq!(st[0].size.w, 40.0, "setup: the column is not as wide as its fixed boxes");
    assert_eq!(b, [10.0, 20.0, 30.0, 40.0], "a cross-Fill child was not stretched to the column less its margin");
}

/// **A hidden child takes no margin**, as it takes no gap.
#[test]
fn a_hidden_child_takes_no_margin() {
    let (_, size0, _) = three::<Row3>(Patch::new().visible(false));
    let (_, size, _) = three::<Row3>(Patch::new().visible(false).margin(MARGIN));
    println!("row with #b hidden: {size0:?} without a margin, {size:?} with one");
    assert_eq!(size, size0, "a hidden child's margin was reserved");
}

/// **A click in the margin reaches the parent**, a click on the child the
/// child: the margin is the parent's space, and the child's box is its own.
#[test]
fn a_click_in_the_margin_reaches_the_parent() {
    let sheet = [
        Rule::new(Selector::Any, Patch::new().background(Color(10, 10, 10, 255))),
        Rule::new(Selector::Id("b"), Patch::new().margin(MARGIN)),
    ];
    let mut ui = Row3::default();
    let (_, st) = run(&mut ui, offer(500.0, 400.0), &sheet);
    let b = at::<Row3>("b");
    let hit = |x: f32, y: f32| fulgurite::pass::hit_test(&ui, &st, x, y).map(|h| h.node as usize);
    // Inside #b's left margin (x 40..45), and inside #b itself.
    let (in_margin, inside) = (hit(42.0, 10.0), hit(50.0, 10.0));
    println!("hit at (42, 10): {in_margin:?}; at (50, 10): {inside:?} (#b is {b}, the row 0)");
    assert_eq!(inside, Some(b), "setup: a click on #b does not reach it");
    assert_eq!(in_margin, Some(0), "a click in #b's margin did not reach the row");
}

// ---- a repeater's row ------------------------------------------------------

#[derive(StaticTree, Default)]
#[widget(row, spacing = 0.0)]
struct Item {
    #[widget_id("first")]
    first: Fixed40,
    #[widget_id("cell")]
    cell: Fixed40,
}

fn bind(_: &mut Item, _: usize, _: &()) {}

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct List {
    #[widget_id("list")]
    list: Repeat<Item, ()>,
}

/// The x of every rect painted in `cell`'s colour, in a repeater whose
/// row's `#cell` is styled by `patch`.
fn cell_xs(patch: Patch) -> Vec<f32> {
    let mut ui = List { list: Repeat::new(3, 30.0, bind) };
    let sheet = [
        Rule::new(Selector::Id("list"), Patch::new().width(Length::Fixed(300.0)).height(Length::Fixed(90.0))),
        Rule::new(Selector::Id("cell"), patch.color(Color(200, 0, 0, 255))),
    ];
    let (_, st) = run(&mut ui, offer(960.0, 400.0), &sheet);
    let mut list = DisplayList::new();
    Node::paint(&ui, &st, 0, &mut list);
    list.cmds
        .iter()
        .filter_map(|c| match c {
            Cmd::Rect { rect, color, .. } if *color == Color(200, 0, 0, 255) => Some(rect[0]),
            _ => None,
        })
        .collect()
}

/// **A margin inside a row template is honoured**: the template is a
/// derived row like any other. (A margin on the template's *root* is not:
/// a repeater lays its rows at a fixed stride, and the lint says so.)
#[test]
fn a_repeater_rows_inner_margin_is_honoured() {
    let (free, held) = (cell_xs(Patch::new()), cell_xs(Patch::new().margin_left(9.0)));
    println!("a repeater row's #cell x: {free:?} without a margin, {held:?} with margin-left 9");
    assert_eq!(free.len(), 3, "setup: {} cells painted, not 3", free.len());
    assert!(free.iter().all(|x| *x == 40.0), "setup: the cell is not after the first box");
    assert!(held.iter().all(|x| *x == 49.0), "a repeater row's cell ignored its margin: {held:?}");
}

// ---- the repair and the lint ----------------------------------------------

/// **A negative margin is repaired to 0 and reported**: §2.2's Rust half.
#[test]
fn a_negative_margin_is_repaired_and_reported() {
    let p = Patch::new().margin_left(-4.0);
    let mut fields = Vec::new();
    p.repairs(&mut |r| fields.push((r.field, r.value())));
    println!("margin-left -4: repairs {fields:?}; needs_repair {}", p.needs_repair());
    assert_eq!(fields, [("margin", -4.0)], "a negative margin was not reported");
    assert!(p.needs_repair());
    let (_, size0, _) = three::<Row3>(Patch::new());
    let (o, size, _) = three::<Row3>(p);
    assert_eq!((o, size), (0.0, size0), "a negative margin was applied");
    // And good input is accepted.
    let mut none = 0;
    Patch::new().margin(MARGIN).repairs(&mut |_| none += 1);
    assert_eq!(none, 0, "a good margin was reported");
    let mut big = Vec::new();
    Patch::new().margin_top(300.0).repairs(&mut |r| big.push(r.value()));
    assert_eq!(big, [300.0], "a margin past 255 px was not reported");
}

/// A row beside an `Either`, a container that does **not** honour margins:
/// it lays its showing side out as it was offered.
#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct Mixed {
    #[widget_id("row")]
    row: Row3,
    #[widget_id("either")]
    either: Either<Fixed, Fixed>,
}

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct Lone {
    #[widget_id("either")]
    either: Either<Fixed, Fixed>,
}

fn lint<W: Widget + Node + Default>(sel: Selector) -> Vec<SheetIssue> {
    let sheet = [Rule::new(sel, Patch::new().margin(MARGIN))];
    let mut found = Vec::new();
    fulgurite::style::lint_sheet_deep(&mut W::default(), Stylesheet::new(&sheet), &mut |f| found.push(f.issue));
    found
}

/// **The lint judges a margin by the matched node's parent** (`W1010`): a
/// child of a derived row or column is not reported, and a box whose parent
/// is an `Either` is, with `Fields::MARGIN` named. A rule matching both
/// kinds of node is read by some, so it is not reported.
#[test]
fn the_lint_judges_a_margin_by_the_parent() {
    let (in_row, in_column) = (lint::<Mixed>(Selector::Id("b")), lint::<Mixed>(Selector::Id("row")));
    let (under_either, some) = (lint::<Lone>(Selector::Kind("fixed")), lint::<Mixed>(Selector::Kind("fixed")));
    println!(
        "lint: #b in a row {in_row:?}; #row in a column {in_column:?}; \
         `fixed` under an Either alone {under_either:?}; `fixed` in a row and under an Either {some:?}"
    );
    assert!(in_row.is_empty(), "a margin on a derived row's child was reported: {in_row:?}");
    assert!(in_column.is_empty(), "a margin on a derived column's child was reported: {in_column:?}");
    assert_eq!(under_either, [SheetIssue::Unread(Fields::MARGIN)], "a margin under a container that ignores it was not reported");
    assert!(some.is_empty(), "a margin read by some matched node's parent was reported: {some:?}");
}
