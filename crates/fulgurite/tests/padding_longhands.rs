//! M62/T62.1 (`docs/plan-lss-selectors.md`): a padding longhand composes
//! with the shorthand **in declaration order**, as in CSS — within one
//! rule, where the setters run in the order written, and across rules,
//! where a later rule's side lands over an earlier rule's.
//!
//! `Patch.padding` is an `Edges` plus a mask of the sides set
//! (`Patch::padding_sides`), so a side a patch does not set is never
//! applied — the cascade's half of the gate, which the `.lss` lowering's
//! (`t62_1_*` in `fulgurite-lss`) cannot see.

use fulgurite::style::{cascade, Edges, Patch, Rule, Selector, Stylesheet};
use fulgurite::{pass, StaticTree, Style, Widget};
use fulgurite_widgets::ops::Label;

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct Ui {
    #[widget_id("a")]
    a: Label,
    #[widget_id("b")]
    b: Label,
}

fn styled(sheet: &[Rule]) -> Vec<Style> {
    let ui = Ui::default();
    let mut out = pass::default_styles(&ui);
    cascade(<Ui as Widget>::SUB_TABLE, <Ui as Widget>::SEEDS, Stylesheet::new(sheet), &mut out);
    out
}

/// `(left, right, top, bottom)`, the order the plan's gate is written in
/// as `(8, 8, 8, 20)` read top, right, bottom, left — so printed both ways.
fn sides(e: Edges) -> (f32, f32, f32, f32) {
    (e.top, e.right, e.bottom, e.left)
}

#[test]
fn a_longhand_after_the_shorthand_wins_its_side_and_before_it_loses() {
    let sheet = [
        // `padding: 8px; padding-left: 20px;`
        Rule::new(Selector::Id("a"), Patch::new().padding(Edges::all(8.0)).padding_left(20.0)),
        // `padding-left: 20px; padding: 8px;`
        Rule::new(Selector::Id("b"), Patch::new().padding_left(20.0).padding(Edges::all(8.0))),
    ];
    let s = styled(&sheet);
    let (a, b) = (sides(s[1].padding), sides(s[2].padding));
    println!("shorthand then longhand: (t, r, b, l) = {a:?}; longhand then shorthand: {b:?}");
    assert_eq!(a, (8.0, 8.0, 8.0, 20.0), "`padding: 8px; padding-left: 20px` is (8, 8, 8, 20)");
    assert_eq!(b, (8.0, 8.0, 8.0, 8.0), "`padding-left: 20px; padding: 8px` is (8, 8, 8, 8)");
}

#[test]
fn a_longhand_rule_sets_its_side_over_a_lower_rule_and_leaves_the_rest() {
    let sheet = [
        Rule::new(Selector::Kind("label"), Patch::new().padding(Edges::all(8.0))),
        Rule::new(Selector::Id("a"), Patch::new().padding_left(20.0).padding_bottom(2.0)),
    ];
    let s = styled(&sheet);
    println!("#a (t, r, b, l) = {:?}; #b {:?}", sides(s[1].padding), sides(s[2].padding));
    assert_eq!(sides(s[1].padding), (8.0, 8.0, 2.0, 20.0), "the id rule's two sides over the kind rule's four");
    assert_eq!(sides(s[2].padding), (8.0, 8.0, 8.0, 8.0), "`#b` is the kind rule's alone");
}

/// The repair (M55/T55.5) reads only the sides a patch sets: a longhand's
/// non-finite or negative value is repaired and reported, and a side the
/// mask leaves out is not, whatever the `Edges` holds there.
#[test]
fn the_repair_sees_a_longhand_and_only_the_sides_set() {
    let bad = Patch::new().padding(Edges::all(4.0)).padding_left(f32::NAN);
    assert!(bad.needs_repair(), "a NaN `padding-left` is not reported");
    let mut seen = Vec::new();
    bad.repairs(&mut |r| seen.push((r.field, r.value().is_nan())));
    assert_eq!(seen, [("padding", true)]);
    let s = styled(&[Rule::new(Selector::Id("a"), bad)]);
    println!("repaired (t, r, b, l) = {:?}", sides(s[1].padding));
    assert_eq!(sides(s[1].padding), (4.0, 4.0, 4.0, 0.0), "the NaN side became 0 and the rest stayed");

    let negative = Patch::new().padding_right(-3.0);
    assert!(negative.needs_repair(), "a negative `padding-right` is not reported");

    // The left side holds a NaN the mask does not name: not applied, so
    // not repaired.
    let masked = Patch { padding: Edges { left: f32::NAN, ..Edges::all(4.0) }, padding_sides: Patch::TOP, ..Patch::new() };
    assert!(!masked.needs_repair(), "a side the patch does not set was judged");
    let s = styled(&[Rule::new(Selector::Id("a"), masked)]);
    assert!(s[1].padding.left.is_finite(), "a side the patch does not set was applied");
    assert_eq!(s[1].padding.top, 4.0);
}

/// `Patch` did not grow with the longhands: every rule of every sheet is
/// one, in `.rodata` on a firmware (`docs/plan-lss-selectors.md` §7.3
/// item 10). 132 B on a 64-bit host before T62.1, with `Option<Edges>`,
/// and 128 after it.
///
/// **168 since M63/T63.1**: the owner's bound for M63's growth
/// (`docs/plan-style-capabilities.md` §8.6 Q3, 128 + 40), which
/// `tests/cursor.rs`' K63.1 row asserts too; T63.1's limits are the first
/// field past 132. **140 since M64/T64.1**, which moved eight
/// `Option<f32>`s into `Scalars` and lowered the bound to what it measured
/// (`tests/cursor.rs`' K64.1 row, `docs/results-lss-parity.md` §6).
#[test]
fn a_patch_is_no_larger_than_before_the_longhands() {
    let n = core::mem::size_of::<Patch>();
    println!("size_of::<Patch>() = {n} B (bound 140, M64/T64.1)");
    if cfg!(target_pointer_width = "64") {
        assert!(n <= 140, "Patch grew to {n} B");
    }
}
