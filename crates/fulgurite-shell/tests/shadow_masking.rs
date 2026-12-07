//! **Does a relayout hide a stale leaf cache from the shadow oracle?** —
//! M91/T91.3 (R-agent-7, and the 26ff183 review critic's second
//! cross-cutting risk, `docs/results-review-26ff183.md` §3).
//!
//! The risk, stated so it can be tested: a leaf caches something in
//! `layout` and paints from it. An unmarked write leaves that cache stale
//! under `Boundaries`, because nothing lays the leaf out again. If the
//! write's first *visible* frame is a later one -- the leaf draws nothing
//! from the cache until some other change shows it -- then any relayout of
//! the live leaf in between repairs the cache before the frame on which
//! the defect would first show, and nothing ever sees it. Three relayouts
//! run on live widgets between frames when the oracle is compiled in:
//!
//! - the oracle's own `shadow_check`, which lays the live tree out again
//!   (into scratch states) after every frame it judges;
//! - the agent's audit (`natural()`, M57/A3), which re-lays out every live
//!   leaf in `Agent::frame_done`;
//! - both, as a window with the agent attached runs them.
//!
//! So: a probe leaf, `Late`, copies `input` into `off` in `layout` and
//! paints a bar at `off` only while `show` is set. Frame N writes `input`
//! with no mark, while `show` is off: nothing on that frame can differ.
//! Frame N+1 sets `show` (paint-only, as a slider's thumb is) and changes
//! a bound label, so the frame is not skipped; the leaf is clean, so a
//! bounded layout does not visit it, and it paints from whatever `off` is.
//!
//! - `the_defect_is_on_screen_without_the_oracle` (no `shadow-oracle`) is
//!   the ground truth: a bounded host paints the bar at the stale offset
//!   on frame N+1 and an `Everything` host does not.
//! - The three arms (`shadow-oracle`, and `agent` for two) run the
//!   same frames and report what the oracle named, with `off` printed
//!   beside it. A **positive control** in each arm writes `input` while
//!   `show` is already on, so the defect shows on frame N itself, and must
//!   be named there.
#![allow(dead_code)]

use core::cell::Cell;

use fulgurite::invalidate::Boundaries;
use fulgurite::prelude::*;
use fulgurite::retain::Incremental;
use fulgurite_shell::Host;
use fulgurite_widgets::prelude::*;

/// `layout` copies `input` into `off`; `paint` draws a bar at `off` while
/// `show` is set. `input` and `show` are written from outside with no
/// mark, which is the injection.
#[derive(Default)]
struct Late {
    input: Cell<f32>,
    show: Cell<bool>,
    /// What the last layout saw; paint draws from this.
    off: f32,
}

impl fulgurite::Widget for Late {
    const ARENA_NAMES: fulgurite::widget::ArenaNames = fulgurite::widget::ArenaNames::NONE;
    const NODE_COUNT: usize = 1;
    const DEPTH: usize = 1;
    const STACK: usize = ::fulgurite::desc::LEAF_STACK_BYTES;
    const IS_RIGID: bool = true;
    const SUB_TABLE: &'static [fulgurite::NodeDesc] =
        &[fulgurite::NodeDesc::new(0, fulgurite::NO_PARENT, 0, 0, 0)];
    const KIND: &'static str = "late-probe";
    const SEEDS: &'static [fulgurite::style::Seed] =
        &[fulgurite::style::Seed::unlinted(Self::KIND, Self::type_defaults)];
}

impl fulgurite::widget::Node for Late {
    fn layout(
        &mut self,
        _cx: &mut fulgurite::LayoutCx,
        limits: fulgurite::Constraints,
        style: &[fulgurite::Style],
        st: &mut [fulgurite::NodeState],
        i: usize,
    ) -> fulgurite::Size {
        self.off = self.input.get();
        let size = fulgurite::ops::resolve_self(limits, &style[i], fulgurite::Size { w: 60.0, h: 10.0 });
        fulgurite::ops::record_painted(st, i, limits, size, &style[i])
    }

    fn paint(&self, st: &[fulgurite::NodeState], i: usize, out: &mut dyn fulgurite::display::Painter) {
        if self.show.get() {
            let p = st[i].pos;
            out.rect([p.x + self.off, p.y, p.x + self.off + 4.0, p.y + 10.0], fulgurite::Color(0, 0, 0, 255));
        }
    }

    fulgurite::leaf_common!(Late, 0, nohit);
}

impl<S> fulgurite::event::Handlers<S> for Late {
    fn handler(&self, _sel: fulgurite::event::NodeSel) -> Option<fn(&mut S, &fulgurite::EventCtx)> {
        None
    }
}

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct Inner {
    #[widget_id("late")]
    late: Late,
}

#[derive(StaticTree, Default)]
#[widget(column, spacing = 4.0)]
struct LateUi {
    #[widget_id("count")]
    count: Label<String>,
    inner: Inner,
}

#[derive(DeriveApp, Default)]
struct LateApp {
    #[tree]
    ui: LateUi,
    #[bind(ui.count, "{}")]
    n: i64,
}

fn late_index() -> usize {
    fulgurite::style::index_of_wid(<LateUi as Widget>::SUB_TABLE, "late").unwrap()
}

/// What one run of the frames saw: `off` after frame N and after N+1,
/// the bar's x in the list on N+1, and the oracle's first divergence.
#[derive(Debug)]
struct Seen {
    off_after_n: f32,
    off_after_n1: f32,
    named: Option<(u64, u32, &'static str)>,
    frame_n: u64,
}

// ---------------------------------------------------------------------
// The ground truth: no oracle compiled in.
// ---------------------------------------------------------------------

#[cfg(not(feature = "shadow-oracle"))]
#[test]
fn the_defect_is_on_screen_without_the_oracle() {
    use fulgurite::invalidate::Everything;
    fn run<I: fulgurite::invalidate::Invalidation>() -> (f32, u64) {
        let mut h: Host<LateApp, Incremental, I> = Host::new(LateApp::default(), 200, 80);
        h.pump();
        h.pump();
        h.app.ui.inner.late.input.set(20.0); // frame N: unmarked, invisible
        h.pump();
        h.app.n += 1; // frame N+1: a bound label marks its node,
        h.app.ui.inner.late.show.set(true); // and the bar is shown
        h.pump();
        (h.app.ui.inner.late.off, h.list.hash_from(0))
    }
    let (bounded_off, bounded) = run::<Boundaries<16>>();
    let (full_off, full) = run::<Everything>();
    println!("frame N+1: Boundaries paints off {bounded_off}, Everything {full_off}; lists differ: {}", bounded != full);
    assert_eq!(full_off, 20.0, "setup: the whole-tree host did not lay the leaf out");
    assert_eq!(bounded_off, 0.0, "the injection is not exercised: the bounded host laid the clean leaf out anyway");
    assert_ne!(bounded, full, "the stale offset did not reach the list");
}

/// The agent's audit alone, no oracle: a bounded host with the agent
/// attached, as a drive's pixel leg runs it. `natural()` re-lays out the
/// live leaf after frame N, so frame N+1 paints the repaired offset and
/// equals the whole-tree frame: the defect the test above shows is gone
/// from the screen of any agent-attached drive.
#[cfg(all(not(feature = "shadow-oracle"), feature = "agent"))]
#[test]
fn the_audit_alone_repairs_the_stale_cache() {
    use fulgurite::invalidate::Everything;
    fn run<I: fulgurite::invalidate::Invalidation>(audit: bool) -> (f32, u64) {
        let mut agent = fulgurite_agent::Agent::new();
        let mut h: Host<LateApp, Incremental, I> = Host::new(LateApp::default(), 200, 80);
        let mut done = |h: &mut Host<LateApp, Incremental, I>| {
            if audit {
                let mut tree = fulgurite_agent::TreeMut::of_root(h.app.tree_mut(), &h.styles, &h.states, None);
                agent.frame_done(&mut tree, Default::default());
            }
        };
        h.pump();
        done(&mut h);
        h.pump();
        done(&mut h);
        h.app.ui.inner.late.input.set(20.0);
        h.pump();
        done(&mut h);
        let off_n = h.app.ui.inner.late.off;
        h.app.n += 1;
        h.app.ui.inner.late.show.set(true);
        h.pump();
        (off_n, h.list.hash_from(0))
    }
    let (off, bounded) = run::<Boundaries<16>>(true);
    let (_, full) = run::<Everything>(false);
    println!("the audit alone: off {off} entering frame N+1 (stale is 0); N+1 equals the whole-tree frame: {}", bounded == full);
    assert_eq!(off, 20.0, "the audit no longer repairs the leaf: R-agent-7's masking is gone -- update T91.3's record");
    assert_eq!(bounded, full, "the audit repaired the offset and the frame still differs");
}

// ---------------------------------------------------------------------
// The three arms, with the oracle compiled in.
// ---------------------------------------------------------------------

#[cfg(feature = "shadow-oracle")]
mod arms {
    use super::*;

    /// One host, driven frame by frame; `after` runs after every pump
    /// (nothing, the agent's `frame_done`, ...). `shown` puts the bar on
    /// screen before frame N: the positive control.
    pub(super) fn drive(
        h: &mut Host<LateApp, Incremental, Boundaries<16>>,
        shown: bool,
        after: &mut dyn FnMut(&mut Host<LateApp, Incremental, Boundaries<16>>),
    ) -> Seen {
        h.app.ui.inner.late.show.set(shown);
        h.app.n += 1; // a marked frame, so a shown bar is painted
        h.pump();
        after(h);
        h.pump();
        after(h);
        let r = h.shadow_report();
        assert!(r.compared > 0 && r.first.is_none(), "setup: a quiet start, got {r:?}");
        let frame_n = r.compared;
        h.app.ui.inner.late.input.set(20.0); // frame N: the unmarked write
        h.pump();
        let off_after_pump_n = h.app.ui.inner.late.off;
        after(h);
        let off_after_n = h.app.ui.inner.late.off;
        h.app.n += 1; // frame N+1
        h.app.ui.inner.late.show.set(true);
        h.pump();
        after(h);
        let off_after_n1 = h.app.ui.inner.late.off;
        let named = h.shadow_report().first.map(|d| (d.frame, d.node, d.field));
        println!(
            "  shown before N: {shown}; off after pump N {off_after_pump_n}, after frame N {off_after_n}, after N+1 {off_after_n1}; named {named:?} (frame N is {frame_n})"
        );
        Seen { off_after_n, off_after_n1, named, frame_n }
    }

    fn host() -> Host<LateApp, Incremental, Boundaries<16>> {
        Host::new(LateApp::default(), 200, 80)
    }

    /// Prints the arm's two runs and asserts the positive control: the
    /// write that shows on frame N is named on frame N, at the leaf.
    pub(super) fn arm(name: &str, after: &mut dyn FnMut(&mut Host<LateApp, Incremental, Boundaries<16>>)) -> Seen {
        println!("arm {name}:");
        let control = drive(&mut host(), true, after);
        assert_eq!(
            control.named.map(|(f, n, _)| (f, n)),
            Some((control.frame_n, late_index() as u32)),
            "{name}: positive control -- a stale cache visible on frame N was not named there: {control:?}"
        );
        drive(&mut host(), false, after)
    }

    /// The oracle's own relayout, and nothing else.
    #[test]
    fn arm_1_the_oracle_alone() {
        let seen = arm("the oracle alone", &mut |_| {});
        report("the oracle alone", &seen);
    }

    /// The oracle, plus the agent's per-frame audit on the host's tree --
    /// `Agent::frame_done`, whose `natural()` re-lays out every live leaf.
    #[cfg(feature = "agent")]
    #[test]
    fn arm_2_the_oracle_and_the_audit() {
        let mut agent = fulgurite_agent::Agent::new();
        let seen = arm("the oracle and the audit", &mut |h| {
            let mut tree = fulgurite_agent::TreeMut::of_root(h.app.tree_mut(), &h.styles, &h.states, None);
            agent.frame_done(&mut tree, Default::default());
        });
        report("the oracle and the audit", &seen);
    }

    /// What decides the outcome, printed beside it: whether frame N+1 was
    /// named, and the `off` the leaf held when frame N+1 began.
    ///
    /// **What it asserts is the masking, as measured** (T91.3): the
    /// oracle's own relayout repairs `off` inside pump N, so frame N+1 is
    /// correct and nothing is named. A change that makes the oracle see
    /// it fails here, and the record in `docs/plan-review-fixes-26ff183.md`
    /// T91.3 moves with it.
    pub(super) fn report(name: &str, seen: &Seen) {
        let n1_named = seen.named.is_some();
        println!(
            "{name}: deferred write -- off {} entering frame N+1 (stale is 0, repaired is 20); named on N+1: {n1_named}",
            seen.off_after_n
        );
        assert_eq!(
            (seen.off_after_n, n1_named),
            (20.0, false),
            "{name}: the masking T91.3 recorded has changed -- update its record: {seen:?}"
        );
    }
}

/// The third arm: a session driven as the window drives it, with the
/// agent attached -- `Session::frame` then `agent_frame_done`, the host's
/// own measure passed to the audit.
#[cfg(all(feature = "shadow-oracle", feature = "agent", feature = "fonts"))]
mod session_arm {
    use super::*;
    use fulgurite::Color;
    use fulgurite_shell::session::{Crashing, Local, Session};

    #[test]
    fn arm_3_a_session_with_the_agent_attached() {
        let run = |shown: bool| {
            let host: Host<LateApp, Incremental, Boundaries<16>> = Host::new(LateApp::default(), 200, 80);
            let mut s = Local::from_host(host, "shadow-masking", Color(255, 255, 255, 255), Crashing);
            fulgurite_shell::fonts::lend(&mut s);
            let mut t = 0.0;
            let mut frame = |s: &mut Local<LateApp, Crashing, Boundaries<16>>| {
                t += 16.0;
                s.frame(t, 200, 80);
                s.agent_frame_done(Default::default());
            };
            s.host.app.ui.inner.late.show.set(shown);
            s.host.app.n += 1;
            frame(&mut s);
            frame(&mut s);
            let r = s.host.shadow_report();
            assert!(r.compared > 0 && r.first.is_none(), "setup: a quiet start, got {r:?}");
            let frame_n = r.compared;
            s.host.app.ui.inner.late.input.set(20.0);
            frame(&mut s);
            let off_after_n = s.host.app.ui.inner.late.off;
            s.host.app.n += 1;
            s.host.app.ui.inner.late.show.set(true);
            frame(&mut s);
            let off_after_n1 = s.host.app.ui.inner.late.off;
            let named = s.host.shadow_report().first.map(|d| (d.frame, d.node, d.field));
            println!("  shown before N: {shown}; off after frame N {off_after_n}, after N+1 {off_after_n1}; named {named:?} (frame N is {frame_n})");
            Seen { off_after_n, off_after_n1, named, frame_n }
        };
        println!("arm a session with the agent attached:");
        let control = run(true);
        assert_eq!(
            control.named.map(|(f, n, _)| (f, n)),
            Some((control.frame_n, late_index() as u32)),
            "session: positive control -- a stale cache visible on frame N was not named there: {control:?}"
        );
        let seen = run(false);
        arms::report("a session with the agent attached", &seen);
    }
}
