//! Plan E4 / parity P4: agent input synthesis. Everything the agent does
//! goes through the host's one queue, so a session replays as a test.

use fulgurite_widgets::ops::{Button, Label};
use fulgurite::{pass, Constraints, Event, EventCtx, InputQueue, NodeState, StaticTree, Widget};
use fulgurite_agent::{Agent, AgentHost, TreeRef};
use serde_json::{json, Value};

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct Ui {
    #[widget_id("head")]
    head: Label,
    #[widget_id("save")]
    save: Button<App>,
}

#[derive(Default)]
struct App {
    ui: Ui,
    clicks: u32,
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
}

fn on_save(app: &mut App, _: &EventCtx) {
    app.clicks += 1;
}

const VIEW: Constraints = Constraints { min_w: 0.0, max_w: 200.0, min_h: 0.0, max_h: 200.0 };

/// A minimal host: the queue, the layout array, the focus slot, and a
/// frame counter. Exactly the surface the agent's `Host` trait asks for
/// — and the only implementation of it in the workspace, which is why
/// `input.*` has no coverage outside this file (F6.5).
struct Host {
    app: App,
    states: [NodeState; Ui::NODE_COUNT],
    styles: Vec<fulgurite::Style>,
    input: fulgurite::event::InputState,
    queue: InputQueue<64>,
    frame: u64,
    /// Every event the host ever saw — the recording seed.
    trace: Vec<Event>,
}

impl Host {
    fn new() -> Self {
        let mut app = App::default();
        app.ui.head.set("head");
        app.ui.save.label = "save";
        app.ui.save.on_click = Some(on_save);
        let styles = pass::default_styles(&app.ui);
        let mut h = Host {
            app,
            states: [NodeState::default(); Ui::NODE_COUNT],
            styles,
            input: Default::default(),
            queue: InputQueue::new(),
            frame: 0,
            trace: Vec::new(),
        };
        h.layout();
        h
    }

    fn layout(&mut self) {
        pass::layout(&mut self.app.ui, &self.styles, &mut self.states, VIEW);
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
        self.trace.push(ev);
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
        self.layout();
        self.frame += 1;
        (self.frame, handled)
    }
}

fn call(h: &mut Host, agent: &Agent, method: &str, params: Value) -> Value {
    let req = json!({ "jsonrpc": "2.0", "id": 1, "method": method, "params": params });
    agent.dispatch_input(h, &req)
}

#[test]
fn click_by_author_id_reaches_the_handler() {
    let mut h = Host::new();
    let agent = Agent::new();
    let r = call(&mut h, &agent, "input.click", json!({ "selector": "#save" }));
    assert!(r.get("error").is_none(), "{r}");
    assert_eq!(h.app.clicks, 1, "the handler ran");
    assert_eq!(r["result"]["frame"], 1, "one frame was pumped");
}

#[test]
fn click_by_coordinates_also_works() {
    let mut h = Host::new();
    let agent = Agent::new();
    let st = h.states[2];
    let (x, y) = (st.pos.x + 1.0, st.pos.y + 1.0);
    call(&mut h, &agent, "input.click", json!({ "x": x, "y": y }));
    assert_eq!(h.app.clicks, 1);
}

/// `invokeAction`'s default is the activation a click is — M54/T54.4:
/// the handler runs once, through `Event::Action`, not a synthesised
/// pointer (it was literally `input.click` until then, R15-F2).
#[test]
fn invoke_action_default_runs_the_handler_once_as_a_click_does() {
    let mut h = Host::new();
    let agent = Agent::new();
    let r = call(&mut h, &agent, "input.invokeAction", json!({ "selector": "#save" }));
    println!("default on #save: handler ran {} time(s), trace {:?}, reply {r}", h.app.clicks, h.trace);
    assert_eq!(h.app.clicks, 1, "the handler ran {} times", h.app.clicks);
    assert_eq!(r["result"]["handled"], true);
    assert!(
        matches!(h.trace.as_slice(), [Event::Action { action: fulgurite::Action::Default, .. }]),
        "the agent queued {:?}, not one action",
        h.trace
    );
}

#[test]
fn synthesized_input_goes_through_the_queue_so_it_replays() {
    let mut h = Host::new();
    let agent = Agent::new();
    call(&mut h, &agent, "input.click", json!({ "selector": "#save" }));
    assert_eq!(
        h.trace,
        vec![
            Event::down(h.states[2].pos.x + h.states[2].size.w / 2.0, h.states[2].pos.y + h.states[2].size.h / 2.0),
            Event::up(h.states[2].pos.x + h.states[2].size.w / 2.0, h.states[2].pos.y + h.states[2].size.h / 2.0),
        ],
        "the agent enqueued ordinary pointer events, nothing privileged"
    );

    // Replaying that trace on a fresh host reproduces the outcome.
    let mut replay = Host::new();
    for ev in h.trace.clone() {
        replay.enqueue(ev);
    }
    replay.pump();
    assert_eq!(replay.app.clicks, h.app.clicks);
}

#[test]
fn typing_and_keys_enqueue_per_character() {
    let mut h = Host::new();
    let agent = Agent::new();
    let r = call(&mut h, &agent, "input.type", json!({ "text": "hi!" }));
    assert_eq!(r["result"]["chars"], 3);
    assert_eq!(h.trace.len(), 3);

    let r = call(&mut h, &agent, "input.key", json!({ "key": "Enter" }));
    assert!(r.get("error").is_none(), "{r}");
    assert!(matches!(h.trace.last(), Some(Event::Key { .. })));
}

/// R-h-close-30's sibling (M94/T94.22): a character key's name is
/// lower-cased on every script, as the window's `key_of` does, so `"С"`
/// is the key `"с"` and not a second one.
#[test]
fn a_character_key_is_lower_cased_on_every_script() {
    use fulgurite::Key;
    for (name, want) in [("C", 'c'), ("\u{421}", '\u{441}'), ("\u{3a3}", '\u{3c3}'), ("\u{130}", '\u{130}')] {
        let mut h = Host::new();
        let agent = Agent::new();
        let r = call(&mut h, &agent, "input.key", json!({ "key": name, "down": true }));
        assert!(r.get("error").is_none(), "{name}: {r}");
        let got = h.trace.iter().rev().find_map(|e| match e {
            Event::Key { key, .. } => Some(*key),
            _ => None,
        });
        assert_eq!(got, Some(Key::Char(want)), "input.key {name}");
    }
}

#[test]
fn bad_input_params_teach() {
    let mut h = Host::new();
    let agent = Agent::new();
    let r = call(&mut h, &agent, "input.key", json!({ "key": "Meta" }));
    assert_eq!(r["error"]["code"], -32602);
    assert!(r["error"]["data"]["known"].to_string().contains("Enter"));

    let r = call(&mut h, &agent, "input.click", json!({ "selector": "#nope" }));
    assert_eq!(r["error"]["code"], -32001);
    assert!(r["error"]["data"]["available_ids"].to_string().contains("save"));
}

#[test]
fn read_methods_still_work_through_the_input_entry_point() {
    let mut h = Host::new();
    let agent = Agent::new();
    let r = call(&mut h, &agent, "app.diagnostics", json!({}));
    assert_eq!(r["result"]["nodes"], Ui::NODE_COUNT);
}

// ---- M9: the agent types into a real field ---------------------------

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct Form {
    #[widget_id("name")]
    name: fulgurite_widgets::input::TextInput,
    #[widget_id("submit")]
    submit: Button<FormApp>,
    /// M91 (R-agent-3): a multi-line field, last so the indices above
    /// stay where the tests that name them expect.
    #[widget_id("area")]
    area: fulgurite_widgets::TextArea,
}

#[derive(Default)]
struct FormApp {
    ui: Form,
    submits: u32,
}

impl fulgurite::event::App for FormApp {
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
    type Tree = Form;
    fn tree(&self) -> &Form {
        &self.ui
    }
    fn tree_mut(&mut self) -> &mut Form {
        &mut self.ui
    }
}

/// The same minimal host, over the form.
struct FormHost {
    app: FormApp,
    styles: Vec<fulgurite::Style>,
    states: [NodeState; Form::NODE_COUNT],
    queue: InputQueue<64>,
    input: fulgurite::event::InputState,
    /// Events the agent queued, ever (M100/T100.9): a refusal that comes
    /// first leaves it unchanged.
    enqueued: u32,
}

impl FormHost {
    fn new() -> Self {
        let mut app = FormApp::default();
        app.ui.submit.label = "go";
        app.ui.submit.on_click = Some(|a: &mut FormApp, _: &EventCtx| a.submits += 1);
        let styles = pass::default_styles(&app.ui);
        let mut h = FormHost {
            app,
            styles,
            states: [NodeState::default(); Form::NODE_COUNT],
            queue: InputQueue::new(),
            input: Default::default(),
            enqueued: 0,
        };
        h.layout();
        h
    }
    /// With clusters (M91, R-agent-3): a text area places a click's
    /// caret from them, and the block stand-in reports none, so under it
    /// every click in an area put the caret at the end and a fill that
    /// pressed End from a middle line could not be seen to go wrong.
    fn layout(&mut self) {
        let mut m = Clustered;
        let mut cx = fulgurite::LayoutCx::new(&mut m);
        pass::layout_with(&mut self.app.ui, &mut cx, &self.styles, &mut self.states, VIEW);
    }
}

/// `BlockMetrics`' advance and wrap, with a cluster per byte, as
/// `audit_is_inert.rs`'s `Blocks` is.
struct Clustered;

impl fulgurite::TextMeasure for Clustered {
    fn measure(&mut self, text: &str, size: f32, max_w: f32) -> fulgurite::Size {
        fulgurite::BlockMetrics.measure(text, size, max_w)
    }

    fn shape(
        &mut self,
        text: &str,
        size: f32,
        weight: f32,
        max_w: f32,
        sink: &mut dyn fulgurite::cx::GlyphSink,
    ) -> fulgurite::Size {
        let adv = size * 0.5;
        let per_line = if max_w.is_finite() && max_w > 0.0 { (max_w / adv).floor().max(1.0) as usize } else { usize::MAX };
        // Lines break at `\n` and wrap at `per_line` columns.
        let (mut line, mut col) = (0 as fulgurite::LineIx, 0usize);
        for (b, ch) in text.char_indices().chain(core::iter::once((text.len(), ' '))) {
            if col >= per_line {
                line += 1;
                col = 0;
            }
            sink.cluster(fulgurite::cx::Cluster { byte: b as u32, x: col as f32 * adv, line, rtl: false });
            if ch == '\n' && b < text.len() {
                line += 1;
                col = 0;
            } else {
                col += 1;
            }
        }
        self.measure_weighted(text, size, weight, max_w)
    }
}

impl AgentHost for FormHost {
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
        self.enqueued += 1;
        self.queue.push(ev);
    }
    fn dropped_inputs(&self) -> Option<u32> {
        Some(self.queue.dropped())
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
            self.layout();
        }
        (1, handled)
    }
}

fn fcall(h: &mut FormHost, agent: &Agent, method: &str, params: Value) -> Value {
    agent.dispatch_input(h, &json!({ "jsonrpc": "2.0", "id": 1, "method": method, "params": params }))
}

#[test]
fn an_agent_can_focus_a_field_and_type_into_it() {
    // The whole M9 chain in one test: `input.click` focuses (C1's
    // pointer-down focus move), `input.type` routes to the focused node
    // (C1), the field consumes it through `Node::on_event` (C3), and the
    // application reads it directly (B8). Before M9 every one of those
    // characters was enqueued, drained and dropped.
    let mut h = FormHost::new();
    let agent = Agent::new();

    let r = fcall(&mut h, &agent, "input.click", json!({ "selector": "#name" }));
    assert!(r.get("error").is_none(), "{r}");
    assert_eq!(h.input.focus, Some(1), "the field took focus");

    fcall(&mut h, &agent, "input.type", json!({ "text": "Ada" }));
    assert_eq!(h.app.ui.name.as_str(), "Ada");

    fcall(&mut h, &agent, "input.key", json!({ "key": "Backspace" }));
    assert_eq!(h.app.ui.name.as_str(), "Ad");

    fcall(&mut h, &agent, "input.key", json!({ "key": "Home" }));
    fcall(&mut h, &agent, "input.type", json!({ "text": "!" }));
    assert_eq!(h.app.ui.name.as_str(), "!Ad", "Home moved the caret to the start");
}

#[test]
fn typing_into_a_field_does_not_activate_the_form() {
    // The two-pass split: the field claims the keystrokes, and the
    // application's *click* handler is untouched. Before the split,
    // routing every event to `Handlers` would have made each character
    // press the submit button.
    let mut h = FormHost::new();
    let agent = Agent::new();
    fcall(&mut h, &agent, "input.click", json!({ "selector": "#name" }));
    fcall(&mut h, &agent, "input.type", json!({ "text": "abc" }));
    assert_eq!(h.app.submits, 0, "typing is not submitting");

    // Enter is not the field's, so it reaches the ancestor chain — and
    // there is no handler on the column, so nothing fires. Clicking the
    // button still does.
    fcall(&mut h, &agent, "input.key", json!({ "key": "Enter" }));
    assert_eq!(h.app.submits, 0);
    fcall(&mut h, &agent, "input.click", json!({ "selector": "#submit" }));
    assert_eq!(h.app.submits, 1);

    // And Enter on the *focused button* activates it (C1).
    fcall(&mut h, &agent, "input.key", json!({ "key": "Enter" }));
    assert_eq!(h.app.submits, 2, "keyboard activation");
}

#[test]
fn tab_moves_focus_between_the_field_and_the_button() {
    let mut h = FormHost::new();
    let agent = Agent::new();
    fcall(&mut h, &agent, "input.key", json!({ "key": "Tab" }));
    let first = h.input.focus.expect("Tab focused something");
    fcall(&mut h, &agent, "input.key", json!({ "key": "Tab" }));
    let second = h.input.focus.expect("and moved on");
    assert_ne!(first, second, "Tab visits both focusables");
    // The form's third focusable, the text area (M91, R-agent-3).
    fcall(&mut h, &agent, "input.key", json!({ "key": "Tab" }));
    let third = h.input.focus.expect("and on again");
    assert!(third != first && third != second, "Tab visits all three focusables");
    fcall(&mut h, &agent, "input.key", json!({ "key": "Tab" }));
    assert_eq!(h.input.focus, Some(first), "and wraps");
}


// ---- input.fill and input.scrollIntoView ----------------------------

#[test]
fn fill_replaces_a_field_in_one_call() {
    // What `app.setValue` would have done, through the queue instead:
    // real events, so the session still replays as a test. Measured
    // before it existed: 23 RPCs to replace a 20-character value, and
    // the agent had to read the old value first to know how many
    // backspaces to send.
    let mut h = FormHost::new();
    let agent = Agent::new();
    fcall(&mut h, &agent, "input.click", json!({ "selector": "#name" }));
    fcall(&mut h, &agent, "input.type", json!({ "text": "ada@lovelace.example" }));
    assert_eq!(h.app.ui.name.as_str(), "ada@lovelace.example");

    let r = fcall(&mut h, &agent, "input.fill",
        json!({ "selector": "#name", "text": "grace@hopper.example" }));
    assert!(r.get("error").is_none(), "{r}");
    assert_eq!(h.app.ui.name.as_str(), "grace@hopper.example");
    assert_eq!(r["result"]["cleared"], 20, "it reported what it removed");
    assert_eq!(r["result"]["chars"], 20);
}

#[test]
fn fill_into_an_empty_field_types_without_clearing() {
    let mut h = FormHost::new();
    let agent = Agent::new();
    let r = fcall(&mut h, &agent, "input.fill", json!({ "selector": "#name", "text": "hi" }));
    assert_eq!(r["result"]["cleared"], 0);
    assert_eq!(h.app.ui.name.as_str(), "hi");
}

#[test]
fn fill_clears_a_field_when_given_nothing() {
    let mut h = FormHost::new();
    let agent = Agent::new();
    fcall(&mut h, &agent, "input.fill", json!({ "selector": "#name", "text": "abc" }));
    fcall(&mut h, &agent, "input.fill", json!({ "selector": "#name", "text": "" }));
    assert_eq!(h.app.ui.name.as_str(), "", "an empty fill is a clear");
}

#[test]
fn fill_handles_multi_byte_characters_one_backspace_each() {
    // `cleared` counts *characters*, and `TextInput::backspace` removes
    // one whole character — byte arithmetic here would leave half of a
    // multi-byte char behind and panic the next slice.
    let mut h = FormHost::new();
    let agent = Agent::new();
    fcall(&mut h, &agent, "input.fill", json!({ "selector": "#name", "text": "aé漢🎉" }));
    assert_eq!(h.app.ui.name.as_str(), "aé漢🎉");
    let r = fcall(&mut h, &agent, "input.fill", json!({ "selector": "#name", "text": "z" }));
    assert_eq!(r["result"]["cleared"], 4, "four characters, not ten bytes");
    assert_eq!(h.app.ui.name.as_str(), "z");
}

#[test]
fn fill_refuses_rather_than_typing_into_the_wrong_control() {
    // The hazard this guard exists for: a fill whose click misses sends
    // a run of backspaces to whatever *does* hold focus. Destructive and
    // silent, so it is refused with an error that names the way out.
    let mut h = FormHost::new();
    let agent = Agent::new();
    fcall(&mut h, &agent, "input.fill", json!({ "selector": "#name", "text": "keep me" }));

    // Move the field out of reach the way a scroll would.
    h.states[1].size = fulgurite::Size::default();
    let r = fcall(&mut h, &agent, "input.fill", json!({ "selector": "#name", "text": "lost" }));
    let msg = r["error"]["message"].as_str().unwrap_or("");
    assert!(msg.contains("scrollIntoView"), "the error names the way out: {msg}");
    assert_eq!(h.app.ui.name.as_str(), "keep me", "and nothing was typed anywhere");
}

/// A form inside a scroll region, taller than its viewport.
#[derive(StaticTree, Default)]
#[widget(column, spacing = 4.0)]
struct ScrolledBody {
    #[widget_id("top")]
    top: Label,
    #[widget_id("field")]
    field: fulgurite_widgets::input::TextInput,
    #[widget_id("r1")]
    r1: Label,
    #[widget_id("r2")]
    r2: Label,
    #[widget_id("r3")]
    r3: Label,
    #[widget_id("bottom")]
    bottom: Label,
}

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct ScrolledUi {
    #[widget_id("sc")]
    sc: fulgurite_widgets::scroll::ScrollView<ScrolledBody>,
}

#[derive(Default)]
struct ScrolledApp {
    ui: ScrolledUi,
}

impl fulgurite::event::App for ScrolledApp {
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
    type Tree = ScrolledUi;
    fn tree(&self) -> &ScrolledUi {
        &self.ui
    }
    fn tree_mut(&mut self) -> &mut ScrolledUi {
        &mut self.ui
    }
}

struct ScrolledHost {
    app: ScrolledApp,
    styles: Vec<fulgurite::Style>,
    states: [NodeState; ScrolledUi::NODE_COUNT],
    queue: InputQueue<64>,
    input: fulgurite::event::InputState,
    /// The last event the agent enqueued, as it was enqueued.
    last: Option<Event>,
}

const TIGHT: Constraints = Constraints { min_w: 0.0, max_w: 200.0, min_h: 0.0, max_h: 60.0 };

impl ScrolledHost {
    fn new() -> Self {
        let mut app = ScrolledApp::default();
        {
            let b = &mut app.ui.sc.content;
            b.top.set("top");
            b.r1.set("row one");
            b.r2.set("row two");
            b.r3.set("row three");
            b.bottom.set("bottom");
        }
        let styles = pass::default_styles(&app.ui);
        let mut h = ScrolledHost {
            app,
            styles,
            states: [NodeState::default(); ScrolledUi::NODE_COUNT],
            queue: InputQueue::new(),
            input: Default::default(),
            last: None,
        };
        h.layout();
        h
    }
    fn layout(&mut self) {
        pass::layout(&mut self.app.ui, &self.styles, &mut self.states, TIGHT);
    }
}

impl AgentHost for ScrolledHost {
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
        self.last = Some(ev);
        self.queue.push(ev);
    }
    /// The framework's reveal, then a layout: this host lays out only when
    /// it dispatches (M99/T99.5).
    fn reveal(&mut self, node: usize, rect: Option<[f32; 4]>) -> Option<bool> {
        let mut consumed = pass::Consumed::default();
        let moved = pass::reveal(&mut self.app, &self.states, node as u32, rect, self.input.mods, None, &mut consumed);
        self.layout();
        Some(moved)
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
            self.layout();
        }
        (1, handled)
    }
}

/// **`input.scroll` sends both axes** — M92/T92.93 (R-g-trait-11).
///
/// The method took `dy` and the event had nowhere to put anything else,
/// so a drive could not send the sideways pan a person can. `dx` is
/// optional and zero when absent; the reply carries what the event
/// carries; and a distance beyond what one event holds is refused, not
/// clamped, since a drive told "ok" would believe it had sent it.
#[test]
fn input_scroll_sends_a_horizontal_delta() {
    let mut h = ScrolledHost::new();
    let agent = Agent::new();
    let r = scall(&mut h, &agent, "input.scroll", json!({ "selector": "#sc", "dx": 12.5, "dy": 0.0 }));
    println!("input.scroll dx 12.5: reply {}; enqueued {:?}", r["result"], h.last);
    assert!(
        matches!(h.last, Some(Event::Scroll { dx, dy, .. }) if dx.px() == 12.5 && dy == 0.0),
        "the event enqueued for `dx: 12.5` was {:?}",
        h.last
    );
    assert_eq!(r["result"]["dx"], 12.5, "the reply does not say what was sent: {r}");
    // A vertical scroller has no use for a sideways pan: unhandled, unmoved.
    assert_eq!(r["result"]["handled"], false, "{r}");
    assert_eq!(h.app.ui.sc.scroll, 0.0);

    // Absent, it is zero, and the vertical half is as it was.
    let r = scall(&mut h, &agent, "input.scroll", json!({ "selector": "#sc", "dy": -30.0 }));
    assert!(matches!(h.last, Some(Event::Scroll { dx, dy, .. }) if dx.is_zero() && dy == -30.0), "{:?}", h.last);
    assert_eq!((r["result"]["dx"].as_f64(), r["result"]["handled"].as_bool()), (Some(0.0), Some(true)), "{r}");

    // Beyond one event's span: refused by name, and nothing enqueued.
    h.last = None;
    let r = scall(&mut h, &agent, "input.scroll", json!({ "selector": "#sc", "dx": 5000.0 }));
    println!("input.scroll dx 5000: {}", r["error"]);
    assert_eq!(r["error"]["code"], -32602, "a `dx` of 5000 px was accepted: {r}");
    assert!(r["error"]["message"].as_str().is_some_and(|m| m.contains("`dx`")), "{r}");
    assert!(h.last.is_none(), "a refused scroll was enqueued anyway: {:?}", h.last);
}

fn scall(h: &mut ScrolledHost, agent: &Agent, method: &str, params: Value) -> Value {
    agent
        .dispatch_input(h, &json!({ "jsonrpc": "2.0", "id": 1, "method": method, "params": params }))
}

#[test]
fn scroll_into_view_brings_a_control_back_within_reach() {
    // `input.click` resolves a selector to the node's *centre*, and a
    // centre outside the viewport is a point the hit test correctly
    // rejects — so a control that has scrolled away cannot be reached at
    // all. This is the way back.
    let mut h = ScrolledHost::new();
    let agent = Agent::new();

    // Scroll to the bottom with real wheel events.
    for _ in 0..10 {
        scall(&mut h, &agent, "input.scroll", json!({ "selector": "#sc", "dy": -30.0 }));
    }
    assert!(h.app.ui.sc.scroll > 0.0, "it scrolled");

    let before = scall(&mut h, &agent, "ui.explain", json!({ "selector": "#field" }));
    assert_eq!(before["result"]["reachable"], false, "the field is out of view: {before}");

    let r = scall(&mut h, &agent, "input.scrollIntoView", json!({ "selector": "#field" }));
    assert!(r.get("error").is_none(), "{r}");
    assert_eq!(r["result"]["reachable"], true, "and now it is: {r}");
    assert_eq!(r["result"]["moved"], true, "{r}");

    // The point of getting it back: it can be filled.
    let f = scall(&mut h, &agent, "input.fill", json!({ "selector": "#field", "text": "typed" }));
    assert!(f.get("error").is_none(), "{f}");
    assert_eq!(h.app.ui.sc.content.field.as_str(), "typed");
}

#[test]
fn scroll_into_view_on_something_already_visible_does_nothing() {
    let mut h = ScrolledHost::new();
    let agent = Agent::new();
    let r = scall(&mut h, &agent, "input.scrollIntoView", json!({ "selector": "#top" }));
    assert_eq!(r["result"]["moved"], false, "no scroller needed to move: {r}");
    assert_eq!(r["result"]["reachable"], true);
    assert_eq!(h.app.ui.sc.scroll, 0.0, "and nothing moved");
}

/// A host that cannot reveal says so: the method answers an error, never
/// "already in view" (M99/T99.5). `FormHost` keeps the provided `reveal`.
#[test]
fn scroll_into_view_on_a_host_that_cannot_reveal_is_an_error() {
    let mut h = FormHost::new();
    let agent = Agent::new();
    let r = fcall(&mut h, &agent, "input.scrollIntoView", json!({ "selector": "#submit" }));
    println!("{r}");
    assert!(r["error"]["message"].as_str().is_some_and(|m| m.contains("cannot reveal")), "{r}");
}

#[test]
fn fill_reports_a_control_that_did_not_accept_the_text() {
    // Found live: `input.fill` on a `Label` answered `cleared: 1,
    // chars: 3` and changed nothing. The check is the *outcome* — read
    // the value back — rather than "does this look editable": a Label is
    // not, a Button is focusable and is not either, and a field may
    // filter what it accepts. Only the outcome knows.
    let mut h = FormHost::new();
    let agent = Agent::new();
    let r = fcall(&mut h, &agent, "input.fill", json!({ "selector": "#submit", "text": "xyz" }));
    let msg = r["error"]["message"].as_str().unwrap_or("");
    assert!(msg.contains("did not accept"), "a button is not fillable: {r}");
    assert_eq!(r["error"]["data"]["wanted"], "xyz");
}

/// **`TestApp::fill` fills what its selector names** — M91, R-agent-2.
/// It sent `input.type`, which reads only `text` and types into whatever
/// holds focus: an unknown selector answered Ok, and a field nothing had
/// focused stayed empty. No caller exercised it.
#[test]
fn the_harness_fill_fills_the_field_its_selector_names() {
    let mut h = FormHost::new();
    {
        let mut app = fulgurite_agent::harness::TestApp::new(&mut h);
        let miss = app.fill("#nosuch", "x");
        println!("fill #nosuch -> {:?}", miss.as_ref().map_err(|e| e.to_string()));
        assert!(miss.is_err(), "a fill into a selector that names nothing answered Ok");
        let hit = app.fill("#name", "hello");
        assert!(hit.is_ok(), "a fill into #name failed: {:?}", hit.err().map(|e| e.to_string()));
    }
    println!("fill #name \"hello\" into an unfocused field -> {:?}", h.app.ui.name.as_str());
    assert_eq!(h.app.ui.name.as_str(), "hello", "the harness's fill did not reach the field its selector names");
}

/// **A fill replaces a multi-line value** — M91, R-agent-3. It clicked
/// the centre, pressed End — the end of the *line*, not the document —
/// and sent one Backspace per character, so over "one\ntwo\nthree" it
/// deleted the wrong text and then blamed the control. Every fill test
/// above used a single-line `TextInput`, where End is the document's end.
///
/// **And a fill writes one** — M91/T91.87, R-close-9. The seven lines
/// used to be set through the model, because `input.fill` typed a line
/// break as `Event::Text`, which a text area does not take (a window
/// sends Enter): the fill could not write the value this test starts
/// from. It goes through `TestApp::fill` now, with all three line
/// endings, and a single-line fill into the `TextInput` beside it is the
/// accept direction.
#[test]
fn fill_replaces_a_multi_line_value() {
    let mut h = FormHost::new();
    let agent = Agent::new();
    // Seven lines, so the area is as tall as its text and the click at
    // its centre lands on a middle line, not past the last one.
    let old = "one\ntwo\nthree\nfour\nfive\nsix\nseven";
    let typed = "one\ntwo\r\nthree\rfour\nfive\nsix\nseven";
    {
        let mut app = fulgurite_agent::harness::TestApp::new(&mut h);
        let r = app.fill("#area", typed);
        println!("TestApp::fill #area {typed:?} -> {:?}", r.as_ref().map(|_| ()).map_err(|e| e.to_string()));
        assert!(r.is_ok(), "a multi-line fill was refused: {:?}", r.err().map(|e| e.to_string()));
        let r = app.fill("#name", "hello");
        assert!(r.is_ok(), "the accept direction: a single-line fill was refused: {:?}", r.err().map(|e| e.to_string()));
    }
    println!("area {:?} (lines {}), name {:?}", h.app.ui.area.as_str(), h.app.ui.area.as_str().lines().count(), h.app.ui.name.as_str());
    assert_eq!(h.app.ui.area.as_str(), old, "the fill lost the value's line breaks");
    assert_eq!(h.app.ui.name.as_str(), "hello", "a single-line fill changed");
    h.layout();
    let a = h.states[3];
    println!("area box y {}..{} for seven lines", a.pos.y, a.pos.y + a.size.h);
    let r = fcall(&mut h, &agent, "input.fill", json!({ "selector": "#area", "text": "new" }));
    println!("fill {old:?} with \"new\": area {:?}, reply {r}", h.app.ui.area.as_str());
    assert!(r.get("error").is_none(), "the fill reported an error: {r}");
    assert_eq!(h.app.ui.area.as_str(), "new", "the fill did not replace the whole multi-line value");
}

// ---- R3-F2: typing more than the queue holds (M44/T44.5) ------------

/// **`input.type` delivers every character and says how many arrived.**
///
/// The agent posts one event per character into the host's queue, which
/// holds `InputQueue::CAP` (64) and counts the rest as dropped, and then
/// pumps once — so a 100-character string left 64 in the field while the
/// reply said 100 (R3-F2, `docs/results-deep-review.md`).
#[test]
fn typing_more_than_the_queue_holds_delivers_every_character() {
    let mut h = FormHost::new();
    let agent = Agent::new();
    fcall(&mut h, &agent, "input.click", json!({ "selector": "#name" }));
    assert_eq!(h.input.focus, Some(1), "setup: the click did not focus the field");
    let text: String = (0..100).map(|k| (b'a' + (k % 26) as u8) as char).collect();
    let r = fcall(&mut h, &agent, "input.type", json!({ "text": text }));
    assert!(r.get("error").is_none(), "{r}");
    let landed = h.app.ui.name.as_str().chars().count();
    println!(
        "input.type of 100: field holds {landed}, reply says {}, queue CAP {}",
        r["result"]["chars"],
        InputQueue::<64>::CAP
    );
    assert_eq!(landed, 100, "characters were lost in the queue");
    assert_eq!(r["result"]["chars"], 100, "the reply does not say what arrived");
    assert_eq!(h.app.ui.name.as_str(), text, "the characters arrived out of order or altered");
}

/// **`input.fill` over a value as long as the new one.** Forty
/// backspaces and forty characters is eighty events in one pump.
#[test]
fn fill_of_forty_over_forty_replaces_the_value() {
    let mut h = FormHost::new();
    let agent = Agent::new();
    let old: String = "x".repeat(40);
    let new: String = (0..40).map(|k| (b'a' + (k % 26) as u8) as char).collect();
    fcall(&mut h, &agent, "input.fill", json!({ "selector": "#name", "text": old }));
    assert_eq!(h.app.ui.name.as_str(), old, "setup: the first fill (40 events) did not land");
    let r = fcall(&mut h, &agent, "input.fill", json!({ "selector": "#name", "text": new }));
    println!(
        "input.fill 40 over 40: field {:?} ({} chars), reply {}",
        h.app.ui.name.as_str(),
        h.app.ui.name.as_str().chars().count(),
        r
    );
    assert!(r.get("error").is_none(), "{r}");
    assert_eq!(h.app.ui.name.as_str(), new, "the fill did not replace the value");
}

/// **The reply says what arrived, not what was sent** (M44/T44.5). A
/// queue already nearly full when `input.type` starts drops part of it;
/// the reply must count only what reached the field, and name the loss.
#[test]
fn a_reply_counts_what_arrived_when_the_queue_drops_some() {
    let mut h = FormHost::new();
    let agent = Agent::new();
    fcall(&mut h, &agent, "input.click", json!({ "selector": "#name" }));
    assert_eq!(h.input.focus, Some(1), "setup: the click did not focus the field");
    // Sixty harmless events already queued: four slots left.
    for _ in 0..60 {
        h.queue.push(Event::Modifiers(fulgurite::Mods::NONE));
    }
    let r = fcall(&mut h, &agent, "input.type", json!({ "text": "abcdefghij" }));
    let landed = h.app.ui.name.as_str().chars().count();
    println!(
        "input.type of 10 into a queue with 4 free: field holds {landed}, reply chars {} sent {} dropped {}",
        r["result"]["chars"], r["result"]["sent"], r["result"]["dropped"]
    );
    assert_eq!(landed, 4, "setup: the queue did not drop the tail");
    assert_eq!(r["result"]["chars"], 4, "the reply claims characters that never arrived");
    assert_eq!(r["result"]["dropped"], 6, "the reply does not name the loss");
}

/// The key the host saw for one `input.key` call, with the modifiers
/// held when it arrived: the last `Event::Modifiers` before the key-down
/// in the trace.
fn key_as_seen(trace: &[Event]) -> Option<(fulgurite::Key, fulgurite::event::Mods)> {
    let mut mods = fulgurite::event::Mods::NONE;
    for ev in trace {
        match *ev {
            Event::Modifiers(m) => mods = m,
            Event::Key { key, down: true } => return Some((key, mods)),
            _ => {}
        }
    }
    None
}

/// **`"F1"`–`"F12"` and `"Menu"` are key names** — M90/T90.3 (second
/// review G21): Shift+F10 and the Menu key are how a keyboard asks for a
/// context menu, and the agent answered `"F10"` as an unknown key. Each
/// reaches the host as the key it names, with the modifiers it was sent
/// with; `"F0"` and `"F13"` are refused naming the value (both
/// directions), and the refusal lists the names it does know.
#[test]
fn function_keys_and_menu_reach_the_host() {
    use fulgurite::event::Mods;
    use fulgurite::Key;
    let agent = Agent::new();
    let mut cases: Vec<(String, Key, Option<&str>)> = (1..=12).map(|n| (format!("F{n}"), Key::F(n), None)).collect();
    cases.push(("F10".into(), Key::F(10), Some("shift")));
    cases.push(("Menu".into(), Key::Menu, None));
    for (name, want, m) in &cases {
        let mut h = Host::new();
        let mut params = json!({ "key": name });
        if let Some(m) = m {
            params["mods"] = json!([m]);
        }
        let r = call(&mut h, &agent, "input.key", params);
        assert!(r.get("error").is_none(), "{name}: {r}");
        let want_mods = if m.is_some() { Mods::SHIFT } else { Mods::NONE };
        let seen = key_as_seen(&h.trace);
        if m.is_some() || name == "Menu" || name == "F1" || name == "F12" {
            println!("input.key {name:?} mods {m:?} -> the host saw {seen:?} (want {:?})", (want, want_mods));
        }
        assert_eq!(seen, Some((*want, want_mods)), "{name} {m:?} reached the host as {seen:?}");
    }
    for bad in ["F0", "F13"] {
        let mut h = Host::new();
        let r = call(&mut h, &agent, "input.key", json!({ "key": bad }));
        let known = r["error"]["data"]["known"].as_array().map_or(0, |k| k.len());
        println!("input.key {bad:?}: {} (known names {known}, want 28)", r["error"]);
        assert_eq!(r["error"]["code"], -32602, "{bad}: {r}");
        assert!(r["error"]["message"].as_str().unwrap_or("").contains(bad), "{bad}: the refusal does not name it: {r}");
        assert!(h.trace.is_empty(), "{bad}: a refused key still queued {:?}", h.trace);
        assert_eq!(known, 28, "the refusal's key list");
    }
}

/// **A fill breaks a line at every character the predicate names** —
/// M100/T100.8 (`docs/plan-review-fixes-fc924cb5.md`,
/// R-o-agent-reload-macros-1). `fill_events` pressed Enter for `\r` and
/// `\n` only, and `fill_value` normalised only those, so a U+2028 or
/// U+2029 fill typed the separator as text, the area kept it as `\n`
/// (its filter asks `fulgurite::text::ends_line`), and the read-back
/// refused a correct fill with -32602. Every character `ends_line` names
/// is sent here, `\r\n` once: each must leave "one\ntwo" and no error.
#[test]
fn a_fill_breaks_at_every_character_the_line_break_predicate_names() {
    let seps: Vec<String> = (0..=0x10ffffu32)
        .filter_map(char::from_u32)
        .filter(|&c| fulgurite::text::ends_line(c))
        .map(String::from)
        .chain(["\r\n".to_string()])
        .collect();
    assert!(seps.len() >= 8, "setup: the predicate named {} characters, want at least 7 and CRLF", seps.len());
    let mut bad = Vec::new();
    for sep in &seps {
        let mut h = FormHost::new();
        let agent = Agent::new();
        let text = format!("one{sep}two");
        let r = fcall(&mut h, &agent, "input.fill", json!({ "selector": "#area", "text": text }));
        let err = r.get("error").map(|e| e.to_string());
        println!("fill #area with {sep:?}: area {:?} (want \"one\\ntwo\"), error {err:?} (want None)", h.app.ui.area.as_str());
        if h.app.ui.area.as_str() != "one\ntwo" || err.is_some() {
            bad.push(format!("{sep:?}: area {:?}, error {err:?}", h.app.ui.area.as_str()));
        }
    }
    assert!(bad.is_empty(), "a fill did not break the line its text breaks:\n{}", bad.join("\n"));
}

/// **A fill refuses before it acts** — M100/T100.9
/// (R-o-agent-reload-macros-2). A fill of "ab\ncd" into the single-line
/// `#name` used to type "ab", press Enter (the field submitted), type "cd",
/// and only then refuse on the read-back, with the field holding "abcd".
/// The refusal now comes before any event is queued.
#[test]
fn r9_fill_with_a_newline_into_a_single_line_field() {
    let mut h = FormHost::new();
    let agent = Agent::new();
    let before = h.enqueued;
    let r = fcall(&mut h, &agent, "input.fill", json!({ "selector": "#name", "text": "ab\ncd" }));
    let queued = h.enqueued - before;
    let submitted = h.app.ui.name.take_submitted();
    let value = h.app.ui.name.as_str().to_string();
    println!("fill \"ab\\ncd\" into #name: error {:?}, events queued {queued}, submitted {submitted}, value {value:?}", r.get("error").map(|e| &e["code"]));
    assert_eq!(r["error"]["code"], -32602, "a line break into a single-line field is refused: {r}");
    assert!(!submitted, "the refused fill pressed Enter in the field");
    assert_eq!(queued, 0, "the refused fill queued {queued} events before refusing");
    assert_eq!(value, "", "the refused fill typed into the field");
    // And the same fill without the break lands, so the refusal is the
    // break's and not the field's.
    let r = fcall(&mut h, &agent, "input.fill", json!({ "selector": "#name", "text": "abcd" }));
    assert!(r.get("error").is_none(), "setup: a plain fill into #name failed: {r}");
    assert_eq!(h.app.ui.name.as_str(), "abcd", "setup: a plain fill did not land");
}
