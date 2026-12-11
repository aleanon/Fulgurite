//! **What a failed session takes, and what it gives back on retry** —
//! M91/T91.37 (R-winit-1 / R-shell-session-4, R-shell-session-5).
//!
//! M36 §2.2 swallows input while the panic screen is up, so nothing
//! piles up in the queue to replay into the application on retry. The
//! window's failed branch did that for its own events, but two producers
//! post into the session from outside it: a tray entry chosen
//! (`UserEvent::Menu` → `Session::post(Event::Menu)`) and a screen
//! reader's action (`Session::a11y_action`). Neither checked `failed()`,
//! and `Host::retry` cleared only the failure, so both ran on the first
//! frame after R, against state the panic may have half-mutated.
//! `scripts/panic_drive.sh`, M36's gate, is live and drives neither.
//!
//! Headless, on the `Local` a window holds: the session fails by a
//! button whose handler panics, and every setup step is asserted.

use fulgurite::event::EventCtx;
use fulgurite::prelude::*;
use fulgurite::menu::{MenuEntry, MenuMask, MenuSource};
use fulgurite::Event;
use fulgurite_shell::program::{application, KeyOutcome};
use fulgurite_shell::session::{Local, Recovering, Session};
use fulgurite_shell::tray::TraySpec;
use fulgurite_widgets::prelude::*;

const W: u32 = 240;
const H: u32 = 160;

#[derive(StaticTree, Default)]
#[widget(column, spacing = 8.0)]
struct Ui {
    #[widget_id("boom")]
    boom: Button<Fx>,
    #[widget_id("count")]
    count: Button<Fx>,
}

#[derive(DeriveApp, Default)]
struct Fx {
    #[tree]
    ui: Ui,
    /// Menu ids the hook ran with.
    menus: Vec<u32>,
    /// Activations of `#count`.
    clicks: u32,
}

fn boot() -> Fx {
    let mut f = Fx::default();
    f.ui.boom.label = "boom";
    f.ui.boom.on_click = Some(|_: &mut Fx, _: &EventCtx| panic!("a handler panicked on purpose (M91/T91.37)"));
    f.ui.count.label = "count";
    f.ui.count.on_click = Some(|f: &mut Fx, _: &EventCtx| f.clicks += 1);
    f
}

fn on_menu(f: &mut Fx, id: u32) -> KeyOutcome {
    f.menus.push(id);
    KeyOutcome::Handled
}

/// The tray the entries are chosen in (M100/T100.7: an activation is
/// judged by its menu's mask, so the ids must be the tray's).
const TRAY: [MenuEntry; 3] = [MenuEntry::new("Delete all", 7), MenuEntry::new("Keep", 8), MenuEntry::new("Other", 9)];
const ICON: [u8; 16] = [0x20; 16];

fn program() -> fulgurite_shell::program::Program<Fx> {
    application(boot).size(W, H).on_menu(on_menu).tray(TraySpec {
        icon: (2, 2, &ICON),
        tooltip: "panic-queue",
        menu: &TRAY,
        enabled: |_| MenuMask::ALL,
    })
}

fn index(wid: &str) -> usize {
    fulgurite::style::index_of_wid(<Ui as Widget>::SUB_TABLE, wid).expect(wid)
}

/// A session with the panic screen up.
fn failed() -> Local<Fx, Recovering> {
    let mut s = Local::from_program(program(), Recovering);
    fulgurite_shell::fonts::lend(&mut s);
    s.frame(16.0, W, H);
    let st = s.host.states[index("boom")];
    assert!(st.size.w > 0.0, "setup: #boom has no area");
    let (x, y) = (st.pos.x + st.size.w / 2.0, st.pos.y + st.size.h / 2.0);
    s.post(Event::down(x, y));
    s.post(Event::up(x, y));
    s.frame(16.0, W, H);
    assert!(s.failed(), "setup: the click on #boom did not fail the session");
    s
}

#[test]
fn tray_and_screen_reader_input_is_not_replayed_after_a_retry() {
    let mut s = failed();
    // Twice "Delete all" in the tray, and a screen reader activating
    // #count, all while the screen is up.
    s.post(Event::Menu { id: 7, from: MenuSource::Tray });
    s.post(Event::Menu { id: 7, from: MenuSource::Tray });
    let took = s.a11y_action(index("count") as u64 + 1, fulgurite::Action::Default);
    // And one posted to the host itself, past the session's refusal, as
    // a caller holding a `Host` (a headless one, `Host::guard`'s) can:
    // `Host::retry` must not replay it either.
    s.host.post(Event::Menu { id: 9, from: MenuSource::Tray });
    // R.
    assert!(s.retry(), "setup: the retry was refused");
    assert!(!s.failed(), "setup: the retry left the session failed");
    s.frame(16.0, W, H);
    s.frame(16.0, W, H);
    println!(
        "after R: the menu hook ran {:?} (want [], of [7, 7, 9] posted), #count activated {} times (want 0); \
         a11y_action answered {took} while failed (want false)",
        s.host.app.menus, s.host.app.clicks
    );
    assert!(s.host.app.menus.is_empty(), "tray entries chosen under the panic screen ran after R: {:?}", s.host.app.menus);
    assert_eq!(s.host.app.clicks, 0, "a screen reader's action under the panic screen ran after R");
    assert!(!took, "a failed session accepted a screen reader's action");

    // Accept direction: the same three after the retry all land.
    s.post(Event::Menu { id: 8, from: MenuSource::Tray });
    let took = s.a11y_action(index("count") as u64 + 1, fulgurite::Action::Default);
    s.frame(16.0, W, H);
    println!("recovered: menu {:?} (want [8]), clicks {} (want 1), took {took}", s.host.app.menus, s.host.app.clicks);
    assert_eq!(s.host.app.menus, vec![8], "a recovered session's tray entry did not run");
    assert_eq!(s.host.app.clicks, 1, "a recovered session's screen-reader action did not run");
}

/// **M91/T91.37 (R-shell-session-5): an answer delivered while the
/// screen is up is dropped, and the drop is the documented policy.**
/// `Session::answer` runs `App::answered` and `App::apply` under the
/// frame's guard, and a failed guard runs nothing, so a request taken
/// before the panic and answered under the screen (a screenshot, a
/// clipboard read) is gone. Its rustdoc said "applied inside this call"
/// and nothing about a failed session; it says so now. This pins the
/// drop: an answer the application does not model is *counted* when the
/// session is well (`Host::unmodelled_answers`), and under the screen
/// it is not even counted, because no application code ran to decline
/// it. After the retry the application has to ask again.
#[test]
fn an_answer_under_the_panic_screen_is_dropped() {
    let mut well = Local::from_program(program(), Recovering);
    fulgurite_shell::fonts::lend(&mut well);
    well.frame(16.0, W, H);
    well.answer(5, fulgurite::request::Answer::Written);
    let counted_well = well.host.unmodelled_answers();

    let mut s = failed();
    s.answer(5, fulgurite::request::Answer::Written);
    let counted_failed = s.host.unmodelled_answers();
    assert!(s.retry(), "setup: the retry was refused");
    s.frame(16.0, W, H);
    println!(
        "an unmodelled answer: counted {counted_well} on a well session (want 1, setup), \
         {counted_failed} under the panic screen (want 0: dropped before the application is asked), \
         {} after the retry",
        s.host.unmodelled_answers()
    );
    assert_eq!(counted_well, 1, "setup: a well session did not reach App::answered");
    assert_eq!(counted_failed, 0, "an answer under the panic screen reached the application");
    assert_eq!(s.host.unmodelled_answers(), 0, "a dropped answer came back after the retry");
}

/// Every label and value a published tree carries, with the node's role.
#[cfg(feature = "a11y")]
fn texts(s: &Local<Fx, Recovering>) -> Vec<(fulgurite::observe::accesskit::Role, String)> {
    let tree = s.a11y_tree().expect("an a11y build answers a tree").update;
    assert!(
        tree.nodes.iter().any(|(id, _)| *id == tree.focus),
        "the tree's focus {:?} names no node in it",
        tree.focus
    );
    tree.nodes
        .iter()
        .flat_map(|(_, n)| [n.label(), n.value()].into_iter().flatten().map(|t| (n.role(), t.to_string())))
        .collect()
}

/// **M91/T91.86 (R-close-8): under the panic screen the window publishes
/// the screen's tree, not the application's.** M36 §2.2 puts the
/// application out of reach while the screen is up: its input is
/// swallowed and its frame is replaced by the report. A screen reader
/// read the other half of R-winit-1's claim: `Session::a11y_tree` still
/// built the application's tree from the frame last laid out, so it
/// announced controls that were not on screen and could not be reached,
/// and never said that anything had failed. T91.37 fixed the replay and
/// left this.
///
/// The well session's tree names `#count` (setup); the failed one's must
/// name neither button and must carry the report's message and the retry
/// hint, as the screen draws them; after R the application's comes back.
#[cfg(feature = "a11y")]
#[test]
fn the_panic_screen_publishes_its_own_tree() {
    let has = |t: &[(fulgurite::observe::accesskit::Role, String)], s: &str| t.iter().any(|(_, x)| x.contains(s));
    let mut well = Local::from_program(program(), Recovering);
    fulgurite_shell::fonts::lend(&mut well);
    well.frame(16.0, W, H);
    let before = texts(&well);
    assert!(has(&before, "count"), "setup: a well session's tree does not name #count: {before:?}");

    let mut s = failed();
    let under = texts(&s);
    println!("under the panic screen the tree publishes {} texts: {under:?}", under.len());
    assert!(
        !has(&under, "count") && !has(&under, "boom"),
        "the application's tree is published under the panic screen: {under:?}"
    );
    assert!(has(&under, "on purpose (M91/T91.37)"), "the panic's message is not in the published tree: {under:?}");
    assert!(has(&under, "Press R to retry"), "the retry hint is not in the published tree: {under:?}");

    // Accept direction: after R the application's tree is back.
    assert!(s.retry(), "setup: the retry was refused");
    s.frame(16.0, W, H);
    let after = texts(&s);
    println!("after R: {after:?}");
    assert!(has(&after, "count") && !has(&after, "Press R to retry"), "after R the application's tree did not come back: {after:?}");
}

/// **M91/R-l-17: a failed session's cursor is the default arrow.** The
/// panic screen has no controls and swallows input, so the shape of the
/// control the pointer sat on when the panic hit must not outlive it.
/// The session's half already held, by `Host::recover_from_panic`
/// releasing the hover, and nothing pinned it; the defect was the
/// window's, whose failed branch returned before its frame's
/// `cursor::apply` and so never asked (shown live, on a private display;
/// the commit has the reading). The window now sets the default itself
/// while the screen is up, and this holds the session to the same answer.
#[test]
fn the_cursor_over_the_panic_screen_is_the_default() {
    use fulgurite::style::Cursor;
    let mut s = Local::from_program(program(), Recovering);
    fulgurite_shell::fonts::lend(&mut s);
    s.frame(16.0, W, H);
    let st = s.host.states[index("boom")];
    let (x, y) = (st.pos.x + st.size.w / 2.0, st.pos.y + st.size.h / 2.0);
    s.post(Event::PointerMove { x, y });
    s.frame(16.0, W, H);
    let before = Session::cursor(&mut s);
    assert_eq!(before, Cursor::Pointer, "setup: hovering #boom must show the pointing hand");
    s.post(Event::down(x, y));
    s.post(Event::up(x, y));
    s.frame(16.0, W, H);
    assert!(s.failed(), "setup: the click on #boom did not fail the session");
    let over_screen = Session::cursor(&mut s);
    println!("cursor: {before:?} over #boom, {over_screen:?} over the panic screen (want Default)");
    assert_eq!(over_screen, Cursor::Default, "the panic screen kept the dead application's cursor");

    // Accept direction: recovered, the same spot is the button's again.
    assert!(s.retry(), "setup: the retry was refused");
    s.post(Event::PointerMove { x, y });
    s.frame(16.0, W, H);
    let after = Session::cursor(&mut s);
    println!("cursor after the retry and a move: {after:?} (want Pointer)");
    assert_eq!(after, Cursor::Pointer, "a recovered session lost the button's cursor");
}

// ---- M98/T98.5 (R-m-platform-1): the panic reset names what it keeps ----
//
// `Host::recover_from_panic` released the input state field by field, and
// the list missed `held` (M57/A10's activation keys held down): a handler
// that panicked on an Enter press left Enter "held", the window swallows
// its release under the screen, and after R the next whole press read as
// an auto-repeat and activated nothing. The reset is a struct update from
// `InputState::default()` now, naming only what it keeps.

mod held_keys {
    use fulgurite::event::{EventCtx, InputState, Key, Mods, PressLatch};
    use fulgurite::hit::Inner;
    use fulgurite::prelude::*;
    use fulgurite::{Event, Point};
    use fulgurite_shell::Host;
    use fulgurite_widgets::prelude::*;

    #[derive(StaticTree, Default)]
    #[widget(row, spacing = 4.0)]
    struct Ui {
        #[widget_id("go")]
        go: Button<App>,
        #[widget_id("other")]
        other: Button<App>,
    }

    #[derive(DeriveApp, Default)]
    struct App {
        #[tree]
        ui: Ui,
        presses: u32,
        armed: bool,
    }

    fn host() -> Host<App> {
        let mut app = App::default();
        app.ui.go.label = "Go";
        app.ui.go.on_click = Some(|s: &mut App, _: &EventCtx| {
            if core::mem::take(&mut s.armed) {
                panic!("an activation handler panicked on purpose (M98/T98.5)");
            }
            s.presses += 1
        });
        app.ui.other.label = "Other";
        let mut h = Host::new(app, 240, 100);
        h.pump();
        h
    }

    fn key(h: &mut Host<App>, key: Key, down: bool) {
        h.post(Event::Key { key, down });
        let _ = h.guard(|h| h.pump());
    }

    fn press(h: &mut Host<App>, k: Key) {
        key(h, k, true);
        key(h, k, false);
    }

    /// The probe of R7 (`r7-platform/heldkey`), for Enter and Space.
    #[test]
    fn a_key_held_when_the_panic_hit_is_not_held_after_the_retry() {
        let mut wrong = Vec::new();
        for k in [Key::Enter, Key::Space] {
            let mut h = host();
            press(&mut h, Key::Tab);
            assert!(h.input.focus.is_some(), "setup: Tab focused nothing");
            press(&mut h, k);
            assert_eq!(h.app.presses, 1, "setup: a whole {k:?} press did not activate the focused button");
            // The handler panics on the down; the window swallows the up
            // while the screen is up (`panic_screen::while_failed`).
            h.app.armed = true;
            key(&mut h, k, true);
            assert!(h.failure().is_some(), "setup: the armed {k:?} press did not panic");
            h.retry();
            let _ = h.guard(|h| h.pump());
            press(&mut h, k);
            println!("{k:?}: held after the retry {:#04b}; presses after a fresh press {} (want 2)", h.input.held, h.app.presses);
            if h.app.presses != 2 {
                wrong.push(format!("{k:?}: a whole press after R activated nothing ({} presses, want 2)", h.app.presses));
            }
        }
        assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    }

    /// `Debug`'s `name: value` pairs, split at the top level.
    fn fields(s: &InputState) -> Vec<(String, String)> {
        let text = format!("{s:?}");
        let body = text.strip_prefix("InputState { ").and_then(|t| t.strip_suffix(" }")).expect("InputState's Debug shape");
        let (mut out, mut depth, mut start) = (Vec::new(), 0i32, 0usize);
        let b = body.as_bytes();
        for i in 0..=b.len() {
            let c = b.get(i).copied();
            match c {
                Some(b'(' | b'[' | b'{') => depth += 1,
                Some(b')' | b']' | b'}') => depth -= 1,
                Some(b',') | None if depth == 0 => {
                    let pair = body[start..i].trim();
                    let (name, value) = pair.split_once(": ").expect("a name: value pair");
                    out.push((name.to_owned(), value.to_owned()));
                    start = i + 1;
                }
                _ => {}
            }
        }
        out
    }

    /// What the reset keeps, and why.
    const KEPT: [(&str, &str); 4] = [
        ("focus", "the focused control is the application's, and a retry returns to it (M36 §2.2)"),
        ("focus_published", "coupled to `focus`: the next move clears the old node's `focused` bit through it"),
        ("mods", "the keys the user still holds; the window hands a change under the screen over on retry (M95/T95.5)"),
        ("focus_visible", "how the kept focus was reached, which its ring follows"),
    ];

    /// **Every field, set; the reset, read by field.** A field nobody set
    /// before the panic passes a reset whether or not it was reset, so the
    /// setup asserts every field differs from the default first, by name:
    /// a field added to `InputState` fails here until it gets a stimulus
    /// below or a reason in [`KEPT`].
    #[test]
    fn the_panic_reset_releases_every_input_field_but_what_it_keeps() {
        let mut h = host();
        press(&mut h, Key::Tab);
        h.post(Event::Modifiers(Mods::CTRL));
        let _ = h.guard(|h| h.pump());
        // The rest, written: each is a latch a live session sets on its
        // own, and together no one input state holds them at once.
        let i = &mut h.input;
        i.swallow_release = true;
        i.capture = Some(1);
        i.hovered = Some(1);
        i.hover_inner = Some(Inner { row: 3, node: 1 });
        i.pressed = Some(1);
        i.clicks = 2;
        i.state_writes.add(7);
        i.press = Some(PressLatch { node: 1, row: Some(3), generation: 4 });
        i.overlay_return[0] = Some((1, Some(0)));
        i.held = 0b11;
        i.pointer = Some(Point { x: 5.0, y: 5.0 });
        let before = fields(&h.input);
        let default = fields(&InputState::default());
        let unset: Vec<_> = before.iter().zip(&default).filter(|(b, d)| b.1 == d.1).map(|(b, _)| b.0.clone()).collect();
        println!("{} fields; set before the panic: {}; unset: {unset:?} (bound none)", before.len(), before.len() - unset.len());
        assert!(unset.is_empty(), "setup: these fields hold their default before the panic, so the reset is not tested on them: {unset:?}");

        let _ = h.guard(|_| -> () { panic!("a guarded entry panicked on purpose (M98/T98.5)") });
        assert!(h.failure().is_some(), "setup: the guarded panic was not kept");
        let after = fields(&h.input);
        let mut wrong = Vec::new();
        for ((name, b), ((_, a), (_, d))) in before.iter().zip(after.iter().zip(&default)) {
            let kept = KEPT.iter().any(|(k, _)| k == name);
            let want = if kept { b } else { d };
            println!("  {name:<16} before {b:<28} after {a:<28} {}", if kept { "kept" } else { "reset" });
            if a != want {
                wrong.push(format!("`{name}` {} the panic reset: {a}, want {want}", if kept { "was lost by" } else { "survived" }));
            }
        }
        assert!(wrong.is_empty(), "{}", wrong.join("\n"));

        // Focus kept, one ring: a move after the retry leaves one node
        // with its `focused` bit.
        h.retry();
        let _ = h.guard(|h| h.pump());
        press(&mut h, Key::Tab);
        let rings = h.states.iter().filter(|s| s.focused).count();
        println!("after the retry and a Tab: {rings} nodes focused (want 1), focus {:?}", h.input.focus);
        assert_eq!(rings, 1, "a focus move after the retry left {rings} focus rings");
    }
}
