//! Frame entry points.
//!
//! Thin wrappers over the recursive `Widget` methods, kept as named
//! functions so hosts, tests and benchmarks have one obvious way in.
//! The flat iterative passes they replaced are recorded in
//! `docs/results-traversal.md`.
//!
//! **The modal trap.** Every walk that starts inside an open modal ends
//! at its root ([`modal_span`], M98/T98.1), and every focus walk is handed
//! a [`FocusScope`], which only [`scope_of`] (from the trap) and
//! [`FocusScope::subtree`] (an overlay's own nodes) construct, so a walk
//! over the whole table while a modal is open cannot be written by
//! omission (M100/T100.0, R-o-core-frame-1): `dispatch_at`'s own Tab walk
//! was the one left outside the trap, and any topmost overlay that was
//! neither the modal nor a menu Tab closes (a window-anchored snackbar)
//! fell through to it and walked out of the dialog.
// M97/T97.9 (R-k-gates-2): `let _ = f()` and `let _: T = f()` over a
// `#[must_use]` dispatch answer are refused here, a bare call by rustc's
// `unused_must_use`; every other shape that does not consume the answer
// (`_ = f()`, `let _x = f()`, `let _ = !f()`, `if f() {}`), in every module,
// by `tools/source-index/tests/dispatch_answers.rs` (M98/T98.10, `just
// scans`), which lists the shapes of use and refuses the rest.
#![deny(clippy::let_underscore_must_use)]

// `alloc`, not the std prelude: this crate is `no_std` when the
// `std` feature is off (M13/T13.1).
#[cfg(feature = "alloc")]
use alloc::{vec, vec::Vec};

use crate::desc::{Constraints, NodeState, Point};
use crate::display::Painter;
use crate::cx::LayoutCx;
use crate::style::Style;
use crate::widget::Widget;
use crate::widget::Node;

/// Lay out and position a whole tree.
/// Lay out with a caller-supplied context (the shaping stack, once one
/// is composed in).
pub fn layout_with<W: Node + ?Sized>(
    tree: &mut W,
    cx: &mut LayoutCx,
    style: &[Style],
    st: &mut [NodeState],
    limits: Constraints,
) {
    // The root's limits are the window, unless the caller said otherwise
    // (M57/A18: what a popup must stay inside).
    if !cx.viewport.w.is_finite() && limits.max_w.is_finite() && limits.max_h.is_finite() {
        cx.viewport = crate::desc::Size { w: limits.max_w, h: limits.max_h };
        cx.viewport_at = Point::default();
    }
    tree.layout(cx, limits, style, st, 0);
    tree.place(Point::default(), style, st, 0);
    debug_assert_finite(st);
}

/// **Every laid-out rect is finite** — M55/T55.5's net, debug builds only.
///
/// The cascade repairs non-finite and negative lengths where a `Patch`
/// applies them (`style::Patch::repairs`, `W1012`), and the layout pass
/// repairs a measurer's answers in every build and counts them
/// ([`crate::cx::Finite`], M92/T92.96), but a length can also arrive
/// without either — a kind's own `type_defaults`, a widget that writes
/// its style. One such value used to blank the window silently, so a
/// debug build stops at the first node instead, by index. A release
/// build does not check these.
#[inline]
pub fn debug_assert_finite(st: &[NodeState]) {
    if cfg!(debug_assertions) {
        if let Some((i, s)) = st.iter().enumerate().find(|(_, s)| {
            !(s.pos.x.is_finite() && s.pos.y.is_finite() && s.size.w.is_finite() && s.size.h.is_finite())
        }) {
            panic!(
                "layout produced a non-finite rect at node {i}: pos ({}, {}) size ({}, {}) -- \
                 a style length that did not come through the cascade (M55/T55.5)",
                s.pos.x, s.pos.y, s.size.w, s.size.h
            );
        }
    }
}

/// Lay out with the built-in metrics — what tests and simple apps use
/// until a real text stack is wired in.
pub fn layout<W: Node + ?Sized>(
    tree: &mut W,
    style: &[Style],
    st: &mut [NodeState],
    limits: Constraints,
) {
    let mut m = crate::cx::BlockMetrics;
    let mut cx = LayoutCx::new(&mut m);
    layout_with(tree, &mut cx, style, st, limits);
}

/// Default styles for a tree, with no stylesheet applied — the common
/// case in tests and simple apps.
///
/// The allocating convenience over [`default_styles_into`]. An app that
/// owns its own style array wants that one; this is what almost every
/// caller in this repository wants.
#[cfg(feature = "alloc")]
pub fn default_styles<W: Widget>(tree: &W) -> Vec<Style> {
    let mut out = vec![Style::default(); W::NODE_COUNT];
    default_styles_into(tree, &mut out);
    out
}

/// Write a tree's default styles into caller-owned storage.
///
/// The alloc-free half of `default_styles` (behind `alloc`), and the reason M13's
/// static path is reachable at all: `default_styles` returning a `Vec`
/// was the only way to build a style array, so an app that owned its
/// own `[Style; N]` still had to allocate one to fill it
/// (`docs/plan-embedded.md` T13.3).
///
/// `out` must hold at least `W::NODE_COUNT` styles. It may be longer —
/// the trailing entries are left alone, so a fixed-capacity array
/// shared between trees works.
///
/// # Panics
///
/// If `out` is shorter than `W::NODE_COUNT`. The check is explicit
/// rather than left to indexing so the message names both numbers: the
/// caller's array is a `const` they can fix, and "index out of bounds"
/// would not say what to fix it to.
pub fn default_styles_into<W: Widget>(tree: &W, out: &mut [Style]) {
    assert!(
        out.len() >= W::NODE_COUNT,
        "style array holds {} but the tree has {} nodes",
        out.len(),
        W::NODE_COUNT
    );
    // **From the seed table, not the live tree** — the same correction
    // the cascade got in M24/T24.1, in the second function that had the
    // problem. `tree.node(i)` answers with the *container* for a hidden
    // subtree (an `Option::None`, an inactive enum variant), so those
    // nodes were seeded with the wrong type's defaults here exactly as
    // they were there. Found by `tests/hatches.rs`, which read an
    // inactive variant's width and got the enum's.
    let _ = tree;
    for (i, slot) in out.iter_mut().enumerate().take(W::NODE_COUNT) {
        *slot = W::SEEDS[i].style(&crate::style::Palette::LIGHT);
    }
}

/// Measure only, without positioning — used by tools that need a node's
/// size under hypothetical limits.
pub fn measure<W: Node + ?Sized>(
    tree: &mut W,
    cx: &mut LayoutCx,
    style: &[Style],
    st: &mut [NodeState],
    limits: Constraints,
) -> crate::desc::Size {
    tree.layout(cx, limits, style, st, 0)
}

/// Paint the whole tree into `out`.
///
/// `out` is a [`crate::Painter`], so this is equally the entry point
/// for a host that collects a `DisplayList` (behind `alloc`) and for one that
/// rasterises immediately and keeps nothing.
///
/// The root is painted through [`crate::ops::paint_child`], as every other
/// node is by its parent, so its own opacity applies (M63/T63.4).
pub fn paint<W: Node + ?Sized>(tree: &W, st: &[NodeState], out: &mut dyn Painter) {
    crate::ops::paint_child(tree, st, 0, out);
}

/// Paint, then paint the overlays — `docs/plan-capabilities.md` T15.0.
///
/// Phase 1 is the ordinary pre-order walk, with a [`Deferring`] painter
/// wrapped around `out` so a widget may ask for a subtree to be painted
/// later instead of here. Phase 2 repaints each deferred subtree
/// **outside every clip scope**, in the order it was deferred, so later
/// overlays land on top of earlier ones and no z-index is needed.
///
/// Deferrals made *during* phase 2 are painted in the next round — a
/// submenu inside a menu — up to [`crate::overlay::MAX_ROUNDS`].
///
/// With [`NoOverlays`](crate::NoOverlays) every deferral is refused, the
/// loop never runs, and this is `paint` with one `is_empty` check.
///
/// [`Deferring`]: crate::overlay::Deferring
pub fn paint_overlaid<W: Node + ?Sized, O: crate::overlay::OverlaySink>(
    tree: &W,
    st: &[NodeState],
    out: &mut dyn Painter,
    ov: &mut O,
) {
    use crate::overlay::{Deferring, MAX_ROUNDS};
    ov.clear();
    {
        let mut d = Deferring::new(out, ov);
        crate::ops::paint_child(tree, st, 0, &mut d);
    }

    let mut done = 0;
    for _ in 0..MAX_ROUNDS {
        let upto = ov.len();
        if done == upto {
            break;
        }
        for k in done..upto {
            // Copied out before the sink is borrowed again.
            let at = ov.entry(k);
            let mut d = Deferring::repainting(out, ov, at);
            // Painted at its own index, the way the agent's journal
            // repaints a single node. Nothing above it in the tree runs,
            // so no ancestor's clip applies — which is the point. A node
            // inside an arena is painted at its item-local index with its
            // item's states (M85/T85.6, `overlay_node`).
            //
            // **Through the fade it deferred with** (M63/T63.4): every
            // ancestor's `Faded` and its own were in force then, and none
            // of their calls runs now. The node's own fade is in it, so it
            // is painted directly, not through `ops::paint_child`.
            if let Some((n, s, i)) = overlay_node(tree, st, at) {
                if crate::ops::HONOURS_OPACITY && at.fade != 0 {
                    n.paint(s, i, &mut crate::display::Faded::new(&mut d, at.fade));
                } else {
                    n.paint(s, i, &mut d);
                }
            }
        }
        done = upto;
    }
}

/// **The node an overlay entry names**, the states its index is into,
/// and that index — M85/T85.6.
///
/// A main-table deferral is `tree.node(i)` over `st` at `i`. One made
/// inside an arena ([`Deferred::inner`](crate::overlay::Deferred)) is the
/// owner's `Node::arena_node` (behind `alloc`): the
/// item's node over the item's states at its item-local index. `None`
/// when the row is no longer materialized. Phase 2, the overlay hit test
/// and the pass's dismissals all go through this, so the three cannot
/// disagree about which node an entry is.
pub fn overlay_node<'t, W: Node + ?Sized>(
    tree: &'t W,
    st: &'t [NodeState],
    at: crate::overlay::Deferred,
) -> Option<(&'t dyn Node, &'t [NodeState], usize)> {
    let i = at.node as usize;
    match at.inner {
        None => Some((tree.node(i), st, i)),
        #[cfg(feature = "alloc")]
        Some(inn) => {
            let (n, s) = tree.node(i).arena_node(inn.row, inn.node as usize)?;
            Some((n, s, inn.node as usize))
        }
        // No arenas without an allocator, so no entry carries an origin.
        #[cfg(not(feature = "alloc"))]
        Some(_) => None,
    }
}

/// [`overlay_node`], mutably: the node a dismissal goes to.
fn overlay_node_mut<W: Node + ?Sized>(tree: &mut W, at: crate::overlay::Deferred) -> Option<&mut dyn Node> {
    let i = at.node as usize;
    match at.inner {
        None => Some(tree.node_mut(i)),
        #[cfg(feature = "alloc")]
        Some(inn) => tree.node_mut(i).arena_node_mut(inn.row, inn.node as usize),
        #[cfg(not(feature = "alloc"))]
        Some(_) => None,
    }
}

/// Hit-test overlay entry `at` — M85/T85.6. A hit inside an arena entry
/// is answered as the arena owner answers one on that row: `node` the
/// owner, `inner` the row and the item-local node, so `Handlers` routes
/// it exactly as it routes a press on the row in place.
fn overlay_hit<W: Node + ?Sized>(
    tree: &W,
    st: &[NodeState],
    at: crate::overlay::Deferred,
    x: f32,
    y: f32,
) -> Option<crate::hit::Hit> {
    let (n, s, i) = overlay_node(tree, st, at)?;
    let h = n.hit(s, i, x, y)?;
    Some(match at.inner {
        None => h,
        Some(inn) => crate::hit::Hit {
            node: at.node,
            inner: Some(crate::hit::Inner { row: inn.row, node: h.node }),
            local: h.local,
        },
    })
}

/// Dismiss overlay entry `at`; whether it closed.
fn overlay_dismiss<W: Node + ?Sized>(tree: &mut W, at: crate::overlay::Deferred) -> bool {
    overlay_node_mut(tree, at).is_some_and(|n| n.dismiss())
}

/// Dispatch with overlays on top — `docs/plan-capabilities.md` T15.1.
///
/// Two things ordinary [`dispatch`] cannot do, both of which every
/// overlay needs:
///
/// - **Route to what is on top.** Pointer events hit-test through
///   [`hit_test_overlaid`], so a click on a dropdown reaches the
///   dropdown and not the row underneath it.
/// - **Answer a click that hits nothing.** A press outside every open
///   overlay dismisses them. That event reaches no widget by
///   definition, so no widget can react to it — the pass has to, which
///   is why `plan-widgets.md` T11.5 listed dismissal as a blocker
///   rather than a detail.
///
/// Escape dismisses the topmost overlay before anything else sees it,
/// which is what stops a text field inside a modal from eating it.
///
/// Returns whether anything handled the event.
pub fn dispatch_overlaid<S: crate::event::App, O: crate::overlay::OverlaySink>(
    state: &mut S,
    style: &[Style],
    st: &mut [NodeState],
    input: &mut crate::event::InputState,
    ov: &O,
    ev: &crate::event::Event,
) -> bool {
    dispatch_overlaid_into(state, style, st, input, ov, ev, &mut Consumed::default())
}

/// **The nodes an event changed by being consumed** — M29/T29.6
/// (`docs/plan-damage-precision.md`).
///
/// A handler writes only the state of a split application, and a binding
/// then says where the tree changed. But a widget that *consumes* an
/// event writes itself — a `TextInput` takes a character, a `Slider`
/// moves, a popup closes — and no binding reports that. This is the set
/// of those nodes: possibly several (a press outside dismisses every
/// open overlay), possibly none (a focus move, which T25.0's marks
/// cover). Fixed capacity; past it the set **overflows**, and the host
/// answers with everything rather than drop a node.
///
/// **And whether an application handler ran** — M92/T92.62 (R-g-frame-4).
/// A widget's `on_event` has only `&mut self`, so what it changed is its
/// own node; an application handler may write anything in an unsplit
/// application. The host marks everything only for the second
/// ([`Consumed::ran`]), and the consuming nodes for the first.
///
/// **And who consumed last** — M95/T95.10 (R-i-frame-5). The set is
/// de-duplicated, so a node that consumed twice in one pump appends once
/// and the nodes appended since a point are not the consumers since it
/// (nor, for M95/T95.8's reveal, is the last node in it the last consumer):
/// [`Consumed::mark`] and [`Consumed::taker_since`] count every push.
#[derive(Clone, Copy, Debug, Default)]
pub struct Consumed {
    nodes: [u32; Consumed::CAP],
    len: usize,
    overflow: bool,
    ran: bool,
    /// Every push, appended or not.
    pushes: u32,
    /// The node of the latest push.
    last: u32,
}

impl Consumed {
    const CAP: usize = 8;

    pub fn push(&mut self, i: usize) {
        self.pushes = self.pushes.wrapping_add(1);
        self.last = i as u32;
        if self.nodes[..self.len].contains(&(i as u32)) {
            return;
        }
        if self.len == Self::CAP {
            self.overflow = true;
        } else {
            self.nodes[self.len] = i as u32;
            self.len += 1;
        }
    }

    pub fn nodes(&self) -> &[u32] {
        &self.nodes[..self.len]
    }

    /// Whether a node was dropped for want of room: mark everything.
    pub fn overflowed(&self) -> bool {
        self.overflow
    }

    /// Whether an application handler ran for an event recorded here —
    /// M92/T92.62. Set by the pass wherever it calls one (activation, a
    /// gesture's action, a radio's arrow, a dismissed overlay's owner),
    /// and by a host for its own (a menu, a key hook, a visibility
    /// handler: [`Consumed::note_ran`]).
    pub fn ran(&self) -> bool {
        self.ran
    }

    /// Record that an application handler ran.
    pub fn note_ran(&mut self) {
        self.ran = true;
    }

    /// **`i` took the input, and is not marked** — M97/T97.2,
    /// R-k-close-1. What an activation records: [`Consumed::taker_since`]
    /// answers `i`, so a reveal is owed to the focused control that
    /// activated, and the set the host marks is unchanged, because the
    /// handler that ran wrote application state, not the node.
    pub fn took(&mut self, i: usize) {
        self.pushes = self.pushes.wrapping_add(1);
        self.last = i as u32;
    }

    /// Where the pushes stand now, for [`Consumed::taker_since`].
    pub fn mark(&self) -> u32 {
        self.pushes
    }

    /// The node that consumed last since `mark`, whether or not the set
    /// already held it; `None` when nothing has since.
    pub fn taker_since(&self, mark: u32) -> Option<u32> {
        (self.pushes != mark).then_some(self.last)
    }
}

/// [`dispatch_overlaid`], recording what it consumed on into `consumed`.
#[must_use = "what consumed the event is in `consumed`; a caller that drops the answer never marks it (M97/T97.9)"]
pub fn dispatch_overlaid_into<S: crate::event::App, O: crate::overlay::OverlaySink>(
    state: &mut S,
    style: &[Style],
    st: &mut [NodeState],
    input: &mut crate::event::InputState,
    ov: &O,
    ev: &crate::event::Event,
    consumed: &mut Consumed,
) -> bool {
    let before = input.focus;
    let mark = consumed.mark();
    let handled = overlaid(state, style, st, input, ov, ev, consumed);
    let trap = modal_span(state, st, ov);
    reveal_owed(state, st, input, before, ev, mark, trap.clone(), consumed);
    publish_focus(st, input);
    tell_focus(state, input, before, trap, consumed);
    handled
}

/// [`dispatch_overlaid_into`]'s body, before focus is published.
fn overlaid<S: crate::event::App, O: crate::overlay::OverlaySink>(
    state: &mut S,
    style: &[Style],
    st: &mut [NodeState],
    input: &mut crate::event::InputState,
    ov: &O,
    ev: &crate::event::Event,
    consumed: &mut Consumed,
) -> bool {
    use crate::event::{Event, Key};

    // **A secondary button never reaches the press machinery** —
    // M90/T90.2. Before the release-swallowing below, too: a right press
    // resets nothing a left press set up.
    if let Some(handled) = secondary(state, style, st, input, ov, ev, consumed) {
        return handled;
    }

    // **The release of a press that dismissed an overlay is consumed
    // too** — M33/T33.3. The press was eaten below; without this the
    // release activated whatever it landed on, so the click that closed
    // a menu also pressed the button under it. The release still ends
    // the press everywhere, as any release does.
    match ev {
        Event::PointerDown { .. } => {
            input.swallow_release = false;
            // A press latches below only if it reaches ordinary
            // dispatch; one that dismissed an overlay latches nothing.
            input.press = None;
        }
        Event::PointerUp { .. } | Event::PointerCancel { .. } if input.swallow_release => {
            input.swallow_release = false;
            input.press = None;
            release_press(st, &mut input.pressed, &mut input.state_writes);
            return true;
        }
        _ => {}
    }

    // **The open modal's span, once** — M98/T98.1 ([`modal_span`]):
    // every walk below that starts inside it ends at its root.
    let trap = modal_span(state, st, ov);

    // A cancel is not a press or a release anywhere: it goes to the
    // capture, never to what an overlay has under the point (T44.4).
    if matches!(ev, Event::PointerCancel { .. } | Event::PointerLeft) {
        return dispatch_at(state, style, st, input, ev, None, trap, consumed);
    }

    // Record the focus each newly painted overlay opened over, and
    // return focus from any overlay that has closed since (T44.9).
    settle_overlays(state, style, st, input, ov);

    // Escape closes the topmost overlay and stops there — and focus goes
    // back to where it was when the overlay opened (M44/T44.9). It used
    // to be cleared, so a keyboard user who closed a menu had to Tab
    // from the top of the window again.
    //
    // **Only a focus the overlay held or lost is returned** — M91/T91.11,
    // R-core-pass-3, `settle_overlays`' rule. Tab passes through a
    // passive overlay, so a user can tab on past a tooltip while it
    // shows; Escape then closes the tip and must leave focus where the
    // user put it, not hand it back to where the tip opened.
    //
    // **The topmost entry of any kind, deliberately** — the one overlay
    // rule that does not ask [`top_active`] (M96/T96.0): a tip shown on
    // focus must be dismissible without moving focus (WCAG 1.4.13), so
    // Escape closes the tip first and the next Escape the dialog under it.
    //
    // **Past a window-anchored passive toast** — M104/T104.2 (#5,
    // [`escape_target`]): a toast is neither hover nor focus content, so
    // Escape skips it while anything else is open and closes it alone.
    if matches!(ev, Event::Key { key: Key::Escape, down: true }) && !ov.is_empty() {
        let at = escape_target(state.tree(), st, ov);
        let top = at.node as usize;
        if overlay_dismiss(state.tree_mut(), at) {
            let table = <S::Tree as crate::widget::Widget>::SUB_TABLE;
            let span = crate::style::subtree_range(table, top);
            let lost = input.focus.is_none_or(|f| span.contains(&(f as usize)) || gone(table.len(), style, st, f as usize));
            let back = take_return(state, style, st, input, top as u32);
            if lost {
                input.focus = back;
            }
            consumed.push(top);
            tell_owner(state, at, ev, input, consumed);
            return true;
        }
    }

    // A press outside every open overlay dismisses them all, topmost
    // first, and is *consumed* — the click that closes a menu should
    // not also press the button underneath it, which is what every
    // desktop toolkit does and what a user expects. Except a press on
    // another opener of a grouped popup's family (M104/T104.18,
    // `Node::dismissal_group`): it closes the open one and goes on, so
    // the other opens in the same press.
    //
    // A press that closed only passive overlays goes on, and answers
    // handled whatever it then reaches (M98/T98.1): an overlay closed, so
    // the frame changed, and an unhandled answer left it unmarked.
    let mut closed = false;
    if matches!(ev, Event::PointerDown { .. }) {
        let (consumes, any) = dismiss_outside(state, style, st, input, ov, ev, consumed);
        if consumes {
            input.swallow_release = true;
            return true;
        }
        closed = any;
    }

    // **Tab and the topmost overlay** — M44/T44.9
    // (`docs/plan-input-semantics.md` §2.3). Three kinds, three answers:
    //
    // - a **modal** (`Node::is_modal`) traps Tab: a modal that lets Tab
    //   walk out to the window behind it is one a keyboard user cannot
    //   use. The trap never sets focus to `None`: a modal with nothing
    //   focusable keeps focus where it is. The focused widget is offered
    //   the Tab first, as outside an overlay (M57/B25, M91/T91.12).
    // - a **menu** (not modal, not passive) is dismissed through the path
    //   Escape takes — `tell_owner` runs, so a controlled `Select` clears
    //   its `open` — focus returns to where it was, and Tab moves on from
    //   there, skipping the closed menu's own nodes.
    // - a **passive** overlay (a tooltip) is not Tab's business: Tab
    //   passes through as if it were not there.
    //
    // This trapped Tab in the topmost overlay of *any* kind, so Tab while
    // a tooltip showed set focus to `None` (R3-F7).
    //
    // **The topmost non-passive overlay** — M96/T96.0, R-j-frame-3
    // ([`top_active`]). The rule asked the topmost entry alone, so a
    // tooltip shown on a focused control inside a modal (overlays
    // `[modal, tip]`) was "passive" and Tab walked out of the modal for a
    // frame before the settle pulled it back: Shift+Tab was a dead key.
    let active = if matches!(ev, Event::Key { key: Key::Tab, down: true }) {
        top_active(state.tree(), st, ov)
    } else {
        None
    };
    if let Some(at) = active {
        let top = at.node as usize;
        let table = <S::Tree as crate::widget::Widget>::SUB_TABLE;
        let span = crate::style::subtree_range(table, top);
        let back = input.mods.has(crate::event::Mods::SHIFT);
        // **A window-anchored overlay is not a menu** — M97/T97.7,
        // R-k-close-10. It hangs from nothing, so it has no outside to
        // close it (M57/B34, `Node::dismissed_by_outside_press`), and Tab
        // closing it took a toast away on the first Tab after it showed.
        // Tab walks it in table order, as it walks a passive one.
        let (modal, consumes) = overlay_node(state.tree(), st, at).map_or((false, false), |(n, _, _)| {
            (n.is_modal(), n.dismissal_consumes_press() && n.dismissed_by_outside_press())
        });
        if modal {
            // **The focused widget first** — M91/T91.12, R-core-event-7:
            // M57/B25's offer, which `dispatch_at` makes outside an
            // overlay, made here too. A range slider's high handle and a
            // pane grid's later dividers are stops inside one node; the
            // trap used to move focus before the widget was asked, so in
            // a modal they were unreachable by Tab. Only a focus inside
            // the modal, on screen and enabled, is asked.
            if let Some(f) = input.focus.filter(|&f| {
                let f = f as usize;
                span.contains(&f) && !gone(table.len(), style, st, f) && !disabled_at(table, st, f)
            }) {
                let cx = crate::event::EventCtx::for_event_with(f, *ev, input.mods);
                if state.tree_mut().node_mut(f as usize).on_event(ev, &cx) {
                    consumed.push(f as usize);
                    input.focus_visible = true;
                    return true;
                }
            }
            let scope = FocusScope::subtree(table, top);
            let to = if back {
                prev_focusable_in(table, st, style, input.focus, &scope)
            } else {
                next_focusable_in(table, st, style, input.focus, &scope)
            };
            if to.is_some() {
                input.focus = to;
            }
            input.focus_visible = true;
            return true;
        }
        if consumes && overlay_dismiss(state.tree_mut(), at) {
            consumed.push(top);
            tell_owner(state, at, ev, input, consumed);
            input.focus = take_return(state, style, st, input, top as u32);
            // The closed menu is still laid out until the next frame, so
            // the walk steps over its nodes rather than into them.
            //
            // **Inside the modal the menu opened in** — M98/T98.1 (the
            // plan's B3): a menu open in a dialog is the topmost
            // non-passive overlay, so this branch, not the modal's, took
            // Tab, and the step walked the whole table out of the dialog.
            let scope = scope_of(&trap, table.len());
            let step = |f: Option<u32>| {
                if back {
                    prev_focusable_in(table, st, style, f, &scope)
                } else {
                    next_focusable_in(table, st, style, f, &scope)
                }
            };
            let mut to = step(input.focus);
            for _ in 0..table.len() {
                match to {
                    Some(x) if span.contains(&(x as usize)) => to = step(Some(x)),
                    _ => break,
                }
            }
            if to.is_some_and(|x| !span.contains(&(x as usize))) {
                input.focus = to;
            }
            input.focus_visible = true;
            return true;
        }
    }

    // Otherwise ordinary dispatch, with overlays taking pointer hits
    // first. `dispatch` does its own hit test, so an overlay hit is
    // routed by index here rather than by re-walking.
    //
    // **Except a captured gesture's moves and release**, which go to the
    // captured node first, here as in `dispatch_at` — the rule that lets
    // a drag keep reaching its control. An overlay that consumed the
    // release used to return before `dispatch_at` was reached, so the
    // gesture ended and its capture did not: every later move went to a
    // node nobody was pressing (a combobox's caret followed the pointer
    // after a choice).
    //
    // **An overlay hit is dispatched, not delivered** — R-core-pass-1
    // (`docs/results-review-26ff183.md`). It goes to `dispatch_at` as the
    // preset hit, whose pass 1 asks the overlay's node first, exactly as
    // before. This used to offer the hit to its node here and return when
    // the node consumed it, skipping all of `dispatch_at`'s pointer
    // bookkeeping: focus, capture, the press latch, `clicks`, hover
    // tracking, and re-asking a move as `Event::Hover`. So a `TextInput`
    // on a `Modal` was never focused by a click, and a `Slider` on one
    // moved under a pointer nobody pressed. `tests/overlay_dispatch.rs`
    // pins both. A disabled hit is refused there too, after the pointer
    // state is tracked, as it is off an overlay.
    // **An action is trapped by a modal as a key is** — M97/T97.1,
    // R-k-core-frame-1. An assistive technology's `Default` or `Focus`
    // names its node, so it reaches past the modal's span without a hit
    // test or a focus walk: a Delete button behind an open dialog ran its
    // handler, and focus moved behind the dialog. A target outside the
    // topmost modal's span is refused ([`modal_span`]).
    //
    // **The topmost modal, not the topmost non-passive overlay** —
    // M98/T98.1 (the plan's B3). This asked [`top_active`], which answers
    // a menu open inside the dialog; the menu is not modal, so for as long
    // as it showed every action behind the dialog was delivered.
    if let Event::Action { node, .. } = *ev {
        if trap.as_ref().is_some_and(|r| !r.contains(&(node as usize))) {
            return false;
        }
    }

    let captured = input.capture.is_some() && matches!(ev, Event::PointerMove { .. } | Event::PointerUp { .. });
    let mut on_overlay = None;
    if let Some(p) = ev.position().filter(|_| !captured) {
        on_overlay = (0..ov.len()).rev().find_map(|k| overlay_hit(state.tree(), st, ov.entry(k), p.x, p.y));
    }

    dispatch_at(state, style, st, input, ev, on_overlay, trap, consumed) || closed
}

/// **A press outside an open overlay dismisses it**, topmost first —
/// the body of [`dispatch_overlaid`]'s dismissal, shared by a left press
/// and (M90/T90.2) a right one. Answers whether a dismissed overlay
/// consumes the press (then focus has gone back to where the bottom one
/// it closed opened over, T44.9), and whether it closed any. A passive
/// overlay (a tooltip) closes without taking the press, so a press that
/// closed only passive ones answers `(false, true)` and goes on.
///
/// **Outside means above the topmost overlay the press hit** —
/// M98/T98.1 (R-m-core-frame-2). The press dismisses the overlays stacked
/// over the one it landed on and leaves that one and those under it. It
/// used to return as soon as *any* overlay was hit, and a `Veil` hits its
/// whole box, so a menu open inside a dialog was never dismissed by a
/// press elsewhere in the dialog: the menu stayed, and the press went
/// through to the control under it.
fn dismiss_outside<S: crate::event::App, O: crate::overlay::OverlaySink>(
    state: &mut S,
    style: &[Style],
    st: &mut [NodeState],
    input: &mut crate::event::InputState,
    ov: &O,
    ev: &crate::event::Event,
    consumed: &mut Consumed,
) -> (bool, bool) {
    if ov.is_empty() {
        return (false, false);
    }
    let Some(p) = ev.position() else { return (false, false) };
    // The overlays above the topmost one hit; all of them when none is.
    let above = (0..ov.len()).rev().find(|&k| overlay_hit(state.tree(), st, ov.entry(k), p.x, p.y).is_some()).map_or(0, |k| k + 1);
    let mut consumes_press = false;
    let mut closed = false;
    // What the press lands on once the overlays above it close: none of
    // them was hit, so the hit with every overlay open is that hit.
    let under = hit_test_overlaid(state.tree(), st, ov, p.x, p.y);
    // Topmost first, so the focus the *bottom* overlay opened over is the
    // one that is kept (T44.9).
    let mut back = input.focus;
    for k in (above..ov.len()).rev() {
        let at = ov.entry(k);
        let i = at.node as usize;
        let Some((node, _, _)) = overlay_node(state.tree(), st, at) else { continue };
        if !node.dismissed_by_outside_press() {
            continue;
        }
        let group = node.dismissal_group();
        let consumes = node.dismissal_consumes_press() && !(group != 0 && at.inner.is_none() && on_group_opener(state.tree(), i, group, under));
        if overlay_dismiss(state.tree_mut(), at) {
            consumes_press |= consumes;
            closed = true;
            consumed.push(i);
            tell_owner(state, at, ev, input, consumed);
            back = take_return(state, style, st, input, i as u32);
        }
    }
    if consumes_press {
        input.focus = back;
    }
    (consumes_press, closed)
}

/// **Whether a press that closes overlay `open` lands on another opener of
/// its group** — M104/T104.18 (GitHub #22), [`Node::dismissal_group`].
///
/// Walks the hit node's ancestors to the **nearest** one with a direct
/// child answering `group`, and answers `true` when the members there
/// include one other than `open` and not `open` itself: the press is on
/// another member's opener, which sits beside it under a parent of their
/// own. The members there being `open` alone is a press on its own
/// opener, which only closes it. A parent holding `open` *and* another
/// member is ambiguous (the tree does not say which control opens which)
/// and keeps the consumed press. Main table only: `false` for a press in
/// an arena. Asked only for a press that closes a grouped overlay.
fn on_group_opener<W: Node + crate::widget::Widget>(tree: &W, open: usize, group: u8, under: Option<crate::hit::Hit>) -> bool {
    let Some(h) = under else { return false };
    if h.inner.is_some() {
        return false;
    }
    let table = W::SUB_TABLE;
    let mut a = h.node as usize;
    while table[a].parent != crate::desc::NO_PARENT {
        a = table[a].parent as usize;
        let (mut own, mut other) = (false, false);
        for q in crate::style::subtree_range(table, a) {
            if table[q].parent as usize == a && tree.node(q).dismissal_group() == group {
                own |= q == open;
                other |= q != open;
            }
        }
        if own || other {
            return other && !own;
        }
    }
    false
}

/// **A secondary button never reaches the press machinery** — M90/T90.2
/// (`docs/plan-desktop-integration.md`, P28, C16). `None` for anything
/// but a `Right` or `Middle` `PointerDown`/`PointerUp`, which dispatch
/// then handles as before; `Some(handled)` for one of those, which
/// stops here.
///
/// Before pass 1, not in pass 2: a right *release* used to activate
/// (pass 2's `activates` took any button), and a right *press* acted in
/// pass 1 on every widget matching `PointerDown { .. }` — collapsibles
/// toggled, tabs selected, sliders captured, fields moved their caret —
/// while dispatch latched `pressed` and the press for it. So none of
/// that is reached: no `swallow_release` reset, no press latch, no
/// pressed bit, no focus move, and **no capture end** (a right release
/// during a left slider drag used to end the drag through the capture
/// arm). Hover is updated as a move updates it: not while a capture
/// holds the pointer.
///
/// A `Right` press then runs the outside-press dismissal a left press
/// runs ([`dismiss_outside`]) and is delivered as
/// [`Event::ContextRequest`](crate::event::Event::ContextRequest) from
/// the node under it, overlays first — both behind `std`, since a
/// `no_std` host feeds only `Left`. Its release and every `Middle` event
/// reach nothing and answer `false`.
fn secondary<S: crate::event::App, O: crate::overlay::OverlaySink>(
    state: &mut S,
    style: &[Style],
    st: &mut [NodeState],
    input: &mut crate::event::InputState,
    ov: &O,
    ev: &crate::event::Event,
    consumed: &mut Consumed,
) -> Option<bool> {
    use crate::event::{Event, PointerButton};
    // pointer-cancel: a cancel is the primary pointer's, and goes to the
    // capture in `dispatch_at` before this is asked (M96/T96.4).
    let (x, y) = match *ev {
        Event::PointerDown { x, y, button, .. } | Event::PointerUp { x, y, button } if button != PointerButton::Left => (x, y),
        _ => return None,
    };
    let hit = hit_test_overlaid(state.tree(), st, ov, x, y);
    if input.capture.is_none() {
        track_hover(state, st, Hover::of(input), hit, Some(Point { x, y }), consumed);
    }
    #[cfg(feature = "std")]
    if matches!(*ev, Event::PointerDown { button: PointerButton::Right, .. }) {
        settle_overlays(state, style, st, input, ov);
        let (_, dismissed) = dismiss_outside(state, style, st, input, ov, ev, consumed);
        // **What is under the point, with the overlays that remain on top**
        // — M98/T98.1. A dismissal closes only overlays stacked above the
        // topmost one the press hit, so none it closed was hit, and the
        // hit taken above with every overlay on top is already the hit
        // once they have gone. This re-hit the tree alone after a
        // dismissal, which ignores the overlays still open: a right press
        // that closed a menu inside a dialog asked the page behind it.
        let trap = modal_span(state, st, ov);
        let asked = hit.is_some_and(|h| request_context(state, st, input.mods, h.node, Point { x, y }, &trap, consumed));
        return Some(dismissed || asked);
    }
    let _ = style;
    Some(false)
}

/// **The pointer is over `hit` now** — the hover state a move updates
/// (C6, M44/T44.6, M57/B50): `input.hovered` and its bit, the pointer,
/// and [`Event::Leave`](crate::event::Event::Leave) to the node it left.
/// `p` is `None` when the pointer is over nothing of the window
/// ([`Event::PointerLeft`](crate::event::Event::PointerLeft), M92/T92.51).
///
/// Takes the fields it writes rather than the whole `InputState`, so
/// [`dispatch_at`] can call it while it holds `focus` and `capture`.
fn track_hover<S: crate::event::App>(
    state: &mut S,
    st: &mut [NodeState],
    hover: Hover<'_>,
    hit: Option<crate::hit::Hit>,
    p: Option<Point>,
    consumed: &mut Consumed,
) {
    use crate::event::{Event, EventCtx};
    let table = <S::Tree as crate::widget::Widget>::SUB_TABLE;
    let was = *hover.hovered;
    *hover.hovered = hit.map(|h| h.node);
    *hover.inner = hit.and_then(|h| h.inner);
    *hover.pointer = p;
    hover.writes.add(set_hovered(st, was, *hover.hovered));
    if let Some(l) = was.filter(|&l| Some(l) != *hover.hovered && (l as usize) < table.len()) {
        let lctx = EventCtx::for_event_with(l, Event::Leave, hover.mods);
        if state.tree_mut().node_mut(l as usize).on_event(&Event::Leave, &lctx) {
            consumed.push(l as usize);
        }
    }
}

/// The `InputState` fields [`track_hover`] writes.
struct Hover<'a> {
    hovered: &'a mut Option<u32>,
    inner: &'a mut Option<crate::hit::Inner>,
    pointer: &'a mut Option<Point>,
    writes: &'a mut crate::event::WriteCount,
    mods: crate::event::Mods,
}

impl<'a> Hover<'a> {
    fn of(input: &'a mut crate::event::InputState) -> Self {
        Hover {
            hovered: &mut input.hovered,
            inner: &mut input.hover_inner,
            pointer: &mut input.pointer,
            writes: &mut input.state_writes,
            mods: input.mods,
        }
    }
}

/// **Offer [`Event::ContextRequest`](crate::event::Event::ContextRequest)
/// at `p` to `node`, then to each ancestor until one consumes it**, or
/// to the root of the open modal it starts in ([`modal_span`]; M98/T98.1,
/// R-m-critic-1) — M90/T90.2, [`deliver`] with the point: `ctx.pos` is `p` and
/// `ctx.local` is re-derived at each node. A disabled node takes nothing
/// (M57/A16), as it takes no press. Answers whether anything took it.
///
/// `#[cold]`: a context request is rare beside the presses and moves
/// that share `dispatch_at` with it. K90b measured the dispatch rows
/// moving by a few nanoseconds with nothing but this function's inlining
/// changed, on paths that never call it (`docs/results-desktop-integration.md`
/// T90.3); the hint keeps it out of the hot layout.
#[cfg(feature = "std")]
#[cold]
fn request_context<S: crate::event::App>(
    state: &mut S,
    st: &[NodeState],
    mods: crate::event::Mods,
    node: u32,
    p: Point,
    trap: &Option<core::ops::Range<usize>>,
    consumed: &mut Consumed,
) -> bool {
    let table = <S::Tree as crate::widget::Widget>::SUB_TABLE;
    let start = node as usize;
    if start >= table.len() || start >= st.len() || disabled_at(table, st, start) {
        return false;
    }
    // **Not out of an open modal** — M98/T98.1 (R-m-critic-1, Q3). A
    // request starting inside the modal's span ends at the modal's root:
    // a right press on a dialog's button opened the page's context menu
    // behind it. A context menu inside the dialog still opens. One
    // starting outside the span is the focus left behind a modal with
    // nothing focusable (M44/T44.9), and walks as it did; a pointer
    // cannot start one, since the overlay hit answers the modal's box.
    let root = walk_root(trap, start);
    let ev = crate::event::Event::ContextRequest { x: p.x, y: p.y };
    let mut ctx = crate::event::EventCtx::for_event_with(node, ev, mods);
    ctx.pos = p;
    ctx.target_is_control = table[start].is_focusable();
    let mut i = start;
    loop {
        ctx.node = i as u32;
        ctx.local = Point { x: p.x - st[i].pos.x, y: p.y - st[i].pos.y };
        if state.tree_mut().node_mut(i).on_event(&ev, &ctx) {
            consumed.push(i);
            return true;
        }
        if i == root || table[i].parent == crate::desc::NO_PARENT {
            return false;
        }
        i = table[i].parent as usize;
    }
}

/// **A context request at `p`, from whatever is under it** — M90/T90.3,
/// for a host's own route: the primary touch held still. Hit-tests with
/// the overlays on top, as a press would, and delivers
/// [`Event::ContextRequest`](crate::event::Event::ContextRequest) from the
/// node it finds, bubbling. Answers whether anything consumed it; the
/// consumer is in `consumed`, for the host to mark.
#[cfg(feature = "std")]
#[must_use = "what consumed the request is in `consumed`; a caller that drops the answer never marks it (M97/T97.9)"]
pub fn request_context_at<S: crate::event::App, O: crate::overlay::OverlaySink>(
    state: &mut S,
    st: &[NodeState],
    input: &crate::event::InputState,
    ov: &O,
    p: Point,
    consumed: &mut Consumed,
) -> bool {
    let trap = modal_span(state, st, ov);
    hit_test_overlaid(state.tree(), st, ov, p.x, p.y)
        .is_some_and(|h| request_context(state, st, input.mods, h.node, p, &trap, consumed))
}

/// Hit-test with the overlays from the last [`paint_overlaid`] on top.
///
/// Deferred subtrees are tested **first and in reverse**, because the
/// last one painted is the topmost and a click belongs to what a person
/// can see. Then the ordinary walk.
///
/// The overlay list is the one paint produced, deliberately: what can be
/// clicked is what was drawn, and a list built any other way could
/// disagree with the screen.
pub fn hit_test_overlaid<W: Node + ?Sized, O: crate::overlay::OverlaySink>(
    tree: &W,
    st: &[NodeState],
    ov: &O,
    x: f32,
    y: f32,
) -> Option<crate::hit::Hit> {
    for k in (0..ov.len()).rev() {
        if let Some(h) = overlay_hit(tree, st, ov.entry(k), x, y) {
            return Some(h);
        }
    }
    tree.hit(st, 0, x, y)
}

pub fn hit_test<W: Node + ?Sized>(
    tree: &W,
    st: &[NodeState],
    x: f32,
    y: f32,
) -> Option<crate::hit::Hit> {
    tree.hit(st, 0, x, y)
}

/// Dispatch one input event — plan E2, on the recursive path.
///
/// Pointer events hit-test; keyboard events go to `focus`. The event is
/// offered to the hit node and then to each ancestor until one consumes
/// it, so a container can act as a fallback for content that ignored it.
pub fn dispatch<S: crate::event::App>(
    state: &mut S,
    style: &[Style],
    st: &mut [NodeState],
    input: &mut crate::event::InputState,
    ev: &crate::event::Event,
) -> bool {
    let before = input.focus;
    let mut consumed = Consumed::default();
    let handled = dispatch_at(state, style, st, input, ev, None, None, &mut consumed);
    reveal_owed(state, st, input, before, ev, 0, None, &mut consumed);
    publish_focus(st, input);
    tell_focus(state, input, before, None, &mut consumed);
    handled
}

/// **Tell the old and new focus that focus moved** — M57/A7.
///
/// [`Event::Focus`](crate::event::Event::Focus) to the node focus left,
/// then to the node it reached, each bubbling to its ancestors until one
/// consumes it. Nothing is sent when the event did not move focus, so a
/// widget that opens "on focus" opens once, on the transition — not on
/// every frame its part happens to be focused. A consumer is recorded in
/// `consumed`, so the host marks it and it is laid out this frame. Each
/// walk is [`deliver`]'s, bounded by `trap` ([`modal_span`], M98/T98.1).
pub fn tell_focus<S: crate::event::App>(
    state: &mut S,
    input: &crate::event::InputState,
    before: Option<u32>,
    trap: Option<core::ops::Range<usize>>,
    consumed: &mut Consumed,
) {
    use crate::event::Event;
    let after = input.focus;
    if before == after {
        return;
    }
    for (node, gained) in [(before, false), (after, true)] {
        if let Some(n) = node {
            // Discarded on purpose (M97/T97.9; the dispatch-answers scan's
            // ALLOW, M98/T98.10): `Event::Focus` bubbles from the old or new holder, and
            // both are marked by whoever moved focus.
            #[allow(clippy::let_underscore_must_use)]
            let _ = deliver(state, n, Event::Focus { gained }, input.mods, trap.clone(), consumed);
        }
    }
}

/// **Whether the event just dispatched owes a reveal, and if so make it**
/// — M95/T95.8 (`docs/reveal-decision.md` §2).
///
/// Owed after input aimed at the focus ([`is_focus_input`](crate::event::Event::is_focus_input): a
/// key down, a character, an action) when keyboard focus moved (focus
/// differs from `before` and the ring shows), or when the focused node
/// itself consumed it — a row list's Down, a field typed into. A key the
/// focused node declined and a scroller took (PageDown bubbling from a
/// button) owes nothing: revealing then would undo the page it turned. A
/// pointer press that moves focus hides the ring and owes nothing either.
#[allow(clippy::too_many_arguments)]
fn reveal_owed<S: crate::event::App>(
    state: &mut S,
    st: &[NodeState],
    input: &crate::event::InputState,
    before: Option<u32>,
    ev: &crate::event::Event,
    mark: u32,
    trap: Option<core::ops::Range<usize>>,
    consumed: &mut Consumed,
) {
    // M97/T97.2, R-k-core-frame-3: typed text was not in the hand-written
    // list this replaced, so a field scrolled away took characters unseen.
    if !ev.is_focus_input() {
        return;
    }
    let Some(f) = input.focus else { return };
    let moved = before != input.focus && input.focus_visible;
    if moved || consumed.taker_since(mark) == Some(f) {
        reveal(state, st, f, None, input.mods, trap, consumed);
    }
}

/// **Ask every scroller around `node` to show its
/// [`Node::reveal_rect`]** — M95/T95.8
/// (`docs/reveal-decision.md` §1).
///
/// [`Event::Reveal`](crate::event::Event::Reveal) is offered to `node`
/// and then to each ancestor, up to the root, to the first that floats
/// its children ([`Node::floats_children`]:
/// a popup, whose content no scroller behind it holds), or to the root
/// of the open modal `node` is in (`trap`, [`modal_span`]; M98/T98.1,
/// R-m-close-1), with `ctx.local`
/// the rect's top-left from the receiving node. The walk does not stop at a consumer: one that
/// scrolled has put the rect inside its own box, so the rect is moved
/// there by the least distance and the walk goes on with it. Each
/// consumer is recorded, so the host lays it out. Answers whether any
/// scroller moved.
///
/// `rect` is the rect to show, in window coordinates; `None` is `node`'s
/// own ([`Node::reveal_rect`], or its focus ring's). **A repeater row is
/// shown by naming its repeater and the row's rect** (M99/T99.5,
/// R-n-agent-5): a row is no table node, so the walk starts at the
/// repeater, whose own `Event::Reveal` arm scrolls it into view, and goes
/// on outwards as for any node.
pub fn reveal<S: crate::event::App>(
    state: &mut S,
    st: &[NodeState],
    node: u32,
    rect: Option<[f32; 4]>,
    mods: crate::event::Mods,
    trap: Option<core::ops::Range<usize>>,
    consumed: &mut Consumed,
) -> bool {
    use crate::event::Event;
    let table = <S::Tree as crate::widget::Widget>::SUB_TABLE;
    let n = node as usize;
    if n >= table.len() || n >= st.len() {
        return false;
    }
    let mut r = match rect {
        Some(r) => r,
        None => state.tree().node(n).reveal_rect(st, n).unwrap_or_else(|| crate::ops::ring_rect(&st[n])),
    };
    let mut any = false;
    let root = walk_root(&trap, n);
    let mut i = n;
    loop {
        let s = &st[i];
        let ev = Event::Reveal { w: r[2] - r[0], h: r[3] - r[1] };
        let mut ctx = crate::event::EventCtx::for_event_with(node, ev, mods);
        ctx.node = i as u32;
        ctx.pos = Point { x: r[0], y: r[1] };
        ctx.local = Point { x: r[0] - s.pos.x, y: r[1] - s.pos.y };
        if state.tree_mut().node_mut(i).on_event(&ev, &ctx) {
            consumed.push(i);
            any = true;
            let b = crate::ops::rect_of(s);
            let dx = crate::ops::reveal_by(r[0], r[2], b[0], b[2]);
            let dy = crate::ops::reveal_by(r[1], r[3], b[1], b[3]);
            r = [r[0] - dx, r[1] - dy, r[2] - dx, r[3] - dy];
        }
        // **Not out of an open modal** — M98/T98.1 (R-m-close-1): a
        // modal's panel is placed by the overlay pass in window
        // coordinates, so no scroller behind it holds its rect, and
        // `Event::Reveal` reached a page ancestor on every Enter in a
        // dialog. `floats_children` below is the same rule for a popup.
        if i == root || table[i].parent == crate::desc::NO_PARENT {
            return any;
        }
        i = table[i].parent as usize;
        // **Not past a node that floats its children** — M97/T97.4
        // (R-k-close-4). A popup's content is placed by the overlay pass
        // in window coordinates, clamped into the window, so a scroller
        // behind the popup holds no rect of it: asked anyway, the page
        // scrolled by the focus ring's margin on every key a focused
        // list in a `Menu` took, and the clamp put the list back for the
        // next. The focus ring's clip walk stops at the same node
        // (`driver::paint_focus_ring`).
        if state.tree().node(i).floats_children() {
            return any;
        }
    }
}

/// **Offer a synthesized event to `node`, then to each ancestor until one
/// consumes it** — M57, shared by `Event::Focus` (A7) and
/// `Event::ScrollEnd` (B40). `ctx.target` names `node` throughout; the
/// consumer is recorded so the host marks it. Answers whether anything
/// took it.
///
/// **Not out of an open modal** — M98/T98.1: a walk from inside `trap`
/// ([`modal_span`]) ends at the modal's root, so a `Linger` on a modal's
/// words is not a page ancestor's. A caller with no overlay list passes
/// `None`.
#[must_use = "what consumed the event is in `consumed`; a caller that drops the answer never marks it (M97/T97.9)"]
pub fn deliver<S: crate::event::App>(
    state: &mut S,
    node: u32,
    ev: crate::event::Event,
    mods: crate::event::Mods,
    trap: Option<core::ops::Range<usize>>,
    consumed: &mut Consumed,
) -> bool {
    let table = <S::Tree as crate::widget::Widget>::SUB_TABLE;
    let Some(start) = Some(node as usize).filter(|&n| n < table.len()) else { return false };
    let mut ctx = crate::event::EventCtx::for_event_with(node, ev, mods);
    let root = walk_root(&trap, start);
    let mut i = start;
    loop {
        ctx.node = i as u32;
        if state.tree_mut().node_mut(i).on_event(&ev, &ctx) {
            consumed.push(i);
            return true;
        }
        // Not out of an open modal (M98/T98.1): a rest on a modal's words
        // reached a page ancestor's `Linger`.
        if i == root || table[i].parent == crate::desc::NO_PARENT {
            return false;
        }
        i = table[i].parent as usize;
    }
}

/// **Run the handler a consuming node named** — M84/T84.8
/// ([`Node::take_action`](crate::widget::Node::take_action)).
///
/// `i` consumed the event and `ctx` is what it was handed. If it names
/// node `i + k` and an action, that node's handler runs with the action as
/// `ctx.event` — the only route by which a value a gesture produced, and
/// only the widget can compute, reaches an application that owns it. A
/// node outside the table, or one with no handler, runs nothing. Behind
/// `std`, as the hook is.
#[cfg(feature = "std")]
#[inline(never)]
fn run_taken<S: crate::event::App>(state: &mut S, i: usize, ctx: &crate::event::EventCtx, consumed: &mut Consumed) {
    use crate::event::Handlers;
    let table = <S::Tree as crate::widget::Widget>::SUB_TABLE;
    let Some((k, action)) = state.tree_mut().node_mut(i).take_action() else { return };
    let node = i + k as usize;
    if node >= table.len() {
        return;
    }
    let mut ctx = *ctx;
    ctx.node = node as u32;
    ctx.event = crate::event::Event::Action { node: node as u32, action };
    if let Some(h) = state.tree().handler(crate::event::NodeSel { i: node, inner: None }) {
        h(state.state_mut(), &ctx);
        consumed.note_ran();
    }
}

/// [`dispatch`], with the hit supplied rather than computed.
///
/// **Why this exists:** [`dispatch_overlaid`] has already hit-tested
/// *with the overlays on top*, and the ordinary walk cannot reproduce
/// that result — a container rejects a point outside its own rect
/// before it ever reaches an out-of-flow child, which is exactly what an
/// overlay is. So `dispatch_overlaid` used to fall through to
/// `dispatch`, whose plain hit test answered `None`, and **no handler
/// inside an open popup could ever run** (M24/T24.2). Passing the hit
/// down is what makes "fall through to activation on the overlay's
/// node" — which the comment there already claimed — true.
///
/// `None` means "hit-test as usual", and is computed at the same point
/// in the sequence it always was, so a captured pointer still costs no
/// hit test.
///
/// **`trap` is the open modal's span** ([`modal_span`]) — M98/T98.1
/// (R-m-core-frame-1). Every ancestor walk here that starts inside it
/// ends at its root ([`walk_root`]): the arrow group's wrapper climb,
/// focus-on-press, pass 1, the activation redirect and pass 2, and a
/// context request's. A `Veil` declines what bubbles from its panel, so
/// before this an arrow on a modal's only button moved focus behind it,
/// and Enter, a press or a character nothing in the panel took reached a
/// page ancestor's handler. `None` from [`dispatch`] (the firmware's
/// path), which has no overlays.
#[allow(clippy::too_many_arguments)]
fn dispatch_at<S: crate::event::App>(
    state: &mut S,
    style: &[Style],
    st: &mut [NodeState],
    input: &mut crate::event::InputState,
    ev: &crate::event::Event,
    preset: Option<crate::hit::Hit>,
    trap: Option<core::ops::Range<usize>>,
    consumed: &mut Consumed,
) -> bool {
    use crate::event::{Event, EventCtx, Handlers, Key};
    use crate::widget::Widget;

    let table = <S::Tree as Widget>::SUB_TABLE;

    // **A secondary button never reaches the press machinery** —
    // M90/T90.2, for a caller that skips overlays ([`dispatch`], which is
    // what a firmware links). `dispatch_overlaid` filters before it
    // reaches here.
    if let Some(handled) = secondary(state, style, st, input, &crate::overlay::NoOverlays, ev, consumed) {
        return handled;
    }

    // Modifier state is carried *in* the queue and tracked here, so a
    // recorded session replays with the modifiers it was recorded with
    // (`docs/plan-desktop.md` T14.1). Handlers never see this event:
    // they read `ctx.mods`.
    if let Event::Modifiers(m) = ev {
        input.mods = *m;
        return true;
    }
    // **A cancel ends the gesture and activates nothing** — M44/T44.4.
    // The press is cleared as a release clears it, the capture holder is
    // told (it may keep drag state of its own), and the capture ends. No
    // hit test and no activation: a cancelled tap is not a click.
    if let Event::PointerCancel { x, y } = *ev {
        release_press(st, &mut input.pressed, &mut input.state_writes);
        input.press = None;
        let Some(cap) = input.capture.take() else { return false };
        let cap = cap as usize;
        if cap >= table.len() {
            return false;
        }
        let s = &st[cap];
        let p = Point { x, y };
        let cx = EventCtx {
            event: *ev,
            node: cap as u32,
            target: cap as u32,
            target_is_control: table[cap].is_focusable(),
            row: None,
            inner: 0,
            pos: p,
            local: Point { x: p.x - s.pos.x, y: p.y - s.pos.y },
            button: ev.button(),
            clicks: input.clicks,
            mods: input.mods,
        };
        let taken = state.tree_mut().node_mut(cap).on_event(ev, &cx);
        if taken {
            consumed.push(cap);
        }
        return taken;
    }
    // **The pointer is over nothing** — M92/T92.51 (R-g-mob-8). The
    // pointer left the window, or the finger lifted: the hover clears and
    // the node it was on is told, through the path a move off it takes.
    // A captured pointer keeps its hover until the capture ends, as a move
    // under capture does not re-hover. Handled when a node took the leave.
    if let Event::PointerLeft = *ev {
        if input.capture.is_some() {
            return false;
        }
        // By who took it, not what it appended (M95/T95.10, R-i-close-15):
        // the set de-duplicates, so a node that took an earlier event in
        // the pump took the leave and appended nothing.
        let mark = consumed.mark();
        track_hover(state, st, Hover::of(input), None, None, consumed);
        return consumed.taker_since(mark).is_some();
    }
    // **An assistive technology's action** — M54/T54.4. Its target must
    // be on screen, as focus must (C5): a node in a hidden branch is not
    // there to act on. Nor may it be disabled, or inside something that
    // is (M57/A16): a screen reader's press is a press, and a "Submit"
    // disabled during a request must not submit twice (M91/T91.10,
    // R-core-event-3). `Focus` is dispatch's own and moves focus to a
    // focusable node as Tab would; every other action is delivered below,
    // from its target, the way a key is from the focused node.
    if let Event::Action { node, action } = *ev {
        let n = node as usize;
        if n >= table.len() || gone(table.len(), style, st, n) || disabled_at(table, st, n) {
            return false;
        }
        if action == crate::event::Action::Focus {
            if !table[n].is_focusable() {
                return false;
            }
            input.focus = Some(node);
            input.focus_visible = true;
            return true;
        }
        // **"Show context menu" is a context request** — M90/T90.3, at
        // the centre of the target's rect, bubbling from it as a right
        // press does. Behind `std`, as the request is; a `no_std` build
        // delivers it as any other action, which no stock widget takes.
        #[cfg(feature = "std")]
        if action == crate::event::Action::ContextMenu {
            let s = &st[n];
            let p = Point { x: s.pos.x + s.size.w / 2.0, y: s.pos.y + s.size.h / 2.0 };
            return request_context(state, st, input.mods, node, p, &trap, consumed);
        }
    }
    // **Alt or Super with Left or Right is the application's** —
    // M104/T104.19 (issue #24, `Key::to_app`). Offered to no node and to
    // no arrow group, before either is asked, so it reaches the shell's
    // accelerators and `on_key` from any focus, as back and forward do in
    // a browser. Its release goes the same way. Unconsumed, so no focus
    // ring shows for it either (the `focus_visible` match below).
    if let Event::Key { key, .. } = *ev {
        if key.to_app(input.mods) {
            return false;
        }
    }

    // **Whether this key-down is an auto-repeat** — M57/A10. A host sends
    // a down per repeat and one up at the end, so a down for a key the
    // mask says is already held is a repeat. Only the activation keys are
    // tracked; the mask is a byte.
    let held_bit = |k: &Key| match k {
        Key::Enter => 1u8,
        Key::Space => 2u8,
        _ => 0u8,
    };
    let repeat = match ev {
        Event::Key { key, down: true } => {
            let bit = held_bit(key);
            let was = input.held & bit != 0;
            input.held |= bit;
            was
        }
        Event::Key { key, down: false } => {
            input.held &= !held_bit(key);
            false
        }
        _ => false,
    };
    // The press's click count survives to its release, where activation
    // happens (T14.3).
    if let Event::PointerDown { clicks, .. } = ev {
        input.clicks = *clicks;
    }
    // Whether a focus ring should show, decided by *what kind* of input
    // this is rather than by where focus lands (T15.6). Set before the
    // borrows below split `input`, and by event kind because that is
    // exactly what the distinction is: a keystroke that moves focus
    // makes the ring visible, a press hides it.
    match ev {
        Event::Key {
            key: Key::Tab | Key::Up | Key::Down | Key::Left | Key::Right,
            down: true,
        } => input.focus_visible = true,
        Event::PointerDown { .. } => input.focus_visible = false,
        _ => {}
    }
    let (focus, capture) = (&mut input.focus, &mut input.capture);
    let (mods, clicks) = (input.mods, input.clicks);

    // C5: focus that is no longer on screen does not keep receiving
    // keystrokes.
    //
    // The scenario: focus a control in `Either::A`, switch to `B`, keep
    // typing. The hidden branch is still in the table and still
    // focusable by index, so without this it takes every keystroke —
    // invisibly. Checked here, once, before anything is routed, rather
    // than at each use: `Host.focus` is public and a stale value can
    // arrive from anywhere.
    //
    // Both tests are needed. `visible` catches a styled-away node;
    // *area* catches the ones hidden by `layout` zeroing their subtree,
    // which is how `Option`, `Either` and a hidden subtree all express
    // absence — and none of those touches `Style::visible`.
    //
    // **The same test ends a capture** (M44/T44.3, R3-F4): see the
    // capture block below.
    if let Some(f) = *focus {
        if gone(table.len(), style, st, f as usize)
            // Disabled since it was focused (M57/A16).
            || disabled_at(table, st, f as usize)
        {
            *focus = None;
        }
    }

    // Focus is published into the state array by the public entry
    // points, **after** the event has moved it — `publish_focus`.

    // C5: Tab moves focus in declaration order, which for a pre-order
    // table is simply the next focusable index, wrapping. Consumed here
    // — it never reaches a handler, the way it never does on any
    // platform.
    if matches!(ev, crate::event::Event::Key { key: crate::event::Key::Tab, down: true }) {
        // **The focused widget first** — M57/B25, as arrows are (A11). A
        // control with more than one stop inside one node — a range
        // slider's two handles — takes Tab to move between them, and lets
        // it go at its last stop. Its `Key::Tab` arm was dead code, because
        // this consumed every Tab before any widget saw it.
        if let Some(f) = (*focus).filter(|&f| (f as usize) < table.len()) {
            let cx = crate::event::EventCtx::for_event_with(f, *ev, mods);
            if state.tree_mut().node_mut(f as usize).on_event(ev, &cx) {
                consumed.push(f as usize);
                return true;
            }
        }
        // Shift+Tab goes back, which is half of what Tab means and was
        // missing until T15.6 — a form you can only walk forwards is a
        // form you cannot correct.
        //
        // **Inside the open modal's span, from any focus** — M100/T100.0,
        // R-o-core-frame-1. This walked the whole table, and `overlaid`
        // takes Tab itself only when the topmost non-passive overlay is the
        // modal or a menu Tab closes: under a window-anchored snackbar in a
        // dialog, Tab walked to the page behind it and Enter pressed what
        // it landed on. `None` focus included (a control disabled after it
        // took focus), as the modal's own branch walks it. A modal with
        // nothing focusable keeps focus where it is (M44/T44.9).
        let scope = scope_of(&trap, table.len());
        let to = if mods.has(crate::event::Mods::SHIFT) {
            prev_focusable_in(table, st, style, *focus, &scope)
        } else {
            next_focusable_in(table, st, style, *focus, &scope)
        };
        if to.is_some() || trap.is_none() {
            *focus = to;
        }
        return true;
    }

    // Arrows move focus **within the current group** — T15.6.
    //
    // A group is the focused node's parent: that is what a radio group,
    // a toolbar or a menu is, and it needs no new field to express. It
    // takes effect only when the parent has another focusable child.
    //
    // **A widget that uses arrows owns them** — M44/T44.1
    // (`docs/plan-input-semantics.md` §2.1). Until then this ran before
    // the widget and never asked, so a text field beside a button could
    // not move its caret: the arrow moved focus instead (R3-F1, R10-F3).
    // Now a focused node answering [`Node::owns_arrows`] skips the rule
    // entirely and the key reaches Pass 1 below, which records it in
    // `Consumed` like any other key the widget takes — the fix adds no
    // call site that could forget to (§0 rule 2). Whether the widget then
    // consumes the key does not matter: an arrow at a field's edge stays
    // in the field, as on every desktop platform.
    //
    // **The group is walked, not collected** (R3-F9). It used to be
    // gathered into a sixteen-slot buffer, so a member past the
    // sixteenth was unreachable and an arrow on one was a dead key. The
    // walk scans the parent's subtree from the focused index, in the
    // arrow's direction, wrapping, for the next focusable child of the
    // same parent: O(subtree), no allocation, no cap.
    //
    // [`Node::owns_arrows`]: crate::widget::Node::owns_arrows
    if let crate::event::Event::Key { key, down: true } = ev {
        use crate::event::Key;
        let dir = match key {
            Key::Down | Key::Right => 1i32,
            Key::Up | Key::Left => -1,
            _ => 0,
        };
        if dir != 0 {
            // **The focused widget first** — M57/A11. Grouping ran before
            // anything was asked, so a text field or a slider in a row
            // beside a button lost Left and Right to focus movement the
            // moment the row had two focusable children
            // (`docs/widget-audit.md` X11). The widget is offered the key;
            // only one that declines it — a button, a toggle — lets the
            // arrow move focus through its group.
            if let Some(f) = (*focus).filter(|&f| (f as usize) < table.len()) {
                let cx = crate::event::EventCtx::for_event_with(f, *ev, mods);
                if state.tree_mut().node_mut(f as usize).on_event(ev, &cx) {
                    consumed.push(f as usize);
                    // What the arrow produced, as every other consuming
                    // path hands it over (M92/T92.72: a slider's
                    // `on_change` missed its arrow keys).
                    #[cfg(feature = "std")]
                    run_taken(state, f as usize, &cx, consumed);
                    return true;
                }
            }
            if let Some(f) = *focus {
                let i = f as usize;
                if i < table.len()
                    && table[i].parent != crate::desc::NO_PARENT
                    && !state.tree().node(i).owns_arrows()
                {
                    // **Through wrappers** — M57/B13. The group was the
                    // focused node's parent, so a radio inside a
                    // `Labelled` (or any row pairing it with its words)
                    // was its parent's only focusable and the arrows did
                    // nothing. Climb while the ancestor holds just this
                    // one focusable: that ancestor *stands for* it among
                    // its own siblings.
                    //
                    // **Each wrapper climbed through is asked first.** A
                    // composite whose only focusable is its own part — a
                    // pick list's field — handles the arrow itself (Down
                    // opens it), and climbing past it moved focus to the
                    // next pick list instead: `chooser_closes.rs` caught
                    // it. One that takes the key ends the walk; one that
                    // declines (`Labelled`) is climbed through.
                    //
                    // **Not out of an open modal** — M98/T98.1
                    // (R-m-core-frame-1): the climb ends at the modal's
                    // root, whose group is the modal's own. A dialog with
                    // one button climbed to the page, whose group held
                    // the control beside the modal, and Right moved focus
                    // behind it.
                    let root = walk_root(&trap, i);
                    let mut p = table[i].parent as usize;
                    while p != root
                        && table[p].parent != crate::desc::NO_PARENT
                        && sole_focusable(table, st, style, p) == Some(i)
                    {
                        let mut cx = crate::event::EventCtx::for_event_with(f, *ev, mods);
                        cx.node = p as u32;
                        if state.tree_mut().node_mut(p).on_event(ev, &cx) {
                            consumed.push(p);
                            return true;
                        }
                        p = table[p].parent as usize;
                    }
                    // Counted and indexed straight from the walk: a group
                    // is a handful of controls, and walking it twice costs
                    // less than the buffer it would take to hold it.
                    let members = || group_members(table, st, style, p);
                    let n = members().count();
                    // One focusable child is not a group: the key
                    // belongs to the widget, which is what keeps Left
                    // and Right editing text inside a field.
                    if n > 1 {
                        if let Some(k) = members().position(|x| x as u32 == f) {
                            let j = if dir > 0 { (k + 1) % n } else { (k + n - 1) % n };
                            let Some(to) = members().nth(j).map(|x| x as u32) else { return false };
                            *focus = Some(to);
                            // A radio's selection follows the arrow
                            // (`Node::selects_on_focus`): run its handler
                            // as activation would.
                            if state.tree().node(to as usize).selects_on_focus() {
                                let sel = crate::event::NodeSel { i: to as usize, inner: None };
                                if let Some(h) = state.tree().handler(sel) {
                                    let cx = crate::event::EventCtx::for_event_with(to, *ev, mods);
                                    h(state.state_mut(), &cx);
                                    consumed.note_ran();
                                }
                            }
                            return true;
                        }
                    }
                }
            }
        }
    }

    // Pointer capture — M11/T11.2.
    //
    // **Before the hit test**, deliberately. A drag has to keep reaching
    // the control it started on after the pointer has left it, and once
    // it has, hit testing finds nothing and the pointer arm below
    // returns early — so a capture checked after it would never fire in
    // the one case it exists for. That is not hypothetical: it is what
    // the first version of this did, and the slider stopped following
    // the pointer the moment it left the track.
    //
    // A captured node is addressed **directly**, with no walk, which is
    // also how M9's objection to routing `PointerMove` stays answered:
    // moves cost one call when a gesture is in flight and nothing
    // otherwise.
    //
    // **A capture ends when its node leaves the screen** — M44/T44.3,
    // R3-F4, C5's rule applied to the pointer. A slider hidden mid-drag
    // (an `Either` switched away, a styled-away subtree) used to keep
    // every move until the release, changing a value nobody could see.
    // So a captured node that is gone loses the capture and the press
    // with it — pressed bits, the press shade, the press latch — and the
    // event falls through to ordinary dispatch rather than reaching it.
    //
    // **And when its node is disabled** — M95/T95.10 (R-i-frame-4), M57/A16
    // and C5's focus rule applied to the pointer: a slider disabled while
    // held took every move until the release, changing a value nobody
    // could change.
    if let Some(cap) = *capture {
        let cap = cap as usize;
        if cap < table.len() && (gone(table.len(), style, st, cap) || disabled_at(table, st, cap)) {
            *capture = None;
            release_press(st, &mut input.pressed, &mut input.state_writes);
            input.press = None;
        } else if cap >= table.len() {
            *capture = None;
        } else if let Some(p) = ev.position() {
            if matches!(ev, Event::PointerMove { .. } | Event::PointerUp { .. }) {
                if matches!(ev, Event::PointerUp { .. }) {
                    release_press(st, &mut input.pressed, &mut input.state_writes);
                    // The gesture the capture held ends here, and a
                    // captured release activates nothing (T44.2).
                    input.press = None;
                }
                let s = &st[cap];
                let cx = EventCtx {
                    event: *ev,
                    node: cap as u32,
                    target: cap as u32,
                    target_is_control: table[cap].is_focusable(),
                    row: None,
                    inner: 0,
                    pos: p,
                    // Relative to the *captured* node, not to whatever
                    // the pointer is over — the whole point.
                    local: Point { x: p.x - s.pos.x, y: p.y - s.pos.y },
                    button: ev.button(),
                    clicks,
                    mods,
                };
                let taken = state.tree_mut().node_mut(cap).on_event(ev, &cx);
                if taken {
                    consumed.push(cap);
                    // A drag's value reaches the application (M84/T84.8).
                    #[cfg(feature = "std")]
                    run_taken(state, cap, &cx, consumed);
                }
                if matches!(ev, Event::PointerUp { .. }) {
                    *capture = None;
                }
                return taken;
            }
        }
    }

    // What a positionless event is addressed to: an action's own node,
    // a key's focused one (M54/T54.4).
    let key_target = match *ev {
        Event::Action { node, .. } => Some(node),
        _ => *focus,
    };
    // The press a release completes, taken from `input` as the release
    // arrives (T44.2): `Some(None)` is a release with no press latched.
    let mut released: Option<Option<crate::event::PressLatch>> = None;
    let (start, mut ctx, inner) = match ev.position() {
        Some(p) => {
            let hit = match preset {
                Some(h) => Some(h),
                None => state.tree().hit(st, 0, p.x, p.y),
            };

            // C6: pointer state, before anything can return early.
            // Hover follows the pointer; press latches on down and
            // releases on up *wherever* the pointer then is — a button
            // must un-press when you drag off it and let go, which is
            // why the release clears the *pressed* node rather than the
            // hit one. The indices go into `input` beside the bits, so the
            // host can see that they changed (M25/T25.0) — and so that a
            // change writes the two nodes it concerns and no others
            // (M44/T44.6): these were sweeps of the whole state array,
            // twice per move.
            match ev {
                Event::PointerMove { .. } => {
                    // **The node the pointer left is told** — M57/B50.
                    let hover = Hover {
                        hovered: &mut input.hovered,
                        inner: &mut input.hover_inner,
                        pointer: &mut input.pointer,
                        writes: &mut input.state_writes,
                        mods,
                    };
                    track_hover(state, st, hover, hit, Some(p), consumed);
                }
                Event::PointerDown { .. } => {
                    // Through `track_hover`, as a move is — M91/T91.13,
                    // R-core-event-8. A press with no move before it (the
                    // agent's `input.click`, a touch tap) moved `hovered`
                    // without telling the node it left, so a tree's row
                    // stayed lit.
                    let hover = Hover {
                        hovered: &mut input.hovered,
                        inner: &mut input.hover_inner,
                        pointer: &mut input.pointer,
                        writes: &mut input.state_writes,
                        mods,
                    };
                    track_hover(state, st, hover, hit, Some(p), consumed);
                    // A press with one still held (a second pointer)
                    // lets the first go, so no bit is left behind.
                    release_press(st, &mut input.pressed, &mut input.state_writes);
                    if let Some(h) = hit {
                        st[h.node as usize].pressed = true;
                        input.state_writes.add(1);
                        input.pressed = Some(h.node);
                    }
                    // The press's identity, for the release to compare
                    // against (T44.2).
                    input.press = hit.map(|h| crate::event::PressLatch {
                        node: h.node,
                        row: h.inner.map(|x| x.row),
                        generation: state.tree().node(h.node as usize).row_generation(),
                    });
                }
                Event::PointerUp { .. } => {
                    release_press(st, &mut input.pressed, &mut input.state_writes);
                    released = Some(input.press.take());
                }
                _ => {}
            }

            let Some(h) = hit else { return false };
            // A disabled control takes nothing — no press, no focus, no
            // activation (M57/A16). Its pointer state above still tracks,
            // so the frame is consistent; nothing acts on it.
            if disabled_at(table, st, h.node as usize) {
                return false;
            }
            if matches!(ev, Event::PointerDown { .. }) {
                // Focus moves to the deepest focusable node on the hit
                // chain, or clears — what clicking the background does —
                // unless the chain reaches a `KEEPS_FOCUS` node first: a
                // field's own popup list, pressed, leaves the field
                // focused.
                let mut f = None;
                let mut i = h.node as usize;
                // Not to a focusable ancestor behind an open modal
                // (M98/T98.1).
                let root = walk_root(&trap, i);
                loop {
                    if table[i].is_focusable() {
                        f = Some(i as u32);
                        break;
                    }
                    if table[i].keeps_focus() {
                        f = *focus;
                        break;
                    }
                    if i == root || table[i].parent == crate::desc::NO_PARENT {
                        break;
                    }
                    i = table[i].parent as usize;
                }
                *focus = f;
            }
            let ctx = EventCtx {
                event: *ev,
                node: h.node,
                target: h.node,
                target_is_control: table.get(h.node as usize).is_some_and(|d| d.is_focusable()),
                row: h.inner.map(|x| x.row),
                inner: h.inner.map_or(0, |x| x.node),
                pos: p,
                local: h.local,
                button: ev.button(),
                clicks,
                mods,
            };
            (h.node as usize, ctx, h.inner.map(|x| (x.row, x.node)))
        }
        // A key goes to the focused node; an action to its own target,
        // checked on screen above (M54/T54.4).
        None => match key_target {
            // Bounds-checked where the index *enters*, not where it is
            // used: `Host.focus` is public, and a hot reload can shrink
            // the tree under a focus set against the old one. `table[i]`
            // below would then panic on a safe API.
            // `docs/plan-review-fixes.md` F1.8.
            Some(f) if (f as usize) < table.len() => {
                // **Shift+F10 and the Menu key ask for a context menu** —
                // M90/T90.3, at the focused node's bottom-left (the point
                // under it), bubbling from it. A request nothing consumed
                // lets the key go on as a key, so a tree with no context
                // menu still hands Shift+F10 to the application's key
                // hook. Exactly Shift: Ctrl+Shift+F10 is another shortcut.
                // Here, on the key's own path, so no pointer event pays
                // for the test (K90b, `docs/results-desktop-integration.md`
                // T90.3).
                #[cfg(feature = "std")]
                if let Event::Key { key, down: true } = *ev {
                    if key == Key::Menu || (key == Key::F(10) && mods == crate::event::Mods::SHIFT) {
                        let s = &st[f as usize];
                        let p = Point { x: s.pos.x, y: s.pos.y + s.size.h };
                        if request_context(state, st, mods, f, p, &trap, consumed) {
                            return true;
                        }
                    }
                }
                let mut cx = EventCtx::for_event_with(f, *ev, mods);
                // **Enter or Space on a list activates its active row**
                // (M44/T44.10): the selection and `ctx.row` a click on
                // that row would have produced.
                let act = if matches!(
                    ev,
                    Event::Key { key: Key::Enter | Key::Space, down: true }
                        | Event::Action { action: crate::event::Action::Default, .. }
                ) {
                    state.tree().node(f as usize).active_row()
                } else {
                    None
                };
                cx.row = act.map(|x| x.row);
                cx.inner = act.map_or(0, |x| x.node);
                (f as usize, cx, act.map(|x| (x.row, x.node)))
            }
            Some(_) => {
                *focus = None;
                return false;
            }
            // C1: a keystroke with nothing focused is not an error, it
            // is a keystroke nobody wanted. Reported as unhandled so a
            // shell can use it for an accelerator.
            None => return false,
        },
    };

    // **A move is not routed; a hover is** (M27/T27.11, finding 3).
    //
    // The move's only consumer is the hover state set above — routing it
    // would make a `Slider` follow a pointer nobody pressed, which
    // `tests/slider.rs` pins. But a widget that paints *rows* has to
    // learn which row, and had no way to: capture is the only path a
    // move ever took, and capture follows a press. So the move is
    // re-asked as `Event::Hover` and offered to the node it is over,
    // once, without the ancestor walk — a container has the hover bit in
    // its own `NodeState` and does not need this.
    if let Event::PointerMove { x, y } = *ev {
        let hover = Event::Hover { x, y };
        let mut hctx = ctx;
        hctx.event = hover;
        // A consumer is recorded, as on every other consuming path
        // (R-core-event-2, `docs/results-review-26ff183.md`). Without the
        // record, a split application under `Boundaries` never marks a
        // widget whose layout follows its hover: a `MenuBar` switched to
        // another menu by hover kept the old menu's height.
        let took = state.tree_mut().node_mut(start).on_event(&hover, &hctx);
        if took {
            consumed.push(start);
        }
        return took;
    }

    // Pass 1 — C3: the widget itself, deepest first.
    //
    // Until 2026-09-04 `dispatch` returned here for everything but
    // `PointerUp`, so `input.type` and `input.scroll` were enqueued,
    // drained and dropped: finished-but-unreachable, the failure mode
    // `crates/fulgurite-agent/src/audit.rs` exists to catch. A
    // scroller consumes a wheel here; a text field will consume a
    // keystroke. The `bool` is also C4's scroll chaining — a scroller at
    // its end declines and its parent gets the event.
    // The row detail belongs to the node actually hit, and *both* walks
    // start there — so pass 1 must not leave the ctx it cleared for the
    // ancestors behind for pass 2. Saved and restored rather than
    // rebuilt: a fresh ctx would have to re-derive `local`, which only
    // the hit knows.
    let (row0, inner0, local0) = (ctx.row, ctx.inner, ctx.local);
    // **`local` is re-derived at each node the event reaches** — M57/A4.
    // It stayed the hit node's, so a container that declined nothing read
    // its child's coordinates as its own. `target` keeps naming the node
    // the event was aimed at, so the container can tell the two apart.
    let pointed = ev.position().is_some();
    let local_at = |st: &[NodeState], i: usize, ctx: &EventCtx| Point {
        x: ctx.pos.x - st[i].pos.x,
        y: ctx.pos.y - st[i].pos.y,
    };
    {
        // Not out of an open modal (M98/T98.1): what the panel declined is
        // not a page ancestor's.
        let root = walk_root(&trap, start);
        let mut i = start;
        loop {
            ctx.node = i as u32;
            if i != start {
                ctx.row = None;
                ctx.inner = 0;
                if pointed {
                    ctx.local = local_at(st, i, &ctx);
                }
            }
            if state.tree_mut().node_mut(i).on_event(ev, &ctx) {
                consumed.push(i);
                // A node that consumed a press owns the gesture until
                // the release, wherever the pointer then goes.
                if matches!(ev, Event::PointerDown { .. }) {
                    *capture = Some(i as u32);
                }
                // What the gesture produced, for the application's
                // handler (M84/T84.8; `Node::take_action`).
                #[cfg(feature = "std")]
                run_taken(state, i, &ctx, consumed);
                return true;
            }
            if i == root || table[i].parent == crate::desc::NO_PARENT {
                break;
            }
            i = table[i].parent as usize;
        }
    }
    ctx.row = row0;
    ctx.inner = inner0;
    ctx.local = local0;

    // Pass 2 — activation: the application's handler.
    //
    // These stay *click* handlers, which is what every one written so
    // far assumes: `|c, _| c.count += 1` ignores the ctx entirely, so
    // routing arbitrary keys to it would make every keystroke press
    // every button. A **left** release activates: a `Right` or `Middle`
    // one never gets this far, stopped before pass 1 by `secondary`
    // (M90/T90.2), so the `PointerUp { .. }` below is a left one. Enter
    // and Space on the focused node activate too —
    // keyboard activation, which is what makes a `Button` reachable
    // without a pointer at all, and Space is what every desktop toolkit
    // toggles a checkbox with. (Space arrived with `Key::Space` in
    // M11/T11.1; until M44/T44.5 this comment still said it did not
    // activate, directly above the line that makes it — the checks verify
    // that backticked identifiers exist, not that prose is true.)
    //
    // **A pointer click is a press and a release on the same item** —
    // M44/T44.2 (`docs/plan-input-semantics.md` §2.2). A handler runs on
    // the release only if its node also contains the press, so a drag
    // from one button to another activates neither — the release is
    // offered up the chain, as on the web, and fires on the nearest node
    // holding both ends that has a handler. A row's handler also needs
    // the same row, under the same `row_generation`: an insertion between
    // press and release puts a different item under a pointer that never
    // moved, and that click is cancelled rather than delivered to it.
    //
    // Space activates as well, since M11/T11.1 gave `Key` a variant for
    // it. **Once per press, not once per auto-repeat** — M57/A10. Both
    // keys activate on the down, and a held key sends a down per repeat,
    // so holding Enter pressed a button a dozen times. `repeat` is
    // derived above from the held-key mask: a down for a key already down.
    let activates = matches!(
        ev,
        Event::PointerUp { .. }
            | Event::Key { key: Key::Enter, down: true }
            | Event::Key { key: Key::Space, down: true }
            | Event::Action { action: crate::event::Action::Default, .. }
    ) && !repeat;
    if !activates {
        return false;
    }

    // **A key may activate a row the keyboard is on** — M57/B21. A
    // `Select`'s rows are the application's, virtual and never focused;
    // Enter on its trigger ran the trigger's handler, so a keyboard user
    // could open the menu and never choose from it. An ancestor of the
    // focus that answers `activation_redirect` names the row, and the walk
    // starts there with the row in `ctx`, exactly as a click on it would.
    let (start, inner) = {
        let (mut start, mut inner) = (start, inner);
        if matches!(ev, Event::Key { .. }) {
            // Not to a redirect behind an open modal (M98/T98.1).
            let root = walk_root(&trap, start);
            let mut k = start;
            loop {
                if let Some((node, row, tnode)) = state.tree().node(k).activation_redirect(k) {
                    start = node as usize;
                    inner = Some((row, tnode));
                    ctx.row = Some(row);
                    ctx.inner = tnode;
                    break;
                }
                if k == root || table[k].parent == crate::desc::NO_PARENT {
                    break;
                }
                k = table[k].parent as usize;
            }
        }
        (start, inner)
    };

    // What the release is over, for comparing with the press.
    let now = released.map(|press| (press, state.tree().node(start).row_generation()));
    activation_walk(state, st, start, inner, ctx, now, pointed, &trap, consumed)
}

/// **Pass 2, the activation walk** — the application's handler, from
/// `start` (with the row detail `inner` there only) up its ancestors, not
/// out of an open modal (M98/T98.1): Enter on a dialog's words ran a page
/// ancestor's. `now` is a release's latched press and the row generation
/// it is compared under (M44/T44.2), `None` for a key or an action.
///
/// Shared by [`dispatch`]'s pass 2 and [`activate_row`] (M99/T99.7), so a
/// platform's Click on a row and a pointer's click on it reach one walk.
#[inline(always)]
#[allow(clippy::too_many_arguments)]
fn activation_walk<S: crate::event::App>(
    state: &mut S,
    st: &[NodeState],
    start: usize,
    inner: Option<(u64, u32)>,
    mut ctx: crate::event::EventCtx,
    now: Option<(Option<crate::event::PressLatch>, u64)>,
    pointed: bool,
    trap: &Option<core::ops::Range<usize>>,
    consumed: &mut Consumed,
) -> bool {
    use crate::event::{Handlers, NodeSel};
    let table = <S::Tree as crate::widget::Widget>::SUB_TABLE;
    let root = walk_root(trap, start);
    let mut i = start;
    loop {
        ctx.node = i as u32;
        if i != start {
            // Only the node actually hit owns the row detail.
            ctx.row = None;
            ctx.inner = 0;
            if pointed {
                ctx.local = Point { x: ctx.pos.x - st[i].pos.x, y: ctx.pos.y - st[i].pos.y };
            }
        }
        let sel = NodeSel { i, inner: if i == start { inner } else { None } };
        // Copy the handler out; the shared borrow of the tree ends here,
        // before `&mut S` exists.
        let handler = state.tree().handler(sel);
        let same_item = match now {
            None => true, // a key, not a release
            Some((press, generation)) => {
                press_is_within(table, press, i, sel.inner.map(|x| x.0), start, generation)
            }
        };
        if let (Some(h), true) = (handler, same_item) {
            // **`state_mut()`, not `state`** — M33. A handler
            // receives `A::State`, which is the application itself
            // unless it named a `#[state]` field. When it did, the tree
            // is not reachable from here at all.
            h(state.state_mut(), &ctx);
            // **The node that activated took the input** — M97/T97.2,
            // R-k-close-1: so `reveal_owed` sees the focused control take
            // its Enter, Space or Default (a button scrolled away was
            // pressed unseen). Not pushed: a handler writes application
            // state, which the bindings mark (M29/T29.6), and marking the
            // activated node too would lay it out on every click.
            consumed.took(i);
            consumed.note_ran();
            return true;
        }
        if i == root || table[i].parent == crate::desc::NO_PARENT {
            return false;
        }
        i = table[i].parent as usize;
    }
}

/// **A platform's Click on a row's control** — M99/T99.7 (R-n-shell-1,
/// `docs/plan-review-fixes-a78486f0.md`).
///
/// A row of a `List`, `Repeat` or `Dyn`, or a link of a `LinkedMarkdown`,
/// is no table node, so an [`Event::Action`](crate::event::Event::Action)
/// cannot name it, and `Event` stays 16 B. The window used to press and
/// release at the row's centre instead, which reached whatever lay under
/// it: the control below a scroller for a row half out of view, the
/// control stacked over a row, nothing for a row scrolled away, and
/// answered `true` each time. This starts [`dispatch`]'s activation walk
/// at `owner` with the row detail `(row, template node)` (an id's three
/// fields, [`crate::observe::instance_id`]), exactly as the key path's
/// `activation_redirect` does: the row's own handler with `ctx.row` set,
/// whatever covers it.
///
/// Refused, answering `false`: an owner outside the table, off screen
/// (C5) or disabled (M57/A16, M91/T91.10), one outside the open modal's
/// `trap` ([`modal_span`], as an action is, M97/T97.1), and a row no
/// handler answers for (none bubbles to an ancestor that does).
#[cfg(all(feature = "std", feature = "a11y"))]
#[must_use = "what consumed the event is in `consumed`; a caller that drops the answer never marks it (M97/T97.9)"]
#[allow(clippy::too_many_arguments)]
pub fn activate_row<S: crate::event::App>(
    state: &mut S,
    style: &[Style],
    st: &[NodeState],
    owner: u32,
    row: u64,
    template: u32,
    mods: crate::event::Mods,
    trap: Option<core::ops::Range<usize>>,
    consumed: &mut Consumed,
) -> bool {
    use crate::event::{Action, Event, EventCtx};
    let table = <S::Tree as crate::widget::Widget>::SUB_TABLE;
    let start = owner as usize;
    if start >= st.len() || gone(table.len(), style, st, start) || disabled_at(table, st, start) {
        return false;
    }
    if trap.as_ref().is_some_and(|r| !r.contains(&start)) {
        return false;
    }
    // The row's own handler or nothing: a row advertises Click because its
    // control has one, and a page ancestor's is not what it advertised.
    if crate::event::Handlers::handler(state.tree(), crate::event::NodeSel { i: start, inner: Some((row, template)) }).is_none() {
        return false;
    }
    let mut ctx = EventCtx::for_event_with(owner, Event::Action { node: owner, action: Action::Default }, mods);
    ctx.row = Some(row);
    ctx.inner = template;
    activation_walk(state, st, start, Some((row, template)), ctx, None, false, &trap, consumed)
}

/// Whether a release's candidate handler at `i` completes the latched
/// press — M44/T44.2.
///
/// `row` is the release's row when `i` is the hit node and the hit was on
/// a row; then the press must be on that node, that row, under the same
/// `generation`. Otherwise `i` must contain the press's node: `i` is the
/// press's node or one of its ancestors. A release with nothing latched
/// completes nothing.
fn press_is_within(
    table: &[crate::desc::NodeDesc],
    press: Option<crate::event::PressLatch>,
    i: usize,
    row: Option<u64>,
    start: usize,
    generation: u64,
) -> bool {
    let Some(p) = press else { return false };
    if let Some(row) = row {
        return i == start
            && p.node as usize == start
            && p.row == Some(row)
            && p.generation == generation;
    }
    let mut j = p.node as usize;
    loop {
        if j == i {
            return true;
        }
        if j >= table.len() || table[j].parent == crate::desc::NO_PARENT {
            return false;
        }
        j = table[j].parent as usize;
    }
}

/// **Where focus goes back to when overlays open and close** —
/// M44/T44.9 (`docs/plan-input-semantics.md` §2.3).
///
/// For each overlay in `ov` that has no record yet, records the focus it
/// opened over. For each record whose overlay is no longer in `ov` — it
/// was closed by something other than the pass, as a `Veil` is closed by
/// its application — drops the record, and if focus was inside that
/// overlay or is gone (C5), returns it: to the recorded node if that is
/// still on screen, else to the overlay's owner if the owner can take
/// focus. A focus the user moved elsewhere is left alone.
///
/// The pass calls this at the start of every overlaid dispatch; a host
/// that paints calls it at the start of a frame as well, so a veil its
/// application closed hands focus back without waiting for input.
/// Returns whether focus changed, and publishes the change into `st`
/// when it did. **It tells nobody**: a caller sends the
/// [`Event::Focus`](crate::event::Event::Focus) pair with [`tell_focus`],
/// as [`dispatch_overlaid_into`] does and the driver's focus funnel does
/// for its two calls (M94/T94.1, R-h-frame-1). Four records are kept, which is four
/// overlays open at once; past that an overlay opens with no record, and
/// this neither moves focus into it nor back out of it: a host with a
/// driver makes both moves in `settle_overlay_focus` instead, for the
/// topmost non-passive overlay (M96/T96.0, R-j-close-2). It used to move
/// focus in anyway, unrecorded, and the move kept the driver's settle
/// from recording it, so focus never came back.
pub fn settle_overlays<S: crate::event::App, O: crate::overlay::OverlaySink>(
    state: &S,
    style: &[Style],
    st: &mut [NodeState],
    input: &mut crate::event::InputState,
    ov: &O,
) -> bool {
    let table = <S::Tree as crate::widget::Widget>::SUB_TABLE;
    let open = |o: u32| (0..ov.len()).any(|k| ov.at(k) == o);
    let before = input.focus;
    for k in 0..input.overlay_return.len() {
        let Some((o, back)) = input.overlay_return[k] else { continue };
        if open(o) {
            continue;
        }
        input.overlay_return[k] = None;
        let span = crate::style::subtree_range(table, o as usize);
        let lost = input.focus.is_some_and(|f| span.contains(&(f as usize)) || gone(table.len(), style, st, f as usize));
        if lost {
            input.focus = return_target(table, style, st, back, o);
        }
    }
    for k in 0..ov.len() {
        let o = ov.at(k);
        if input.overlay_return.iter().flatten().any(|&(r, _)| r == o) {
            continue;
        }
        // **No record, no move** — M96/T96.0, R-j-close-2. With the four
        // slots full this still moved focus into the overlay and kept no
        // record of where from, and the move also kept the driver's
        // `settle_overlay_focus` (which would have recorded it) from
        // acting: so a menu opened past four other overlays took focus and
        // never gave it back. Unrecorded, the move is the driver's.
        let Some(slot) = input.overlay_return.iter_mut().find(|s| s.is_none()) else { continue };
        *slot = Some((o, input.focus));
        // **An overlay that opens takes focus** (M44/T44.10): its first
        // focusable node — a menu's list, a dialog's first control — so
        // the next arrow or Tab acts on what just opened, whether it was
        // opened by a key or by a click (every desktop dropdown answers
        // Down after a click opened it). Never a passive overlay: a
        // tooltip that appeared under a hover must not take focus from
        // what the user is typing into. An overlay with nothing
        // focusable — a chooser whose list is drawn, not focused —
        // leaves focus where it is. The rule is
        // [`overlay_takes_focus`], which the driver asks too (M95/T95.2).
        if overlay_takes_focus(state.tree().node(o as usize)) {
            if let Some(f) = next_focusable_in(table, st, style, None, &FocusScope::subtree(table, o as usize)) {
                input.focus = Some(f);
            }
        }
    }
    let moved = input.focus != before;
    if moved {
        publish_focus(st, input);
    }
    moved
}

/// **Whether an overlay that opens takes focus** — the one passivity
/// rule, M95/T95.2 (R-i-frame-1).
///
/// A *passive* overlay — one whose dismissal does not consume the press
/// (a tooltip, a toast) and that is not modal — never takes focus from
/// what the user is typing into. Everything else does: a menu, a
/// dialog, a `Veil` (whose dismissal does not consume a press for a
/// different reason, and which is modal). Asked by
/// [`settle_overlays`], by the driver's `settle_overlay_focus` and by
/// the frame's step 13, which owes that settle a pump: the first refused
/// a passive overlay and the other two never asked, so a passive `Popup`
/// with a button took focus from a field being typed into.
pub fn overlay_takes_focus(node: &dyn crate::widget::Node) -> bool {
    node.dismissal_consumes_press() || node.is_modal()
}

/// **The topmost overlay that is not passive** — M96/T96.0
/// (R-j-frame-2, R-j-frame-3): the entry every overlay rule about focus
/// asks about, through [`overlay_takes_focus`].
///
/// A passive overlay (a tooltip, a toast) is drawn over everything and
/// holds no focus, so it is never the overlay focus belongs to. The
/// rules used to ask about the topmost entry of any kind, and a tooltip
/// opens whenever its control has keyboard focus: so the focus ring of a
/// tipped control was suppressed (the tip was topmost and the control
/// not inside it), and a tip shown inside a modal turned the modal's Tab
/// trap off (Tab passed through as it does for a passive overlay).
///
/// Asked by the Tab rule in [`dispatch_overlaid_into`], and by the
/// driver's focus ring, its overlay focus settle and its frame step 13.
/// **Escape is the one rule that addresses the topmost entry of any
/// kind**: it dismisses a tooltip before the dialog under it, which is
/// what WCAG 1.4.13 asks of content shown on focus. Any kind but a
/// window-anchored passive one, a toast, while something else is open
/// ([`escape_target`], M104/T104.2).
/// `tools/source-index/tests/overlay_readers.rs` (M98/T98.14) holds every
/// read of an overlay sink whose type is declared to this function, the
/// trap routine, the overlay machinery that walks every entry, or a rule
/// with its case in `tests/overlay_passive_tip.rs`, and names each
/// caller's case there.
pub fn top_active<W: crate::widget::Node + ?Sized, O: crate::overlay::OverlaySink>(
    tree: &W,
    st: &[NodeState],
    ov: &O,
) -> Option<crate::overlay::Deferred> {
    (0..ov.len())
        .rev()
        .map(|k| ov.entry(k))
        .find(|&at| overlay_node(tree, st, at).is_some_and(|(n, _, _)| overlay_takes_focus(n)))
}

/// **The entry Escape closes** — M96/T96.0, M104/T104.2 (#5).
///
/// The topmost entry of any kind ([`top_active`]'s doc says why: a tip
/// shown on focus closes before the dialog under it, WCAG 1.4.13),
/// **except a window-anchored passive overlay** — a toast — while any
/// other entry is open. A toast hangs from nothing and is neither hover
/// nor focus content; it already opts out of outside-press dismissal
/// (`Node::dismissed_by_outside_press`, M57/B34). Declared after a bar
/// that holds a menu, it painted over the menu, and Escape closed the
/// toast while the menu held focus. With only such overlays open, the
/// topmost of them closes, so a toast alone still takes Escape.
///
/// `ov` must not be empty.
pub fn escape_target<W: crate::widget::Node + ?Sized, O: crate::overlay::OverlaySink>(
    tree: &W,
    st: &[NodeState],
    ov: &O,
) -> crate::overlay::Deferred {
    let toast = |n: &dyn crate::widget::Node| !overlay_takes_focus(n) && !n.dismissed_by_outside_press();
    (0..ov.len())
        .rev()
        .map(|k| ov.entry(k))
        .find(|&at| !overlay_node(tree, st, at).is_some_and(|(n, _, _)| toast(n)))
        .unwrap_or_else(|| ov.entry(ov.len() - 1))
}

/// **The span of the topmost open modal** — M98/T98.1
/// (`docs/plan-review-fixes-f0cbf519.md`, R-m-core-frame-1, Q3): the
/// table range every walk that starts inside it may not climb out of.
///
/// The topmost entry whose node [`Node::is_modal`], scanning the sink
/// from the top **past any entry that is not modal**. Not
/// [`top_active`]: a menu open inside a modal is the topmost
/// non-passive overlay, it is not modal, and asking it switched the trap
/// off for as long as the menu showed (the plan's B3): Shift+Tab walked
/// out and an assistive technology's action reached the page.
///
/// An arena entry's span is its owner's subtree, the range the table
/// can name. `None` when no modal is open, and from every caller with
/// no overlay list ([`dispatch`], the firmware's path).
pub fn modal_span<S: crate::event::App, O: crate::overlay::OverlaySink>(
    state: &S,
    st: &[NodeState],
    ov: &O,
) -> Option<core::ops::Range<usize>> {
    let table = <S::Tree as crate::widget::Widget>::SUB_TABLE;
    (0..ov.len())
        .rev()
        .map(|k| ov.entry(k))
        .find(|&at| overlay_node(state.tree(), st, at).is_some_and(|(n, _, _)| n.is_modal()))
        .map(|at| crate::style::subtree_range(table, at.node as usize))
}

/// **The node a walk from `start` ends at** — M98/T98.1: the modal's
/// root when `start` is inside `trap` ([`modal_span`]), else no node
/// (`usize::MAX`), so the walk goes to the root of the tree as before. A
/// walk that starts behind a modal is not bounded by it: a modal with
/// nothing focusable leaves focus behind it, and keys go there by design
/// (M44/T44.9).
#[inline]
fn walk_root(trap: &Option<core::ops::Range<usize>>, start: usize) -> usize {
    match trap {
        Some(r) if r.contains(&start) => r.start,
        _ => usize::MAX,
    }
}

/// Whether [`settle_overlays`] has anything to do for `ov`: an overlay
/// with no record, or a record whose overlay closed. A host asks after
/// painting, and wants another frame when this is `true`.
pub fn overlays_unsettled<O: crate::overlay::OverlaySink>(input: &crate::event::InputState, ov: &O) -> bool {
    let open = |o: u32| (0..ov.len()).any(|k| ov.at(k) == o);
    input.overlay_return.iter().flatten().any(|&(o, _)| !open(o))
        || (0..ov.len()).any(|k| {
            let o = ov.at(k);
            !input.overlay_return.iter().flatten().any(|&(r, _)| r == o)
        }) && input.overlay_return.iter().any(|s| s.is_none())
}

/// Drop overlay `o`'s record and answer where focus returns to — the
/// pass's own dismissals (Escape, a press outside, Tab past a menu).
fn take_return<S: crate::event::App>(
    state: &S,
    style: &[Style],
    st: &[NodeState],
    input: &mut crate::event::InputState,
    o: u32,
) -> Option<u32> {
    let table = <S::Tree as crate::widget::Widget>::SUB_TABLE;
    let _ = state;
    let back = match input.overlay_return.iter_mut().find(|s| s.is_some_and(|(r, _)| r == o)) {
        Some(slot) => slot.take().and_then(|(_, b)| b),
        None => None,
    };
    return_target(table, style, st, back, o)
}

/// The recorded focus if it is still on screen and not inside the
/// overlay, else the overlay's owner if it can take focus, else nothing.
fn return_target(
    table: &[crate::desc::NodeDesc],
    style: &[Style],
    st: &[NodeState],
    back: Option<u32>,
    overlay: u32,
) -> Option<u32> {
    let span = crate::style::subtree_range(table, overlay as usize);
    if let Some(b) = back.filter(|&b| !span.contains(&(b as usize)) && !gone(table.len(), style, st, b as usize)) {
        return Some(b);
    }
    let owner = table.get(overlay as usize).map(|d| d.parent)?;
    (owner != crate::desc::NO_PARENT && focusable(table, st, style, owner as usize)).then_some(owner)
}

/// **Tell a dismissed overlay's owner** — M33/T33.3.
///
/// The overlay the pass just closed is a node the owner *contains* — a
/// `Select`'s popup — so the question goes to its parent, and only one
/// level: a derived container answers `None` at its own index, and asking
/// further up could reach an unrelated handler. Asked with
/// [`NodeSel::dismissed`](crate::event::NodeSel::dismissed), which no
/// activation ever sends, so an owner's dismissal handler cannot be run
/// by a click.
fn tell_owner<S: crate::event::App>(
    state: &mut S,
    at: crate::overlay::Deferred,
    ev: &crate::event::Event,
    input: &crate::event::InputState,
    consumed: &mut Consumed,
) {
    // **Not for an overlay inside an arena** (M85/T85.6). Its owner is
    // item-local, and the dismissal question rides in `NodeSel::inner`,
    // the field an arena owner's `Handlers` needs for the row — so a
    // controlled `Select` in a `List` is not told. Its popup still
    // closes (`overlay_dismiss`); `docs/plan-layout-input.md` records it.
    if at.inner.is_some() {
        return;
    }
    let overlay = at.node as usize;
    let table = <S::Tree as crate::widget::Widget>::SUB_TABLE;
    let owner = table[overlay].parent;
    if owner == crate::desc::NO_PARENT {
        return;
    }
    let handler = crate::event::Handlers::handler(state.tree(), crate::event::NodeSel::dismissed(owner as usize));
    if let Some(h) = handler {
        let ctx = crate::event::EventCtx {
            event: *ev,
            node: owner,
            // The overlay was dismissed; the owner is told on its behalf.
            target: overlay as u32,
            target_is_control: false,
            row: None,
            inner: 0,
            pos: ev.position().unwrap_or(Point { x: 0.0, y: 0.0 }),
            local: Point { x: 0.0, y: 0.0 },
            button: ev.button(),
            clicks: input.clicks,
            mods: input.mods,
        };
        h(state.state_mut(), &ctx);
        consumed.note_ran();
    }
}

/// C5's test: whether node `i` is **gone** from the screen — outside the
/// table, styled invisible, or laid out with no area.
///
/// Both of the last two are needed: `visible` catches a styled-away
/// node, and area catches one hidden by `layout` zeroing its subtree,
/// which is how `Option`, `Either` and a hidden subtree express absence.
/// One function, so focus (C5), capture (M44/T44.3) and the host's
/// visibility pass (M85/T85.3, [`in_view`]) cannot disagree about what
/// "gone" means.
pub fn gone(len: usize, style: &[Style], st: &[NodeState], i: usize) -> bool {
    i >= len || !style[i].visible || st[i].size.w <= 0.0 || st[i].size.h <= 0.0
}

/// **Whether node `i` is in view** — M85/T85.3, the host's visibility
/// pass.
///
/// Not [`gone`], and its rect, intersected with `window` and with the
/// rect of **every ancestor answering
/// [`Node::clips_children`]** or styled `overflow: clip`
/// ([`crate::ops::clips_at`], M64/T64.11), has
/// positive area. The ancestors come from the table's `parent` chain:
/// one virtual call per ancestor. A scroller's content below its fold is
/// inside the window and outside the scroller, and only the second
/// intersection says so — which is why the window alone is not the test
/// (`crates/fulgurite-shell/tests/pop_visibility.rs`).
///
/// Read after `place`, which is a whole-tree walk under every strategy,
/// so the positions are this frame's.
pub fn in_view<W: Node + ?Sized>(
    tree: &W,
    table: &[crate::desc::NodeDesc],
    style: &[Style],
    st: &[NodeState],
    i: usize,
    window: crate::display::Rect,
) -> bool {
    if gone(table.len(), style, st, i) {
        return false;
    }
    let s = &st[i];
    let mut r = [s.pos.x, s.pos.y, s.pos.x + s.size.w, s.pos.y + s.size.h];
    let meet = |r: &mut crate::display::Rect, o: crate::display::Rect| {
        r[0] = r[0].max(o[0]);
        r[1] = r[1].max(o[1]);
        r[2] = r[2].min(o[2]);
        r[3] = r[3].min(o[3]);
    };
    meet(&mut r, window);
    let mut a = table[i].parent;
    while a != crate::desc::NO_PARENT {
        let k = a as usize;
        if crate::ops::clips_at(tree.node(k), &st[k]) {
            let p = &st[k];
            meet(&mut r, [p.pos.x, p.pos.y, p.pos.x + p.size.w, p.pos.y + p.size.h]);
        }
        a = table[k].parent;
    }
    r[2] > r[0] && r[3] > r[1]
}

/// **Run a node's visibility handler** — M85/T85.3.
///
/// After the host has offered [`Event::Visibility`](crate::event::Event::Visibility)
/// to `node` through [`deliver`], this asks the tree for the handler
/// [`NodeSel::visibility`](crate::event::NodeSel::visibility) names —
/// the sentinel-`inner` path [`NodeSel::dismissed`](crate::event::NodeSel::dismissed)
/// uses, so no activation can reach it — and runs it with the event as
/// `ctx.event`. Answers whether a handler ran, which is what the host
/// marks by (a handler may write any widget of an unsplit application).
pub fn tell_visibility<S: crate::event::App>(
    state: &mut S,
    node: u32,
    visible: bool,
    mods: crate::event::Mods,
) -> bool {
    let table = <S::Tree as crate::widget::Widget>::SUB_TABLE;
    if node as usize >= table.len() {
        return false;
    }
    let sel = crate::event::NodeSel::visibility(node as usize);
    let Some(h) = crate::event::Handlers::handler(state.tree(), sel) else { return false };
    let ctx = crate::event::EventCtx::for_event_with(node, crate::event::Event::Visibility { visible }, mods);
    h(state.state_mut(), &ctx);
    true
}

/// The focusable node after `from` in declaration order, wrapping.
///
/// Skips anything with no area or `visible: false` — a Tab stop you
/// cannot see is a Tab stop that loses the user.
/// Whether node `i` can take focus right now.
/// Whether `i`, or any node it sits inside, is disabled — M57/A16.
///
/// Disabling a container disables what is in it: a form section switched
/// off must not leave its buttons live. Walked up the table, which is
/// the depth of the tree and nothing more.
pub fn disabled_at(table: &[crate::desc::NodeDesc], st: &[NodeState], mut i: usize) -> bool {
    while i < table.len() && i < st.len() {
        if st[i].disabled {
            return true;
        }
        if table[i].parent == crate::desc::NO_PARENT {
            return false;
        }
        i = table[i].parent as usize;
    }
    false
}

fn focusable(
    table: &[crate::desc::NodeDesc],
    st: &[NodeState],
    style: &[Style],
    i: usize,
) -> bool {
    i < table.len()
        && table[i].is_focusable()
        && style[i].visible
        && st[i].size.w > 0.0
        && st[i].size.h > 0.0
        && !disabled_at(table, st, i)
}


/// **The range a focus walk may visit** — M100/T100.0
/// (`docs/plan-review-fixes-fc924cb5.md`, R-o-core-frame-1, rule 22).
///
/// Constructed only by [`scope_of`], from the open modal's span (the
/// trap), and by [`FocusScope::subtree`], an overlay's own nodes, so every
/// walk names where its scope came from. The whole-table walks this
/// replaced took no scope, and the one Tab walk left on them walked out of
/// an open dialog.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FocusScope(core::ops::Range<usize>);

impl FocusScope {
    /// The subtree rooted at `node`: an overlay that opens takes its own
    /// first focusable, and a modal's own branch walks its span.
    pub fn subtree(table: &[crate::desc::NodeDesc], node: usize) -> FocusScope {
        FocusScope(crate::style::subtree_range(table, node))
    }

    /// The table range it covers.
    pub fn range(&self) -> core::ops::Range<usize> {
        self.0.clone()
    }
}

/// **The scope a Tab walk takes**: the open modal's span when `trap`
/// ([`modal_span`]) names one, from any focus, else the whole table of
/// `len` nodes — M100/T100.0. A test that wants the whole table asks with
/// no trap.
pub fn scope_of(trap: &Option<core::ops::Range<usize>>, len: usize) -> FocusScope {
    FocusScope(trap.clone().unwrap_or(0..len))
}

/// The previous focusable within `scope`, wrapping — Shift+Tab, and
/// Up/Left.
fn prev_focusable_in(
    table: &[crate::desc::NodeDesc],
    st: &[NodeState],
    style: &[Style],
    from: Option<u32>,
    scope: &FocusScope,
) -> Option<u32> {
    let (lo, hi) = (scope.0.start, scope.0.end.min(table.len()));
    let n = hi.saturating_sub(lo);
    if n == 0 {
        return None;
    }
    // Walk backwards from just before the current focus. `+ n` keeps
    // the modulo positive without signed arithmetic.
    let start = match from {
        Some(f) if (f as usize) >= lo && (f as usize) < hi => (f as usize - lo) + n - 1,
        _ => n - 1,
    };
    (0..n)
        .map(|k| lo + (start + n - k) % n)
        // `focusable`, not a copy of it: the copy is how a disabled
        // node stayed a Tab stop when M57/A16 taught `focusable` better.
        .find(|&i| focusable(table, st, style, i))
        .map(|i| i as u32)
}

/// The one focusable node in `p`'s subtree, if there is exactly one.
fn sole_focusable(
    table: &[crate::desc::NodeDesc],
    st: &[NodeState],
    style: &[Style],
    p: usize,
) -> Option<usize> {
    let mut it = crate::style::subtree_range(table, p).filter(|&k| focusable(table, st, style, k));
    match (it.next(), it.next()) {
        (Some(k), None) => Some(k),
        _ => None,
    }
}

/// An arrow group under `parent`, in table order: each immediate child
/// that is focusable, or that wraps exactly one focusable, stands for it
/// — M57/B13. Immediate children, not the whole subtree, which is the
/// difference between arrows walking a radio group and arrows jumping
/// out of a text field (T15.6); a child holding several focusables is
/// not a member, since its controls are their own group.
fn group_members<'a>(
    table: &'a [crate::desc::NodeDesc],
    st: &'a [NodeState],
    style: &'a [Style],
    parent: usize,
) -> impl Iterator<Item = usize> + 'a {
    crate::style::subtree_range(table, parent)
        .filter(move |&c| table[c].parent as usize == parent)
        .filter_map(move |c| {
            if focusable(table, st, style, c) {
                Some(c)
            } else {
                sole_focusable(table, st, style, c)
            }
        })
}

/// The next focusable within `scope`, wrapping —
/// `docs/plan-capabilities.md` T15.1's focus trap.
///
/// `scope` ([`FocusScope`]) is a half-open range of table indices. Tab
/// wraps **within** it, which is what a modal needs: a dialog that lets
/// Tab walk out to the window behind it is a dialog a keyboard user cannot
/// use.
pub fn next_focusable_in(
    table: &[crate::desc::NodeDesc],
    st: &[NodeState],
    style: &[Style],
    from: Option<u32>,
    scope: &FocusScope,
) -> Option<u32> {
    let (lo, hi) = (scope.0.start, scope.0.end.min(table.len()));
    let n = hi.saturating_sub(lo);
    if n == 0 {
        return None;
    }
    // Start after the current focus when it is inside the scope, and at
    // the scope's beginning when it is not — which is what makes the
    // first Tab after a modal opens land inside the modal.
    let start = match from {
        Some(f) if (f as usize) >= lo && (f as usize) < hi => f as usize + 1 - lo,
        _ => 0,
    };
    (0..n)
        .map(|k| lo + (start + k) % n)
        // `focusable`, not a copy of it: the copy is how a disabled
        // node stayed a Tab stop when M57/A16 taught `focusable` better.
        .find(|&i| focusable(table, st, style, i))
        .map(|i| i as u32)
}

/// Move the hover bit from `was` to `now`, writing those two nodes and
/// no others — M44/T44.6.
///
/// Returns how many state writes it made, for
/// [`InputState::state_writes`](crate::event::InputState::state_writes).
/// Each index is bounds-checked. A sweep of every node used to run here
/// on every move and press, "because a frame may have changed the tree
/// under us"; but a state array is only ever replaced whole (a new
/// `Host`, whose bits all start clear) or swept by panic recovery, so the
/// recorded index is enough.
fn set_hovered(st: &mut [NodeState], was: Option<u32>, now: Option<u32>) -> usize {
    let mut writes = 0;
    if let Some(i) = was.filter(|&i| Some(i) != now && (i as usize) < st.len()) {
        st[i as usize].hovered = false;
        writes += 1;
    }
    if let Some(i) = now.filter(|&i| (i as usize) < st.len()) {
        if !st[i as usize].hovered {
            st[i as usize].hovered = true;
            writes += 1;
        }
    }
    writes
}

/// End the press shade: clear the pressed node's bit and forget it —
/// one write, not a sweep (M44/T44.6).
fn release_press(st: &mut [NodeState], pressed: &mut Option<u32>, writes: &mut crate::event::WriteCount) {
    if let Some(i) = pressed.take().filter(|&i| (i as usize) < st.len()) {
        st[i as usize].pressed = false;
        writes.add(1);
    }
}

/// Publish `input.focus` into the state array, so a widget's `paint`
/// can see it (a caret is drawn only in the focused field) — M44/T44.6.
///
/// Clears the node focus was last published on and sets the new one: at
/// most two writes, where this was a write to every node on every event.
/// And it runs **after** the event, from the public entry points: it used
/// to run at the top of `dispatch_at`, before Tab or an arrow moved focus,
/// so the frame after a focus move drew the ring on the node focus had
/// just left, until the next event republished it. The new node's bit is
/// checked rather than assumed, so a state array replaced under a kept
/// focus gets its bit back.
pub fn publish_focus(st: &mut [NodeState], input: &mut crate::event::InputState) {
    let now = input.focus.filter(|&f| (f as usize) < st.len());
    if let Some(old) = input.focus_published.filter(|&o| Some(o) != now && (o as usize) < st.len()) {
        st[old as usize].focused = false;
        input.state_writes.add(1);
    }
    if let Some(f) = now {
        if !st[f as usize].focused {
            st[f as usize].focused = true;
            input.state_writes.add(1);
        }
    }
    input.focus_published = now;
}
