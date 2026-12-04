//! What a runtime stylesheet swap costs, at scale — the operation a
//! class toggle performs (M8c T8c.4).
use benches::{bench, bench_cpu, Ten10};
use fulgurite::style::{Edges, Length, Patch, Rule, Selector, Simple, Stylesheet};
use fulgurite::{pass, Color, StaticTree, Style, Widget};
use fulgurite_widgets::ops::{Fixed, Label, Spacer};
use fulgurite_widgets::Markdown;

/// **Sixteen `Markdown`s in a derived column** — K87c's arm (M87/T87.1,
/// `docs/plan-markdown.md`). `Ten10`, which every other row times, holds no
/// `Markdown`, so no existing row could see the two part nodes T87.2 built
/// into each one; this tree is where they landed. `NODE_COUNT` is asserted
/// before timing: 17. **K87c fired** (T87.2): with the parts the tree was
/// 49 nodes and this row 3.4x its parent's, so the parts were withdrawn
/// and a `Markdown` is one node again (`docs/results-markdown.md`, K87c).
#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct Md16 {
    m0: Markdown, m1: Markdown, m2: Markdown, m3: Markdown,
    m4: Markdown, m5: Markdown, m6: Markdown, m7: Markdown,
    m8: Markdown, m9: Markdown, m10: Markdown, m11: Markdown,
    m12: Markdown, m13: Markdown, m14: Markdown, m15: Markdown,
}

/// The `Markdown` table's node count this arm expects: 17, one node per
/// `Markdown` (49 while T87.2's withdrawn parts were built).
const MD16_NODES: usize = 17;

// ---- M62/T62.0: a tree that carries ids and classes -------------------
//
// `Ten10` carries no id and no class, and since M92/T92.63 such a node
// skips the cascade's `Id` and `Class` levels outright. A compound or a
// combinator whose subject has an id or a class part would be skipped for
// every node of it, so a K62 arm on `Ten10` would time the skip and not
// the matcher (`docs/plan-lss-selectors.md` §7.2 item 6). `Named10` is
// `Ten10`'s shape node for node (901 nodes, the same five-node rows, the
// same nesting) with ids and classes on it. Ids repeat across the copies
// of a composite, as a type's field ids do in every real tree, so an `Id`
// rule matches many nodes.

/// Five nodes, `Item`'s shape: two of them carry an id, three a class.
#[derive(StaticTree, Default)]
#[widget(row, spacing = 4.0)]
struct NRow {
    #[widget_class(icon)]
    icon: Fixed,
    #[widget_id("name")]
    #[widget_class(label, primary)]
    name: Label,
    gap: Spacer,
    #[widget_id("size")]
    #[widget_class(label)]
    size: Label,
}

/// 22 nodes, `Card`'s shape.
#[derive(StaticTree, Default)]
#[widget(column, spacing = 2.0)]
struct NCard {
    #[widget_id("title")]
    #[widget_class(heading)]
    title: Label,
    #[widget_id("r1")]
    #[widget_class(row)]
    r1: NRow,
    #[widget_id("r2")]
    #[widget_class(row, alt)]
    r2: NRow,
    #[widget_id("r3")]
    #[widget_class(row)]
    r3: NRow,
    #[widget_id("r4")]
    #[widget_class(row, alt)]
    r4: NRow,
}

/// 90 nodes, `Block`'s shape.
#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct NBlock {
    #[widget_id("btitle")]
    #[widget_class(heading)]
    title: Label,
    #[widget_id("c1")]
    #[widget_class(card)]
    c1: NCard,
    #[widget_id("c2")]
    #[widget_class(card)]
    c2: NCard,
    #[widget_id("c3")]
    #[widget_class(card, wide)]
    c3: NCard,
    #[widget_id("c4")]
    #[widget_class(card)]
    c4: NCard,
}

/// 901 nodes, `Ten10`'s shape: ten `NBlock`s under a root.
#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct Named10 {
    #[widget_id("b0")]
    #[widget_class(block)]
    a: NBlock,
    #[widget_id("b1")]
    #[widget_class(block)]
    b: NBlock,
    #[widget_id("b2")]
    #[widget_class(block)]
    c: NBlock,
    #[widget_id("b3")]
    #[widget_class(block)]
    d: NBlock,
    #[widget_id("b4")]
    #[widget_class(block)]
    e: NBlock,
    #[widget_id("b5")]
    #[widget_class(block)]
    f: NBlock,
    #[widget_id("b6")]
    #[widget_class(block)]
    g: NBlock,
    #[widget_id("b7")]
    #[widget_class(block)]
    h: NBlock,
    #[widget_id("b8")]
    #[widget_class(block)]
    i: NBlock,
    #[widget_id("b9")]
    #[widget_class(block)]
    j: NBlock,
}

/// How many nodes of `Named10` the selector matches — `style::matches`'s
/// rule, restated so the arm can print what each rule did.
fn named_matches(sel: &Selector) -> usize {
    let table = <Named10 as Widget>::SUB_TABLE;
    let seeds = <Named10 as Widget>::SEEDS;
    table
        .iter()
        .zip(seeds)
        .filter(|(d, s)| match sel {
            Selector::Id(id) => d.wid == *id,
            Selector::Class(c) => d.classes.contains(c),
            Selector::Kind(k) => s.kind == *k,
            Selector::Any => true,
            Selector::Complex(c) => c.subject().iter().all(|p| match *p {
                Simple::Id(id) => d.wid == id,
                Simple::Class(c) => d.classes.contains(&c),
                Simple::Kind(k) => s.kind == k,
                Simple::Any => true,
                // Under no interaction, as the arms cascade.
                Simple::State(_) => false,
            }),
        })
        .count()
}

/// K62.1's sheet on `Named10`: six simple rules, two per level that has
/// a skip (`Id`, `Class`) and two `Kind`, each matching nodes.
fn k62_small() -> Vec<Rule> {
    vec![
        Rule::new(Selector::Kind("label"), Patch::new().color(Color(20, 24, 34, 255)).font_size(14.0)),
        Rule::new(Selector::Kind("NCard"), Patch::new().radius(6.0)),
        Rule::new(Selector::Class("row"), Patch::new().padding(Edges::all(4.0))),
        Rule::new(Selector::Class("heading"), Patch::new().font_weight(600.0)),
        Rule::new(Selector::Id("name"), Patch::new().font_size(15.0)),
        Rule::new(Selector::Id("c2"), Patch::new().background(Color(250, 250, 252, 255))),
    ]
}

/// K62.2's sheet on `Named10`, **showcase-sized**: 111 rules, as many as
/// `examples/showcase/showcase.lss` lowers to, in its proportions — mostly
/// `Id` rules, a few `Class` and `Kind` rules. 20 of the `Id` rules name
/// an id the tree carries; the other 70 name ids it does not, as a real
/// sheet styles screens that are not showing. Every rule here is simple.
/// **K62.2's other arm (T62.6) is this sheet with each matching rule's
/// subject behind a descendant step that holds on every node it matched**
/// (`.block .name` for `#name`, and so on), so the two arms style the
/// same nodes the same way and differ only in the matcher.
fn k62_showcase() -> Vec<Rule> {
    let leak = |s: String| -> &'static str { Box::leak(s.into_boxed_str()) };
    let mut ids: Vec<&'static str> = vec!["name", "size", "title", "btitle", "r1", "r2", "r3", "r4", "c1", "c2", "c3", "c4"];
    ids.extend((0..10).map(|k| leak(format!("b{k}"))).take(8));
    assert_eq!(ids.len(), 20, "setup: 20 matching ids");
    let mut sheet: Vec<Rule> = ids
        .iter()
        .map(|id| Rule::new(Selector::Id(id), Patch::new().padding(Edges::all(4.0)).font_size(13.0).font_weight(600.0)))
        .collect();
    sheet.extend((0..70).map(|k| {
        Rule::new(Selector::Id(leak(format!("off{k}"))), Patch::new().padding(Edges::all(2.0)).font_size(12.0))
    }));
    for c in ["row", "alt", "card", "wide", "block", "heading", "label", "primary", "icon"] {
        sheet.push(Rule::new(Selector::Class(c), Patch::new().background(Color(226, 232, 240, 255)).radius(6.0)));
    }
    for k in 0..7 {
        sheet.push(Rule::new(Selector::Class(leak(format!("offc{k}"))), Patch::new().radius(3.0)));
    }
    for k in ["label", "fixed", "NRow", "NCard", "NBlock"] {
        sheet.push(Rule::new(Selector::Kind(k), Patch::new().color(Color(20, 24, 34, 255)).font_size(14.0)));
    }
    assert_eq!(sheet.len(), 111, "setup: the showcase-sized sheet has {} rules, not 111", sheet.len());
    sheet
}

/// **K62.2's other arm** (M62/T62.6): [`k62_showcase`] with each matching
/// rule's subject behind a descendant step that holds on every node it
/// matched — `.block X` for a rule matching inside a block, `Named10 X`
/// for one matching a block itself — so the two sheets style the same
/// nodes the same way (`the_descendant_twin_styles_as_the_simple_sheet`)
/// and differ only in the matcher. The 77 rules that match nothing stay
/// simple, as they are in a real sheet's screens that are not showing.
fn k62_showcase_descendant() -> Vec<Rule> {
    use fulgurite::style::{Complex, Step};
    let leak_parts = |p: Simple| -> &'static [Simple] { Box::leak(vec![p].into_boxed_slice()) };
    let block: &'static [Step] = Box::leak(vec![Step::descendant(&[Simple::Class("block")])].into_boxed_slice());
    let root: &'static [Step] = Box::leak(vec![Step::descendant(&[Simple::Kind("Named10")])].into_boxed_slice());
    k62_showcase()
        .into_iter()
        .map(|r| {
            if named_matches(&r.selector) == 0 {
                return r;
            }
            let part = match r.selector {
                Selector::Id(s) => Simple::Id(s),
                Selector::Class(s) => Simple::Class(s),
                Selector::Kind(s) => Simple::Kind(s),
                Selector::Any => Simple::Any,
                Selector::Complex(_) => unreachable!("k62_showcase is simple"),
            };
            // A block itself is under the root; everything else, under a block.
            let on_block = matches!(r.selector, Selector::Class("block") | Selector::Kind("NBlock"))
                || matches!(r.selector, Selector::Id(s) if s.starts_with('b') && s.len() == 2);
            let steps = if on_block { root } else { block };
            let c: &'static Complex = Box::leak(Box::new(Complex::new(leak_parts(part), steps)));
            Rule::new(Selector::Complex(c), r.patch)
        })
        .collect()
}

/// Print what each rule of `sheet` matched on `Named10`, or a summary
/// for a long sheet, so an arm whose rules match nothing is visible.
fn print_matches(name: &str, sheet: &[Rule], each: bool) {
    let table = <Named10 as Widget>::SUB_TABLE;
    let counts: Vec<usize> = sheet.iter().map(|r| named_matches(&r.selector)).collect();
    if each {
        for (r, n) in sheet.iter().zip(&counts) {
            println!("   {:?} matched {n} of {} nodes", r.selector, table.len());
        }
    }
    let live = counts.iter().filter(|n| **n > 0).count();
    let pairs: usize = counts.iter().sum();
    println!(
        "   {name}: {} rules, {live} match at least one node, {pairs} (node, rule) matches over {} nodes",
        sheet.len(),
        table.len()
    );
    assert!(live > 0, "setup: no rule of {name} matches a node of Named10");
}

fn main() {
    let sheet: Vec<Rule> = vec![
        Rule::new(Selector::Kind("Ten10"), Patch::new().font_size(15.0)),
        Rule::new(Selector::Kind("Leaf"), Patch::new().font_size(16.0)),
    ];
    let mut app = Ten10::default();
    let mut styles: Vec<Style> = pass::default_styles(&app);
    // Every sheet below is put in the cascade's order once, outside the
    // timed loop (M62/T62.5), so `Stylesheet::new`'s check holds and
    // costs one walk of the rules per call, as a host's does.
    let mut sheet = sheet;
    Stylesheet::sort(&mut sheet);
    println!("cascade: a runtime stylesheet swap, {} nodes\n", Ten10::NODE_COUNT);
    bench("cascade_deep (whole table)", 20_000, || {
        fulgurite::style::cascade_deep(&mut app, Stylesheet::new(&sheet), &mut styles);
        styles.len() as u64
    });

    // What a class toggle costs when it is scoped to the subtree it
    // actually changes (M8c, T8c.4). The fixture is `Ten10`: ten
    // 90-node `Block`s under a root, 901 nodes; one `Block` is a tenth
    // of the tree.
    let table = <Ten10 as Widget>::SUB_TABLE;
    let root = table
        .iter()
        .enumerate()
        .find(|(i, d)| *i > 0 && d.is_container())
        .map(|(i, _)| i)
        .expect("a container below the root");
    let span = fulgurite::style::subtree_range(table, root).len();
    bench(&format!("cascade_subtree ({span} of {} nodes)", table.len()), 20_000, || {
        fulgurite::style::cascade_subtree(&mut app, Stylesheet::new(&sheet), &mut styles, root);
        span as u64
    });
    println!("   the scoped form is what a `#[widget_id]` toggle should call");

    // **A showcase-shaped sheet** — M25/T25.1.
    //
    // The sheet above is two `Kind` rules, and `Kind("Leaf")` names no
    // kind in this tree, so `apply_to` runs about once per cascade and a
    // change to `Patch`'s size could not move the number. The showcase's
    // real sheet is 24 `Id` rules and 3 `Kind` rules, each setting several
    // fields. This one has that shape against this tree: every `Kind`
    // rule matches a kind that is present, and the `Id` rules match
    // nothing — `Ten10` carries no ids — so they cost their selector test
    // and no more, exactly as the showcase's do for every node they miss.
    let mut showcase: Vec<Rule> = (0..24)
        .map(|k| {
            let id: &'static str = Box::leak(format!("id{k}").into_boxed_str());
            Rule::new(
                Selector::Id(id),
                Patch::new().padding(Edges::all(4.0)).font_size(13.0).font_weight(600.0),
            )
        })
        .collect();
    showcase.push(Rule::new(
        Selector::Kind("label"),
        Patch::new().color(Color(20, 24, 34, 255)).font_size(14.0),
    ));
    showcase.push(Rule::new(
        Selector::Kind("fixed"),
        Patch::new().background(Color(226, 232, 240, 255)).radius(6.0).width(Length::Fixed(20.0)),
    ));
    showcase.push(Rule::new(
        Selector::Kind("Block"),
        Patch::new().padding(Edges::all(8.0)).background(Color(250, 250, 252, 255)).radius(8.0),
    ));
    // The three `Kind` rules first, as a `Stylesheet` holds them.
    Stylesheet::sort(&mut showcase);
    let matched = table.iter().enumerate().filter(|(i, _)| {
        matches!(<Ten10 as Widget>::SEEDS[*i].kind, "label" | "fixed" | "Block")
    });
    println!(
        "\nshowcase-shaped sheet: {} rules; the 3 Kind rules match {} of {} nodes",
        showcase.len(),
        matched.count(),
        table.len()
    );
    bench("cascade_deep (showcase-shaped sheet)", 20_000, || {
        fulgurite::style::cascade_deep(&mut app, Stylesheet::new(&showcase), &mut styles);
        styles.len() as u64
    });

    // ---- M92/T92.63: the sheet swept (R-g-frame-9) ---------------------
    //
    // `cascade_range` tests every rule against every node, so a sheet of R
    // rules costs about nodes x R. Real sheets are mostly `Id` rules (the
    // showcase's `.lss` has 111), and an `Id` rule can match only the
    // nodes carrying its id, so bucketing them by id would leave each one
    // to the nodes it names. **The ceiling** is what the `Id` rules cost
    // here: `Ten10` carries no ids, so a bucketed cascade would pay them
    // nothing, and the `Kind`-only row (the showcase sheet's three `Kind`
    // rules) is that floor. Each row is the showcase shape scaled: R - 3
    // `Id` rules and the three `Kind` rules, in the cascade's order (the
    // `Kind` rules first, M62/T62.5).
    let kinds: Vec<Rule> = showcase[..3].to_vec();
    assert_eq!(kinds.len(), 3, "setup: the showcase sheet's Kind rules");
    bench("cascade_deep (3 Kind rules, the floor)", 20_000, || {
        fulgurite::style::cascade_deep(&mut app, Stylesheet::new(&kinds), &mut styles);
        styles.len() as u64
    });
    for r in [10usize, 50, 100, 400] {
        let mut sheet: Vec<Rule> = (0..r - 3)
            .map(|k| {
                let id: &'static str = Box::leak(format!("id{k}").into_boxed_str());
                Rule::new(Selector::Id(id), Patch::new().padding(Edges::all(4.0)).font_size(13.0))
            })
            .collect();
        sheet.splice(0..0, kinds.iter().copied());
        assert_eq!(sheet.len(), r, "setup: the sweep's sheet has {} rules, not {r}", sheet.len());
        bench(&format!("cascade_deep ({r} rules, {} Id)", r - 3), 20_000, || {
            fulgurite::style::cascade_deep(&mut app, Stylesheet::new(&sheet), &mut styles);
            styles.len() as u64
        });
    }

    // ---- the sheet lint — M26/T26.0 ------------------------------------
    //
    // `lint_sheet_deep` runs on the same event the rows above do: a host
    // being handed a sheet. It walks every arena once *per rule*
    // (M26/T26.17 #10), and nothing has ever priced it — so a change
    // there has had no way to be judged.
    let mut found = 0u64;
    bench("lint_sheet_deep (showcase-shaped sheet)", 20_000, || {
        found = 0;
        fulgurite::style::lint_sheet_deep(&mut app, Stylesheet::new(&showcase), &mut |_| found += 1);
        found
    });
    println!(
        "   {found} findings — `Ten10` carries no ids, so every `Id` rule is reported unmatched"
    );

    // ---- K87c's arm — M87/T87.1 ----------------------------------------
    //
    // One `Kind` rule per kind the tree held: the widget and the two parts
    // T87.2 built (`markdown-link`, `markdown-quote`). Measured against
    // T87.1's commit, the parts tripped K87c and were withdrawn, so the
    // two part rules match nothing; they stay, so the row is the one K87c
    // was judged on.
    // Three `Kind` rules: in order as written.
    let md_sheet: Vec<Rule> = vec![
        Rule::new(Selector::Kind("markdown"), Patch::new().font_size(15.0)),
        Rule::new(Selector::Kind("markdown-link"), Patch::new().color(Color(37, 99, 235, 255))),
        Rule::new(Selector::Kind("markdown-quote"), Patch::new().color(Color(100, 116, 139, 255))),
    ];
    let mut md = Md16::default();
    let mut md_styles: Vec<Style> = pass::default_styles(&md);
    println!("\nmarkdown x16: NODE_COUNT {} (expected {MD16_NODES})", Md16::NODE_COUNT);
    assert_eq!(Md16::NODE_COUNT, MD16_NODES, "setup: the arm's tree is not the one K87c names");
    bench("cascade_deep (markdown x16)", 20_000, || {
        fulgurite::style::cascade_deep(&mut md, Stylesheet::new(&md_sheet), &mut md_styles);
        md_styles.len() as u64
    });

    // ---- M62/T62.0: K62.1 and K62.2's arms, on the thread's CPU clock --
    //
    // `docs/plan-lss-selectors.md` §5 and §7.2: K62.1 holds a sheet that
    // uses no compound, combinator or state to its own spread of these
    // rows; K62.2 bounds the showcase-sized sheet with descendant
    // combinators at 2x its simple twin, `k62.2 Named10 111 simple`.
    // Timed on the CPU clock (`bench_cpu`), because a K62 reading is
    // taken beside other work and must say so (§7.2 item 9).
    let ntable = <Named10 as Widget>::SUB_TABLE;
    let with_id = ntable.iter().filter(|d| !d.wid.is_empty()).count();
    let with_class = ntable.iter().filter(|d| !d.classes.is_empty()).count();
    println!(
        "\nNamed10: {} nodes, {with_id} carry an id, {with_class} carry a class (Ten10: 0 and 0)",
        ntable.len()
    );
    assert_eq!(Named10::NODE_COUNT, Ten10::NODE_COUNT, "setup: Named10 is Ten10's shape");
    assert!(with_id > 0 && with_class > 0, "setup: Named10 carries ids and classes");
    let mut named = Named10::default();
    let mut nstyles: Vec<Style> = pass::default_styles(&named);
    let mut small = k62_small();
    let mut big = k62_showcase();
    let mut chained = k62_showcase_descendant();
    Stylesheet::sort(&mut small);
    Stylesheet::sort(&mut big);
    Stylesheet::sort(&mut chained);
    print_matches("k62 small", &small, true);
    print_matches("k62 showcase-sized", &big, false);
    bench_cpu("k62.1 Ten10 2 Kind", 20_000, || {
        fulgurite::style::cascade_deep(&mut app, Stylesheet::new(&sheet), &mut styles);
        styles.len() as u64
    });
    bench_cpu("k62.1 Ten10 showcase-shaped", 20_000, || {
        fulgurite::style::cascade_deep(&mut app, Stylesheet::new(&showcase), &mut styles);
        styles.len() as u64
    });
    bench_cpu("k62.1 Named10 6 simple", 20_000, || {
        fulgurite::style::cascade_deep(&mut named, Stylesheet::new(&small), &mut nstyles);
        nstyles.len() as u64
    });
    bench_cpu("k62.2 Named10 111 simple", 20_000, || {
        fulgurite::style::cascade_deep(&mut named, Stylesheet::new(&big), &mut nstyles);
        nstyles.len() as u64
    });
    // M62/T62.6: K62.2's other arm, the same styling through 34
    // descendant steps (`k62_showcase_descendant`).
    let behind = chained.iter().filter(|r| matches!(r.selector, Selector::Complex(_))).count();
    println!("   k62 descendant twin: {behind} of {} rules behind a descendant step", chained.len());
    bench_cpu("k62.2 Named10 111 descendant", 20_000, || {
        fulgurite::style::cascade_deep(&mut named, Stylesheet::new(&chained), &mut nstyles);
        nstyles.len() as u64
    });

    // ---- M96/T96.13: the showcase's real sheet, and the rule-count cliff --
    //
    // R-j-style-3 (`docs/plan-review-fixes-c2108d4e.md`): the id-rule skip
    // M92/T92.63 measured above lists at most 32 rules that need no id
    // (`LOW_RULES`), and `examples/showcase/showcase.lss` lowers to 130
    // rules, 76 of them needing no id, so the reference application walks
    // every id rule for every node. The rows above time a 27-rule
    // "showcase-shaped" sheet that no longer resembles it. These read the
    // file itself (`fulgurite_shell::lss::load_str`, the reader a live
    // session uses), its split asserted, on `Ten10` (901 unnamed nodes, so
    // every node takes the skip when it applies): the whole sheet, and its
    // 76 no-id rules alone, the floor a working skip reaches. Then the
    // cliff, the review probe's shape: N `Kind` rules matching nothing and
    // 54 `Id` rules, at N = 31, 32 and 33.
    let src = include_str!("../../../examples/showcase/showcase.lss");
    let real: &'static mut [Rule] = Box::leak(
        fulgurite_shell::lss::load_str("showcase.lss", src, None).expect("showcase.lss lowers").into_boxed_slice(),
    );
    let real = Stylesheet::sort(real);
    let needs_id = |r: &Rule| match r.selector {
        Selector::Id(s) => !s.is_empty(),
        Selector::Complex(c) => c.subject().iter().any(|p| matches!(p, Simple::Id(s) if !s.is_empty())),
        _ => false,
    };
    let low: Vec<Rule> = real.iter().filter(|r| !needs_id(r)).copied().collect();
    let ids = real.len() - low.len();
    println!("\nshowcase.lss: {} rules, {} need no id, {ids} need one", real.len(), low.len());
    assert_eq!((real.len(), low.len(), ids), (130, 76, 54), "setup: showcase.lss is not the 76/54 sheet R-j-style-3 names");
    bench_cpu("t96.13 Ten10 showcase.lss 76/54", 20_000, || {
        fulgurite::style::cascade_deep(&mut app, real, &mut styles);
        styles.len() as u64
    });
    bench_cpu("t96.13 Ten10 showcase.lss 76 no-id", 20_000, || {
        fulgurite::style::cascade_deep(&mut app, Stylesheet::new(&low), &mut styles);
        styles.len() as u64
    });
    let cliff = |n: usize| -> Vec<Rule> {
        let leak = |s: String| -> &'static str { Box::leak(s.into_boxed_str()) };
        let mut v: Vec<Rule> =
            (0..n).map(|k| Rule::new(Selector::Kind(leak(format!("kind{k}"))), Patch::new().radius(1.0))).collect();
        v.extend((0..54).map(|k| Rule::new(Selector::Id(leak(format!("id{k}"))), Patch::new().radius(2.0))));
        Stylesheet::sort(&mut v);
        v
    };
    for n in [31usize, 32, 33] {
        let sheet = cliff(n);
        bench_cpu(&format!("t96.13 Ten10 cliff {n}+54"), 20_000, || {
            fulgurite::style::cascade_deep(&mut app, Stylesheet::new(&sheet), &mut styles);
            styles.len() as u64
        });
    }
}

/// The cascade before M62/T62.5, frozen, for the sheet-order gate below.
#[cfg(test)]
#[path = "../../../crates/fulgurite/tests/support/tiers.rs"]
mod tiers;

#[cfg(test)]
mod tests {
    use super::*;

    /// **K62's sheets style `Named10` as they did before M62/T62.5**
    /// (`docs/lss-selectors-decision.md` §1.4): the arms time the same
    /// styling the cascade produced when their baselines were taken.
    #[test]
    fn the_bench_sheets_cascade_as_the_tier_loop_did() {
        let palette = fulgurite::style::Palette::LIGHT;
        for (name, sheet) in [("k62_small", k62_small()), ("k62_showcase", k62_showcase())] {
            let styled = tiers::assert_same_as_tiers(
                name,
                <Named10 as Widget>::SUB_TABLE,
                <Named10 as Widget>::SEEDS,
                &sheet,
                &palette,
            );
            assert!(styled > 100, "setup: {name} styled only {styled} nodes");
        }
    }

    /// K62.2's two arms style `Named10` identically, so the ratio between
    /// them is the matcher's and nothing else (M62/T62.6).
    #[test]
    fn the_descendant_twin_styles_as_the_simple_sheet() {
        let (table, seeds) = (<Named10 as Widget>::SUB_TABLE, <Named10 as Widget>::SEEDS);
        let palette = fulgurite::style::Palette::LIGHT;
        let run = |mut sheet: Vec<Rule>| {
            let mut out = vec![Style::default(); table.len()];
            fulgurite::style::cascade_with(table, seeds, Stylesheet::sort(&mut sheet), &palette, &fulgurite::style::Interaction::NONE, &mut out);
            out
        };
        let twin = k62_showcase_descendant();
        let behind = twin.iter().filter(|r| matches!(r.selector, Selector::Complex(_))).count();
        println!("{behind} of {} rules behind a descendant step", twin.len());
        assert_eq!(behind, 34, "setup: every matching rule is behind a step");
        let (simple, chained) = (run(k62_showcase()), run(twin));
        for i in 0..table.len() {
            assert_eq!(chained[i], simple[i], "node {i} (`{}`) styles differently under the descendant twin", table[i].wid);
        }
    }
}
