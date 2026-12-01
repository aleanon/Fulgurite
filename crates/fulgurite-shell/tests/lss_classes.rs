//! **Run-time classes** — M64/T64.8 (`docs/plan-lss-parity.md`, Q13 (a)).
//!
//! A field declares which of its classes are dynamic,
//! `#[widget_class("value", dynamic("pos", "neg"))]`, so `include_lss!`
//! still checks every class a sheet names against the tree; its widget
//! carries a `Classes` the application writes through `#[bind]`'s value
//! form; the host keeps what each node a rule names answered beside its
//! widget states, re-asks it every pump, and re-cascades and marks only
//! the subtree of a node whose bit changed and some rule names. Through a
//! `Host`, under both strategies, every frame's painted colour read
//! against its style (`tests/shadow.rs` runs the oracle on it as well):
//!
//! - flipping `.pos` and `.neg` restyles that node on its frame, and
//!   re-cascades its subtree (one node) and nothing else; a pump that
//!   changes no bit, and a bit no rule names, re-cascade nothing;
//! - a dynamic class matches as a class: `.pos` beats an earlier `.value`,
//!   loses to a later static `.loud` and to `#title`, and `.value.pos`
//!   counts two classes;
//! - `include_lss!` and `lss::load` lower the same rules.

use fulgurite::invalidate::{Boundaries, Everything, Invalidation};
use fulgurite::retain::Incremental;
use fulgurite::style::{Classes, Rule};
use fulgurite::{include_lss, App as DeriveApp, Color, StaticTree, Widget};
use fulgurite_shell::{lss, Host};
use fulgurite_widgets::ops::Label;

#[derive(StaticTree, Default)]
#[widget(column, spacing = 4.0)]
struct Ui {
    // ANCHOR: field
    #[widget_id("value")]
    #[widget_class("value", dynamic("pos", "neg", "zero", "odd"))]
    value: Label<String>,
    // ANCHOR_END: field
    #[widget_id("title")]
    #[widget_class(dynamic("pos"))]
    title: Label,
    #[widget_id("other")]
    #[widget_class(dynamic("pos"), "loud")]
    other: Label,
    #[widget_id("plain")]
    #[widget_class("value")]
    plain: Label,
}

/// The count, which writes the value's text and its classes.
#[derive(Default)]
struct Count(i64);

impl core::fmt::Display for Count {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "{}", self.0)
    }
}

// ANCHOR: bind
impl Count {
    /// `pos`, `neg`, `zero` and `odd`, in the order `ui.value` declares
    /// them. No rule names `zero` or `odd`.
    fn classes(&self) -> Classes {
        Classes::NONE.with(0, self.0 > 0).with(1, self.0 < 0).with(2, self.0 == 0).with(3, self.0 % 2 != 0)
    }
}

#[derive(DeriveApp, Default)]
struct Tally {
    #[tree]
    ui: Ui,
    #[bind(ui.value, "{}")]
    #[bind(ui.value.classes, classes())]
    count: Count,
    #[bind(ui.title.classes, on)]
    #[bind(ui.other.classes, on)]
    lit: Lit,
}
// ANCHOR_END: bind

#[derive(Default, Clone, PartialEq)]
struct Lit {
    on: Classes,
}

const SHEET: &[Rule] = include_lss!(Ui, "lss_classes.lss");

const C1: Color = Color(0x11, 0x11, 0x11, 255);
const POS: Color = Color(0x22, 0xaa, 0x22, 255);
const NEG: Color = Color(0xaa, 0x22, 0x22, 255);
const LOUD: Color = Color(0x44, 0x44, 0x44, 255);
const TITLE: Color = Color(0x33, 0x33, 0x33, 255);

fn path() -> String {
    format!("{}/tests/lss_classes.lss", env!("CARGO_MANIFEST_DIR"))
}

fn at(wid: &str) -> usize {
    fulgurite::style::index_of_wid(<Ui as Widget>::SUB_TABLE, wid).expect(wid)
}

/// A node's painted colour, checked against the style the cascade left:
/// the oracle cannot tell a stale style from a fresh one.
fn painted<I: Invalidation>(h: &Host<Tally, Incremental, I>, wid: &str) -> Color {
    let i = at(wid);
    assert_eq!(h.states[i].fg, h.styles[i].color, "`#{wid}`: the frame painted another colour than the cascade left");
    h.states[i].fg
}

fn session<I: Invalidation + Default>(strategy: &str) {
    let mut h: Host<Tally, Incremental, I> = Host::new(Tally::default(), 300, 200);
    h.set_stylesheet(SHEET);
    h.pump();
    h.pump();
    let v = at("value");
    println!("{strategy}: {} nodes; `#value`'s subtree is {} node", <Ui as Widget>::SUB_TABLE.len(), fulgurite::style::subtree_range(<Ui as Widget>::SUB_TABLE, v).len());
    assert_eq!((painted(&h, "value"), h.states[v].font_size), (C1, 14.0), "{strategy}: setup: 0 is neither `.pos` nor `.neg`");
    // Each step: the count, the roots and nodes it must re-cascade, and
    // `#value`'s colour and size after it.
    for (n, cascaded, want) in [
        (1, (1, 1), (POS, 18.0)),
        // `odd` off, which no rule names: nothing re-cascades.
        (2, (0, 0), (POS, 18.0)),
        (-3, (1, 1), (NEG, 14.0)),
        (-4, (0, 0), (NEG, 14.0)),
        // To zero: `.neg` off and `.zero` on, which no rule names; the
        // re-cascade is for `.neg`.
        (0, (1, 1), (C1, 14.0)),
        (1, (1, 1), (POS, 18.0)),
    ] {
        h.app.count = Count(n);
        h.pump();
        let r = h.driver.last_widget_restyled();
        let got = (painted(&h, "value"), h.states[v].font_size);
        println!("{strategy}: count {n}: re-cascaded {r:?}, `#value` painted {got:?}, text {:?}", h.app.ui.value.text.get());
        assert_eq!((r.roots, r.nodes), cascaded, "{strategy}: count {n}: re-cascaded other than `#value`'s subtree (K64.5)");
        assert_eq!(got, want, "{strategy}: count {n}: `#value` did not follow its classes on the frame");
        h.pump();
        assert_eq!(h.driver.last_widget_restyled().nodes, 0, "{strategy}: a pump with nothing changed re-cascaded (K64.5)");
    }
    assert_eq!(painted(&h, "plain"), C1, "{strategy}: `#plain`, `.value` alone, moved with `#value`'s classes");
    // A dynamic class against static ones: `#title` (an id) and `.loud`
    // (a later static class) each keep their rule over `.pos`.
    for on in [true, false] {
        h.app.lit = Lit { on: Classes::NONE.with(0, on) };
        h.pump();
        let r = h.driver.last_widget_restyled();
        println!(
            "{strategy}: lit {on}: re-cascaded {r:?}; title {:?} {}, other {:?} {}",
            painted(&h, "title"),
            h.states[at("title")].font_size,
            painted(&h, "other"),
            h.states[at("other")].font_size
        );
        assert_eq!((r.roots, r.nodes), (2, 2), "{strategy}: lit {on}: two nodes flipped");
        assert_eq!(painted(&h, "title"), TITLE, "{strategy}: `#title` lost to `.pos`");
        assert_eq!(painted(&h, "other"), LOUD, "{strategy}: `.loud`, later and as specific, lost to `.pos`");
        // The control that `.pos` matched them at all: its font size, which
        // nothing else sets on either.
        let sizes = (h.states[at("title")].font_size, h.states[at("other")].font_size);
        assert_eq!(sizes == (17.0, 17.0), on, "{strategy}: lit {on}: `.pos`'s font size on `#title`, `#other`: {sizes:?}");
    }
}

#[test]
fn a_dynamic_class_restyles_its_subtree_on_its_frame_under_both_strategies() {
    session::<Boundaries<16>>("Boundaries");
    session::<Everything>("Everything");
}

#[test]
fn include_lss_and_load_agree_on_the_class_sheet() {
    let read = lss::load(path(), None).expect("lss_classes.lss");
    println!("{} rules", read.len());
    assert_eq!(SHEET, &read[..]);
}

/// **K64.6, one arm a process** (`docs/results-lss-parity.md` §13): the
/// same frame — the count's sign flips, so the bound text changes and
/// `#value`'s `.pos`/`.neg` flip — with a sheet that names neither class
/// (`plain`: the snapshot watches nothing, the flip re-cascades nothing)
/// and with this file's sheet (`classed`: the flip re-cascades `#value`).
/// Counted on `cpu_core/instructions/u` with `K64_6_N=0` subtracted, as
/// T64.6's `k64_6` is. Each arm asserts on its first two frames that the
/// flip landed and that the arm's rules followed it.
#[test]
#[ignore]
fn k64_6_t64_8_frame_arms() {
    use fulgurite::style::Selector;
    let arm = std::env::var("K64_6_ARM").unwrap_or_else(|_| "plain".into());
    let n: usize = std::env::var("K64_6_N").ok().and_then(|v| v.parse().ok()).unwrap_or(200);
    // The file's sheet less the three rules that name `.pos` or `.neg`.
    let plain: Vec<Rule> =
        SHEET.iter().copied().filter(|r| !matches!(r.selector, Selector::Class("pos" | "neg") | Selector::Complex(_))).collect();
    assert_eq!(plain.len(), SHEET.len() - 3, "setup: the plain sheet");
    let sheet: &[Rule] = match arm.as_str() {
        "plain" => &plain,
        "classed" => SHEET,
        other => panic!("K64_6_ARM={other}: plain or classed"),
    };
    let mut h: Host<Tally> = Host::new(Tally::default(), 300, 200);
    h.set_stylesheet(sheet);
    h.pump();
    let v = at("value");
    let mut restyled = 0u32;
    for k in 0..n {
        h.app.count = Count(if k % 2 == 0 { 1 } else { -1 });
        h.pump();
        restyled += h.driver.last_widget_restyled().roots;
        if k < 2 {
            let want = match (arm.as_str(), k % 2 == 0) {
                ("plain", _) => C1,
                (_, true) => POS,
                (_, false) => NEG,
            };
            assert_eq!(h.states[v].fg, want, "{arm}: frame {k}: `#value` did not follow the flip");
        }
    }
    println!("k64.6 t64.8 {arm}: {n} frames, {restyled} widget-state roots re-cascaded");
}
