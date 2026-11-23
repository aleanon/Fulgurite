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
        // M62/T62.6: up to two steps, of either combinator.
        _ => {
            let steps: Vec<Step> = (0..1 + r.below(2))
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
    (n(|p| matches!(p, Simple::Id(_))), n(|p| matches!(p, Simple::Class(_))), n(|p| matches!(p, Simple::Kind(_))))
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
        cascade_with(table, seeds, Stylesheet::sort(&mut sorted), &palette, &mut got);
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
