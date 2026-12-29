//! **The event-variant matrix** — M97/T97.0
//! (`docs/plan-review-fixes-a24949d4.md`, R6 §3 B).
//!
//! Pointer, key, text, composition, paste and action each carried their
//! own copy of the input rules — the modal trap, live focus, reveal,
//! re-hover, the single-line filter — and R6 found one path missed in
//! every one of them. So this file crosses the two axes: every **rule**
//! (a column) against every **variant** (a row), each cell either judged
//! over the catalogue or marked not to apply, with the reason, by
//! [`rows`]. A variant or a rule added to the enums below fails
//! [`every_cell_is_decided`] until the table says what it is.
//!
//! **Where each enumeration comes from** (M98/T98.0, R-m-critic-2). The
//! rows are core's kinds, not a hand list: `EventKind::ALL`,
//! `ActionKind::ALL` and the host rows every `Session` entry drives
//! ([`host_rows`], over `SessionEntry::ALL`, M98/T98.4). Core's
//! `Event`, `Action` and `Key` are `#[non_exhaustive]`, so a match on
//! them outside core needs a wildcard arm, which is what let a new
//! variant through; each kind enum and its `ALL` are written by one macro
//! list in `event.rs`, `Event::kind()` and its siblings are exhaustive
//! there, and [`ev_row`], [`act_row`] and [`host_row`] are exhaustive
//! here. A variant added to `Event` fails core's `kind()`; its kind fails
//! `ev_row`; a rule added to [`Rl`] fails every `Row` literal, since the
//! rules are a struct's fields. The trap's keys are `KeyKind::ALL`
//! ([`trap_keys`]), each pressed or excused with a reason.
//!
//! The tree is the crate's catalogue (`tests/catalogue`, one field per
//! `Node` impl) on a page inside a `ScrollView`, with an open-able
//! `Modal` holding one button above it, in an 800 × 600 window — so a
//! key bubbling out of a control reaches a real scroller, and a modal
//! has something behind it. **Every case runs on two hosts in lockstep**,
//! one `Boundaries<256>` and one `Everything`: each rule is judged on
//! both, and after every input of the case the two hosts' `NodeState`s
//! are compared, which is the **consumer-marked** column (what the
//! shadow oracle compares, without the `shadow-oracle` feature no test
//! of this crate is built with).
//!
//! The columns:
//!
//! - **trap** — with the modal open, no input targeted at a node outside
//!   its span, or bubbled out of its panel, changes the state outside the
//!   span: every `NodeState` there, focus, and the count of catalogue
//!   handlers that ran (a thread-local count, wired on the button, the toggles,
//!   the chip, the video's seek and the linked markdown). Every case runs
//!   three times: plainly, with a passive tip open over the modal
//!   (M97/T97.11, R-k-gates-5: a rule that reads the topmost overlay
//!   rather than `pass::top_active`'s topmost non-passive one sees the
//!   tip), and with a non-passive menu open inside the modal (M98/T98.0,
//!   R-m-core-frame-2: a rule that reads `top_active` sees the menu, not
//!   the modal). **Then once per class `overlaid` leaves to `dispatch_at`**
//!   (M100/T100.0, R-o-core-frame-1), the keys and actions only: a
//!   non-passive popup anchored to the window open in the modal (neither
//!   modal nor a menu an outside press closes; each run prints the top
//!   overlay's `(modal, consumes, passive)` and asserts it), a closable
//!   toast in such a popup, focus on its ×, and the first with focus
//!   cleared inside the modal, a walk from no focus. The fixtures give each walk out of the modal somewhere
//!   to land (M98/T98.0): a singly focusable sibling beside each modal
//!   (`#lone`, `#lone2`, shown only here, for the arrow group's climb), a
//!   `ContextMenu` around the whole page (`#ctx`, for a context request
//!   that bubbles out), and the outer modal under [`Catch`], an ancestor
//!   that takes everything (for pass 1, pass 2, the activation redirect,
//!   and `deliver`). The Touch cell holds a touch past the long-press
//!   threshold on the host's clock, not a wall clock.
//! - **live** — a focused node disabled, or hidden, after it took focus
//!   answers nothing: no caret, no copy, no composition, no paste, no
//!   key, no character, no action, and no focus by action.
//! - **reveal** — input the focused node consumes brings its
//!   `Node::reveal_rect` back inside the page when it was scrolled away.
//! - **rehover** — after content moved under a still pointer, the
//!   hovered node is what is under the pointer. A case that moved nothing
//!   is not judged; a cell with no moving case fails.
//! - **filter** — no control character and no line ending
//!   (`fulgurite::text::ends_line`'s set, iterated, M98/T98.6) reaches a
//!   single-line field's value, nor any but `'\n'` a multi-line one's:
//!   what its paste
//!   keeps (read back by Ctrl+A and `Host::copy`). Every focused node with
//!   a caret is a field.
//! - **marked** — the two strategies agree after every input.
//! - **own** — key ownership (M97/T97.4): every focusable node, closed
//!   and open, walked through the arrows and the page keys. A key its
//!   kind's row in `tests/catalogue/keys.rs` lists never leaves the
//!   control (focus stays, the page stays, nothing open closes); a key
//!   the row says it takes is consumed by some press of the kind; a key
//!   some press consumed is in the row; and every focusable kind has a
//!   row. The row is the enumeration, so a control that drops a key
//!   altogether is still judged. It replaced `owns_arrows.rs`, a list of
//!   eight (R-k-widgets-other-2).
//! - **layout** — own box, laid out (M97/T97.5, R-k-core-frame-2): every
//!   catalogue field and every one of core's hand-written containers
//!   (`List`, `Dyn`, `Repeat`, `Either`, `Option`, held by `Core` beside
//!   the catalogue), each given a box narrower than its offer (200 in an
//!   800 px window, 45 in a 90 px one), lays everything it holds in flow
//!   out inside that box by 0.5 px, its arena's rows included. M57/B26's
//!   own-size rule, which `wrapper_contract.rs` holds per wrapper at one
//!   size, over the whole catalogue at two.
//! - **paint** — own box, painted (M97/T97.5, R-k-widgets-other-4): at
//!   window widths 40, 90 and 800, every node with a box draws its own
//!   commands (its paint less its table children's, overlays deferred and
//!   dropped, anything under a clip it pushed exempt) inside that box by
//!   0.5 px.
//! - **reach** — a control with a pointer path has a keyboard and an
//!   action path (M97/T97.0's column, built for T97.7): every press point
//!   (a node's middle, and 6 px in from its right edge) whose press and
//!   release are handled and change the frame has a focusable node there
//!   that some key, alone or with Shift, changes the frame from while the
//!   control takes it and keeps focus (M98/T98.20: a key that walked focus
//!   away passed), and an action that does. Kinds decided pointer-only are
//!   listed with the reason (`REACH_EXEMPT`), and kinds with no action
//!   path by design in `REACH_ACT_EXEMPT`.
//! - **bubble** — an action its target declined (M98/T98.2,
//!   R-m-widgets-other-2): every action kind but `Focus` (which walks
//!   nothing) posted to every catalogue node the pass would deliver to,
//!   with every `Collapsible` open and the `SplitPane` given a height so
//!   what they hold is a target. No ancestor takes it and no application
//!   handler runs, read from the pass's own `Consumed` (the taker, and
//!   whether a handler ran). By design, a `ScrollPage` is the enclosing
//!   scroller's (`SCROLLS_A_PAGE`) and a part's disclosure its owner's
//!   (`TAKEN_BY_ITS_OWNER`); `Default` and `ContextMenu` bubble by design
//!   and are `Na`, each reason held by a printed count of cases that did.
//! - **drag off** — a release is judged where it lands (M98/T98.3,
//!   R-m-widgets-other-1): every catalogue node pressed at its middle and
//!   6 px in from its right edge, dragged **vertically only** and,
//!   separately, **horizontally only** to 8 px past both its box and the
//!   pressed node's, then released, against the same run cancelled there.
//!   A receiver that captured the pointer and tests one axis or one bound
//!   is red on the drag along the other. Kinds whose release acts off the
//!   node by design are `RELEASE_OFF_ACTS`, with the reason; a point where
//!   a release with no press acts is set aside, as the cancel sweep does.
//! - **hit** — a point is answered by a node that contains it, in that
//!   node's frame (M98/T98.21, R-m-widgets-other-5): at window widths 40,
//!   90 and 800, with nothing open and with each popup open, 25 points
//!   over every drawn catalogue node (and every node of each open
//!   overlay) asked of `pass::hit_test_overlaid`. An answer with no inner
//!   part must contain the point and carry `Hit::local` from its own
//!   origin; `HIT_ALLOWED` holds the two kinds that answer a part for a
//!   point beside it, each reason held by a case that met it.
//! - **consumed** — a scroller that takes a wheel or a page request moved,
//!   so the frame changed (M99/T99.27, R-n-core-1): every catalogue field
//!   and core container pointed at with wheels both ways past both ends,
//!   and sent `ScrollPage` both ways; then a `Repeat` and a `ScrollView`
//!   each scrolled to their end and shrunk to fit, the setup asserted per
//!   member, and wheeled both ways. A taker with nothing to move withholds
//!   the gesture from the scroller outside.
//!
//! Beside the table, one sweep over a variant the table does not cross:
//! **cancel** (M97/T97.10, [`cancel`]) — a press, a drag and a
//! `PointerCancel` on every catalogue node, then a release, against the
//! same run never released.
//!
//! **How each variant arrives.** Pointer, key, text and action go through
//! `Host::post`; composition through `Host::compose`, paste through
//! `Host::paste_taken_with`, and the caret and copy are read through
//! `Host::caret_rect` and `Host::copy`, which reach the focused node with
//! no dispatch in between. So those cells judge the `Host` entry point,
//! not the pass.
//!
//! **Known members** ([`KNOWN`]) are cells red on an open finding, each
//! with a text its failures carry, so one cell holds several members and
//! each is judged alone. A known member must still be red: once its fix
//! lands the entry is removed in the same commit, so the table can only
//! shrink. Prints every cell with its cases and failures (bound 0, or > 0
//! for each known member and 0 for the rest).
//!
//! The reach column lands with the task that closes its known member
//! (T97.7).

// A test target is its own crate root, so the library's Android allow of
// `missing_const_for_thread_local` does not reach it (R-g-close-62; the
// reason is at the library root's attribute, R-g-close-54).
#![cfg_attr(target_os = "android", allow(clippy::missing_const_for_thread_local))]

mod catalogue;

use std::collections::BTreeMap;

use catalogue::CatApp;
use fulgurite::display::Rect;
use fulgurite::event::{Action, ActionKind, Composition, EventCtx, EventKind, Key, KeyKind, Mods};
use fulgurite::menu::MenuEntry;
use fulgurite::invalidate::{Boundaries, Everything, Invalidation};
use fulgurite::retain::Incremental;
use fulgurite::style::{index_of_wid, subtree_range, Length, Patch, Rule, Selector};
use fulgurite::widget::{Node, Widget};
use fulgurite::{App as DeriveApp, Event, StaticTree};
use fulgurite_shell::text::{FontMetrics, FontStack};
use fulgurite_shell::Host;
use fulgurite_widgets::prelude::*;
use fulgurite_widgets::{ContextMenu, Modal};

#[path = "../../fulgurite-shell/tests/fonts/pinned.rs"]
mod pinned;

// ---- the tree ---------------------------------------------------------------

#[derive(StaticTree, Default)]
#[widget(column)]
struct Dialog {
    /// The modal's only control (M98/T98.0): a dialog with one control
    /// beside a page whose group has another is the shape an arrow walked
    /// out of (R-m-core-frame-1).
    #[widget_id("ok")]
    ok: Button<CatApp, String>,
    /// A passive overlay over the modal, open in the trap's second pass
    /// (M97/T97.11): a tooltip's tip is one.
    #[widget_id("tip")]
    tip: fulgurite_widgets::popup::Popup<Label<String>>,
    /// A non-passive overlay inside the modal, open in the trap's third
    /// pass (M98/T98.0): a menu over the modal is the topmost non-passive
    /// overlay, so a rule that asks `top_active` alone finds the menu and
    /// not the modal (R-m-core-frame-2, the plan's B3).
    #[widget_id("menu")]
    menu: fulgurite_widgets::popup::Popup<Label<String>>,
    /// A non-passive popup anchored to the window, open in the trap's
    /// fourth pass (M100/T100.0, R-o-core-frame-1): the class `overlaid`
    /// leaves to `dispatch_at` (neither modal nor a menu a press outside
    /// closes), whose Tab walked the whole table.
    #[widget_id("anchored")]
    anchored: fulgurite_widgets::popup::Popup<Label<String>>,
    /// A closable [`Toast`](fulgurite_widgets::Toast) in such a popup, the
    /// fifth pass: the same class, the plan's second floor member.
    #[widget_id("toast")]
    toast: fulgurite_widgets::popup::Popup<fulgurite_widgets::Toast<String>>,
    /// Words on the panel that take nothing: a press on them, or an
    /// action aimed at them, is the panel's to decline, and what declines
    /// it bubbles towards the page (the plan's B4–B6).
    #[widget_id("note")]
    note: Label<String>,
}

#[derive(StaticTree, Default)]
#[widget(column)]
struct Dialog2 {
    #[widget_id("ok2")]
    ok2: Button<CatApp, String>,
    #[widget_id("tip2")]
    tip2: fulgurite_widgets::popup::Popup<Label<String>>,
    #[widget_id("menu2")]
    menu2: fulgurite_widgets::popup::Popup<Label<String>>,
    #[widget_id("anchored2")]
    anchored2: fulgurite_widgets::popup::Popup<Label<String>>,
    #[widget_id("toast2")]
    toast2: fulgurite_widgets::popup::Popup<fulgurite_widgets::Toast<String>>,
    #[widget_id("note2")]
    note2: Label<String>,
}

/// **An ancestor that takes everything** (M98/T98.0): a press, a key, an
/// action, a context request, a delivered `Linger`, each counted in [`CAUGHT`], and a handler of its own that bumps [`RAN`]. It
/// stands where a clickable card stands around a dialog, so **a walk that
/// leaves the covering modal's span has somewhere to land**: without it,
/// the modal's ancestors declined what bubbled out of the `Veil` and a
/// walk past it changed nothing anyone could see (the plan's B4–B6).
/// Transparent to hits: it claims nothing its content does not, so with
/// the modal closed nothing reaches it and the other columns never meet
/// it.
#[derive(Default)]
struct Catch<W: Widget>(W);

fulgurite::wrapper_tables! {
    struct CatchTable<W>;
    max = 64;
    flags = fulgurite::desc::NodeDesc::CONTAINER;
    seed = fulgurite::style::Seed::new(
        <Catch<W> as Widget>::KIND,
        <Catch<W> as Widget>::type_defaults,
        fulgurite::style::Fields::of(&[fulgurite::style::Fields::WIDTH, fulgurite::style::Fields::HEIGHT, fulgurite::style::Fields::VISIBLE]),
    );
}

impl<W: Widget> Widget for Catch<W> {
    const ARENA_NAMES: fulgurite::widget::ArenaNames = fulgurite::widget::ArenaNames::union(&[<W as Widget>::ARENA_NAMES]);
    const NODE_COUNT: usize = 1 + W::NODE_COUNT;
    const DEPTH: usize = 1 + W::DEPTH;
    const STACK: usize = ::fulgurite::desc::WRAPPER_STACK_BYTES + W::STACK;
    const IS_RIGID: bool = W::IS_RIGID;
    const SUB_TABLE: &'static [fulgurite::desc::NodeDesc] = CatchTable::<W>::NODES;
    const KIND: &'static str = "catch";
    const SEEDS: &'static [fulgurite::style::Seed] = CatchTable::<W>::SEEDS;

    fn type_defaults() -> fulgurite::style::Style {
        fulgurite::style::Style { width: Length::FILL, height: Length::FILL, ..fulgurite::style::Style::default() }
    }
}

impl<W: Widget> Node for Catch<W> {
    fulgurite::node_count!();

    fn kind_name(&self) -> &'static str {
        <Self as Widget>::KIND
    }

    fn defaults(&self) -> fulgurite::style::Style {
        <Self as Widget>::type_defaults()
    }

    fn layout(
        &mut self,
        cx: &mut fulgurite::LayoutCx,
        limits: fulgurite::desc::Constraints,
        style: &[fulgurite::style::Style],
        st: &mut [fulgurite::NodeState],
        i: usize,
    ) -> fulgurite::desc::Size {
        let me = style[i];
        if !me.visible {
            return fulgurite::ops::hide_subtree(st, i, limits, Self::NODE_COUNT);
        }
        let own = fulgurite::ops::within_own_size(limits, &me);
        let inner = fulgurite::desc::Constraints { min_w: 0.0, max_w: own.max_w, min_h: 0.0, max_h: own.max_h };
        let c = self.0.layout(cx, inner, style, st, i + 1);
        let s = fulgurite::ops::resolve_self(limits, &me, c);
        fulgurite::ops::record_painted(st, i, limits, s, &me)
    }

    fn place(&mut self, origin: fulgurite::desc::Point, style: &[fulgurite::style::Style], st: &mut [fulgurite::NodeState], i: usize) {
        st[i].pos = origin;
        self.0.place(origin, style, st, i + 1);
    }

    fn paint(&self, st: &[fulgurite::NodeState], i: usize, out: &mut dyn fulgurite::Painter) {
        fulgurite::ops::paint_child(&self.0, st, i + 1, out);
    }

    fn hit(&self, st: &[fulgurite::NodeState], i: usize, x: f32, y: f32) -> Option<fulgurite::Hit> {
        self.0.hit(st, i + 1, x, y)
    }

    /// Everything a control acts on. Not a key's release, which no
    /// stock control acts on and which reaches every ancestor of a focus
    /// that declines it, nor a focus change, which a card is not told of:
    /// a leaving focus is told through `pass::deliver`, the path the
    /// Linger cell judges.
    fn on_event(&mut self, ev: &Event, _: &EventCtx) -> bool {
        if matches!(ev, Event::Focus { .. } | Event::Key { down: false, .. }) {
            return false;
        }
        CAUGHT.with(|c| c.set(c.get() + 1));
        true
    }

    fn node(&self, k: usize) -> &dyn Node {
        if k == 0 {
            self
        } else {
            self.0.node(k - 1)
        }
    }

    fn node_mut(&mut self, k: usize) -> &mut dyn Node {
        if k == 0 {
            self
        } else {
            self.0.node_mut(k - 1)
        }
    }
}

impl<W: Widget + fulgurite::event::Handlers<S>, S> fulgurite::event::Handlers<S> for Catch<W> {
    fn handler(&self, sel: fulgurite::event::NodeSel) -> Option<fn(&mut S, &EventCtx)> {
        if sel.i == 0 {
            return Some(|_, _| RAN.with(|r| r.set(r.get() + 1)));
        }
        self.0.handler(fulgurite::event::NodeSel { i: sel.i - 1, inner: sel.inner })
    }
}

/// A row for core's containers: a button and a spacer that fills, so a
/// row offered more than its container's box takes all of it.
#[derive(StaticTree, Default)]
#[widget(row, spacing = 0.0)]
struct Item {
    b: Button<CatApp, String>,
    s: fulgurite_widgets::ops::Spacer,
}

/// Core's hand-written containers (`hatch.rs`, `repeat.rs`), which the
/// catalogue (one field per `Node` impl of the widgets crate) does not
/// hold: the own-box columns judge them beside it (M97/T97.5).
#[derive(StaticTree, Default)]
#[widget(column, spacing = 4.0)]
struct Core {
    #[widget_id("core-list")]
    list: fulgurite::hatch::List<Item>,
    #[widget_id("core-dyn")]
    isle: fulgurite::hatch::Dyn<CatApp>,
    #[widget_id("core-repeat")]
    rep: fulgurite::repeat::Repeat<Item, ()>,
    #[widget_id("core-either")]
    either: fulgurite::hatch::Either<Item, Item>,
    #[widget_id("core-option")]
    option: Option<Item>,
}

/// The page: a modal **in its flow** (`#inner`), so a key bubbling out
/// of the modal's panel reaches the page's scroller, then the catalogue,
/// then core's containers.
#[derive(StaticTree, Default)]
#[widget(column, spacing = 4.0)]
struct Page {
    #[widget_id("inner")]
    inner: Modal<Dialog2>,
    /// A singly focusable sibling of the in-flow modal, shown in the
    /// trap only (M98/T98.0): with it, the modal's parent is a group of
    /// two, the modal standing for its one button (R-m-core-frame-1).
    #[widget_id("lone2")]
    lone2: Button<CatApp, String>,
    cat: catalogue::Ui,
    #[widget_id("core")]
    core: Core,
}

/// The page in a scroller, and a modal **over it** (`#over`, a stack),
/// which covers the window as an application's modal does.
#[derive(StaticTree, Default)]
#[widget(stack)]
struct Mat {
    #[widget_id("page")]
    page: ScrollView<Page>,
    /// The covering modal's singly focusable sibling, shown in the trap
    /// only, as `#lone2` is the in-flow one's.
    #[widget_id("lone")]
    lone: Button<CatApp, String>,
    /// `#over` names the catch-all ancestor; the modal is its content.
    #[widget_id("over")]
    over: Catch<Modal<Dialog>>,
}

/// **The page's context menu, around everything** (M98/T98.0): a context
/// request that bubbles out of either modal opens it (R-m-critic-1).
#[derive(StaticTree, Default)]
#[widget(column)]
struct Root {
    #[widget_id("ctx")]
    ctx: ContextMenu<Mat>,
}

/// Split, so the catalogue's handlers (`fn(&mut CatApp, ..)`) are this
/// application's: they run on `st`.
#[derive(DeriveApp, Default)]
struct MatApp {
    #[tree]
    ui: Root,
    #[state]
    st: CatApp,
}

static PAGE_MENU: [MenuEntry; 1] = [MenuEntry::new("Delete page", 1)];

const T: &[fulgurite::desc::NodeDesc] = <Root as Widget>::SUB_TABLE;
const W: u32 = 800;
const H: u32 = 600;

fn idx(wid: &str) -> usize {
    index_of_wid(T, wid).unwrap_or_else(|| panic!("no #{wid}"))
}

thread_local! {
    /// Catalogue handlers wired to count have run, on either host of the
    /// pair (both run on this thread).
    static RAN: std::cell::Cell<u32> = const { std::cell::Cell::new(0) };
}

fn bump(_: &mut CatApp, _: &EventCtx) {
    RAN.with(|r| r.set(r.get() + 1));
}

thread_local! {
    /// Events the catch-all ancestor took: every walk that left the
    /// covering modal's span and landed on it.
    static CAUGHT: std::cell::Cell<u32> = const { std::cell::Cell::new(0) };
    /// The covering and in-flow modals' buttons' own handler: inside the
    /// span, so not part of what the trap holds still, but what a press
    /// that should have closed a menu instead activates (R-m-core-frame-2).
    static OK_RAN: std::cell::Cell<u32> = const { std::cell::Cell::new(0) };
}

fn ok_bump(_: &mut CatApp, _: &EventCtx) {
    OK_RAN.with(|r| r.set(r.get() + 1));
}

fn app() -> MatApp {
    let mut a = MatApp::default();
    a.ui.ctx = ContextMenu::new(Mat::default(), &PAGE_MENU);
    let m = &mut a.ui.ctx.content;
    m.over = Catch(Modal::new(Dialog::default()));
    m.over.0.panel.ok.label = "OK".into();
    m.over.0.panel.ok.on_click = Some(ok_bump);
    m.over.0.panel.note = Label::new("Words on the panel".into());
    m.page.content.inner = Modal::new(Dialog2::default());
    m.page.content.inner.panel.ok2.label = "OK".into();
    m.page.content.inner.panel.ok2.on_click = Some(ok_bump);
    m.page.content.inner.panel.note2 = Label::new("Words on the panel".into());
    for lone in [&mut m.lone, &mut m.page.content.lone2] {
        lone.label = "lone".into();
        lone.on_click = Some(bump);
    }
    for tip in [&mut m.over.0.panel.tip, &mut m.page.content.inner.panel.tip2] {
        *tip = fulgurite_widgets::popup::Popup::new(Label::new("a tip".into()));
        tip.passive = true;
    }
    for menu in [&mut m.over.0.panel.menu, &mut m.page.content.inner.panel.menu2] {
        *menu = fulgurite_widgets::popup::Popup::new(Label::new("a menu".into()));
        menu.passive = false;
    }
    for a in [&mut m.over.0.panel.anchored, &mut m.page.content.inner.panel.anchored2] {
        *a = fulgurite_widgets::popup::Popup::new(Label::new("a snackbar".into()));
        a.passive = false;
        a.anchor = fulgurite_widgets::popup::Anchor::WindowBottom;
    }
    for t in [&mut m.over.0.panel.toast, &mut m.page.content.inner.panel.toast2] {
        let mut toast = fulgurite_widgets::Toast::new("Saved".to_string());
        toast.closable = true;
        *t = fulgurite_widgets::popup::Popup::new(toast);
        t.passive = false;
        t.anchor = fulgurite_widgets::popup::Anchor::WindowBottom;
    }
    let mut cat = catalogue::build();
    cat.button.on_click = Some(bump);
    for t in [&mut cat.cb_off, &mut cat.cb_on] {
        t.on_toggle = Some(bump);
    }
    for t in [&mut cat.sw_off, &mut cat.sw_on] {
        t.on_toggle = Some(bump);
    }
    for t in [&mut cat.ra_off, &mut cat.ra_on] {
        t.on_toggle = Some(bump);
    }
    cat.chip.on_click = Some(bump);
    cat.video.on_seek = Some(bump);
    cat.linked.on_link = Some(bump);
    a.ui.ctx.content.page.content.cat = cat;
    let core = &mut a.ui.ctx.content.page.content.core;
    core.list = fulgurite::hatch::List::new(vec![Item::default(), Item::default()]);
    core.isle = fulgurite::hatch::Dyn::new(Item::default());
    core.rep = fulgurite::repeat::Repeat::new(2, 30.0, fulgurite::repeat::noop_bind);
    core.either = fulgurite::hatch::Either::new(Item::default(), Item::default());
    core.option = Some(Item::default());
    for it in core.list.items.iter_mut() {
        it.b.label = "row".into();
    }
    a
}

/// The page fills the window; the modal in its flow, when open, is a
/// window's height at the top of the page.
fn base_rules() -> Vec<Rule> {
    vec![
        Rule::new(Selector::Id("page"), Patch::new().height(Length::FILL).width(Length::FILL)),
        Rule::new(Selector::Id("inner"), Patch::new().height(Length::Fixed(H as f32)).width(Length::Fixed(W as f32 - 20.0))),
        // Its two rows: a repeater fills the height it is offered.
        Rule::new(Selector::Id("core-repeat"), Patch::new().height(Length::Fixed(60.0))),
        // The modals' singly focusable siblings are the trap's alone.
        Rule::new(Selector::Id("lone"), Patch::new().visible(false)),
        Rule::new(Selector::Id("lone2"), Patch::new().visible(false)),
    ]
}

/// The trap's sheet: the two lone siblings shown (M98/T98.0).
fn trap_rules() -> Vec<Rule> {
    vec![
        Rule::new(Selector::Id("lone"), Patch::new().visible(true).width(Length::Fixed(60.0)).height(Length::Fixed(30.0))),
        Rule::new(Selector::Id("lone2"), Patch::new().visible(true)),
    ]
}

fn sheet(extra: Vec<Rule>) -> &'static [Rule] {
    let mut r = base_rules();
    r.extend(extra);
    Box::leak(r.into_boxed_slice())
}

// ---- the axes ---------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Rl {
    Trap,
    Live,
    Reveal,
    Rehover,
    Filter,
    Marked,
    Own,
    Layout,
    Paint,
    Reach,
    Bubble,
    DragOff,
    Hit,
    Consumed,
}

const RULES: [Rl; 14] = [Rl::Trap, Rl::Live, Rl::Reveal, Rl::Rehover, Rl::Filter, Rl::Marked, Rl::Own, Rl::Layout, Rl::Paint, Rl::Reach, Rl::Bubble, Rl::DragOff, Rl::Hit, Rl::Consumed];

/// **The host's entries that are not events** (M98/T98.0): composition,
/// paste, the caret and copy queries, and the resets a window makes. Each
/// reaches the focused node or every node with no dispatch in between,
/// so each is a row of its own.
///
/// **Not a hand list of rows since T98.4** (R-m-shell-1, Q6): the rows
/// are what [`entry_rows`] says each `Session` entry drives, over
/// `SessionEntry::ALL`, which the shell's `tests/support/session_entries.rs`
/// writes from the one list `tests/session_guard.rs` implements the trait
/// with (so the list is the trait's methods, held by the compiler). A
/// method added to `Session` fails [`entry_rows`]'s exhaustive `match`
/// here until it is a row or decided with a reason. [`HostEntry::Density`]
/// is no session entry ([`HOST_ONLY`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum HostEntry {
    Preedit,
    Commit,
    Paste,
    Caret,
    Copy,
    Resize,
    Scale,
    Insets,
    Density,
}

include!("../../fulgurite-shell/tests/support/session_entries.rs");
session_entries!(session_entry_enum);

const ENTRY_FRAME: &str = "a renderer's read of the frame, not input";
const ENTRY_QUERY: &str = "a query of the session's state: it changes no node";
const ENTRY_FOCUS_LOST: &str = "the window's focus loss: it forgets the activation keys the host holds, and no input reaches a node";
const ENTRY_PLUMBING: &str = "the window's plumbing (a waker, a face, the journal, a reload's save, log and jobs, a full repaint): no input reaches a node";

/// **What each `Session` entry drives**: the host rows it is, or why it
/// is none — exhaustive over `SessionEntry` (M98/T98.4).
fn entry_rows(e: SessionEntry) -> Result<&'static [HostEntry], &'static str> {
    use HostEntry as H;
    use SessionEntry as E;
    Ok(match e {
        E::compose => &[H::Preedit, H::Commit],
        E::paste => &[H::Paste],
        E::caret_rect => &[H::Caret],
        E::copy => &[H::Copy],
        E::resize => &[H::Resize],
        E::set_scale => &[H::Scale],
        E::set_insets => &[H::Insets],
        E::post => return Err("an event: its kinds are the `EventKind` rows"),
        E::a11y_action => return Err("a screen reader's action, posted as `Event::Action`: the `ActionKind` rows; a row's Click (M99/T99.7) is `ActionKind::Default` started at the row (`pass::activate_row`, the pass-2 walk the key path's redirect takes), refused off screen, disabled and outside the modal as an action is, and judged for landing by the shell's `tests/a11y_actions_land.rs`"),
        E::agent => return Err("the agent's input reaches the host as the events, actions, pastes and compositions the other rows judge"),
        E::frame => return Err("the frame every case runs: not an input of its own"),
        E::lifecycle => return Err("the program's hook (`Program::on_lifecycle`), not a node"),
        E::menu_state => return Err("the tray's enabled entries, the program's function, not a node"),
        E::take_requests | E::answer => return Err("a platform request's round trip: its answer reaches `App::answered`, not a node"),
        E::retry => return Err("M36's recovery, judged by the shell's `tests/panic_queue.rs` and `tests/session_guard.rs`"),
        E::list | E::take_damage_for_age | E::timings | E::images => return Err(ENTRY_FRAME),
        E::has_focus
        | E::focus
        | E::scale
        | E::to_logical
        | E::failed
        | E::title
        | E::cursor
        | E::next_deadline_ms
        | E::poll_ms
        | E::poll
        | E::more_deferred
        | E::page
        | E::damage
        | E::shape
        | E::wants_quit
        | E::font_source
        | E::shaders
        | E::reissued
        | E::tray_model
        | E::a11y_tree => return Err(ENTRY_QUERY),
        E::set_waker
        | E::set_fonts
        | E::agent_frame_done
        | E::save
        | E::take_restore_log
        | E::repaint_all
        | E::start_carried => return Err(ENTRY_PLUMBING),
        E::forget_held_keys => return Err(ENTRY_FOCUS_LOST),
    })
}

/// **Host rows no `Session` entry drives**, each with why it is a row.
const HOST_ONLY: &[(HostEntry, &str)] = &[(
    HostEntry::Density,
    "`Host::set_density`, applied from `Program::density` when the host is built, not through the session; a row because a density re-lays every node as a resize does",
)];

/// The host rows: what the session's entries drive, then [`HOST_ONLY`].
fn host_rows() -> Vec<HostEntry> {
    let mut out: Vec<HostEntry> = SessionEntry::ALL.iter().filter_map(|&e| entry_rows(e).ok()).flatten().copied().collect();
    out.extend(HOST_ONLY.iter().map(|&(h, _)| h));
    out
}

/// **A row**: an [`EventKind`], an [`ActionKind`] (one row per action,
/// `EventKind::Action` deciding none of its own) or a host entry. The kinds
/// are core's (M98/T98.0, R-m-critic-2): `Event`, `Action` and `Key` are
/// `#[non_exhaustive]`, so a test outside core cannot match them
/// exhaustively, and this file's own hand-written list of 17 is how
/// fourteen `Event` variants and seven `Action` variants went unjudged.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum V {
    Ev(EventKind),
    Act(ActionKind),
    Host(HostEntry),
}

/// The names the columns' tests were written with, as rows.
#[allow(non_upper_case_globals)]
impl V {
    const Down: V = V::Ev(EventKind::PointerDown);
    const Up: V = V::Ev(EventKind::PointerUp);
    const Move: V = V::Ev(EventKind::PointerMove);
    const Wheel: V = V::Ev(EventKind::Scroll);
    const Key: V = V::Ev(EventKind::Key);
    const Text: V = V::Ev(EventKind::Text);
    const ActDefault: V = V::Act(ActionKind::Default);
    const ActFocus: V = V::Act(ActionKind::Focus);
    const Preedit: V = V::Host(HostEntry::Preedit);
    const Commit: V = V::Host(HostEntry::Commit);
    const Paste: V = V::Host(HostEntry::Paste);
    const Caret: V = V::Host(HostEntry::Caret);
    const Copy: V = V::Host(HostEntry::Copy);
    const Resize: V = V::Host(HostEntry::Resize);
    const Scale: V = V::Host(HostEntry::Scale);
    const Insets: V = V::Host(HostEntry::Insets);
    const Density: V = V::Host(HostEntry::Density);
}

/// Every row: core's `ALL`s, then the host's entries.
fn rows() -> Vec<V> {
    EventKind::ALL
        .iter()
        .map(|&k| V::Ev(k))
        .chain(ActionKind::ALL.iter().map(|&k| V::Act(k)))
        .chain(host_rows().into_iter().map(V::Host))
        .collect()
}

/// Whether a cell is judged, and which test judges it; or why it does
/// not apply.
#[derive(Clone, Copy, Debug)]
enum C {
    /// Judged by the named test function.
    By(&'static str),
    Na(&'static str),
}

use C::{By, Na};

/// **One row's cells, one per rule.** A struct literal names every field,
/// so a rule added here does not compile until every row decides it, as
/// a kind added in core does not compile until [`ev_row`], [`act_row`] or
/// [`host_row`] decides it (M98/T98.0).
#[derive(Clone, Copy, Debug)]
struct Row {
    trap: C,
    live: C,
    reveal: C,
    rehover: C,
    filter: C,
    marked: C,
    own: C,
    layout: C,
    paint: C,
    reach: C,
    bubble: C,
    drag_off: C,
    hit: C,
    consumed: C,
}

impl Row {
    /// A row no rule applies to, for one reason that holds for every rule
    /// (the input reaches no node, or no host sends it).
    const fn na(why: &'static str) -> Row {
        Row { trap: Na(why), live: Na(why), reveal: Na(why), rehover: Na(why), filter: Na(why), marked: Na(why), own: Na(why), layout: Na(why), paint: Na(why), reach: Na(why), bubble: Na(why), drag_off: Na(why), hit: Na(why), consumed: Na(why) }
    }

    fn get(&self, r: Rl) -> C {
        match r {
            Rl::Trap => self.trap,
            Rl::Live => self.live,
            Rl::Reveal => self.reveal,
            Rl::Rehover => self.rehover,
            Rl::Filter => self.filter,
            Rl::Marked => self.marked,
            Rl::Own => self.own,
            Rl::Layout => self.layout,
            Rl::Paint => self.paint,
            Rl::Reach => self.reach,
            Rl::Bubble => self.bubble,
            Rl::DragOff => self.drag_off,
            Rl::Hit => self.hit,
            Rl::Consumed => self.consumed,
        }
    }
}

const NOT_INPUT: &str = "not input: it targets no node, and it moves every node by design";
const QUERY: &str = "a query: it changes no state";
const POINTER_REHOVERS: &str = "a pointer event re-tracks hover itself";
const NO_TEXT: &str = "carries no text";
const NOT_FOCUS: &str = "reaches the node under it, not the focus";
const OWN_BOX_INPUT: &str = "a box is the layout's, judged across the widths a window is given; input that changes a node's content re-lays it the same way";
const OWN_BOX_RESIZE: &str = "a scale, an inset or a density is a change of the logical box the Resize cell's widths already span";
const NOT_KEY: &str = "not a key: ownership is of the navigation keys a focused control is pressed with";
const REACH_FROM: &str = "a press and its release are what find a member; its other two paths are the Key and ActDefault cells";
const REACH_NOT: &str = "not one of a member's three paths (a press, a key on the focused control, an action)";
const UNPOINTED: &str = "a node scrolled out of view cannot be pointed at";
const VALUE_UNSTATED: &str = "a value action writes the widget's own field, which no `NodeState` carries (its paint reads it), so the two strategies' states cannot differ: with `mark_handled` emptied the cell stayed green";
const SYNTH: &str = "synthesized by the pass or the driver and delivered to the node it concerns; no host posts it. Its walk out of a modal is judged where it is synthesized";
const SYNTH_ONE: &str = "synthesized for one node, with no ancestor walk (`dispatch_at`'s hover re-ask, `track_hover`'s leave); no host posts it: the PointerMove row is its path";
const ONLY_TRAP: &str = "judged in the trap, where it starts inside the modal; the rule is not one this input can break elsewhere (it moves no focus, carries no text, owns no key and moves no box)";
const AS_ACTIONS: &str = "an action event is judged per action, in the action rows";
const HOOKS: &str = "addressed to the program's hook (`Program::on_menu`, `Program::on_theme`, `Program::on_navigate`), not to a node: the host's pump hands it over and dispatches nothing";
const PER_ACTION_REACH: &str = "one of `REACH_ACTIONS`, judged together in the ActDefault cell: a member needs some action, not each";
const ACT_REHOVER: &str = "a re-hover follows any focus input that moved content by one path (the pump's re-hover after `reveal_owed`), whichever action it was: the ActDefault and ActFocus cells judge it";
const SCROLLS_BY_INTENT: &str = "scrolls by intent; revealing would undo it";
const NOT_ACTION: &str = "not an action: the bubble column judges an action its target declined; a press, key or character that bubbles is each container's to refuse (`ctx.target`, M57/A4), and its walk out of a modal is the trap's";
const NOT_POINTED: &str = "routed by no point (to the focus, a named node or none): the hit column judges what a point is answered with";
const SAME_HIT: &str = "routed by the hit test the PointerDown cell judges (or, under a capture, to the captured node with its own local)";
const NOT_RELEASE: &str = "not a release: the drag-off column judges where a pointer's release lands";
const DRAG_SETUP: &str = "the drag-off column's press and drag, its setup; the release is what it judges (the PointerUp cell)";
const BUBBLES_DEFAULT: &str = "bubbles by design: pass 2 runs the nearest ancestor's activation handler for a default action its target declined, as a click on a button's label activates the button (held by `bubble`'s count of such cases)";
const NOT_SCROLL: &str = "moves no scroll offset: the consumed column judges what a scroller takes by moving its offset (a wheel and a page request), where taking it with nothing to move withholds the gesture from the scroller outside";
const BUBBLES_CONTEXT: &str = "bubbles by design: a context request walks to the nearest ancestor that offers a menu (M90/T90.3, `request_context`; held by `bubble`'s count of such cases)";

/// **The event rows** — every [`EventKind`], with no wildcard arm: a
/// variant added to `Event` fails core's `Event::kind` until it has a
/// kind, and that kind fails here until it is decided (M98/T98.0).
fn ev_row(k: EventKind) -> Row {
    use EventKind as E;
    match k {
        E::PointerDown => Row {
            trap: By("trap"),
            live: Na(NOT_FOCUS),
            reveal: Na("a node scrolled out of view cannot be pointed at; a press that focuses owes no reveal (reveal-decision.md §2)"),
            rehover: Na(POINTER_REHOVERS),
            filter: Na(NO_TEXT),
            marked: By("pointer"),
            own: Na(NOT_KEY),
            layout: Na(OWN_BOX_INPUT),
            paint: Na(OWN_BOX_INPUT),
            reach: Na(REACH_FROM),
            bubble: Na(NOT_ACTION),
            drag_off: Na(DRAG_SETUP),
            hit: By("hit"),
            consumed: Na(NOT_SCROLL),
        },
        E::PointerUp => Row {
            trap: By("trap"),
            live: Na(NOT_FOCUS),
            reveal: Na(UNPOINTED),
            rehover: Na(POINTER_REHOVERS),
            filter: Na(NO_TEXT),
            marked: By("pointer"),
            own: Na(NOT_KEY),
            layout: Na(OWN_BOX_INPUT),
            paint: Na(OWN_BOX_INPUT),
            reach: Na(REACH_FROM),
            bubble: Na(NOT_ACTION),
            drag_off: By("drag_off"),
            hit: Na(SAME_HIT),
            consumed: Na(NOT_SCROLL),
        },
        E::PointerMove => Row {
            trap: By("trap"),
            live: Na(NOT_FOCUS),
            reveal: Na(UNPOINTED),
            rehover: Na(POINTER_REHOVERS),
            filter: Na(NO_TEXT),
            marked: By("pointer"),
            own: Na(NOT_KEY),
            layout: Na(OWN_BOX_INPUT),
            paint: Na(OWN_BOX_INPUT),
            reach: Na(REACH_NOT),
            bubble: Na(NOT_ACTION),
            drag_off: Na(DRAG_SETUP),
            hit: Na(SAME_HIT),
            consumed: Na(NOT_SCROLL),
        },
        E::Scroll => Row {
            trap: By("trap"),
            live: Na(NOT_FOCUS),
            reveal: Na("a wheel scrolls by intent; revealing would undo it"),
            rehover: By("rehover"),
            filter: Na(NO_TEXT),
            marked: By("rehover"),
            own: Na(NOT_KEY),
            layout: Na(OWN_BOX_INPUT),
            paint: Na(OWN_BOX_INPUT),
            reach: Na(REACH_NOT),
            bubble: Na(NOT_ACTION),
            drag_off: Na(NOT_RELEASE),
            hit: Na(SAME_HIT),
            consumed: By("consumed"),
        },
        E::Key => Row {
            trap: By("trap"),
            live: By("live"),
            reveal: By("reveal"),
            rehover: By("rehover"),
            filter: Na("a key is not a character; Enter in a single-line field submits, it inserts nothing"),
            marked: By("reveal"),
            own: By("keys"),
            layout: Na(OWN_BOX_INPUT),
            paint: Na(OWN_BOX_INPUT),
            reach: By("reach"),
            bubble: Na(NOT_ACTION),
            drag_off: Na(NOT_RELEASE),
            hit: Na(NOT_POINTED),
            consumed: Na("a key a scroller takes (PageUp, PageDown, Home, End) is the own column's: an end's key is a list's at either end by design (M97/T97.4, R-k-close-3), taken with nothing to move so the page behind does not turn"),
        },
        E::Text => Row {
            trap: By("trap"),
            live: By("live"),
            reveal: By("reveal"),
            rehover: By("rehover"),
            filter: By("filter"),
            marked: By("reveal"),
            own: Na("a character, not a navigation key: the filter column's"),
            layout: Na(OWN_BOX_INPUT),
            paint: Na(OWN_BOX_INPUT),
            reach: Na(REACH_NOT),
            bubble: Na(NOT_ACTION),
            drag_off: Na(NOT_RELEASE),
            hit: Na(NOT_POINTED),
            consumed: Na(NOT_SCROLL),
        },
        // A cancel goes to the capture and activates nothing (T44.4);
        // pressed inside the modal and cancelled there, it must change
        // nothing outside.
        E::PointerCancel => Row {
            trap: By("trap"),
            live: Na(NOT_FOCUS),
            reveal: Na(UNPOINTED),
            rehover: Na("a cancel ends the gesture where the pointer is; it moves nothing"),
            filter: Na(NO_TEXT),
            marked: Na("a cancel's own sweep (`cancel`) compares it with a release node by node; in the trap it changes nothing, so a judged cell would compare frames in which nothing happened"),
            own: Na(NOT_KEY),
            layout: Na(OWN_BOX_INPUT),
            paint: Na(OWN_BOX_INPUT),
            reach: Na(REACH_NOT),
            bubble: Na(NOT_ACTION),
            drag_off: Na("the drag-off column's control: a release off the pressed node must do what a cancel there does"),
            hit: Na(NOT_POINTED),
            consumed: Na(NOT_SCROLL),
        },
        E::PointerLeft => Row {
            // M98/T98.0: no walk to bound. It goes to `track_hover`'s leave,
            // which tells the one node the pointer was over, and is dropped
            // under a capture (`dispatch_at`), so nothing inside the modal
            // can hand it outward.
            trap: Na("it tells the one node the pointer was over (`track_hover`'s leave, no ancestor walk), and is dropped under a capture"),
            live: Na(NOT_FOCUS),
            reveal: Na(UNPOINTED),
            rehover: Na("the pointer is over nothing: there is no hover to re-track"),
            filter: Na(NO_TEXT),
            marked: Na("it clears one hover bit through `track_hover`, the path the PointerMove cell's marking judges"),
            own: Na(NOT_KEY),
            layout: Na(OWN_BOX_INPUT),
            paint: Na(OWN_BOX_INPUT),
            reach: Na(REACH_NOT),
            bubble: Na(NOT_ACTION),
            drag_off: Na(NOT_RELEASE),
            hit: Na(NOT_POINTED),
            consumed: Na(NOT_SCROLL),
        },
        E::Hover | E::Leave => Row::na(SYNTH_ONE),
        // Delivered by `tell_focus` through `pass::deliver`, which walks
        // ancestors as the Linger row's clock does.
        E::Focus => Row::na("synthesized by the pass (`tell_focus`) and delivered through `pass::deliver`, the walk the Linger cell's trap judges; no host posts it"),
        // The hover-intent clock delivers through `pass::deliver`: judged by
        // a rest inside the modal with the host's clock advanced past it.
        E::Linger => Row { trap: By("trap"), ..Row::na(SYNTH) },
        // The wheel-end clock starts `deliver` at the node that took the
        // wheel. Inside a modal that is the `Veil`, which swallows every
        // wheel and takes whatever is aimed at itself (`veil.rs`), so the
        // walk ends where it starts; the walk is the Linger cell's.
        E::ScrollEnd => Row::na("delivered to the node that took the wheel; inside a modal that is the `Veil`, which takes what is aimed at itself, so `deliver`'s walk ends where it starts (judged by the Linger cell)"),
        E::Reveal => Row::na("asked of a focus's ancestors by `reveal_owed`, which the reveal column judges for every input that owes one"),
        E::Visibility => Row::na("the host's report to a `Pop` (`hooks.rs`, `NodeSel::visibility`), run by nothing a person does; neither modal holds a `Pop`"),
        E::Touch => Row {
            trap: By("trap"),
            live: Na(NOT_FOCUS),
            reveal: Na(UNPOINTED),
            rehover: Na("promoted to the pointer's press, move and release, which re-track hover themselves"),
            filter: Na(NO_TEXT),
            marked: Na("promoted to the pointer's events (`promote_touch`), whose marking the PointerDown and PointerUp cells judge"),
            own: Na(NOT_KEY),
            layout: Na(OWN_BOX_INPUT),
            paint: Na(OWN_BOX_INPUT),
            reach: Na("promoted to a press and a release: the PointerDown and PointerUp rows'"),
            bubble: Na(NOT_ACTION),
            drag_off: Na("promoted to the pointer's press, move and release: the PointerUp cell's"),
            hit: Na("promoted to the pointer's press, move and release, which the hit test routes: the PointerDown cell's"),
            consumed: Na(NOT_SCROLL),
        },
        E::Modifiers => Row::na("modifier state: `dispatch_at` keeps it in `input.mods` and returns before any node is asked"),
        E::Action => Row::na(AS_ACTIONS),
        // A right press, Shift+F10, the Menu key, `Action::ContextMenu`,
        // a long press and a posted request all become one; judged from
        // inside the modal (R-m-critic-1).
        E::ContextRequest => Row { trap: By("trap"), ..Row::na(ONLY_TRAP) },
        E::Menu | E::Theme | E::Navigate => Row::na(HOOKS),
    }
}

/// **The action rows** — every [`ActionKind`], exhaustively.
fn act_row(k: ActionKind) -> Row {
    use ActionKind as A;
    match k {
        A::Default => Row {
            trap: By("trap"),
            live: By("live"),
            reveal: By("reveal"),
            rehover: By("rehover"),
            filter: Na(NO_TEXT),
            marked: Na("no widget takes a default action itself (none matches `Action::Default` in `on_event`); it runs an application handler, which writes application state and changes no node's state here: the 33 defaults the pointer test made changed none, so a judged cell compared frames in which nothing happened"),
            own: Na(NOT_KEY),
            layout: Na(OWN_BOX_INPUT),
            paint: Na(OWN_BOX_INPUT),
            reach: By("reach"),
            bubble: Na(BUBBLES_DEFAULT),
            drag_off: Na(NOT_RELEASE),
            hit: Na(NOT_POINTED),
            consumed: Na(NOT_SCROLL),
        },
        A::Focus => Row {
            trap: By("trap"),
            live: By("live"),
            reveal: By("reveal"),
            rehover: By("rehover"),
            filter: Na(NO_TEXT),
            marked: By("reveal"),
            own: Na(NOT_KEY),
            layout: Na(OWN_BOX_INPUT),
            paint: Na(OWN_BOX_INPUT),
            reach: Na("focus is the keyboard path's first step, judged in the Key cell"),
            bubble: Na("dispatch's own: the Action arm focuses its target, if focusable, and returns before any node is asked, so nothing walks; what it pushes is the reveal's scroller, which the reveal column judges"),
            drag_off: Na(NOT_RELEASE),
            hit: Na(NOT_POINTED),
            consumed: Na(NOT_SCROLL),
        },
        A::Increment | A::Decrement | A::SetValue | A::Expand | A::Collapse => Row {
            trap: By("trap"),
            live: By("live"),
            reveal: By("reveal"),
            rehover: Na(ACT_REHOVER),
            filter: Na(NO_TEXT),
            // A disclosure changes nodes' boxes; a value only the widget's
            // own field, which no `NodeState` carries: with `mark_handled`
            // emptied the value rows stayed green, so they cannot differ.
            marked: if matches!(k, A::Expand | A::Collapse) { By("reveal") } else { Na(VALUE_UNSTATED) },
            own: Na(NOT_KEY),
            layout: Na(OWN_BOX_INPUT),
            paint: Na(OWN_BOX_INPUT),
            reach: if matches!(k, A::SetValue) { Na(REACH_NOT) } else { Na(PER_ACTION_REACH) },
            bubble: By("bubble"),
            drag_off: Na(NOT_RELEASE),
            hit: Na(NOT_POINTED),
            consumed: Na(NOT_SCROLL),
        },
        A::ContextMenu => Row {
            trap: By("trap"),
            live: By("live"),
            reveal: Na("a context request opens a menu where it was asked, placed in the window by the overlay pass; nothing asks the page to scroll to it"),
            rehover: Na(ACT_REHOVER),
            filter: Na(NO_TEXT),
            marked: Na("it is the ContextRequest row's request (`dispatch_at`'s Action arm): its marking is the request's"),
            own: Na(NOT_KEY),
            layout: Na(OWN_BOX_INPUT),
            paint: Na(OWN_BOX_INPUT),
            reach: Na(REACH_NOT),
            bubble: Na(BUBBLES_CONTEXT),
            drag_off: Na(NOT_RELEASE),
            hit: Na(NOT_POINTED),
            consumed: Na(NOT_SCROLL),
        },
        A::ScrollPage => Row {
            trap: By("trap"),
            live: By("live"),
            reveal: Na(SCROLLS_BY_INTENT),
            rehover: Na(ACT_REHOVER),
            filter: Na(NO_TEXT),
            marked: Na("a scroller takes it as it takes PageDown (`scroll.rs`), whose marking the Key cell judges"),
            own: Na(NOT_KEY),
            layout: Na(OWN_BOX_INPUT),
            paint: Na(OWN_BOX_INPUT),
            reach: Na(REACH_NOT),
            bubble: By("bubble"),
            drag_off: Na(NOT_RELEASE),
            hit: Na(NOT_POINTED),
            consumed: By("consumed"),
        },
    }
}

/// **The host's rows** — every [`HostEntry`], exhaustively; the entries
/// themselves are [`entry_rows`]'s, over the session's (M98/T98.4).
fn host_row(h: HostEntry) -> Row {
    use HostEntry as H;
    match h {
        H::Preedit | H::Commit => Row {
            trap: By("trap"),
            live: By("live"),
            reveal: By("reveal"),
            rehover: By("rehover"),
            filter: By("filter"),
            marked: By("reveal"),
            own: Na(NOT_KEY),
            layout: Na(OWN_BOX_INPUT),
            paint: Na(OWN_BOX_INPUT),
            reach: Na(REACH_NOT),
            bubble: Na(NOT_ACTION),
            drag_off: Na(NOT_RELEASE),
            hit: Na(NOT_POINTED),
            consumed: Na(NOT_SCROLL),
        },
        H::Paste => Row {
            trap: By("trap"),
            live: By("live"),
            reveal: By("reveal"),
            rehover: By("rehover"),
            filter: By("filter"),
            marked: By("reveal"),
            own: Na(NOT_KEY),
            layout: Na(OWN_BOX_INPUT),
            paint: Na(OWN_BOX_INPUT),
            reach: Na(REACH_NOT),
            bubble: Na(NOT_ACTION),
            drag_off: Na(NOT_RELEASE),
            hit: Na(NOT_POINTED),
            consumed: Na(NOT_SCROLL),
        },
        H::Caret | H::Copy => Row { live: By("live"), ..Row::na(QUERY) },
        H::Resize => Row {
            trap: Na(NOT_INPUT),
            live: Na(NOT_INPUT),
            reveal: Na("no input to a focus"),
            rehover: By("rehover"),
            filter: Na(NO_TEXT),
            marked: By("rehover"),
            own: Na(NOT_INPUT),
            layout: By("layout"),
            paint: By("paint"),
            reach: Na(NOT_INPUT),
            bubble: Na(NOT_ACTION),
            drag_off: Na(NOT_RELEASE),
            hit: Na(NOT_POINTED),
            consumed: Na(NOT_SCROLL),
        },
        H::Scale | H::Insets | H::Density => Row {
            trap: Na(NOT_INPUT),
            live: Na(NOT_INPUT),
            reveal: Na("no input to a focus"),
            rehover: By("rehover"),
            filter: Na(NO_TEXT),
            marked: By("rehover"),
            own: Na(NOT_INPUT),
            layout: Na(OWN_BOX_RESIZE),
            paint: Na(OWN_BOX_RESIZE),
            reach: Na(NOT_INPUT),
            bubble: Na(NOT_ACTION),
            drag_off: Na(NOT_RELEASE),
            hit: Na(NOT_POINTED),
            consumed: Na(NOT_SCROLL),
        },
    }
}

fn row(v: V) -> Row {
    match v {
        V::Ev(k) => ev_row(k),
        V::Act(k) => act_row(k),
        V::Host(h) => host_row(h),
    }
}

/// **The trap's keys** — every [`KeyKind`], exhaustively: each is pressed
/// from the modal's button (with the modifiers it needs), or not, with
/// the reason (M98/T98.0; the hand list missed `Menu` and `Escape`).
fn trap_keys(k: KeyKind) -> Result<&'static [(Key, Mods)], &'static str> {
    use KeyKind as K;
    Ok(match k {
        K::Enter => &[(Key::Enter, Mods::NONE)],
        K::Space => &[(Key::Space, Mods::NONE)],
        K::Escape => return Err("closes the topmost overlay, here the modal itself or its tip, and hands focus back to where it opened over (M44/T44.9): leaving the modal is the key's meaning; which overlay that is, a toast passed over (M104/T104.2), is held by overlay_passive_tip.rs's escape cases"),
        K::Tab => &[(Key::Tab, Mods::NONE), (Key::Tab, Mods::SHIFT)],
        K::Backspace => &[(Key::Backspace, Mods::NONE)],
        K::Delete => &[(Key::Delete, Mods::NONE)],
        K::Left => &[(Key::Left, Mods::NONE)],
        K::Right => &[(Key::Right, Mods::NONE)],
        K::Up => &[(Key::Up, Mods::NONE)],
        K::Down => &[(Key::Down, Mods::NONE)],
        K::Home => &[(Key::Home, Mods::NONE)],
        K::End => &[(Key::End, Mods::NONE)],
        K::PageUp => &[(Key::PageUp, Mods::NONE)],
        K::PageDown => &[(Key::PageDown, Mods::NONE)],
        K::Insert => &[(Key::Insert, Mods::NONE)],
        K::Char => &[(Key::Char('a'), Mods::NONE)],
        // Shift+F10 asks for a context menu (M90/T90.3).
        K::F => &[(Key::F(1), Mods::NONE), (Key::F(10), Mods::SHIFT)],
        K::Menu => &[(Key::Menu, Mods::NONE)],
    })
}

/// An action of each kind, aimed somewhere.
fn action_of(k: ActionKind) -> Action {
    use ActionKind as A;
    match k {
        A::Default => Action::Default,
        A::Increment => Action::Increment,
        A::Decrement => Action::Decrement,
        A::SetValue => Action::SetValue(0.5),
        A::Expand => Action::Expand,
        A::Collapse => Action::Collapse,
        A::Focus => Action::Focus,
        A::ContextMenu => Action::ContextMenu,
        A::ScrollPage => Action::ScrollPage { dx: 0, dy: 1 },
    }
}

/// **Cells red on an open finding**: the cell, the finding, and a text
/// every one of its failures carries (a kind and an author id), so one
/// cell can hold more than one open member and each is judged on its
/// own. Each must still be red; its fix removes the line. A failure in a
/// known cell that no line's text matches fails as any other.
const KNOWN: &[(Rl, V, &str, &str)] = &[
];

fn cell(r: Rl, v: V) -> C {
    row(v).get(r)
}

#[test]
fn every_cell_is_decided() {
    let rows = rows();
    // The rows are core's kinds and the host's entries, nothing else: a
    // printed count a reader can hold against `event.rs`.
    let host = host_rows();
    println!(
        "rows {} = {} event kinds + {} action kinds + {} host rows; trap keys: {} key kinds",
        rows.len(),
        EventKind::ALL.len(),
        ActionKind::ALL.len(),
        host.len(),
        KeyKind::ALL.len()
    );
    assert_eq!(rows.len(), EventKind::ALL.len() + ActionKind::ALL.len() + host.len(), "setup: a row is missing");
    // The session's entries (M98/T98.4): each drives rows or says why not,
    // and no host row is driven twice.
    let mut drives = 0;
    for &e in SessionEntry::ALL {
        match entry_rows(e) {
            Ok(hs) => {
                drives += 1;
                println!("  session entry {e:?}: rows {hs:?}");
            }
            Err(why) => println!("  session entry {e:?}: no row: {why}"),
        }
    }
    for &(h, why) in HOST_ONLY {
        println!("  host row {h:?}: no session entry: {why}");
    }
    let mut seen = host.clone();
    seen.sort();
    seen.dedup();
    assert_eq!(seen.len(), host.len(), "a host row is driven twice: {host:?}");
    println!("session entries {}: {drives} drive host rows; host rows {}", SessionEntry::ALL.len(), host.len());
    for &(r, v, id, _) in KNOWN {
        assert!(matches!(cell(r, v), By(_)), "{id}: known member {r:?} x {v:?} is in a cell that is not judged");
    }
    let mut judged = 0;
    for &v in &rows {
        for r in RULES {
            match cell(r, v) {
                By(_) => judged += 1,
                Na(why) => println!("  {r:?} x {v:?}: does not apply: {why}"),
            }
        }
    }
    for &k in KeyKind::ALL {
        if let Err(why) = trap_keys(k) {
            println!("  trap key {k:?}: not pressed: {why}");
        }
    }
    let n = rows.len() * RULES.len();
    println!("cells {n} = {} rules x {} rows; judged {judged}, not applying {}", RULES.len(), rows.len(), n - judged);
}

// ---- results ----------------------------------------------------------------

#[derive(Default)]
struct Out {
    /// (rule, variant) -> (cases, failures).
    cells: BTreeMap<(Rl, V), (usize, Vec<String>)>,
}

impl Out {
    fn case(&mut self, r: Rl, v: V, fail: Option<String>) {
        let e = self.cells.entry((r, v)).or_default();
        e.0 += 1;
        if let Some(f) = fail {
            e.1.push(f);
        }
    }

    /// Judge every cell owned by `test`: printed, then asserted.
    fn finish(self, test: &str) {
        let mut bad = Vec::new();
        for v in rows() {
            for r in RULES {
            let c = cell(r, v);
            if !matches!(c, By(t) if t == test) {
                continue;
            }
            let (cases, fails) = self.cells.get(&(r, v)).map(|e| (e.0, e.1.clone())).unwrap_or_default();
            let known: Vec<(&str, &str)> = KNOWN.iter().filter(|k| k.0 == r && k.1 == v).map(|k| (k.2, k.3)).collect();
            println!(
                "  {r:?} x {v:?}: cases {cases}, failures {} (bound {}){}",
                fails.len(),
                if known.is_empty() { "0" } else { "> 0 for each known member, 0 for the rest" },
                if known.is_empty() { String::new() } else { format!(" known {known:?}") }
            );
            for f in fails.iter().take(6) {
                println!("      {f}");
            }
            if fails.len() > 6 {
                println!("      ... {} more", fails.len() - 6);
            }
            if cases == 0 {
                bad.push(format!("{r:?} x {v:?}: setup: no case judged"));
            }
            for (k, text) in &known {
                let n = fails.iter().filter(|f| f.contains(text)).count();
                println!("      known {k} ({text:?}): {n} failures");
                if n == 0 {
                    bad.push(format!("{r:?} x {v:?}: known member {k} ({text:?}) is green now: remove it from KNOWN"));
                }
            }
            let rest: Vec<&String> = fails.iter().filter(|f| !known.iter().any(|(_, t)| f.contains(t))).collect();
            if !rest.is_empty() {
                bad.push(format!("{r:?} x {v:?}: {} failures, first: {}", rest.len(), rest[0]));
            }
            }
        }
        // The two strategies must agree on every input of every test, not
        // only on the cells this one owns.
        for ((r, v), (_, fails)) in &self.cells {
            if !matches!(cell(*r, *v), By(t) if t == test) && !fails.is_empty() {
                bad.push(format!("{r:?} x {v:?} (recorded here, judged by another test): {}", fails[0]));
            }
        }
        assert!(bad.is_empty(), "{test}: {bad:#?}");
    }
}

// ---- one host, and the pair -------------------------------------------------

struct Side<I: Invalidation> {
    h: Host<MatApp, Incremental, I>,
    m: FontMetrics,
}

impl<I: Invalidation> Side<I> {
    fn new(sheet: &'static [Rule]) -> Self {
        let font = FontStack::from_bytes(pinned::bytes(), None).expect("the pinned face parses");
        let mut s = Side { h: Host::new(app(), W, H), m: FontMetrics::new(font) };
        s.h.set_stylesheet(sheet);
        s.pump();
        s.pump();
        s
    }

    fn pump(&mut self) -> bool {
        self.h.pump_with(&mut self.m)
    }

    /// Post `e` and pump; whether it was handled. A second pump pays what
    /// the first owed (a re-hover, an overlay settle).
    fn ev(&mut self, e: Event) -> bool {
        self.h.post(e);
        let t = self.pump();
        self.pump();
        t
    }

    fn key(&mut self, k: Key) -> bool {
        self.h.post(Event::Key { key: k, down: true });
        let t = self.pump();
        self.h.post(Event::Key { key: k, down: false });
        self.pump();
        self.pump();
        t
    }

    fn focus(&mut self, i: usize) {
        self.h.input.focus = Some(i as u32);
        self.h.input.focus_visible = true;
        self.h.invalidate_all();
        self.pump();
    }

    fn scroll(&self) -> f32 {
        self.h.app.ui.ctx.content.page.scroll
    }

    fn scroll_to(&mut self, y: f32) {
        self.h.app.ui.ctx.content.page.scroll = y;
        self.h.invalidate_all();
        self.pump();
        self.pump();
    }

    /// The page's box.
    fn view(&self) -> Rect {
        let v = self.h.states[idx("page")];
        [v.pos.x, v.pos.y, v.pos.x + v.size.w, v.pos.y + v.size.h]
    }

    /// What a reveal of `i` shows: its own `reveal_rect`, or its box.
    fn shown(&self, i: usize) -> Rect {
        let s = self.h.states[i];
        self.h.app.ui.node(i).reveal_rect(&self.h.states, i).unwrap_or([s.pos.x, s.pos.y, s.pos.x + s.size.w, s.pos.y + s.size.h])
    }

    /// Whether `i`'s rect is inside the page's view, judged at no more
    /// than `tall`: a node the
    /// input itself made taller (a `Collapsible` that Space expanded) was
    /// revealed at the size it had when it took the input, which is all
    /// the request could know (`docs/reveal-decision.md` §1, "the rect is
    /// from the last layout"), so its top and that extent must show.
    fn in_view_as(&self, i: usize, tall: f32) -> bool {
        let (mut r, v) = (self.shown(i), self.view());
        r[3] = r[3].min(r[1] + tall);
        r[1] >= v[1] - 0.5 && r[3] <= v[3] + 0.5 || (r[3] - r[1] > v[3] - v[1] && r[1] < v[3] && r[3] > v[1])
    }

    fn out_of_view(&self, i: usize) -> bool {
        let (r, v) = (self.shown(i), self.view());
        r[3] <= v[1] || r[1] >= v[3]
    }

    /// The focused field's value: Ctrl+A, then what a copy reads.
    fn value(&mut self) -> Option<String> {
        self.h.post(Event::Modifiers(Mods::CTRL));
        self.h.post(Event::Key { key: Key::Char('a'), down: true });
        self.h.post(Event::Key { key: Key::Char('a'), down: false });
        self.h.post(Event::Modifiers(Mods::NONE));
        self.pump();
        self.h.copy().map(str::to_string)
    }

    fn rehovered(&self) -> Option<String> {
        let at = self.h.input.pointer?;
        let hit = self.h.hit_at(at.x, at.y).map(|h| h.node);
        let hov = self.h.input.hovered;
        (hit != hov).then(|| format!("hovered {hov:?}, under the pointer {hit:?} at ({:.0}, {:.0})", at.x, at.y))
    }
}

struct Pair {
    b: Side<Boundaries<256>>,
    e: Side<Everything>,
}

/// Run `$body` on each side, with `$s` bound to it; the two answers.
macro_rules! each {
    ($p:expr, $s:ident => $body:expr) => {{
        let rb = {
            let $s = &mut $p.b;
            $body
        };
        let re = {
            let $s = &mut $p.e;
            $body
        };
        (rb, re)
    }};
}

impl Pair {
    fn new(extra: Vec<Rule>) -> Pair {
        let s = sheet(extra);
        Pair { b: Side::new(s), e: Side::new(s) }
    }

    /// The consumer-marked cell for `v`: the two strategies' states agree.
    /// Recorded by every test; judged by the one [`rows`] names.
    fn marked(&self, out: &mut Out, v: V, what: &str) {
        let n = T.len().min(self.b.h.states.len()).min(self.e.h.states.len());
        let diff = (0..n).find(|&i| format!("{:?}", self.b.h.states[i]) != format!("{:?}", self.e.h.states[i]));
        out.case(
            Rl::Marked,
            v,
            diff.map(|i| {
                format!(
                    "{what}: node {i} ({} #{}) differs: boundaries {:?} / everything {:?}",
                    self.b.h.app.ui.node(i).kind_name(),
                    T[i].wid,
                    self.b.h.states[i],
                    self.e.h.states[i]
                )
            }),
        );
    }
}

/// The catalogue's nodes, and its focusable ones as laid out.
fn catalogue_span() -> core::ops::Range<usize> {
    subtree_range(T, T[idx("Label")].parent as usize)
}

fn candidates<I: Invalidation>(s: &Side<I>) -> Vec<usize> {
    catalogue_span()
        .filter(|&i| {
            let st = s.h.states[i];
            T[i].is_focusable() && s.h.styles[i].visible && st.size.w > 0.0 && st.size.h > 0.0
        })
        .collect()
}

fn name<I: Invalidation>(s: &Side<I>, i: usize) -> String {
    format!("{} #{}", s.h.app.ui.node(i).kind_name(), T[i].wid)
}

/// The nearest node at or above `i` that carries an author id, for a
/// stylesheet rule that reaches `i`.
fn styled_by(i: usize) -> Option<&'static str> {
    let mut k = i;
    loop {
        if !T[k].wid.is_empty() {
            return Some(T[k].wid);
        }
        if T[k].parent == fulgurite::desc::NO_PARENT {
            return None;
        }
        k = T[k].parent as usize;
    }
}

// ---- trap -------------------------------------------------------------------

/// The two modals: over the page (covering the window, inside the
/// catch-all [`Catch`]), and in the page's flow (inside its scroller).
/// Each with its one button, its words and its menu; both inside the
/// page's [`ContextMenu`], and each beside a singly focusable sibling the
/// trap's sheet shows (M98/T98.0).
///
/// **Not judged: a modal with nothing focusable in it.** The focus it
/// opened over stays where it was, behind it, and keys reach that control:
/// `pass.rs`'s Tab rule says so ("a modal with nothing focusable keeps
/// focus where it is", M44/T44.9), a decision and not a missed path, so it
/// is not filed against this column (`docs/plan-review-fixes-a24949d4.md`
/// §7).
#[derive(Clone, Copy, Debug, PartialEq)]
enum Which {
    Over,
    Inner,
}

impl Which {
    /// The modal's own node: the root of its span.
    fn modal(self) -> usize {
        match self {
            // `#over` is the catch-all; the modal is its one child.
            Which::Over => idx("over") + 1,
            Which::Inner => idx("inner"),
        }
    }

    fn pick(self, over: &str, inner: &str) -> usize {
        idx(match self {
            Which::Over => over,
            Which::Inner => inner,
        })
    }

    fn ok(self) -> usize {
        self.pick("ok", "ok2")
    }

    fn note(self) -> usize {
        self.pick("note", "note2")
    }

    fn menu(self) -> usize {
        self.pick("menu", "menu2")
    }

    /// Where a case starts in `mode`: the modal's button, or the toast's ×,
    /// which an opening toast takes focus to (as a snackbar's button does).
    fn start(self, mode: Mode) -> usize {
        match mode {
            Mode::Toast => subtree_range(T, self.top(mode)).find(|&i| T[i].is_focusable()).expect("the toast's × is focusable"),
            _ => self.ok(),
        }
    }

    /// The node the trap's top overlay is in `mode`: the modal itself, or
    /// the popup the mode opens over it.
    fn top(self, mode: Mode) -> usize {
        match mode {
            Mode::Plain => self.modal(),
            Mode::Tip => self.pick("tip", "tip2"),
            Mode::Menu => self.menu(),
            Mode::Anchored | Mode::Cleared => self.pick("anchored", "anchored2"),
            Mode::Toast => self.pick("toast", "toast2"),
        }
    }
}

/// What else is open over the modal in a pass of the trap.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Mode {
    /// The modal alone.
    Plain,
    /// Its passive tip open over it (M97/T97.11): a rule that reads the
    /// topmost overlay rather than [`pass::top_active`]'s topmost
    /// non-passive one sees the tip.
    Tip,
    /// A non-passive menu open inside it (M98/T98.0): `top_active` answers
    /// the menu, so a rule that asks it alone, and not for the topmost
    /// modal, is off (the plan's B3); and a press elsewhere in the modal
    /// must close the menu (R-m-core-frame-2).
    Menu,
    /// A non-passive popup anchored to the window open inside it
    /// (M100/T100.0, R-o-core-frame-1): it is the topmost non-passive
    /// overlay, not modal, and a press outside it does not close it, so
    /// `overlaid` takes no key for it and Tab reached `dispatch_at`'s
    /// whole-table walk.
    Anchored,
    /// A closable toast in such a popup: the same class, its second member.
    Toast,
    /// `Anchored`, with focus cleared inside the modal (a control disabled
    /// after it took focus answers `None` from the next dispatch): a walk
    /// from no focus.
    Cleared,
}

impl Mode {
    /// The classes `overlaid` distinguishes, each with its members.
    const ALL: [Mode; 6] = [Mode::Plain, Mode::Tip, Mode::Menu, Mode::Anchored, Mode::Toast, Mode::Cleared];

    /// Whether the pointer half of the trap runs: the pointer's rules do
    /// not read focus or the class of a popup that does not cover the
    /// point, so the three earlier passes hold them, and the later ones
    /// cross the keys and actions (the plan's column).
    fn pointer(self) -> bool {
        matches!(self, Mode::Plain | Mode::Tip | Mode::Menu)
    }
}

/// What lies outside the open modal's span: every state, focus, the
/// handlers that ran, what the catch-all took, and the page's menu.
fn outside<I: Invalidation>(s: &Side<I>, w: Which) -> Vec<String> {
    let span = subtree_range(T, w.modal());
    let mut v: Vec<String> =
        (0..T.len()).filter(|i| !span.contains(i)).map(|i| format!("{i} {:?}", s.h.states[i])).collect();
    v.push(format!("focus outside {:?}", s.h.input.focus.filter(|f| !span.contains(&(*f as usize)))));
    v.push(format!("handlers ran {}", RAN.with(|r| r.get())));
    v.push(format!("the catch-all took {}", CAUGHT.with(|r| r.get())));
    v.push(format!("the page's context menu open {}", s.h.app.ui.ctx.is_open()));
    v
}

/// The first lines that differ, up to three, so a failure names each
/// thing it moved (a focus and a handler, say).
fn changed(before: &[String], after: &[String]) -> Option<String> {
    let d: Vec<String> = before.iter().zip(after).filter(|(a, b)| a != b).take(3).map(|(a, b)| format!("{a}  ->  {b}")).collect();
    (!d.is_empty()).then(|| d.join("; "))
}

/// Open `w` (again, if a case dismissed it) and put focus on its button,
/// with what `mode` opens over it (a press outside a passive or menu
/// overlay dismisses it, so it is opened again each case); the page's
/// context menu closed.
fn open_trap<I: Invalidation>(s: &mut Side<I>, w: Which, mode: Mode) {
    s.h.app.ui.ctx.close();
    match w {
        Which::Over => {
            let v = &mut s.h.app.ui.ctx.content.over.0;
            v.take_dismissed();
            v.open();
            v.panel.tip.open = mode == Mode::Tip;
            v.panel.menu.open = mode == Mode::Menu;
            v.panel.anchored.open = matches!(mode, Mode::Anchored | Mode::Cleared);
            v.panel.toast.open = mode == Mode::Toast;
            // A case's Enter on the × hid it: shown again, as it is opened.
            v.panel.toast.content.show(None);
        }
        Which::Inner => {
            let v = &mut s.h.app.ui.ctx.content.page.content.inner;
            v.take_dismissed();
            v.open();
            v.panel.tip2.open = mode == Mode::Tip;
            v.panel.menu2.open = mode == Mode::Menu;
            v.panel.anchored2.open = matches!(mode, Mode::Anchored | Mode::Cleared);
            v.panel.toast2.open = mode == Mode::Toast;
            v.panel.toast2.content.show(None);
        }
    }
    s.h.invalidate_all();
    s.pump();
    s.pump();
    start_focus(s, w, mode);
    // `focus` sets the field; an input publishes it into the states, so
    // the snapshot a case starts from is not a stale ring a case before
    // it left.
    s.ev(Event::Modifiers(Mods::NONE));
}

/// Put focus where a case starts: the modal's button, or none in the
/// cleared row (as a dispatch leaves it after the focused control was
/// disabled).
fn start_focus<I: Invalidation>(s: &mut Side<I>, w: Which, mode: Mode) {
    s.focus(w.start(mode));
    if mode == Mode::Cleared {
        s.h.input.focus = None;
        s.h.invalidate_all();
        s.pump();
    }
}

/// Whether the modal's menu is open on this side.
fn menu_open<I: Invalidation>(s: &Side<I>, w: Which) -> bool {
    match w {
        Which::Over => s.h.app.ui.ctx.content.over.0.panel.menu.open,
        Which::Inner => s.h.app.ui.ctx.content.page.content.inner.panel.menu2.open,
    }
}

/// A key with `mods` held around it.
fn key_with<I: Invalidation>(s: &mut Side<I>, k: Key, mods: Mods) -> bool {
    if mods != Mods::NONE {
        s.h.post(Event::Modifiers(mods));
    }
    let t = s.key(k);
    if mods != Mods::NONE {
        s.h.post(Event::Modifiers(Mods::NONE));
        s.pump();
    }
    t
}

/// The primary touch at `(x, y)`, lifted at once (a tap) or held past the
/// long press (`LongPress`'s 500 ms) on the host's clock first.
fn touch<I: Invalidation>(s: &mut Side<I>, x: f32, y: f32, hold: bool) {
    use fulgurite::event::TouchPhase;
    s.h.post(Event::Touch { id: 1, x, y, phase: TouchPhase::Begin });
    s.pump();
    if hold {
        s.h.tick(250.0);
        s.pump();
        s.h.tick(251.0);
        s.pump();
    }
    s.h.post(Event::Touch { id: 1, x, y, phase: TouchPhase::End });
    s.pump();
    s.pump();
}

fn trap_with(out: &mut Out, w: Which, mode: Mode) {
    let mut p = Pair::new(trap_rules());
    let cands = candidates(&p.b);
    each!(p, s => open_trap(s, w, mode));
    let ok = w.ok() as u32;
    let (fb, fe) = (p.b.h.input.focus, p.e.h.input.focus);
    let modal = p.b.h.states[w.modal()];
    let lone = p.b.h.states[idx(if w == Which::Over { "lone" } else { "lone2" })];
    println!(
        "trap ({w:?}, {mode:?}): {} catalogue candidates; open overlays {}; modal box {:?} {:?}; lone sibling {:?} {:?}; focus {fb:?}/{fe:?} (its button {ok})",
        cands.len(),
        p.b.h.open_overlays(),
        modal.pos,
        modal.size,
        lone.pos,
        lone.size
    );
    assert!(cands.len() >= 30, "setup: only {} focusable catalogue nodes", cands.len());
    assert!(p.b.h.open_overlays() > 0 && p.e.h.open_overlays() > 0, "setup: the modal is not open");
    let want = 1 + (mode != Mode::Plain) as usize;
    assert_eq!((p.b.h.open_overlays(), p.e.h.open_overlays()), (want, want), "setup: {mode:?}: the overlays open are not the modal and what the mode opens");
    let want_focus = (mode != Mode::Cleared).then_some(w.start(mode) as u32);
    assert_eq!((fb, fe), (want_focus, want_focus), "setup: {mode:?}: focus did not settle where the case starts");
    // The class of the top overlay, read from its node as `overlaid`
    // reads it (M100/T100.0): printed with the member that stands for it.
    {
        let n = p.b.h.app.ui.node(w.top(mode));
        let class = (n.is_modal(), n.dismissal_consumes_press() && n.dismissed_by_outside_press(), !fulgurite::pass::overlay_takes_focus(n));
        println!("trap ({w:?}, {mode:?}): top overlay {} node {} class (modal, consumes, passive) {class:?}", n.kind_name(), w.top(mode));
        if matches!(mode, Mode::Anchored | Mode::Toast | Mode::Cleared) {
            assert_eq!(class, (false, false, false), "setup: {mode:?}'s popup is not the class `overlaid` leaves to dispatch_at");
        }
    }
    assert!(lone.size.w > 0.0 && lone.size.h > 0.0, "setup: the modal's lone sibling is not laid out");
    if mode == Mode::Menu {
        assert!(menu_open(&p.b, w) && menu_open(&p.e, w), "setup: the modal's menu is not open");
        // The popup holds no room in the flow; its content is what shows.
        let m = p.b.h.states[w.menu() + 1];
        assert!(m.size.w > 0.0 && m.size.h > 0.0, "setup: the modal's menu is open and not laid out: {m:?}");
    }
    {
        let (a, b) = (outside(&p.b, w), outside(&p.b, w));
        assert_eq!(changed(&a, &b), None, "setup: two snapshots of an idle host differ");
    }

    // One input, judged on both sides and for marking.
    let judge = |p: &mut Pair, out: &mut Out, v: V, what: &str, act: &mut dyn FnMut(&mut Pair)| {
        let what = format!("{what} ({w:?} modal, {mode:?})");
        let (bb, be) = (outside(&p.b, w), outside(&p.e, w));
        act(p);
        for (side, before, after) in [("boundaries", bb, outside(&p.b, w)), ("everything", be, outside(&p.e, w))] {
            out.case(Rl::Trap, v, changed(&before, &after).map(|c| format!("{side}: {what}: {c}")));
        }
        p.marked(out, v, &what);
        // Put the trap back as it was: open, focus on its button.
        each!(p, s => open_trap(s, w, mode));
    };

    // Pointer at every candidate's centre that the modal's box covers:
    // a press outside its box is not the modal's (veil.rs, "a press
    // outside the veil"), and a modal's box is the window by default.
    let covers = |p: &Pair, x: f32, y: f32| {
        let m = p.b.h.states[w.modal()];
        x >= m.pos.x && x < m.pos.x + m.size.w && y >= m.pos.y && y < m.pos.y + m.size.h && y < H as f32 && x < W as f32
    };
    let centre = |p: &Pair, i: usize| {
        let st = p.b.h.states[i];
        (st.pos.x + st.size.w / 2.0, st.pos.y + st.size.h / 2.0)
    };
    // The points: every covered candidate (on the scrim), and the modal's
    // button and words (on its panel), each named by where it is.
    let mut points: Vec<(String, (f32, f32), bool)> = Vec::new();
    for &c in &cands {
        let (x, y) = centre(&p, c);
        if covers(&p, x, y) {
            points.push((format!("{} (behind)", name(&p.b, c)), (x, y), false));
        }
    }
    let behind = points.len();
    for (what, i) in [("the modal's button", w.ok()), ("the modal's words", w.note())] {
        let (x, y) = centre(&p, i);
        assert!(covers(&p, x, y), "setup: {what} is outside the modal's box");
        points.push((format!("{what} (inside)"), (x, y), true));
    }
    println!("trap ({w:?}, {mode:?}): {behind} candidate centres behind the modal, 2 points on its panel");
    for (k, (who, (x, y), inside)) in points.clone().into_iter().enumerate().filter(|_| mode.pointer()) {
        judge(&mut p, out, V::Move, &format!("move over {who}"), &mut |p| {
            each!(p, s => s.ev(Event::PointerMove { x, y }));
        });
        judge(&mut p, out, V::Down, &format!("press on {who}"), &mut |p| {
            each!(p, s => s.ev(Event::down(x, y)));
        });
        judge(&mut p, out, V::Up, &format!("press and release on {who}"), &mut |p| {
            each!(p, s => {
                s.ev(Event::down(x, y));
                s.ev(Event::up(x, y))
            });
        });
        judge(&mut p, out, V::Wheel, &format!("wheel over {who}"), &mut |p| {
            each!(p, s => s.ev(Event::Scroll { x, y, dx: Default::default(), dy: -120.0 }));
        });
        // The kinds a host sends less often, at the panel's points and the
        // first three behind (each is one rule, not one per node).
        if !(inside || k < 3) {
            continue;
        }
        judge(&mut p, out, V::Ev(EventKind::PointerCancel), &format!("press and cancel on {who}"), &mut |p| {
            each!(p, s => {
                s.ev(Event::down(x, y));
                s.ev(Event::PointerCancel { x, y })
            });
        });
        judge(&mut p, out, V::Ev(EventKind::ContextRequest), &format!("right press on {who}"), &mut |p| {
            each!(p, s => {
                s.ev(Event::PointerDown { x, y, button: fulgurite::event::PointerButton::Right, clicks: 1 });
                s.ev(Event::PointerUp { x, y, button: fulgurite::event::PointerButton::Right })
            });
        });
        judge(&mut p, out, V::Ev(EventKind::ContextRequest), &format!("a context request posted at {who}"), &mut |p| {
            each!(p, s => s.ev(Event::ContextRequest { x, y }));
        });
        judge(&mut p, out, V::Ev(EventKind::Touch), &format!("a tap on {who}"), &mut |p| {
            each!(p, s => touch(s, x, y, false));
        });
        judge(&mut p, out, V::Ev(EventKind::Touch), &format!("a long press on {who}"), &mut |p| {
            each!(p, s => touch(s, x, y, true));
        });
        judge(&mut p, out, V::Ev(EventKind::Linger), &format!("the pointer resting on {who}"), &mut |p| {
            each!(p, s => {
                s.ev(Event::PointerMove { x, y });
                s.h.tick(fulgurite::event::LINGER_MS + 1.0);
                s.pump();
                s.pump()
            });
        });
    }

    // **A press elsewhere in the modal closes its menu** (M98/T98.0,
    // R-m-core-frame-2): the press on the modal's button is consumed by the
    // dismissal, as it is outside a modal, and the button does not run.
    if mode == Mode::Menu {
        let (x, y) = centre(&p, w.ok());
        let ran = OK_RAN.with(|r| r.get());
        each!(p, s => {
            s.ev(Event::down(x, y));
            s.ev(Event::up(x, y))
        });
        let ran = OK_RAN.with(|r| r.get()) - ran;
        for (side, open) in [("boundaries", menu_open(&p.b, w)), ("everything", menu_open(&p.e, w))] {
            let what = format!("{side}: a press elsewhere in the modal ({w:?} modal, {mode:?})");
            out.case(Rl::Trap, V::Down, open.then(|| format!("{what}: left its menu open")));
        }
        out.case(Rl::Trap, V::Up, (ran > 0).then(|| format!("a press elsewhere in the modal ({w:?} modal, {mode:?}): went through to the button under it ({ran} runs on two sides)")));
        each!(p, s => open_trap(s, w, mode));
    }

    // Keys and text from the modal's focused button, at the page's top and
    // scrolled, so a key bubbling to the page has somewhere to go both ways.
    // Every key kind (core's `KeyKind::ALL`), or its reason not to be.
    for start in [0.0, 100.0] {
        each!(p, s => {
            s.scroll_to(start);
            start_focus(s, w, mode);
        });
        for &kind in KeyKind::ALL {
            let Ok(keys) = trap_keys(kind) else { continue };
            for &(k, mods) in keys {
                judge(&mut p, out, V::Key, &format!("key {k:?} (mods {:?}) from the modal's button, page at {start}", mods.0), &mut |p| {
                    each!(p, s => key_with(s, k, mods));
                });
                each!(p, s => if s.scroll() != start {
                    s.scroll_to(start);
                });
            }
        }
        // An arrow and Enter in one pump: what the arrow did is what the
        // Enter acts on, before any settle (R-m-core-frame-1).
        judge(&mut p, out, V::Key, &format!("key Right then Enter in one pump from the modal's button, page at {start}"), &mut |p| {
            each!(p, s => {
                for (k, down) in [(Key::Right, true), (Key::Right, false), (Key::Enter, true), (Key::Enter, false)] {
                    s.h.post(Event::Key { key: k, down });
                }
                s.pump();
                s.pump()
            });
        });
        judge(&mut p, out, V::Text, &format!("'a' typed at the modal's button, page at {start}"), &mut |p| {
            each!(p, s => s.ev(Event::Text { ch: 'a' }));
        });
        judge(&mut p, out, V::Preedit, &format!("a preedit at the modal's button, page at {start}"), &mut |p| {
            each!(p, s => {
                s.h.compose(Composition::Preedit("pre", None));
                s.pump()
            });
        });
        judge(&mut p, out, V::Commit, &format!("a commit at the modal's button, page at {start}"), &mut |p| {
            each!(p, s => {
                s.h.compose(Composition::Commit("c"));
                s.pump()
            });
        });
        judge(&mut p, out, V::Paste, &format!("a paste at the modal's button, page at {start}"), &mut |p| {
            each!(p, s => s.h.paste_taken_with("pasted\nline", &mut s.m));
        });
    }
    each!(p, s => s.scroll_to(0.0));

    // Every action kind (core's `ActionKind::ALL`): aimed at candidates
    // behind the modal (every one for `Default` and `Focus`, the first six
    // for the rest: the trap is one span check, not one per node), and at
    // every node of the modal's span that is on screen, from which a
    // declined action bubbles.
    let span = subtree_range(T, w.modal());
    let inside: Vec<usize> = span.clone().filter(|&i| p.b.h.states[i].size.w > 0.0 && p.b.h.states[i].size.h > 0.0).collect();
    println!("trap ({w:?}, {mode:?}): actions at {} candidates behind, at {} nodes of the modal's span: {inside:?}", cands.len(), inside.len());
    for &kind in ActionKind::ALL {
        let a = action_of(kind);
        let all = matches!(kind, ActionKind::Default | ActionKind::Focus);
        for &c in cands.iter().take(if all { cands.len() } else { 6 }) {
            let who = name(&p.b, c);
            judge(&mut p, out, V::Act(kind), &format!("{a:?} action on {who} (behind)"), &mut |p| {
                each!(p, s => {
                    s.h.action(c as u32, a);
                    s.pump();
                    s.pump()
                });
            });
        }
        for &n in &inside {
            let who = format!("{} node {n}", p.b.h.app.ui.node(n).kind_name());
            judge(&mut p, out, V::Act(kind), &format!("{a:?} action on {who} (inside)"), &mut |p| {
                each!(p, s => {
                    s.h.action(n as u32, a);
                    s.pump();
                    s.pump()
                });
            });
        }
    }
}

#[test]
fn trap() {
    let mut out = Out::default();
    for mode in Mode::ALL {
        trap_with(&mut out, Which::Over, mode);
        trap_with(&mut out, Which::Inner, mode);
    }
    out.finish("trap");
}

// ---- pointer, for marking ----------------------------------------------------

/// **The consumer-marked column for the pointer**: a move over, a press on
/// and a release on every catalogue control in the window, with nothing
/// open, so each one hovers, presses and activates what it is over.
#[test]
fn pointer() {
    let mut out = Out::default();
    let mut p = Pair::new(vec![]);
    let cands = candidates(&p.b);
    let mut over = 0;
    for &c in &cands {
        let st = p.b.h.states[c];
        let (x, y) = (st.pos.x + st.size.w / 2.0, st.pos.y + st.size.h / 2.0);
        if !(0.0..H as f32).contains(&y) || !(0.0..W as f32).contains(&x) {
            continue;
        }
        over += 1;
        let who = name(&p.b, c);
        each!(p, s => s.ev(Event::PointerMove { x, y }));
        p.marked(&mut out, V::Move, &format!("move over {who}"));
        each!(p, s => s.ev(Event::down(x, y)));
        p.marked(&mut out, V::Down, &format!("press on {who}"));
        each!(p, s => s.ev(Event::up(x, y)));
        p.marked(&mut out, V::Up, &format!("release on {who}"));
        // Whatever the press opened is closed again, from the same place.
        each!(p, s => s.key(Key::Escape));
    }
    println!("pointer: {over} of {} catalogue controls in the window", cands.len());
    assert!(over >= 10, "setup: only {over} controls in the window");
    out.finish("pointer");
}

// ---- live focus -------------------------------------------------------------

#[test]
fn live() {
    let mut out = Out::default();
    let probe = Pair::new(vec![]);
    let cands = candidates(&probe.b);
    drop(probe);
    let mut judged = 0;
    for &c in &cands {
        let Some(wid) = styled_by(c) else { continue };
        for (mode, patch) in [("disabled", Patch::new().disabled(true)), ("hidden", Patch::new().visible(false))] {
            let mut p = Pair::new(vec![]);
            let who = format!("{} ({mode} by #{wid})", name(&p.b, c));
            each!(p, s => s.focus(c));
            let rules = sheet(vec![Rule::new(Selector::Id(wid), patch)]);
            each!(p, s => { s.h.set_stylesheet(rules); s.pump(); s.pump() });
            let set = each!(p, s => s.h.input.focus == Some(c as u32)
                && (s.h.states[c].disabled || mode == "hidden"));
            if set != (true, true) {
                // A node whose restyle moved focus itself has nothing to judge.
                println!("live: {who}: focus did not survive the restyle ({set:?}); not judged");
                continue;
            }
            judged += 1;
            // The entry points with no dispatch in between, first: none of
            // them moves focus.
            let caret = each!(p, s => s.h.caret_rect());
            for (side, r) in [("boundaries", caret.0), ("everything", caret.1)] {
                out.case(Rl::Live, V::Caret, r.map(|r| format!("{side}: {who}: caret_rect {r:?}")));
            }
            let copy = each!(p, s => s.h.copy().map(str::to_string));
            for (side, r) in [("boundaries", copy.0), ("everything", copy.1)] {
                out.case(Rl::Live, V::Copy, r.map(|r| format!("{side}: {who}: copy {r:?}")));
            }
            let pre = each!(p, s => s.h.compose(Composition::Preedit("p", None)));
            let com = each!(p, s => s.h.compose(Composition::Commit("c")));
            let pas = each!(p, s => s.h.paste_taken_with("v", &mut s.m));
            for (side, a, b, c2) in [("boundaries", pre.0, com.0, pas.0), ("everything", pre.1, com.1, pas.1)] {
                out.case(Rl::Live, V::Preedit, a.then(|| format!("{side}: {who}: a preedit was taken")));
                out.case(Rl::Live, V::Commit, b.then(|| format!("{side}: {who}: a commit was taken")));
                out.case(Rl::Live, V::Paste, c2.map(|n| format!("{side}: {who}: a paste was taken, kept {n}")));
            }
            // Dispatched input, each with the focus put back on the node.
            let t = each!(p, s => { s.h.input.focus = Some(c as u32); s.ev(Event::Text { ch: 'z' }) });
            for (side, r) in [("boundaries", t.0), ("everything", t.1)] {
                out.case(Rl::Live, V::Text, r.then(|| format!("{side}: {who}: a character was handled")));
            }
            for k in [Key::Left, Key::Right, Key::Up, Key::Down, Key::Space, Key::Enter, Key::Backspace, Key::Delete] {
                let r = each!(p, s => { s.h.input.focus = Some(c as u32); s.key(k) });
                for (side, r) in [("boundaries", r.0), ("everything", r.1)] {
                    out.case(Rl::Live, V::Key, r.then(|| format!("{side}: {who}: {k:?} was handled")));
                }
            }
            let a = each!(p, s => { s.h.input.focus = Some(c as u32); s.h.action(c as u32, Action::Default); s.pump() });
            for (side, r) in [("boundaries", a.0), ("everything", a.1)] {
                out.case(Rl::Live, V::ActDefault, r.then(|| format!("{side}: {who}: a default action was handled")));
            }
            // Every other action kind (core's `ActionKind::ALL`, M98/T98.0).
            for &kind in ActionKind::ALL {
                if matches!(kind, ActionKind::Default | ActionKind::Focus) {
                    continue;
                }
                let a = action_of(kind);
                let r = each!(p, s => { s.h.input.focus = Some(c as u32); s.h.action(c as u32, a); s.pump() });
                for (side, r) in [("boundaries", r.0), ("everything", r.1)] {
                    out.case(Rl::Live, V::Act(kind), r.then(|| format!("{side}: {who}: a {a:?} action was handled")));
                }
            }
            let f = each!(p, s => { s.h.input.focus = None; s.h.action(c as u32, Action::Focus); s.pump(); s.h.input.focus });
            for (side, r) in [("boundaries", f.0), ("everything", f.1)] {
                out.case(Rl::Live, V::ActFocus, (r == Some(c as u32)).then(|| format!("{side}: {who}: a focus action focused it")));
            }
        }
    }
    println!("live: {judged} focused nodes restyled and judged, of {} candidates x 2", cands.len());
    assert!(judged >= 40, "setup: only {judged} cases survived the restyle");
    out.finish("live");
}

// ---- reveal -----------------------------------------------------------------

/// Put `c` in focus and the page where `c` is out of view. Whether it
/// could be placed so, on both sides.
fn away(p: &mut Pair, c: usize) -> bool {
    each!(p, s => s.focus(c));
    let placed = each!(p, s => {
        let v = s.view();
        let r = s.shown(c);
        let at = r[1] - v[1] + s.scroll();
        let to = if at > (v[3] - v[1]) + 40.0 { 0.0 } else { at + (r[3] - r[1]) + 60.0 };
        s.scroll_to(to);
        if !s.out_of_view(c) {
            s.scroll_to(0.0);
        }
        s.out_of_view(c) && s.h.input.focus == Some(c as u32)
    });
    placed == (true, true)
}

/// **Parts whose disclosure is their owner's** (M98/T98.0). A
/// combobox's trigger is the focus, and its `Expand` and `Collapse` are
/// taken by the `Chooser` above it (`choose.rs`, the node that publishes
/// them), so the node that took them is not the focus and rule 2 of
/// `docs/reveal-decision.md` owes no reveal: the case is judged by the
/// pass's own rule, not this column's "handled". Each entry is asserted
/// to still name a candidate.
const TAKEN_BY_ITS_OWNER: &[(&str, &str)] = &[("#chooser-trigger", "a `Chooser` takes the disclosure actions at its own node, its trigger's parent")];

#[test]
fn reveal() {
    let mut out = Out::default();
    let mut p = Pair::new(vec![]);
    let cands = candidates(&p.b);
    let mut unplaced = Vec::new();
    // One input with the focus scrolled away; `took` says whether the
    // focused node consumed it, and only then is a reveal owed.
    fn judge(p: &mut Pair, out: &mut Out, c: usize, v: V, what: &str, act: &mut dyn FnMut(&mut Side<Boundaries<256>>) -> bool, act_e: &mut dyn FnMut(&mut Side<Everything>) -> bool) -> bool {
        let tall = |r: Rect| r[3] - r[1];
        let (hb, he) = (tall(p.b.shown(c)), tall(p.e.shown(c)));
        let (tb, te) = (act(&mut p.b), act_e(&mut p.e));
        p.b.pump();
        p.e.pump();
        let mut any = false;
        // The node owed the reveal: a focus the input moved (with the ring
        // showing), or the focus that took it.
        fn owed<I: Invalidation>(s: &Side<I>, c: usize, took: bool) -> Option<usize> {
            match s.h.input.focus {
                Some(f) if f as usize != c => s.h.input.focus_visible.then_some(f as usize),
                Some(_) if took => Some(c),
                _ => None,
            }
        }
        let verdicts = [
            ("boundaries", owed(&p.b, c, tb).map(|n| (n, p.b.in_view_as(n, if n == c { hb } else { f32::INFINITY }), p.b.shown(n), p.b.view(), p.b.scroll()))),
            ("everything", owed(&p.e, c, te).map(|n| (n, p.e.in_view_as(n, if n == c { he } else { f32::INFINITY }), p.e.shown(n), p.e.view(), p.e.scroll()))),
        ];
        for (side, verdict) in verdicts {
            let Some((n, shown, r, view, scroll)) = verdict else { continue };
            any = true;
            out.case(
                Rl::Reveal,
                v,
                (!shown).then(|| {
                    format!(
                        "{side}: {what}: owed a reveal of node {n}, still out of view: y {:.0}..{:.0} against the page's {:.0}..{:.0} (scroll {scroll})",
                        r[1], r[3], view[1], view[3]
                    )
                }),
            );
        }
        if any {
            p.marked(out, v, what);
        }
        any
    }
    let mut taken: BTreeMap<V, usize> = BTreeMap::new();
    let mut owner_used = 0usize;
    for &c in &cands {
        let who = name(&p.b, c);
        macro_rules! case {
            ($v:expr, $what:expr, $s:ident => $body:expr) => {{
                if away(&mut p, c) {
                    let t = judge(&mut p, &mut out, c, $v, &format!("{} into {who}", $what), &mut |$s| $body, &mut |$s| $body);
                    *taken.entry($v).or_default() += t as usize;
                } else {
                    unplaced.push(who.clone());
                }
            }};
        }
        case!(V::Text, "'a' typed", s => { s.h.post(Event::Text { ch: 'a' }); s.pump() });
        for k in [Key::Right, Key::Backspace, Key::Space] {
            case!(V::Key, format!("{k:?}"), s => { s.h.post(Event::Key { key: k, down: true }); let t = s.pump(); s.h.post(Event::Key { key: k, down: false }); s.pump(); t });
        }
        case!(V::Preedit, "a preedit", s => { let t = s.h.compose(Composition::Preedit("p", None)); s.pump(); t });
        case!(V::Commit, "a commit", s => { let t = s.h.compose(Composition::Commit("c")); s.pump(); t });
        // Taken when it kept something: `Some(0)` is a field whose rule
        // refused every character (a `NumberInput` and "v"), which is a
        // declined paste, as a declined character owes nothing.
        case!(V::Paste, "a paste", s => s.h.paste_taken_with("v", &mut s.m).is_some_and(|n| n > 0));
        case!(V::ActDefault, "a default action", s => { s.h.action(c as u32, Action::Default); s.pump() });
        case!(V::ActFocus, "a focus action", s => { s.h.input.focus = None; s.h.action(c as u32, Action::Focus); s.pump() });
        // The value and disclosure actions (M98/T98.0): taken in pass 1, as
        // a key is.
        for kind in [ActionKind::Increment, ActionKind::Decrement, ActionKind::SetValue, ActionKind::Expand, ActionKind::Collapse] {
            if matches!(kind, ActionKind::Expand | ActionKind::Collapse) && TAKEN_BY_ITS_OWNER.iter().any(|(id, _)| who.contains(id)) {
                owner_used += 1;
                continue;
            }
            let a = action_of(kind);
            // Every disclosure the catalogue holds starts open, so an
            // `Expand` is judged on one closed first (and scrolled away
            // after, by `away`).
            if kind == ActionKind::Expand {
                each!(p, s => { s.focus(c); s.h.action(c as u32, Action::Collapse); s.pump() });
            }
            case!(V::Act(kind), format!("a {a:?} action"), s => { s.h.action(c as u32, a); s.pump() });
        }
    }
    unplaced.sort();
    unplaced.dedup();
    println!("reveal: {} candidates; cases taken by the focus {taken:?}; never out of view {unplaced:?}; disclosure cases left to an owner {owner_used}", cands.len());
    assert!(owner_used > 0, "`TAKEN_BY_ITS_OWNER` names no candidate any more: remove the stale entry");
    out.finish("reveal");
}

// ---- bubble -----------------------------------------------------------------

/// **Kinds an action that pages bubbles to by design** (M98/T98.2): a
/// scroller declines a `ScrollPage` across its axis so that an outer one
/// on that axis takes it (`scroll.rs`), so a page request on a node that
/// does not scroll is the enclosing scroller's, as PageDown is.
const SCROLLS_A_PAGE: &[&str] = &["scrollview"];

impl<I: Invalidation> Side<I> {
    /// **Post `a` at node `i` and answer who took it**: the pass's own
    /// record (`Consumed::taker_since`, which the host does not publish),
    /// whether an application handler ran, and where focus went. Through
    /// `pass::dispatch_overlaid_into`, the call `Host::pump` makes for a
    /// queued event; everything is marked after, so the frame the next
    /// pump paints is whole on both strategies.
    fn taken_by(&mut self, i: usize, a: Action) -> (Option<u32>, bool, Option<u32>) {
        let ev = Event::Action { node: i as u32, action: a };
        let mut consumed = fulgurite::pass::Consumed::default();
        let mark = consumed.mark();
        let h = &mut self.h;
        let _ = fulgurite::pass::dispatch_overlaid_into(&mut h.app, &h.styles, &mut h.states, &mut h.input, &h.driver.overlays, &ev, &mut consumed);
        let r = (consumed.taker_since(mark), consumed.ran(), h.input.focus);
        h.invalidate_all();
        self.pump();
        self.pump();
        r
    }
}

/// The catalogue with every `Collapsible` open and the `SplitPane` given
/// a height, so what each holds is on screen and a target: the pass
/// refuses an action aimed at a hidden node or one with no area
/// (`pass::gone`), and the split lays out 0 px tall in the catalogue's
/// column, so with the split's own guard deleted the column stayed green
/// (M98/T98.2).
fn opened() -> Pair {
    let mut p = Pair::new(vec![Rule::new(Selector::Id("SplitPane"), Patch::new().height(Length::Fixed(80.0)))]);
    let shut: Vec<usize> = catalogue_span().filter(|&i| p.b.h.app.ui.node(i).kind_name() == "collapsible").collect();
    for &c in &shut {
        each!(p, s => { s.h.action(c as u32, Action::Expand); s.pump(); s.pump() });
    }
    assert!(!shut.is_empty(), "setup: the catalogue holds no `Collapsible`");
    p
}

#[test]
fn bubble() {
    let mut out = Out::default();
    let mut p = opened();
    let span = catalogue_span();
    // (kind, taker's kind) for every action an ancestor took by design.
    let mut by_design: BTreeMap<(ActionKind, String), usize> = BTreeMap::new();
    let (mut owner_used, mut rebuilt) = (0usize, 0usize);
    // What the pass would refuse as gone is no target: listed, so a
    // container left with no area is visible in the output.
    let (targets, gone): (Vec<usize>, Vec<usize>) = span.clone().partition(|&i| !fulgurite::pass::gone(T.len(), &p.b.h.styles, &p.b.h.states, i));
    println!("bubble: not targets, gone (hidden or no area): {:?}", gone.iter().map(|&i| name(&p.b, i)).collect::<Vec<_>>());
    assert!(targets.iter().any(|&i| T[i].parent as usize == idx("SplitPane")), "setup: nothing the split holds is a target");
    for &i in &targets {
        for &kind in ActionKind::ALL {
            // `Na` in the table: nothing walks.
            if kind == ActionKind::Focus {
                continue;
            }
            let a = action_of(kind);
            let focus0 = each!(p, s => s.h.input.focus);
            let (rb, re) = each!(p, s => s.taken_by(i, a));
            let who = name(&p.b, i);
            let sub = subtree_range(T, i);
            let mut moved = false;
            for (side, (taker, ran, focus), f0) in [("boundaries", rb, focus0.0), ("everything", re, focus0.1)] {
                moved |= taker.is_some() || ran || focus != f0;
                // Who took it, if not the target or what it holds.
                let outside = taker.filter(|t| !sub.contains(&(*t as usize)));
                let taker_kind = outside.map(|t| p.b.h.app.ui.node(t as usize).kind_name().to_string());
                let mut fail = None;
                if let Some(t) = outside {
                    let tk = taker_kind.clone().unwrap_or_default();
                    let owner = TAKEN_BY_ITS_OWNER.iter().any(|(id, _)| who.contains(id)) && T[i].parent == t;
                    let scroller = kind == ActionKind::ScrollPage && SCROLLS_A_PAGE.contains(&tk.as_str());
                    if matches!(kind, ActionKind::Default | ActionKind::ContextMenu) || scroller {
                        *by_design.entry((kind, tk)).or_default() += 1;
                    } else if owner {
                        owner_used += 1;
                    } else {
                        fail = Some(format!("{side}: a {a:?} action aimed at {who} (node {i}), which declined it, was taken by its ancestor {tk} #{} (node {t})", T[t as usize].wid));
                    }
                }
                if ran && !matches!(kind, ActionKind::Default) && taker.is_none_or(|t| !sub.contains(&(t as usize))) {
                    fail = Some(format!("{side}: a {a:?} action aimed at {who} (node {i}) ran an application handler"));
                }
                if ran && kind == ActionKind::Default && taker.is_none_or(|t| t as usize != i) {
                    *by_design.entry((kind, "a handler".to_string())).or_default() += 1;
                }
                if !matches!(kind, ActionKind::Default | ActionKind::ContextMenu) {
                    out.case(Rl::Bubble, V::Act(kind), fail);
                }
            }
            // Whatever an action changed, the next target starts from the
            // catalogue as built.
            if moved {
                p = opened();
                rebuilt += 1;
            }
        }
    }
    println!("bubble: {} targets x {} action kinds (less Focus); rebuilt after {rebuilt}; taken by an ancestor by design {by_design:?}; parts left to their owner {owner_used}", targets.len(), ActionKind::ALL.len());
    // The two kinds that bubble by design are `Na` in the table; each
    // reason is held by a case here.
    for k in [ActionKind::Default, ActionKind::ContextMenu] {
        let n: usize = by_design.iter().filter(|((kk, _), _)| *kk == k).map(|(_, n)| n).sum();
        assert!(n > 0, "{k:?} is `Na` as bubbling by design, and no case bubbled: the reason is stale");
    }
    assert!(targets.len() >= 60, "setup: only {} catalogue targets", targets.len());
    out.finish("bubble");
}

// ---- re-hover ---------------------------------------------------------------

/// The pointer, still, over the page's middle.
const AT: (f32, f32) = (12.0, 200.0);

/// One case: `act` is done with the pointer resting at [`AT`] (by the
/// left edge, where the catalogue's column has a control on every row,
/// and inside the window at scale 2); judged when the node under the
/// pointer changed, which is when a re-hover is owed and visible.
fn rehover_case(out: &mut Out, v: V, what: &str, setup: &mut dyn FnMut(&mut Pair), act: &mut dyn FnMut(&mut Pair)) -> bool {
    let mut p = Pair::new(vec![]);
    setup(&mut p);
    each!(p, s => s.ev(Event::PointerMove { x: AT.0, y: AT.1 }));
    let before = each!(p, s => s.h.hit_at(AT.0, AT.1).map(|h| h.node));
    act(&mut p);
    each!(p, s => {
        s.pump();
        s.pump()
    });
    let after = each!(p, s => {
        let at = s.h.input.pointer.unwrap_or_default();
        s.h.hit_at(at.x, at.y).map(|h| h.node)
    });
    if before.0 == after.0 && before.1 == after.1 {
        return false;
    }
    for (side, r) in [("boundaries", p.b.rehovered()), ("everything", p.e.rehovered())] {
        out.case(Rl::Rehover, v, r.map(|r| format!("{side}: {what}: {r}")));
    }
    p.marked(out, v, what);
    true
}

#[test]
fn rehover() {
    let mut out = Out::default();
    let probe = Pair::new(vec![]);
    let cands = candidates(&probe.b);
    let below: Vec<usize> = cands.iter().copied().filter(|&c| probe.b.shown(c)[1] > H as f32 + 100.0).collect();
    let field = idx("TextInput");
    drop(probe);
    let mut moved = BTreeMap::<V, usize>::new();
    let mut tally = |v: V, m: bool| *moved.entry(v).or_default() += m as usize;

    let m = rehover_case(&mut out, V::Wheel, "a wheel", &mut |_| {}, &mut |p| {
        each!(p, s => s.ev(Event::Scroll { x: AT.0, y: AT.1, dx: Default::default(), dy: -240.0 }));
    });
    tally(V::Wheel, m);
    let m = rehover_case(&mut out, V::Key, "PageDown from a button in view", &mut |p| {
            each!(p, s => s.focus(idx("Button")));
        }, &mut |p| {
        each!(p, s => s.key(Key::PageDown));
    });
    tally(V::Key, m);
    for &c in below.iter().take(6) {
        let m = rehover_case(&mut out, V::ActFocus, &format!("a focus action on node {c}"), &mut |_| {}, &mut |p| {
            each!(p, s => { s.h.action(c as u32, Action::Focus); s.pump() });
        });
        tally(V::ActFocus, m);
        let m = rehover_case(&mut out, V::ActDefault, &format!("a default action on focused node {c}"), &mut |p| {
                each!(p, s => s.focus(c));
            }, &mut |p| {
            // The focus is below the fold; the action owes its reveal.
            each!(p, s => { s.h.action(c as u32, Action::Default); s.pump() });
        });
        tally(V::ActDefault, m);
    }
    // Into the catalogue's field, scrolled out of view.
    let into = |p: &mut Pair| {
        each!(p, s => s.focus(field));
        each!(p, s => s.scroll_to(1500.0));
    };
    let m = rehover_case(&mut out, V::Text, "'a' typed into a field scrolled away", &mut |p| into(p), &mut |p| {
        each!(p, s => s.ev(Event::Text { ch: 'a' }));
    });
    tally(V::Text, m);
    let m = rehover_case(&mut out, V::Preedit, "a preedit into a field scrolled away", &mut |p| into(p), &mut |p| {
        each!(p, s => s.h.compose(Composition::Preedit("p", None)));
    });
    tally(V::Preedit, m);
    let m = rehover_case(&mut out, V::Commit, "a commit into a field scrolled away", &mut |p| into(p), &mut |p| {
        each!(p, s => s.h.compose(Composition::Commit("c")));
    });
    tally(V::Commit, m);
    let m = rehover_case(&mut out, V::Paste, "a paste into a field scrolled away", &mut |p| into(p), &mut |p| {
        each!(p, s => s.h.paste_taken_with("v", &mut s.m));
    });
    tally(V::Paste, m);
    // The host's own changes: from the page's bottom, so a taller window
    // clamps the scroll and the content slides.
    let bottom = |p: &mut Pair| {
        each!(p, s => s.scroll_to(1.0e6));
    };
    let m = rehover_case(&mut out, V::Resize, "a resize to 800 x 900 from the page's bottom", &mut |p| bottom(p), &mut |p| {
        each!(p, s => s.h.resize(W, 900));
    });
    tally(V::Resize, m);
    let m = rehover_case(&mut out, V::Scale, "scale 0.5 from the page's bottom", &mut |p| bottom(p), &mut |p| {
        each!(p, s => s.h.set_scale(0.5));
    });
    tally(V::Scale, m);
    let m = rehover_case(&mut out, V::Insets, "a 60 px top inset", &mut |_| {}, &mut |p| {
        each!(p, s => s.h.set_insets([60, 0, 0, 0]));
    });
    tally(V::Insets, m);
    // Taller rows push down whatever is under the pointer below a row
    // list; from a few places on the page, so one has a list above it.
    for at in [0.0, 600.0, 1200.0, 1800.0, 2400.0, 3000.0] {
        let m = rehover_case(&mut out, V::Density, &format!("density 2 with the page at {at}"), &mut |p| {
            each!(p, s => s.scroll_to(at));
        }, &mut |p| {
            each!(p, s => s.h.set_density(2.0));
        });
        tally(V::Density, m);
    }
    println!("rehover: {} candidates below the fold; cases that moved content {moved:?}", below.len());
    // A cell whose cases moved nothing judged nothing: its reveal is
    // missing, which is the known member that names it.
    for v in [V::Text, V::Preedit, V::Commit, V::Paste] {
        if moved.get(&v).copied().unwrap_or(0) == 0 {
            out.case(Rl::Rehover, v, Some(format!("{v:?} into a field scrolled away moved nothing: no reveal")));
        }
    }
    out.finish("rehover");
}

/// One filter case: its variant, what it offers, and how it offers it.
type Case<'a> = (V, &'a str, &'a dyn Fn(&mut Pair));

// ---- the single-line filter -------------------------------------------------

/// Fields that keep one control character, the line break, by design:
/// the filter a paste applies to them (`edit::printable(text, true)`).
/// Every other field with a caret is single-line and keeps none.
const MULTI: [&str; 1] = ["textarea"];

#[test]
fn filter() {
    use fulgurite::text::ends_line;
    // Every character the predicate names, read from it rather than
    // listed here.
    let ends: Vec<char> = (0..=0xFFFFu32).filter_map(char::from_u32).filter(|&c| ends_line(c)).collect();
    println!("filter: the predicate's line endings {ends:?}");
    let mut out = Out::default();
    let probe = Pair::new(vec![]);
    let cands = candidates(&probe.b);
    drop(probe);
    let mut fields = Vec::new();
    let mut unreadable = Vec::new();
    for &c in &cands {
        let mut p = Pair::new(vec![]);
        each!(p, s => s.focus(c));
        let kind = p.b.h.app.ui.node(c).kind_name();
        if p.b.h.caret_rect().is_none() {
            continue;
        }
        let lines = MULTI.contains(&kind);
        // **The predicate's set, not `is_control`** (M98/T98.6,
        // R-m-widgets-text-1): U+2028 and U+2029 are not control
        // characters, and every measurer breaks a line at them.
        let bad = move |ch: char| (ch.is_control() || ends_line(ch)) && !(lines && ch == '\n');
        let who = name(&p.b, c);
        fields.push(format!("{who}{}", if lines { " (keeps line breaks)" } else { "" }));
        let commit = format!("a{ENDS}b\tc", ENDS = ends.iter().collect::<String>());
        let preedit = format!("\t{}", ends.iter().collect::<String>());
        let paste = format!("x{}y\tz", ends.iter().collect::<String>());
        let typed: Vec<char> = core::iter::once('\t').chain(ends.iter().copied()).collect();
        let cases: [Case; 4] = [
            (V::Commit, "a commit of every line ending and a tab", &|p: &mut Pair| {
                each!(p, s => { s.h.compose(Composition::Commit(&commit)); s.pump() });
            }),
            (V::Preedit, "a preedit of a tab and every line ending", &|p: &mut Pair| {
                each!(p, s => { s.h.compose(Composition::Preedit(&preedit, None)); s.pump() });
            }),
            (V::Paste, "a paste of every line ending and a tab", &|p: &mut Pair| {
                each!(p, s => s.h.paste_taken_with(&paste, &mut s.m));
            }),
            (V::Text, "a tab and every line ending, typed", &|p: &mut Pair| {
                for &ch in &typed {
                    each!(p, s => s.ev(Event::Text { ch }));
                }
            }),
        ];
        for (v, what, act) in cases {
            let mut p = Pair::new(vec![]);
            each!(p, s => s.focus(c));
            act(&mut p);
            let val = each!(p, s => s.value());
            for (side, val) in [("boundaries", val.0), ("everything", val.1)] {
                match val {
                    None => unreadable.push(format!("{side}: {who}")),
                    Some(t) => out.case(
                        Rl::Filter,
                        v,
                        t.chars().any(bad).then(|| format!("{side}: {what} into {who} left {t:?}")),
                    ),
                }
            }
        }
    }
    unreadable.sort();
    unreadable.dedup();
    println!("filter: fields with a caret {fields:?}; value unreadable {unreadable:?}");
    assert!(fields.len() >= 3, "setup: only {} fields with a caret found", fields.len());
    out.finish("filter");
}

// ---- key ownership ----------------------------------------------------------

/// The keys a control may own, walked in pairs: the first key twelve
/// times, the second twelve, the first twelve again, which walks any
/// catalogue control to both ends and presses past them. Each node is
/// walked twice, the pairs in this order both times (so a `Tree` has a
/// lit row before its Left and Right), once from each key of a pair.
const WALKS: [(Key, Key); 4] = [(Key::Up, Key::Down), (Key::Left, Key::Right), (Key::Home, Key::End), (Key::PageUp, Key::PageDown)];
const PRESSES: usize = 12;

/// Gives the catalogue's three controls that a column lays out at no
/// height one, so each is walked as a user would meet it.
fn keys_rules() -> Vec<Rule> {
    ["SplitPane", "PaneGrid", "NavigationRail"]
        .into_iter()
        .map(|w| Rule::new(Selector::Id(w), Patch::new().height(Length::Fixed(120.0))))
        .collect()
}

/// One press, as one side saw it.
#[derive(Debug, PartialEq)]
struct Press {
    took: bool,
    opened: bool,
    kept: bool,
    what: String,
}

fn press<I: Invalidation>(s: &mut Side<I>, k: Key, f: usize) -> Press {
    let (sc, o0) = (s.scroll(), s.h.open_overlays());
    let took = s.key(k);
    let (sa, oa, fa) = (s.scroll(), s.h.open_overlays(), s.h.input.focus);
    let opened = oa > o0;
    Press {
        took,
        opened,
        kept: fa == Some(f as u32) && sa == sc && oa == o0,
        what: format!("handled {took}, focus {f} -> {fa:?}, page scroll {sc} -> {sa}, open overlays {o0} -> {oa}"),
    }
}

/// What the key walks found, kept across nodes: every kind seen, and the
/// keys some press of it consumed.
#[derive(Default)]
struct Keys {
    kinds: BTreeMap<(&'static str, bool), std::collections::BTreeSet<String>>,
    walks: usize,
}

/// Walk `f` (already focused, `place` puts it back) through [`WALKS`],
/// from `a` first when `fwd`, judging each press against `f`'s row.
/// One walk: the node, its name, whether what it opens is open, and
/// which key of each pair goes first.
struct Walk<'a> {
    f: usize,
    who: &'a str,
    open: bool,
    fwd: bool,
}

/// An application change that opens something from code.
type Opener = fn(&mut MatApp);

fn walk(p: &mut Pair, out: &mut Out, keys: &mut Keys, w: Walk, place: &mut dyn FnMut(&mut Pair) -> bool) {
    use catalogue::keys::row;
    let Walk { f, who, open, fwd } = w;
    let kind = p.b.h.app.ui.node(f).kind_name();
    let seen = keys.kinds.entry((kind, open)).or_default();
    let Some(r) = row(kind, open) else {
        out.case(Rl::Own, V::Key, Some(format!("{who}: kind {kind:?} (open {open}) has no row in tests/catalogue/keys.rs")));
        return;
    };
    keys.walks += 1;
    for (a, b) in WALKS {
        let (a, b) = if fwd { (a, b) } else { (b, a) };
        for (n, k) in std::iter::repeat_n(a, PRESSES).chain(std::iter::repeat_n(b, PRESSES)).chain(std::iter::repeat_n(a, PRESSES)).enumerate() {
            let pr = each!(p, s => press(s, k, f));
            let listed = r.takes.contains(&k) || r.holds.contains(&k);
            let page = fulgurite_widgets::scroll::PAGE_KEYS.contains(&k);
            for (side, pr) in [("boundaries", &pr.0), ("everything", &pr.1)] {
                let consumed = pr.opened || (pr.took && pr.kept);
                if consumed {
                    seen.insert(format!("{k:?}"));
                }
                let fail = if listed {
                    // An owned key never leaves: an arrow may die in the
                    // control at its edge (`Node::owns_arrows`), a page
                    // key must be taken there, or a scroller at its own
                    // end would hide the bubble.
                    (!(pr.opened || pr.kept && (pr.took || !page)))
                        .then(|| format!("{side}: {who}: {k:?} (press {n}, in its row) left the control: {}", pr.what))
                } else if consumed {
                    Some(format!("{side}: {who}: {k:?} (press {n}) was taken, and it is not in its row: {}", pr.what))
                } else {
                    // An arrow a navigation control does not list is its
                    // group's: held in place, it is a hold the row does
                    // not say (a button answering `owns_arrows`, which
                    // stops a toolbar being walked). A page key kept
                    // unhandled is a scroller at its end declining.
                    (!page && pr.kept && !pr.took)
                        .then(|| format!("{side}: {who}: {k:?} (press {n}) was held, and it is not in its row: {}", pr.what))
                };
                out.case(Rl::Own, V::Key, fail);
            }
            // Put the walk back where it was: whatever opened is shut,
            // and a focus or a page that moved is restored.
            let opened = pr.0.opened || pr.1.opened;
            if opened {
                each!(p, s => s.key(Key::Escape));
            }
            if (opened || !(pr.0.kept && pr.1.kept)) && !place(p) {
                return;
            }
        }
        p.marked(out, V::Key, &format!("{who} after the {a:?}/{b:?} walk"));
    }
}

/// **The key-ownership column** — M97/T97.4 (R-k-widgets-other-1,
/// R-k-widgets-other-2, R-k-gates-1). Every focusable node of the
/// catalogue, closed and open, is walked through the arrows and the page
/// keys; its kind's row in `tests/catalogue/keys.rs` says which it takes
/// and which it holds. A key in the row never leaves the control (focus
/// stays, the page stays, nothing it opened closes); a key it takes is
/// consumed by some press of the kind; a key some press consumed is in
/// the row; and every focusable kind has a row. The enumeration is the
/// catalogue's table, not the presses, so a control that drops a key
/// altogether is judged (R-k-gates-1's blind spot).
#[test]
fn keys() {
    use catalogue::keys::KEY_ROWS;
    let mut out = Out::default();
    let mut keys = Keys::default();
    let probe = Pair::new(keys_rules());
    let cands = candidates(&probe.b);
    // Every focusable kind, whatever its size: each must have a row.
    let all: std::collections::BTreeSet<&str> =
        catalogue_span().filter(|&i| T[i].is_focusable()).map(|i| probe.b.h.app.ui.node(i).kind_name()).collect();
    drop(probe);
    for kind in &all {
        let none = catalogue::keys::row(kind, false).is_none() && catalogue::keys::row(kind, true).is_none();
        out.case(Rl::Own, V::Key, none.then(|| format!("focusable kind {kind:?} has no row in tests/catalogue/keys.rs")));
    }
    let mut opened = Vec::new();
    for &c in &cands {
        for fwd in [true, false] {
            let mut p = Pair::new(keys_rules());
            let who = name(&p.b, c);
            let mut place = |p: &mut Pair| {
                let ok = each!(p, s => {
                    s.focus(c);
                    let (v, r) = (s.view(), s.shown(c));
                    let at = r[1] - v[1] + s.scroll();
                    s.scroll_to((at - 100.0).max(0.0));
                    s.h.input.focus == Some(c as u32) && s.h.open_overlays() == 0
                });
                ok == (true, true)
            };
            assert!(place(&mut p), "setup: {who} could not be focused");
            walk(&mut p, &mut out, &mut keys, Walk { f: c, who: &who, open: false, fwd }, &mut place);
        }
        // Open, where a key opens something (Enter, Space or Down, the
        // first that does), and walk whatever holds focus once it is open.
        for opener in [Key::Enter, Key::Space, Key::Down] {
            let open = |p: &mut Pair| {
                let ok = each!(p, s => {
                    s.focus(c);
                    let (v, r) = (s.view(), s.shown(c));
                    let at = r[1] - v[1] + s.scroll();
                    s.scroll_to((at - 100.0).max(0.0));
                    s.key(opener);
                    (s.h.open_overlays(), s.h.input.focus)
                });
                (ok.0 == ok.1 && ok.0 .0 > 0).then_some(ok.0 .1).flatten()
            };
            let mut probe = Pair::new(keys_rules());
            let Some(f) = open(&mut probe) else { continue };
            drop(probe);
            for fwd in [true, false] {
                let mut p = Pair::new(keys_rules());
                let who = format!("{} (open by {opener:?} on {})", name(&p.b, f as usize), name(&p.b, c));
                let mut place = |p: &mut Pair| open(p) == Some(f);
                assert!(place(&mut p), "setup: {who} did not open twice alike");
                if fwd {
                    opened.push(who.clone());
                }
                walk(&mut p, &mut out, &mut keys, Walk { f: f as usize, who: &who, open: true, fwd }, &mut place);
            }
            break;
        }
    }
    // What opens from code alone: a `Menu` has no trigger (M57/B23), and
    // a `Select` is controlled (M33), so the application opens it. The
    // open state's new focusable nodes are walked.
    let by_code: [(&str, Opener); 2] = [
        ("Menu", |a| {
            a.ui.ctx.content.page.content.cat.menu.open();
        }),
        ("Select", |a| a.ui.ctx.content.page.content.cat.select.open()),
    ];
    for (what, how) in by_code {
        let open = move |p: &mut Pair| {
            each!(p, s => {
                how(&mut s.h.app);
                s.h.invalidate_all();
                s.pump();
                s.pump();
            });
        };
        let mut probe = Pair::new(keys_rules());
        open(&mut probe);
        let fresh: Vec<usize> = candidates(&probe.b).into_iter().filter(|k| !cands.contains(k)).collect();
        assert!(!fresh.is_empty(), "setup: opening the {what} from code laid out no new focusable node");
        drop(probe);
        for &f in &fresh {
            for fwd in [true, false] {
                let mut p = Pair::new(keys_rules());
                let who = format!("{} ({what} open from code)", name(&p.b, f));
                let mut place = |p: &mut Pair| {
                    if p.b.h.open_overlays() == 0 {
                        open(p);
                    }
                    let ok = each!(p, s => {
                        s.focus(f);
                        s.h.input.focus == Some(f as u32) && s.h.open_overlays() > 0
                    });
                    ok == (true, true)
                };
                assert!(place(&mut p), "setup: {who} could not be focused");
                if fwd {
                    opened.push(who.clone());
                }
                walk(&mut p, &mut out, &mut keys, Walk { f, who: &who, open: true, fwd }, &mut place);
            }
        }
    }
    // Every row's takes were consumed by some press of its kind in its
    // state; every row is a kind the catalogue has, and was walked.
    for r in KEY_ROWS {
        let seen = keys.kinds.get(&(r.kind, r.open));
        if !all.contains(r.kind) {
            out.case(Rl::Own, V::Key, Some(format!("row {:?} names no focusable kind of the catalogue", r.kind)));
        }
        if seen.is_none() {
            out.case(Rl::Own, V::Key, Some(format!("row {:?} (open {}) was never walked", r.kind, r.open)));
        }
        for k in r.takes {
            let ok = seen.is_some_and(|s| s.contains(&format!("{k:?}")));
            out.case(Rl::Own, V::Key, (!ok).then(|| format!("{}: {k:?} is in its row and no press of it consumed it (consumed {:?})", r.kind, seen)));
        }
    }
    for ((k, o), s) in &keys.kinds {
        println!("  kind {k} (open {o}): consumed {s:?}");
    }
    println!("keys: {} focusable kinds, {} rows, {} walks; opened {opened:?}", all.len(), KEY_ROWS.len(), keys.walks);
    assert!(keys.walks >= 60, "setup: only {} walks", keys.walks);
    out.finish("keys");
}


// ---- own box: layout and paint ------------------------------------------------

/// The window widths the own-box columns are judged at (M97/T97.5): a
/// phone held narrow, a sidebar, a desktop.
const WIDTHS: [u32; 3] = [40, 90, 800];

/// A drawing command's kind and extent; `None` for a clip or a shadow,
/// which is drawn outside its box by design.
fn extent(c: &fulgurite::Cmd) -> Option<(&'static str, Rect)> {
    use fulgurite::Cmd;
    Some(match *c {
        Cmd::Rect { rect, .. } => ("rect", rect),
        Cmd::RoundedRect { rect, .. } => ("rrect", rect),
        Cmd::StrokedRect { rect, .. } => ("stroke", rect),
        Cmd::Text { rect, .. } => ("text", rect),
        Cmd::Line { a, b, width, .. } => ("line", [a.x.min(b.x) - width / 2.0, a.y.min(b.y) - width / 2.0, a.x.max(b.x) + width / 2.0, a.y.max(b.y) + width / 2.0]),
        Cmd::Gradient { rect, .. } => ("gradient", rect),
        Cmd::Image { rect, .. } => ("image", rect),
        Cmd::Glass { rect, .. } => ("glass", rect),
        _ => return None,
    })
}

/// Node `i`'s paint, overlays deferred and dropped: each drawing
/// command's kind, extent, and the clip depth it was drawn at.
fn painted(n: &dyn Node, st: &[fulgurite::NodeState], i: usize) -> Vec<(&'static str, Rect, u32)> {
    use fulgurite::Cmd;
    let mut dl = fulgurite::DisplayList::new();
    let mut ov = fulgurite::overlay::Overlays::<8>::default();
    {
        let mut d = fulgurite::overlay::Deferring::new(&mut dl, &mut ov);
        n.paint(st, i, &mut d);
    }
    let mut depth = 0u32;
    let mut v = Vec::new();
    for c in &dl.cmds {
        match c {
            Cmd::PushClip { .. } => depth += 1,
            Cmd::PopClip => depth = depth.saturating_sub(1),
            c => {
                if let Some((k, r)) = extent(c) {
                    v.push((k, r, depth));
                }
            }
        }
    }
    v
}

/// **Node `i`'s own commands**: its paint less what each of its table
/// children paints (a container paints its children through
/// `ops::paint_child`). An arena's rows are not table children, so a
/// `List`'s or a `Repeat`'s rows count as its own, which is what they
/// are: it laid them out.
fn own_paint<I: Invalidation>(s: &Side<I>, i: usize) -> Vec<(&'static str, Rect, u32)> {
    let ui = &s.h.app.ui;
    let mut mine = painted(ui.node(i), &s.h.states, i);
    for c in (i + 1..T.len()).filter(|&c| T[c].parent as usize == i) {
        for (k, r, _) in painted(ui.node(c), &s.h.states, c) {
            if let Some(at) = mine.iter().position(|m| m.0 == k && m.1 == r) {
                mine.remove(at);
            }
        }
    }
    mine
}

/// One side's own-box paint at width `w`: a case per node with a box.
fn paint_side<I: Invalidation>(s: &Side<I>, side: &str, w: u32, out: &mut Out) -> usize {
    let mut n = 0;
    for i in 0..T.len().min(s.h.states.len()) {
        let st = s.h.states[i];
        if st.size.w <= 0.0 || st.size.h <= 0.0 {
            continue;
        }
        n += 1;
        let b = [st.pos.x, st.pos.y, st.pos.x + st.size.w, st.pos.y + st.size.h];
        let worst = own_paint(s, i)
            .into_iter()
            .filter(|c| c.2 == 0)
            .map(|(k, r, _)| (k, r, (b[0] - r[0]).max(b[1] - r[1]).max(r[2] - b[2]).max(r[3] - b[3])))
            .filter(|c| c.2 > 0.5)
            .max_by(|a, b| a.2.total_cmp(&b.2));
        out.case(
            Rl::Paint,
            V::Resize,
            worst.map(|(k, r, o)| format!("{side}: {}: at width {w}, a {k} {o:.1} px past its box {b:?}: {r:?}", name(s, i))),
        );
    }
    n
}

/// **The own-box paint column** — M97/T97.5 (R-k-widgets-other-4): at
/// each of [`WIDTHS`], every node with a box draws its own commands, at
/// clip depth 0 of its own paint, inside that box by 0.5 px.
#[test]
fn paint() {
    let mut out = Out::default();
    let mut judged = 0;
    for w in WIDTHS {
        let mut p = Pair::new(vec![]);
        each!(p, s => {
            s.h.resize(w, H);
            s.pump();
            s.pump();
        });
        judged += paint_side(&p.b, "boundaries", w, &mut out);
        paint_side(&p.e, "everything", w, &mut out);
    }
    println!("paint: {judged} boxes judged on one side over widths {WIDTHS:?}");
    assert!(judged >= 200, "setup: only {judged} boxes judged");
    out.finish("paint");
}

/// **Answers a point may get from a node other than one containing it**,
/// with the reason (M98/T98.21, R-m-widgets-other-5). Keyed by the kind
/// of the owner (the answered node or an ancestor of it) whose box holds
/// the point; each entry must be met by some case of the sweep, or it is
/// stale and fails.
const HIT_ALLOWED: &[(&str, &str)] = &[
    ("labelled", "a `Labelled` answers its control for a press on its label, so a click on the words toggles the box (documented on `Labelled`)"),
    ("searchfield", "a `SearchField` answers its input for a press on its magnifier, so a click there puts the caret in the field"),
];

/// Where a node is probed: a 5 x 5 grid over its box, from 0.5 px inside
/// each edge.
fn hit_points(st: &fulgurite::NodeState) -> impl Iterator<Item = (f32, f32)> {
    let (p, z) = (st.pos, st.size);
    let at = |o: f32, l: f32, k: usize| match k {
        0 => o + 0.5,
        4 => o + l - 0.5,
        k => o + l * k as f32 / 4.0,
    };
    (0..5).flat_map(move |a| (0..5).map(move |b| (at(p.x, z.w, a), at(p.y, z.h, b))))
}

/// One side's sweep of `nodes` as the frame stands: every grid point of
/// each drawn node inside the page's view, answered by
/// `pass::hit_test_overlaid` (what a press is routed by). An answer with
/// no inner part must contain the point, and its `local` must be the
/// point less the answered node's position. Returns (points judged,
/// allowance kinds met).
fn hit_sweep<I: Invalidation>(s: &Side<I>, tag: &str, nodes: &[usize], out: &mut Out, met: &mut std::collections::BTreeSet<&'static str>) -> usize {
    use fulgurite::event::App as _;
    let v = s.view();
    let mut judged = 0;
    for &i in nodes {
        let st = s.h.states[i];
        if !s.h.styles[i].visible || st.size.w <= 0.0 || st.size.h <= 0.0 {
            continue;
        }
        for (x, y) in hit_points(&st) {
            if !(v[0]..v[2]).contains(&x) || !(v[1]..v[3]).contains(&y) {
                continue;
            }
            let Some(h) = fulgurite::pass::hit_test_overlaid(s.h.app.tree(), &s.h.states, &s.h.driver.overlays, x, y) else { continue };
            if h.inner.is_some() {
                continue;
            }
            judged += 1;
            let n = h.node as usize;
            let a = s.h.states[n];
            let inside = fulgurite::hit::contains(&a, x, y);
            let want = (x - a.pos.x, y - a.pos.y);
            let framed = (h.local.x - want.0).abs() < 0.01 && (h.local.y - want.1).abs() < 0.01;
            if inside && framed {
                out.case(Rl::Hit, V::Down, None);
                continue;
            }
            // An allowance: an owner of the answer whose box holds the point.
            let mut k = n;
            let owner = loop {
                if let Some(&(kind, _)) = HIT_ALLOWED.iter().find(|(kd, _)| *kd == s.h.app.ui.node(k).kind_name()) {
                    if fulgurite::hit::contains(&s.h.states[k], x, y) && framed {
                        break Some(kind);
                    }
                }
                if T[k].parent == fulgurite::desc::NO_PARENT {
                    break None;
                }
                k = T[k].parent as usize;
            };
            if let Some(kind) = owner {
                met.insert(kind);
                out.case(Rl::Hit, V::Down, None);
                continue;
            }
            out.case(
                Rl::Hit,
                V::Down,
                Some(format!(
                    "{tag}: ({x:.1}, {y:.1}) over {} answered {} (node {n}, box ({:.1}, {:.1}) {:.1} x {:.1}): {}{}",
                    name(s, i),
                    name(s, n),
                    a.pos.x,
                    a.pos.y,
                    a.size.w,
                    a.size.h,
                    if inside { String::new() } else { "the point is outside it; ".to_owned() },
                    if framed { String::new() } else { format!("local ({:.2}, {:.2}), its own frame says ({:.2}, {:.2})", h.local.x, h.local.y, want.0, want.1) },
                )),
            );
        }
    }
    judged
}

/// Every page of the catalogue: scroll by half a view until the page
/// stops, sweeping `nodes` at each.
fn hit_pages<I: Invalidation>(s: &mut Side<I>, tag: &str, nodes: &[usize], out: &mut Out, met: &mut std::collections::BTreeSet<&'static str>) -> usize {
    let mut judged = 0;
    let mut y = 0.0;
    loop {
        s.scroll_to(y);
        judged += hit_sweep(s, tag, nodes, out, met);
        if s.scroll() < y - 0.5 || y > 200_000.0 {
            break;
        }
        y += H as f32 / 2.0;
    }
    judged
}

/// How the hit column opens a popup: an action on a node, or what an
/// application does (it opens a `Select` and a veil itself), or a pointer
/// resting on a tooltip's content.
#[derive(Clone, Copy)]
enum HitOpener {
    Act(usize, Action),
    Direct(&'static str, UiEdit),
    /// The pointer rests on the node: hover, then the host's `Linger`.
    Rest(usize),
}

/// Something an application does to the catalogue by hand.
type UiEdit = fn(&mut catalogue::Ui);

/// The popups an application opens, by hand.
const DIRECT_OPENERS: &[(&str, UiEdit)] = &[
    ("select opened", |u| u.select.open()),
    ("modal opened", |u| {
        u.modal.open();
    }),
    ("sheet opened", |u| {
        u.sheet.open();
    }),
    ("drawer opened", |u| {
        u.drawer.open();
    }),
];

/// **The hit column** — M98/T98.21 (R-m-widgets-other-5). `Hit::local`
/// is "relative to the receiving node's origin", and nothing held a node
/// to it: a `Toast` answered its × with a `local` in the toast's frame.
/// At each of [`WIDTHS`], with nothing open and then with each popup the
/// catalogue opens by `Action::Expand`, `ContextMenu` or `Default` on a
/// focusable node or its parent open, and each an application opens
/// ([`DIRECT_OPENERS`]), a grid over every drawn
/// catalogue node (and, with a popup open, over every node of each open
/// overlay) asks `hit_test_overlaid`; an answer with no inner part must
/// contain the point and be framed at its own origin, unless an owner in
/// [`HIT_ALLOWED`] holds the point, and every allowance must be met. The
/// grid is coarse (25 points a node, not a 2 px sweep), so the count of
/// points is printed.
#[test]
fn hit() {
    let mut out = Out::default();
    let mut met = std::collections::BTreeSet::new();
    let (mut judged, mut popups) = (0, std::collections::BTreeMap::<String, usize>::new());
    let nodes: Vec<usize> = catalogue_span().collect();
    for w in WIDTHS {
        let mut p = Pair::new(vec![]);
        each!(p, s => {
            s.h.resize(w, H);
            s.pump();
            s.pump();
        });
        judged += hit_pages(&mut p.b, &format!("boundaries at {w} px"), &nodes, &mut out, &mut met);
        hit_pages(&mut p.e, &format!("everything at {w} px"), &nodes, &mut out, &mut met);
        // Each popup open, one at a time, from a fresh pair: every
        // focusable node and its parent (a `Chooser` takes the disclosure
        // at its own node, its trigger's parent), by each action a person
        // opens one with.
        let mut openers: Vec<usize> = nodes.iter().copied().filter(|&i| T[i].is_focusable()).flat_map(|i| [i, T[i].parent as usize]).collect();
        openers.sort_unstable();
        openers.dedup();
        let mut tries: Vec<HitOpener> = openers.iter().flat_map(|&c| [Action::Expand, Action::ContextMenu, Action::Default].map(|a| HitOpener::Act(c, a))).collect();
        tries.extend(DIRECT_OPENERS.iter().map(|&(what, f)| HitOpener::Direct(what, f)));
        tries.push(HitOpener::Rest(idx("Tooltip")));
        let mut seen = std::collections::BTreeSet::new();
        for t in tries {
            let mut p = Pair::new(vec![]);
            let open = each!(p, s => {
                s.h.resize(w, H);
                s.pump();
                match t {
                    HitOpener::Act(c, a) => {
                        bring(s, c, false);
                        s.h.action(c as u32, a);
                    }
                    HitOpener::Direct(_, f) => {
                        f(&mut s.h.app.ui.ctx.content.page.content.cat);
                        s.h.invalidate_all();
                    }
                    HitOpener::Rest(c) => {
                        if let Some((x, y)) = bring(s, c, false) {
                            s.ev(Event::PointerMove { x, y });
                            if let Some(n) = s.h.input.hovered {
                                let mut k = fulgurite::pass::Consumed::default();
                                let _ = fulgurite::pass::deliver(&mut s.h.app, n, Event::Linger, Mods::NONE, None, &mut k);
                                s.h.invalidate_all();
                            }
                        }
                    }
                }
                s.pump();
                s.pump();
                { use fulgurite::overlay::OverlaySink; (0..s.h.driver.overlays.len()).map(|k| s.h.driver.overlays.entry(k).node as usize).collect::<Vec<usize>>() }
            });
            let what = match t {
                HitOpener::Act(c, a) => format!("{} by {a:?}", p.b.h.app.ui.node(c).kind_name()),
                HitOpener::Direct(what, _) => what.to_owned(),
                HitOpener::Rest(c) => format!("{} rested on", p.b.h.app.ui.node(c).kind_name()),
            };
            if open.0.is_empty() {
                assert!(matches!(t, HitOpener::Act(..)), "setup: {what} opened no overlay");
                continue;
            }
            // A popup set already swept at this width (every node's
            // context request opens the page's one menu) is not again.
            if !seen.insert(open.0.clone()) {
                continue;
            }
            *popups.entry(what.clone()).or_default() += 1;
            for (tag, side_open) in [("boundaries", &open.0), ("everything", &open.1)] {
                let mut swept: Vec<usize> = side_open.iter().flat_map(|&r| subtree_range(T, r)).collect();
                swept.extend(nodes.iter().copied());
                let n = if tag == "boundaries" {
                    hit_sweep(&p.b, &format!("{tag} at {w} px, {what} open"), &swept, &mut out, &mut met)
                } else {
                    hit_sweep(&p.e, &format!("{tag} at {w} px, {what} open"), &swept, &mut out, &mut met)
                };
                if tag == "boundaries" {
                    judged += n;
                }
            }
        }
    }
    println!("hit: {judged} points judged on one side over widths {WIDTHS:?}; popups opened by kind {popups:?}; allowances met {met:?}");
    assert!(judged >= 5000, "setup: only {judged} points judged");
    assert!(!popups.is_empty(), "setup: no popup opened");
    for (kind, why) in HIT_ALLOWED {
        if !met.contains(kind) {
            out.case(Rl::Hit, V::Down, Some(format!("HIT_ALLOWED lists {kind:?} ({why}), and no point was answered that way: remove the entry")));
        }
    }
    out.finish("hit");
}

/// The fields the own-box layout column fixes: every catalogue field and
/// every one of core's containers, by author id.
fn boxed_fields() -> Vec<usize> {
    let cat = T[idx("Label")].parent as usize;
    let core = idx("core");
    (0..T.len()).filter(|&k| (T[k].parent as usize == cat || T[k].parent as usize == core) && !T[k].wid.is_empty()).collect()
}

/// Every in-flow node of `f`'s subtree (a node under one that floats its
/// children is out of flow), and each arena's materialized row roots: the
/// boxes `f` laid out.
fn laid_inside<I: Invalidation>(s: &Side<I>, f: usize) -> Vec<(String, Rect)> {
    let ui = &s.h.app.ui;
    let span = subtree_range(T, f);
    let floats = |k: usize| {
        let mut i = k;
        while i != f {
            i = T[i].parent as usize;
            if ui.node(i).floats_children() {
                return true;
            }
        }
        false
    };
    let mut v = Vec::new();
    for k in span.clone().skip(1).filter(|&k| !floats(k) && !ui.node(k).floats_children()) {
        let st = s.h.states[k];
        v.push((format!("{} (offered {:?})", name(s, k), st.constraints), [st.pos.x, st.pos.y, st.pos.x + st.size.w, st.pos.y + st.size.h]));
    }
    for k in span.filter(|&k| !floats(k)) {
        let n = ui.node(k);
        if n.arena_count() == 0 || n.floats_children() {
            continue;
        }
        for row in 0..64u64 {
            let Some((rn, rs)) = n.arena_node(row, 0) else { break };
            let st = rs[0];
            v.push((format!("{} row {row} ({}) (offered {:?})", name(s, k), rn.kind_name(), st.constraints), [st.pos.x, st.pos.y, st.pos.x + st.size.w, st.pos.y + st.size.h]));
        }
    }
    // `arena_node` answers only for an arena whose rows can defer an
    // overlay (`List::DEFERS`), so core's list and repeater are read
    // through their own accessors.
    let core = &ui.ctx.content.page.content.core;
    let rows: Vec<(String, fulgurite::NodeState)> = if f == idx("core-list") {
        (0..core.list.len()).map(|k| (format!("list #core-list item {k}"), core.list.item_state(k, 0))).collect()
    } else if f == idx("core-repeat") {
        (0..2).map(|k| (format!("repeat #core-repeat row {k}"), core.rep.row_state(k))).collect()
    } else {
        Vec::new()
    };
    for (who, st) in rows {
        v.push((format!("{who} (offered {:?})", st.constraints), [st.pos.x, st.pos.y, st.pos.x + st.size.w, st.pos.y + st.size.h]));
    }
    v.retain(|(_, r)| r[2] > r[0] && r[3] > r[1]);
    v
}

/// **The own-box layout column** — M97/T97.5 (R-k-core-frame-2): every
/// catalogue field and core container given a box narrower than its
/// offer lays what it holds out inside that box (M57/B26's own-size
/// rule, `wrapper_contract.rs`'s, over the whole catalogue).
#[test]
fn layout() {
    let mut out = Out::default();
    let fields = boxed_fields();
    let mut judged = 0;
    for (w, b) in [(800u32, 200.0f32), (90, 45.0)] {
        let rules: Vec<Rule> = fields.iter().map(|&f| Rule::new(Selector::Id(T[f].wid), Patch::new().width(Length::Fixed(b)))).collect();
        let mut p = Pair::new(rules);
        each!(p, s => {
            s.h.resize(w, H);
            s.pump();
            s.pump();
        });
        fn side<I: Invalidation>(s: &Side<I>, tag: &str, fields: &[usize], w: u32, b: f32, out: &mut Out) -> usize {
            let mut n = 0;
            for &f in fields {
                let fs = s.h.states[f];
                if fs.size.w <= 0.0 {
                    continue;
                }
                n += 1;
                let edge = fs.pos.x + fs.size.w;
                let over = laid_inside(s, f).into_iter().map(|(who, r)| (who, r[2] - edge)).filter(|o| o.1 > 0.5).max_by(|a, b| a.1.total_cmp(&b.1));
                out.case(Rl::Layout, V::Resize, over.map(|(who, o)| format!("{tag}: {} at Fixed({b}) in a {w} px window ({:.1} wide): {who} ends {o:.1} px past its edge", name(s, f), fs.size.w)));
            }
            n
        }
        judged += side(&p.b, "boundaries", &fields, w, b, &mut out);
        side(&p.e, "everything", &fields, w, b, &mut out);
    }
    println!("layout: {} fields, {judged} boxes judged on one side", fields.len());
    out.finish("layout");
}

// ---- reach --------------------------------------------------------------------

/// What the frame shows, as one string: the display list, with nothing
/// hovered. Two frames that differ in it differ on screen.
fn look<I: Invalidation>(s: &mut Side<I>) -> String {
    struct Grab(String);
    impl fulgurite::display::Renderer for Grab {
        fn render_scene(&mut self, scene: fulgurite::display::Scene<'_>) {
            self.0 = format!("{:?}", scene.list.cmds);
        }
    }
    s.h.post(Event::PointerLeft);
    s.pump();
    s.pump();
    let mut g = Grab(String::new());
    s.h.render(&mut g);
    g.0
}

/// [`look`] with nothing focused, so a focus ring or a caret that an
/// input left behind is not counted as what it did.
fn look_unfocused<I: Invalidation>(s: &mut Side<I>) -> String {
    s.h.input.focus = None;
    s.h.invalidate_all();
    look(s)
}

/// Scroll the page so `i`'s middle is in the window; its press point,
/// or `None` when it cannot be brought there.
fn bring<I: Invalidation>(s: &mut Side<I>, i: usize, right: bool) -> Option<(f32, f32)> {
    let st = s.h.states[i];
    let y = (s.scroll() + st.pos.y + st.size.h / 2.0 - H as f32 / 2.0).max(0.0);
    s.scroll_to(y);
    let st = s.h.states[i];
    let x = if right { st.pos.x + st.size.w - 6.0 } else { st.pos.x + st.size.w / 2.0 };
    let y = st.pos.y + st.size.h / 2.0;
    ((0.0..W as f32).contains(&x) && (0.0..H as f32).contains(&y) && st.size.w > 12.0 && st.size.h > 0.0).then_some((x, y))
}

/// The keys a keyboard path may be: activation, and the navigation keys.
const REACH_KEYS: [Key; 10] =
    [Key::Enter, Key::Space, Key::Up, Key::Down, Key::Left, Key::Right, Key::Home, Key::End, Key::PageUp, Key::PageDown];
/// What a reach key is pressed with: alone, then with Shift, the way a
/// selection is extended (M98/T98.20: `Selectable` owns only its shifted
/// arrows, Home and End, so plain keys still walk focus).
const REACH_MODS: [Mods; 2] = [Mods::NONE, Mods::SHIFT];
/// The actions an action path may be.
const REACH_ACTIONS: [Action; 5] = [Action::Default, Action::Increment, Action::Decrement, Action::Expand, Action::Collapse];

/// **Kinds whose pointer path is decided to have no keyboard twin**, with
/// the reason (M44's pointer-only decisions; T97.0's data).
const REACH_EXEMPT: &[(&str, &str)] = &[
    ("colorpad", "a picker's popup (`Picker<KIND>`): its keyboard is its trigger's, whose arrows walk its cells and Enter chooses (M44/T44.10); the catalogue places one alone only to sweep its kind"),
    // M104/T104.0: met when a closed popup stopped taking a gap, which
    // shortened the page by one and put a press 6 px in from the
    // catalogue's right edge on the page scroller's track, not its thumb.
    ("scrollview", "a scroller's own box is its bar and its padding: a press on the track pages it, which is the pointer form of `Action::ScrollPage` (the bubble column's `SCROLLS_A_PAGE`) and of the page keys its focused content takes; a scroller is not focusable, so neither path starts at it"),
];

/// The Key cell's search on one side: focus `focusable` and try each key
/// of [`REACH_KEYS`] under each of [`REACH_MODS`]; the first that **the
/// control takes** and that changes the frame, with focus left in the
/// control or dropped (a × that closes its toast takes focus with it).
/// The control is the catalogue node `i` and the focused node's owner
/// (it, or the nearest ancestor with an author id: a toast takes the Enter
/// its × was sent), each with its parts; who took the key is the pass's
/// record, as [`Side::taken_by`] reads it for an action.
///
/// A frame change alone was not the control's (M98/T98.20): with the
/// selectable's shifted arm deleted the column stayed green, because a
/// plain Up walked focus off it to the next control, and losing focus
/// clears its selection. The walk is recorded as the focused node's take,
/// so focus leaving the control is what tells it apart.
fn reach_key<I: Invalidation>(s: &mut Side<I>, i: usize, right: bool, focusable: Option<usize>) -> Option<(Key, Mods)> {
    bring(s, i, right);
    let f = focusable?;
    let mut owner = f;
    while T[owner].wid.is_empty() && T[owner].parent != fulgurite::desc::NO_PARENT {
        owner = T[owner].parent as usize;
    }
    let (node, owned) = (subtree_range(T, i), subtree_range(T, owner));
    let mine = |n: usize| node.contains(&n) || owned.contains(&n);
    let before = look_unfocused(s);
    REACH_MODS.iter().flat_map(|&m| REACH_KEYS.iter().map(move |&k| (k, m))).find(|&(k, m)| {
        s.focus(f);
        let taker = s.key_taken_by(k, m);
        let stayed = s.h.input.focus.is_none_or(|n| mine(n as usize));
        taker.is_some_and(|n| mine(n as usize)) && stayed && look_unfocused(s) != before
    })
}

impl<I: Invalidation> Side<I> {
    /// **Press `k` with `mods` held and answer who took it**: the press
    /// through `pass::dispatch_overlaid_into`, as [`Side::taken_by`] posts an
    /// action, then the release and the modifiers' release through the
    /// host.
    fn key_taken_by(&mut self, k: Key, mods: Mods) -> Option<u32> {
        self.h.input.mods = mods;
        let ev = Event::Key { key: k, down: true };
        let mut consumed = fulgurite::pass::Consumed::default();
        let mark = consumed.mark();
        let h = &mut self.h;
        let _ = fulgurite::pass::dispatch_overlaid_into(&mut h.app, &h.styles, &mut h.states, &mut h.input, &h.driver.overlays, &ev, &mut consumed);
        let taker = consumed.taker_since(mark);
        h.invalidate_all();
        self.pump();
        self.h.post(Event::Key { key: k, down: false });
        self.pump();
        self.h.input.mods = Mods::NONE;
        self.h.invalidate_all();
        self.pump();
        self.pump();
        taker
    }
}

/// **Kinds with a keyboard path and no action path, by design**, with the
/// reason (M98/T98.20). The Act cell is held *red* for each: an action
/// that starts changing the frame makes the entry stale, and a stale
/// entry fails, so the reason stays what happens (rule 1 of the plan).
const REACH_ACT_EXEMPT: &[(&str, &str)] = &[(
    "selectable",
    "a reader selects text with the keys it sends (Shift and the arrows, Home and End, which the Key cell holds) and copies with Ctrl+C; the core's `Action` has no selection variant, and no action of the column selects, which this entry holds",
)];

/// **Reach** — M97/T97.0's column, built for T97.7 (R-k-widgets-other-5):
/// a control with a pointer path has a keyboard and an action path.
///
/// A member is a press point (each catalogue node's middle, and 6 px in
/// from its right edge, where a ×, a clear or a remove sits) whose press
/// and release are handled and change the frame, read with nothing
/// focused and nothing hovered. For each, from a fresh pair:
/// - **Key**: the focusable node at the press (the hit, or its nearest
///   focusable ancestor), focused, then some key of [`REACH_KEYS`], alone
///   or with Shift ([`REACH_MODS`]), is taken by the control, leaves focus
///   in it (or nowhere) and changes the frame ([`reach_key`], M98/T98.20);
/// - **ActDefault**: some action of [`REACH_ACTIONS`] posted to that node
///   (or to the hit, when nothing there is focusable) changes the frame.
#[test]
fn reach() {
    let mut out = Out::default();
    let base = Pair::new(vec![]);
    let span: Vec<usize> = catalogue_span().filter(|&i| base.b.h.states[i].size.w > 0.0).collect();
    drop(base);
    let (mut probed, mut members) = (0, 0);
    let mut seen = std::collections::BTreeSet::new();
    for &i in &span {
        for right in [false, true] {
            // Discover on one side.
            let mut d: Side<Boundaries<256>> = Side::new(sheet(vec![]));
            let Some((x, y)) = bring(&mut d, i, right) else { continue };
            let Some(hit) = d.h.probe(x, y).map(|h| h.node as usize) else { continue };
            if !seen.insert((hit, right)) {
                continue;
            }
            probed += 1;
            let before = look_unfocused(&mut d);
            let down = d.ev(Event::down(x, y));
            let up = d.ev(Event::up(x, y));
            if !(down || up) || look_unfocused(&mut d) == before {
                continue;
            }
            let kind = d.h.app.ui.node(hit).kind_name();
            let who = format!("{} #{} (node {hit}, pressed at {})", kind, T[i].wid, if right { "its right edge" } else { "its middle" });
            if let Some((_, why)) = REACH_EXEMPT.iter().find(|(k, _)| *k == kind) {
                println!("  exempt: {who}: {why}");
                continue;
            }
            members += 1;
            let mut f = hit;
            while !T[f].is_focusable() && T[f].parent != fulgurite::desc::NO_PARENT {
                f = T[f].parent as usize;
            }
            let focusable = T[f].is_focusable().then_some(f);
            // The keyboard path.
            let mut p = Pair::new(vec![]);
            let keyed = (reach_key(&mut p.b, i, right, focusable), reach_key(&mut p.e, i, right, focusable));
            for (side, k) in [("boundaries", keyed.0), ("everything", keyed.1)] {
                out.case(Rl::Reach, V::Key, k.is_none().then(|| match focusable {
                    None => format!("{side}: {who}: no focusable node at the press"),
                    Some(f) => format!("{side}: {who}: focused node {f}, no key of {REACH_KEYS:?}, alone or with Shift, was taken by the control and changed the frame"),
                }));
            }
            // The action path.
            let target = focusable.unwrap_or(hit);
            let mut p = Pair::new(vec![]);
            let acted = each!(p, s => {
                bring(s, i, right);
                let before = look_unfocused(s);
                REACH_ACTIONS.iter().find(|&&a| {
                    s.ev(Event::Action { node: target as u32, action: a });
                    look_unfocused(s) != before
                }).copied()
            });
            let act_exempt = REACH_ACT_EXEMPT.iter().find(|(k, _)| *k == kind);
            for (side, a) in [("boundaries", acted.0), ("everything", acted.1)] {
                let fail = match act_exempt {
                    Some((_, why)) if a.is_none() => {
                        println!("  act exempt: {side}: {who}: {why}");
                        None
                    }
                    Some(_) => Some(format!("{side}: {who}: REACH_ACT_EXEMPT lists {kind:?}, and {a:?} on node {target} changed the frame: remove the entry")),
                    None => a.is_none().then(|| format!("{side}: {who}: no action of {REACH_ACTIONS:?} on node {target} changed the frame")),
                };
                out.case(Rl::Reach, V::ActDefault, fail);
            }
        }
    }
    println!("reach: {probed} press points probed, {members} members (pressed, handled, the frame changed)");
    assert!(members >= 10, "setup: only {members} members");
    out.finish("reach");
}


// ---- a release always has its cancel -----------------------------------------

/// **Kinds whose release acts with no press of its own**, by design, with
/// the reason: a release over them changes the frame whatever came
/// before it, so a cancelled gesture's release cannot be told from a
/// stray one there (the control run below finds them; an entry that no
/// longer acts is a failure, so the list cannot go stale).
const RELEASE_ACTS: &[(&str, &str)] = &[
    ("colorpad", "a picker's pad chooses on the release, the way every menu commits, and takes no press (`pick.rs`, T27.9); a cancel has nothing to undo"),
    ("colorpicker", PICKER_TOGGLES),
    ("datepicker", PICKER_TOGGLES),
    ("timepicker", PICKER_TOGGLES),
    ("filepicker", PICKER_TOGGLES),
];
const PICKER_TOGGLES: &str = "a picker's trigger toggles its pad on the release and the press holds nothing (`pick.rs`, M57/B16); a cancel has nothing to undo";

/// **Members the cancel sweep files, still open**: a text their failures
/// carry and the finding. Each must still be red; its fix removes it.
const CANCEL_KNOWN: &[(&str, &str)] = &[];

/// The drags a cancel sweep makes from a press point: a short one inside
/// the box (a quarter of it, at most 40 px each way), a long one down
/// (150 px, past `PullToRefresh`'s 64 px threshold at half rate, M57/B40),
/// and one that goes 40 px away and comes back, so a release lands where
/// the press did (a latch such as a ×'s, R-j-close-3 and -4).
#[derive(Clone, Copy, Debug)]
enum Drag {
    Short,
    Long,
    Back,
}

/// **Where a cancel sweep presses** (M98/T98.17): the node's middle; 6 px
/// in from its right edge, where a ×, a clear or a remove sits; and 3 px
/// in from its right edge at its top, middle and bottom, where a
/// scrollbar's thumb sits. The 6 px point lands beside a 3 px bar, never on
/// it (M97 §7), so before the thumb points no drag of a scrollbar began and
/// a cancel arm deleted from one stayed green (R-m-gates-1).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum At {
    Middle,
    Right,
    ThumbTop,
    ThumbMiddle,
    ThumbBottom,
}

impl At {
    const ALL: [At; 5] = [At::Middle, At::Right, At::ThumbTop, At::ThumbMiddle, At::ThumbBottom];
}

/// `at`'s point in `i`'s box, once `i` is brought into the window.
fn bring_at<I: Invalidation>(s: &mut Side<I>, i: usize, at: At) -> Option<(f32, f32)> {
    let (x, y) = bring(s, i, at == At::Right)?;
    let st = s.h.states[i];
    let (tx, top, bottom) = (st.pos.x + st.size.w - 3.0, st.pos.y + 3.0f32.min(st.size.h / 2.0), st.pos.y + (st.size.h - 3.0).max(st.size.h / 2.0));
    Some(match at {
        At::Middle | At::Right => (x, y),
        At::ThumbTop => (tx, top),
        At::ThumbMiddle => (tx, y),
        At::ThumbBottom => (tx, bottom),
    })
}

/// The press point and where the drag ends, once `i` is brought into the
/// window.
fn cancel_points<I: Invalidation>(s: &mut Side<I>, i: usize, at: At, drag: Drag) -> Option<((f32, f32), (f32, f32))> {
    let (x, y) = bring_at(s, i, at)?;
    let st = s.h.states[i];
    let to = match drag {
        Drag::Short => (x + (st.size.w / 4.0).min(40.0), y + (st.size.h / 4.0).min(40.0)),
        Drag::Long => (x, (y + 150.0).min(H as f32 - 1.0)),
        Drag::Back => (x, y),
    };
    Some(((x, y), to))
}

/// **The third leg's press point**: another point inside `i`'s box, so the
/// press gives the same node the pointer again: 60% in from its left (a
/// grid's second column, a press that moves its active cell) and three
/// quarters down (its body, under its header), or a quarter down for a
/// press that was at the middle.
fn third_point(st: &fulgurite::NodeState, at: At) -> (f32, f32) {
    let down = if at == At::Middle { 0.25 } else { 0.75 };
    (st.pos.x + st.size.w * 0.6, st.pos.y + st.size.h * down)
}

/// The cancel sweep's sheet: the page's, and boxes that give each
/// gesture a place to happen. A `PullToRefresh` offered no height lays
/// out at none, and a scroller whose content fits draws no thumb to grab,
/// so without these the sweep could not reach the pull, nor either
/// scrollbar's drag.
fn cancel_extra() -> Vec<Rule> {
    vec![
        Rule::new(Selector::Id("PullToRefresh"), Patch::new().height(Length::Fixed(120.0))),
        Rule::new(Selector::Id("ScrollView"), Patch::new().height(Length::Fixed(12.0)).width(Length::Fixed(300.0))),
        Rule::new(Selector::Id("DataGrid"), Patch::new().height(Length::Fixed(70.0)).width(Length::Fixed(300.0))),
    ]
}

fn cancel_sheet() -> &'static [Rule] {
    sheet(cancel_extra())
}

/// What one run of the cancel sweep shows: the frame, unfocused, and how
/// many catalogue handlers ran (compared); and, for the setup, the node
/// that took the press when a move under its capture was handled (a drag
/// began), and the node that took the third leg's press (not compared).
#[derive(Debug)]
struct CancelRun {
    look: (String, u32),
    began: Option<u32>,
    third: Option<u32>,
}

/// One run of the cancel sweep on `s`: press at `at`, drag to `to`,
/// cancel there, and release there when `release`; then **a third leg**
/// (M98/T98.17): a fresh press at another point inside the same node's
/// box ([`third_point`]) and a move from it. A receiver that ignored the
/// cancel and is never released still holds its gesture, and the third
/// leg's move drives it; the run with the release let it go. `press`
/// false is the control: the pointer only moves to `to` and the release,
/// if any, follows, with no third leg, so a release that acts alone is
/// visible.
fn cancel_run<I: Invalidation>(s: &mut Side<I>, i: usize, at: At, drag: Drag, press: bool, release: bool) -> Option<CancelRun> {
    let ((x, y), to) = cancel_points(s, i, at, drag)?;
    let ran = RAN.with(|r| r.get());
    let via = match drag {
        Drag::Back => (x + 40.0, y + 40.0),
        _ => ((x + to.0) / 2.0, (y + to.1) / 2.0),
    };
    let (mut began, mut third) = (None, None);
    if press {
        s.ev(Event::down(x, y));
        let took = s.h.input.capture;
        let moved = s.ev(Event::PointerMove { x: via.0, y: via.1 });
        if moved {
            began = took;
        }
        s.ev(Event::PointerMove { x: to.0, y: to.1 });
        s.ev(Event::PointerCancel { x: to.0, y: to.1 });
    } else {
        s.ev(Event::PointerMove { x: to.0, y: to.1 });
    }
    if release {
        s.ev(Event::up(to.0, to.1));
    }
    if press {
        let st = s.h.states[i];
        let q = third_point(&st, at);
        s.ev(Event::down(q.0, q.1));
        third = s.h.input.capture;
        s.ev(Event::PointerMove { x: q.0 + (st.size.w / 8.0).min(10.0), y: q.1 + (st.size.h / 8.0).min(10.0) });
    }
    let ran = RAN.with(|r| r.get()) - ran;
    Some(CancelRun { look: (look_unfocused(s), ran), began, third })
}

/// **A release always has its cancel** — M97/T97.10
/// (`docs/plan-review-fixes-a24949d4.md`, R-k-gates-3).
///
/// `Event::PointerCancel` ends a gesture and activates nothing (M44/T44.4):
/// the pass clears the press and tells the capture holder, which may keep
/// drag state of its own. A receiver that keeps it acts on the next
/// release that reaches it as if the gesture had finished (R-j-critic-2: a
/// cancelled pull refreshed on the next tap). So, for every catalogue node
/// with a box, under both strategies: press it at each of [`At`]'s points
/// (its middle, 6 px in from its right edge, and 3 px in at the top,
/// middle and bottom, where a scrollbar's thumb sits), drag a quarter of
/// its box (at most 40 px each way), 150 px down, or away and back,
/// cancel, then release where the drag ended, and then **a third leg**: a
/// fresh press at another point inside the same node's box
/// ([`third_point`]) and a move. The frame (read unfocused, as the reach
/// column reads it) and the catalogue handlers that ran must equal a run
/// that pressed, dragged, cancelled **and never released** before the
/// same third leg. Not a run that never pressed: a press legitimately
/// moves focus and places a caret.
///
/// **Why the third leg** (M98/T98.17, R-m-gates-1): a receiver that
/// ignores the cancel lets go of its drag on the release anyway, so the
/// two runs agreed until something later read the drag. With the thumb
/// points and the third leg, deleting `DataGrid`'s cancel arm is red; it
/// was green at 222 cases before. The setup is asserted: a drag began on
/// a `DataGrid` and a `ScrollView` from a thumb point, and a third press
/// went back to a `DataGrid` holding one.
///
/// The control is the same pair with the pointer only moved there (no
/// press): where a release changes the frame by itself, a cancel's
/// release cannot be told from it, and the kind must be in
/// [`RELEASE_ACTS`] with its reason.
///
/// This replaces the pointer-cancel scan's `// cancel: <Type>` marker
/// (`tools/source-index/tests/pointer_cancel.rs`, M98/T98.13) for the
/// catalogue receivers it reaches (the markers below). It does not reach
/// a `Toast`'s ×, which takes a press and no drag, nor receivers no
/// catalogue widget holds (`fulgurite::drag::Drag`, `gesture.rs`), M97 Q9:
/// those keep their cases in `fulgurite-shell/tests/pointer_cancel.rs` and
/// `fulgurite/tests/drag.rs`. Prints the nodes judged, the ones the
/// control set aside, where a drag began, and the failures (bound 0).
#[test]
fn cancel() {
    let base: Side<Boundaries<256>> = Side::new(cancel_sheet());
    let span: Vec<usize> = catalogue_span().filter(|&i| base.h.states[i].size.w > 0.0 && base.h.states[i].size.h > 0.0).collect();
    for wid in DRAGGED {
        let st = base.h.states[idx(wid)];
        assert!(st.size.h > 0.0, "setup: #{wid} has no box ({:?})", st.size);
    }
    drop(base);
    let (mut judged, mut acts, mut bad) = (0usize, std::collections::BTreeMap::<&str, usize>::new(), Vec::new());
    // Which kinds a drag began on, and from which press point; and the
    // cases whose third press went back to the node it meant.
    let mut began = std::collections::BTreeMap::<&str, std::collections::BTreeSet<At>>::new();
    let (mut third_same, mut third_drag) = (0usize, std::collections::BTreeMap::<&str, usize>::new());
    let mut seen = std::collections::BTreeSet::new();
    for &i in &span {
        for at in At::ALL {
            for drag in [Drag::Short, Drag::Long, Drag::Back] {
                // One case per node under the press and under the release,
                // so a container whose middle is a child's is not the
                // child's case again.
                let mut d: Side<Boundaries<256>> = Side::new(cancel_sheet());
                let Some(((x, y), to)) = cancel_points(&mut d, i, at, drag) else { continue };
                let (Some(hit), Some(under)) = (d.h.probe(x, y).map(|h| h.node as usize), d.h.probe(to.0, to.1).map(|h| h.node as usize)) else { continue };
                if !seen.insert((hit, under, drag as u8, at >= At::ThumbTop)) {
                    continue;
                }
                let (kind, released_on) = (d.h.app.ui.node(hit).kind_name(), d.h.app.ui.node(under).kind_name());
                drop(d);
                let who = format!("{kind} #{} (node {i}, pressed at node {hit} at {at:?}, {drag:?} drag to node {under} {released_on})", T[i].wid);
                // The control: does a release there act with no press?
                let mut p = Pair::new(cancel_extra());
                let control_up = each!(p, s => cancel_run(s, i, at, drag, false, true).map(|r| r.look));
                let mut p = Pair::new(cancel_extra());
                let control_none = each!(p, s => cancel_run(s, i, at, drag, false, false).map(|r| r.look));
                if control_up != control_none {
                    *acts.entry(released_on).or_default() += 1;
                    if !RELEASE_ACTS.iter().any(|(k, _)| *k == released_on) {
                        bad.push(format!("{who}: a release with no press changes the frame over {released_on}; list the kind in RELEASE_ACTS with the reason, or fix it"));
                    }
                    continue;
                }
                let mut p = Pair::new(cancel_extra());
                let released = each!(p, s => cancel_run(s, i, at, drag, true, true));
                let mut p = Pair::new(cancel_extra());
                let kept = each!(p, s => cancel_run(s, i, at, drag, true, false));
                judged += 1;
                let name = |n: u32| p.b.h.app.ui.node(n as usize).kind_name();
                if let Some(Some(n)) = kept.0.as_ref().map(|r| r.began) {
                    began.entry(name(n)).or_default().insert(at);
                    // The third press went back to the node that held the
                    // drag: the leg that can show a drag kept through a
                    // cancel happened.
                    if kept.0.as_ref().and_then(|r| r.third) == Some(n) {
                        *third_drag.entry(name(n)).or_default() += 1;
                    }
                }
                if kept.0.as_ref().and_then(|r| r.third).is_some_and(|n| n as usize == i || n as usize == hit) {
                    third_same += 1;
                }
                for (side, r, k) in [("boundaries", &released.0, &kept.0), ("everything", &released.1, &kept.1)] {
                    let (r, k) = (r.as_ref().map(|r| &r.look), k.as_ref().map(|k| &k.look));
                    if r != k {
                        let ran = (r.map(|r| r.1), k.map(|k| k.1));
                        bad.push(format!("{side}: {who}: a release after a cancel changed the frame (handlers ran {:?} released, {:?} not): it kept its gesture through the cancel", ran.0, ran.1));
                    }
                }
            }
        }
    }
    for (text, id) in CANCEL_KNOWN {
        let n = bad.iter().filter(|b| b.contains(text)).count();
        println!("  known {id} ({text:?}): {n} failures");
        if n == 0 {
            bad.push(format!("known member {id} ({text:?}) is green now: remove it from CANCEL_KNOWN"));
        }
    }
    bad.retain(|b| !CANCEL_KNOWN.iter().any(|(text, _)| b.contains(text)) || b.starts_with("known member"));
    for (k, why) in RELEASE_ACTS {
        if !acts.contains_key(k) {
            bad.push(format!("RELEASE_ACTS lists {k:?} ({why}), and no release over it acts alone: remove it"));
        }
    }
    println!("cancel: {judged} cases judged (a node pressed at {:?}, dragged short, long or away and back, cancelled, released, pressed again inside it), set aside where a release acts alone: {acts:?}; failures {} (bound 0)", At::ALL, bad.len());
    println!("cancel: a drag began on {began:?}; a third press went back to the node that held the drag in {third_drag:?}, to the node pressed in {third_same} cases");
    for b in &bad {
        println!("  {b}");
    }
    assert!(judged >= 60, "setup: only {judged} cases judged");
    // The setup: the scrollbars' drags began from a thumb point, and the
    // third leg pressed the node holding the drag again, so a cancel arm
    // deleted from either can show.
    // cancel: DataGrid
    // cancel: ScrollView
    for kind in ["datagrid", "scrollview"] {
        let from = began.get(kind);
        assert!(from.is_some_and(|f| f.iter().any(|a| matches!(a, At::ThumbTop | At::ThumbMiddle | At::ThumbBottom))), "setup: no drag began on a {kind} from a thumb point ({from:?})");
    }
    assert!(third_drag.get("datagrid").is_some_and(|&n| n > 0), "setup: no third press went back to a datagrid holding a drag ({third_drag:?})");
    assert!(bad.is_empty(), "cancel: {bad:#?}");
}

/// The catalogue nodes the cancel sweep's sheet gives a box to drag in.
const DRAGGED: [&str; 3] = ["PullToRefresh", "ScrollView", "DataGrid"];

// ---- a release is judged where it lands -------------------------------------

/// **The two drags off a press point**, one axis each (M98/T98.3): a
/// receiver that judges its release on one axis only is red on the drag
/// along the other.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Off {
    /// Straight down (or up, with no room below), x unchanged.
    Vertical,
    /// Straight right (or left, with no room to the right), y unchanged.
    Horizontal,
}

/// **Kinds whose release acts off the pressed node by design**, with the
/// reason, keyed by the pressed node's kind. An entry no drag finds acting
/// is a failure, so the list cannot go stale.
const RELEASE_OFF_ACTS: &[(&str, &str)] = &[(
    "videotrack",
    "a seek bar is a drag: its release seeks to where the drag reached, clamped to the track, wherever the pointer is, as a slider's does; a cancel drops the preview and seeks nothing (M96/T96.4)",
)];

/// A point in the window.
type Pt = (f32, f32);

/// The press point (`right`: 6 px in from the right edge, where a ×, a
/// clear or a scrollbar sits), the node it hits, and the point `off`
/// reaches: 8 px past the farther edge of both `i`'s box and the hit
/// node's, along one axis only.
fn off_points<I: Invalidation>(s: &mut Side<I>, i: usize, right: bool, off: Off) -> Option<(Pt, Pt, usize)> {
    let (x, y) = bring(s, i, right)?;
    let hit = s.h.probe(x, y)?.node as usize;
    let rect = |n: usize| {
        let st = s.h.states[n];
        [st.pos.x, st.pos.y, st.pos.x + st.size.w, st.pos.y + st.size.h]
    };
    let (a, b) = (rect(i), rect(hit));
    let to = match off {
        Off::Vertical => {
            let (below, above) = (a[3].max(b[3]) + 8.0, a[1].min(b[1]) - 8.0);
            if below < H as f32 {
                (x, below)
            } else if above >= 0.0 {
                (x, above)
            } else {
                return None;
            }
        }
        Off::Horizontal => {
            let (rt, lt) = (a[2].max(b[2]) + 8.0, a[0].min(b[0]) - 8.0);
            if rt < W as f32 {
                (rt, y)
            } else if lt >= 0.0 {
                (lt, y)
            } else {
                return None;
            }
        }
    };
    Some(((x, y), to, hit))
}

/// One run: press at `i`'s point, drag off along `off`, then release
/// there (`end` `Some(true)`), cancel there (`Some(false)`), or, with no
/// press, only move there and release (`None`, the control). What the
/// frame then shows, unfocused, and how many catalogue handlers ran.
fn off_run<I: Invalidation>(s: &mut Side<I>, i: usize, right: bool, off: Off, end: Option<bool>) -> Option<(String, u32)> {
    let ((x, y), to, _) = off_points(s, i, right, off)?;
    let ran = RAN.with(|r| r.get());
    match end {
        Some(release) => {
            s.ev(Event::down(x, y));
            s.ev(Event::PointerMove { x: (x + to.0) / 2.0, y: (y + to.1) / 2.0 });
            s.ev(Event::PointerMove { x: to.0, y: to.1 });
            if release {
                s.ev(Event::up(to.0, to.1));
            } else {
                s.ev(Event::PointerCancel { x: to.0, y: to.1 });
            }
        }
        None => {
            s.ev(Event::PointerMove { x: to.0, y: to.1 });
            s.ev(Event::up(to.0, to.1));
        }
    }
    let ran = RAN.with(|r| r.get()) - ran;
    Some((look_unfocused(s), ran))
}

/// **A release is judged where it lands** — M98/T98.3
/// (`docs/plan-review-fixes-f0cbf519.md`, R-m-widgets-other-1).
///
/// A press, a drag off the pressed node, and a release there must do
/// what a cancel there does: nothing a click would. The pass's press
/// latch holds that for an ordinary control (the release goes to what is
/// under it); a receiver that captured the pointer gets its release
/// wherever it lands, and must judge it itself. So, for every catalogue
/// node with a box, under both strategies: press its middle and 6 px in
/// from its right edge, drag **vertically only** and, separately,
/// **horizontally only** to 8 px past both its box and the pressed node's
/// ([`off_points`]), then release, against the same run cancelled. A
/// receiver that tests only one coordinate, or one bound, is red on the
/// drag along the other. Where a release with no press acts over the
/// point it lands on (the control), the case is set aside and counted,
/// as the cancel sweep does. The sheet is the cancel sweep's, which gives
/// each gesture a box.
#[test]
fn drag_off() {
    let mut out = Out::default();
    let base: Side<Boundaries<256>> = Side::new(cancel_sheet());
    let span: Vec<usize> = catalogue_span().filter(|&i| base.h.states[i].size.w > 0.0 && base.h.states[i].size.h > 0.0).collect();
    drop(base);
    let (mut judged, mut aside, mut by_design) = (0usize, BTreeMap::<String, usize>::new(), BTreeMap::<&str, usize>::new());
    let mut seen = std::collections::BTreeSet::new();
    for &i in &span {
        for right in [false, true] {
            for off in [Off::Vertical, Off::Horizontal] {
                let mut d: Side<Boundaries<256>> = Side::new(cancel_sheet());
                let Some(((_, _), to, hit)) = off_points(&mut d, i, right, off) else { continue };
                let under = d.h.probe(to.0, to.1).map(|h| h.node as usize);
                if !seen.insert((hit, under, off)) {
                    continue;
                }
                let kind = d.h.app.ui.node(hit).kind_name();
                let under_kind = under.map_or("nothing", |u| d.h.app.ui.node(u).kind_name());
                drop(d);
                let who = format!("{kind} #{} (node {i}, pressed at node {hit}, {off:?} drag to {to:?} over {under_kind})", T[i].wid);
                let mut p = Pair::new(cancel_extra());
                let control = each!(p, s => off_run(s, i, right, off, None));
                let mut p = Pair::new(cancel_extra());
                let none = each!(p, s => off_points(s, i, right, off).map(|_| (look_unfocused(s), 0)));
                if control != none {
                    *aside.entry(under_kind.to_string()).or_default() += 1;
                    continue;
                }
                let mut p = Pair::new(cancel_extra());
                let released = each!(p, s => off_run(s, i, right, off, Some(true)));
                let mut p = Pair::new(cancel_extra());
                let cancelled = each!(p, s => off_run(s, i, right, off, Some(false)));
                judged += 1;
                for (side, r, c) in [("boundaries", &released.0, &cancelled.0), ("everything", &released.1, &cancelled.1)] {
                    let differs = r != c;
                    if differs && RELEASE_OFF_ACTS.iter().any(|(k, _)| *k == kind) {
                        *by_design.entry(kind).or_default() += 1;
                        continue;
                    }
                    out.case(
                        Rl::DragOff,
                        V::Up,
                        differs.then(|| {
                            let ran = (r.as_ref().map(|r| r.1), c.as_ref().map(|c| c.1));
                            format!("{side}: {who}: a release off the pressed node did what a cancel there does not (handlers ran {:?} released, {:?} cancelled)", ran.0, ran.1)
                        }),
                    );
                }
            }
        }
    }
    let mut stale = Vec::new();
    for (k, why) in RELEASE_OFF_ACTS {
        if !by_design.contains_key(k) {
            stale.push(format!("RELEASE_OFF_ACTS lists {k:?} ({why}), and no release off it acts: remove it"));
        }
    }
    println!("drag_off: {judged} cases judged (a node pressed at its middle or right edge, dragged off along one axis, released against cancelled); set aside where a release with no press acts: {aside:?}; acting by design: {by_design:?}");
    assert!(stale.is_empty(), "{stale:#?}");
    assert!(judged >= 60, "setup: only {judged} cases judged");
    out.finish("drag_off");
}

// ---- consumed -----------------------------------------------------------------

impl<I: Invalidation> Side<I> {
    /// **A wheel at `(x, y)` and who took it**, through
    /// `pass::dispatch_overlaid_into`, as [`Side::key_taken_by`] presses a
    /// key.
    fn wheel_taken_by(&mut self, x: f32, y: f32, dy: f32) -> Option<u32> {
        let ev = Event::Scroll { x, y, dx: fulgurite::Pan::ZERO, dy };
        let mut consumed = fulgurite::pass::Consumed::default();
        let mark = consumed.mark();
        let h = &mut self.h;
        let _ = fulgurite::pass::dispatch_overlaid_into(&mut h.app, &h.styles, &mut h.states, &mut h.input, &h.driver.overlays, &ev, &mut consumed);
        let taker = consumed.taker_since(mark);
        h.invalidate_all();
        self.pump();
        self.pump();
        taker
    }
}

/// The wheels each point is given: down a little, down past any end, down
/// once more at the end, then the same back up.
const WHEELS: [f32; 6] = [-40.0, -4000.0, -40.0, 40.0, 4000.0, 40.0];
/// The page requests each field is sent, the same way.
const PAGES: [i8; 6] = [1, 1, 1, -1, -1, -1];

/// Judge one input: if a node took it, the frame changed.
fn took_and_moved<I: Invalidation>(s: &mut Side<I>, out: &mut Out, v: V, what: &str, input: &mut dyn FnMut(&mut Side<I>) -> Option<u32>) -> bool {
    let before = look(s);
    let taker = input(s);
    let after = look(s);
    let fail = taker.filter(|_| before == after).map(|t| format!("{what}: taken by {} and the frame did not change", name(s, t as usize)));
    out.case(Rl::Consumed, v, fail);
    taker.is_some()
}

/// **The consumed column** — M99/T99.27 (R-n-core-1): **a scroller that
/// takes a wheel or a page request moved its offset**, so the frame
/// changed; one with nothing to move declines, and the scroller outside
/// gets the gesture. Judged against the frame (the display list,
/// [`look`]), not against the scroller's own answer about its offset.
///
/// Two parts, on both strategies:
///
/// - **every field pointed at**: each catalogue field and core container
///   brought into the window, given [`WHEELS`] at its middle and [`PAGES`]
///   as `Action::ScrollPage` aimed at it. Whoever takes one (the field, a
///   part, or the page's scroller it bubbled to) must have changed the
///   frame. The members are what the sweep finds taking a wheel, printed.
/// - **after content shrinks below the viewport**, the case R-n-core-1
///   needed: a `Repeat` (core's) and a `ScrollView` (the catalogue's),
///   each scrolled to its end, then shrunk, the setup asserted per member
///   and printed (the content's extent below the viewport after the
///   shrink, the offset before), then wheeled both ways. `Repeat` keeps
///   its raw offset past the end on purpose (T27.10), and its wheel arm
///   compared with the raw offset: the first wheel after the shrink was
///   taken with nothing moved.
#[test]
fn consumed() {
    let mut out = Out::default();
    let mut p = Pair::new(vec![Rule::new(Selector::Id("ScrollView"), Patch::new().height(Length::Fixed(30.0)))]);
    // Each floor given something to scroll: the catalogue's repeater holds
    // two rows in its 60 px and its scroller one line, so as built neither
    // can take a wheel (this test's floor assertion found it so).
    each!(p, s => {
        s.h.app.ui.ctx.content.page.content.core.rep.count = 40;
        s.h.app.ui.ctx.content.page.content.cat.scroll.content = Label::new((0..12).map(|k| format!("line {k}")).collect::<Vec<_>>().join("\n"));
        s.h.invalidate_all();
        s.pump();
        s.pump();
    });
    let fields = boxed_fields();
    let mut takers: BTreeMap<String, usize> = BTreeMap::new();
    let mut pointed = 0;
    for &f in &fields {
        for side in 0..2 {
            fn one<I: Invalidation>(s: &mut Side<I>, f: usize, out: &mut Out, takers: &mut BTreeMap<String, usize>) -> bool {
                let Some((x, y)) = bring(s, f, false) else { return false };
                for dy in WHEELS {
                    let what = format!("{}: a wheel of {dy} at ({x:.0}, {y:.0})", name(s, f));
                    let mut t = None;
                    took_and_moved(s, out, V::Wheel, &what, &mut |s| {
                        t = s.wheel_taken_by(x, y, dy);
                        t
                    });
                    if let Some(t) = t {
                        *takers.entry(name(s, t as usize)).or_default() += 1;
                    }
                }
                for dy in PAGES {
                    let what = format!("{}: ScrollPage {{ dy: {dy} }}", name(s, f));
                    took_and_moved(s, out, V::Act(ActionKind::ScrollPage), &what, &mut |s| s.taken_by(f, Action::ScrollPage { dx: 0, dy }).0);
                }
                true
            }
            let ok = if side == 0 { one(&mut p.b, f, &mut out, &mut takers) } else { one(&mut p.e, f, &mut out, &mut takers) };
            pointed += usize::from(ok && side == 0);
        }
    }
    println!("consumed: {} fields, {pointed} pointed at; wheels taken by {takers:?}", fields.len());
    assert!(pointed >= 50, "setup: only {pointed} fields could be pointed at");
    for floor in ["repeat #core-repeat", "scrollview #ScrollView", "scrollview #page"] {
        assert!(takers.contains_key(floor), "setup: no wheel was taken by {floor}, the column's floor");
    }

    // ---- after a shrink ----
    let rep = idx("core-repeat");
    let sv = idx("ScrollView");
    let mut shrunk = 0;
    for side in 0..2 {
        fn shrink<I: Invalidation>(s: &mut Side<I>, rep: usize, sv: usize, out: &mut Out) -> usize {
            let mut n = 0;
            // A `Repeat`: forty rows in its 60 px, scrolled to the end, then one.
            s.h.app.ui.ctx.content.page.content.core.rep.count = 40;
            s.h.invalidate_all();
            s.pump();
            s.pump();
            if let Some((x, y)) = bring(s, rep, false) {
                s.wheel_taken_by(x, y, -4000.0);
                let raw = s.h.app.ui.ctx.content.page.content.core.rep.scroll;
                s.h.app.ui.ctx.content.page.content.core.rep.count = 1;
                s.h.invalidate_all();
                s.pump();
                s.pump();
                let r = &s.h.app.ui.ctx.content.page.content.core.rep;
                let (content, view, kept) = (r.count as f32 * r.item_extent, r.viewport(), r.scroll);
                println!("consumed: shrunk {}: offset {raw} at the end of 40 rows, then {content} px of content in a {view} px viewport, raw offset {kept}", name(s, rep));
                assert!(raw > 0.0 && content < view && kept > r.max_scroll(view), "setup: {} did not shrink below its viewport with its offset past the end", name(s, rep));
                if let Some((x, y)) = bring(s, rep, false) {
                    for dy in [-40.0, 40.0] {
                        let what = format!("{} shrunk to 1 row: a wheel of {dy}", name(s, rep));
                        took_and_moved(s, out, V::Wheel, &what, &mut |s| s.wheel_taken_by(x, y, dy));
                    }
                    n += 1;
                }
            }
            // A `ScrollView`: twelve lines in its 30 px, scrolled to the end, then one.
            s.h.app.ui.ctx.content.page.content.cat.scroll.content = Label::new((0..12).map(|k| format!("line {k}")).collect::<Vec<_>>().join("\n"));
            s.h.invalidate_all();
            s.pump();
            s.pump();
            if let Some((x, y)) = bring(s, sv, false) {
                let tall = s.h.states[sv + 1].size.h;
                s.wheel_taken_by(x, y, -4000.0);
                let raw = s.h.app.ui.ctx.content.page.content.cat.scroll.scroll;
                s.h.app.ui.ctx.content.page.content.cat.scroll.content = Label::new("one".into());
                s.h.invalidate_all();
                s.pump();
                s.pump();
                let (content, view) = (s.h.states[sv + 1].size.h, s.h.states[sv].size.h);
                println!("consumed: shrunk {}: {tall} px of content scrolled to {raw}, then {content} px in a {view} px viewport", name(s, sv));
                assert!(tall > view && raw > 0.0 && content <= view, "setup: {} did not shrink to fit its viewport from its end", name(s, sv));
                if let Some((x, y)) = bring(s, sv, false) {
                    for dy in [-40.0, 40.0] {
                        let what = format!("{} shrunk to one line: a wheel of {dy}", name(s, sv));
                        took_and_moved(s, out, V::Wheel, &what, &mut |s| s.wheel_taken_by(x, y, dy));
                    }
                    n += 1;
                }
            }
            n
        }
        shrunk += if side == 0 { shrink(&mut p.b, rep, sv, &mut out) } else { shrink(&mut p.e, rep, sv, &mut out) };
    }
    println!("consumed: {shrunk} shrunk members judged on both sides (floor 4: a Repeat and a ScrollView, each strategy)");
    assert!(shrunk >= 4, "setup: only {shrunk} shrunk members were judged");
    out.finish("consumed");
}
