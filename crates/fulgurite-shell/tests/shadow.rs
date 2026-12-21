//! **The shadow oracle** — M34/T34.1 (`docs/plan-boundaries-default.md`),
//! redesigned by M41/T41.2 (`docs/plan-boundaries-repair.md` §2.2).
//!
//! After a bounded host paints, it lays out, places and paints again
//! under an all-dirty view into scratch state and a scratch list, and
//! compares `NodeState` and then the lists. **This file is the standing
//! test that the oracle can fire** (the re-triage's I-NEW-1): until
//! T41.2 its one test asserted `compared > 0` and `first.is_none()`, so
//! replacing the scratch layout with a clone of the states — an oracle
//! comparing the frame with itself — left it green.
//!
//! The cases, each printing `divergence at frame F, node N ("wid"),
//! field X`:
//!
//! - a correct session is compared and quiet (the accept direction). A
//!   consumed press marks everything, so it also moves a **hover**,
//!   which only T25.0's precise mark covers; skipping that mark is
//!   T34.1's own injection, and it turns this case red.
//! - a write to state a widget keeps for itself, with no mark, is named
//!   `paint` — the shape of `TextInput::scroll` and a `Repeat`'s rows,
//!   which `NodeState` cannot show and which the first oracle repaired
//!   before it judged.
//! - a direct write to a label, with no mark, is named.
//! - a tick that writes on a zero `dt`, against `App::tick`'s contract,
//!   is named on that frame.
//! - since M62/T62.7a, a `:hovered` rule on a container is compared and
//!   quiet; with the driver's mark after its state re-cascade removed,
//!   the oracle names the stale title, field `colour`.
//! - since M62/T62.7b, an `:expanded` rule on a disclosure opened by a
//!   write no mark records is compared and quiet; with the driver's mark
//!   after its widget-state re-cascade removed, the oracle names it.
//!
//! Since M53/T53.3 a pump with nothing marked is skipped — no layout,
//! place or paint — and an unmarked write is exactly what such a pump
//! does not see. The oracle judges skipped frames too, and the last case
//! here asserts it fires on one: **if it could not, the fast path would
//! not ship** (`docs/plan-frame-cost.md` §5).

use fulgurite::invalidate::Boundaries;
use fulgurite::prelude::*;
use fulgurite::retain::Incremental;
use fulgurite::style::{Patch, Rule, Selector};
use fulgurite::Event;
use fulgurite_shell::Host;
use fulgurite_widgets::prelude::*;

#[derive(StaticTree, Default)]
#[widget(column, spacing = 4.0)]
struct Ui {
    #[widget_id("title")]
    title: Label<String>,
    #[widget_id("go")]
    go: Button<Tally>,
}

#[derive(Default)]
struct Tally {
    n: u32,
}

#[derive(DeriveApp, Default)]
struct App {
    #[tree]
    ui: Ui,
    #[state]
    #[bind(ui.title, n, "{} presses")]
    tally: Tally,
}

fn host() -> Host<App, Incremental, Boundaries<16>> {
    let mut a = App::default();
    a.ui.go.label = "go";
    a.ui.go.on_click = Some(|t: &mut Tally, _: &fulgurite::EventCtx| t.n += 1);
    let mut h: Host<App, Incremental, Boundaries<16>> = Host::new(a, 300, 120);
    // A hover shade that differs from rest, or a stale hover is invisible.
    h.set_stylesheet(&[Rule::new(Selector::Kind("button"), Patch::new().hover_dim(0.3))]);
    h.pump();
    h.pump();
    h
}

#[test]
fn a_correct_session_is_compared_and_quiet() {
    let mut h = host();
    let i = fulgurite::style::index_of_wid(<Ui as Widget>::SUB_TABLE, "go").unwrap();
    let s = h.states[i];
    let (x, y) = (s.pos.x + s.size.w / 2.0, s.pos.y + s.size.h / 2.0);
    h.post(Event::PointerMove { x, y });
    h.pump();
    assert!(h.states[i].hovered, "setup: the move did not hover the button");
    h.click(x, y);
    h.pump();
    h.post(Event::PointerMove { x: 290.0, y: 110.0 });
    h.pump();
    // Two more with nothing happening: the idle fast path skips them
    // (M53/T53.3), and the oracle judges skipped frames too.
    h.pump();
    h.pump();
    let r = h.shadow_report();
    println!(
        "compared {} frames ({} skipped by the idle fast path), first divergence {:?}, presses {}",
        r.compared, r.skipped, r.first, h.app.tally.n
    );
    assert!(r.compared > 0, "the shadow oracle never ran — 'no divergence' would prove nothing");
    assert!(r.skipped > 0, "setup: no frame was skipped, so the fast path went unjudged");
    assert_eq!(h.app.tally.n, 1, "setup: the click did not land");
    assert!(r.first.is_none(), "a correct session diverged: {:?}", r.first);
}

/// **A filled tree is compared and quiet** — M82/T82.3. The oracle paints
/// its whole-tree frame into a scratch list of its own, which must
/// resolve `NodeState::fill` against the frame's table: without it every
/// filled node would differ from the frame by its gradient, and the
/// oracle would fire on a correct session.
#[test]
fn a_filled_tree_is_compared_and_quiet() {
    use fulgurite::display::{Color, GradShape, Stops};
    use fulgurite::style::Fill;
    const FILLS: [Fill; 1] = [Fill::new(
        Stops { at: [0, 255, 0, 0], color: [Color(200, 0, 0, 255), Color(0, 0, 200, 255), Color(0, 0, 0, 0), Color(0, 0, 0, 0)], len: 2 },
        GradShape::Radial { center: [0.5, 0.5], radius: 1.0 },
    )];
    let mut h = host();
    h.set_fills(&FILLS);
    h.set_stylesheet(&[Rule::new(Selector::Kind("button"), Patch::new().hover_dim(0.3).background_fill(1))]);
    h.pump();
    let i = fulgurite::style::index_of_wid(<Ui as Widget>::SUB_TABLE, "go").unwrap();
    let grads = h.list.cmds.iter().filter(|c| matches!(c, fulgurite::Cmd::Gradient { .. })).count();
    println!("button fill byte {}, {grads} gradient(s) in the frame", h.states[i].fill);
    assert_eq!((h.states[i].fill, grads), (1, 1), "setup: the button paints its fill");
    let s = h.states[i];
    let (x, y) = (s.pos.x + s.size.w / 2.0, s.pos.y + s.size.h / 2.0);
    h.post(Event::PointerMove { x, y });
    h.pump();
    h.click(x, y);
    h.pump();
    h.pump();
    let r = h.shadow_report();
    println!("compared {} frames, first divergence {:?}, presses {}", r.compared, r.first, h.app.tally.n);
    assert!(r.compared > 0, "the shadow oracle never ran");
    assert_eq!(h.app.tally.n, 1, "setup: the click did not land");
    assert!(r.first.is_none(), "a correct filled session diverged: {:?}", r.first);
}

// ---------------------------------------------------------------------
// M41/T41.0 (`docs/plan-boundaries-repair.md` §1.3, R1-F6): the oracle
// must be able to name a divergence that lives in a widget's own state.
// ---------------------------------------------------------------------

/// A leaf whose `layout` copies `input` into an offset that only `paint`
/// reads — the shape of `TextInput::scroll` and a `Repeat`'s bound rows.
/// Its box never changes, so its `NodeState` cannot show the difference.
#[derive(Default)]
struct Offset {
    /// Written by the test between pumps, with no mark.
    input: std::cell::Cell<f32>,
    /// What the last layout saw; paint draws from this.
    off: f32,
}

impl fulgurite::Widget for Offset {
    const ARENA_NAMES: fulgurite::widget::ArenaNames = fulgurite::widget::ArenaNames::NONE;
    const NODE_COUNT: usize = 1;
    const DEPTH: usize = 1;
    const STACK: usize = ::fulgurite::desc::LEAF_STACK_BYTES;
    const IS_RIGID: bool = true;
    const SUB_TABLE: &'static [fulgurite::NodeDesc] =
        &[fulgurite::NodeDesc::new(0, fulgurite::NO_PARENT, 0, 0, 0)];
    const KIND: &'static str = "offset-probe";
    const SEEDS: &'static [fulgurite::style::Seed] =
        &[fulgurite::style::Seed::unlinted(Self::KIND, Self::type_defaults)];
}

impl fulgurite::widget::Node for Offset {
    fn layout(
        &mut self,
        _cx: &mut fulgurite::LayoutCx,
        limits: fulgurite::Constraints,
        style: &[fulgurite::Style],
        st: &mut [fulgurite::NodeState],
        i: usize,
    ) -> fulgurite::Size {
        self.off = self.input.get();
        let size = fulgurite::ops::resolve_self(limits, &style[i], fulgurite::Size { w: 40.0, h: 10.0 });
        fulgurite::ops::record_painted(st, i, limits, size, &style[i])
    }

    fn paint(&self, st: &[fulgurite::NodeState], i: usize, out: &mut dyn fulgurite::display::Painter) {
        let p = st[i].pos;
        out.rect([p.x + self.off, p.y, p.x + self.off + 4.0, p.y + 10.0], fulgurite::Color(0, 0, 0, 255));
    }

    fulgurite::leaf_common!(Offset, 0, nohit);
}

impl<S> fulgurite::event::Handlers<S> for Offset {
    fn handler(&self, _sel: fulgurite::event::NodeSel) -> Option<fn(&mut S, &fulgurite::EventCtx)> {
        None
    }
}

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct Inner {
    #[widget_id("offset")]
    offset: Offset,
}

#[derive(StaticTree, Default)]
#[widget(column, spacing = 4.0)]
struct OffsetUi {
    #[widget_id("label")]
    label: Label<String>,
    inner: Inner,
}

#[derive(DeriveApp, Default)]
#[app(tick = zero_dt_write)]
struct OffsetApp {
    #[tree]
    ui: OffsetUi,
    /// Set by a test: the next tick writes the label, on any `dt`.
    write_on_tick: bool,
}

/// Against `App::tick`'s contract: it writes the tree on a zero `dt`,
/// which `Host::tick` does not mark.
fn zero_dt_write(a: &mut OffsetApp, _dt: f32) -> bool {
    if core::mem::take(&mut a.write_on_tick) {
        a.ui.label.set("written by a zero-dt tick".into());
    }
    false
}

fn offset_host() -> Host<OffsetApp, Incremental, Boundaries<16>> {
    let mut a = OffsetApp::default();
    a.ui.label.set("label".into());
    let mut h: Host<OffsetApp, Incremental, Boundaries<16>> = Host::new(a, 200, 80);
    h.pump();
    h.pump();
    let r = h.shadow_report();
    assert!(r.compared > 0 && r.first.is_none(), "setup: a quiet start, got {r:?}");
    h
}

/// Print the divergence in the form every case shares, and return it.
fn named(h: &Host<OffsetApp, Incremental, Boundaries<16>>, what: &str) -> fulgurite_shell::Divergence {
    let r = h.shadow_report();
    assert!(r.compared > 0, "the shadow oracle never ran");
    let d = r.first.unwrap_or_else(|| panic!("{what} went unnamed (compared {} frames)", r.compared));
    let wid = <OffsetUi as Widget>::SUB_TABLE
        .get(d.node as usize)
        .map(|n| n.wid)
        .unwrap_or("?");
    println!("divergence at frame {}, node {} ({wid:?}), field {}", d.frame, d.node, d.field);
    d
}

#[test]
fn the_oracle_names_a_widget_internal_divergence() {
    let mut h = offset_host();
    let before = h.list.hash_from(0);
    // The canonical unreported write: nothing marks it.
    h.app.ui.inner.offset.input.set(20.0);
    h.pump();
    let leaf = fulgurite::style::index_of_wid(<OffsetUi as Widget>::SUB_TABLE, "offset").unwrap();
    // The bounded frame must be the stale one: the oracle judges it and
    // may not repair it. Before T41.2 the list moved here, because the
    // oracle's layout ran before paint.
    println!("leaf is node {leaf}, bounded list moved: {}", h.list.hash_from(0) != before);
    assert_eq!(h.list.hash_from(0), before, "the oracle repaired the frame it judged");
    let d = named(&h, "an unreported write to widget-internal state");
    assert_eq!((d.node, d.field), (leaf as u32, "paint"), "the oracle named the wrong node or field: {d:?}");
}

#[test]
fn a_wrong_mark_is_named() {
    let mut h = offset_host();
    let label = fulgurite::style::index_of_wid(<OffsetUi as Widget>::SUB_TABLE, "label").unwrap();
    // A direct write with no mark — the canonical unreported write.
    h.app.ui.label.set("a much longer label than before".into());
    h.pump();
    let d = named(&h, "a direct write to a label");
    assert_eq!(d.node, label as u32, "the oracle named the wrong node: {d:?}");
    assert!(matches!(d.field, "size" | "paint"), "unexpected field: {d:?}");
}

#[test]
fn a_zero_dt_tick_write_is_named() {
    let mut h = offset_host();
    let label = fulgurite::style::index_of_wid(<OffsetUi as Widget>::SUB_TABLE, "label").unwrap();
    h.app.write_on_tick = true;
    h.tick(0.0);
    assert_eq!(h.app.ui.label.as_str(), "written by a zero-dt tick", "setup: the tick did not run");
    let frame = h.shadow_report().compared;
    h.pump();
    let d = named(&h, "a tick's write on a zero dt");
    assert_eq!(d.node, label as u32, "the oracle named the wrong node: {d:?}");
    assert_eq!(d.frame, frame, "named on a later frame than the write's: {d:?}");
}

/// **The fast path's own gate** — M53/T53.3. A write with no mark leaves
/// every mark site quiet, so the idle fast path skips the frame: nothing
/// is laid out or painted, and the screen keeps last frame's list. The
/// oracle must still judge that frame, and name the write on it.
#[test]
fn the_oracle_fires_on_a_frame_the_fast_path_skipped() {
    let mut h = offset_host();
    let label = fulgurite::style::index_of_wid(<OffsetUi as Widget>::SUB_TABLE, "label").unwrap();
    let before = h.pass_counts();
    let frame = h.shadow_report().compared;
    h.app.ui.label.set("written with no mark".into());
    h.pump();
    let d_passes = h.pass_counts().since(before);
    println!(
        "the write's frame: skipped {}, place {}, paint {} (the fast path took it); oracle skipped-frames {}",
        d_passes.skipped,
        d_passes.places,
        d_passes.paints,
        h.shadow_report().skipped
    );
    assert_eq!((d_passes.skipped, d_passes.paints), (1, 0), "setup: the fast path did not skip the frame");
    let d = named(&h, "an unmarked write on a skipped frame");
    assert_eq!(d.node, label as u32, "the oracle named the wrong node: {d:?}");
    assert_eq!(d.frame, frame, "named on a later frame than the write's: {d:?}");
}

// ---------------------------------------------------------------------
// M54/T54.4 (`docs/plan-a11y-platform.md` §2.4): an assistive
// technology's action is a new kind of event, so the oracle must see a
// frame one drove. A consumed action marks the node that consumed it,
// like a consumed key. A `Collapsible` is the widget to drive: `Expand`
// changes its **size**, which a bounded layout skips if nothing marked it
// (a slider's thumb moves only in `paint`, which is not bounded, so a
// slider could not show a missing mark at all -- tried first).
// ---------------------------------------------------------------------

#[derive(StaticTree, Default)]
#[widget(column, spacing = 4.0)]
struct ActionUi {
    #[widget_id("more")]
    more: Collapsible<Label<String>, String>,
    #[widget_id("after")]
    after: Label<String>,
}

#[derive(Default)]
struct ActionState;

/// Split (`#[state]`), so a handled frame marks only the nodes that
/// consumed it (M29/T29.6): with the whole tree marked, an action that
/// forgot to report its node would be repaired before anyone could see.
#[derive(DeriveApp, Default)]
struct ActionApp {
    #[tree]
    ui: ActionUi,
    #[state]
    st: ActionState,
}

#[test]
fn an_action_frame_is_compared_and_quiet() {
    let mut a = ActionApp::default();
    a.ui.more = Collapsible::new("More".into(), Label::new("hidden body".into()));
    a.ui.after.set("below".into());
    let mut h: Host<ActionApp, Incremental, Boundaries<16>> = Host::new(a, 300, 200);
    h.pump();
    h.pump();
    let i = fulgurite::style::index_of_wid(<ActionUi as Widget>::SUB_TABLE, "more").unwrap();
    let before = h.states[i].size.h;
    h.action(i as u32, fulgurite::Action::Expand);
    h.pump();
    h.pump();
    let r = h.shadow_report();
    println!(
        "action frame: section {before} -> {} px tall; compared {} frames, first divergence {:?}",
        h.states[i].size.h,
        r.compared,
        r.first
    );
    assert!(r.compared > 0, "the shadow oracle never ran");
    assert!(r.first.is_none(), "an action frame diverged: {:?}", r.first);
    assert!(h.states[i].size.h > before, "setup: Expand did not open the section");
}

// ---------------------------------------------------------------------
// M62/T62.7a (`docs/lss-selectors-decision.md` §3.4): a `:hovered` rule,
// judged by the oracle. The re-cascade a hover makes is only half of it;
// the other half is the mark, without which a bounded frame lays out
// nothing and paints last frame's colour. The accept direction is quiet;
// with the driver's mark after `style::restyle_states` removed, the
// oracle names the hovered card.

#[derive(StaticTree, Default)]
#[widget(column, spacing = 4.0)]
struct HoverCard {
    #[widget_class("title")]
    a: Label<String>,
    #[widget_class("title")]
    b: Label<String>,
}

#[derive(StaticTree, Default)]
#[widget(column, spacing = 8.0)]
struct HoverUi {
    #[widget_id("card")]
    card: HoverCard,
    #[widget_id("other")]
    other: Label<String>,
}

#[derive(DeriveApp, Default)]
struct HoverApp {
    #[tree]
    ui: HoverUi,
}

#[test]
fn a_hovered_rule_is_compared_and_quiet() {
    use fulgurite::style::{Complex, Length, Simple, StateSet, Step};
    const CARD_HOVERED: Selector =
        Selector::Complex(&Complex::new(&[Simple::Id("card"), Simple::State(StateSet::HOVERED)], &[]));
    const CARD_HOVERED_TITLE: Selector = Selector::Complex(&Complex::new(
        &[Simple::Class("title")],
        &[Step::descendant(&[Simple::Id("card"), Simple::State(StateSet::HOVERED)])],
    ));
    let mut h: Host<HoverApp, Incremental, Boundaries<16>> = Host::new(HoverApp::default(), 300, 200);
    h.set_stylesheet(&[
        Rule::new(Selector::Class("title"), Patch::new().width(Length::Fixed(120.0)).height(Length::Fixed(20.0))),
        Rule::new(Selector::Id("other"), Patch::new().width(Length::Fixed(120.0)).height(Length::Fixed(20.0))),
        Rule::new(CARD_HOVERED, Patch::new().background(fulgurite::Color(200, 30, 30, 255))),
        Rule::new(CARD_HOVERED_TITLE, Patch::new().color(fulgurite::Color(250, 250, 0, 255))),
    ]);
    h.pump();
    h.pump();
    let table = <HoverUi as Widget>::SUB_TABLE;
    let at = |h: &Host<HoverApp, Incremental, Boundaries<16>>, i: usize| {
        let s = h.states[i];
        (s.pos.x + s.size.w / 2.0, s.pos.y + s.size.h / 2.0)
    };
    let card = fulgurite::style::index_of_wid(table, "card").unwrap();
    let title = card + 1;
    let other = fulgurite::style::index_of_wid(table, "other").unwrap();
    for (to, why) in [(title, "into `#card`"), (title + 1, "within `#card`"), (other, "out of `#card`")] {
        let (x, y) = at(&h, to);
        h.post(Event::PointerMove { x, y });
        h.pump();
        assert_eq!(h.input.hovered, Some(to as u32), "setup: the move {why} did not land");
        println!("{why}: re-cascaded {:?}, card paints {:?}", h.driver.last_restyled(), h.states[card].bg);
    }
    let r = h.shadow_report();
    let named = r.first.map(|d| (d.node, table[d.node as usize].wid, d.field));
    println!("compared {} frames, first divergence {:?} {named:?}", r.compared, r.first);
    assert!(r.compared > 0, "the shadow oracle never ran");
    assert!(r.first.is_none(), "a `:hovered` session diverged: {:?} {named:?}", r.first);
}

// ---------------------------------------------------------------------
// M62/T62.7b (`docs/lss-selectors-decision.md` §3.4): a widget state,
// judged by the oracle. Opened by a write no mark records — every event
// and binding path marks the node anyway, so only this frame shows the
// re-cascade's own mark. The accept direction is quiet; with the driver's
// mark after `style::restyle_widget_states` removed, the oracle names
// `#sec`.

#[derive(StaticTree, Default)]
#[widget(column, spacing = 4.0)]
struct SecBody {
    #[widget_class("hint")]
    hint: Label<String>,
}

#[derive(StaticTree, Default)]
#[widget(column, spacing = 8.0)]
struct SecUi {
    #[widget_id("sec")]
    sec: fulgurite_widgets::Collapsible<SecBody>,
    #[widget_id("other")]
    other: Label<String>,
}

#[derive(DeriveApp, Default)]
struct SecApp {
    #[tree]
    ui: SecUi,
}

#[test]
fn an_expanded_rule_is_compared_and_quiet() {
    use fulgurite::style::{Complex, Length, Simple, StateSet};
    const SEC_EXPANDED: Selector =
        Selector::Complex(&Complex::new(&[Simple::Id("sec"), Simple::State(StateSet::EXPANDED)], &[]));
    let mut h: Host<SecApp, Incremental, Boundaries<16>> = Host::new(SecApp::default(), 300, 200);
    h.set_stylesheet(&[
        Rule::new(Selector::Id("sec"), Patch::new().width(Length::Fixed(200.0))),
        Rule::new(Selector::Class("hint"), Patch::new().width(Length::Fixed(120.0)).height(Length::Fixed(20.0))),
        Rule::new(SEC_EXPANDED, Patch::new().background(fulgurite::Color(255, 200, 0, 255))),
    ]);
    h.pump();
    h.pump();
    let table = <SecUi as Widget>::SUB_TABLE;
    let sec = fulgurite::style::index_of_wid(table, "sec").unwrap();
    for open in [true, false, true] {
        assert!(h.app.ui.sec.set_open(open), "setup: the write did not move `#sec`");
        h.pump();
        println!("open {open}: re-cascaded {:?}, `#sec` paints {:?}", h.driver.last_widget_restyled(), h.states[sec].bg);
        assert_eq!(h.driver.last_widget_restyled().roots, 1, "setup: the write was not re-cascaded");
    }
    let r = h.shadow_report();
    let named = r.first.map(|d| (d.node, table[d.node as usize].wid, d.field));
    println!("compared {} frames, first divergence {:?} {named:?}", r.compared, r.first);
    assert!(r.compared > 0, "the shadow oracle never ran");
    assert!(r.first.is_none(), "an `:expanded` session diverged: {:?} {named:?}", r.first);
}

// ---------------------------------------------------------------------
// M64/T64.6 (`docs/plan-lss-parity.md`): `:disabled` and `:readonly`, under
// both strategies, the oracle judging every frame. `#sec:expanded .hint`
// disables the hint, which `.hint:disabled` paints red: the frame that
// opens `#sec` must show it, and the one that shuts it must not, because
// the cascade resolves `disabled` and then matches `:disabled` in one
// cascade of the node (Q7's two phases). `#field:readonly` follows a
// `TextInput`'s `read_only`, written with no mark, through the widget-state
// snapshot. A pump with nothing changed re-cascades nothing (K64.5).

#[derive(StaticTree, Default)]
#[widget(column, spacing = 8.0)]
struct DisUi {
    #[widget_id("sec")]
    sec: fulgurite_widgets::Collapsible<SecBody>,
    #[widget_id("field")]
    field: TextInput,
    #[widget_id("other")]
    other: Label<String>,
}

#[derive(DeriveApp, Default)]
struct DisApp {
    #[tree]
    ui: DisUi,
}

const DIS_RED: fulgurite::Color = fulgurite::Color(220, 20, 20, 255);
const RO_BLUE: fulgurite::Color = fulgurite::Color(20, 20, 220, 255);

fn dis_session<I: fulgurite::invalidate::Invalidation + Default>(strategy: &str) -> fulgurite_shell::Shadow {
    use fulgurite::style::{Complex, Length, Simple, StateSet, Step};
    const HINT_UNDER_OPEN_SEC: Selector = Selector::Complex(&Complex::new(
        &[Simple::Class("hint")],
        &[Step::descendant(&[Simple::Id("sec"), Simple::State(StateSet::EXPANDED)])],
    ));
    const HINT_DISABLED: Selector =
        Selector::Complex(&Complex::new(&[Simple::Class("hint"), Simple::State(StateSet::DISABLED)], &[]));
    const FIELD_READONLY: Selector =
        Selector::Complex(&Complex::new(&[Simple::Id("field"), Simple::State(StateSet::READONLY)], &[]));
    let mut h: Host<DisApp, Incremental, I> = Host::new(DisApp::default(), 300, 260);
    h.set_stylesheet(&[
        Rule::new(Selector::Id("sec"), Patch::new().width(Length::Fixed(200.0))),
        Rule::new(Selector::Class("hint"), Patch::new().width(Length::Fixed(120.0)).height(Length::Fixed(20.0))),
        Rule::new(HINT_DISABLED, Patch::new().background(DIS_RED)),
        Rule::new(HINT_UNDER_OPEN_SEC, Patch::new().disabled(true)),
        Rule::new(FIELD_READONLY, Patch::new().background(RO_BLUE)),
    ]);
    h.pump();
    h.pump();
    let table = <DisUi as Widget>::SUB_TABLE;
    let sec = fulgurite::style::index_of_wid(table, "sec").unwrap();
    let hint = sec + 2;
    assert_eq!(<DisUi as Widget>::SEEDS[hint].kind, "label", "setup: node {hint} is not the hint");
    let field = fulgurite::style::index_of_wid(table, "field").unwrap();
    for open in [true, false, true] {
        assert!(h.app.ui.sec.set_open(open), "setup: the write did not move `#sec`");
        h.pump();
        let r = h.driver.last_widget_restyled();
        println!(
            "{strategy}: open {open}: re-cascaded {r:?}; hint disabled {} style bg {:?} painted {:?}",
            h.styles[hint].disabled, h.styles[hint].background, h.states[hint].bg
        );
        assert_eq!(r.roots, 1, "{strategy}: setup: opening `#sec` was not re-cascaded");
        assert_eq!(h.styles[hint].disabled, open, "{strategy}: setup: `#sec:expanded .hint` did not follow `#sec`");
        assert_eq!(
            h.styles[hint].background == DIS_RED,
            open,
            "{strategy}: `.hint:disabled` did not follow `disabled` on the frame it changed (open {open})"
        );
        if open {
            // A disabled node paints at a reduced alpha (M57/A16): the
            // colour is what the rule set.
            let bg = h.states[hint].bg;
            assert_eq!((bg.0, bg.1, bg.2), (DIS_RED.0, DIS_RED.1, DIS_RED.2), "{strategy}: the hint did not paint its `:disabled` colour on the frame");
        }
        h.pump();
        assert_eq!(h.driver.last_widget_restyled().nodes, 0, "{strategy}: a pump with nothing changed re-cascaded (K64.5)");
    }
    for ro in [true, false] {
        h.app.ui.field.read_only = ro;
        h.pump();
        let r = h.driver.last_widget_restyled();
        println!("{strategy}: read_only {ro}: re-cascaded {r:?}; field bg {:?} painted {:?}", h.styles[field].background, h.states[field].bg);
        assert_eq!((r.roots, r.nodes), (1, 1), "{strategy}: flipping `read_only` re-cascaded other than the field alone (K64.5)");
        assert_eq!(h.styles[field].background == RO_BLUE, ro, "{strategy}: `#field:readonly` did not follow `read_only`");
        assert_eq!(h.states[field].bg == RO_BLUE, ro, "{strategy}: the field did not paint its `:readonly` colour on the frame");
        h.pump();
        assert_eq!(h.driver.last_widget_restyled().nodes, 0, "{strategy}: a pump with nothing changed re-cascaded (K64.5)");
    }
    h.shadow_report()
}

#[test]
fn a_disabled_and_a_readonly_rule_apply_on_their_frame_under_both_strategies() {
    let table = <DisUi as Widget>::SUB_TABLE;
    // Every frame of `Everything` lays out the whole tree, so the oracle,
    // which compares a bounded frame with that, judges `Boundaries` alone.
    let every = dis_session::<fulgurite::invalidate::Everything>("Everything");
    println!("Everything: the oracle compared {} frames (it judges bounded frames only)", every.compared);
    let r = dis_session::<Boundaries<16>>("Boundaries");
    let named = r.first.map(|d| (d.node, table[d.node as usize].wid, d.field));
    println!("Boundaries: compared {} frames ({} skipped), first divergence {:?} {named:?}", r.compared, r.skipped, r.first);
    assert!(r.compared > 0, "the shadow oracle never ran");
    assert!(r.first.is_none(), "a `:disabled`/`:readonly` session diverged: {:?} {named:?}", r.first);
}

// ---------------------------------------------------------------------
// M64/T64.7 (`docs/plan-lss-parity.md`): `@media`, judged by the oracle
// on every bounded frame, and read on every frame of both strategies,
// because the oracle lays out again under the frame's own styles and so
// cannot see a cascade that lagged (T64.6's finding). Crossing a
// breakpoint composes the matching blocks with the sheet and cascades on
// that frame; a resize that crosses none cascades nothing. A theme event
// moves no size, so only the re-cascade's own mark lays the node out
// again, and the oracle names the node when that mark is skipped.

const MEDIA_WIDE: fulgurite::Color = fulgurite::Color(30, 120, 30, 255);

fn media_session<I: fulgurite::invalidate::Invalidation + Default>(strategy: &str) -> fulgurite_shell::Shadow {
    use fulgurite::style::{Length, Media, MediaQuery};
    use fulgurite::style::Scheme;
    const WIDE: &[Media] = &[
        Media::new(
            &[MediaQuery::ALL.min_width(400.0)],
            &[Rule::new(Selector::Id("title"), Patch::new().color(MEDIA_WIDE).width(Length::Fixed(240.0)))],
        ),
        Media::new(&[MediaQuery::ALL.scheme(Scheme::Dark)], &[Rule::new(Selector::Id("title"), Patch::new().font_size(22.0))]),
    ];
    let mut h: Host<App, Incremental, I> = Host::new(App::default(), 300, 200);
    h.set_media(WIDE);
    h.set_stylesheet(&[Rule::new(Selector::Id("title"), Patch::new().width(Length::Fixed(120.0)))]);
    h.pump();
    h.pump();
    let title = fulgurite::style::index_of_wid(<Ui as Widget>::SUB_TABLE, "title").unwrap();
    for (w, wide) in [(350, false), (500, true), (450, true), (380, false), (600, true)] {
        let before = h.sheet_cascades();
        h.resize(w, 200);
        h.pump();
        let cascaded = h.sheet_cascades().nodes - before.nodes;
        let (style, state) = (h.styles[title].color, h.states[title].fg);
        println!("{strategy}: width {w}: cascaded {cascaded} nodes, title style {style:?} painted {state:?}");
        assert_eq!(style == MEDIA_WIDE, wide, "{strategy}: width {w}: the cascade did not follow the breakpoint");
        assert_eq!(state, style, "{strategy}: width {w}: the frame painted another colour than the cascade left");
        h.pump();
    }
    // A theme event moves no size, so nothing but the re-cascade's own
    // mark lays the title out again: the case the oracle can judge.
    for dark in [true, false] {
        h.post(Event::Theme { dark });
        h.pump();
        let (style, state) = (h.styles[title].font_size, h.states[title].font_size);
        println!("{strategy}: dark {dark}: title style font size {style} painted {state}");
        assert_eq!(style == 22.0, dark, "{strategy}: dark {dark}: the cascade did not follow the theme");
        h.pump();
    }
    h.shadow_report()
}

#[test]
fn a_media_breakpoint_restyles_on_its_frame_under_both_strategies() {
    let every = media_session::<fulgurite::invalidate::Everything>("Everything");
    println!("Everything: the oracle compared {} frames (it judges bounded frames only)", every.compared);
    let table = <Ui as Widget>::SUB_TABLE;
    let r = media_session::<Boundaries<16>>("Boundaries");
    let named = r.first.map(|d| (d.node, table[d.node as usize].wid, d.field));
    println!("Boundaries: compared {} frames ({} skipped), first divergence {:?} {named:?}", r.compared, r.skipped, r.first);
    assert!(r.compared > 0, "the shadow oracle never ran");
    assert!(r.first.is_none(), "an `@media` session diverged: {:?} {named:?}", r.first);
}

// ---------------------------------------------------------------------
// M64/T64.8 (`docs/plan-lss-parity.md`): a dynamic class, judged by the
// oracle. Flipped by a write no mark records — the value form of `#[bind]`
// marks the node it writes, so only a direct write shows the re-cascade's
// own mark. Read on every frame too: the oracle lays out under the frame's
// own styles, so it sees a missing mark and not a stale cascade.

#[derive(StaticTree, Default)]
#[widget(column, spacing = 4.0)]
struct ClassUi {
    #[widget_id("value")]
    #[widget_class("value", dynamic("big"))]
    value: Label<String>,
    #[widget_id("other")]
    other: Label<String>,
}

#[derive(DeriveApp, Default)]
struct ClassApp {
    #[tree]
    ui: ClassUi,
}

fn class_session<I: fulgurite::invalidate::Invalidation + Default>(strategy: &str) -> fulgurite_shell::Shadow {
    use fulgurite::style::Classes;
    let mut h: Host<ClassApp, Incremental, I> = Host::new(ClassApp::default(), 300, 200);
    h.set_stylesheet(&[
        Rule::new(Selector::Class("value"), Patch::new().font_size(14.0)),
        Rule::new(Selector::Class("big"), Patch::new().font_size(22.0)),
    ]);
    h.pump();
    h.pump();
    let v = fulgurite::style::index_of_wid(<ClassUi as Widget>::SUB_TABLE, "value").unwrap();
    for on in [true, false, true] {
        h.app.ui.value.classes = Classes::NONE.with(0, on);
        h.pump();
        let r = h.driver.last_widget_restyled();
        let (style, state) = (h.styles[v].font_size, h.states[v].font_size);
        println!("{strategy}: big {on}: re-cascaded {r:?}; style font size {style} painted {state}");
        assert_eq!((r.roots, r.nodes), (1, 1), "{strategy}: big {on}: the flip was not re-cascaded alone");
        assert_eq!(style == 22.0, on, "{strategy}: big {on}: the cascade did not follow the class");
        assert_eq!(state, style, "{strategy}: big {on}: the frame painted another size than the cascade left");
        h.pump();
    }
    h.shadow_report()
}

#[test]
fn a_dynamic_class_restyles_on_its_frame_under_both_strategies() {
    let every = class_session::<fulgurite::invalidate::Everything>("Everything");
    println!("Everything: the oracle compared {} frames (it judges bounded frames only)", every.compared);
    let table = <ClassUi as Widget>::SUB_TABLE;
    let r = class_session::<Boundaries<16>>("Boundaries");
    let named = r.first.map(|d| (d.node, table[d.node as usize].wid, d.field));
    println!("Boundaries: compared {} frames ({} skipped), first divergence {:?} {named:?}", r.compared, r.skipped, r.first);
    assert!(r.compared > 0, "the shadow oracle never ran");
    assert!(r.first.is_none(), "a dynamic-class session diverged: {:?} {named:?}", r.first);
}

/// **Every `NodeState` field is named** — M96/T96.10 (R-j-shell-3). Step 3
/// of the oracle compared size, pos, three colours, two font fields and
/// three shape fields; a divergence in any other field fell through to
/// step 4 as `paint` against the wrong node, or was not reported at all
/// when it reached no list (`constraints`, `disabled`). One planted
/// difference per field, each wanted by name. `state_divergence`
/// destructures both states without `..`, so a field added to
/// `NodeState` is a compile error there until it is compared; this list
/// is held to the same set by the count at the end.
#[test]
fn every_node_state_field_is_named() {
    use fulgurite::NodeState;
    let base = NodeState::default();
    #[allow(clippy::type_complexity)]
    let plants: &[(&str, &str, fn(&mut NodeState))] = &[
        ("constraints", "constraints", |s| s.constraints.max_w = 7.0),
        ("size", "size", |s| s.size.w = 7.0),
        ("pos", "pos", |s| s.pos.x = 7.0),
        ("fg", "colour", |s| s.fg = fulgurite::Color(0x12, 0x34, 0x56, 255)),
        ("bg", "colour", |s| s.bg = fulgurite::Color(0x12, 0x34, 0x56, 255)),
        ("radius", "shape", |s| s.radius = 3.0),
        ("font_size", "font", |s| s.font_size = 3.0),
        ("font_weight", "font", |s| s.font_weight = 700.0),
        ("shadow", "shape", |s| s.shadow = 3.0),
        ("shadow_color", "colour", |s| s.shadow_color = fulgurite::Color(0x12, 0x34, 0x56, 255)),
        ("shadow_offset", "shape", |s| s.shadow_offset = fulgurite::style::ShadowOffset::px(2.0, 3.0)),
        ("pad", "shape", |s| s.pad.0 = 3.0),
        ("pressed", "input", |s| s.pressed = true),
        ("hovered", "input", |s| s.hovered = true),
        ("focused", "input", |s| s.focused = true),
        ("focus_ring", "shape", |s| s.focus_ring = 2),
        ("border_color", "colour", |s| s.border_color = fulgurite::Color(0x12, 0x34, 0x56, 255)),
        ("border_width", "shape", |s| s.border_width = 2),
        ("disabled", "disabled", |s| s.disabled = true),
        ("line_height", "font", |s| s.line_height = 20),
        ("text_look", "font", |s| s.text_look = fulgurite::style::TextLook::from_bits(1).unwrap()),
        ("fill", "fill", |s| s.fill = 1),
        ("paint_mix", "mix", |s| s.paint_mix = 1 << 16),
    ];
    assert_eq!(fulgurite_shell::state_divergence(&base, &base), None, "two equal states differ");
    let mut wrong = Vec::new();
    for (field, want, plant) in plants {
        let mut s = base;
        plant(&mut s);
        let got = fulgurite_shell::state_divergence(&base, &s);
        println!("NodeState.{field} planted -> {got:?} (want {want:?})");
        if got != Some(*want) {
            wrong.push(*field);
        }
    }
    println!("{} fields planted, {} named wrongly (bound 0): {wrong:?}", plants.len(), wrong.len());
    assert!(wrong.is_empty(), "the oracle does not name NodeState.{wrong:?}");
    // The list above is every field: `NodeState` has 23 (desc.rs), and
    // `state_divergence`'s exhaustive destructuring fails to compile when
    // it grows. Bump both together.
    assert_eq!(plants.len(), 23, "a NodeState field has no plant here");
}

// ---------------------------------------------------------------------
// M104/T104.0 (GitHub #6, #7, #10): a child that hides itself is asked
// before its parent counts it, so toggling a `None` changes its parent's
// division of the space -- which a `Boundaries` frame must re-lay.
// ---------------------------------------------------------------------

#[derive(Clone, Copy, Default, PartialEq)]
struct Shown(bool);

impl fulgurite::bind::BindValue<Shown> for Option<fulgurite_widgets::ops::Spacer> {
    fn bind_value(&mut self, v: &Shown) -> bool {
        if self.is_some() == v.0 {
            return false;
        }
        *self = v.0.then_some(fulgurite_widgets::ops::Spacer);
        true
    }
}

#[derive(Default)]
struct Opt {
    on: bool,
    shown: Shown,
}

#[derive(StaticTree, Default)]
#[widget(column, spacing = 6.0)]
struct OptCol {
    #[widget_id("extra")]
    extra: Option<fulgurite_widgets::ops::Spacer>,
    #[widget_id("fill")]
    fill: fulgurite_widgets::ops::Spacer,
}

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct OptUi {
    #[widget_id("check")]
    check: CheckBox<Opt>,
    #[widget_id("col")]
    col: OptCol,
}

#[derive(DeriveApp, Default)]
struct OptApp {
    #[tree]
    ui: OptUi,
    #[state]
    #[bind(ui.check.on, on)]
    #[bind(ui.col.extra, shown)]
    st: Opt,
}

/// **Toggling a `None` re-lays its parent, and the oracle agrees.** Four
/// clicks on the box each show or hide the column's fill sibling, so the
/// fill below it takes the column's whole height or half of it less the
/// gap; each frame is compared with the all-dirty one.
#[test]
fn toggling_an_absent_child_is_compared_and_quiet() {
    let mut a = OptApp::default();
    a.ui.check.on_toggle = Some(|s: &mut Opt, _: &fulgurite::EventCtx| {
        s.on = !s.on;
        s.shown = Shown(s.on);
    });
    let mut h: Host<OptApp, Incremental, Boundaries<16>> = Host::new(a, 300, 300);
    h.set_stylesheet(&[
        Rule::new(Selector::Id("check"), Patch::new().width(Length::Fixed(24.0)).height(Length::Fixed(24.0))),
        Rule::new(Selector::Id("col"), Patch::new().height(Length::Fixed(200.0))),
        Rule::new(Selector::Id("extra"), Patch::new().height(Length::FILL)),
        Rule::new(Selector::Id("fill"), Patch::new().height(Length::FILL)),
    ]);
    h.pump();
    h.pump();
    let check = fulgurite::style::index_of_wid(<OptUi as Widget>::SUB_TABLE, "check").unwrap();
    let fill = fulgurite::style::index_of_wid(<OptUi as Widget>::SUB_TABLE, "fill").unwrap();
    let s = h.states[check];
    let (x, y) = (s.pos.x + s.size.w / 2.0, s.pos.y + s.size.h / 2.0);
    let mut heights = vec![h.states[fill].size.h];
    for k in 0..4 {
        h.click(x, y);
        h.pump();
        let marks = h.last_marks();
        h.pump();
        assert_eq!(h.app.ui.col.extra.is_some(), k % 2 == 0, "setup: click {k} did not toggle the child");
        assert!(!marks.all, "setup: click {k}'s frame marked everything, so `Boundaries` skipped nothing");
        heights.push(h.states[fill].size.h);
    }
    let r = h.shadow_report();
    println!("fill height over four toggles {heights:?} (200 alone, 97 beside a present sibling); compared {} frames, first divergence {:?}", r.compared, r.first);
    assert_eq!(heights, [200.0, 97.0, 200.0, 97.0, 200.0], "the column did not re-divide its height as the child came and went");
    assert!(r.compared > 0, "the shadow oracle never ran");
    assert!(r.first.is_none(), "toggling an absent child diverged: {:?}", r.first);
}
