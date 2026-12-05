//! M26/T26.6: the cascade skips the specificity passes a sheet has none
//! of — and the ordering that makes those passes necessary is unchanged.
//!
//! The loop runs four passes per node so a higher-specificity rule
//! always lands last. Three of the four are usually empty: every sheet
//! in this workspace uses `Id` and `Kind` and neither `Class` nor
//! `Any`, so half the passes scanned every rule per node to match
//! nothing.
//!
//! **What is gated is the ordering, not the skip.** A differential test
//! against a naive copy of the loop would pass under an injection that
//! broke both, since both would be the same code. So this asserts the
//! contract the passes exist for: the most specific rule that matches a
//! node is the one whose value survives, whichever levels the sheet
//! happens to contain.

use fulgurite_widgets::ops::Label;
use fulgurite::style::{cascade, Length, Patch, Rule, Selector, Style, Stylesheet};
use fulgurite::{StaticTree, Widget};

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct Ui {
    #[widget_id("named")]
    #[widget_class("boxed")]
    named: Label,
    #[widget_class("boxed")]
    classed: Label,
    plain: Label,
}

/// One rule per level, all setting the same field, so the winner is
/// decided by specificity alone.
fn four_levels() -> [Rule; 4] {
    [
        Rule::new(Selector::Any, Patch::new().font_size(10.0)),
        Rule::new(Selector::Kind("label"), Patch::new().font_size(20.0)),
        Rule::new(Selector::Class("boxed"), Patch::new().font_size(30.0)),
        Rule::new(Selector::Id("named"), Patch::new().font_size(40.0)),
    ]
}

/// The sizes `sheet` gives the three labels, the sheet taken in any order
/// and sorted as a host sorts it (M62/T62.5): a stable sort, so equal
/// rules keep their declaration order.
fn sizes(sheet: &[Rule]) -> Vec<f32> {
    let mut sorted = sheet.to_vec();
    let mut styles = vec![Style::default(); Ui::NODE_COUNT];
    cascade(<Ui as Widget>::SUB_TABLE, <Ui as Widget>::SEEDS, Stylesheet::sort(&mut sorted), &mut styles);
    // 1 is `named`, 2 `classed`, 3 `plain`.
    vec![styles[1].font_size, styles[2].font_size, styles[3].font_size]
}

#[test]
fn the_most_specific_rule_wins_at_every_level() {
    let got = sizes(&four_levels());
    assert_eq!(
        got,
        vec![40.0, 30.0, 20.0],
        "id > class > kind: the node with an id should take 40, the one with \
         only a class 30, and the bare label 20"
    );
}

/// The skip's own claim: removing a level the sheet does not have
/// changes nothing, and removing one it *does* changes exactly that
/// node.
#[test]
fn a_sheet_missing_a_level_still_resolves_the_rest() {
    let all = four_levels();
    // No `Class` rule: the classed node falls back to its kind's 20.
    let without_class = [all[0], all[1], all[3]];
    assert_eq!(
        sizes(&without_class),
        vec![40.0, 20.0, 20.0],
        "with no class rule the classed node should take the kind's value"
    );
    // No `Id` rule: the named node falls back to its class's 30.
    let without_id = [all[0], all[1], all[2]];
    assert_eq!(
        sizes(&without_id),
        vec![30.0, 30.0, 20.0],
        "with no id rule the named node should take the class's value"
    );
    // Only `Any`: everything takes it.
    assert_eq!(sizes(&all[..1]), vec![10.0, 10.0, 10.0], "an `Any` rule reaches every node");
}

/// **The order within a level is source order**, which the skip must not
/// disturb: two rules of the same specificity, the later one wins.
#[test]
fn within_one_level_the_later_rule_wins() {
    let sheet = [
        Rule::new(Selector::Kind("label"), Patch::new().width(Length::Fixed(11.0))),
        Rule::new(Selector::Kind("label"), Patch::new().width(Length::Fixed(22.0))),
    ];
    let mut styles = vec![Style::default(); Ui::NODE_COUNT];
    cascade(<Ui as Widget>::SUB_TABLE, <Ui as Widget>::SEEDS, Stylesheet::new(&sheet), &mut styles);
    assert_eq!(
        styles[1].width,
        Length::Fixed(22.0),
        "the second of two rules at the same level should land last"
    );
}

/// An empty sheet leaves every node on its own defaults — the case
/// where *every* level is absent, and the one a mask computed wrong
/// would most easily break.
#[test]
fn an_empty_sheet_changes_nothing() {
    let mut styles = vec![Style::default(); Ui::NODE_COUNT];
    cascade(<Ui as Widget>::SUB_TABLE, <Ui as Widget>::SEEDS, Stylesheet::EMPTY, &mut styles);
    let defaults = fulgurite::pass::default_styles(&Ui::default());
    for (i, (got, want)) in styles.iter().zip(defaults.iter()).enumerate() {
        assert_eq!(got.font_size, want.font_size, "node {i} moved off its defaults");
    }
}

// ---- M92/T92.63: what a node can meet (R-g-frame-9) -------------------
//
// The cascade skips the `Id` level for a node with no id and the `Class`
// level for one with no classes, and walks a listed subset of the sheet
// for the lower levels so `Id` rules are not stepped over. Each of the
// three tests below is what one of those could get wrong.

/// `Id("")` matches every node without an id, so for a sheet holding one
/// the unnamed nodes keep the `Id` level.
#[test]
fn an_empty_id_rule_still_reaches_every_unnamed_node() {
    let sheet = [
        Rule::new(Selector::Kind("label"), Patch::new().font_size(20.0)),
        Rule::new(Selector::Id(""), Patch::new().font_size(50.0)),
    ];
    let got = sizes(&sheet);
    println!("Id(\"\") over named, classed, plain: {got:?} (want [20, 50, 50])");
    assert_eq!(got, vec![20.0, 50.0, 50.0], "an `Id(\"\")` rule did not reach the unnamed nodes");
}

/// Many `Id` rules before and after the lower ones: the lower rules still
/// apply in source order, and the one `Id` rule that names a node still
/// lands on it.
#[test]
fn lower_rules_among_many_id_rules_apply_in_source_order() {
    let mut sheet: Vec<Rule> = (0..40)
        .map(|k| {
            let id: &'static str = Box::leak(format!("nobody{k}").into_boxed_str());
            Rule::new(Selector::Id(id), Patch::new().font_size(99.0))
        })
        .collect();
    sheet.insert(10, Rule::new(Selector::Kind("label"), Patch::new().font_size(20.0)));
    sheet.insert(30, Rule::new(Selector::Class("boxed"), Patch::new().font_size(30.0)));
    sheet.push(Rule::new(Selector::Kind("label"), Patch::new().font_size(21.0)));
    sheet.push(Rule::new(Selector::Id("named"), Patch::new().font_size(40.0)));
    let got = sizes(&sheet);
    println!("{} rules: {got:?} (want [40, 30, 21])", sheet.len());
    assert_eq!(got, vec![40.0, 30.0, 21.0], "a lower rule among many id rules was lost or reordered");
}

/// More lower-level rules than the cascade lists: it walks the whole
/// sheet, and the last of them still wins.
#[test]
fn a_sheet_with_more_lower_rules_than_are_listed_still_resolves() {
    let sheet: Vec<Rule> = (0..80).map(|k| Rule::new(Selector::Kind("label"), Patch::new().font_size(k as f32))).collect();
    let got = sizes(&sheet);
    println!("80 kind rules: {got:?} (want the last, 79, on every label)");
    assert_eq!(got, vec![79.0, 79.0, 79.0], "past the listed count a kind rule was dropped");
}

// ---- M62/T62.5: compound selectors (`docs/lss-selectors-decision.md` §1.4)
//
// A compound's parts all hold on one node; its specificity is the count of
// its id, class and kind parts; and the order is the sheet's, which the
// cascade walks once per node.

use fulgurite::style::{cascade_with, Complex, Palette, Simple};
use fulgurite_widgets::ops::Button;

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct Parts {
    #[widget_id("card")]
    #[widget_class("wide")]
    card_wide: Label,
    #[widget_id("card")]
    card_plain: Label,
    #[widget_class("value", "pos")]
    value_pos: Label,
    #[widget_class("value")]
    value: Label,
    #[widget_class("pos")]
    pos: Label,
    #[widget_class("primary")]
    primary_button: Button<()>,
    #[widget_class("primary")]
    primary_label: Label,
    #[widget_id("card")]
    #[widget_class("narrow")]
    card_narrow: Label,
}

/// Node indices in `Parts`' table (0 is the column).
const CARD_WIDE: usize = 1;
const CARD_PLAIN: usize = 2;
const VALUE_POS: usize = 3;
const VALUE: usize = 4;
const POS: usize = 5;
const PRIMARY_BUTTON: usize = 6;
const PRIMARY_LABEL: usize = 7;
const CARD_NARROW: usize = 8;

const VALUE_DOT_POS: Selector = Selector::Complex(&Complex::new(&[Simple::Class("value"), Simple::Class("pos")], &[]));
const CARD_DOT_WIDE: Selector = Selector::Complex(&Complex::new(&[Simple::Id("card"), Simple::Class("wide")], &[]));
const BUTTON_DOT_PRIMARY: Selector =
    Selector::Complex(&Complex::new(&[Simple::Kind("button"), Simple::Class("primary")], &[]));

/// The font size `sheet`, sorted as a host sorts it, gives each node.
fn parts_sizes(sheet: &[Rule]) -> Vec<f32> {
    let mut sorted = sheet.to_vec();
    let mut styles = vec![Style::default(); Parts::NODE_COUNT];
    cascade(<Parts as Widget>::SUB_TABLE, <Parts as Widget>::SEEDS, Stylesheet::sort(&mut sorted), &mut styles);
    styles.iter().map(|s| s.font_size).collect()
}

#[test]
fn a_compound_matches_only_the_node_with_every_part() {
    let table = <Parts as Widget>::SUB_TABLE;
    assert_eq!(table[VALUE_POS].classes, ["value", "pos"], "setup: the table's order");
    assert_eq!(table[PRIMARY_LABEL].classes, ["primary"], "setup: the table's order");
    let base = parts_sizes(&[]);
    let got = parts_sizes(&[Rule::new(VALUE_DOT_POS, Patch::new().font_size(77.0))]);
    let hit: Vec<usize> = (0..got.len()).filter(|&i| got[i] != base[i]).collect();
    println!(".value.pos moved nodes {hit:?} (want [{VALUE_POS}]); sizes {got:?}");
    assert_eq!(hit, vec![VALUE_POS], "`.value.pos` must match the node with both classes and no other");
    assert_eq!(got[VALUE_POS], 77.0);
    assert_ne!(got[VALUE], 77.0, "`.value` alone is not `.value.pos`");
    assert_ne!(got[POS], 77.0, "`.pos` alone is not `.value.pos`");
}

/// The tuple order, in either declaration order: `#card.wide` (1, 1, 0)
/// beats `#card` (1, 0, 0), and `button.primary` (0, 1, 1) beats
/// `.primary` (0, 1, 0).
#[test]
fn a_compound_outranks_its_own_parts_in_either_declaration_order() {
    let wide = Rule::new(CARD_DOT_WIDE, Patch::new().font_size(30.0));
    let card = Rule::new(Selector::Id("card"), Patch::new().font_size(20.0));
    let bp = Rule::new(BUTTON_DOT_PRIMARY, Patch::new().font_size(13.0));
    let p = Rule::new(Selector::Class("primary"), Patch::new().font_size(12.0));
    for (order, sheet) in [("compounds first", [wide, card, bp, p]), ("compounds last", [card, wide, p, bp])] {
        let got = parts_sizes(&sheet);
        println!("{order}: card.wide {} card {} button.primary {} label.primary {}", got[CARD_WIDE], got[CARD_PLAIN], got[PRIMARY_BUTTON], got[PRIMARY_LABEL]);
        assert_eq!(got[CARD_WIDE], 30.0, "{order}: `#card.wide` must beat `#card`");
        assert_eq!(got[CARD_PLAIN], 20.0, "{order}: `#card` alone styles the plain card");
        assert_eq!(got[PRIMARY_BUTTON], 13.0, "{order}: `button.primary` must beat `.primary`");
        assert_eq!(got[PRIMARY_LABEL], 12.0, "{order}: a label is not `button.primary`");
    }
    assert!(CARD_DOT_WIDE.specificity() > Selector::Id("card").specificity());
    assert!(Selector::Id("x").specificity() > VALUE_DOT_POS.specificity(), "one id beats any number of classes");
}

/// §7.4 item 14: a compound with an id part, on a node that has the id
/// and lacks the other part, does not apply — the id gets the node past
/// the id skip, a class of its own past the class skip, and `.wide` must
/// still be tested.
///
/// **The `#card.narrow` node is the case.** The first version of this test
/// asked only the plain `#card`, which has no class at all, so the class
/// skip passed over the rule before the matcher ran: with the matcher
/// answering on the id part alone the test stayed green.
#[test]
fn a_compound_with_an_id_part_needs_its_other_parts_too() {
    assert_eq!(<Parts as Widget>::SUB_TABLE[CARD_NARROW].classes, ["narrow"], "setup: a `#card` with another class");
    let got = parts_sizes(&[Rule::new(CARD_DOT_WIDE, Patch::new().font_size(55.0))]);
    println!(
        "#card.wide: card.wide {} card(no class) {} card.narrow {}",
        got[CARD_WIDE], got[CARD_PLAIN], got[CARD_NARROW]
    );
    assert_eq!(got[CARD_WIDE], 55.0, "setup: the compound applies where both parts hold");
    assert_ne!(got[CARD_PLAIN], 55.0, "`#card.wide` applied to a `#card` with no class");
    assert_ne!(got[CARD_NARROW], 55.0, "`#card.wide` applied to a `#card.narrow`: matched on its id part alone");
}

// ---- the random-sheet reference (§0's probe, ported) ------------------

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct Leaves {
    #[widget_id("a")]
    #[widget_class("x")]
    p: Label,
    #[widget_class("x", "y")]
    q: Label,
    #[widget_id("b")]
    r: Label,
    s: Label,
    #[widget_id("a")]
    #[widget_class("y", "z")]
    t: Label,
}

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct Forest {
    #[widget_id("b")]
    #[widget_class("z")]
    one: Leaves,
    #[widget_class("x")]
    two: Leaves,
    three: Leaves,
}

/// Three levels below the root, so a descendant step has ancestors to
/// choose between and a greedy walk can pick the wrong one (T62.6).
#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct Grove {
    #[widget_class("y")]
    left: Forest,
    #[widget_id("a")]
    #[widget_class("x", "z")]
    right: Forest,
}

const IDS: [&str; 3] = ["a", "b", ""];
const CLASSES: [&str; 3] = ["x", "y", "z"];
const KINDS: [&str; 3] = ["label", "Leaves", "Forest"];

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        self.0.wrapping_mul(0x2545_f491_4f6c_dd1d)
    }
    fn below(&mut self, n: usize) -> usize {
        (self.next() % n as u64) as usize
    }
}

fn leak<T>(v: Vec<T>) -> &'static [T] {
    Box::leak(v.into_boxed_slice())
}

fn simple(r: &mut Rng) -> Simple {
    match r.below(4) {
        0 => Simple::Id(IDS[r.below(3)]),
        1 => Simple::Class(CLASSES[r.below(3)]),
        2 => Simple::Kind(KINDS[r.below(3)]),
        _ => Simple::Any,
    }
}

fn compound(r: &mut Rng) -> &'static [Simple] {
    let n = 1 + r.below(3);
    leak((0..n).map(|_| simple(r)).collect())
}

fn selector(r: &mut Rng) -> Selector {
    match r.below(8) {
        0 => Selector::Id(IDS[r.below(3)]),
        1 => Selector::Class(CLASSES[r.below(3)]),
        2 => Selector::Kind(KINDS[r.below(3)]),
        3 => Selector::Any,
        4 | 5 => Selector::Complex(Box::leak(Box::new(Complex::new(compound(r), &[])))),
        // M62/T62.6: up to two steps, of either combinator; up to four
        // since M97/T97.26, so a chain long enough to walk to the root from
        // a holding ancestor and still have steps left is common, which is
        // where the matcher's early exit (`Never`) answers.
        _ => {
            let steps: Vec<Step> = (0..1 + r.below(4))
                .map(|_| if r.below(2) == 0 { Step::child(compound(r)) } else { Step::descendant(compound(r)) })
                .collect();
            Selector::Complex(Box::leak(Box::new(Complex::new(compound(r), leak(steps)))))
        }
    }
}

/// One ancestor, as the reference sees it: (index, id, classes, kind).
type Up = (usize, &'static str, &'static [&'static str], &'static str);

/// The reference's chain: a node's ancestors as a list, nearest first,
/// and every way of placing the steps on it searched position by
/// position — no shared code with the crate's walk.
fn ref_chain(steps: &[Step], ancestors: &[Up]) -> bool {
    let Some((step, rest)) = steps.split_first() else { return true };
    let holds = |k: usize| {
        let (_, wid, classes, kind) = ancestors[k];
        step.parts().iter().all(|p| ref_part(p, wid, classes, kind))
    };
    match step.combinator() {
        fulgurite::style::Combinator::Child => !ancestors.is_empty() && holds(0) && ref_chain(rest, &ancestors[1..]),
        fulgurite::style::Combinator::Descendant => {
            (0..ancestors.len()).any(|k| holds(k) && ref_chain(rest, &ancestors[k + 1..]))
        }
    }
}

/// The reference matcher: written from the definition, sharing nothing
/// with the crate's.
fn ref_part(p: &Simple, wid: &str, classes: &[&str], kind: &str) -> bool {
    match *p {
        Simple::Id(id) => wid == id,
        Simple::Class(c) => classes.contains(&c),
        Simple::Kind(k) => kind == k,
        Simple::Any => true,
        // The random sheets name no state, and the cascade here runs under
        // no interaction (M62/T62.7a), where every state is unmet.
        Simple::State(_) => false,
    }
}

fn ref_parts(sel: &Selector) -> Vec<Simple> {
    match *sel {
        Selector::Id(s) => vec![Simple::Id(s)],
        Selector::Class(s) => vec![Simple::Class(s)],
        Selector::Kind(s) => vec![Simple::Kind(s)],
        Selector::Any => vec![Simple::Any],
        Selector::Complex(c) => c.subject().to_vec(),
    }
}

fn ref_steps(sel: &Selector) -> &'static [Step] {
    match *sel {
        Selector::Complex(c) => c.ancestors(),
        _ => &[],
    }
}

/// (ids, classes, kinds) over every compound, as CSS counts it.
fn ref_key(sel: &Selector) -> (usize, usize, usize) {
    let mut parts = ref_parts(sel);
    parts.extend(ref_steps(sel).iter().flat_map(|s| s.parts().iter().copied()));
    let n = |f: fn(&Simple) -> bool| parts.iter().filter(|p| f(p)).count();
    // A state counts as a class, one per state (M62/T62.7a).
    let states: usize = parts.iter().map(|p| if let Simple::State(s) = p { s.len() as usize } else { 0 }).sum();
    (n(|p| matches!(p, Simple::Id(_))), n(|p| matches!(p, Simple::Class(_))) + states, n(|p| matches!(p, Simple::Kind(_))))
}

/// **The crate's cascade agrees with an independent one on 4,000 random
/// sheets** — §0's probe, ported. The reference sorts the rules stably by
/// the (ids, classes, kinds) tuple and applies every matching rule in
/// that order; the crate takes the same rules through `Stylesheet::sort`.
/// Every node's whole style must agree. The setup is counted, so a run
/// whose compounds never matched, or never tied a simple selector, says so.
#[test]
fn random_sheets_cascade_as_an_independent_reference_does() {
    let table = <Grove as Widget>::SUB_TABLE;
    let seeds = <Grove as Widget>::SEEDS;
    let palette = Palette::LIGHT;
    let mut rng = Rng(0x6205_2026_1123_0001);
    let (mut complex_matches, mut complex_tied, mut empty_id_matches) = (0usize, 0usize, 0usize);
    let (mut chain_matches, mut chain_misses) = (0usize, 0usize);
    // Each node's ancestors, nearest first, as (index, id, classes, kind).
    let ancestry: Vec<Vec<Up>> = (0..table.len())
        .map(|i| {
            let mut up = Vec::new();
            let mut k = i;
            while table[k].parent != fulgurite::desc::NO_PARENT {
                k = table[k].parent as usize;
                up.push((k, table[k].wid, table[k].classes, seeds[k].kind));
            }
            up
        })
        .collect();
    let simple_keys: Vec<u16> = [Selector::Id("q"), Selector::Class("q"), Selector::Kind("q"), Selector::Any]
        .iter()
        .map(|s| s.specificity())
        .collect();
    for case in 0..4000 {
        let n = 1 + rng.below(40);
        let sheet: Vec<Rule> = (0..n)
            .map(|k| Rule::new(selector(&mut rng), Patch::new().font_size(k as f32).width(Length::Fixed((case % 97) as f32 + k as f32))))
            .collect();
        // The reference.
        let mut order: Vec<usize> = (0..n).collect();
        order.sort_by_key(|&k| ref_key(&sheet[k].selector));
        let mut want = vec![Style::default(); table.len()];
        for (i, d) in table.iter().enumerate() {
            let mut s = seeds[i].style(&palette);
            for &k in &order {
                let parts = ref_parts(&sheet[k].selector);
                let steps = ref_steps(&sheet[k].selector);
                let subject = parts.iter().all(|p| ref_part(p, d.wid, d.classes, seeds[i].kind));
                if subject && !steps.is_empty() {
                    if ref_chain(steps, &ancestry[i]) {
                        chain_matches += 1;
                    } else {
                        chain_misses += 1;
                    }
                }
                if subject && ref_chain(steps, &ancestry[i]) {
                    if let Selector::Complex(c) = sheet[k].selector {
                        complex_matches += 1;
                        if simple_keys.contains(&sheet[k].selector.specificity()) {
                            complex_tied += 1;
                        }
                        let _ = c;
                    }
                    if sheet[k].selector == Selector::Id("") {
                        empty_id_matches += 1;
                    }
                    sheet[k].patch.apply_to(&mut s, &palette);
                }
            }
            want[i] = s;
        }
        // The crate.
        let mut sorted = sheet.clone();
        let mut got = vec![Style::default(); table.len()];
        cascade_with(table, seeds, Stylesheet::sort(&mut sorted), &palette, &fulgurite::style::Interaction::NONE, &mut got);
        for i in 0..table.len() {
            assert_eq!(
                got[i].font_size, want[i].font_size,
                "case {case}: node {i} (`{}` {:?}, {}) took rule {} where the reference took rule {}; sheet {:?}",
                table[i].wid, table[i].classes, seeds[i].kind, got[i].font_size, want[i].font_size,
                sheet.iter().map(|r| r.selector).collect::<Vec<_>>()
            );
            assert_eq!(got[i], want[i], "case {case}: node {i}'s style differs");
        }
    }
    println!(
        "4000 sheets on {} nodes: {complex_matches} compound matches, {complex_tied} at a simple selector's key, \
         {empty_id_matches} `Id(\"\")` matches (bounds 1000, 100, 100); {chain_matches} chains held and \
         {chain_misses} failed on a matching subject (bounds 1000, 1000)",
        table.len()
    );
    assert!(chain_matches > 1000, "setup: only {chain_matches} chain matches");
    assert!(chain_misses > 1000, "setup: only {chain_misses} chains failed on a matching subject");
    assert!(complex_matches > 1000, "setup: only {complex_matches} compound matches");
    assert!(complex_tied > 100, "setup: only {complex_tied} compound matches at a simple selector's key");
    assert!(empty_id_matches > 100, "setup: only {empty_id_matches} `Id(\"\")` matches");
}

// ---- M62/T62.6: combinators (`docs/lss-selectors-decision.md` §2.4) ---

use fulgurite::style::Step;
use fulgurite::style::{restyle_states, Interaction, Restyled, StateSet};

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct RowBox {
    #[widget_class("row")]
    inner: Label,
    plain: Label,
}

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct CardBox {
    #[widget_class("row")]
    row: RowBox,
}

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct Cards {
    #[widget_id("card")]
    card: CardBox,
    /// A `.row` under no `#card`: neither rule may reach it.
    #[widget_class("row")]
    stray: Label,
}

/// `Cards`' table: 0 root, 1 `#card`, 2 its `.row` box, 3 the `.row`
/// label two below `#card`, 4 the plain label, 5 the stray `.row`.
const ROW_CHILD: usize = 2;
const ROW_DEEP: usize = 3;
const ROW_STRAY: usize = 5;

fn sizes_of<W: Widget>(sheet: &[Rule]) -> Vec<f32> {
    let mut sorted = sheet.to_vec();
    let mut styles = vec![Style::default(); W::SUB_TABLE.len()];
    cascade(W::SUB_TABLE, W::SEEDS, Stylesheet::sort(&mut sorted), &mut styles);
    styles.iter().map(|s| s.font_size).collect()
}

const CARD_CHILD_ROW: Selector =
    Selector::Complex(&Complex::new(&[Simple::Class("row")], &[Step::child(&[Simple::Id("card")])]));
const CARD_DESC_ROW: Selector =
    Selector::Complex(&Complex::new(&[Simple::Class("row")], &[Step::descendant(&[Simple::Id("card")])]));

#[test]
fn a_child_step_is_one_level_and_a_descendant_step_any_depth() {
    let t = <Cards as Widget>::SUB_TABLE;
    assert_eq!(t[ROW_DEEP].classes, ["row"], "setup: node 3 is the nested `.row`");
    assert_eq!(t[t[ROW_DEEP].parent as usize].parent, 1, "setup: node 3 is two below `#card`");
    assert_eq!(t[ROW_STRAY].classes, ["row"], "setup: node 5 is the stray `.row`");
    let child = sizes_of::<Cards>(&[Rule::new(CARD_CHILD_ROW, Patch::new().font_size(41.0))]);
    let desc = sizes_of::<Cards>(&[Rule::new(CARD_DESC_ROW, Patch::new().font_size(42.0))]);
    println!("#card > .row: {child:?}\n#card .row:   {desc:?}");
    assert_eq!(child[ROW_CHILD], 41.0, "`#card > .row` must reach the `.row` child of `#card`");
    assert_ne!(child[ROW_DEEP], 41.0, "`#card > .row` reached a `.row` two below `#card`: `>` walked as descendant");
    assert_ne!(child[ROW_STRAY], 41.0, "`#card > .row` reached a `.row` under no `#card`");
    assert_eq!(desc[ROW_CHILD], 42.0, "`#card .row` must reach the child `.row`");
    assert_eq!(desc[ROW_DEEP], 42.0, "`#card .row` must reach the `.row` two below `#card`");
    assert_ne!(desc[ROW_STRAY], 42.0, "`#card .row` reached a `.row` under no `#card`");
}

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct ZBox {
    #[widget_class("z")]
    z: Label,
}
#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct YNear {
    zb: ZBox,
}
#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct WBox {
    #[widget_class("y")]
    near: YNear,
}
#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct YFar {
    #[widget_class("w")]
    w: WBox,
}
#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct XBox {
    #[widget_class("y")]
    far: YFar,
}
#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct Backtrack {
    #[widget_class("x")]
    x: XBox,
}

/// `.x > .y .z`, where the `.z`'s nearest `.y` has a `.w` parent and only
/// the farther `.y` has an `.x` one: the matcher must try the farther `.y`
/// after the nearer one fails the rest of the chain.
#[test]
fn a_descendant_step_backtracks_past_an_ancestor_that_fails_the_rest() {
    let t = <Backtrack as Widget>::SUB_TABLE;
    let z = t.iter().position(|d| d.classes == ["z"]).expect("setup: a `.z`");
    let mut chain = Vec::new();
    let mut i = z;
    while t[i].parent != fulgurite::desc::NO_PARENT {
        i = t[i].parent as usize;
        chain.push(t[i].classes.first().copied().unwrap_or("-"));
    }
    println!("`.z`'s ancestors, nearest first: {chain:?}");
    assert_eq!(chain, ["-", "y", "w", "y", "x", "-"], "setup: the nearest `.y` is under `.w`, the farther under `.x`");
    const X_Y_Z: Selector = Selector::Complex(&Complex::new(
        &[Simple::Class("z")],
        &[Step::descendant(&[Simple::Class("y")]), Step::child(&[Simple::Class("x")])],
    ));
    let got = sizes_of::<Backtrack>(&[Rule::new(X_Y_Z, Patch::new().font_size(43.0))]);
    assert_eq!(got[z], 43.0, "`.x > .y .z` must match through the farther `.y`; a walk that stops at the first `.y` does not");
    let moved = got.iter().filter(|s| **s == 43.0).count();
    assert_eq!(moved, 1, "`.x > .y .z` matched {moved} nodes, want the `.z` alone");
}

/// The chain's specificity counts every compound, as CSS does: `#card
/// .row` (1, 1, 0) beats `.row` and `#card`'s plain `.row` rule alike.
#[test]
fn a_chain_counts_every_compound_in_its_specificity() {
    assert_eq!(CARD_DESC_ROW.specificity(), Selector::Id("x").specificity() + Selector::Class("x").specificity());
    let got = sizes_of::<Cards>(&[
        Rule::new(CARD_DESC_ROW, Patch::new().font_size(42.0)),
        Rule::new(Selector::Class("row"), Patch::new().font_size(30.0)),
    ]);
    assert_eq!(got[ROW_DEEP], 42.0, "`#card .row` must beat `.row`, written after it");
    assert_eq!(got[ROW_STRAY], 30.0);
}

// ---------------------------------------------------------------------
// M62/T62.7a (`docs/lss-selectors-decision.md` §3.3): `:state` parts.

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct HoverCard {
    #[widget_id("a")]
    #[widget_class("title")]
    a: Label,
    #[widget_id("b")]
    #[widget_class("title")]
    b: Label,
}

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct HoverPage {
    #[widget_id("card")]
    card: HoverCard,
    #[widget_id("other")]
    other: Label,
}

/// `HoverPage`'s table: 0 the root, 1 `#card`, 2 `#a`, 3 `#b`, 4 `#other`.
const H_ROOT: u32 = 0;
const H_CARD: u32 = 1;
const H_A: u32 = 2;
const H_B: u32 = 3;
const H_OTHER: u32 = 4;

fn hover_setup() {
    let t = <HoverPage as Widget>::SUB_TABLE;
    let wids: Vec<&str> = t.iter().map(|d| d.wid).collect();
    assert_eq!(wids, ["", "card", "a", "b", "other"], "setup: the table's order");
    assert_eq!((t[2].parent, t[3].parent, t[4].parent), (H_CARD, H_CARD, H_ROOT), "setup: the parents");
}

/// A `Selector::Complex` as a `const`, so its parts are `'static` where
/// a test builds one inline.
macro_rules! state {
    ($parts:expr, $steps:expr) => {{
        const S: Selector = Selector::Complex(&Complex::new($parts, $steps));
        S
    }};
}

const CARD_HOVERED_TITLE: Selector =
    state!(&[Simple::Class("title")], &[Step::descendant(&[Simple::Id("card"), Simple::State(StateSet::HOVERED)])]);

/// The styles `sheet` gives `HoverPage` under `live`, sorted as a host
/// sorts a sheet.
fn under(sheet: &[Rule], live: Interaction) -> Vec<Style> {
    let mut sorted = sheet.to_vec();
    let mut styles = vec![Style::default(); <HoverPage as Widget>::SUB_TABLE.len()];
    cascade_with(
        <HoverPage as Widget>::SUB_TABLE,
        <HoverPage as Widget>::SEEDS,
        Stylesheet::sort(&mut sorted),
        &Palette::LIGHT,
        &live,
        &mut styles,
    );
    styles
}

fn hovering(n: Option<u32>) -> Interaction<'static> {
    Interaction::new(n, None, None, false)
}

/// **`:hovered` is the hit node and every ancestor of it**, as CSS's
/// `:hover` (the owner, 2026-11-23): with the pointer on `#a`,
/// `#card:hovered .title` styles both titles, and `.title:hovered` only
/// `#a`. On `#other`, or on nothing, neither.
#[test]
fn a_hovered_part_holds_on_the_hit_node_and_every_ancestor() {
    hover_setup();
    let sheet = [
        Rule::new(CARD_HOVERED_TITLE, Patch::new().font_size(30.0)),
        Rule::new(state!(&[Simple::Class("title"), Simple::State(StateSet::HOVERED)], &[]), Patch::new().font_weight(700.0)),
    ];
    let rest = Style::default();
    let on_a = under(&sheet, hovering(Some(H_A)));
    let sizes: Vec<f32> = on_a.iter().map(|s| s.font_size).collect();
    println!("pointer on #a: sizes {sizes:?}, weights {:?}", on_a.iter().map(|s| s.font_weight).collect::<Vec<_>>());
    assert_eq!(on_a[H_B as usize].font_size, 30.0, "`#card:hovered .title` must style `#b` while the pointer is on its sibling `#a`: an ancestor of the hit node is hovered");
    assert_eq!(on_a[H_A as usize].font_size, 30.0, "`#card:hovered .title` must style `#a`, the hit node, under `#card`");
    assert_eq!(on_a[H_A as usize].font_weight, 700.0, "`.title:hovered` must style the hit node");
    assert_eq!(on_a[H_B as usize].font_weight, rest.font_weight, "`.title:hovered` styled `#b`, which is not hovered");
    for (n, why) in [(Some(H_OTHER), "on `#other`"), (Some(H_ROOT), "on the root"), (None, "over nothing")] {
        let s = under(&sheet, hovering(n));
        assert_eq!(
            (s[H_A as usize].font_size, s[H_B as usize].font_size),
            (rest.font_size, rest.font_size),
            "with the pointer {why}, `#card` is not hovered"
        );
    }
    // An index the table does not have hovers nothing.
    let s = under(&sheet, hovering(Some(99)));
    assert_eq!(s[H_A as usize].font_size, rest.font_size);
}

/// **`:pressed`, `:focused` and `:focus-visible` are the node only** —
/// the decision record's §3.3: `#card:pressed .title` does not hold with
/// the press on `#a`, only on `#card` itself; `:focus-visible` needs the
/// keyboard's focus.
#[test]
fn pressed_and_focused_parts_hold_on_the_node_only() {
    hover_setup();
    let sheet = [
        Rule::new(
            state!(&[Simple::Class("title")], &[Step::descendant(&[Simple::Id("card"), Simple::State(StateSet::PRESSED)])]),
            Patch::new().font_size(31.0),
        ),
        Rule::new(state!(&[Simple::Class("title"), Simple::State(StateSet::FOCUSED)], &[]), Patch::new().font_weight(650.0)),
        Rule::new(state!(&[Simple::State(StateSet::FOCUS_VISIBLE)], &[]), Patch::new().focus_ring(3)),
    ];
    let a = H_A as usize;
    let s = under(&sheet, Interaction::new(None, Some(H_A), None, false));
    assert_ne!(s[a].font_size, 31.0, "`#card:pressed .title` held with the press on `#a`: `:pressed` is the node only");
    let s = under(&sheet, Interaction::new(None, Some(H_CARD), None, false));
    assert_eq!((s[a].font_size, s[H_B as usize].font_size), (31.0, 31.0), "`#card:pressed .title` with `#card` pressed");
    let s = under(&sheet, Interaction::new(None, None, Some(H_A), false));
    assert_eq!(s[a].font_weight, 650.0, "`.title:focused` on the focused title");
    assert_ne!(s[H_B as usize].font_weight, 650.0, "`.title:focused` on a title without focus");
    assert_ne!(s[a].focus_ring, 3, "`:focus-visible` held on a pointer's focus");
    let s = under(&sheet, Interaction::new(None, None, Some(H_A), true));
    assert_eq!(s[a].focus_ring, 3, "`:focus-visible` with the keyboard's focus");
    assert_ne!(s[H_CARD as usize].focus_ring, 3, "`:focus-visible` on an ancestor of the focused node");
}

/// The marks [`restyle_states`] made, as (start, end) pairs.
fn restyle(sheet: &[Rule], styles: &mut [Style], was: Interaction, now: Interaction) -> (Restyled, Vec<(usize, usize)>) {
    let mut marked = Vec::new();
    let got = restyle_states::<HoverPage>(Stylesheet::new(sheet), &Palette::LIGHT, styles, &was, &now, &mut |r| {
        marked.push((r.start, r.end))
    });
    println!("{:?} -> {:?}: {got:?}, marked {marked:?}", was.hovered(), now.hovered());
    (got, marked)
}

/// **Only the named nodes whose hovered bit changed are re-cascaded**
/// (the owner, 2026-11-23). With `#card:hovered .title` alone:
///
/// - entering on `#a` changes the bit on `#a`, `#card` and the root; only
///   `#card` is named, so `#card`'s subtree (3 nodes) is re-cascaded, and
///   nothing at the root;
/// - moving from `#a` to `#b`, two children of `#card`, changes neither
///   `#card` nor anything above it: nothing is re-cascaded;
/// - leaving `#b` for `#other` re-cascades `#card`'s subtree again, and
///   not `#other`, which no rule names;
/// - entering on `#other` re-cascades nothing at all, the root included;
///   with a rule naming the root (`HoverPage:hovered .title`), the root's
///   whole subtree.
///
/// Debug builds check each call against a full cascade
/// (`restyle_states`' witness), so a set too small panics here as well.
#[test]
fn a_hover_move_re_cascades_only_named_nodes_whose_bit_changed() {
    hover_setup();
    let sheet = [Rule::new(CARD_HOVERED_TITLE, Patch::new().font_size(30.0))];
    let mut styles = under(&sheet, Interaction::NONE);
    let none = Interaction::NONE;
    let card = (H_CARD as usize, H_OTHER as usize);
    let (got, marked) = restyle(&sheet, &mut styles, none, hovering(Some(H_A)));
    assert_eq!((got, marked), (Restyled { roots: 1, nodes: 3 }, vec![card]), "entering on `#a`: `#card`'s subtree");
    assert_eq!(styles[H_B as usize].font_size, 30.0, "setup: the re-cascade restyled `#b`");
    let (got, marked) = restyle(&sheet, &mut styles, hovering(Some(H_A)), hovering(Some(H_B)));
    assert_eq!(got, Restyled::default(), "a move between two children of `#card` re-cascaded {marked:?}: nothing at or above `#card` changed");
    let (got, marked) = restyle(&sheet, &mut styles, hovering(Some(H_B)), hovering(Some(H_OTHER)));
    assert_eq!((got, marked), (Restyled { roots: 1, nodes: 3 }, vec![card]), "leaving `#card` for `#other`");
    assert_eq!(styles[H_B as usize].font_size, Style::default().font_size, "setup: the re-cascade reverted `#b`");
    let (got, marked) = restyle(&sheet, &mut styles, none, hovering(Some(H_OTHER)));
    assert_eq!(got, Restyled::default(), "entering on `#other`, with no rule naming the root, re-cascaded {marked:?}");
    // A rule naming the root: entering anywhere restyles the root's subtree.
    let rooted = [Rule::new(
        state!(&[Simple::Class("title")], &[Step::descendant(&[Simple::Kind("HoverPage"), Simple::State(StateSet::HOVERED)])]),
        Patch::new().font_size(32.0),
    )];
    let mut styles = under(&rooted, Interaction::NONE);
    let (got, marked) = restyle(&rooted, &mut styles, none, hovering(Some(H_OTHER)));
    assert_eq!((got, marked), (Restyled { roots: 1, nodes: 5 }, vec![(0, 5)]), "a rule naming the root, entering on `#other`");
    assert_eq!(styles[H_A as usize].font_size, 32.0);
    // A sheet with no state re-cascades nothing, whatever moved.
    let plain = [Rule::new(Selector::Class("title"), Patch::new().font_size(33.0))];
    let mut styles = under(&plain, Interaction::NONE);
    let (got, _) = restyle(&plain, &mut styles, none, hovering(Some(H_A)));
    assert_eq!(got, Restyled::default(), "a sheet with no `:state` part");
}

/// The press and the focus re-cascade the old node and the new one, when
/// a rule names them; a `:focus-visible` rule reacts to the keyboard flag
/// alone.
#[test]
fn a_press_or_focus_move_re_cascades_the_named_old_and_new_nodes() {
    hover_setup();
    let sheet = [
        Rule::new(state!(&[Simple::Class("title"), Simple::State(StateSet::PRESSED)], &[]), Patch::new().font_size(34.0)),
        Rule::new(state!(&[Simple::Id("other"), Simple::State(StateSet::FOCUS_VISIBLE)], &[]), Patch::new().focus_ring(3)),
    ];
    let mut styles = under(&sheet, Interaction::NONE);
    let press = |n| Interaction::new(None, Some(n), None, false);
    let (got, marked) = restyle(&sheet, &mut styles, press(H_A), press(H_B));
    assert_eq!((got.roots, marked), (2, vec![(2, 3), (3, 4)]), "the press moved from `#a` to `#b`");
    let (got, _) = restyle(&sheet, &mut styles, press(H_B), press(H_CARD));
    assert_eq!(got.roots, 1, "`#card` is no `.title`: only `#b` is re-cascaded");
    let focus = |v| Interaction::new(None, Some(H_CARD), Some(H_OTHER), v);
    let mut styles = under(&sheet, focus(false));
    let (got, marked) = restyle(&sheet, &mut styles, focus(false), focus(true));
    assert_eq!((got.roots, marked), (1, vec![(4, 5)]), "the keyboard flag on `#other`'s focus");
    assert_eq!(styles[H_OTHER as usize].focus_ring, 3);
}

// ---------------------------------------------------------------------
// M62/T62.7b (`docs/lss-selectors-decision.md` §3.3): widget states.

use fulgurite::style::{restyle_widget_states, Watched, WidgetStates};
use fulgurite_widgets::{CheckBox, Collapsible, Labelled};

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct SecBody {
    #[widget_class("hint")]
    hint: Label,
}

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct Prefs {
    #[widget_id("ok")]
    ok: CheckBox<()>,
    /// A wrapper that adds no node: its index is the toggle's.
    #[widget_id("maybe")]
    maybe: Option<CheckBox<()>>,
    /// A wrapper that has a node of its own, the toggle one below it.
    labelled: Labelled<CheckBox<()>>,
    #[widget_id("sec")]
    sec: Collapsible<SecBody>,
    #[widget_id("plain")]
    plain: Label,
}

/// `Prefs`' table, found rather than assumed: the indices of `#ok`,
/// `#maybe`, the labelled toggle, `#sec`, its `.hint` and `#plain`.
fn prefs_at() -> (usize, usize, usize, usize, usize, usize) {
    let t = <Prefs as Widget>::SUB_TABLE;
    let by_id = |w: &str| t.iter().position(|d| d.wid == w).unwrap_or_else(|| panic!("setup: no `#{w}`"));
    let seeds = <Prefs as Widget>::SEEDS;
    let hint = t.iter().position(|d| d.classes == ["hint"]).expect("setup: a `.hint`");
    let kinds: Vec<&str> = seeds.iter().map(|s| s.kind).collect();
    // The labelled toggle is the `Toggle` whose parent is not the root.
    let inner = (0..t.len())
        .find(|&i| kinds[i] == kinds[by_id("ok")] && t[i].parent != 0)
        .expect("setup: the toggle inside `Labelled`");
    println!("Prefs: kinds {kinds:?}, the labelled toggle {inner}, under {}", t[inner].parent);
    (by_id("ok"), by_id("maybe"), inner, by_id("sec"), hint, by_id("plain"))
}

const OK_CHECKED: Selector = state!(&[Simple::Id("ok"), Simple::State(StateSet::CHECKED)], &[]);
const SEC_EXPANDED_HINT: Selector =
    state!(&[Simple::Class("hint")], &[Step::descendant(&[Simple::Id("sec"), Simple::State(StateSet::EXPANDED)])]);
const ANY_CHECKED: Selector = state!(&[Simple::State(StateSet::CHECKED)], &[]);

/// `ui` cascaded whole under `sheet`, with its widget states watched — what
/// a host does when it takes a sheet.
fn prefs_styled(ui: &Prefs, sheet: Stylesheet, widgets: &mut WidgetStates) -> Vec<Style> {
    widgets.watch(ui, sheet);
    let mut styles = vec![Style::default(); <Prefs as Widget>::SUB_TABLE.len()];
    cascade_with(
        <Prefs as Widget>::SUB_TABLE,
        <Prefs as Widget>::SEEDS,
        sheet,
        &Palette::LIGHT,
        &Interaction::NONE.with_widgets(widgets.as_slice()),
        &mut styles,
    );
    styles
}

/// **A widget state is read from the snapshot, and only there**: the
/// matcher holds `#ok:checked` on node `ok` when the snapshot says
/// `CHECKED`, not when it says `UNCHECKED` or does not list the node, and
/// `:unchecked` never holds on a node that is no two-state control.
#[test]
fn a_widget_state_part_reads_the_snapshot_and_never_the_tree() {
    let (ok, _, _, _, _, plain) = prefs_at();
    let sheet = [
        Rule::new(OK_CHECKED, Patch::new().font_size(40.0)),
        Rule::new(state!(&[Simple::Id("plain"), Simple::State(StateSet::UNCHECKED)], &[]), Patch::new().font_size(44.0)),
    ];
    let mut sorted = sheet.to_vec();
    let sheet = Stylesheet::sort(&mut sorted);
    let run = |snap: &[Watched]| {
        let mut s = vec![Style::default(); <Prefs as Widget>::SUB_TABLE.len()];
        let live = Interaction::NONE.with_widgets(snap);
        cascade_with(<Prefs as Widget>::SUB_TABLE, <Prefs as Widget>::SEEDS, sheet, &Palette::LIGHT, &live, &mut s);
        s
    };
    let on = run(&[Watched::new(ok as u32, StateSet::CHECKED)]);
    let off = run(&[Watched::new(ok as u32, StateSet::UNCHECKED)]);
    let unlisted = run(&[]);
    println!("#ok: on {}, off {}, unlisted {}", on[ok].font_size, off[ok].font_size, unlisted[ok].font_size);
    assert_eq!(on[ok].font_size, 40.0, "`#ok:checked` with the snapshot saying CHECKED");
    assert_ne!(off[ok].font_size, 40.0, "`#ok:checked` held with the snapshot saying UNCHECKED");
    assert_ne!(unlisted[ok].font_size, 40.0, "`#ok:checked` held on a node the snapshot does not list");
    assert_ne!(on[plain].font_size, 44.0, "`#plain:unchecked` held on a label");
    assert_eq!(sheet.states(), StateSet::CHECKED.union(StateSet::UNCHECKED));
}

/// **`watch` lists the nodes a widget-state compound names, and asks each
/// by table index**: `#ok:checked` lists `#ok` alone; `:checked` every node
/// (a kind-free compound names them all); `#sec:expanded .hint` lists
/// `#sec`, named in a step; a sheet with no widget state lists nothing.
///
/// And **a wrapper is never the receiver**: the toggle in `Option` answers
/// through it (the `Option` adds no node), and the toggle in `Labelled` at
/// its own index, one below the wrapper's.
#[test]
fn watch_lists_the_named_nodes_and_asks_each_by_index() {
    let (ok, maybe, inner, sec, _, _) = prefs_at();
    let mut ui = Prefs { maybe: Some(CheckBox::default()), ..Prefs::default() };
    ui.maybe.as_mut().expect("setup").on = true;
    ui.labelled.control.on = true;
    ui.sec.set_open(true);
    let listed = |rules: &[Rule]| {
        let mut sorted = rules.to_vec();
        let mut w = WidgetStates::new();
        w.watch(&ui, Stylesheet::sort(&mut sorted));
        let got: Vec<(usize, u16)> = w.as_slice().iter().map(|x| (x.node as usize, x.state.bits())).collect();
        println!("{got:?}");
        got
    };
    let (c, u, e) = (StateSet::CHECKED.bits(), StateSet::UNCHECKED.bits(), StateSet::EXPANDED.bits());
    assert_eq!(listed(&[Rule::new(OK_CHECKED, Patch::new())]), [(ok, u)], "`#ok:checked` watches `#ok`, unchecked");
    let all = listed(&[Rule::new(ANY_CHECKED, Patch::new())]);
    assert_eq!(all.len(), <Prefs as Widget>::SUB_TABLE.len(), "`:checked` names every node");
    assert!(all.contains(&(maybe, c)), "the toggle inside `Option` answered through it: {all:?}");
    assert!(all.contains(&(inner, c)), "the toggle inside `Labelled` answered at its own index: {all:?}");
    assert!(all.contains(&(sec, e)), "`#sec` answered expanded: {all:?}");
    assert_eq!(listed(&[Rule::new(SEC_EXPANDED_HINT, Patch::new())]), [(sec, e)], "a step names `#sec`");
    assert!(listed(&[Rule::new(Selector::Id("ok"), Patch::new())]).is_empty(), "a sheet with no widget state");
}

/// **A flip re-cascades only the named node whose state changed** — the
/// count gate, as T62.7a's hover gate. Under `CheckBox:checked` and
/// `#sec:expanded .hint`, with three checkboxes and `#sec` watched:
///
/// - nothing changed: nothing re-cascaded;
/// - `#ok` flips: `#ok`'s subtree (1 node), and the style follows;
/// - `#sec` opens: `#sec`'s subtree (`#sec`, its body and `.hint`);
/// - both at once: two roots.
///
/// Debug builds check each call against a full cascade under the new
/// snapshot, so a set too small panics here as well.
#[test]
fn a_flip_re_cascades_only_the_named_node_whose_state_changed() {
    let (ok, _, _, sec, hint, _) = prefs_at();
    let t = <Prefs as Widget>::SUB_TABLE;
    let kind = <Prefs as Widget>::SEEDS[ok].kind;
    assert_eq!(kind, "checkbox", "setup: a checkbox's kind");
    let rules = [
        Rule::new(state!(&[Simple::Kind("checkbox"), Simple::State(StateSet::CHECKED)], &[]), Patch::new().font_size(40.0)),
        Rule::new(SEC_EXPANDED_HINT, Patch::new().font_size(41.0)),
    ];
    let mut sorted = rules.to_vec();
    let sheet = Stylesheet::sort(&mut sorted);
    let mut ui = Prefs { maybe: Some(CheckBox::default()), ..Prefs::default() };
    let mut widgets = WidgetStates::new();
    let mut styles = prefs_styled(&ui, sheet, &mut widgets);
    println!("watched: {:?}", widgets.as_slice());
    assert_eq!(widgets.as_slice().len(), 4, "setup: three checkboxes and `#sec` watched");
    let mut step = |ui: &Prefs, styles: &mut Vec<Style>| {
        let mut marked = Vec::new();
        let got = restyle_widget_states(ui, sheet, &Palette::LIGHT, &Interaction::NONE, &mut widgets, styles, &mut |r| {
            marked.push((r.start, r.end))
        });
        println!("{got:?}, marked {marked:?}");
        (got, marked)
    };
    let (got, _) = step(&ui, &mut styles);
    assert_eq!(got, Restyled::default(), "nothing changed, so nothing is re-cascaded");
    ui.ok.on = true;
    let (got, marked) = step(&ui, &mut styles);
    assert_eq!((got, marked), (Restyled { roots: 1, nodes: 1 }, vec![(ok, ok + 1)]), "`#ok` flipped: its subtree alone");
    assert_eq!(styles[ok].font_size, 40.0, "`checkbox:checked` follows the flip");
    ui.sec.set_open(true);
    let sec_end = fulgurite::style::subtree_range(t, sec).end;
    let (got, marked) = step(&ui, &mut styles);
    assert_eq!(
        (got, marked),
        (Restyled { roots: 1, nodes: (sec_end - sec) as u32 }, vec![(sec, sec_end)]),
        "`#sec` opened: its subtree alone"
    );
    assert_eq!(styles[hint].font_size, 41.0, "`#sec:expanded .hint` follows the open");
    ui.ok.on = false;
    ui.sec.set_open(false);
    let (got, _) = step(&ui, &mut styles);
    assert_eq!(got.roots, 2, "two flips, two roots");
    assert_ne!(styles[hint].font_size, 41.0, "the close reverted `.hint`");
    assert_ne!(styles[ok].font_size, 40.0, "the uncheck reverted `#ok`");
}
