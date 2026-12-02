//! **A value binding marks the node it wrote, whatever shares its first
//! byte** -- M94/T94.24, R-h-close-43 (`docs/results-review-282f4ac4.md`
//! §7).
//!
//! The derive found a binding's node by its target's *start address*
//! alone (`bind::node_of`) and cached the answer per site. The deepest
//! node whose memory holds that byte is a child whenever the target is a
//! container whose first byte is also a child's: an enum whose active
//! variant's payload sits at offset 0 (a niche layout, here because the
//! other variant is zero-sized), or a struct whose first field does. So a
//! value binding that switched the enum marked a leaf of the old variant,
//! the index was cached, and under `Boundaries` the newly active variant
//! -- stamped by `hide_subtree` while inactive -- laid out at 0x0, where
//! `Everything` laid it out at its size.
//!
//! Each frame here is compared under `Boundaries<256>` and `Everything`,
//! node by node, and the switch is made four times, so a cached wrong
//! index is used again. The resolution itself is held to the table's
//! author ids for every kind of bind target: an enum, a struct, a `List`,
//! a `Repeat`, a `Dyn` and a leaf.

use fulgurite::bind::BindValue;
use fulgurite::event::EventCtx;
use fulgurite::invalidate::{Boundaries, Everything, Invalidation};
use fulgurite::prelude::*;
use fulgurite::repeat::Repeat;
use fulgurite::retain::Incremental;
use fulgurite::style::{Length, Patch, Rule, Selector};
use fulgurite_shell::Host;
use fulgurite_widgets::prelude::*;

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct Pane {
    #[widget_id("ptext")]
    text: Label,
}

/// Zero-sized, so `Body`'s other variant gives it a niche and `A`'s
/// payload sits at the enum's own address with the enum's own size.
#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct Spare {
    #[widget_id("stext")]
    text: Spacer,
}

#[derive(StaticTree)]
enum Body {
    A(Pane),
    B(Spare),
}

impl Default for Body {
    fn default() -> Self {
        Body::B(Spare::default())
    }
}

#[derive(Clone, Copy, Default, PartialEq)]
struct Shown(bool);

impl BindValue<Shown> for Body {
    fn bind_value(&mut self, v: &Shown) -> bool {
        if matches!(self, Body::A(_)) == v.0 {
            return false;
        }
        *self = if v.0 { Body::A(Pane::default()) } else { Body::B(Spare::default()) };
        true
    }
}

/// Two containers of one type, so whichever the compiler puts first, the
/// other is a *container* sibling the binding writes and a first-byte
/// resolution does not mark. Each grows by a `Pane` when shown, so its
/// box depends on what the binding wrote.
#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct Inner {
    text: Label<String>,
    extra: Option<Pane>,
}

#[derive(StaticTree, Default)]
#[widget(row, spacing = 0.0)]
struct Card {
    #[widget_id("left")]
    left: Inner,
    #[widget_id("right")]
    right: Inner,
}

impl BindValue<Shown> for Card {
    fn bind_value(&mut self, v: &Shown) -> bool {
        if self.left.extra.is_some() == v.0 {
            return false;
        }
        for side in [&mut self.left, &mut self.right] {
            side.extra = v.0.then(Pane::default);
        }
        true
    }
}

#[derive(Default)]
struct St {
    on: bool,
    shown: Shown,
}

fn toggle(s: &mut St, _: &EventCtx) {
    s.on = !s.on;
    s.shown = Shown(s.on);
}

/// The enum's application.
#[derive(StaticTree, Default)]
#[widget(column, spacing = 6.0)]
struct EnumUi {
    #[widget_id("check")]
    check: CheckBox<St>,
    #[widget_id("body")]
    body: Body,
}

#[derive(DeriveApp, Default)]
struct EnumApp {
    #[tree]
    ui: EnumUi,
    #[state]
    #[bind(ui.check.on, on)]
    #[bind(ui.body, shown)]
    st: St,
}

/// The struct's application.
#[derive(StaticTree, Default)]
#[widget(column, spacing = 6.0)]
struct CardUi {
    #[widget_id("check")]
    check: CheckBox<St>,
    #[widget_id("card")]
    card: Card,
}

#[derive(DeriveApp, Default)]
struct CardApp {
    #[tree]
    ui: CardUi,
    #[state]
    #[bind(ui.check.on, on)]
    #[bind(ui.card, shown)]
    st: St,
}

trait Wired: fulgurite::event::App<State = St> + Default
where
    Self::Tree: Widget,
{
    fn wire(&mut self);
    fn on(&self) -> bool;
}

impl Wired for EnumApp {
    fn wire(&mut self) {
        self.ui.check.on_toggle = Some(toggle);
    }
    fn on(&self) -> bool {
        self.st.on
    }
}

impl Wired for CardApp {
    fn wire(&mut self) {
        self.ui.check.on_toggle = Some(toggle);
    }
    fn on(&self) -> bool {
        self.st.on
    }
}

fn sheet() -> Vec<Rule> {
    vec![
        Rule::new(Selector::Id("check"), Patch::new().width(Length::Fixed(24.0)).height(Length::Fixed(24.0))),
        Rule::new(Selector::Kind("Pane"), Patch::new().width(Length::Fixed(40.0)).height(Length::Fixed(20.0))),
        Rule::new(Selector::Kind("Spare"), Patch::new().width(Length::Fixed(50.0)).height(Length::Fixed(30.0))),
    ]
}

/// Every node's box after each of four clicks on the box, each of which
/// makes the binding write.
fn frames<A: Wired, I: Invalidation>() -> Vec<Vec<(f32, f32, f32, f32)>>
where
    A::Tree: Widget,
{
    let mut a = A::default();
    a.wire();
    let mut h: Host<A, Incremental, I> = Host::new(a, 320, 400);
    h.set_stylesheet(&sheet());
    h.pump();
    h.pump();
    let check = fulgurite::style::index_of_wid(<A::Tree as Widget>::SUB_TABLE, "check").expect("check");
    let s = h.states[check];
    let (x, y) = (s.pos.x + s.size.w / 2.0, s.pos.y + s.size.h / 2.0);
    let mut out = Vec::new();
    for k in 0..4 {
        let was = h.app.on();
        h.click(x, y);
        h.pump();
        let marks = h.last_marks();
        h.pump();
        assert_ne!(h.app.on(), was, "setup: click {k} landed");
        // The accept half: the write was narrowed, not answered by
        // marking everything, so `Boundaries` had something to skip.
        if I::CAN_SKIP {
            assert!(!marks.all && marks.ranges > 0, "setup: click {k}'s frame was not narrowed: {marks:?}");
        }
        let root = h.states[0];
        println!("  click {k}: on={} root=({},{}) marks {marks:?}", h.app.on(), root.size.w, root.size.h);
        out.push(h.states.iter().map(|s| (s.pos.x, s.pos.y, s.size.w, s.size.h)).collect());
    }
    out
}

/// How many node boxes differ between the strategies, over four clicks.
fn diverged<A: Wired>() -> usize
where
    A::Tree: Widget,
{
    println!("Boundaries<256>:");
    let b = frames::<A, Boundaries<256>>();
    println!("Everything:");
    let e = frames::<A, Everything>();
    let names: Vec<&str> = <A::Tree as Widget>::SUB_TABLE.iter().map(|d| d.wid).collect();
    let mut n = 0;
    for (k, (fb, fe)) in b.iter().zip(&e).enumerate() {
        for (i, (nb, ne)) in fb.iter().zip(fe).enumerate() {
            if nb != ne {
                n += 1;
                println!("  click {k}: node {i} ({:?}) Boundaries {nb:?}, Everything {ne:?}", names[i]);
            }
        }
    }
    println!("{n} node boxes differ across 4 clicks (want 0)");
    n
}

/// **An enum switched by a value binding lays out its new variant** --
/// the finding's own case, under both strategies at every node and every
/// switch.
#[test]
fn a_value_binding_that_switches_an_enum_lays_out_the_new_variant() {
    println!(
        "sizes: Body {} B, Pane {} B, Spare {} B",
        core::mem::size_of::<Body>(),
        core::mem::size_of::<Pane>(),
        core::mem::size_of::<Spare>()
    );
    assert_eq!(
        core::mem::size_of::<Body>(),
        core::mem::size_of::<Pane>(),
        "setup: the enum's niche puts A's payload at its own address and size"
    );
    let n = diverged::<EnumApp>();
    assert_eq!(n, 0, "Boundaries laid out an enum's switch differently from Everything");
}

/// **A struct target marks the struct**, so a container sibling of its
/// first field is laid out again too.
#[test]
fn a_value_binding_on_a_struct_lays_out_every_field_it_wrote() {
    let n = diverged::<CardApp>();
    assert_eq!(n, 0, "Boundaries laid out a struct binding's write differently from Everything");
}

// ---- resolution, for every kind of bind target ---------------------

#[derive(StaticTree, Default)]
#[widget(row, spacing = 0.0)]
struct Line {
    #[widget_id("cell")]
    cell: Label,
}

fn bind_line(_: &mut Line, _: usize, _: &()) {}

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct Kinds {
    #[widget_id("k-body")]
    body: Body,
    #[widget_id("k-card")]
    card: Card,
    #[widget_id("k-list")]
    list: List<Label>,
    #[widget_id("k-rows")]
    rows: Repeat<Line, ()>,
    #[widget_id("k-dyn")]
    island: Dyn,
    #[widget_id("k-leaf")]
    leaf: Label,
}

fn kinds() -> Kinds {
    Kinds {
        body: Body::A(Pane::default()),
        list: List::new(vec![Label::default(), Label::default()]),
        rows: Repeat::new(4, 20.0, bind_line),
        island: Dyn::new(Pane::default()),
        ..Default::default()
    }
}

/// **Each kind of target names its own node**, by the table's author id
/// -- an oracle no address can move.
#[test]
fn every_kind_of_bind_target_names_its_own_node() {
    let k = kinds();
    let id = |w: &str| fulgurite::style::index_of_wid(<Kinds as Widget>::SUB_TABLE, w).expect(w);
    use fulgurite::bind::Target;
    let at = |t: Target| fulgurite::bind::node_of(&k, t);
    let cases: [(&str, Option<usize>, usize); 6] = [
        ("an enum, A's payload at offset 0", at(Target::of_widget(&k.body)), id("k-body")),
        ("a struct of two containers", at(Target::of_widget(&k.card)), id("k-card")),
        ("a List", at(Target::of_widget(&k.list)), id("k-list")),
        ("a Repeat", at(Target::of_widget(&k.rows)), id("k-rows")),
        ("a Dyn", at(Target::of_widget(&k.island)), id("k-dyn")),
        ("a leaf", at(Target::of_widget(&k.leaf)), id("k-leaf")),
    ];
    let mut wrong = 0;
    for (what, got, want) in cases {
        let ok = got == Some(want);
        wrong += !ok as usize;
        println!("{what:<36} node_of {got:?}, id says {want}{}", if ok { "" } else { "  <- wrong" });
    }
    assert_eq!(wrong, 0, "{wrong} of 6 bind targets named another node than their own");
}
