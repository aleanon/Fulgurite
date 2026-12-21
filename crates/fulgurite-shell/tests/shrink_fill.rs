//! **Fill inside shrink** — M104/T104.13 (GitHub #15).
//!
//! A derived row or column leaves a cross-`Fill` child out of its cross
//! extent, so a `Fill` spacer cannot inflate a `Shrink` row to the window.
//! Two things followed, in flow and in a popup alike:
//!
//! - a `Shrink` column whose only children are `Fill` settled at **0**,
//!   so nothing in it could be hit;
//! - a `Fill` child was stretched to the extent its container settled on
//!   only after its descendants had been measured against the looser
//!   bound: a 120 px fill row held two 300 px fill labels, and a fill
//!   field in a popup grew to the window's width.
//!
//! Now a container whose own cross axis resolves from its content lays
//! each cross-`Fill` child out under an unbounded cross axis (where `Fill`
//! is the content), counts that, and lays it out again at the extent it
//! settles on (`fulgurite::ops::HONOURS_SHRINK_FILL`). Every width is
//! printed beside what it is compared with. Injections, in the commit: no
//! natural pass; no pass at the extent.

use fulgurite::style::{Patch, Rule, Selector};
use fulgurite::{App as DeriveApp, Length, StaticTree, Widget};
use fulgurite_shell::Host;
use fulgurite_widgets::prelude::*;
use fulgurite_widgets::Popup;

const W: u32 = 600;

#[derive(StaticTree, Default)]
#[widget(row, spacing = 0.0)]
struct Line {
    #[widget_id("a")]
    a: Label<&'static str>,
    #[widget_id("b")]
    b: Label<&'static str>,
}

/// A row of two labels that fill its width.
#[derive(StaticTree, Default)]
#[widget(row, spacing = 0.0)]
struct FillLine {
    #[widget_id("fa")]
    a: Label<&'static str>,
    #[widget_id("fb")]
    b: Label<&'static str>,
}

/// A fixed-width label, a fill field and a fill row of two fill labels.
#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct Form {
    #[widget_id("fixed")]
    fixed: Label<&'static str>,
    #[widget_id("field")]
    field: TextInput,
    #[widget_id("line")]
    line: FillLine,
}

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct OnlyLine {
    #[widget_id("line")]
    line: Line,
}

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct OnlyField {
    #[widget_id("field")]
    field: TextInput,
}

/// A popup's content is the column below, given an id so a rule reaches it.
#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct PopBody {
    #[widget_id("pc")]
    c: OnlyField,
}

/// A shrink row of a fixed label and a label that fills across.
#[derive(StaticTree, Default)]
#[widget(row, spacing = 0.0)]
struct Bar {
    #[widget_id("tag")]
    tag: Label<&'static str>,
    #[widget_id("tall")]
    tall: Label<&'static str>,
}

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct Ui {
    #[widget_id("form")]
    form: Form,
    #[widget_id("only_line")]
    only_line: OnlyLine,
    #[widget_id("only_field")]
    only_field: OnlyField,
    #[widget_id("pop")]
    pop: Popup<PopBody>,
    #[widget_id("bar")]
    bar: Bar,
    /// Fills across, the default: unchanged.
    #[widget_id("wide")]
    wide: OnlyField,
}

#[derive(DeriveApp, Default)]
struct App {
    #[tree]
    ui: Ui,
}

fn host() -> Host<App> {
    let mut a = App::default();
    a.ui.form.fixed = Label::new("fixed");
    a.ui.form.line = FillLine { a: Label::new("alpha"), b: Label::new("beta") };
    a.ui.only_line.line = Line { a: Label::new("alpha"), b: Label::new("beta") };
    a.ui.bar = Bar { tag: Label::new("tag"), tall: Label::new("tall") };
    a.ui.pop.open = true;
    let mut h: Host<App> = Host::new(a, W, 400);
    let shrink_w = Patch::new().width(Length::Shrink);
    let fill_w = Patch::new().width(Length::FillPortion(1));
    h.set_stylesheet(&[
        Rule::new(Selector::Id("form"), shrink_w),
        Rule::new(Selector::Id("only_line"), shrink_w),
        Rule::new(Selector::Id("only_field"), shrink_w),
        Rule::new(Selector::Id("pc"), shrink_w),
        Rule::new(Selector::Id("fixed"), Patch::new().width(Length::Fixed(120.0))),
        Rule::new(Selector::Id("field"), fill_w),
        Rule::new(Selector::Id("line"), fill_w),
        Rule::new(Selector::Id("fa"), fill_w),
        Rule::new(Selector::Id("fb"), fill_w),
        // The bar: shrink across (its height), a fill-height label in it.
        Rule::new(Selector::Id("bar"), Patch::new().height(Length::Shrink)),
        Rule::new(Selector::Id("tall"), Patch::new().height(Length::FillPortion(1))),
    ]);
    h.pump();
    h.pump();
    h
}

fn at(h: &Host<App>, path: &[&str]) -> fulgurite::NodeState {
    let mut table = <Ui as Widget>::SUB_TABLE;
    let mut i = 0usize;
    for (n, id) in path.iter().enumerate() {
        let k = fulgurite::style::index_of_wid(table, id).unwrap_or_else(|| panic!("#{id}"));
        i += k;
        if n + 1 < path.len() {
            table = &table[k..];
        }
    }
    h.states[i]
}

/// The issue's two symptoms in one column, with a fixed sibling: the
/// column settles on 120, and the fill row's fill labels share it.
///
/// *Injection:* no pass at the extent — red at the labels (300 px each).
#[test]
fn a_fill_row_in_a_shrink_column_is_laid_out_at_the_columns_width() {
    let h = host();
    let w = |p: &[&str]| at(&h, p).size.w;
    let (col, field, line) = (w(&["form"]), w(&["form", "field"]), w(&["form", "line"]));
    let (a, b) = (w(&["form", "line", "fa"]), w(&["form", "line", "fb"]));
    println!("shrink column over a fixed 120: column {col}, fill field {field}, fill row {line} holding {a} + {b}");
    assert_eq!(col, 120.0, "setup: the column did not settle on its fixed child");
    assert_eq!((field, line), (120.0, 120.0), "a fill child was not stretched to the column");
    assert_eq!((a, b), (line / 2.0, line / 2.0), "the fill row's fill labels ({a} + {b}) do not share its {line} px: measured against the looser bound");
}

/// A shrink column whose only child fills across settles on that child's
/// natural width, not 0: a fill row of shrink labels, and a fill field.
///
/// *Injection:* no natural pass — red (0).
#[test]
fn a_shrink_column_of_only_fill_children_takes_their_natural_width() {
    let h = host();
    let w = |p: &[&str]| at(&h, p).size.w;
    let (lc, line, a, b) = (w(&["only_line"]), w(&["only_line", "line"]), w(&["only_line", "line", "a"]), w(&["only_line", "line", "b"]));
    let (fc, field) = (w(&["only_field"]), w(&["only_field", "field"]));
    println!("shrink column over a fill row of \"alpha\" + \"beta\": column {lc}, row {line} ({a} + {b}); over a fill field: column {fc}, field {field}");
    assert!(a > 0.0 && b > 0.0, "setup: the labels measured nothing");
    assert_eq!(lc, a + b, "a shrink column of a fill row did not take the row's natural width");
    assert_eq!(line, lc, "the fill row was not stretched to its column");
    assert!(fc > 0.0 && fc < W as f32, "a shrink column of a fill field is {fc} px: not its natural width");
    assert_eq!(field, fc, "the fill field was not stretched to its column");
}

/// The popup: a shrink content column of a fill field is the field's
/// natural width, not the window's.
#[test]
fn a_fill_field_in_a_shrink_popup_does_not_grow_to_the_window() {
    let h = host();
    let pop = fulgurite::style::index_of_wid(<Ui as Widget>::SUB_TABLE, "pop").unwrap();
    let pc = pop + 1 + fulgurite::style::index_of_wid(<PopBody as Widget>::SUB_TABLE, "pc").unwrap();
    let (col, field) = (h.states[pc].size.w, h.states[pc + 1].size.w);
    let flow = at(&h, &["only_field"]).size.w;
    println!("popup: shrink content column {col}, fill field {field} (the same column in flow: {flow}; window {W})");
    assert_eq!(col, flow, "the popup's shrink column differs from the same column in flow");
    assert_eq!(field, col, "the popup's fill field was not laid out at its column's width");
}

/// **Both directions.** The rule this refines still holds: a label that
/// fills across a shrink row does not inflate the row to the window — the
/// row is as tall as its content. And a column that fills across, the
/// default, still fills the window with its fill child.
#[test]
fn a_fill_across_child_does_not_inflate_a_shrink_row_and_a_filling_column_is_unchanged() {
    let h = host();
    let (bar, tag, tall) = (at(&h, &["bar"]).size.h, at(&h, &["bar", "tag"]).size.h, at(&h, &["bar", "tall"]).size.h);
    let (wide, field) = (at(&h, &["wide"]).size.w, at(&h, &["wide", "field"]).size.w);
    println!("shrink row: {bar} px tall (tag {tag}, fill-height label {tall}); filling column {wide}, its fill field {field} (window {W})");
    assert!(bar < 100.0, "a fill-height label inflated a shrink row to {bar} px");
    assert_eq!(bar, tag.max(tall), "the shrink row is not its content's height");
    assert_eq!((wide, field), (W as f32, W as f32), "a column that fills across changed");
}
