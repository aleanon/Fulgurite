//! **The frame driver's gate, with `std` in the graph** — M92/T92.30
//! (`docs/plan-goal-fixes-d06e7bec.md`; `docs/seams-decision.md` §1, §2).
//!
//! One scripted session — a first frame, a press and release, a typed
//! character, a bound update, a timer's firing, a popup opened and
//! dismissed, focus moved (`embedded::deck_step` has the table) — run
//! through `fulgurite::driver::Driver`.
//!
//! Two arms, one driver:
//!
//! - **the fixture's**: its own host parts (`embedded::Quiet`, the baked
//!   face, a checksum sink, no allocator), as
//!   `fixtures/embedded/tests/driver.rs` runs it on the `no_std` core;
//! - **the `std` host's** (M92/T92.34): `fulgurite_shell::Host`, whose
//!   `pump_with` and `tick` are that driver with the host's own hooks,
//!   painting into its display list.
//!
//! Both measure with the baked face and fold the stream with
//! `fulgurite::driver::Digest`, the retention `Recording` hands every
//! command to under `Scaled` (`docs/seams-decision.md` §2). Each arm
//! must satisfy `embedded::deck_fault`'s claims on its own, which is
//! what a fault in the driver's order fails; and the two must agree
//! frame by frame, which is what a fault in one host's parts fails.

use embedded::{deck_fault, deck_session, Checksum, Deck, DeckRun, DeckStep, DECK_NODES, DECK_STEPS};
use fulgurite::driver::Digest;
use fulgurite::{Boundaries, NodeState, Style};
use fulgurite_shell::Host;

/// The session on the fixture's host parts.
fn fixture_arm() -> (DeckRun, Vec<DeckStep>, Deck) {
    let mut deck = Deck::default();
    deck.arm();
    let mut st = [NodeState::default(); DECK_NODES];
    let mut sty = [Style::default(); DECK_NODES];
    let mut out = Checksum::default();
    let mut steps = Vec::new();
    let run = deck_session(&mut deck, &mut st, &mut sty, &mut out, &mut |_, step| steps.push(step));
    (run, steps, deck)
}

/// The driver, on the fixture's host parts, runs every step: the claims
/// are `embedded::deck_fault`'s, which names the driver faults that fail
/// each.
#[test]
fn the_driver_runs_the_session_on_the_fixtures_parts() {
    let (run, steps, deck) = fixture_arm();
    println!("{run}");
    println!(
        "{} of {DECK_STEPS} steps changed the stream, {} late (bound 0), {} ticks (want 1), {} events",
        run.changed_steps, run.late_steps, deck.ticks, run.events
    );
    assert_eq!(deck_fault(&run, &steps, &deck), None);
}

/// The session on the `std` host: the same steps, posted to a `Host`
/// that folds its stream with the same retention.
fn host_arm() -> (DeckRun, Vec<DeckStep>, Host<Deck, Digest, Boundaries<16>>) {
    let mut deck = Deck::default();
    deck.arm();
    let mut host: Host<Deck, Digest, Boundaries<16>> = Host::new(deck, embedded::SURFACE.0, embedded::SURFACE.1);
    host.set_stylesheet(embedded::SHEET.rules());
    let mut face = embedded::face::FACE;
    let mut run = DeckRun::default();
    let mut steps = Vec::new();
    let mut last = 0u64;
    let mut k = 0;
    while let Some((dt, events)) = embedded::deck_step(k, &host.states) {
        let posted = events.iter().flatten().count() as u32;
        events.into_iter().flatten().for_each(|ev| host.post(ev));
        run.events += posted;
        run.input_steps += (posted > 0) as u32;
        let mut dt = dt;
        let mut handled = false;
        // The step's frame, then every frame the host asks for: what a
        // window's loop does with `more_deferred`.
        for _ in 0..4 {
            host.tick(dt);
            dt = 0.0;
            let skipped_before = host.pass_counts().skipped;
            handled |= host.pump_with(&mut face);
            host.tick(0.0);
            run.frames += 1;
            if host.pass_counts().skipped > skipped_before {
                run.skipped += 1;
            } else {
                run.commands += host.driver.retain.last().1;
            }
            if !host.more_deferred() {
                break;
            }
        }
        run.handled_frames += handled as u32;
        let (fold, commands) = host.driver.retain.last();
        let focus = host.input.focus;
        // The echo, as the fixture's arm makes it.
        host.invalidate_all();
        host.tick(0.0);
        host.pump_with(&mut face);
        host.tick(0.0);
        let echo = host.driver.retain.last().0;
        run.late_steps += (echo != fold) as u32;
        run.changed_steps += (fold != last) as u32;
        last = fold;
        run.fold = (run.fold ^ fold).wrapping_mul(0x0100_0000_01b3);
        steps.push(DeckStep { fold, commands, focus, echo });
        k += 1;
    }
    run.focus = host.input.focus;
    (run, steps, host)
}

/// **`Host` runs the session on the same driver** — M92/T92.34. Its own
/// claims first, then frame by frame against the fixture's arm.
///
/// - Swapping `update` and layout in `fulgurite::driver` fails both arms
///   on the frame after the press: "a change reached the screen a frame
///   late".
/// - A `Host::tick` that drops its `dt` fails this arm's timer claim and
///   leaves the fixture's arm green: the fault is in one host's parts.
#[test]
fn host_runs_the_session_on_the_same_driver() {
    let (want, fixture, _) = fixture_arm();
    let (run, steps, host) = host_arm();
    println!("the fixture's parts: {want}");
    println!("the std host:        {run}");
    assert_eq!(deck_fault(&run, &steps, &host.app), None, "the std host's own claims");

    assert_eq!(steps.len(), fixture.len(), "the arms ran a different number of steps");
    for (k, (h, f)) in steps.iter().zip(&fixture).enumerate() {
        println!(
            "step {k}: host {:#018x} ({} commands, focus {:?}), fixture {:#018x} ({} commands, focus {:?})",
            h.fold, h.commands, h.focus, f.fold, f.commands, f.focus
        );
        assert_eq!(h.commands, f.commands, "step {k}: the arms painted a different number of commands");
        assert_eq!(h.fold, f.fold, "step {k}: the arms painted different streams");
        assert_eq!(h.echo, f.echo, "step {k}: the arms' echo frames differ");
        assert_eq!(h.focus, f.focus, "step {k}: focus is on a different node");
    }
    assert_eq!((run.frames, run.commands, run.fold), (want.frames, want.commands, want.fold), "the arms' totals differ");
}
