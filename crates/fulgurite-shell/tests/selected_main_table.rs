//! **`:selected` styles no main-table node** — M94/T94.4
//! (`docs/plan-review-fixes-282f4ac4.md`), closing R-h-style-1
//! (`docs/results-review-282f4ac4.md`).
//!
//! `StateSet::SELECTED` is a row's state (M64/T64.15,
//! `docs/lss-selectors-decision.md` §7): held only on a `Repeat`'s template
//! root, in the walks that resolve its row looks. `Interaction::holds`
//! tested the input states, the widget states and `:hovered` and counted
//! any other bit as met, so `label:selected` turned every main-table label
//! its colour for good, from a hand-built rule, from a run-time `.lss` and
//! from `include_lss!` alike.
//!
//! Both directions: the main-table label keeps its own colour, and the
//! same rules still give a `Repeat`'s selected row its look. Each prints
//! the colours it read.

use fulgurite::display::{Cmd, Color};
use fulgurite::hatch::List;
use fulgurite::repeat::Repeat;
use fulgurite::style::{Complex, Patch, Rule, Selector, Simple, StateSet};
use fulgurite::{App as DeriveApp, StaticTree};
use fulgurite_shell::Host;
use fulgurite_widgets::ops::Label;

/// The review's tree: a `List` of labels (an arena, so `include_lss!`'s
/// tree check has a template to accept the rule against) and a title on
/// the main table.
#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct Ui {
    list: List<Label>,
    #[widget_id("title")]
    title: Label,
}

#[derive(DeriveApp, Default)]
struct App {
    #[tree]
    ui: Ui,
}

const RED: Color = Color(255, 0, 0, 255);
const GREEN: Color = Color(0, 255, 0, 255);

const LABEL_SELECTED: Complex = Complex::new(&[Simple::Kind("label"), Simple::State(StateSet::SELECTED)], &[]);
const BY_HAND: &[Rule] = &[Rule::new(Selector::Complex(&LABEL_SELECTED), Patch::new().color(RED))];
/// `label:selected { color: #00ff00; }`, through the compile-time reader:
/// the sheet `include_lss!`'s own accepting case pins.
const COMPILED: &[Rule] = fulgurite::include_lss!(Ui, "../../fulgurite-macros/tests/ui-lss/pass_selected_kind.lss");

fn texts(list: &fulgurite::display::DisplayList) -> Vec<(String, Color)> {
    list.cmds
        .iter()
        .filter_map(|c| match c {
            Cmd::Text { text, color, .. } => Some((list.str_of(*text).to_string(), *color)),
            _ => None,
        })
        .collect()
}

/// The title's text colour under `sheet`, in a tree that has no `Repeat`.
fn title_colour(sheet: &[Rule]) -> Color {
    let mut h: Host<App> = Host::new(App::default(), 300, 200);
    h.app.ui.title = Label::new("Title");
    h.set_stylesheet(sheet);
    h.pump();
    let drawn = texts(&h.list);
    let title = drawn.iter().find(|(t, _)| t == "Title").unwrap_or_else(|| panic!("setup: no title drawn in {drawn:?}"));
    title.1
}

#[test]
fn a_selected_rule_styles_no_main_table_label() {
    let plain = title_colour(&[]);
    let runtime = fulgurite_shell::lss::load_str("t.lss", "label:selected { color: #ff0000; }", None).unwrap();
    let mut wrong = Vec::new();
    for (how, sheet, bad) in [("hand-built", BY_HAND, RED), ("run-time .lss", &runtime[..], RED), ("include_lss!", COMPILED, GREEN)] {
        let got = title_colour(sheet);
        println!("{how}: `label:selected` -> title painted {got:?} (no sheet: {plain:?}; the rule's colour {bad:?})");
        if got != plain {
            wrong.push(how);
        }
    }
    assert!(wrong.is_empty(), "a `:selected` rule styled a main-table label: {wrong:?}");
}

/// The other direction: a row of a `Repeat` whose template root is a
/// label, the same `label:selected` rule, and the title beside it.
#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct RowsUi {
    #[widget_id("title")]
    title: Label,
    #[widget_id("list")]
    list: Repeat<Label<String>, ()>,
}

#[derive(DeriveApp, Default)]
struct RowsApp {
    #[tree]
    ui: RowsUi,
}

fn bind(l: &mut Label<String>, i: usize, _: &()) {
    fulgurite::bind::format_into(l, format_args!("row {i}"));
}

#[test]
fn the_same_rule_still_gives_a_selected_row_its_look() {
    let mut app = RowsApp::default();
    app.ui.title = Label::new("Title");
    app.ui.list = Repeat::new(4, 20.0, bind);
    app.ui.list.current = Some(2);
    let mut h: Host<RowsApp> = Host::new(app, 300, 200);
    h.set_stylesheet(BY_HAND);
    h.pump();
    h.pump();
    let drawn = texts(&h.list);
    println!("drawn: {drawn:?}");
    let red: Vec<&str> = drawn.iter().filter(|(_, c)| *c == RED).map(|(t, _)| t.as_str()).collect();
    assert_eq!(red, vec!["row 2"], "the selected row alone takes the `:selected` rule's colour");
}

/// The lint's side of the same rule: `W1010` counted every state as met on
/// a main-table node, so a `label:selected` that only main-table labels
/// could meet was a match. Now it is reported unmatched, and the same rule
/// beside a `Repeat<Label>` is not.
#[test]
fn the_lint_reports_a_selected_rule_no_row_meets() {
    use fulgurite::style::{lint_sheet_deep, SheetIssue, Stylesheet};
    let mut ui = Ui::default();
    let mut found = Vec::new();
    lint_sheet_deep(&mut ui, Stylesheet::new(BY_HAND), &mut |f| found.push(f.issue));
    println!("no row template: {found:?}");
    assert_eq!(found, vec![SheetIssue::Unmatched], "W1010 counted `label:selected` met on a main-table label");
    let mut rows = RowsUi { list: Repeat::new(4, 20.0, bind), ..RowsUi::default() };
    let mut found = Vec::new();
    lint_sheet_deep(&mut rows, Stylesheet::new(BY_HAND), &mut |f| found.push(f.issue));
    println!("beside a Repeat<Label>: {found:?}");
    assert!(found.is_empty(), "W1010 reported a `:selected` rule a row takes: {found:?}");
}
