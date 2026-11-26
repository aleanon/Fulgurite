//! M63/T63.4: opacity, as a subtree's colours multiplied by its alpha
//! (`docs/plan-style-capabilities.md` §2.1 and T63.4's design record).
//!
//! What `tests/overlay.rs`' `faded_changes_only_the_alpha_of_every_command`
//! holds for the wrapper alone, this holds for a tree: **who** pushes the
//! wrapper. A node's opacity is applied by its parent's call
//! (`ops::paint_child`), so each kind of call site has a case here — the
//! derive's struct body, its enum body, an `Either`, the arena owners, the
//! pass's root — and each is shown red by routing that one site past the
//! helper. Commands are told apart by colour: every node paints a colour
//! no other node does, so a command's owner is its RGB.

use fulgurite::display::{Color, DisplayList};
use fulgurite::style::{Patch, Rule, Selector, Stylesheet};
use fulgurite::overlay::OverlaySink;
use fulgurite::{pass, Cmd, Constraints, Dyn, Either, List, NodeState, Overlays, StaticTree, Widget};
use fulgurite_widgets::ops::{Fixed, Label};
use fulgurite_widgets::Popup;

const LIMITS: Constraints = Constraints { min_w: 0.0, max_w: 400.0, min_h: 0.0, max_h: 2000.0 };

const CARD: Color = Color(10, 20, 30, 255);
const INNER: Color = Color(40, 50, 60, 255);
const AFTER: Color = Color(70, 80, 90, 255);
const TEXT: Color = Color(100, 110, 120, 255);
const ROW: Color = Color(130, 140, 150, 255);

/// Alpha 128: `opacity: 0.5`.
const HALF: u8 = 128;

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct Card {
    #[widget_id("label")]
    label: Label<String>,
    #[widget_id("inner")]
    inner: Fixed,
}

/// One row each call site paints, a kind of its own so a `Kind` rule
/// reaches exactly the node that site paints: the enum's active variant,
/// the `Either`'s branch, a `List` item's root, a `Dyn`'s island.
macro_rules! row {
    ($($name:ident),*) => {$(
        #[derive(StaticTree, Default)]
        #[widget(column, spacing = 0.0)]
        struct $name {
            cell: Fixed,
        }
    )*};
}
row!(BlockRow, BranchRow, ItemRow, IslandRow);

#[derive(StaticTree)]
enum Stage {
    #[allow(dead_code)]
    Words(Label<String>),
    Block(BlockRow),
}

impl Default for Stage {
    fn default() -> Self {
        Stage::Block(BlockRow::default())
    }
}

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct Root {
    #[widget_id("card")]
    card: Card,
    #[widget_id("stage")]
    stage: Stage,
    #[widget_id("either")]
    either: Either<BranchRow, Label<String>>,
    #[widget_id("list")]
    list: List<ItemRow>,
    #[widget_id("dyn")]
    island: Dyn<()>,
    #[widget_id("after")]
    after: Fixed,
}

fn root() -> Root {
    let mut r = Root::default();
    r.card.label.set("half".to_owned());
    r.list = List::new(vec![ItemRow::default(), ItemRow::default()]);
    r.island = Dyn::new(IslandRow::default());
    r
}

/// Colours every node by id, then `extra` on top.
fn sheet(extra: &[Rule]) -> Vec<Rule> {
    let mut s = vec![
        Rule::new(Selector::Kind("fixed"), Patch::new().color(ROW)),
        Rule::new(Selector::Id("card"), Patch::new().background(CARD)),
        Rule::new(Selector::Id("label"), Patch::new().color(TEXT)),
        Rule::new(Selector::Id("inner"), Patch::new().color(INNER)),
        Rule::new(Selector::Id("after"), Patch::new().color(AFTER)),
    ];
    // In ascending specificity, as `Stylesheet::new` requires: a kind rule
    // before the id rules.
    for r in extra {
        if matches!(r.selector, Selector::Kind(_)) {
            s.insert(0, *r);
        } else {
            s.push(*r);
        }
    }
    s
}

/// One frame of `r` under `rules`, with `root_fade` written into the root's
/// style after the cascade (no selector here names the root).
fn frame_of(r: &mut Root, rules: &[Rule], root_fade: Option<f32>) -> (DisplayList, Vec<NodeState>) {
    let mut styles = pass::default_styles(r);
    fulgurite::style::cascade_deep(r, Stylesheet::new(rules), &mut styles);
    if let Some(v) = root_fade {
        styles[0].opacity = fulgurite::Opacity::new(v);
    }
    let mut st = vec![NodeState::default(); Root::NODE_COUNT];
    pass::layout(r, &styles, &mut st, LIMITS);
    let mut list = DisplayList::new();
    pass::paint(r, &st, &mut list);
    (list, st)
}

fn frame(rules: &[Rule]) -> DisplayList {
    frame_of(&mut root(), rules, None).0
}

/// Every alpha painted in `rgb`, in paint order.
fn alphas(list: &DisplayList, rgb: Color) -> Vec<u8> {
    let same = |c: &Color| (c.0, c.1, c.2) == (rgb.0, rgb.1, rgb.2);
    list.cmds
        .iter()
        .filter_map(|c| match c {
            Cmd::Rect { color, .. } | Cmd::RoundedRect { color, .. } | Cmd::Text { color, .. } if same(color) => {
                Some(color.3)
            }
            _ => None,
        })
        .collect()
}

fn opacity(id: &'static str, v: f32) -> Rule {
    Rule::new(Selector::Id(id), Patch::new().opacity(v))
}

/// **A node's opacity fades its whole subtree, and nothing beside it** —
/// the derive's struct body. Every command of the card (its background,
/// its label's text, its inner box) at 128; its sibling at 255.
///
/// *Injection*: the derive's struct body painting a field directly
/// (`d.paint(..)`, not `ops::paint_child`) — the card's own commands keep
/// 255.
#[test]
fn an_opacity_fades_its_subtree_and_nothing_beside_it() {
    let plain = frame(&sheet(&[]));
    let half = frame(&sheet(&[opacity("card", 0.5)]));
    for (name, rgb) in [("card", CARD), ("label", TEXT), ("inner", INNER), ("after", AFTER)] {
        println!("{name}: {:?} -> {:?}", alphas(&plain, rgb), alphas(&half, rgb));
        assert!(!alphas(&plain, rgb).is_empty(), "setup: {name} painted nothing");
        assert!(alphas(&plain, rgb).iter().all(|&a| a == 255), "setup: {name} was not opaque");
    }
    for (name, rgb) in [("card", CARD), ("label", TEXT), ("inner", INNER)] {
        assert_eq!(alphas(&half, rgb), vec![HALF], "{name}, inside the card at 0.5, was not painted at {HALF}");
    }
    assert_eq!(alphas(&half, AFTER), vec![255], "the card's sibling was faded too");
    // Layout and the command count do not change: opacity is paint only.
    assert_eq!(plain.cmds.len(), half.cmds.len());
}

/// **Nested opacities multiply**: the inner box at 0.5 inside the card at
/// 0.5 paints at 64 (±1/255), the card's own background at 128.
#[test]
fn nested_opacities_multiply() {
    let l = frame(&sheet(&[opacity("card", 0.5), opacity("inner", 0.5)]));
    let (card, inner) = (alphas(&l, CARD), alphas(&l, INNER));
    println!("card {card:?}, inner {inner:?} (want [128], [64 ± 1])");
    assert_eq!(card, vec![HALF]);
    assert!(inner.len() == 1 && inner[0].abs_diff(64) <= 1, "0.5 inside 0.5 painted at {inner:?}, not 64");
}

/// **Every other kind of call site**: a derived enum's active variant, an
/// `Either`'s branch, a `List`'s items and a `Dyn`'s island, each faded by
/// a rule on the row that site paints (a kind of its own) — and the same
/// four owners faded by a rule on their own node, which their parent
/// applies, so `ops::record_fade` must have stamped it. Then the pass's
/// root.
///
/// *Injections*, one site at a time painting past `ops::paint_child`: the
/// derive's enum body, `Either::paint`, `List::paint`, `Dyn::paint` — each
/// leaves its own row at 255, named below.
#[test]
fn every_call_site_applies_its_childs_opacity() {
    let row_alphas = |rules: &[Rule]| alphas(&frame(&sheet(rules)), ROW);
    let plain = row_alphas(&[]);
    println!("rows unfaded: {plain:?}");
    // stage's block, either's branch, two list items, the island.
    assert_eq!(plain, vec![255; 5], "setup: the five rows did not all paint");
    let kind = |k: &'static str| Rule::new(Selector::Kind(k), Patch::new().opacity(0.5));
    for (what, rule, want) in [
        ("the enum's variant", kind("BlockRow"), [HALF, 255, 255, 255, 255]),
        ("Either's branch", kind("BranchRow"), [255, HALF, 255, 255, 255]),
        ("List's items", kind("ItemRow"), [255, 255, HALF, HALF, 255]),
        ("Dyn's island", kind("IslandRow"), [255, 255, 255, 255, HALF]),
        ("#stage", opacity("stage", 0.5), [HALF, 255, 255, 255, 255]),
        ("#list", opacity("list", 0.5), [255, 255, HALF, HALF, 255]),
        ("#dyn", opacity("dyn", 0.5), [255, 255, 255, 255, HALF]),
        // `Either`'s own node resolves no style ("either" is
        // `Seed::unfaded`): the rule does nothing, and the lint says so.
        ("#either", opacity("either", 0.5), [255; 5]),
    ] {
        let got = row_alphas(&[rule]);
        println!("{what} at 0.5: {got:?} (want {want:?})");
        assert_eq!(got, want, "{what} at 0.5 did not fade its own row and only it");
    }

    // The root, through `pass::paint`'s own call.
    let (l, _) = frame_of(&mut root(), &sheet(&[]), Some(0.5));
    let all: Vec<u8> = [CARD, TEXT, INNER, AFTER, ROW].iter().flat_map(|c| alphas(&l, *c)).collect();
    println!("root at 0.5: {all:?}");
    assert!(!all.is_empty() && all.iter().all(|&a| a == HALF), "the root's opacity did not reach every command");
}

/// **Hit testing ignores opacity**, as CSS's does: a card at 0 is still hit
/// where it is.
#[test]
fn a_transparent_node_is_still_hit() {
    let mut r = root();
    let (l, st) = frame_of(&mut r, &sheet(&[opacity("card", 0.0)]), None);
    assert_eq!(alphas(&l, INNER), vec![0], "setup: the card was not painted at 0");
    let i = fulgurite::style::index_of_wid(Root::SUB_TABLE, "inner").unwrap();
    let c = st[i];
    let (x, y) = (c.pos.x + c.size.w / 2.0, c.pos.y + c.size.h / 2.0);
    let hit = pass::hit_test(&r, &st, x, y).map(|h| h.node);
    println!("a hit at the inner box under opacity 0: {hit:?} (want {i})");
    assert_eq!(hit, Some(i as u32), "a transparent node was not hit");
}

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct Menu {
    #[widget_id("item")]
    item: Fixed,
}

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct Panel {
    #[widget_id("pop")]
    pop: Popup<Menu>,
    #[widget_id("below")]
    below: Fixed,
}

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct Host2 {
    #[widget_id("panel")]
    panel: Panel,
    #[widget_id("after")]
    after: Fixed,
}

/// **A popup in a faded subtree is faded in the overlay phase** — the
/// deferral carries the fade (`Painter::defer`'s second argument,
/// `Deferred::fade`), and phase 2 repaints through a wrapper of it, since
/// none of its ancestors' calls runs then.
///
/// *Injection*: phase 2 painting the deferred node without the wrapper —
/// the popup's item at 255.
#[test]
fn a_popup_in_a_faded_subtree_is_faded_in_the_overlay_phase() {
    const ITEM: Color = Color(200, 10, 10, 255);
    const BELOW: Color = Color(10, 200, 10, 255);
    let run = |fade: Option<f32>| {
        let mut r = Host2::default();
        r.panel.pop.open = true;
        let mut rules = vec![
            Rule::new(Selector::Id("item"), Patch::new().color(ITEM)),
            Rule::new(Selector::Id("below"), Patch::new().color(BELOW)),
        ];
        if let Some(v) = fade {
            rules.push(Rule::new(Selector::Id("panel"), Patch::new().opacity(v)));
        }
        let mut styles = pass::default_styles(&r);
        fulgurite::style::cascade_deep(&mut r, Stylesheet::new(&rules), &mut styles);
        let mut st = vec![NodeState::default(); Host2::NODE_COUNT];
        pass::layout(&mut r, &styles, &mut st, LIMITS);
        let mut list = DisplayList::new();
        let mut ov: Overlays<4> = Overlays::default();
        pass::paint_overlaid(&r, &st, &mut list, &mut ov);
        let entry = (ov.len() == 1).then(|| ov.entry(0));
        (alphas(&list, ITEM), alphas(&list, BELOW), entry, list)
    };
    let (item, below, entry, list) = run(None);
    println!("opaque: item {item:?}, below {below:?}, {entry:?}");
    assert_eq!((item.as_slice(), below.as_slice()), (&[255][..], &[255][..]), "setup: the popup did not paint");
    assert!(entry.is_some(), "setup: the popup was not deferred");
    // Phase 2 paints last: the item comes after the sibling's box.
    let pos = |rgb: Color| list.cmds.iter().position(|c| matches!(c, Cmd::Rect { color, .. } if (color.0, color.1, color.2) == (rgb.0, rgb.1, rgb.2)));
    assert!(pos(ITEM) > pos(BELOW), "setup: the popup painted inline, not in the overlay phase");

    let (item, below, entry, _) = run(Some(0.5));
    println!("panel at 0.5: item {item:?}, below {below:?}, {entry:?}");
    assert_eq!(below, vec![HALF], "the panel's own child was not faded");
    assert_eq!(entry.map(|e| e.fade), Some(255 - HALF), "the deferral lost the panel's fade");
    assert_eq!(item, vec![HALF], "the popup in a faded panel painted at {item:?} in the overlay phase");
}

/// **A container culls under an opacity as it does without one**: the
/// wrapper answers the surface's bounds, so a `List` far taller than the
/// viewport emits the rows a viewport can show, not all of them.
#[test]
fn a_list_culls_under_an_opacity() {
    let count = |fade: bool| {
        let mut r = root();
        r.list = List::new((0..400).map(|_| ItemRow::default()).collect());
        let rules = sheet(&[]);
        let mut styles = pass::default_styles(&r);
        fulgurite::style::cascade_deep(&mut r, Stylesheet::new(&rules), &mut styles);
        if fade {
            let at = fulgurite::style::index_of_wid(Root::SUB_TABLE, "list").unwrap();
            styles[at].opacity = fulgurite::Opacity::new(0.5);
        }
        let mut st = vec![NodeState::default(); Root::NODE_COUNT];
        pass::layout(&mut r, &styles, &mut st, Constraints { max_h: f32::INFINITY, ..LIMITS });
        let mut list = DisplayList::new();
        list.set_bounds(Some([0.0, 0.0, 400.0, 300.0]));
        pass::paint(&r, &st, &mut list);
        alphas(&list, ROW)
    };
    let (plain, half) = (count(false), count(true));
    println!("rows painted in a 300 px viewport: {} opaque, {} at 0.5 (of 400)", plain.len(), half.len());
    assert!(plain.len() < 100, "setup: the viewport culled nothing ({} rows)", plain.len());
    assert!(half.contains(&HALF), "setup: the list was not faded");
    assert_eq!(plain.len(), half.len(), "an opacity turned culling off");
}

/// **Overlapping children double-blend** — §2.1's known difference, pinned
/// so a later layer (M64) shows up as a change. The card's background and
/// the inner box inside it are two commands, each at 128: blended over a
/// backdrop they give 0.5 inner + 0.25 card + 0.25 backdrop, where a layer
/// would give 0.5 inner + 0.5 backdrop. Pinned on the stream: both
/// commands are present and both carry 128, where a layer would hand the
/// renderer one composite.
#[test]
fn overlapping_children_double_blend() {
    let l = frame(&sheet(&[opacity("card", 0.5)]));
    let (card, inner) = (alphas(&l, CARD), alphas(&l, INNER));
    println!("card {card:?} under inner {inner:?}");
    assert_eq!((card, inner), (vec![HALF], vec![HALF]), "the overlapping pair is not two half-alpha commands");
    // Over a black backdrop, one channel: what the canvas's `over` gives
    // the inner box's pixels, against a layer's answer.
    let over = |dst: f32, src: f32, a: f32| src * a + dst * (1.0 - a);
    let a = HALF as f32 / 255.0;
    let double = over(over(0.0, CARD.2 as f32, a), INNER.2 as f32, a);
    let layer = over(0.0, INNER.2 as f32, a);
    println!("blue at the inner box: {double:.1} double-blended, {layer:.1} as a layer");
    assert!((double - layer).abs() > 1.0, "setup: the colours do not tell the two apart");
}

row!(RepeatRow, SlabRow);

fn noop(_: &mut RepeatRow, _: usize, _: &()) {}

#[derive(StaticTree)]
#[widget(column, spacing = 0.0)]
struct Rows {
    #[widget_id("rows")]
    rows: fulgurite::repeat::Repeat<RepeatRow, ()>,
}

impl Default for Rows {
    fn default() -> Self {
        Rows { rows: fulgurite::repeat::Repeat::new(3, 8.0, noop) }
    }
}

/// **The two remaining arena owners**: a `Repeat`'s rows and an
/// `Assembled` slab's instances, each item's root at index 0 of its slice.
///
/// *Injections*: `Repeat::paint` and `Assembled::paint` painting an item
/// past `ops::paint_child` — the rows at 255.
#[test]
fn a_repeater_and_a_slab_fade_their_items() {
    let rep = |fade: bool| {
        let mut r = Rows::default();
        let mut rules = vec![Rule::new(Selector::Kind("fixed"), Patch::new().color(ROW))];
        if fade {
            rules.insert(0, Rule::new(Selector::Kind("RepeatRow"), Patch::new().opacity(0.5)));
        }
        let mut styles = pass::default_styles(&r);
        fulgurite::style::cascade_deep(&mut r, Stylesheet::new(&rules), &mut styles);
        let mut st = vec![NodeState::default(); Rows::NODE_COUNT];
        pass::layout(&mut r, &styles, &mut st, LIMITS);
        let mut list = DisplayList::new();
        pass::paint(&r, &st, &mut list);
        alphas(&list, ROW)
    };
    let (plain, half) = (rep(false), rep(true));
    println!("repeat rows: {plain:?} -> {half:?}");
    assert_eq!(plain, vec![255; 3], "setup: the repeater did not paint its three rows");
    assert_eq!(half, vec![HALF; 3], "a repeater's rows at 0.5 painted at {half:?}");

    let slab = |fade: bool| {
        let mut a = fulgurite::assemble::Assembled::<SlabRow>::new(2);
        let n = SlabRow::NODE_COUNT;
        for k in 0..2 {
            a.styles[1 + k * n + 1].color = ROW;
            if fade {
                a.styles[1 + k * n].opacity = fulgurite::Opacity::new(0.5);
            }
        }
        a.layout(LIMITS);
        let mut list = DisplayList::new();
        a.paint(&mut list);
        alphas(&list, ROW)
    };
    let (plain, half) = (slab(false), slab(true));
    println!("slab instances: {plain:?} -> {half:?}");
    assert_eq!(plain, vec![255; 2], "setup: the slab did not paint its two instances");
    assert_eq!(half, vec![HALF; 2], "a slab's instances at 0.5 painted at {half:?}");
}
