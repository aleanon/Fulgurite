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
use fulgurite::Event;
use fulgurite_shell::program::{application, KeyOutcome};
use fulgurite_shell::session::{Local, Recovering, Session};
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

fn index(wid: &str) -> usize {
    fulgurite::style::index_of_wid(<Ui as Widget>::SUB_TABLE, wid).expect(wid)
}

/// A session with the panic screen up.
fn failed() -> Local<Fx, Recovering> {
    let mut s = Local::from_program(application(boot).size(W, H).on_menu(on_menu), Recovering);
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
    s.post(Event::Menu { id: 7 });
    s.post(Event::Menu { id: 7 });
    let took = s.a11y_action(index("count") as u64 + 1, fulgurite::Action::Default);
    // And one posted to the host itself, past the session's refusal, as
    // a caller holding a `Host` (a headless one, `Host::guard`'s) can:
    // `Host::retry` must not replay it either.
    s.host.post(Event::Menu { id: 9 });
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
    s.post(Event::Menu { id: 8 });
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
    let mut well = Local::from_program(application(boot).size(W, H).on_menu(on_menu), Recovering);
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
    let mut well = Local::from_program(application(boot).size(W, H).on_menu(on_menu), Recovering);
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
    let mut s = Local::from_program(application(boot).size(W, H).on_menu(on_menu), Recovering);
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
