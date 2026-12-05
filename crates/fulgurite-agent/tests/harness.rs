//! M12/T12.4 through the harness: **a failing expectation carries the
//! answer, and writes the trace** (M91/R-l-15).
//!
//! `tests/trace.rs` builds a `Trace` by hand and reads it back from
//! memory, which is all the module had: nothing called it at a failure.
//! Here the failure is a real one, raised by `TestApp`, on the case
//! T12.4 was written for: "I clicked `#save` and nothing happened".

use fulgurite::event::{Event, EventCtx, InputQueue};
use fulgurite::{pass, Constraints, NodeState, StaticTree, Style, Widget};
use fulgurite_agent::harness::TestApp;
use fulgurite_agent::{AgentHost, TreeRef};
use fulgurite_widgets::ops::{Button, Fixed, Label};

/// `#save`, and a box with no handler laid over it.
#[derive(StaticTree, Default)]
#[widget(stack)]
struct Layered {
    #[widget_id("save")]
    save: Button<App>,
    #[widget_id("cover")]
    cover: Fixed,
}

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct Ui {
    #[widget_id("head")]
    head: Label,
    panel: Layered,
}

#[derive(Default)]
struct App {
    ui: Ui,
    saves: u32,
}

impl fulgurite::event::App for App {
    type State = Self;
    fn state_mut(&mut self) -> &mut Self::State {
        self
    }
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
}

const VIEW: Constraints = Constraints { min_w: 0.0, max_w: 200.0, min_h: 0.0, max_h: 200.0 };

struct Host {
    app: App,
    states: [NodeState; Ui::NODE_COUNT],
    styles: Vec<Style>,
    input: fulgurite::event::InputState,
    queue: InputQueue<64>,
    frame: u64,
}

impl Host {
    /// `covered`: whether the box over `#save` has any size.
    fn new(covered: bool) -> Self {
        let mut app = App::default();
        app.ui.head.set("title");
        app.ui.panel.save.label = "save";
        app.ui.panel.save.on_click = Some(|a: &mut App, _: &EventCtx| a.saves += 1);
        app.ui.panel.cover = if covered { Fixed { w: 200.0, h: 120.0 } } else { Fixed { w: 0.0, h: 0.0 } };
        let styles = pass::default_styles(&app.ui);
        let mut h = Host {
            app,
            states: [NodeState::default(); Ui::NODE_COUNT],
            styles,
            input: Default::default(),
            queue: InputQueue::new(),
            frame: 0,
        };
        pass::layout(&mut h.app.ui, &h.styles, &mut h.states, VIEW);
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
    fn enqueue(&mut self, ev: Event) {
        self.queue.push(ev);
    }
    fn pump(&mut self) -> (u64, bool) {
        let mut handled = false;
        while let Some(ev) = self.queue.pop() {
            handled |= pass::dispatch(&mut self.app, &self.styles, &mut self.states, &mut self.input, &ev);
        }
        pass::layout(&mut self.app.ui, &self.styles, &mut self.states, VIEW);
        self.frame += 1;
        (self.frame, handled)
    }
}

/// **The failure says why the click did not land.** The harness answered
/// "the input reached no handler" and nothing else, so the reader had to
/// re-run and ask `ui.explain` by hand, which is the outcome
/// `trace.rs`'s module doc says it removes.
#[test]
fn a_click_that_does_not_land_says_what_is_in_the_way() {
    // The accepting direction first: uncovered, the same click lands.
    let mut h = Host::new(false);
    let r = TestApp::new(&mut h).click("#save");
    println!("uncovered: {:?}, saves {}", r.as_ref().map_err(|e| e.to_string()), h.app.saves);
    assert!(r.is_ok() && h.app.saves == 1, "setup: an uncovered #save must take the click");

    let mut h = Host::new(true);
    let e = TestApp::new(&mut h).click("#save").expect_err("setup: a covered #save must not take the click");
    println!("covered: {e}");
    assert_eq!(h.app.saves, 0, "setup: the handler ran");
    assert!(e.why.contains("handled"), "setup: the failure is the unhandled click: {}", e.why);
    assert!(e.why.contains("does NOT reach"), "the failure does not carry ui.explain's answer: {}", e.why);
    assert!(e.why.contains("#cover"), "the failure does not name what is in the way: {}", e.why);
}

/// **T12.4's gate, on a real failure**: a deliberately failing step
/// writes a trace holding the failing selector's `ui.explain` answer, and
/// the reason is legible from the file alone. Until M91/R-l-15 the gate
/// was shown on a `Trace` assembled by the test itself.
#[test]
fn a_failing_step_writes_its_trace_and_a_passing_run_writes_none() {
    let dir = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("harness-traces");
    let _ = std::fs::remove_dir_all(&dir);
    let file = dir.join("covered_save__a_b.trace.jsonl");

    let mut h = Host::new(true);
    let mut app = TestApp::new(&mut h).trace_to(&dir, "covered save: a/b");
    // A passing step writes nothing.
    app.expect_text("#head", "title").expect("setup: the head reads `title`");
    println!("after a passing step: trace exists = {}", file.exists());
    assert!(!file.exists(), "a passing step wrote a trace");

    let e = app.click("#save").expect_err("setup: a covered #save must not take the click");
    println!("failure: {e}");
    assert_eq!(e.trace.as_deref(), Some(file.as_path()), "the failure does not name its trace");
    let text = std::fs::read_to_string(&file).expect("the failing step wrote no trace file");
    let lines: Vec<serde_json::Value> = text.lines().map(|l| serde_json::from_str(l).expect("a JSON line")).collect();
    let methods: Vec<&str> = lines.iter().filter_map(|l| l["method"].as_str()).collect();
    println!("trace: {} B, {} lines, methods {methods:?}", text.len(), lines.len());
    assert!(lines.len() > 1, "the failing step wrote a trace of {} lines: no header and entries", lines.len());
    assert_eq!(lines[0]["test"], "covered save: a/b");
    assert!(lines[0]["failure"].as_str().unwrap().contains("click #save"), "the header does not say what failed: {}", lines[0]);
    // Legible from the file alone: the explain answer, with its reason.
    let explain = lines.iter().find(|l| l["method"] == "ui.explain").expect("no ui.explain line in the trace");
    assert_eq!(explain["result"]["reachable"], false, "{explain}");
    let reasons = explain["result"]["reasons"].to_string();
    assert!(reasons.contains("#cover"), "the trace does not name what is in the way: {reasons}");
    for m in ["ui.getAppliedStyles", "ui.lint", "ui.lastChange", "ui.lastDamage", "app.diagnostics", "ui.getTree", "ui.screenshot"] {
        assert!(methods.contains(&m), "the trace has no {m} line: {methods:?}");
    }
    // This host does not render, and the trace says so instead of
    // leaving the picture out.
    let shot = lines.iter().find(|l| l["method"] == "ui.screenshot").unwrap();
    assert!(shot.get("error").is_some() && shot.get("result").is_none(), "{shot}");

    // A second failure is appended, not written over the first.
    let e2 = app.expect_text("#head", "nope").expect_err("setup: the head does not read `nope`");
    let text2 = std::fs::read_to_string(&file).unwrap();
    let headers = text2.lines().filter(|l| l.contains("\"failure\"")).count();
    println!("after a second failure ({}): {} B, {headers} headers", e2.what, text2.len());
    assert_eq!(headers, 2, "the second failure was not appended");
    assert!(text2.starts_with(&text), "the first failure's lines were rewritten");
    drop(app);

    // A later run of the same test that passes leaves no file behind.
    let mut h = Host::new(false);
    let mut app = TestApp::new(&mut h).trace_to(&dir, "covered save: a/b");
    app.click("#save").expect("setup: uncovered, the click lands");
    println!("after a passing run: trace exists = {}", file.exists());
    assert!(!file.exists(), "a passing run left the earlier run's trace in place");
    let _ = std::fs::remove_dir_all(&dir);
}

/// **R-k-agent-reload-macros-4** (M97/T97.23): a key nothing took is a
/// failed step, as a click nothing took is. `press` sent `input.key` and
/// returned Ok whatever the reply's `handled` said, so a test pressing
/// Enter with nothing focused passed as though the key had acted.
#[test]
fn a_key_nothing_takes_fails_the_press_and_passes_its_unhandled_twin() {
    use fulgurite_agent::harness::Input;
    // Nothing is focused, so Enter reaches no handler.
    let mut h = Host::new(false);
    let mut app = TestApp::new(&mut h);
    let r = app.press("Enter");
    println!("press Enter, nothing focused: {:?}", r.as_ref().map_err(|e| e.to_string()));
    let e = r.expect_err("a key nothing took answered Ok");
    assert!(e.why.contains("`handled` was false"), "the failure does not say the key reached nothing: {}", e.why);
    // Its twin is the step for a key whose right outcome is nothing.
    app.expect_unhandled(Input::Press("Enter")).expect("expect_unhandled refused a key nothing took");

    // The accepting direction: Tab focuses `#save`, Enter then activates
    // it, and the twin refuses a key that was taken.
    app.press("Tab").expect("setup: Tab moves focus to #save");
    let e = app.expect_unhandled(Input::Press("Enter")).expect_err("expect_unhandled passed a key that was taken");
    println!("expect_unhandled Enter on a focused #save: {e}; saves {}", h.app.saves);
    assert!(e.why.contains("was handled"), "{}", e.why);
    assert_eq!(h.app.saves, 1, "setup: the focused #save did not take Enter");
    let mut app = TestApp::new(&mut h);
    app.press("Enter").expect("a key that was taken failed the press");
    assert_eq!(h.app.saves, 2);
}

/// The click's twin: a click on a node with no handler passes
/// `expect_unhandled`, and one on `#save` does not.
#[test]
fn a_click_nothing_takes_passes_its_unhandled_twin_and_one_that_lands_does_not() {
    use fulgurite_agent::harness::Input;
    let mut h = Host::new(false);
    let mut app = TestApp::new(&mut h);
    app.expect_unhandled(Input::Click("#head")).expect("a click on a label with no handler was handled");
    let e = app.expect_unhandled(Input::Click("#save")).expect_err("expect_unhandled passed a click #save took");
    println!("expect_unhandled click #save: {e}");
    assert!(e.why.contains("was handled"), "{}", e.why);
    assert_eq!(h.app.saves, 1, "setup: the click did not land on #save");
    // The refusing form on the same two.
    let mut app = TestApp::new(&mut h);
    assert!(app.click("#head").is_err(), "a click nothing took answered Ok");
}

/// `fill` has no unhandled twin: its own read-back refuses a control that
/// did not take the text, which is the only answer it can give.
#[test]
fn a_fill_nothing_takes_fails() {
    let mut h = Host::new(false);
    let e = TestApp::new(&mut h).fill("#head", "x").expect_err("a fill into a label answered Ok");
    println!("fill #head: {e}");
}

/// **Every input method is in this file** (T97.23's sibling sweep): the
/// harness's `pub fn`s that send an `input.*` request are read from its
/// source, and each must be one the tests above drive. A new one with no
/// test, and so no answer to "did that input land", fails here by name.
#[test]
fn every_testapp_input_method_has_a_landing_test() {
    const TESTED: [&str; 4] = ["click", "fill", "press", "expect_unhandled"];
    let src = include_str!("../src/harness.rs");
    let mut found = Vec::new();
    let mut current: Option<String> = None;
    for line in src.lines() {
        let t = line.trim_start();
        if let Some(rest) = t.strip_prefix("pub fn ") {
            current = rest.split(['(', '<']).next().map(str::to_owned);
        }
        if line.contains("\"input.") {
            if let Some(name) = &current {
                if !found.contains(name) {
                    found.push(name.clone());
                }
            }
        }
    }
    println!("input methods in harness.rs: {found:?}; tested here: {TESTED:?}");
    assert!(found.len() >= 3, "the scan found {found:?}: it is blind");
    for name in &found {
        assert!(TESTED.contains(&name.as_str()), "`TestApp::{name}` sends input and has no landing test");
    }
}
