//! **A `Repeat` whose data changed** — M41/T41.0, for R1-F4
//! (`docs/plan-boundaries-repair.md` §1.2, §2.3).
//!
//! `Repeat` binds its rows inside `layout`, and its rustdoc promised
//! that "a data change needs no invalidation call". Under the
//! `Boundaries` default a clean subtree's `layout` is skipped before the
//! repeater ever runs, so that promise holds only for a frame something
//! else marked. A bind is a plain `fn` and cannot capture, so data from
//! outside the application — a global — is the only way a row can show
//! changing data, and that is what these cases change.
//!
//! Three cases, each against `Everything` in one process, each printing
//! what `Boundaries` marked, the row text rects, and both list hashes:
//!
//! 1. **A global changed between pumps**, with nothing queued: once
//!    reported through [`Host::invalidate`] (equal), and once with
//!    nothing reported (stale — the contract, pinned rather than
//!    implied: an unreported write goes unseen under `Boundaries`).
//! 2. **The f4b case**: a split application whose click, in a sibling
//!    container, changes the data. M29/T29.6 narrowed a split
//!    application's consumed click to the consumed subtree, so the list
//!    was never marked. Since M41/T41.3 the handler reports the change
//!    the way `Repeat::bind`'s rustdoc asks — it bumps a version in its
//!    state, which a value `#[bind]` copies into `Repeat::generation` —
//!    and the binding marks exactly the list. The click lands and the
//!    `Everything` arm's rows change, so the case can fail; a click that
//!    changes no data still narrows to one range.
//! 3. **Rows that are containers**, after a *reported* change. A row was
//!    laid out with the frame's `Changed`, whose ranges are main-table
//!    indices, while the row's own indices are its arena slot's — so a
//!    derived row asked whether an unrelated main-table range was clean,
//!    and kept its old geometry even though the list was invalidated.
//!    Since T41.3 a marked repeater lays its rows out under
//!    `Changed::ALL`.
//! 4. **A generation bumped without a mark**, on a frame that reaches the
//!    repeater because its sibling was invalidated: the repeater itself
//!    is clean, and it is the moved `generation` that lays its container
//!    rows out again.
//! 5. and 6. **`List` and `Dyn`** have the same shape — content laid out
//!    in an arena whose indices start at zero — and the same fix,
//!    `Changed::arena_view`.
// A test target is its own crate root, so the library's Android allow of
// `missing_const_for_thread_local` does not reach it (R-g-close-62;
// the reason is at the library root's attribute, R-g-close-54).
#![cfg_attr(target_os = "android", allow(clippy::missing_const_for_thread_local))]

use std::cell::Cell;

use fulgurite::event::EventCtx;
use fulgurite::invalidate::{Everything, Invalidation};
use fulgurite::prelude::*;
use fulgurite::repeat::Repeat;
use fulgurite::retain::Incremental;
use fulgurite::{Cmd, DisplayList};
use fulgurite_shell::Host;
use fulgurite_widgets::prelude::*;

thread_local! {
    /// What every bind reads: the row index plus this.
    static DATA: Cell<usize> = const { Cell::new(0) };
}

fn bind_label(row: &mut Label<String>, i: usize, _: &()) {
    fulgurite::bind::format_into(row, format_args!("row {}", i + DATA.with(Cell::get)));
}

/// A row that is a derived container, for case 3.
#[derive(StaticTree, Default)]
#[widget(row, spacing = 2.0)]
struct Boxed {
    name: Label<String>,
}

fn bind_boxed(row: &mut Boxed, i: usize, _: &()) {
    // Wider text for a larger offset, so a stale box is a different box.
    let d = DATA.with(Cell::get);
    let tail = if d == 0 { "" } else { " and a much longer tail" };
    fulgurite::bind::format_into(&mut row.name, format_args!("row {}{tail}", i + d));
}

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct Side {
    #[widget_id("go")]
    go: Button<Store>,
}

/// The list inside a container of its own: a derived container checks
/// its own range at the top of `layout`, so this is the node a narrowed
/// frame skips. A `Repeat` directly under the root would be laid out
/// whenever the root was, and the case could not fail.
#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct Body {
    #[widget_id("list")]
    list: Repeat<Label<String>, ()>,
}

#[derive(StaticTree, Default)]
#[widget(column, spacing = 4.0)]
struct Ui {
    side: Side,
    body: Body,
}

#[derive(Default)]
struct Store {
    n: u32,
    /// The data's version: bumped by a handler that changes `DATA`.
    version: u64,
}

/// Split: a handler gets the `Store`, never the tree. The list's
/// `generation` is bound from the store — how a split application
/// reports a data change (M41/T41.3).
#[derive(DeriveApp, Default)]
struct Split {
    #[tree]
    ui: Ui,
    #[state]
    #[bind(ui.body.list.generation, version)]
    store: Store,
}

#[derive(StaticTree, Default)]
#[widget(column, spacing = 4.0)]
struct BoxedUi {
    #[widget_id("head")]
    head: Label<String>,
    #[widget_id("list")]
    list: Repeat<Boxed, ()>,
}

#[derive(DeriveApp, Default)]
struct BoxedApp {
    #[tree]
    ui: BoxedUi,
}

/// Every `row …` text run: its rect and its string.
fn rows(list: &DisplayList) -> Vec<([f32; 4], String)> {
    list.cmds
        .iter()
        .filter_map(|c| match c {
            Cmd::Text { rect, text, .. } if list.str_of(*text).starts_with("row ") => {
                Some((*rect, list.str_of(*text).to_owned()))
            }
            _ => None,
        })
        .collect()
}

fn split<I: Invalidation>() -> Host<Split, Incremental, I> {
    let mut a = Split::default();
    a.ui.side.go.label = "go";
    a.ui.side.go.on_click = Some(|s: &mut Store, _: &EventCtx| {
        s.n += 1;
        // Set, not bumped: both arms click, and both must see one change.
        // The version is set the same way, per store — `DATA` is shared
        // by both arms' hosts, so it cannot say which arm has seen it —
        // and a second click therefore changes no data and reports none.
        DATA.with(|d| d.set(100));
        s.version = 1;
    });
    a.ui.body.list = Repeat::new(50, 20.0, bind_label);
    let mut h: Host<Split, Incremental, I> = Host::new(a, 240, 160);
    h.pump();
    h.pump();
    h
}

fn boxed<I: Invalidation>() -> Host<BoxedApp, Incremental, I> {
    let mut a = BoxedApp::default();
    a.ui.head.set("head".into());
    a.ui.list = Repeat::new(50, 20.0, bind_boxed);
    let mut h: Host<BoxedApp, Incremental, I> = Host::new(a, 360, 160);
    h.pump();
    h.pump();
    h
}

/// Compare one frame of the two arms and print it. Returns whether the
/// lists are equal.
fn same_frame<A: App, I: Invalidation>(
    what: &str,
    e: &Host<A, Incremental, Everything>,
    b: &Host<A, Incremental, I>,
) -> bool {
    let (re, rb) = (rows(&e.list), rows(&b.list));
    let (he, hb) = (e.list.hash_from(0), b.list.hash_from(0));
    println!(
        "{what}: marks {:?} | Everything {he:#x} first row {:?} | Boundaries {hb:#x} first row {:?} | bound: equal -> {}",
        b.last_marks(),
        re.first(),
        rb.first(),
        he == hb
    );
    he == hb
}

/// Case 1: a global changed with nothing queued. Reported, the frame
/// matches; unreported, it is stale, which is the contract.
#[test]
fn a_reported_data_change_is_drawn_and_an_unreported_one_is_not() {
    DATA.with(|d| d.set(0));
    let mut e: Host<Split, Incremental, Everything> = split();
    let mut b: Host<Split> = split();
    let before = rows(&e.list);
    assert!(same_frame("settled", &e, &b), "setup: the two arms start apart");

    // Unreported.
    DATA.with(|d| d.set(100));
    assert!(!e.pump() && !b.pump(), "setup: nothing was queued, so nothing is handled");
    let after = rows(&e.list);
    assert_ne!(before.first(), after.first(), "Everything's rows did not change, so this case cannot fail");
    assert!(!same_frame("unreported", &e, &b), "an unreported data change was drawn under Boundaries — the contract changed");

    // Reported.
    assert!(b.invalidate("list"), "the list id must exist");
    b.pump();
    e.pump();
    assert!(same_frame("reported", &e, &b), "a reported data change was not drawn");
}

/// Case 2 (f4b): a click in a sibling container changes the data.
#[test]
fn a_click_that_changes_a_repeaters_data_draws_the_same_frame() {
    DATA.with(|d| d.set(0));
    let mut e: Host<Split, Incremental, Everything> = split();
    let mut b: Host<Split> = split();
    let before = rows(&e.list);
    let go = fulgurite::style::index_of_wid(<Ui as Widget>::SUB_TABLE, "go").unwrap();
    let s = b.states[go];
    let (x, y) = (s.pos.x + s.size.w / 2.0, s.pos.y + s.size.h / 2.0);
    e.click(x, y);
    b.click(x, y);
    let (he, hb) = (e.pump(), b.pump());
    assert!(he && hb, "setup: the click was not handled ({he}/{hb})");
    assert_eq!((e.app.store.n, b.app.store.n), (1, 1), "setup: the handler did not run");
    assert_ne!(before.first(), rows(&e.list).first(), "Everything's rows did not change, so this case cannot fail");
    let m = b.last_marks();
    // Two: the hover's mark on the button (T25.0 — the pointer arrived
    // with this click) and the binding's on the list.
    println!("click marked {m:?} (bound: not all, two ranges -- the hovered button and the list)");
    assert!(!m.all, "the click fell back to marking everything: the fix is not narrow");
    assert_eq!(m.ranges, 2, "the data change did not mark the list, or marked more than it");
    for f in 0..3 {
        assert!(same_frame(&format!("after click, frame {f}"), &e, &b), "frame {f}: the list is stale under Boundaries");
        e.pump();
        b.pump();
    }

    // Accept direction: a click that changes no data marks nothing. The
    // pointer is already on the button, and a split application's
    // handler writes only its state, which moved no binding.
    e.click(x, y);
    b.click(x, y);
    assert!(e.pump() && b.pump(), "setup: the second click was not handled");
    assert_eq!(b.app.store.n, 2, "setup: the second click's handler did not run");
    let m = b.last_marks();
    println!("second click marked {m:?} (bound: not all, no range)");
    assert!(!m.all && m.ranges == 0, "a click with no data change marked something: {m:?}");
    assert!(same_frame("after second click", &e, &b), "the second click's frame differs");
}

/// Case 3: rows that are containers keep their geometry after a
/// reported change.
#[test]
fn container_rows_are_laid_out_again_after_a_reported_change() {
    DATA.with(|d| d.set(0));
    let mut e: Host<BoxedApp, Incremental, Everything> = boxed();
    let mut b: Host<BoxedApp> = boxed();
    let before = rows(&e.list);
    DATA.with(|d| d.set(7));
    assert!(b.invalidate("list"), "the list id must exist");
    e.pump();
    b.pump();
    let after = rows(&e.list);
    assert_ne!(before.first(), after.first(), "Everything's rows did not change, so this case cannot fail");
    let (wb, wa) = (before[0].0[2] - before[0].0[0], after[0].0[2] - after[0].0[0]);
    println!("Everything's first row text: {wb} px wide before, {wa} px after (bound: wider)");
    // The geometry, not only the text: a row keeps its text-changed-but-
    // box-stale shape under *both* strategies if the repeater ignores its
    // own mark everywhere, and the frames then agree about a stale box
    // (M41/T41.3's injection C, which left this case green without it).
    assert!(wa > wb, "Everything's row did not widen, so this case cannot fail on geometry");
    assert!(same_frame("reported, container rows", &e, &b), "container rows kept last frame's geometry after Host::invalidate");
}

/// Case 4: the repeater is reached (its sibling was marked) but not
/// marked itself; the moved `generation` is what re-lays its rows.
#[test]
fn a_moved_generation_lays_container_rows_out_again() {
    DATA.with(|d| d.set(0));
    let mut e: Host<BoxedApp, Incremental, Everything> = boxed();
    let mut b: Host<BoxedApp> = boxed();
    let before = rows(&e.list);
    DATA.with(|d| d.set(7));
    e.app.ui.list.generation += 1;
    b.app.ui.list.generation += 1;
    // The sibling, not the list: the root is laid out, so the repeater
    // is reached with its own range clean.
    assert!(b.invalidate("head"), "the head id must exist");
    e.pump();
    b.pump();
    let after = rows(&e.list);
    assert_ne!(before.first(), after.first(), "Everything's rows did not change, so this case cannot fail");
    let (wb, wa) = (before[0].0[2] - before[0].0[0], after[0].0[2] - after[0].0[0]);
    println!("Everything's first row text: {wb} px wide before, {wa} px after (bound: wider)");
    assert!(wa > wb, "Everything's row did not widen, so this case cannot fail on geometry");
    let m = b.last_marks();
    assert!(!m.all && m.ranges == 1, "setup: expected only the head marked, got {m:?}");
    assert!(same_frame("generation moved, list unmarked", &e, &b), "container rows ignored a moved generation");
}

#[derive(StaticTree, Default)]
#[widget(column, spacing = 4.0)]
struct ListUi {
    #[widget_id("head")]
    head: Label<String>,
    #[widget_id("items")]
    items: fulgurite::hatch::List<Boxed>,
}

#[derive(DeriveApp, Default)]
struct ListApp {
    #[tree]
    ui: ListUi,
}

fn listed<I: Invalidation>() -> Host<ListApp, Incremental, I> {
    let mut a = ListApp::default();
    a.ui.head.set("head".into());
    a.ui.items = fulgurite::hatch::List::new((0..4).map(|_| Boxed::default()).collect());
    for (k, it) in a.ui.items.items.iter_mut().enumerate() {
        it.name.set(format!("row {k}"));
    }
    let mut h: Host<ListApp, Incremental, I> = Host::new(a, 360, 160);
    h.pump();
    h.pump();
    h
}

/// Case 5: `List` has `Repeat`'s index-space shape — its items are laid
/// out in an arena — so a reported write to an item must re-lay it.
#[test]
fn a_lists_container_items_are_laid_out_again_after_a_reported_change() {
    let mut e: Host<ListApp, Incremental, Everything> = listed();
    let mut b: Host<ListApp> = listed();
    let before = rows(&e.list);
    for h in [&mut e.app, &mut b.app] {
        h.ui.items.items[0].name.set("row 0 and a much longer tail".into());
    }
    assert!(b.invalidate("items"), "the items id must exist");
    e.pump();
    b.pump();
    let after = rows(&e.list);
    let (wb, wa) = (before[0].0[2] - before[0].0[0], after[0].0[2] - after[0].0[0]);
    println!("Everything's first item text: {wb} px wide before, {wa} px after (bound: wider)");
    assert!(wa > wb, "Everything's item did not widen, so this case cannot fail on geometry");
    assert!(same_frame("reported, list items", &e, &b), "a List's container items kept last frame's geometry after Host::invalidate");
}

thread_local! {
    /// The width of every `Grow` leaf.
    static GROW: Cell<f32> = const { Cell::new(10.0) };
}

/// A leaf whose width is whatever `GROW` says: the smallest thing whose
/// box changes with no field anyone could write through a `Dyn`.
#[derive(Default)]
struct Grow;

impl fulgurite::Widget for Grow {
    const ARENA_NAMES: fulgurite::widget::ArenaNames = fulgurite::widget::ArenaNames::NONE;
    const NODE_COUNT: usize = 1;
    const DEPTH: usize = 1;
    const STACK: usize = ::fulgurite::desc::LEAF_STACK_BYTES;
    const IS_RIGID: bool = true;
    const SUB_TABLE: &'static [fulgurite::NodeDesc] =
        &[fulgurite::NodeDesc::new(0, fulgurite::NO_PARENT, 0, 0, 0)];
    const KIND: &'static str = "grow-probe";
    const SEEDS: &'static [fulgurite::style::Seed] =
        &[fulgurite::style::Seed::unlinted(Self::KIND, Self::type_defaults)];
}

impl fulgurite::widget::Node for Grow {
    fn layout(
        &mut self,
        _cx: &mut fulgurite::LayoutCx,
        limits: fulgurite::Constraints,
        style: &[fulgurite::Style],
        st: &mut [fulgurite::NodeState],
        i: usize,
    ) -> fulgurite::Size {
        let size = fulgurite::ops::resolve_self(limits, &style[i], fulgurite::Size { w: GROW.with(Cell::get), h: 10.0 });
        fulgurite::ops::record_painted(st, i, limits, size, &style[i])
    }

    fn paint(&self, st: &[fulgurite::NodeState], i: usize, out: &mut dyn fulgurite::display::Painter) {
        let r = fulgurite::ops::rect_of(&st[i]);
        out.rect(r, fulgurite::Color(0, 0, 0, 255));
    }

    fulgurite::leaf_common!(Grow, 0, nohit);
}

impl<S> fulgurite::event::Handlers<S> for Grow {
    fn handler(&self, _sel: fulgurite::event::NodeSel) -> Option<fn(&mut S, &fulgurite::EventCtx)> {
        None
    }
}

/// A derived container inside the island, so something there has a
/// boundary to skip at.
#[derive(StaticTree, Default)]
#[widget(row, spacing = 2.0)]
struct Island {
    grow: Grow,
    tail: Label,
}

#[derive(StaticTree, Default)]
#[widget(column, spacing = 4.0)]
struct DynUi {
    #[widget_id("head")]
    head: Label<String>,
    /// Two more nodes ahead of the island, so its main-table range
    /// (4..5) does not overlap the island's own arena indices (0..3). At
    /// index 2 it did, and the case was green without the fix: the
    /// island's root asked about 0..3, the mark was 2..3, and the
    /// coincidence re-laid it.
    pad: Label,
    pad2: Label,
    #[widget_id("island")]
    island: fulgurite::hatch::Dyn<DynApp>,
}

#[derive(DeriveApp, Default)]
struct DynApp {
    #[tree]
    ui: DynUi,
}

fn islanded<I: Invalidation>() -> Host<DynApp, Incremental, I> {
    let mut a = DynApp::default();
    a.ui.head.set("head".into());
    a.ui.island = fulgurite::hatch::Dyn::new(Island { grow: Grow, tail: Label::new("tail") });
    let mut h: Host<DynApp, Incremental, I> = Host::new(a, 360, 160);
    h.pump();
    h.pump();
    h
}

/// Where the island's `tail` label is painted.
fn tail_x(list: &DisplayList) -> Option<f32> {
    list.cmds.iter().find_map(|c| match c {
        Cmd::Text { rect, text, .. } if list.str_of(*text) == "tail" => Some(rect[0]),
        _ => None,
    })
}

/// Case 6: a `Dyn` island has the same index-space shape.
#[test]
fn a_dyn_islands_containers_are_laid_out_again_after_a_reported_change() {
    GROW.with(|g| g.set(10.0));
    let mut e: Host<DynApp, Incremental, Everything> = islanded();
    let mut b: Host<DynApp> = islanded();
    let island = fulgurite::style::index_of_wid(<DynUi as Widget>::SUB_TABLE, "island").unwrap();
    assert!(island >= 3, "setup: the island at {island} overlaps its own arena's 0..3");
    let before = tail_x(&e.list);
    GROW.with(|g| g.set(90.0));
    assert!(b.invalidate("island"), "the island id must exist");
    e.pump();
    b.pump();
    let (xe, xb) = (tail_x(&e.list), tail_x(&b.list));
    println!("tail x: Everything {before:?} -> {xe:?} | Boundaries {xb:?} (bound: equal, and Everything moved)");
    assert_ne!(before, xe, "Everything's tail did not move, so this case cannot fail");
    assert_eq!(xe, xb, "a Dyn island's container kept last frame's geometry after Host::invalidate");
}

// ---- A row bind is lent the application's state: M92/T92.90 ----------

/// What the rows show. Each host of the program owns one.
#[derive(Default)]
struct Names {
    names: Vec<&'static str>,
    version: u64,
}

fn bind_name(row: &mut Label<String>, i: usize, s: &Names) {
    fulgurite::bind::format_into(row, format_args!("row {}", s.names.get(i).copied().unwrap_or("-")));
}

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct NamedBody {
    #[widget_id("list")]
    list: Repeat<Label<String>, Names>,
}

#[derive(StaticTree, Default)]
#[widget(column, spacing = 4.0)]
struct NamedUi {
    #[widget_id("head")]
    head: Label<String>,
    body: NamedBody,
}

#[derive(DeriveApp, Default)]
struct Named {
    #[tree]
    ui: NamedUi,
    #[state]
    #[bind(ui.body.list.generation, version)]
    #[bind(ui.body.list.count, names.len())]
    store: Names,
}

fn named<I: Invalidation>(names: &[&'static str]) -> Host<Named, Incremental, I> {
    let mut a = Named::default();
    a.store.names = names.to_vec();
    a.ui.body.list = Repeat::new(names.len(), 20.0, bind_name);
    let mut h: Host<Named, Incremental, I> = Host::new(a, 240, 160);
    h.pump();
    h
}

fn texts<A: App, I: Invalidation>(h: &Host<A, Incremental, I>) -> Vec<String> {
    rows(&h.list).into_iter().map(|r| r.1).collect()
}

/// **Two hosts of one program, in one thread, each show their own rows.**
///
/// Red before T92.90, when the only data path was a global: host A's
/// rows read `["row cy", "row di"]`, host B's data, once A was made to
/// bind again. **The re-bind is asserted**, because a clean repeater
/// under `Boundaries` is not laid out, and A keeping the rows it bound
/// before B existed would pass by accident.
#[test]
fn two_hosts_of_one_program_show_their_own_rows() {
    let mut a: Host<Named> = named(&["ada", "bo"]);
    let mut b: Host<Named> = named(&["cy", "di", "ed"]);
    assert_eq!(texts(&b), ["row cy", "row di", "row ed"], "setup: host B did not draw its own rows");

    // B writes, and A is made to bind again after it.
    b.app.store.names[0] = "cyd";
    b.app.store.version += 1;
    b.pump();
    assert_eq!(texts(&b)[0], "row cyd", "setup: host B's write was not drawn");
    assert!(a.invalidate("list"), "the list id must exist");
    a.pump();
    let m = a.last_marks();
    assert!(!m.all && m.ranges == 1, "setup: host A's list was not laid out again, so it did not re-bind: {m:?}");
    println!("host A after its forced re-bind: {:?} (bound: its own two rows)", texts(&a));
    assert_eq!(texts(&a), ["row ada", "row bo"], "host A's rows are host B's data");

    // And a change to A's own state reaches A's rows through the binding
    // alone, under both strategies.
    let mut e: Host<Named, Incremental, Everything> = named(&["ada", "bo"]);
    for h in [&mut a.app, &mut e.app] {
        h.store.names.push("flo");
        h.store.version += 1;
    }
    a.pump();
    e.pump();
    assert_eq!(texts(&a), ["row ada", "row bo", "row flo"], "host A's own change was not drawn");
    assert_eq!(a.list.hash_from(0), e.list.hash_from(0), "Boundaries and Everything disagree about host A");
}

/// A split application written by hand that sets `STATE_IS_SPLIT` and
/// leaves `App::layout_parts` as provided lends nothing, and **the first
/// layout says so**: the provided method cannot pass in silence.
struct ByHand {
    ui: NamedUi,
    store: Names,
    lends: bool,
}

impl App for ByHand {
    type State = Names;
    fn state_mut(&mut self) -> &mut Names {
        &mut self.store
    }
    const STATE_IS_SPLIT: bool = true;
    type Tree = NamedUi;
    fn tree(&self) -> &NamedUi {
        &self.ui
    }
    fn tree_mut(&mut self) -> &mut NamedUi {
        &mut self.ui
    }
    fn layout_parts(&mut self) -> (&mut NamedUi, &dyn core::any::Any) {
        if self.lends {
            (&mut self.ui, &self.store)
        } else {
            // What the provided body answers.
            (&mut self.ui, &())
        }
    }
    type Msg = fulgurite::event::Never;
    fn apply(_: &mut Names, m: fulgurite::event::Never) -> bool {
        match m {}
    }
}

fn by_hand(lends: bool) -> Host<ByHand> {
    let mut ui = NamedUi::default();
    ui.body.list = Repeat::new(2, 20.0, bind_name);
    let mut h: Host<ByHand> = Host::new(ByHand { ui, store: Names { names: vec!["ada", "bo"], version: 0 }, lends }, 240, 160);
    h.pump();
    h
}

#[test]
fn a_hand_written_split_application_lends_its_state() {
    assert_eq!(texts(&by_hand(true)), ["row ada", "row bo"]);
}

#[test]
#[should_panic(expected = "this layout was lent no `repeat_data::Names`")]
fn a_repeater_lent_no_state_refuses_its_first_layout() {
    by_hand(false);
}
