//! **A node without an id is styled as if the sheet held no id rule** —
//! M96/T96.13 (`docs/plan-review-fixes-c2108d4e.md`, R-j-style-3).
//!
//! The cascade walks an unnamed node over the sheet's leading rules that
//! need no id as a slice, then the ones listed after the first id rule
//! (`LOW_RULES`), or, past that list, the rest of the sheet with each id
//! rule passed over by one byte test. An id rule cannot match a node that
//! carries none, so each path must style an unnamed node exactly as the
//! same sheet with its id rules removed does — a sheet whose rules all lead
//! it, the slice alone. The tail's rules that need no id are the kinds
//! that sort after an id rule: an ancestor's id (`#x label`) and
//! `!important`. Each sets the field the leading rules set, so a path that
//! drops one, repeats one or applies it out of order is visible.

use fulgurite::style::{cascade_deep, Complex, Patch, Rule, Selector, Simple, Step, Stylesheet};
use fulgurite::{pass, StaticTree, Style, Widget};
use fulgurite_widgets::ops::{Fixed, Label};

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct Inner {
    a: Label,
    b: Label,
    c: Fixed,
}

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct Ui {
    #[widget_id("x")]
    x: Inner,
    y: Inner,
    #[widget_id("z")]
    z: Label,
}

const UNDER_X: &[Step] = &[Step::descendant(&[Simple::Id("x")])];

fn leak<T>(v: Vec<T>) -> &'static [T] {
    Box::leak(v.into_boxed_slice())
}

/// `lead` leading `Kind` rules, then an `Id` rule, then `tail` rules that
/// need no id: alternately `#x label` and `label !important`, with id
/// rules between them, every one setting the radius to its own value.
fn sheet(lead: usize, tail: usize) -> Vec<Rule> {
    let r = |k: usize| Patch::new().radius(k as f32);
    let mut v: Vec<Rule> = (0..lead).map(|k| Rule::new(Selector::Kind(if k % 2 == 0 { "label" } else { "fixed" }), r(k))).collect();
    v.push(Rule::new(Selector::Id("z"), r(1000)));
    for k in 0..tail {
        let c: &'static Complex = if k % 2 == 0 {
            Box::leak(Box::new(Complex::new(leak(vec![Simple::Kind("label")]), UNDER_X)))
        } else {
            Box::leak(Box::new(Complex::new(leak(vec![Simple::Kind(if k % 4 == 1 { "label" } else { "fixed" })]), &[]).important()))
        };
        v.push(Rule::new(Selector::Complex(c), r(2000 + k)));
        v.push(Rule::new(Selector::Id(Box::leak(format!("id{k}").into_boxed_str())), r(3000 + k)));
    }
    v
}

fn needs_id(r: &Rule) -> bool {
    match r.selector {
        Selector::Id(s) => !s.is_empty(),
        Selector::Complex(c) => c.subject().iter().any(|p| matches!(p, Simple::Id(s) if !s.is_empty())),
        _ => false,
    }
}

fn styled(rules: Vec<Rule>) -> Vec<Style> {
    let mut ui = Ui::default();
    let mut out = pass::default_styles(&ui);
    let rules: &'static mut [Rule] = Box::leak(rules.into_boxed_slice());
    cascade_deep(&mut ui, Stylesheet::sort(rules), &mut out);
    out
}

#[test]
fn an_unnamed_node_is_styled_as_by_the_sheet_without_its_id_rules() {
    let table = <Ui as Widget>::SUB_TABLE;
    for (lead, tail) in [(4, 0), (40, 0), (4, 6), (40, 6), (4, 70), (40, 70)] {
        let full = sheet(lead, tail);
        let lists = fulgurite::style::cascade_lists(Stylesheet::sort(Box::leak(full.clone().into_boxed_slice())));
        let without: Vec<Rule> = full.iter().filter(|r| !needs_id(r)).copied().collect();
        let (a, b) = (styled(full), styled(without));
        let mut unnamed = 0;
        let mut moved = 0;
        for (i, d) in table.iter().enumerate() {
            if !d.wid.is_empty() {
                continue;
            }
            unnamed += 1;
            moved += usize::from(a[i].radius != 0.0);
            assert_eq!(a[i], b[i], "lead {lead}, tail {tail}: unnamed node {i} styled otherwise than without the id rules");
        }
        println!("lead {lead}, tail {tail}: lists {lists:?}; {unnamed} unnamed nodes agree, {moved} of them styled");
        assert!(moved >= 6, "setup: lead {lead}, tail {tail} styled only {moved} unnamed nodes");
    }
}
