//! **A step allocates nothing, on every catalogue kind that takes one** —
//! M98/T98.28 (`docs/plan-review-fixes-f0cbf519.md`, R-m-gates-6,
//! `docs/results-costs-m98c.md`).
//!
//! `NumberInput::set_value` built its text with `format!` on every step,
//! so an Increment, a Decrement, a SetValue or an Up or Down on a focused
//! field allocated and freed a `String` even when the text kept its length,
//! and `tests/alloc_gate.rs`' per-variant arms could not see it: they drive
//! each variant on one fixed widget (a `TextInput`, two `Button`s). This
//! file is that gate's per-widget sibling, and it **enumerates the family
//! instead of listing it**:
//!
//! - every node of the catalogue (`tests/catalogue`, one field per `Node`
//!   impl) that **takes** a step action — `Increment`/`Decrement`,
//!   `SetValue`, `Expand`/`Collapse` or `ScrollPage` — by the pass's own
//!   record of who consumed it (`Consumed::taker_since`), which is
//!   independent of the allocator this file counts; and
//! - every focusable node whose kind's row in `tests/catalogue/keys.rs`
//!   takes both arrows of a pair (Up and Down, Left and Right).
//!
//! Each member alternates the pair's two halves on a fresh catalogue under
//! `Boundaries<256>`: 20 warm events, then 40 counted, each an input and
//! the pump it owes. **Bound: 0 allocations and 0 frees**, or a reason in
//! [`REASONS`] that is held by a case (an entry no member meets is stale and
//! fails). Every member must also change a frame on at least half its
//! counted events, or it priced a no-op, unless [`QUIET`] says why the
//! step changes no pixel of the catalogue (and then it must change none). Prints every member with its
//! counts and the domain it covered; setup asserted: at least 8 action
//! members and 10 key members, and the catalogue's `NumberInput` among
//! both.
//!
//! The counter is per thread, and this file is its own binary with one
//! test, so a sibling cannot move it (R-k-close-12).
// A test target is its own crate root, so the library's Android allow of
// `missing_const_for_thread_local` does not reach it (R-g-close-62;
// the reason is at the library root's attribute, R-g-close-54).
#![cfg_attr(target_os = "android", allow(clippy::missing_const_for_thread_local))]

mod catalogue;

use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;

use catalogue::CatApp;
use fulgurite::event::{Action, ActionKind, Key};
use fulgurite::widget::{Node, Widget};
use fulgurite::Event;
use fulgurite_shell::text::{FontMetrics, FontStack};
use fulgurite_shell::Host;

#[path = "../../fulgurite-shell/tests/fonts/pinned.rs"]
mod pinned;

thread_local! {
    static ALLOCS: Cell<usize> = const { Cell::new(0) };
    static FREES: Cell<usize> = const { Cell::new(0) };
}

struct Counting;
// SAFETY: forwards to `System` unchanged; only counts.
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        let _ = ALLOCS.try_with(|c| c.set(c.get() + 1));
        unsafe { System.alloc(l) }
    }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
        let _ = FREES.try_with(|c| c.set(c.get() + 1));
        unsafe { System.dealloc(p, l) }
    }
    unsafe fn realloc(&self, p: *mut u8, l: Layout, n: usize) -> *mut u8 {
        let _ = ALLOCS.try_with(|c| c.set(c.get() + 1));
        unsafe { System.realloc(p, l, n) }
    }
}
#[global_allocator]
static A: Counting = Counting;

fn counters() -> (usize, usize) {
    (ALLOCS.with(Cell::get), FREES.with(Cell::get))
}

/// Members that allocate in steady state by design, `(member, step,
/// why)`; held by a case each.
const REASONS: &[(&str, &str, &str)] = &[];

/// Members whose step changes no pixel of the catalogue by design,
/// `(member, step, why)`: their zero is measured all the same, and each
/// must change no frame at all (a quiet member that paints is a stale
/// reason). The member is [`name`]'s `owner > kind #id`.
const QUIET: &[(&str, &str, &str)] = &[
    (
        "Ui > video #Video",
        "SetValue/SetValue",
        "a seek is a request: the position is the application's (`on_seek`), and the catalogue wires none",
    ),
    ("video > videotrack #video-track", "Increment/Decrement", "a seek is a request the catalogue's video answers with no `on_seek`"),
    ("video > videotrack #video-track", "SetValue/SetValue", "a seek is a request the catalogue's video answers with no `on_seek`"),
    ("video > videotrack #video-track", "Up/Down", "a seek is a request the catalogue's video answers with no `on_seek`"),
    ("video > videotrack #video-track", "Left/Right", "a seek is a request the catalogue's video answers with no `on_seek`"),
    ("Ui > textinput #TextInput", "Up/Down", "single-line: Up and Down are held and move nothing (keys.rs's row)"),
    ("picklist > textinput #chooser-trigger", "Left/Right", "a pick list's trigger is read-only: there is no caret to move"),
    ("Ui > tree #Tree", "Left/Right", "they open or close the lit row, and focus given by the pass lights none"),
    ("Ui > markdown #LinkedMarkdown", "Up/Down", "the catalogue's text has one link, so both keys land on it"),
    ("richtexteditor > textarea #editor-input", "Up/Down", "the catalogue's editor holds one line"),
];

type H = Host<CatApp, fulgurite::Incremental, fulgurite::invalidate::Boundaries<256>>;

struct T {
    h: H,
    m: FontMetrics,
}

impl T {
    fn new() -> T {
        let font = FontStack::from_bytes(pinned::bytes(), None).expect("the pinned face parses");
        let mut t = T { h: Host::new(CatApp { ui: catalogue::build() }, 800, 4000), m: FontMetrics::new(font) };
        t.pump();
        t.pump();
        t
    }

    fn pump(&mut self) -> bool {
        self.h.pump_with(&mut self.m)
    }

    /// Post `a` at `i` straight through the pass, as `Host::pump` does for
    /// a queued event, and answer who consumed it; marked after, so the
    /// next pump paints whole.
    fn taker(&mut self, i: usize, a: Action) -> Option<u32> {
        let ev = Event::Action { node: i as u32, action: a };
        let mut consumed = fulgurite::pass::Consumed::default();
        let mark = consumed.mark();
        let h = &mut self.h;
        let _ = fulgurite::pass::dispatch_overlaid_into(&mut h.app, &h.styles, &mut h.states, &mut h.input, &h.driver.overlays, &ev, &mut consumed);
        let t = consumed.taker_since(mark);
        h.invalidate_all();
        self.pump();
        t
    }

    fn focus(&mut self, i: usize) {
        self.h.input.focus = Some(i as u32);
        self.h.invalidate_all();
        self.pump();
    }
}

/// `owner > kind #id`: two nodes share an author id when one composite
/// holds them (the choosers' `#chooser-trigger`), and their owners tell
/// them apart.
fn name(t: &T, i: usize) -> String {
    let table = <catalogue::Ui as Widget>::SUB_TABLE;
    let p = table[i].parent;
    let owner = if p == fulgurite::NO_PARENT { "root" } else { t.h.app.ui.node(p as usize).kind_name() };
    format!("{owner} > {} #{}", t.h.app.ui.node(i).kind_name(), table[i].wid)
}

/// What one counted event is.
#[derive(Clone, Copy, Debug)]
enum Step {
    Act(Action, Action),
    Keys(Key, Key),
}

impl Step {
    fn label(self) -> String {
        match self {
            Step::Act(a, b) => format!("{:?}/{:?}", a.kind(), b.kind()),
            Step::Keys(a, b) => format!("{a:?}/{b:?}"),
        }
    }

    /// The `k`th event: the pair's halves in turn, then its pump.
    fn run(self, t: &mut T, i: usize, k: usize) {
        match self {
            Step::Act(a, b) => {
                t.h.action(i as u32, if k.is_multiple_of(2) { a } else { b });
                t.pump();
            }
            Step::Keys(a, b) => {
                let key = if k.is_multiple_of(2) { a } else { b };
                t.h.post(Event::Key { key, down: true });
                t.pump();
                t.h.post(Event::Key { key, down: false });
                t.pump();
            }
        }
    }
}

/// The step actions, each with its other half, the first being the one
/// that moves a catalogue node away from how it was built (every
/// disclosure starts open; every value sits inside its range).
fn action_pairs() -> Vec<(ActionKind, Action, Action)> {
    let pairs = vec![
        (ActionKind::Increment, Action::Increment, Action::Decrement),
        (ActionKind::Decrement, Action::Decrement, Action::Increment),
        (ActionKind::SetValue, Action::SetValue(0.25), Action::SetValue(0.75)),
        (ActionKind::Collapse, Action::Collapse, Action::Expand),
        (ActionKind::Expand, Action::Expand, Action::Collapse),
        (ActionKind::ScrollPage, Action::ScrollPage { dx: 0, dy: 1 }, Action::ScrollPage { dx: 0, dy: -1 }),
    ];
    // Exhaustive, so a step kind added to core is decided here.
    for &k in ActionKind::ALL {
        let step = match k {
            ActionKind::Increment
            | ActionKind::Decrement
            | ActionKind::SetValue
            | ActionKind::Expand
            | ActionKind::Collapse
            | ActionKind::ScrollPage => true,
            ActionKind::Default | ActionKind::Focus | ActionKind::ContextMenu => false,
        };
        assert_eq!(step, pairs.iter().any(|p| p.0 == k), "setup: {k:?} is a step kind and has no pair, or the reverse");
    }
    pairs
}

#[test]
fn every_catalogue_step_allocates_nothing_in_steady_state() {
    let table = <catalogue::Ui as Widget>::SUB_TABLE;
    let t0 = T::new();
    let live: Vec<usize> = (0..table.len())
        .filter(|&i| !fulgurite::pass::gone(table.len(), &t0.h.styles, &t0.h.states, i))
        .collect();
    let mut members: Vec<(usize, Step)> = Vec::new();
    // Action members: the pass says who took it, on a fresh catalogue.
    for &i in &live {
        let mut seen: Vec<(Action, Action)> = Vec::new();
        for (_, a, b) in action_pairs() {
            if seen.iter().any(|&(x, y)| (x, y) == (b, a)) {
                continue;
            }
            let mut t = T::new();
            if t.taker(i, a) == Some(i as u32) || t.taker(i, b) == Some(i as u32) {
                members.push((i, Step::Act(a, b)));
                seen.push((a, b));
            }
        }
    }
    let n_act = members.len();
    // Key members: the kind's row takes both arrows of a pair.
    for &i in &live {
        if !table[i].is_focusable() {
            continue;
        }
        let kind = t0.h.app.ui.node(i).kind_name();
        let Some(row) = catalogue::keys::row(kind, false) else { continue };
        for (a, b) in [(Key::Up, Key::Down), (Key::Left, Key::Right)] {
            if row.takes.contains(&a) && row.takes.contains(&b) {
                members.push((i, Step::Keys(a, b)));
            }
        }
    }
    let n_key = members.len() - n_act;
    let mut bad = Vec::new();
    let mut held = vec![0usize; REASONS.len()];
    let mut quiet_held = vec![0usize; QUIET.len()];
    for &(i, step) in &members {
        let mut t = T::new();
        let who = name(&t, i);
        // Focused first, keys or actions: a reader's action reaches a
        // control it is on, and some kinds paint what a step moved only
        // under focus (a menu bar's roving title).
        if table[i].is_focusable() {
            t.focus(i);
            assert_eq!(t.h.input.focus, Some(i as u32), "setup: focus did not stay on {who}");
        }
        for k in 0..20 {
            step.run(&mut t, i, k);
        }
        let (mut al, mut fr, mut changed) = (0, 0, 0);
        for k in 0..40 {
            t.h.take_damage_for_age(1);
            let c0 = counters();
            step.run(&mut t, i, k);
            let c1 = counters();
            (al, fr) = (al + c1.0 - c0.0, fr + c1.1 - c0.1);
            changed += !matches!(t.h.take_damage_for_age(1), fulgurite::Damage::None) as usize;
        }
        let reason = REASONS.iter().position(|(k, s, _)| *k == who && *s == step.label());
        let quiet = QUIET.iter().position(|(k, s, _)| *k == who && *s == step.label());
        println!(
            "{who}: {}: 40 events, allocs {al} frees {fr} (bound 0 each), {changed} changed a frame{}{}",
            step.label(),
            reason.map_or(String::new(), |r| format!(" (allocates by design: {})", REASONS[r].2)),
            quiet.map_or(String::new(), |q| format!(" (quiet by design: {})", QUIET[q].2))
        );
        match quiet {
            Some(q) => {
                quiet_held[q] += 1;
                if changed != 0 {
                    bad.push(format!("{who} {} is listed quiet ({}) and changed a frame on {changed} of 40 events", step.label(), QUIET[q].2));
                }
            }
            None if changed < 20 => {
                bad.push(format!("setup: {who} {} changed a frame on {changed} of 40 events: it priced a no-op", step.label()))
            }
            None => {}
        }
        match reason {
            Some(r) => held[r] += 1,
            None if (al, fr) != (0, 0) => bad.push(format!("{who}: {}: allocs {al} frees {fr}", step.label())),
            None => {}
        }
    }
    let names = |want: fn(&Step) -> bool| -> Vec<String> {
        members.iter().filter(|(_, s)| want(s)).map(|&(i, s)| format!("{} {}", name(&t0, i), s.label())).collect()
    };
    println!("action members {n_act} (bound >= 8): {:?}", names(|s| matches!(s, Step::Act(..))));
    println!("key members {n_key} (bound >= 10): {:?}", names(|s| matches!(s, Step::Keys(..))));
    assert!(n_act >= 8, "setup: only {n_act} catalogue nodes take a step action");
    assert!(n_key >= 10, "setup: only {n_key} catalogue nodes take an arrow pair");
    for want in [|s: &Step| matches!(s, Step::Act(..)), |s: &Step| matches!(s, Step::Keys(..))] {
        assert!(
            members.iter().any(|&(i, s)| want(&s) && t0.h.app.ui.node(i).kind_name() == "numberinput"),
            "setup: the catalogue's NumberInput is not a member"
        );
    }
    for (r, n) in REASONS.iter().zip(&held).chain(QUIET.iter().zip(&quiet_held)) {
        if *n == 0 {
            bad.push(format!("stale reason: no member is {} {}", r.0, r.1));
        }
    }
    assert!(bad.is_empty(), "a step touched the allocator in steady state: {bad:#?}");
}

