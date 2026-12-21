//! M25/T25.2: the sheet lint, in both directions.
//!
//! Every firing case has a quiet twin that differs in the one thing the
//! lint keys on, so a lint that fired on everything would fail as surely
//! as one that fired on nothing.

extern crate alloc;

use fulgurite_widgets::ops::{Fixed, Label};
use fulgurite::repeat::Repeat;
use fulgurite::style::{lint_sheet_deep, Fields, SheetFinding, SheetIssue, Stylesheet};
use fulgurite::{Color, Length, Patch, Rule, Selector, StaticTree};
use fulgurite_widgets::{CheckBox};

#[derive(StaticTree, Default)]
#[widget(column, spacing = 4.0)]
struct Ui {
    #[widget_id("title")]
    title: Label,
    #[widget_id("agree")]
    agree: CheckBox<()>,
    /// A control that paints no border: a track and a thumb. A `CheckBox`
    /// was this test's until M104/T104.4 (#3), when the toggles began to
    /// stroke their border in their own shape.
    #[widget_id("level")]
    level: fulgurite_widgets::slider::Slider<()>,
    /// A control that paints a border.
    #[widget_id("field")]
    field: fulgurite_widgets::input::TextInput<alloc::string::String>,
    /// A kind that exists only in an arena's template: a rule for it
    /// matches, even though the main table has no `fixed`. Named since
    /// M62/T62.6, so a chain can cross from it into the template.
    #[widget_id("rows")]
    rows: Repeat<Fixed, ()>,
    /// A control that paints text and does not read `line_height`
    /// (M80/T80.2): its label is one centred line.
    #[widget_id("go")]
    go: fulgurite_widgets::ops::Button<(), alloc::string::String>,
    /// A surface that paints a fill under its background (M82/T82.3).
    #[widget_id("card")]
    card: fulgurite_widgets::surface::Card<Fixed>,
}

fn bind(_: &mut Fixed, _: usize, _: &()) {}

fn lint(sheet: &[Rule]) -> Vec<SheetFinding> {
    let mut ui = Ui { rows: Repeat::new(3, 10.0, bind), ..Default::default() };
    let mut out = Vec::new();
    lint_sheet_deep(&mut ui, Stylesheet::new(sheet), &mut |f| out.push(f));
    println!("{sheet:?}\n  -> {out:?}");
    out
}

const INK: Color = Color(20, 20, 20, 255);

#[test]
fn a_kind_spelled_like_a_struct_matches_nothing() {
    let found = lint(&[Rule::new(Selector::Kind("Label"), Patch::new().color(INK))]);
    assert_eq!(found, vec![SheetFinding { rule: 0, issue: SheetIssue::Unmatched }]);
}

#[test]
fn the_same_kind_spelled_as_the_tree_spells_it_is_quiet() {
    assert!(lint(&[Rule::new(Selector::Kind("label"), Patch::new().color(INK))]).is_empty());
}

#[test]
fn an_id_nothing_carries_matches_nothing() {
    let found = lint(&[
        Rule::new(Selector::Id("titel"), Patch::new().color(INK)),
        Rule::new(Selector::Id("title"), Patch::new().color(INK)),
    ]);
    assert_eq!(found, vec![SheetFinding { rule: 0, issue: SheetIssue::Unmatched }]);
}

#[test]
fn a_field_the_matched_kind_never_reads_is_reported_and_one_it_reads_is_not() {
    let found = lint(&[
        Rule::new(Selector::Kind("checkbox"), Patch::new().font_weight(700.0)),
        Rule::new(Selector::Kind("checkbox"), Patch::new().width(Length::Fixed(30.0))),
    ]);
    assert_eq!(
        found,
        vec![SheetFinding { rule: 0, issue: SheetIssue::Unread(Fields::FONT_WEIGHT) }],
        "a checkbox paints no text, so its font_weight is a no-op; its width is not"
    );
}

#[test]
fn only_the_unread_part_of_a_rule_is_reported() {
    let found = lint(&[Rule::new(
        Selector::Kind("checkbox"),
        Patch::new().font_weight(700.0).width(Length::Fixed(30.0)),
    )]);
    assert_eq!(
        found,
        vec![SheetFinding { rule: 0, issue: SheetIssue::Unread(Fields::FONT_WEIGHT) }]
    );
}

#[test]
fn a_kind_found_only_in_an_arena_template_matches() {
    assert!(
        lint(&[Rule::new(Selector::Kind("fixed"), Patch::new().color(INK))]).is_empty(),
        "a repeater's row kind is reachable by a rule, so the lint must see it"
    );
}

/// M25/T25.11: a role sets the field it resolves into, so it is judged as
/// that field. `Fixed` reads `color` and not `background`, so the same
/// kind gives both the firing case and its quiet twin.
#[test]
fn a_role_is_linted_as_the_field_it_sets() {
    use fulgurite::style::Role;
    let found = lint(&[
        Rule::new(Selector::Kind("fixed"), Patch::new().background_role(Role::Surface)),
        Rule::new(Selector::Kind("fixed"), Patch::new().color_role(Role::Text)),
    ]);
    assert_eq!(
        found,
        vec![SheetFinding { rule: 0, issue: SheetIssue::Unread(Fields::BACKGROUND) }],
        "a `Fixed` paints no background, so a background role on one is a no-op; its colour role is not"
    );
}

#[test]
fn any_always_matches() {
    assert!(lint(&[Rule::new(Selector::Any, Patch::new().width(Length::FILL))]).is_empty());
}

/// **A border rule is a rule like any other** (M27/T27.11).
///
/// `Style` gained `border_width` and `border_color` in T27.1 and
/// `Patch::fields` never learned about them, so a rule that set *only* a
/// border reported the empty set — and the lint's whole claim, "no rule
/// in this sheet is a no-op", was silently false for every border rule
/// in it.
///
/// Both directions, because a `Fields` bit that is always set is as
/// useless as one never set. **Which control goes in which direction
/// was measured, not assumed**: the first version of this pair had them
/// the other way round, on the reasoning that a text label is plain and
/// a checkbox has a box around it.
/// `fulgurite-widgets/tests/style_reads.rs` probes every kind's
/// output field by field and says otherwise — a `Label` paints
/// `ops::border` when a rule gives it one. A `CheckBox` drew a body and a
/// mark and no border until M104/T104.4 (#3); a `Slider` draws a track and
/// a thumb and none, so it carries this direction now.
#[test]
fn a_border_rule_on_a_node_that_draws_none_is_a_finding() {
    let found = lint(&[Rule::new(
        Selector::Id("level"),
        Patch::new().border_width(2).border_color(INK),
    )]);
    assert_eq!(
        found,
        vec![SheetFinding { rule: 0, issue: SheetIssue::Unread(Fields::BORDER) }],
        "a border on a `Slider`, which paints none"
    );
    // And the toggle that used to carry it is quiet now (M104/T104.4).
    let found = lint(&[Rule::new(
        Selector::Id("agree"),
        Patch::new().border_width(2).border_color(INK),
    )]);
    assert!(found.is_empty(), "a border on a `CheckBox`, which strokes one since T104.4: {found:?}");
}

#[test]
fn a_border_rule_on_a_node_that_draws_one_is_quiet() {
    assert!(
        lint(&[Rule::new(
            Selector::Id("field"),
            Patch::new().border_width(2).border_color(INK),
        )])
        .is_empty(),
        "a border on a control that paints one"
    );
}

/// **A line height on a node that does not read it is reported** —
/// M80/T80.2. `Label`, `TextArea` and `RichText` declare
/// `Fields::LINE_HEIGHT`; a `Button` paints one centred line and does
/// not, so the same rule on it is a no-op the lint names.
#[test]
fn a_line_height_on_a_button_is_reported_and_on_a_label_is_not() {
    let found = lint(&[
        Rule::new(Selector::Id("go"), Patch::new().line_height(1.5)),
        Rule::new(Selector::Id("title"), Patch::new().line_height(1.5)),
    ]);
    assert_eq!(
        found,
        vec![SheetFinding { rule: 0, issue: SheetIssue::Unread(Fields::LINE_HEIGHT) }],
        "a line height on a `Button` is a no-op; on a `Label` it is not"
    );
}

/// **An alignment on an editable text is reported, and on a label is
/// not** — M63/T63.3. Of text, `Label` and (M104/T104.3) `Button` declare
/// `Fields::TEXT_ALIGN`: a
/// `TextInput` places its caret and its selection from each line's start,
/// so aligning its glyphs would draw the caret beside them, and the rule is
/// the no-op the lint names rather than a misplaced caret.
///
/// *Injection:* `TextInput`'s seed declaring the bit: the finding is gone.
#[test]
fn an_alignment_on_a_text_input_is_reported_and_on_a_label_is_not() {
    let found = lint(&[
        Rule::new(Selector::Id("field"), Patch::new().text_align(fulgurite::style::TextAlign::Center)),
        Rule::new(Selector::Id("title"), Patch::new().text_align(fulgurite::style::TextAlign::Center)),
    ]);
    assert_eq!(
        found,
        vec![SheetFinding { rule: 0, issue: SheetIssue::Unread(Fields::TEXT_ALIGN) }],
        "an alignment on a `TextInput` is a no-op; on a `Label` it is not"
    );
}

/// **A fill on a node that does not paint one is reported** — M82/T82.3.
/// `Card` calls `ops::fill` and declares `Fields::BACKGROUND_FILL`; a
/// `CheckBox` draws a body and a mark, calls neither `ops::border` nor
/// `ops::fill`, and does not, so the same rule on it is a no-op the lint
/// names.
#[test]
fn a_fill_on_a_checkbox_is_reported_and_on_a_card_is_not() {
    let on_card = lint(&[Rule::new(Selector::Id("card"), Patch::new().background_fill(1))]);
    println!("on the card: {} finding(s) (bound 0)", on_card.len());
    assert!(on_card.is_empty(), "a fill on a `Card` is read: {on_card:?}");
    let found = lint(&[Rule::new(Selector::Id("agree"), Patch::new().background_fill(1))]);
    println!("on the checkbox: {found:?}");
    assert_eq!(
        found,
        vec![SheetFinding { rule: 0, issue: SheetIssue::Unread(Fields::BACKGROUND_FILL) }],
        "a fill on a `CheckBox` is a no-op the lint must name"
    );
}

/// **A transition on a node with no shade to move is reported** —
/// M86/T86.1. `Button` declares a hover and a press shade, and so
/// `Fields::TRANSITION`; a `Fixed` declares neither, so a
/// `transition-duration` on it moves nothing and the lint names it.
///
/// Not a `Label`, which the plan named: a `Label` declares
/// `Fields::HOVER_DIM` (it shades through `record_painted`, and its
/// hovered bit flips like any table node's), so by the plan's own seed
/// rule it declares `Fields::TRANSITION` and honours one
/// (`docs/plan-transitions.md`, "What building found").
#[test]
fn a_transition_on_a_button_is_quiet_and_on_a_fixed_is_reported() {
    let on_button = lint(&[Rule::new(Selector::Id("go"), Patch::new().transition_ms(150))]);
    println!("on the button: {} finding(s) (bound 0)", on_button.len());
    assert!(on_button.is_empty(), "a transition on a `Button` is read: {on_button:?}");
    let found = lint(&[Rule::new(Selector::Kind("fixed"), Patch::new().transition_ms(150))]);
    println!("on a fixed: {found:?}");
    assert_eq!(
        found,
        vec![SheetFinding { rule: 0, issue: SheetIssue::Unread(Fields::TRANSITION) }],
        "a transition on a `Fixed` is a no-op the lint must name"
    );
}

/// M91, R-macros-6: a stack offers every child the same box and never
/// reads `spacing`. One seed mask served every derived mode, so a spacing
/// rule on a stack drew no W1010; a row's twin rule is quiet.
#[derive(StaticTree, Default)]
#[widget(stack)]
struct Layers {
    under: Fixed,
    over: Fixed,
}

#[derive(StaticTree, Default)]
#[widget(row, spacing = 0.0)]
struct Strip {
    a: Fixed,
    b: Fixed,
}

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct Modes {
    layers: Layers,
    strip: Strip,
}

#[test]
fn a_spacing_rule_on_a_stack_is_reported_and_on_a_row_is_not() {
    let mut ui = Modes::default();
    let sheet = [
        Rule::new(Selector::Kind("Layers"), Patch::new().spacing(12.0)),
        Rule::new(Selector::Kind("Strip"), Patch::new().spacing(12.0)),
    ];
    let mut found = Vec::new();
    lint_sheet_deep(&mut ui, Stylesheet::new(&sheet), &mut |f| found.push(f));
    println!("{found:?}");
    assert_eq!(
        found,
        vec![SheetFinding { rule: 0, issue: SheetIssue::Unread(Fields::SPACING) }],
        "a stack's spacing is a no-op and a row's is not"
    );
}

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct Stacked {
    a: Fixed,
    b: Fixed,
}

/// M91, R-core-style-3: a negative spacing is repaired to 0, as a negative
/// padding edge is, so no child is placed outside its parent. The cascade
/// checked spacing for finiteness only.
#[test]
fn a_negative_spacing_is_repaired_so_no_child_leaves_its_parent() {
    let mut ui = Stacked { a: Fixed { w: 40.0, h: 20.0 }, b: Fixed { w: 40.0, h: 20.0 } };
    let sheet = [Rule::new(Selector::Kind("Stacked"), Patch::new().spacing(-50.0))];
    let mut found = Vec::new();
    lint_sheet_deep(&mut ui, Stylesheet::new(&sheet), &mut |f| found.push(f));
    let mut styles = fulgurite::pass::default_styles(&ui);
    fulgurite::style::cascade(
        <Stacked as fulgurite::Widget>::SUB_TABLE,
        <Stacked as fulgurite::Widget>::SEEDS,
        Stylesheet::new(&sheet),
        &mut styles,
    );
    let mut st = [fulgurite::NodeState::default(); 3];
    let view = fulgurite::Constraints { min_w: 0.0, max_w: 200.0, min_h: 0.0, max_h: 200.0 };
    fulgurite::pass::layout(&mut ui, &styles, &mut st, view);
    let (parent, b) = (st[0], st[2]);
    println!(
        "spacing -50: cascaded {}, findings {found:?}, b at y {} in a parent [{}, {}]",
        styles[0].spacing,
        b.pos.y,
        parent.pos.y,
        parent.pos.y + parent.size.h
    );
    assert!(
        found.iter().any(|f| matches!(f.issue, SheetIssue::Repaired(r) if r.field == "spacing")),
        "a negative spacing was not reported as repaired: {found:?}"
    );
    assert_eq!(styles[0].spacing, 0.0, "a negative spacing reached the node's style");
    assert!(b.pos.y >= parent.pos.y, "the second child is placed above its parent");
}

/// M62/T62.5: a compound whose parts never meet on one node is unmatched,
/// though each part names a node — `include_lss!` checks each name, not
/// that they co-occur, and leaves this to the lint
/// (`docs/lss-selectors-decision.md` §1.3). Its quiet twin is the same
/// compound on a node that has both.
#[test]
fn a_compound_whose_parts_never_meet_is_unmatched_and_one_that_does_is_quiet() {
    use fulgurite::style::{Complex, Simple};
    const TITLE_CHECKBOX: Selector = Selector::Complex(&Complex::new(&[Simple::Kind("checkbox"), Simple::Id("title")], &[]));
    const TITLE_LABEL: Selector = Selector::Complex(&Complex::new(&[Simple::Kind("label"), Simple::Id("title")], &[]));
    let found = lint(&[Rule::new(TITLE_CHECKBOX, Patch::new().color(INK))]);
    assert_eq!(found, vec![SheetFinding { rule: 0, issue: SheetIssue::Unmatched }]);
    assert!(lint(&[Rule::new(TITLE_LABEL, Patch::new().color(INK))]).is_empty());
}

/// M62/T62.6: a chain that crosses from the main table into a template
/// matches, so the lint is quiet on it — the lint visits an arena's nodes
/// below their owner, as the arena cascade does — and a chain whose
/// ancestor is nowhere is still `Unmatched`.
#[test]
fn a_chain_into_a_template_is_quiet_and_one_from_nowhere_is_unmatched() {
    use fulgurite::style::{Complex, Simple, Step};
    const CHILD: Selector = Selector::Complex(&Complex::new(&[Simple::Kind("fixed")], &[Step::child(&[Simple::Id("rows")])]));
    const DESC: Selector = Selector::Complex(&Complex::new(&[Simple::Kind("fixed")], &[Step::descendant(&[Simple::Id("rows")])]));
    const NOWHERE: Selector =
        Selector::Complex(&Complex::new(&[Simple::Kind("fixed")], &[Step::descendant(&[Simple::Id("nothere")])]));
    let w = Patch::new().width(Length::Fixed(10.0));
    let found = lint(&[Rule::new(CHILD, w), Rule::new(DESC, w), Rule::new(NOWHERE, w)]);
    assert_eq!(found, vec![SheetFinding { rule: 2, issue: SheetIssue::Unmatched }], "only `#nothere fixed` matches nothing");
}

/// **M62/T62.7a**: a state rule that matches only inside a row template
/// styles nothing — the arena cascade meets no state, because a template's
/// style is every row's — so the lint counts no arena match for it, and
/// reports it `Unmatched` (`W1010`). The build-time refusal cannot see this
/// one: its subject is a kind. On the main table a state rule is a match,
/// whatever the pointer is doing, since it can hold.
///
/// **M64/T64.15 narrowed it**: `:hovered` or `:selected` on a repeater's
/// template *root* is a row rule, which gives the rows their look, so it is
/// a match — and it reaches a row with its colours alone, so a `width` in it
/// is `Unread`. `:pressed` there is still `Unmatched`, and so is a row state
/// on a template node below the root.
#[test]
fn a_state_rule_matching_only_inside_a_template_is_unmatched() {
    use fulgurite::style::{Complex, Fields, Simple, StateSet, Step};
    const ROW_PRESSED: Selector = Selector::Complex(&Complex::new(
        &[Simple::Kind("fixed"), Simple::State(StateSet::PRESSED)],
        &[Step::child(&[Simple::Id("rows")])],
    ));
    const ROW_HOVERED: Selector = Selector::Complex(&Complex::new(
        &[Simple::Kind("fixed"), Simple::State(StateSet::HOVERED)],
        &[Step::child(&[Simple::Id("rows")])],
    ));
    const ROW: Selector = Selector::Complex(&Complex::new(&[Simple::Kind("fixed")], &[Step::child(&[Simple::Id("rows")])]));
    const CARD_HOVERED: Selector = Selector::Complex(&Complex::new(
        &[Simple::Kind("fixed"), Simple::State(StateSet::HOVERED)],
        &[Step::descendant(&[Simple::Id("card")])],
    ));
    let w = Patch::new().width(Length::Fixed(10.0));
    // Setup: without the state, the template's rule matches its rows.
    assert!(lint(&[Rule::new(ROW, w)]).is_empty(), "setup: `#rows > fixed` reaches the template");
    let found = lint(&[Rule::new(ROW_PRESSED, w), Rule::new(CARD_HOVERED, w)]);
    assert_eq!(
        found,
        vec![SheetFinding { rule: 0, issue: SheetIssue::Unmatched }],
        "`#rows > fixed:pressed` matches only inside a template and must be reported; `#card fixed:hovered`, on the main table, must not"
    );
    // M64/T64.15: the row rule is a match, and its width is unread.
    let found = lint(&[Rule::new(ROW_HOVERED, w)]);
    assert_eq!(found, vec![SheetFinding { rule: 0, issue: SheetIssue::Unread(Fields::WIDTH) }], "a row rule's width");
    // Its colours are read as the root reads them: a `Fixed` paints its
    // colour and no background.
    assert!(lint(&[Rule::new(ROW_HOVERED, Patch::new().color(INK))]).is_empty(), "a row rule's colour is read");
    assert_eq!(
        lint(&[Rule::new(ROW_HOVERED, Patch::new().background(INK))]),
        vec![SheetFinding { rule: 0, issue: SheetIssue::Unread(Fields::BACKGROUND) }],
        "a background on a root that paints none"
    );
}

/// **An opacity rule is judged by whether the build applies one** —
/// M63/T63.4: under the opt-in `opacity` every kind that stamps its state
/// reads it (`Seed::new` declares it), so a rule on a label is quiet; in
/// any other build it is stored and never painted, so the same rule is
/// `W1010`, margin's off case (T63.2). `cargo test` runs the off leg and
/// `dev-shape` the on leg, so each direction is checked in one build.
///
/// *Injection*: `Fields::OPACITY_HONOURED` as `Fields::OPACITY` in every
/// build — the off leg's finding is gone.
#[test]
fn an_opacity_rule_is_reported_where_the_build_does_not_apply_one() {
    let found = lint(&[Rule::new(Selector::Id("title"), Patch::new().opacity(0.5))]);
    let applied = fulgurite::ops::HONOURS_OPACITY;
    println!("opacity applied in this build: {applied}; findings {found:?}");
    if applied {
        assert!(found.is_empty(), "an opacity on a label was reported where the build applies one: {found:?}");
    } else {
        assert_eq!(
            found,
            vec![SheetFinding { rule: 0, issue: SheetIssue::Unread(Fields::OPACITY) }],
            "an opacity the build stores and never paints was not reported"
        );
    }
}

/// **An arena owner with no rows still shows the lint its template** —
/// M96/T96.14 (`docs/plan-review-fixes-c2108d4e.md`, R-j-style-2).
///
/// `List::arena_mut` began with `items.first()?`, left over from the
/// template-instance era M26/T26.10 removed: an empty list answered no
/// arena, so a rule styling its rows was reported `Unmatched` (W1010) at
/// startup, when such lists are usually empty, and stayed reported after
/// rows arrived — while `include_lss!` accepted the same rule through
/// `ARENA_NAMES`. Each owner is linted empty and with one row, and both
/// must agree; the one-row leg is the setup check that the rule reaches the
/// template at all. The family is every `fn arena_mut`: since M97/T97.14
/// `fulgurite-widgets/tests/arena_owners.rs` builds every owner empty and
/// filled, `arena_count` judged too, and since M98/T98.8 the parsed source
/// index (`tools/source-index`) holds that sweep to every owner in the
/// source, however its impl is spelled.
#[test]
fn an_arena_owner_with_no_rows_still_shows_its_template() {
    use fulgurite::hatch::List;

    #[derive(StaticTree, Default)]
    #[widget(column, spacing = 0.0)]
    struct WithList {
        list: List<Fixed>,
    }
    #[derive(StaticTree, Default)]
    #[widget(column, spacing = 0.0)]
    struct WithRepeat {
        rows: Repeat<Fixed, ()>,
    }
    fn run<W: fulgurite::Widget>(mut ui: W, sheet: &[Rule]) -> Vec<SheetFinding> {
        let mut out = Vec::new();
        lint_sheet_deep(&mut ui, Stylesheet::new(sheet), &mut |f| out.push(f));
        out
    }
    let rule = [Rule::new(Selector::Kind("fixed"), Patch::new().color(INK))];
    let cases: [(&str, Vec<SheetFinding>, Vec<SheetFinding>); 2] = [
        (
            "List",
            run(WithList { list: List::new(Vec::new()) }, &rule),
            run(WithList { list: List::new(vec![Fixed::default()]) }, &rule),
        ),
        (
            "Repeat",
            run(WithRepeat { rows: Repeat::new(0, 10.0, bind) }, &rule),
            run(WithRepeat { rows: Repeat::new(1, 10.0, bind) }, &rule),
        ),
    ];
    for (name, empty, one) in &cases {
        println!("{name}: empty {empty:?}, one row {one:?}");
        assert!(one.is_empty(), "setup: a `{name}` with one row shows its template to the lint");
        assert!(empty.is_empty(), "an empty `{name}` hid its template from the lint: {empty:?}");
    }
}
