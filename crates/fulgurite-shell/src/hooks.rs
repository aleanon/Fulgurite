//! **The `std` host's points in the frame's order** — M92/T92.34
//! (`docs/seams-decision.md` §1).
//!
//! [`fulgurite::driver::Driver`] owns the order of a frame and the
//! state every tier needs for it. What only an allocating, threaded
//! host has is here, as that driver's [`Hooks`]: the inbox and the
//! spawner, subscriptions, the menu and key hooks, a sheet keyed on
//! state, the visibility watch, the stage clock and the shadow oracle.
//! [`HostHooks`] borrows those fields of a [`crate::Host`] for one call,
//! so nothing is stored twice and the driver never sees them.
//!
//! Every method of the trait is required, so a point the driver gains
//! is a compile error here, not a step this host silently lacks.

use fulgurite::driver::{Applied, Cx, Frame, Hooks, Stage};
use fulgurite::invalidate::Invalidation;
use fulgurite::style::{Rule, Style};
use fulgurite::{pass, App, DisplayList, Event, TextMeasure, Widget};

use crate::{frame_cost, program};

/// The fields of a [`crate::Host`] its hooks read and write, borrowed
/// for one driver call.
pub(crate) struct HostHooks<'a, A: App> {
    pub inbox: &'a mut fulgurite::inbox::Inbox<A::Msg>,
    pub ledger: &'a mut fulgurite::spawn::Ledger<A::Msg>,
    pub spawner: &'a mut Option<Box<dyn fulgurite::spawn::Spawner<A::Msg>>>,
    pub unspawned: &'a mut usize,
    pub unknown_kind: &'a mut usize,
    pub refusals: &'a mut fulgurite::deferred::Refusals,
    pub answer_changed: &'a mut bool,
    pub view_watch: &'a [u32],
    pub view_seen: &'a mut Vec<bool>,
    pub view_pending: &'a mut Vec<(u32, bool)>,
    pub running: &'a mut Vec<(u64, u64)>,
    pub unstarted: &'a mut Vec<(u64, u64)>,
    pub sub_started: &'a mut usize,
    pub sub_stopped: &'a mut usize,
    pub sheet: &'a mut fulgurite::style::SheetBuf,
    #[cfg(feature = "lint")]
    pub sheet_findings: &'a mut Vec<fulgurite::style::SheetFinding>,
    pub sheet_source: &'a Option<std::rc::Rc<dyn program::Sheet<A>>>,
    /// The program's `@media` blocks' source (M64/T64.7), re-asked with
    /// the sheet.
    pub media_source: &'a Option<std::rc::Rc<dyn program::MediaSource<A>>>,
    /// The sheet as given, the media blocks, and which of them match.
    pub composed: &'a mut Composed,
    pub sheet_key: &'a mut Option<Box<dyn program::SheetKey<A>>>,
    pub palette_key: &'a mut Option<Box<dyn program::PaletteKey<A>>>,
    /// The fill table as written, for [`Hooks::placed`] to resolve again
    /// when `refill` is set; replaced from `fills_source` when the sheet's
    /// key changes (M102/T102.4).
    pub fill_table: &'a mut Vec<fulgurite::style::Fill>,
    /// A live program's fill table, re-read with the sheet (M102/T102.4).
    pub fills_source: &'a Option<program::FillsSource>,
    /// The palette changed in this pump's after-update hook, so the
    /// frame list's resolved fills are the old palette's. The list is
    /// not in hand there; `placed` is the next point that has it, and it
    /// runs before paint on every frame that is not skipped, which a
    /// change of palette never is.
    pub refill: bool,
    pub on_key: Option<program::KeyHook<A>>,
    pub on_menu: Option<crate::menu_hook::OnMenu<A>>,
    pub on_theme: Option<program::ThemeHook<A>>,
    pub on_navigate: Option<program::NavigateHook<A>>,
    pub menu: Option<program::ProgramMenu<A>>,
    /// The tray's spec, whose mask a tray activation is judged by
    /// (M100/T100.7).
    pub tray: Option<crate::tray::TraySpec<A>>,
    pub quit: &'a mut bool,
    pub passes: &'a mut frame_cost::PassCounts,
    pub stages: &'a mut frame_cost::StageTimes,
    /// When the stage now running began.
    pub since: std::time::Instant,
    #[cfg(feature = "shadow-oracle")]
    pub shadow: &'a mut crate::Shadow,
    #[cfg(feature = "shadow-oracle")]
    pub shadow_scratch: &'a mut crate::ShadowScratch,
    /// The frame's number, for the oracle's report.
    #[cfg(feature = "shadow-oracle")]
    pub frame: u64,
    /// The driver's row density, so the oracle lays out as the frame did
    /// (M92/T92.56).
    #[cfg(feature = "shadow-oracle")]
    pub density: f32,
}

/// **The sheet a host was given, its `@media` blocks, and which of them
/// match its window** — M64/T64.7 (`docs/plan-lss-parity.md`).
///
/// The sheet in force (`Host`'s `SheetBuf`) is `base` and the rules of
/// every block whose bit is set in `on`, composed and sorted; it is
/// composed again only when `base` is replaced or `on` changes, so a
/// resize that crosses no breakpoint re-reads seven bounds a block and
/// touches nothing else. `restyled` counts the whole-tree cascades the
/// host runs, which is what K64.5 is read on.
pub(crate) struct Composed {
    /// The sheet as last given, unsorted: what a change of `on` is
    /// composed from.
    // bound: the sheet as the application last set it, replaced whole
    pub base: Vec<Rule>,
    /// The program's media blocks, at most [`MAX_MEDIA`].
    pub blocks: &'static [fulgurite::style::Media],
    /// Which of `blocks` matched `view` when the sheet in force was
    /// composed, bit `k` for block `k`.
    pub on: u64,
    /// What the queries are asked about.
    pub view: fulgurite::style::Viewport,
    /// The queries are owed an answer: a theme event moved `view.dark`,
    /// or a resize or a scale change moved the size (M98/T98.4). The
    /// after-update hook asks them again, and `Host::settle_view` does at
    /// once; `Host::resize` and `Host::set_scale` call it, a session asks
    /// it inside its guard.
    pub pending: bool,
    pub restyled: crate::SheetCascades,
}

/// The most media blocks a host composes: one bit each of
/// [`Composed::on`]. `fulgurite_lss::parser::MAX_MEDIA` holds a file to it.
pub const MAX_MEDIA: usize = 64;

impl Composed {
    pub(crate) fn new(view: fulgurite::style::Viewport) -> Composed {
        Composed { base: Vec::new(), blocks: &[], on: 0, view, pending: false, restyled: crate::SheetCascades::default() }
    }

    /// Which blocks match the view now.
    fn matching(&self) -> u64 {
        let mut on = 0u64;
        for (k, b) in self.blocks.iter().enumerate() {
            if b.matches(&self.view) {
                on |= 1 << k;
            }
        }
        on
    }

    /// Take the blocks a source answers, refusing more than a `u64`
    /// holds.
    pub(crate) fn set_blocks(&mut self, blocks: &'static [fulgurite::style::Media]) {
        assert!(
            blocks.len() <= MAX_MEDIA,
            "{} media blocks: a host composes at most {MAX_MEDIA}, one bit each (M64/T64.7)",
            blocks.len()
        );
        self.blocks = blocks;
    }

    /// `kept` becomes `base` and the rules of the blocks `on` names.
    fn compose(&self, kept: &mut fulgurite::style::SheetBuf) {
        let on = self.on;
        let media = self.blocks.iter().enumerate().filter(move |(k, _)| on & (1 << k) != 0).map(|(_, b)| b.rules);
        kept.compose(core::iter::once(&self.base[..]).chain(media));
    }
}

/// Keep `sheet` as the one in force, composed with the `@media` blocks
/// that match (M64/T64.7), and lint it for the agent.
///
/// The sheet itself is kept unconditionally: [`crate::Host::set_palette`]
/// re-cascades it when a palette role resolves differently
/// (M25/T25.11), which has nothing to do with the agent.
pub(crate) fn keep_sheet<A: App>(
    app: &mut A,
    kept: &mut fulgurite::style::SheetBuf,
    composed: &mut Composed,
    #[cfg(feature = "lint")] findings: &mut Vec<fulgurite::style::SheetFinding>,
    sheet: &[Rule],
) {
    // **Sorted where the host takes it** (M62/T62.5): the cascade walks a
    // sheet in its order, which must be ascending specificity, and a
    // sheet handed to a host may have been built in any order. A stable
    // sort, so equal rules keep their declaration order. The lint's
    // indices, and `Host::stylesheet`, are into the sorted sheet. What the
    // sheet names is kept beside it, so a pointer move is handed the sheet
    // without a walk (`SheetBuf`, M62/T62.7a). The media blocks that match
    // follow the sheet's own rules, so one of theirs wins a tie.
    composed.base.clear();
    composed.base.extend_from_slice(sheet);
    composed.on = composed.matching();
    composed.compose(kept);
    lint_kept(
        app,
        kept,
        #[cfg(feature = "lint")]
        findings,
    );
}

/// What [`fulgurite::style::lint_sheet_deep`] finds in the sheet in force.
fn lint_kept<A: App>(
    app: &mut A,
    kept: &fulgurite::style::SheetBuf,
    #[cfg(feature = "lint")] findings: &mut Vec<fulgurite::style::SheetFinding>,
) {
    #[cfg(feature = "lint")]
    {
        findings.clear();
        fulgurite::style::lint_sheet_deep(app.tree_mut(), kept.sheet(), &mut |f| findings.push(f));
    }
    #[cfg(not(feature = "lint"))]
    let _ = (app, kept);
}

/// Apply a stylesheet: [`crate::Host::set_stylesheet`]'s body, over the
/// fields it uses, so the hook that re-asks a keyed sheet mid-frame runs
/// the same cascade.
#[allow(clippy::too_many_arguments)]
pub(crate) fn apply_sheet<A: App, I: Invalidation>(
    app: &mut A,
    styles: &mut [Style],
    palette: &fulgurite::style::Palette,
    live: &fulgurite::style::Interaction,
    invalidation: &mut I,
    kept: &mut fulgurite::style::SheetBuf,
    composed: &mut Composed,
    widgets: &mut fulgurite::style::WidgetStates,
    #[cfg(feature = "lint")] findings: &mut Vec<fulgurite::style::SheetFinding>,
    sheet: &[Rule],
) {
    // `cascade_deep`, not `cascade`: a rule must be able to reach a
    // repeater's template row or an `Either` branch, which are not in
    // the table (`docs/plan-review-fixes.md` F4.5). Against the host's
    // palette, so a role in the sheet resolves to the theme in force
    // rather than the light default (M25/T25.11).
    keep_sheet(
        app,
        kept,
        composed,
        #[cfg(feature = "lint")]
        findings,
        sheet,
    );
    cascade_kept(app, styles, palette, live, invalidation, kept, composed, widgets);
}

/// **Ask the media queries again, and when the blocks that match changed,
/// compose and cascade the new sheet** — M64/T64.7. What a resize, a
/// scale change and a theme event run. Nothing changed, nothing is done:
/// no compose, no cascade, no allocation (K64.5) — unless `force`, which
/// new blocks are. Returns whether it cascaded.
#[allow(clippy::too_many_arguments)]
pub(crate) fn remedia<A: App, I: Invalidation>(
    app: &mut A,
    styles: &mut [Style],
    palette: &fulgurite::style::Palette,
    live: &fulgurite::style::Interaction,
    invalidation: &mut I,
    kept: &mut fulgurite::style::SheetBuf,
    composed: &mut Composed,
    widgets: &mut fulgurite::style::WidgetStates,
    #[cfg(feature = "lint")] findings: &mut Vec<fulgurite::style::SheetFinding>,
    force: bool,
) -> bool {
    composed.pending = false;
    let on = composed.matching();
    if on == composed.on && !force {
        return false;
    }
    composed.on = on;
    composed.compose(kept);
    lint_kept(
        app,
        kept,
        #[cfg(feature = "lint")]
        findings,
    );
    cascade_kept(app, styles, palette, live, invalidation, kept, composed, widgets);
    true
}

/// Cascade the sheet in force over the whole tree, and mark everything.
#[allow(clippy::too_many_arguments)]
fn cascade_kept<A: App, I: Invalidation>(
    app: &mut A,
    styles: &mut [Style],
    palette: &fulgurite::style::Palette,
    live: &fulgurite::style::Interaction,
    invalidation: &mut I,
    kept: &fulgurite::style::SheetBuf,
    composed: &mut Composed,
    widgets: &mut fulgurite::style::WidgetStates,
) {
    // The nodes the new sheet's widget states name, and what each answers
    // (M62/T62.7b): the snapshot the cascade below reads them from.
    widgets.watch(app.tree(), kept.sheet());
    // Under the interaction in force (M62/T62.7a), so a node the pointer
    // is over keeps its `:hovered` style through the new sheet; and under
    // the widget states just read.
    fulgurite::style::cascade_deep_with(app.tree_mut(), kept.sheet(), palette, &live.with_widgets(widgets.as_slice()), styles);
    composed.restyled.count(<A::Tree as Widget>::SUB_TABLE.len());
    // A stylesheet can change any node's size, so nothing is known to be
    // clean any more.
    invalidation.mark_all();
}

impl<A: App> HostHooks<'_, A> {
    /// [`crate::Host::spawn`], over the borrowed fields.
    fn spawn_job(&mut self, job: fulgurite::spawn::Job<A::Msg>, subscription: bool) -> bool {
        crate::spawn_on(self.spawner, self.inbox, self.ledger, self.unspawned, job, subscription)
    }

    /// Run the program's menu hook ([`program::Program::on_menu`]) for
    /// entry `id` — M90/T90.4. Every route ends here: a drawn row's choice
    /// ([`HostHooks::take_menus`]), an accelerator
    /// ([`HostHooks::accelerator`]) and a native activation posted as
    /// [`Event::Menu`]. **Only for an entry `from`'s menu enables**
    /// (M100/T100.7): the hook is reachable only through
    /// [`crate::menu_hook::OnMenu::run`], which checks that menu's mask.
    /// What the hook answers is a [`program::KeyOutcome`], read as
    /// [`HostHooks::key_hook`] reads it: `Handled` is marked as a handled
    /// event is, `Quit` sets [`crate::Host::quit_requested`]. `false` with
    /// no hook, and for a refused entry.
    fn menu_hook(&mut self, app: &mut A, id: u32, from: crate::menu_hook::Chosen) -> bool {
        let Some(hook) = self.on_menu else { return false };
        match hook.run(app.state_mut(), id, from, self.menu, self.tray) {
            Some(answer) => self.outcome(answer),
            None => false,
        }
    }

    /// What an application hook answered, read one way for every hook
    /// addressed to the application: `Handled` is marked as a handled
    /// event is, `Quit` sets [`crate::Host::quit_requested`].
    fn outcome(&mut self, answer: program::KeyOutcome) -> bool {
        match answer {
            program::KeyOutcome::Ignored => false,
            program::KeyOutcome::Handled => true,
            program::KeyOutcome::Quit => {
                *self.quit = true;
                true
            }
        }
    }

    /// Offer a key press dispatch did not consume to the program's key
    /// hook ([`program::Program::on_key`]) — M60/T60.1. Whether the hook
    /// handled it (`Handled` or `Quit`); `false` with no hook, for a
    /// release, and for a key the focused node owns.
    ///
    /// **Owned is not the same as consumed** (`docs/plan-tally-slim.md`
    /// §2.1): a focused node answering `Node::owns_arrows` — a text
    /// field, a slider — owns its navigation and editing keys whether or
    /// not it acted on them, because dispatch reports an arrow at a
    /// field's edge as not consumed, and that arrow must not nudge the
    /// application.
    fn key_hook<I: Invalidation>(&mut self, cx: &mut Cx<'_, A, I>, ev: &Event) -> bool {
        let Some(hook) = self.on_key else { return false };
        let Event::Key { key, down: true } = *ev else { return false };
        if focus_owns(cx, key) {
            return false;
        }
        match hook(cx.app.state_mut(), key, cx.input.mods) {
            program::KeyOutcome::Ignored => false,
            program::KeyOutcome::Handled => true,
            program::KeyOutcome::Quit => {
                *self.quit = true;
                true
            }
        }
    }

    /// **A key press no widget consumed, offered to the menu's
    /// accelerators** — M90/T90.5 (`docs/plan-desktop-integration.md`,
    /// "Accelerators are the framework's"). Before the key hook, so a key
    /// is handled once: by a widget, by a menu entry, or by `on_key`.
    ///
    /// The first entry, in flattened order, whose [`Accel`] is this key with
    /// exactly the modifiers held (a letter compared case-blind, since
    /// Shift may have upper-cased it) runs [`HostHooks::menu_hook`] as the
    /// application menu's, whose check asks the program's `enabled`
    /// function (M100/T100.7: the one check every route takes). Whether the
    /// hook handled it: `false` — so the key goes on to `on_key` — for a
    /// release, a key the focused node owns ([`focus_owns`]), no
    /// match, a **disabled** match, no hook, or a hook that answered
    /// `Ignored`. Called only with a menu installed (the test is at the
    /// call site, K90b).
    ///
    /// [`Accel`]: fulgurite::menu::Accel
    fn accelerator<I: Invalidation>(&mut self, cx: &mut Cx<'_, A, I>, ev: &Event) -> bool {
        let Some(menu) = self.menu else { return false };
        let Event::Key { key, down: true } = *ev else { return false };
        if focus_owns(cx, key) {
            return false;
        }
        let fold = |k: fulgurite::Key| match k {
            fulgurite::Key::Char(c) => fulgurite::Key::Char(fulgurite::Key::fold_char(c)),
            k => k,
        };
        let mods = cx.input.mods;
        let hit = menu
            .sections
            .iter()
            .flat_map(|s| s.entries.iter())
            .find(|e| e.accel.is_some_and(|a| fold(a.key) == fold(key) && a.mods == mods));
        let Some(e) = hit else { return false };
        self.menu_hook(cx.app, e.id, crate::menu_hook::Chosen::From(fulgurite::menu::MenuSource::App))
    }

    /// **A menu entry chosen by the event just dispatched** — M90/T90.4
    /// (`docs/plan-desktop-integration.md`, "A menu is data"). Each node
    /// that consumed an event this pump is asked
    /// [`fulgurite::Node::take_menu`] by its
    /// table index — the consuming node itself, the row list, so no
    /// wrapper forwards it — and a chosen id runs [`HostHooks::menu_hook`].
    /// Every node consumed so far this pump, not only this event's: the
    /// set de-duplicates, so a list that took a hover earlier in the pump
    /// and the release now appears once, before this event's slice. A take
    /// is take-once, so asking again is free of effect. On overflow the
    /// whole table is walked once. **Nothing is asked without a hook**,
    /// which is what K90b measures.
    /// Whether the menu hook ran for an entry chosen (M92/T92.62: an
    /// application handler, which an unsplit application marks whole).
    fn take_menus(&mut self, app: &mut A, consumed: &pass::Consumed) -> bool {
        if self.on_menu.is_none() {
            return false;
        }
        let mut ran = false;
        if consumed.overflowed() {
            for n in 0..<A::Tree as Widget>::NODE_COUNT {
                if let Some(id) = fulgurite::widget::Node::node_mut(app.tree_mut(), n).take_menu() {
                    self.menu_hook(app, id, crate::menu_hook::Chosen::Drawn);
                    ran = true;
                }
            }
        } else {
            for &n in consumed.nodes() {
                if let Some(id) = fulgurite::widget::Node::node_mut(app.tree_mut(), n as usize).take_menu() {
                    self.menu_hook(app, id, crate::menu_hook::Chosen::Drawn);
                    ran = true;
                }
            }
        }
        ran
    }

    /// Start what appeared, stop what vanished, leave the rest alone.
    ///
    /// Identity is `(kind, key)` — values — so the diff is a set
    /// difference and nothing hashes any code. A subscription already
    /// running is **left alone**: restarting it every frame is the
    /// defect this exists to prevent, and `sub_started` is how a test
    /// sees the difference.
    fn diff_subscriptions(&mut self, app: &mut A) {
        // The application owns the set and mutates it when its state
        // changes, exactly as it owns the outbox. The host only reads —
        // which means there is no "re-declare" hook to forget to call,
        // and no frame in which the set is momentarily empty.
        let Some(subs) = app.subscriptions() else { return };
        let declared = subs.as_slice();
        // Nothing declared and nothing running: the overwhelmingly
        // common case, and it must cost a `None` check and no more.
        if declared.is_empty() && self.running.is_empty() {
            return;
        }
        // **Read in place** (M94/T94.18, R-h-shell-5): the diff used to
        // copy the declared set into a fresh `Vec` on every pump, so an
        // application with a subscription running allocated and freed
        // once a frame, idle frames included (`tests/alloc_gate.rs`,
        // `a_pump_with_a_running_subscription_allocates_nothing`).
        // `self.running` grows only when a subscription starts.

        // Stopped: running and no longer declared. **The job is told**
        // (M84/T84.7): its `JobTrack` flag is set, so the body's next
        // `Sender::is_stopped` answers true and this frame's drain — which
        // runs after this diff — drops anything it sent. Until T84.7 the
        // entry was only forgotten, and the worker ran on into the inbox.
        let mut k = 0;
        while k < self.running.len() {
            let r = self.running[k];
            if declared.contains(&r) {
                k += 1;
                continue;
            }
            self.running.remove(k);
            // One that never started has nothing to stop (R-h-close-41).
            if let Some(i) = self.unstarted.iter().position(|u| *u == r) {
                self.unstarted.swap_remove(i);
                continue;
            }
            *self.sub_stopped += 1;
            self.ledger.stop(fulgurite::deferred::Descriptor { kind: r.0, step: 0, payload: r.1 });
        }

        // Started: declared and not already running. A subscription is
        // spawned like any other job, and its results come back through
        // the inbox — `docs/events-decision.md` is absolute that the
        // inbox is the only way deferred work re-enters the app. Only
        // where it runs differs: it is `long` (M91/T91.35).
        for d in declared {
            if self.running.contains(d) {
                continue;
            }
            // Listed whether or not it starts, so a refusal is reported
            // once and not asked again every frame; one that does not
            // start is listed in `unstarted` too, so it is not counted
            // running (M94/T94.24, R-h-close-41: it was pushed and
            // counted started before `job_for` was asked).
            self.running.push(*d);
            let desc = fulgurite::deferred::Descriptor { kind: d.0, step: 0, payload: d.1 };
            match A::job_for(desc) {
                Some(job) => {
                    // **`long`**: a subscription's body may run until it
                    // is stopped, so `Threads` gives it a thread of its
                    // own rather than a worker it would hold for ever
                    // (M91/T91.35, R-core-data-3). The one place it is
                    // set. **And its sender outlives a cancel**
                    // (M94/T94.0, R-h-shell-2, D1): it is still declared,
                    // so nothing would restart it.
                    if self.spawn_job(fulgurite::spawn::Job { desc, job, on_fail: Some(A::failed), long: true }, true) {
                        *self.sub_started += 1;
                    } else {
                        // No spawner: refused and reported (`spawn_on`);
                        // `Host::set_spawner` takes it back.
                        self.unstarted.push(*d);
                    }
                }
                None => {
                    *self.unknown_kind += 1;
                    self.unstarted.push(*d);
                }
            }
        }
    }
}

/// Whether the focused node owns `key` whether or not it acted on it,
/// so neither the accelerators nor the key hook are offered it:
///
/// - a navigation or editing key in a node answering
///   `Node::owns_arrows` (`docs/plan-tally-slim.md` §2.1);
/// - **a typed character in a node with a caret** — M90/T90.5. A field
///   takes the character's `Event::Text` and declines its `Key`, so the
///   `Key::Char` press nobody consumed went on to the key hook: typing
///   `s` into a field ran an application's `s` shortcut. A character
///   with Ctrl, Alt or Super held is a shortcut, not typing, and is
///   offered as before. "Has a caret" is `Node::caret_rect` answering,
///   the question the window's IME area already asks. **A space is
///   typing too** (M94/T94.8, R-h-shell-3): it is its own variant,
///   `Key::Space`, and a field takes its `Event::Text` and declines the
///   key exactly as it does a letter's, so until T94.8 a space typed into
///   a field ran an application's Space binding.
///
/// Every other key a caret widget acts on is not typing: `TextArea`
/// consumes Enter as a newline, so it never arrives here; `TextInput`
/// declines Enter on purpose (a submit a composite acts on, M57/B15), and
/// Escape and Tab are commands, not text.
fn focus_owns<A: App, I: Invalidation>(cx: &Cx<'_, A, I>, key: fulgurite::Key) -> bool {
    use fulgurite::Key;
    let editing = matches!(
        key,
        Key::Up
            | Key::Down
            | Key::Left
            | Key::Right
            | Key::Home
            | Key::End
            | Key::PageUp
            | Key::PageDown
            | Key::Backspace
            | Key::Delete
    );
    let m = cx.input.mods;
    // Alt or Super with Left or Right is the application's whoever holds
    // focus (M104/T104.19, issue #24, `Key::to_app`): dispatch offered it
    // to no node, so no node owns it.
    if key.to_app(m) {
        return false;
    }
    let typing = matches!(key, Key::Char(_) | Key::Space)
        && !m.has(fulgurite::Mods::CTRL)
        && !m.has(fulgurite::Mods::ALT)
        && !m.has(fulgurite::Mods::META);
    if !editing && !typing {
        return false;
    }
    let Some(f) = cx.input.focus.map(|f| f as usize) else { return false };
    if f >= <A::Tree as Widget>::NODE_COUNT {
        return false;
    }
    let node = fulgurite::widget::Node::node(cx.app.tree(), f);
    (editing && node.owns_arrows()) || (typing && node.caret_rect(cx.states, f).is_some())
}

impl<A: App, I: Invalidation> Hooks<A, I> for HostHooks<'_, A> {
    /// The frame list: cleared in [`Hooks::placed`], so a skipped frame
    /// keeps the list it has.
    type Sink = DisplayList;

    /// **A native menu activation is the application's** — M90/T90.4:
    /// addressed to the menu hook, not to a node. So are the desktop's
    /// theme (M92/T92.94) and a request to go back or forward
    /// (M104/T104.20).
    fn app_event(&mut self, cx: &mut Cx<'_, A, I>, ev: &Event) -> bool {
        match *ev {
            Event::Menu { id, from } => self.menu_hook(cx.app, id, crate::menu_hook::Chosen::From(from)),
            // The desktop's theme (M92/T92.94): the hook writes state,
            // and the keys asked after `App::update` read it.
            Event::Theme { dark } => {
                // M64/T64.7: what `prefers-color-scheme` asks, whether or
                // not the program has a hook; the after-update hook asks
                // the queries again.
                if self.composed.view.dark != dark {
                    self.composed.view.dark = dark;
                    self.composed.pending = !self.composed.blocks.is_empty();
                }
                match self.on_theme {
                    Some(hook) => self.outcome(hook(cx.app.state_mut(), dark)),
                    None => false,
                }
            }
            // Back or forward (M104/T104.20, issue #23): the program's, and
            // no node's.
            Event::Navigate { forward } => match self.on_navigate {
                Some(hook) => self.outcome(hook(cx.app.state_mut(), forward)),
                None => false,
            },
            _ => false,
        }
    }

    /// A drawn menu's choice, from the node that consumed it — asked
    /// only with a hook installed (K90b: the test is here, at the call,
    /// so a program with no menus never makes the call).
    fn claimed(&mut self, cx: &mut Cx<'_, A, I>, by: &pass::Consumed) -> bool {
        self.on_menu.is_some() && self.take_menus(cx.app, by)
    }

    /// **A key press nothing took is the application's** — M60/T60.1
    /// (`docs/plan-tally-slim.md` §2.1). In the one pump the window,
    /// `host()` and the agent share, so there is no second path for it to
    /// drift on. **The menu's accelerators first** — M90/T90.5 — and
    /// only with a menu installed (K90b: the test is here, at the call).
    fn unclaimed(&mut self, cx: &mut Cx<'_, A, I>, ev: &Event) -> bool {
        (self.menu.is_some() && self.accelerator(cx, ev)) || self.key_hook(cx, ev)
    }

    fn after_dispatch(&mut self, cx: &mut Cx<'_, A, I>, consumed: &mut pass::Consumed) -> bool {
        let mut handled = false;
        // **Visibility the last `place` found** — M85/T85.3. Offered to
        // each node as `Event::Visibility` (it records it and consumes),
        // then its own handler, asked with `NodeSel::visibility`, runs.
        // Before `update_marked`, as a handler's write is. **A delivery
        // that ran a handler is marked as a click is** (the driver's
        // `mark_handled`, through the answer here): the handler of an
        // unsplit application may write any widget, so it marks the
        // whole tree, and a split one marks what consumed it. Marked
        // only where it was consumed — `ScrollEnd`'s rule — when no
        // handler ran.
        if !self.view_pending.is_empty() {
            let table = <A::Tree as Widget>::SUB_TABLE;
            // **Drained in place** — M96/T96.12 (R-j-shell-2): this was
            // `mem::take`, which moved the buffer out and freed it, so the
            // next change `placed` recorded allocated again — one
            // allocation and one free per frame a watched node crossed the
            // fold (`tests/alloc_gate.rs`,
            // `a_frame_carrying_a_visibility_change_allocates_nothing`).
            for (node, visible) in self.view_pending.drain(..) {
                // **Who took it**, not what it appended (M96/T96.1,
                // R-j-frame-4; T95.10's `taker_since`, R-i-frame-5): the set
                // is de-duplicated and holds eight, so a ninth node that
                // flipped on the same frame appended nothing and was never
                // laid out again under `Boundaries`.
                let mark = consumed.mark();
                // Unbounded by a modal (M98/T98.1's `trap`, `None`): the
                // host's report about a node it placed, not a person's
                // input, and `Cx` carries no overlay list.
                let took = pass::deliver(cx.app, node, Event::Visibility { visible }, cx.input.mods, None, consumed);
                if pass::tell_visibility(cx.app, node, visible, cx.input.mods) {
                    handled = true;
                } else if let Some(k) = consumed.taker_since(mark).filter(|_| took) {
                    cx.invalidation.mark(fulgurite::style::subtree_range(table, k as usize));
                }
            }
        }

        // **A cancel the application asked for** — M28/T28.12.
        //
        // Before the drains, so a result that arrived this frame from a
        // task the application has just cancelled is dropped rather
        // than applied. After them it would be applied and *then*
        // cancelled, which is the ordering that makes a cancel look
        // unreliable under load.
        //
        // **Jobs only** (M94/T94.0, R-h-shell-2, D1): a running
        // subscription's sender carries `Inbox::LIVE` and keeps
        // delivering; the diff below is what ends a subscription.
        if cx.app.take_cancel() {
            self.inbox.cancel();
        }

        // **Subscriptions, diffed** — M28/T28.10.
        //
        // Before the outbox drain, so a subscription that starts this
        // frame is spawned on the same frame as a handler's request.
        // Both go through the one spawn path and the one ledger, but a
        // subscription's job is marked `long` and `Threads` runs it on a
        // thread of its own, not a pool worker (M91/T91.35).
        self.diff_subscriptions(cx.app);
        handled
    }

    /// What `App::now` declined, paired with the job `fn` from
    /// `App::job_for` — the **currently loaded** build's — and handed to
    /// the spawner.
    fn spawn(&mut self, _: &mut Cx<'_, A, I>, d: fulgurite::deferred::Descriptor) {
        match A::job_for(d) {
            Some(job) => {
                // `long` is the application's to say (M104/T104.17, #21).
                self.spawn_job(fulgurite::spawn::Job { desc: d, job, on_fail: Some(A::failed), long: A::long_job(d) }, false);
            }
            // **An unrecognised `(kind, step)` is dropped and counted**,
            // never guessed at — `docs/plan-tasks.md` §2.1. Guessing is
            // what makes a renumbering silently run the wrong step.
            None => *self.unknown_kind += 1,
        }
    }

    /// **Deferred results, before `update`** — M28/T28.2.
    ///
    /// `apply` reports whether it changed anything, for the same reason
    /// `update` does — under `Boundaries` a `false` is the difference
    /// between skipping the tree and walking it. An application that
    /// defers nothing has `Msg = Never`, and the drain is a `try_recv`
    /// on a queue nothing can write to.
    fn deferred_in(&mut self, cx: &mut Cx<'_, A, I>) -> Applied {
        // **An answer applied since the last pump** — M88/T88.3. It was
        // applied inside `Host::answer`, between frames, so its change
        // flag is taken here as the drains' own: it is the only route to
        // `mark_all` for an unsplit application and past the idle skip
        // (second review A2).
        // take: a flag, read and cleared; it holds no buffer.
        let mut changed = core::mem::take(self.answer_changed);
        // **Progress slots first** — M88/T88.1. One value per job in
        // flight, the newest each job reported; a job's last value is
        // never lost, because it stays in the ledger until this takes
        // it. Behind the ledger's length, so an application that spawns
        // nothing pays one comparison (K88b).
        if !self.ledger.is_empty() {
            self.inbox.drain_progress(self.ledger, &mut (&mut *cx.app, &mut changed), |(app, changed), m| {
                if A::apply(app.state_mut(), m) {
                    **changed = true;
                }
            });
        }
        let drained = self.inbox.drain_at_most(
            fulgurite::inbox::Inbox::<A::Msg>::PER_FRAME,
            &mut (&mut *cx.app, &mut changed),
            |(app, changed), m| {
                // The state, not the application (M33/T33.2): a message is
                // handler-shaped work and gets what a handler gets.
                if A::apply(app.state_mut(), m) {
                    **changed = true;
                }
            },
        );
        // What landed leaves the ledger (M47/T47.3). An empty ledger — every
        // application that spawns nothing — is a length check.
        if !self.ledger.is_empty() {
            self.ledger.prune();
        }
        // The tables' refusal counters, read while the application is
        // in hand (M92/T92.36): the hooks take `&mut`, and what reads
        // this has `&self`.
        *self.refusals = fulgurite::deferred::refusals(cx.app);
        Applied {
            changed,
            // A full drain may have left more behind; ask for another
            // frame rather than raising the cap, which is what keeps a
            // burst from becoming one long frame. Full is by what was
            // taken, dropped results included (M91/T91.36).
            more: drained.popped == fulgurite::inbox::Inbox::<A::Msg>::PER_FRAME,
        }
    }

    /// **A sheet keyed on state** — M60/T60.2
    /// (`docs/plan-tally-slim.md` §2.2). After `update`, because the
    /// key reads state that handlers, `apply`, `tick` and the key hook
    /// have all written by now; before layout, so the frame that lands
    /// a change of key is drawn with its sheet. Applying a sheet marks
    /// everything, so this frame is not skipped.
    ///
    /// **The whole sheet, not a subtree** — measured on the tally in
    /// `docs/results-cascade-cost.md` (M60/T60.2): at its size the
    /// scoped cascade saves too little to be worth the promise
    /// `restyle_subtree` needs from every caller (a new sheet may
    /// differ only inside the subtree).
    ///
    /// **A palette keyed on state, first** — M92/T92.32 (R-g-api-8). At
    /// the same point for the same reason, and before the sheet's key,
    /// so that a pump in which both change cascades once. A new
    /// palette replaces the one the host lent (`Cx::palette`), so the
    /// rest of this frame is cascaded, laid out and painted under it;
    /// then the kept sheet is cascaded again and everything marked, as
    /// [`crate::Host::set_palette`] does, unless the sheet's own key
    /// changed in the same pump, whose cascade does both.
    fn after_update(&mut self, cx: &mut Cx<'_, A, I>) {
        let mut recascade = false;
        if let Some(palette) = self.palette_key.as_mut().and_then(|k| k.changed(cx.app)) {
            if palette != *cx.palette {
                *cx.palette = palette;
                recascade = true;
                self.refill = true;
            }
        }
        if let Some(key) = self.sheet_key.as_mut() {
            if key.changed(cx.app) {
                if let Some(source) = self.sheet_source.clone() {
                    // The media blocks first (M64/T64.7): the sheet is
                    // composed with them.
                    if let Some(media) = self.media_source.as_ref() {
                        self.composed.set_blocks(media.media(cx.app));
                    }
                    // A live fill table (M102/T102.4): a changed entry
                    // changes the paint of every node that names it, which
                    // no restyle marks, so everything is.
                    if let Some(fills) = self.fills_source.as_ref() {
                        let table = fills();
                        if table != *self.fill_table {
                            // In place: the table is a kept buffer, and
                            // the frame path replaces none.
                            self.fill_table.clear();
                            self.fill_table.extend_from_slice(&table);
                            self.refill = true;
                            cx.invalidation.mark_all();
                        }
                    }
                    let sheet = source.sheet(cx.app);
                    apply_sheet(
                        cx.app,
                        cx.styles,
                        cx.palette,
                        &fulgurite::style::Interaction::of(cx.input),
                        cx.invalidation,
                        self.sheet,
                        self.composed,
                        cx.widgets,
                        #[cfg(feature = "lint")]
                        self.sheet_findings,
                        &sheet,
                    );
                    recascade = false;
                }
            }
        }
        if recascade {
            fulgurite::style::cascade_deep_with(
                cx.app.tree_mut(),
                self.sheet.sheet(),
                cx.palette,
                &fulgurite::style::Interaction::of(cx.input).with_widgets(cx.widgets.as_slice()),
                cx.styles,
            );
            self.composed.restyled.count(<A::Tree as Widget>::SUB_TABLE.len());
            cx.invalidation.mark_all();
        }
        // A theme event moved what `prefers-color-scheme` asks (M64/T64.7),
        // or a size or scale was given while the queries could not be asked
        // (M98/T98.4: a session's resize under M36's screen): the frame that
        // carried it is drawn with the blocks that match.
        if self.composed.pending {
            remedia(
                cx.app,
                cx.styles,
                cx.palette,
                &fulgurite::style::Interaction::of(cx.input),
                cx.invalidation,
                self.sheet,
                self.composed,
                cx.widgets,
                #[cfg(feature = "lint")]
                self.sheet_findings,
                false,
            );
        }
    }

    fn sheet(&self) -> fulgurite::style::Stylesheet<'_> {
        // Kept sorted, with what it names, by `keep_sheet` (`SheetBuf`):
        // no walk, which a pointer move asks for (M62/T62.7a).
        self.sheet.sheet()
    }

    fn placed(&mut self, cx: &mut Cx<'_, A, I>, window: fulgurite::display::Rect, list: &mut DisplayList) {
        // **Which watched nodes are in view** — M85/T85.3. Here,
        // because `place` is a whole-tree walk under every strategy,
        // so positions are fresh under `Boundaries` too. A change is
        // queued for the next pump, which `next_deadline_ms` asks for.
        if !self.view_watch.is_empty() {
            let table = <A::Tree as Widget>::SUB_TABLE;
            for (k, &node) in self.view_watch.iter().enumerate() {
                let now = pass::in_view(cx.app.tree(), table, cx.styles, cx.states, node as usize, window);
                if now != self.view_seen[k] {
                    self.view_seen[k] = now;
                    self.view_pending.push((node, now));
                }
            }
        }
        list.clear();
        // A palette that changed in this pump (M92/T92.32): the fill
        // table's role-named stops resolve against the new one, as
        // `Host::set_palette` resolves them between frames.
        if core::mem::take(&mut self.refill) {
            list.fills.clear();
            list.fills.extend(self.fill_table.iter().map(|f| f.resolve(cx.palette)));
        }
        // Tell paint where the frame is going, so a container can cull
        // children that cannot be seen (T16.12). **Physical** units —
        // the surface's — and a container still culls in its own logical
        // space, because `Scaled::clip_bounds` divides this back by the
        // scale on the way out.
        list.set_bounds(Some([0.0, 0.0, cx.size.0 as f32, cx.size.1 as f32]));
    }

    /// **The shadow oracle** — M34/T34.1, moved after paint by
    /// M41/T41.2. Only a strategy that can skip has anything to check,
    /// and a skipped frame is judged like a painted one: the list held
    /// is what is on screen, and the oracle's whole-tree frame must
    /// still equal it. Without that a skipped frame is the one frame
    /// nothing checks (`docs/plan-frame-cost.md` §5).
    fn finished(&mut self, _cx: &mut Cx<'_, A, I>, _f: &Frame, _metrics: &mut dyn TextMeasure, _list: &mut DisplayList) {
        #[cfg(feature = "shadow-oracle")]
        if I::CAN_SKIP {
            self.shadow_check(_cx, _metrics, _list);
            if _f.skipped {
                self.shadow.skipped += 1;
            }
        }
    }

    /// The stage clock and the pass counts — M53/T53.0, T53.1. Each
    /// stage is the time since the one before it ended.
    fn stage(&mut self, s: Stage) {
        let now = std::time::Instant::now();
        let ns = now.duration_since(self.since).as_nanos() as u64;
        self.since = now;
        match s {
            Stage::Input => self.stages.input = ns,
            Stage::Cascade { styled } => {
                self.stages.cascade = ns;
                self.passes.cascades += styled as u64;
            }
            Stage::Layout => {
                self.stages.layout = ns;
                self.passes.layouts += 1;
            }
            Stage::Place => {
                self.stages.place = ns;
                self.passes.places += 1;
            }
            Stage::Paint => {
                self.stages.paint = ns;
                self.passes.paints += 1;
            }
            Stage::Finish => self.stages.finish = ns,
            Stage::Skipped => self.passes.skipped += 1,
        }
    }
}

#[cfg(feature = "shadow-oracle")]
use fulgurite::Node as _;

#[cfg(feature = "shadow-oracle")]
impl<A: App> HostHooks<'_, A> {
    /// Judge the frame just painted against a whole-tree one — M34/T34.1,
    /// redesigned by M41/T41.2 (`docs/plan-boundaries-repair.md` §2.2).
    ///
    /// **When it runs: after paint and `Retention::finish`**, so the frame it
    /// judges is the bounded pass's own output, painted before anything
    /// here touched a widget. T34.1's first version ran *before* paint,
    /// and its second layout re-ran every `layout` on the live widgets —
    /// a `TextInput`'s scroll, a `Repeat`'s binds — so paint then drew
    /// the repaired widgets and the oracle judged a frame it had already
    /// fixed. Every defect it could see, it hid (R1-F6).
    ///
    /// **What it compares, in order:**
    ///
    /// 1. Each live **leaf's own paint** — every node with no table
    ///    children, which includes an arena container such as `Repeat` —
    ///    is signed from the bounded widgets *before* the second layout.
    /// 2. It lays out and places again under [`Changed::ALL`] into a
    ///    scratch copy of the states, and paints the whole tree — the
    ///    host's focus ring included, as the live frame draws it — into
    ///    a scratch list through `Scaled` —
    ///    **not** `Recording`, so retention, `last_damage` and the
    ///    journal are untouched — with scratch overlays.
    /// 3. `NodeState`, field by field: the first node that differs is
    ///    named by [`crate::state_divergence`], which compares every field
    ///    (M96/T96.10) and groups them as [`crate::Divergence::field`]
    ///    lists.
    /// 4. Otherwise the two lists' hashes. If they differ the leaf whose
    ///    signature moved is named with `field: "paint"` — state a widget
    ///    keeps for itself, which `NodeState` cannot show. A list that
    ///    differs with no leaf's signature moved is a container's own
    ///    internal state, and is reported against the root, still
    ///    `"paint"`.
    ///
    /// **What it cannot avoid: it repairs the frames *after* the one it
    /// judges.** Widgets are not `Clone` and `App` is not either, so the
    /// second layout runs on the live widgets, and the next frame starts
    /// from what it wrote. A defect is one report on its first frame, not
    /// pixels that persist — which is why a drive judging `Boundaries`
    /// keeps a leg without this feature (`plan-boundaries-repair.md` §0
    /// rule 2). **And a defect whose first visible frame is a later one is
    /// never reported** (M91/T91.3): a leaf cache left stale by an unmarked
    /// write that draws nothing yet is repaired by this relayout on the
    /// write's own frame, so the frame that would show it is correct.
    /// Measured on a probe leaf in `tests/shadow_masking.rs`: on screen
    /// without the oracle, unnamed with it, in every arm.
    ///
    /// One host, not two: a second host would run every handler and
    /// spawn every task twice. It reports rather than panics, because a
    /// panic in a debug window becomes a panic screen; set
    /// `FULGURITE_SHADOW_ABORT=1` to make it abort instead.
    ///
    /// **`FULGURITE_SHADOW_TALLY=<file>`** appends one line per compared
    /// frame to that file — `c`, or `d <exe> <thread> <frame> <node>
    /// <field>` for a host's first divergence — so a sweep over many
    /// processes, such as `cargo test --workspace` with this feature, can
    /// say how many frames it judged and where (M41/T41.7). Every host in
    /// every process appends to the one file; each line is written whole.
    ///
    /// **What it costs:** one whole-tree layout, place and paint, plus a
    /// paint of every leaf twice, on every frame the oracle is compiled
    /// into. A diagnostic behind its own feature; recorded, not gated.
    ///
    /// [`Changed::ALL`]: fulgurite::invalidate::Changed::ALL
    #[cfg(feature = "shadow-oracle")]
    fn shadow_check<I: Invalidation>(&mut self, cx: &mut Cx<'_, A, I>, metrics: &mut dyn TextMeasure, list: &DisplayList) {
        // The frame's own area, insets and all (M92/T92.53).
        let (origin, limits) = fulgurite::driver::area(cx.size, cx.scale, cx.insets);
        let table = <A::Tree as Widget>::SUB_TABLE;
        let mut sc = core::mem::take(self.shadow_scratch);
        // 1. The bounded widgets' own paint, before anything repairs it.
        crate::shadow_live(cx.app.tree(), table, &mut sc.live);
        // M82/T82.3: the scratch list resolves `fill` against the frame's
        // table (it survives `clear`, so this covers both signings and the
        // whole-tree frame), or every filled node would differ by its
        // gradient.
        sc.list.set_fills(&list.fills);
        crate::sign_leaves(cx.app.tree(), table, &sc.live, &*cx.states, &mut sc.list, &mut sc.before);

        // 2. The whole-tree frame, into scratch.
        let mut scratch = cx.states.to_vec();
        {
            let lcx = fulgurite::LayoutCx::with_changed(metrics, fulgurite::invalidate::Changed::ALL)
                .with_palette(cx.palette)
                .with_scale(cx.scale)
                .with_density(self.density)
                .with_viewport(origin, fulgurite::Size { w: limits.max_w, h: limits.max_h });
            // As the frame did: the tree beside the state its row binds
            // read (M92/T92.90).
            let (tree, state) = cx.app.layout_parts();
            let mut lcx = lcx.with_state(state);
            tree.layout(&mut lcx, limits, &*cx.styles, &mut scratch, 0);
            tree.place(origin, &*cx.styles, &mut scratch, 0);
        }
        sc.list.clear();
        sc.list.set_bounds(list.bounds);
        {
            let mut ov = fulgurite::overlay::Overlays::<16>::default();
            let mut out = fulgurite::Scaled::new(&mut sc.list, cx.scale);
            pass::paint_overlaid(cx.app.tree(), &scratch, &mut out, &mut ov);
            fulgurite::driver::paint_focus_ring::<A>(cx.app.tree(), &*cx.input, &scratch, &ov, cx.palette, &mut out);
        }
        let lists_differ = sc.list.hash_from(0) != list.hash_from(0);
        self.shadow.compared += 1;
        crate::shadow_tally(None);
        if self.shadow.first.is_some() {
            *self.shadow_scratch = sc;
            return;
        }

        // 3. `NodeState`, the more specific answer when it has one.
        //
        // The *deepest* differing node on the first chain, not the first
        // in table order: a leaf that grew grows every ancestor, and the
        // root is not what changed. Pre-order makes it one forward scan —
        // a differing node inside the current one's subtree is a
        // descendant of it.
        let differs = crate::state_divergence;
        let mut found: Option<(u32, &'static str)> = None;
        let mut end = cx.states.len();
        for (i, (a, b)) in cx.states.iter().zip(&scratch).enumerate() {
            if i >= end {
                break;
            }
            if let Some(field) = differs(a, b) {
                found = Some((i as u32, field));
                end = fulgurite::style::subtree_range(table, i).end.min(end);
            }
        }
        // 4. The lists, attributed to the leaf whose own paint moved.
        if found.is_none() && lists_differ {
            crate::sign_leaves(cx.app.tree(), table, &sc.live, &scratch, &mut sc.list, &mut sc.after);
            let leaf = sc.before.iter().zip(&sc.after).position(|(a, b)| a != b);
            found = Some((leaf.unwrap_or(0) as u32, "paint"));
        }
        *self.shadow_scratch = sc;
        if let Some((node, field)) = found {
            let d = crate::Divergence { frame: self.frame, node, field };
            crate::shadow_tally(Some(&d));
            if std::env::var_os("FULGURITE_SHADOW_ABORT").is_some() {
                // stderr: the process aborts on the next line, at a test
                // hook's request; a program's hook may not flush first.
                eprintln!("shadow oracle: {d:?}");
                std::process::abort();
            }
            self.shadow.first = Some(d);
        }
    }
}
