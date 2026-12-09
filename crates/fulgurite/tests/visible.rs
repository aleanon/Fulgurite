//! What `Style::visible = false` promises, asserted against the code.
//!
//! `style.rs` documents it as: *"Set false by `Option`/`Either` and by
//! explicit hiding; a hidden subtree takes zero space and is skipped by
//! paint and hit testing."* On 2026-09-02 all three clauses were false,
//! and two independent reviewers found it before any test did:
//!
//! - no leaf read the flag (`ops.rs` had zero occurrences of it), so
//!   hiding a `Label` changed nothing at all;
//! - the derive's early-return zeroed only the container's own slot, so
//!   descendants kept the previous frame's geometry and `paint` walked
//!   straight into them — the hidden subtree stayed on screen at its old
//!   position, and the journal and audit read it too;
//! - `Patch::visible` and the cascade's write were the field's only two
//!   write paths and both had zero coverage.
//!
//! This file is the documented claim, clause by clause.
//! `docs/plan-review-fixes.md` F1.6.

use fulgurite_widgets::ops::{Fixed, Label};
use fulgurite::style::{Patch, Rule, Selector, Stylesheet};
use fulgurite::{pass, Cmd, Constraints, DisplayList, NodeState, StaticTree, Style, Widget};

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct Panel {
    #[widget_id("secret")]
    secret: Label,
    mark: Fixed,
}

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct Ui {
    #[widget_id("head")]
    head: Label,
    #[widget_id("panel")]
    panel: Panel,
}

const VIEW: Constraints = Constraints { min_w: 0.0, max_w: 400.0, min_h: 0.0, max_h: 400.0 };

struct Frame {
    ui: Ui,
    st: [NodeState; Ui::NODE_COUNT],
    list: DisplayList,
}

impl Frame {
    fn hit_at(&self, y: f32) -> Option<fulgurite::Hit> {
        pass::hit_test(&self.ui, &self.st, 2.0, y)
    }
}

/// Lay out and paint, optionally hiding one node by author id.
fn frame(hide: Option<&'static str>) -> Frame {
    let mut ui = Ui::default();
    ui.head.set("HEAD");
    ui.panel.secret.set("SECRET");
    ui.panel.mark = Fixed { w: 24.0, h: 24.0 };

    let mut styles: Vec<Style> = pass::default_styles(&ui);
    if let Some(id) = hide {
        let sheet = [Rule::new(Selector::Id(id), Patch::new().visible(false))];
        fulgurite::style::cascade(
            <Ui as Widget>::SUB_TABLE,
            <Ui as Widget>::SEEDS,
            Stylesheet::new(&sheet),
            &mut styles,
        );
    }
    let mut st = [NodeState::default(); Ui::NODE_COUNT];
    pass::layout(&mut ui, &styles, &mut st, VIEW);
    let mut list = DisplayList::new();
    pass::paint(&ui, &st, &mut list);
    Frame { ui, st, list }
}

/// Every string the frame would render.
fn texts(list: &DisplayList) -> Vec<String> {
    list.cmds
        .iter()
        .filter_map(|c| match c {
            Cmd::Text { text, .. } => Some(list.str_of(*text).to_owned()),
            _ => None,
        })
        .collect()
}

/// Total inked area — a rect or glyph run with no area draws nothing.
fn drawn_area(list: &DisplayList) -> f32 {
    list.cmds
        .iter()
        .map(|c| match c {
            Cmd::Rect { rect, .. } | Cmd::Text { rect, .. } => {
                (rect[2] - rect[0]).max(0.0) * (rect[3] - rect[1]).max(0.0)
            }
            _ => 0.0,
        })
        .sum()
}

#[test]
fn a_hidden_container_takes_zero_space() {
    let shown = frame(None);
    let hidden = frame(Some("panel"));
    assert!(shown.st[0].size.h > hidden.st[0].size.h, "the column shrank");
    assert_eq!(
        hidden.st[0].size.h,
        shown.st[1].size.h,
        "…to exactly the height of the head label alone"
    );
    assert_eq!(hidden.st[2].size, fulgurite::Size::default(), "the panel is zero-sized");
}

#[test]
fn a_hidden_container_is_skipped_by_paint_including_its_children() {
    let hidden = frame(Some("panel"));
    assert!(texts(&hidden.list).contains(&"HEAD".to_owned()), "the visible label still draws");
    assert!(
        !texts(&hidden.list).contains(&"SECRET".to_owned()),
        "the hidden child's text must not reach the screen: {:?}",
        texts(&hidden.list)
    );
    // The child `Fixed` is a rect, not text — assert on area instead.
    let shown_area = drawn_area(&frame(None).list);
    assert!(drawn_area(&hidden.list) < shown_area, "less is drawn than when shown");
}

#[test]
fn a_hidden_container_is_skipped_by_hit_testing() {
    let shown = frame(None);
    let panel_top = shown.st[2].pos.y + 1.0;
    assert!(shown.hit_at(panel_top).is_some(), "hittable when shown");

    let hidden = frame(Some("panel"));
    assert!(hidden.hit_at(panel_top).is_none(), "and not hittable when hidden");
}

#[test]
fn a_hidden_leaf_takes_zero_space_and_does_not_draw() {
    // The clause that failed hardest: no leaf read the flag, so hiding a
    // label changed literally nothing.
    let shown = frame(None);
    let hidden = frame(Some("head"));
    assert_eq!(hidden.st[1].size, fulgurite::Size::default(), "the label is zero-sized");
    assert!(hidden.st[0].size.h < shown.st[0].size.h, "and the column shrank");
    assert!(
        !texts(&hidden.list).contains(&"HEAD".to_owned()),
        "its text must not draw: {:?}",
        texts(&hidden.list)
    );
    assert!(texts(&hidden.list).contains(&"SECRET".to_owned()), "siblings are unaffected");
}

// ---- M91/T91.17: a derived enum, and a hidden child's share ----------
//
// R-macros-1, R-macros-3 (`docs/results-review-26ff183.md`). Everything
// above hides a *struct*. The enum derive never read its own `visible`,
// so only the enum's slot collapsed while its active variant was laid
// out, painted and kept as a Tab stop; and a row, a column and a flow
// counted a hidden child in their gaps and their Fill portions.

use fulgurite::style::Length;
use fulgurite_widgets::ops::Button;

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct Words {
    text: Label,
    go: Button<(), &'static str>,
}

#[derive(StaticTree)]
#[allow(dead_code)] // `Block` is never built: the active variant is the point.
enum Stage {
    Words(Words),
    Block(Fixed),
}

impl Default for Stage {
    fn default() -> Self {
        Stage::Words(Words::default())
    }
}

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct EnumUi {
    #[widget_id("stage")]
    stage: Stage,
    tail: Label,
}

fn styled<W: Widget + fulgurite::Node>(w: &mut W, sheet: &[Rule]) -> Vec<Style> {
    let mut styles: Vec<Style> = pass::default_styles(w);
    fulgurite::style::cascade(<W as Widget>::SUB_TABLE, <W as Widget>::SEEDS, Stylesheet::new(sheet), &mut styles);
    styles
}

fn laid<W: Widget + fulgurite::Node>(w: &mut W, sheet: &[Rule], view: Constraints) -> (Vec<NodeState>, Vec<Style>) {
    let styles = styled(w, sheet);
    let mut st = vec![NodeState::default(); W::NODE_COUNT];
    pass::layout(w, &styles, &mut st, view);
    (st, styles)
}

fn hide(id: &'static str) -> Rule {
    Rule::new(Selector::Id(id), Patch::new().visible(false))
}

#[test]
fn a_hidden_enum_hides_its_active_variant() {
    let make = || {
        let mut ui = EnumUi::default();
        if let Stage::Words(w) = &mut ui.stage {
            w.text.set("WORDS");
            w.go.label = "GO";
        }
        ui
    };
    let table = <EnumUi as Widget>::SUB_TABLE;
    let stage = fulgurite::style::index_of_wid(table, "stage").expect("the stage id exists");
    // `Words` is the enum's first variant, so its root is the enum's next
    // slot, its label the one after and its button the one after that.
    let button = stage + 3;
    assert!(table[button].is_focusable(), "setup: slot {button} is the variant's button");

    // Setup: shown, the variant draws its text and its button is a Tab stop.
    let mut shown = make();
    let (st, styles) = laid(&mut shown, &[], VIEW);
    let mut list = DisplayList::new();
    pass::paint(&shown, &st, &mut list);
    assert!(texts(&list).contains(&"WORDS".to_owned()), "setup: the shown variant draws");
    assert_eq!(
        pass::next_focusable_in(table, &st, &styles, None, &pass::scope_of(&None, table.len())),
        Some(button as u32),
        "setup: the shown variant's button is a Tab stop"
    );

    let mut hidden = make();
    let (st, styles) = laid(&mut hidden, &[hide("stage")], VIEW);
    let mut list = DisplayList::new();
    pass::paint(&hidden, &st, &mut list);
    println!(
        "hidden enum: own size {:?}, variant root {:?}, button {:?}, texts {:?}",
        st[stage].size,
        st[stage + 1].size,
        st[button].size,
        texts(&list)
    );
    assert_eq!(st[stage].size, fulgurite::Size::default(), "setup: the enum's own slot is hidden");
    assert!(
        !texts(&list).contains(&"WORDS".to_owned()),
        "a hidden enum's active variant still draws its text: {:?}",
        texts(&list)
    );
    assert_eq!(
        st[button].size,
        fulgurite::Size::default(),
        "a hidden enum's active variant still has geometry"
    );
    assert_eq!(
        pass::next_focusable_in(table, &st, &styles, None, &pass::scope_of(&None, table.len())),
        None,
        "a hidden enum's active variant is still a Tab stop"
    );
}

#[derive(StaticTree, Default)]
#[widget(row, spacing = 4.0)]
struct Panels {
    #[widget_id("left")]
    left: Fixed,
    #[widget_id("right")]
    right: Fixed,
}

#[test]
fn a_hidden_fill_child_leaves_its_whole_share_to_the_visible_one() {
    let wide = Constraints { min_w: 800.0, max_w: 800.0, min_h: 0.0, max_h: 100.0 };
    let fill = |id| Rule::new(Selector::Id(id), Patch::new().width(Length::FILL));
    let sheet = [fill("left"), fill("right")];
    let (st, _) = laid(&mut Panels::default(), &sheet, wide);
    assert_eq!((st[1].size.w, st[2].size.w), (398.0, 398.0), "setup: two panels share 800 less one gap");

    let hidden = [fill("left"), fill("right"), hide("right")];
    let (st, _) = laid(&mut Panels::default(), &hidden, wide);
    println!("one of two FILL panels hidden: the visible one is {} px of 800 (want 800)", st[1].size.w);
    assert_eq!(st[2].size, fulgurite::Size::default(), "setup: the right panel is hidden");
    assert_eq!(st[1].size.w, 800.0, "the hidden panel kept its Fill portion and its gap");
}

#[derive(StaticTree, Default)]
#[widget(row, spacing = 10.0)]
struct Three {
    a: Fixed,
    #[widget_id("mid")]
    b: Fixed,
    c: Fixed,
}

#[derive(StaticTree, Default)]
#[widget(wrap, spacing = 10.0)]
struct ThreeWrapped {
    a: Fixed,
    #[widget_id("mid")]
    b: Fixed,
    c: Fixed,
}

/// `kind` shrink-wraps the container, so its width is what its layout
/// counted: two 20 px children and one gap.
fn three_gap<W: Widget + fulgurite::Node>(mut w: W, name: &str, kind: &'static str) {
    let shrink = Rule::new(Selector::Kind(kind), Patch::new().width(Length::Shrink));
    let (st, _) = laid(&mut w, &[shrink, hide("mid")], VIEW);
    assert_eq!(st[2].size, fulgurite::Size::default(), "{name} setup: the middle child is hidden");
    let gap = st[3].pos.x - (st[1].pos.x + st[1].size.w);
    println!("{name}: middle of three hidden -> gap {gap} (want 10), width {} (want 50)", st[0].size.w);
    assert_eq!(gap, 10.0, "{name}: hiding the middle child doubled the gap");
    assert_eq!(st[0].size.w, 50.0, "{name}: the container still counts the hidden child's gap");
}

fn cell() -> Fixed {
    Fixed { w: 20.0, h: 20.0 }
}

#[test]
fn hiding_the_middle_of_three_in_a_row_does_not_double_the_gap() {
    three_gap(Three { a: cell(), b: cell(), c: cell() }, "row", "Three");
}

#[test]
fn hiding_the_middle_of_three_in_a_wrap_does_not_double_the_gap() {
    three_gap(ThreeWrapped { a: cell(), b: cell(), c: cell() }, "wrap", "ThreeWrapped");
}

#[derive(StaticTree, Default)]
#[widget(grid, columns = 2, spacing = 10.0)]
struct GridOfThree {
    a: Fixed,
    #[widget_id("mid")]
    b: Fixed,
    c: Fixed,
}

/// A grid leaves a hidden cell out of its columns: the cell after it
/// takes its place, as CSS's `display: none` does in a grid.
#[test]
fn a_grid_gives_a_hidden_cells_column_to_the_next_cell() {
    let (st, _) = laid(&mut GridOfThree { a: cell(), b: cell(), c: cell() }, &[hide("mid")], VIEW);
    assert_eq!(st[2].size, fulgurite::Size::default(), "setup: the middle cell is hidden");
    println!("grid, middle of three hidden: c at {:?} (want x 30, y 0)", st[3].pos);
    assert_eq!((st[3].pos.x, st[3].pos.y), (30.0, 0.0), "the hidden cell kept its grid column");
}

#[derive(StaticTree, Default)]
#[widget(row, spacing = 10.0)]
struct ThreeWithEither {
    a: Fixed,
    #[widget_id("mid")]
    b: fulgurite::Either<Fixed, Fixed>,
    c: Fixed,
}

/// **The kind that does not honour `visible` keeps its gap.** An
/// `Either`'s own node ignores it (`Style::visible`'s rustdoc), so its
/// branch is still drawn; a row that closed the gap anyway would draw the
/// next child over it. `ops::takes_space` reads the kind's seed for this.
#[test]
fn an_either_styled_hidden_still_draws_so_it_keeps_its_gap() {
    let mut w = ThreeWithEither { a: cell(), b: fulgurite::Either::new(cell(), cell()), c: cell() };
    let shrink = Rule::new(Selector::Kind("ThreeWithEither"), Patch::new().width(Length::Shrink));
    let (st, _) = laid(&mut w, &[shrink, hide("mid")], VIEW);
    assert_eq!(st[3].size.w, 20.0, "setup: the Either's branch is still laid out");
    let branch_end = st[3].pos.x + st[3].size.w;
    let c = st[st.len() - 1];
    println!("either styled hidden: branch ends at {branch_end}, next child at {} (want {})", c.pos.x, branch_end + 10.0);
    assert_eq!(c.pos.x, branch_end + 10.0, "the row closed the gap over an Either that still draws");
    assert_eq!(st[0].size.w, 80.0, "the row's width lost the Either's gap");
}

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct WithButton {
    #[widget_id("go")]
    go: Button<(), &'static str>,
    tail: Label,
}

/// **A hidden button draws nothing** — M91, R-close-3. Found by
/// `style_reads.rs`'s subtree check (R-macros-2): `Button::paint` drew its
/// measured label whatever its box, so a button styled hidden was 0x0 and
/// still painted "GO" at its position, over whatever the column put there.
#[test]
fn a_hidden_button_does_not_draw_its_label() {
    let make = || {
        let mut w = WithButton::default();
        w.go.label = "GO";
        w.tail.set("TAIL");
        w
    };
    let mut shown = make();
    let (st, _) = laid(&mut shown, &[], VIEW);
    let mut list = DisplayList::new();
    pass::paint(&shown, &st, &mut list);
    assert!(texts(&list).contains(&"GO".to_owned()), "setup: the shown button draws its label");

    let mut hidden = make();
    let (st, _) = laid(&mut hidden, &[hide("go")], VIEW);
    let mut list = DisplayList::new();
    pass::paint(&hidden, &st, &mut list);
    println!("hidden button: size {:?}, texts {:?}", st[1].size, texts(&list));
    assert_eq!(st[1].size, fulgurite::Size::default(), "setup: the button is hidden");
    assert!(texts(&list).contains(&"TAIL".to_owned()), "setup: its sibling still draws");
    assert!(
        !texts(&list).contains(&"GO".to_owned()),
        "a hidden button still draws its label: {:?}",
        texts(&list)
    );
}
