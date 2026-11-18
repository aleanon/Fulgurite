//! **The frame driver's gate, with `std` in the graph** — M92/T92.30
//! (`docs/plan-goal-fixes-d06e7bec.md`; `docs/seams-decision.md` §1, §2).
//!
//! One scripted session — a first frame, a press and release, a typed
//! character, a bound update, a timer's firing, a popup opened and
//! dismissed, focus moved (`embedded::deck_step` has the table) — run
//! through `fulgurite::driver::Driver`.
//!
//! The fixture's arm: its own host parts (`embedded::Quiet`, the baked
//! face, a checksum sink, no allocator), as `fixtures/embedded/tests/driver.rs`
//! runs it on the `no_std` core. Here `std` is in the graph, so this is
//! the same order under the other square root.

use embedded::{deck_fault, deck_session, Checksum, Deck, DeckRun, DeckStep, DECK_NODES, DECK_STEPS};
use fulgurite::{NodeState, Style};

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
