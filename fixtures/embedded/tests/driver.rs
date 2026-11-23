//! **The frame driver, on the leaf tier** — M92/T92.30
//! (`docs/seams-decision.md` §1, R-g-emb-5).
//!
//! The interactive firmware has a twin on `fulgurite::driver::Driver`,
//! and the difference between their `.text` is the driver's price. That
//! comparison means something only if the two do the same work, so this
//! holds their folds equal: every command either painted, in order, with
//! the marks, the click count and whether anything handled.

use embedded::{device_session_by_hand, device_session_on_driver, Checksum, Device, DeviceUi, DEVICE_NODES};
use fulgurite::{wid_index, NodeState, Style};

const INC: usize = wid_index!(DeviceUi, "inc");
const FIELD: usize = wid_index!(DeviceUi, "field");

type Session = fn(&mut Device, &mut [NodeState], &mut [Style], &mut Checksum, usize, usize) -> u32;

fn run(session: Session) -> (u32, Checksum, Device) {
    let mut dev = Device::new();
    let mut st = [NodeState::default(); DEVICE_NODES];
    let mut sty = [Style::default(); DEVICE_NODES];
    let mut out = Checksum::default();
    let fold = session(&mut dev, &mut st, &mut sty, &mut out, INC, FIELD);
    (fold, out, dev)
}

#[test]
fn the_twins_do_the_same_work() {
    let (hand, hand_out, hand_dev) = run(device_session_by_hand);
    let (driven, driven_out, driven_dev) = run(device_session_on_driver);
    println!(
        "by hand: fold {hand:#010x}, {} commands, {} glyphs, clicks {}, field {:?}",
        hand_out.cmds,
        hand_out.glyphs,
        hand_dev.clicks,
        hand_dev.ui.field.as_str()
    );
    println!(
        "on the driver: fold {driven:#010x}, {} commands, {} glyphs, clicks {}, field {:?}",
        driven_out.cmds,
        driven_out.glyphs,
        driven_dev.clicks,
        driven_dev.ui.field.as_str()
    );
    // The setup: the press landed, the character was typed, two frames
    // were painted. Without these the folds agree about nothing.
    for (name, dev, out) in [("by hand", &hand_dev, &hand_out), ("on the driver", &driven_dev, &driven_out)] {
        assert_eq!(dev.clicks, 1, "setup: {name}, the press on `inc` did not land");
        assert_eq!(dev.ui.field.as_str(), "7", "setup: {name}, the character was not typed");
        assert!(out.cmds >= 20, "setup: {name}, {} commands is not two frames", out.cmds);
    }
    assert_eq!(hand_out.cmds, driven_out.cmds, "the twins painted a different number of commands");
    assert_eq!(hand_out.hash, driven_out.hash, "the twins painted different streams");
    assert_eq!(hand, driven, "the twins' folds differ: marks, clicks or handled");
}

use embedded::{deck_fault, deck_session, Deck, DeckRun, DeckStep, DECK_NODES, DECK_STEPS};

/// The gate's session on a fresh application: what it did, each step,
/// and the application afterwards.
fn deck() -> (DeckRun, Vec<DeckStep>, Deck) {
    let mut deck = Deck::default();
    deck.arm();
    let mut st = [NodeState::default(); DECK_NODES];
    let mut sty = [Style::default(); DECK_NODES];
    let mut out = Checksum::default();
    let mut steps = Vec::new();
    let run = deck_session(&mut deck, &mut st, &mut sty, &mut out, &mut |_, step| steps.push(step));
    (run, steps, deck)
}

/// **Every step of the frame's order shows** — M92/T92.30's gate, on the
/// fixture's own host parts (`embedded::Quiet`, the baked face, no
/// allocator) and the `no_std` core. `embedded::deck_fault` has the
/// claims, and names the three driver faults that each fail one.
#[test]
fn the_driver_runs_every_step_of_the_session() {
    let (run, steps, deck) = deck();
    for (k, s) in steps.iter().enumerate() {
        println!(
            "step {k}: fold {:#018x}, {} commands, focus {:?}, echo {}",
            s.fold,
            s.commands,
            s.focus,
            if s.echo == s.fold { "equal" } else { "DIFFERS" }
        );
    }
    println!("{run}");
    println!(
        "after: {} clicks, {} ticks (want 1), armed {}, field {:?}, menu open {}, {} of {DECK_STEPS} steps changed the stream, {} late (bound 0), {} frames skipped, {} events",
        deck.clicks,
        deck.ticks,
        deck.armed,
        deck.ui.field.as_str(),
        deck.ui.menu.open,
        run.changed_steps,
        run.late_steps,
        run.skipped,
        run.events
    );
    assert_eq!(deck_fault(&run, &steps, &deck), None);
}

/// **The replay entry paints the frame again, and retention does not see
/// it** — M92/T92.30 (`docs/seams-decision.md` §7, item 5). With the
/// popup open, so the overlay rounds are part of what is replayed.
///
/// Two faults, each red by its own assertion: a replay that retention
/// observes doubles the next frame's command count (28 for 14), and one
/// that skips the overlay phase paints the popup where the tree has it,
/// before the buttons — the same 14 commands as a different stream. That
/// second one stayed green while the popup was the tree's last node,
/// where inline and overlay order are the same order.
#[test]
fn replay_paints_the_last_frame_unobserved() {
    use embedded::{deck_step, DeckDriver, Quiet, SHEET, SURFACE};
    use fulgurite::driver::{Digest, Parts};
    use fulgurite::{Recording, Retention};

    let mut deck = Deck::default();
    deck.arm();
    let mut st = [NodeState::default(); DECK_NODES];
    let mut sty = [Style::default(); DECK_NODES];
    let mut out = Checksum::default();
    let mut drv = DeckDriver::default();
    let mut input = fulgurite::event::InputState::default();
    let mut hooks: Quiet<Checksum> = Quiet::default();
    let mut face = embedded::face::FACE;
    let mut palette = fulgurite::style::Palette::LIGHT;
    fulgurite::style::cascade_deep_with(&mut deck.ui, SHEET, &palette, &fulgurite::style::Interaction::NONE, &mut sty);
    macro_rules! parts {
        () => {
            Parts { app: &mut deck, styles: &mut sty, states: &mut st, input: &mut input, palette: &mut palette, size: SURFACE, scale: 1.0, insets: [0; 4] }
        };
    }
    // Steps 0 to 5: the last one opens the popup.
    for k in 0..=5 {
        let (dt, events) = deck_step(k, &st).unwrap();
        events.into_iter().flatten().for_each(|ev| drv.post(ev));
        while drv.frame(parts!(), &mut hooks, dt, &mut face, &mut out).more {}
    }
    let live = drv.retain.last();
    assert!(deck.ui.menu.open, "setup: the popup is not open");

    let mut again = Digest::default();
    let mut second = Checksum::default();
    drv.replay(parts!(), &mut Recording::new(&mut second, &mut again));
    again.finish();
    println!("live frame: fold {:#018x}, {} commands; replayed: fold {:#018x}, {} commands", live.0, live.1, again.last().0, again.last().1);
    assert_eq!(again.last().1, live.1, "the replay painted {} commands of the frame's {}", again.last().1, live.1);
    assert_eq!(again.last(), live, "the replay painted a different stream");
    assert!(second.cmds > 0, "setup: the replay reached no sink");
    assert_eq!(drv.retain.last(), live, "the replay changed what retention holds");

    // And the frame after it is the frame before it: nothing the replay
    // did reached retention's running fold.
    drv.invalidate_all();
    drv.frame(parts!(), &mut hooks, 0.0, &mut face, &mut out);
    println!("the next frame: {} commands (want {})", drv.retain.last().1, live.1);
    assert_eq!(drv.retain.last(), live, "the frame after a replay differs: retention observed the replay");
}
