//! **A replay that diverges is an error** — M48/T48.0 and T48.10 (R13-F6,
//! `docs/plan-agent-truth.md` §1.3).
//!
//! `Recording::replay` discarded every reply (`let _ =`), `check` took no
//! stylesheet although the module doc names it as a header field whose
//! mismatch is "a hard error rather than a diff", and `export_test`
//! emitted `let _ =` per step and a placeholder comment where the
//! assertions belong. So a corrupted recording replayed `Ok`, a
//! mismatched sheet replayed `Ok`, and an exported test with a selector
//! that no longer exists compiled and passed (the review's probes
//! 580f9f6). Each case here is one of those, with its expectation
//! inverted; the accept direction is `tests/session.rs`'s round trip.

use fulgurite_widgets::ops::{Button, Label};
use fulgurite::{pass, Constraints, Event, EventCtx, InputQueue, NodeState, StaticTree, Widget};
use fulgurite_agent::session::{Header, Recording, ReplayError};
use fulgurite_agent::{Agent, AgentHost, TreeRef};
use serde_json::{json, Value};

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct Ui {
    #[widget_id("count")]
    count: Label<String>,
    #[widget_id("inc")]
    inc: Button<App>,
    #[widget_id("dec")]
    dec: Button<App>,
}

#[derive(Default)]
struct App {
    ui: Ui,
    n: i32,
}

impl fulgurite::event::App for App {
    // M33: this app keeps handlers on the whole of itself.
    type State = Self;
    fn state_mut(&mut self) -> &mut Self::State {
        self
    }
    // M28/T28.2: this fixture defers no work. `Never` is
    // uninhabited, so nothing can be sent and `apply` cannot
    // be called.
    type Msg = fulgurite::event::Never;
    fn apply(_: &mut Self, m: Self::Msg) -> bool {
        match m {}
    }
    type Tree = Ui;
    fn tree(&self) -> &Ui {
        &self.ui
    }
    fn tree_mut(&mut self) -> &mut Ui {
        &mut self.ui
    }
    fn update(&mut self) -> bool {
        // `set_str` compares before it writes, so this reports
        // precisely (T16.10).
        self.ui.count.set_str(&self.n.to_string())
    }
}

const W: u32 = 200;
const H: u32 = 200;
const VIEW: Constraints =
    Constraints { min_w: 0.0, max_w: W as f32, min_h: 0.0, max_h: H as f32 };

struct Host {
    app: App,
    styles: Vec<fulgurite::Style>,
    states: [NodeState; Ui::NODE_COUNT],
    queue: InputQueue<64>,
    input: fulgurite::event::InputState,
}

impl Host {
    fn new() -> Self {
        let mut app = App::default();
        app.ui.inc.label = "+";
        app.ui.inc.on_click = Some(|a: &mut App, _: &EventCtx| a.n += 1);
        app.ui.dec.label = "-";
        app.ui.dec.on_click = Some(|a: &mut App, _: &EventCtx| a.n -= 1);
        let styles = pass::default_styles(&app.ui);
        let mut h = Host {
            app,
            styles,
            states: [NodeState::default(); Ui::NODE_COUNT],
            queue: InputQueue::new(),
            input: Default::default(),
        };
        h.pump();
        h
    }
}

impl AgentHost for Host {
    fn input_capacity(&self) -> usize {
        self.queue.capacity()
    }
    fn tree(&self) -> TreeRef<'_> {
        TreeRef::of_root(&self.app.ui, &self.styles, &self.states)
    }
    fn frame_to(&mut self, agent: &mut fulgurite_agent::Agent) -> bool {
        let mut tree = fulgurite_agent::TreeMut::of_root(&mut self.app.ui, &self.styles, &self.states, None);
        agent.frame_done(&mut tree, Default::default());
        true
    }
    fn enqueue(&mut self, ev: Event) {
        self.queue.push(ev);
    }
    fn pump(&mut self) -> (u64, bool) {
        let mut handled = false;
        while let Some(ev) = self.queue.pop() {
            handled |= pass::dispatch(
                &mut self.app,
                &self.styles,
                &mut self.states,
                &mut self.input,
                &ev,
            );
        }
        fulgurite::event::App::update(&mut self.app);
        pass::layout(&mut self.app.ui, &self.styles, &mut self.states, VIEW);
        (1, handled)
    }
}

fn header() -> Header {
    Header {
        width: W,
        height: H,
        stylesheet: "default".into(),
        measurer: "block".into(),
        palette: "light".into(),
        start_frame: 0,
    }
}


fn drive(h: &mut Host, agent: &Agent, rec: &mut Recording, method: &str, params: Value) -> Value {
    let reply = agent.dispatch_input(h, &json!({ "jsonrpc": "2.0", "id": 1, "method": method, "params": params }));
    rec.note(method, &params, &reply);
    reply
}

const PROPS: &str = "(200, 200, \"default\", \"block\", \"light\")";

fn final_tree(h: &mut Host, agent: &Agent) -> Value {
    agent.dispatch_input(h, &json!({ "jsonrpc": "2.0", "id": 0, "method": "ui.getTree" }))["result"].clone()
}

#[test]
fn a_corrupted_recording_diverges() {
    let agent = Agent::new();
    let mut h = Host::new();
    let mut rec = Recording::new(header());
    for _ in 0..3 {
        drive(&mut h, &agent, &mut rec, "input.click", json!({ "selector": "#inc" }));
    }
    assert_eq!(h.app.n, 3, "setup: three clicks landed");
    // One step's selector no longer exists; another clicks empty space.
    rec.calls[1].1 = json!({ "selector": "#nope" });
    rec.calls[2].1 = json!({ "x": 199.0, "y": 199.0 });
    let mut fresh = Host::new();
    let r = rec.replay(&agent, &mut fresh, W, H, "default", "block", "light");
    println!("replay -> {r:?}, fresh n={} / recorded {}", fresh.app.n, h.app.n);
    match r {
        Err(ReplayError::Diverged { step: 2, .. }) => {}
        other => panic!("a corrupted recording must diverge at step 2, got {other:?} (fresh n={})", fresh.app.n),
    }
}

#[test]
fn a_stylesheet_mismatch_is_refused() {
    let agent = Agent::new();
    let mut rec = Recording::new(Header { stylesheet: "dark-compact".into(), ..header() });
    rec.note("input.click", &json!({ "selector": "#inc" }), &json!({ "result": { "handled": true } }));
    let mut fresh = Host::new();
    let r = rec.replay(&agent, &mut fresh, W, H, "default", "block", "light");
    println!("replay -> {r:?} (recorded `dark-compact`, host `default`), fresh n={}", fresh.app.n);
    assert!(matches!(r, Err(ReplayError::Mismatch { field: "stylesheet", .. })), "{r:?}");
    assert_eq!(fresh.app.n, 0, "and a refused replay runs nothing");
}

// ---- exports, run: the generated source, included and called ----------

/// The recording both exports below are made from; `missing` adds a third
/// click on `#inc` and then renames it to a selector that does not exist,
/// as a rename in the application would. It is renamed after recording:
/// a step that was refused when recorded is asserted refused, and passes
/// (M96/T96.16, R-j-agent-2; `refused` below).
fn recorded(missing: bool) -> (Recording, Value) {
    let agent = Agent::new();
    let mut h = Host::new();
    let mut rec = Recording::new(header());
    drive(&mut h, &agent, &mut rec, "input.click", json!({ "selector": "#inc" }));
    drive(&mut h, &agent, &mut rec, "input.click", json!({ "selector": "#inc" }));
    if missing {
        drive(&mut h, &agent, &mut rec, "input.click", json!({ "selector": "#inc" }));
        rec.calls[2].1 = json!({ "selector": "#does-not-exist" });
    }
    let tree = final_tree(&mut h, &agent);
    (rec, tree)
}

/// A session with one ordinary refusal: a click on a selector that does
/// not exist (NOT_FOUND), then the click it meant (M96/T96.16,
/// R-j-agent-2).
fn recorded_refusal() -> (Recording, Value) {
    let agent = Agent::new();
    let mut h = Host::new();
    let mut rec = Recording::new(header());
    let nope = drive(&mut h, &agent, &mut rec, "input.click", json!({ "selector": "#nope" }));
    assert!(nope.get("error").is_some(), "setup: the click on #nope was not refused: {nope}");
    drive(&mut h, &agent, &mut rec, "input.click", json!({ "selector": "#inc" }));
    assert_eq!(h.app.n, 1, "setup: the second click did not land");
    let tree = final_tree(&mut h, &agent);
    (rec, tree)
}

/// **An identical refusal replays green** — M96/T96.16 (R-j-agent-2, Q5).
/// `replay` called any error a divergence, so this recording, refused at
/// step 1 with the same code it was recorded with, answered `Diverged {
/// step: 1, recorded: error -32001, got: error -32001 }`.
#[test]
fn an_identical_refusal_replays_green() {
    let agent = Agent::new();
    let (rec, _) = recorded_refusal();
    println!("recorded outcomes: {:?}", rec.outcomes);
    assert!(rec.outcomes[0].error.is_some(), "setup: step 1 was not recorded as refused");
    let mut fresh = Host::new();
    let r = rec.replay(&agent, &mut fresh, W, H, "default", "block", "light");
    println!("replay -> {r:?}, fresh n={} (want Ok, 1)", fresh.app.n);
    assert_eq!(r, Ok(()), "a recording whose refusal replays identically diverged");
    assert_eq!(fresh.app.n, 1, "the replay did not run the step after the refusal");
}

/// And the refusal is compared, not ignored: a step refused when recorded
/// that succeeds on replay, or is refused with another code, diverges.
#[test]
fn a_refusal_that_replays_otherwise_diverges() {
    let agent = Agent::new();
    let (mut rec, _) = recorded_refusal();
    rec.calls[0].1 = json!({ "selector": "#inc" });
    let mut fresh = Host::new();
    let r = rec.replay(&agent, &mut fresh, W, H, "default", "block", "light");
    println!("refused when recorded, succeeds now -> {r:?}");
    assert!(matches!(r, Err(ReplayError::Diverged { step: 1, .. })), "{r:?}");
    let (mut rec, _) = recorded_refusal();
    rec.outcomes[0].error = Some(-1);
    let r = rec.replay(&agent, &mut Host::new(), W, H, "default", "block", "light");
    println!("refused with another code when recorded -> {r:?}");
    assert!(matches!(r, Err(ReplayError::Diverged { step: 1, .. })), "{r:?}");
}

/// A recording whose params a JSON writer and a Rust lexer disagree on
/// (M94/T94.24, R-h-close-37): typed text holding every C0 control --
/// serde_json writes U+0008 as `\b`, U+000C as `\f` and the rest as
/// `\u00XX`, none of which rustc accepts -- and a click carrying an
/// integer past `i32` (`n`, which the agent ignores), which an untyped
/// literal in `json!` overflows.
fn recorded_controls() -> (Recording, Value) {
    let agent = Agent::new();
    let mut h = Host::new();
    let mut rec = Recording::new(header());
    let controls: String = (0u8..0x20).map(char::from).chain(['\u{7f}', '"', '\\', '{', '}']).collect();
    let typed = drive(&mut h, &agent, &mut rec, "input.type", json!({ "text": format!("a{controls}b") }));
    println!("input.type of every C0 control -> {typed}");
    let far = drive(&mut h, &agent, &mut rec, "input.click", json!({ "selector": "#dec", "n": 3_000_000_000u64 }));
    println!("input.click with n = 3e9 -> {far}");
    drive(&mut h, &agent, &mut rec, "input.click", json!({ "selector": "#inc" }));
    let tree = final_tree(&mut h, &agent);
    (rec, tree)
}

/// A session a drive ended with `app.quit` (M100/T100.36,
/// R-o-agent-reload-macros-4): a click, then the window's step, noted with
/// the window's ok reply as a live drive notes it (no host but the window
/// answers it).
fn recorded_quit() -> (Recording, Value) {
    let agent = Agent::new();
    let mut h = Host::new();
    let mut rec = Recording::new(header());
    drive(&mut h, &agent, &mut rec, "input.click", json!({ "selector": "#inc" }));
    rec.note("app.quit", &json!({}), &json!({ "jsonrpc": "2.0", "id": 2, "result": { "quitting": true } }));
    assert_eq!(rec.len(), 2, "setup: the window's step was not kept");
    let tree = final_tree(&mut h, &agent);
    (rec, tree)
}

mod exported {
    use super::Host;
    include!("exported/untouched.rs");
    include!("exported/missing_selector.rs");
    include!("exported/controls.rs");
    include!("exported/refused.rs");
    include!("exported/window_step.rs");
}

/// **The committed exports are the exporter's output**, regenerated and
/// compared byte for byte — so the two included files cannot drift into
/// hand-written tests. `FULGURITE_BLESS=1` rewrites them.
#[test]
fn the_included_exports_are_what_the_exporter_writes() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/exported");
    for (file, name, which) in [
        ("untouched.rs", "untouched", 0),
        ("missing_selector.rs", "missing_selector", 1),
        ("controls.rs", "controls", 2),
        ("refused.rs", "refused", 3),
        ("window_step.rs", "window_step", 4),
    ] {
        let (rec, tree) = match which {
            2 => recorded_controls(),
            3 => recorded_refusal(),
            4 => recorded_quit(),
            _ => recorded(which == 1),
        };
        let src = rec.export_fn(name, "Host::new()", PROPS, &tree);
        let path = dir.join(file);
        if std::env::var("FULGURITE_BLESS").is_ok_and(|v| v == "1") {
            std::fs::write(&path, &src).unwrap();
        }
        let have = std::fs::read_to_string(&path).unwrap_or_default();
        assert_eq!(have, src, "{} is not the exporter's output; re-run with FULGURITE_BLESS=1", path.display());
    }
}

/// Accept: an untouched export passes.
#[test]
fn an_untouched_export_passes() {
    exported::untouched();
}

/// Accept, and the compile claim (R-h-close-37): an export of typed
/// control characters and an integer past `i32` compiles -- it is
/// `include!`d above, so a JSON escape in it fails this file's build --
/// and replays.
#[test]
fn an_export_of_control_characters_and_a_wide_integer_compiles_and_replays() {
    let (rec, _) = recorded_controls();
    let src = rec.export_fn("controls", "Host::new()", PROPS, &Value::Null);
    println!("{src}");
    exported::controls();
}

/// Accept (M96/T96.16, R-j-agent-2): an export of a session with a
/// refused step asserts the refusal and passes.
#[test]
fn an_export_with_an_identical_refusal_passes() {
    exported::refused();
}

/// An export whose recording clicked a selector that no longer exists
/// panics, naming its step.
#[test]
fn an_export_with_a_missing_selector_fails_naming_its_step() {
    let r = std::panic::catch_unwind(exported::missing_selector);
    let msg = match &r {
        Err(p) => p.downcast_ref::<String>().cloned().or_else(|| p.downcast_ref::<&str>().map(|s| s.to_string())).unwrap_or_default(),
        Ok(()) => String::new(),
    };
    println!("exported missing_selector -> {}", if r.is_ok() { "passed".into() } else { msg.clone() });
    assert!(r.is_err(), "an export with a missing selector passed");
    assert!(msg.contains("step 3"), "the panic does not name the step: {msg}");
}

/// **An exported window step is refused by name, as replay refuses it** —
/// M100/T100.36 (R-o-agent-reload-macros-4). `replay` refuses a
/// `MethodClass::WindowStep` as `ReplayError::WindowOnly`; `export_fn` wrote
/// it as an ordinary step, so the exported test asserted that a host
/// answered `app.quit` without error, and failed as "step 2 (`app.quit`)
/// failed" against the agent's METHOD_NOT_FOUND. Both now ask one
/// `session::on_host`, and the export stops at the step with the refusal
/// by name.
#[test]
fn an_exported_window_step_is_refused_by_name_as_replay_refuses_it() {
    let agent = Agent::new();
    let (rec, _) = recorded_quit();
    let r = rec.replay(&agent, &mut Host::new(), W, H, "default", "block", "light");
    let run = std::panic::catch_unwind(exported::window_step);
    let msg = match &run {
        Err(p) => p.downcast_ref::<String>().cloned().or_else(|| p.downcast_ref::<&str>().map(|s| s.to_string())).unwrap_or_default(),
        Ok(()) => String::new(),
    };
    println!("replay -> {r:?}; the export -> {}", if run.is_ok() { "passed".into() } else { msg.clone() });
    assert_eq!(
        r,
        Err(ReplayError::WindowOnly { step: 2, method: "app.quit".into() }),
        "setup: replay does not refuse the window step by name"
    );
    assert!(run.is_err(), "the export of a window step passed where replay refuses it");
    assert!(
        msg.contains("step 2") && msg.contains("`app.quit`") && msg.contains("WindowOnly"),
        "the export does not refuse the window step by name, as replay does: {msg}"
    );
}
