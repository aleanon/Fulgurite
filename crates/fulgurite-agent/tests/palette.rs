//! M25/T25.3: `app.setPalette` reaches a host that has a palette, and a
//! host that has none says so.

use fulgurite_widgets::ops::Label;
use fulgurite::style::Palette;
use fulgurite::{pass, Constraints, Event, InputQueue, NodeState, StaticTree, Widget};
use fulgurite_agent::{Agent, AgentHost, TreeRef};
use serde_json::{json, Value};

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct Ui {
    #[widget_id("head")]
    head: Label,
}

#[derive(Default)]
struct App {
    ui: Ui,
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

const VIEW: Constraints = Constraints { min_w: 0.0, max_w: 200.0, min_h: 0.0, max_h: 100.0 };

/// A host, with or without a palette of its own.
struct Host {
    app: App,
    states: [NodeState; Ui::NODE_COUNT],
    styles: Vec<fulgurite::Style>,
    queue: InputQueue<64>,
    frame: u64,
    /// `None` for a host with no palette to set.
    palette: Option<Palette>,
}

impl Host {
    fn new(palette: Option<Palette>) -> Self {
        let app = App::default();
        let styles = pass::default_styles(&app.ui);
        Host {
            app,
            states: [NodeState::default(); Ui::NODE_COUNT],
            styles,
            queue: InputQueue::new(),
            frame: 0,
            palette,
        }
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
        while self.queue.pop().is_some() {}
        pass::layout(&mut self.app.ui, &self.styles, &mut self.states, VIEW);
        self.frame += 1;
        // A double that drops its queue handles nothing, and says so.
        (self.frame, false)
    }
    fn set_palette(&mut self, palette: Palette) -> bool {
        match self.palette.as_mut() {
            Some(p) => {
                *p = palette;
                true
            }
            None => false,
        }
    }
}

/// The trait's default, which a host that forgets to override gets.
struct Bare(Host);

impl AgentHost for Bare {
    fn input_capacity(&self) -> usize {
        64
    }
    fn tree(&self) -> TreeRef<'_> {
        self.0.tree()
    }
    fn frame_to(&mut self, agent: &mut fulgurite_agent::Agent) -> bool {
        self.0.frame_to(agent)
    }
    fn enqueue(&mut self, ev: Event) {
        self.0.enqueue(ev)
    }
    fn pump(&mut self) -> (u64, bool) {
        self.0.pump()
    }
}

fn call(host: &mut dyn AgentHost, method: &str, params: Value) -> Value {
    Agent::new().dispatch_input(
        host,
        &json!({ "jsonrpc": "2.0", "id": 1, "method": method, "params": params }),
    )
}

#[test]
fn set_palette_by_name_reaches_the_host() {
    let mut h = Host::new(Some(Palette::LIGHT));
    let r = call(&mut h, "app.setPalette", json!({ "name": "dark" }));
    println!("{r}");
    assert_eq!(r["result"]["applied"], true, "unexpected reply: {r}");
    assert_eq!(h.palette, Some(Palette::DARK), "the host did not receive the dark palette");
    assert!(r["result"]["frame"].as_u64().unwrap_or(0) > 0, "the method did not pump a frame");
}

#[test]
fn a_host_without_a_palette_reports_not_applied() {
    let mut bare = Bare(Host::new(None));
    let r = call(&mut bare, "app.setPalette", json!({ "name": "dark" }));
    println!("{r}");
    assert_eq!(
        r["result"]["applied"], false,
        "the default claimed a palette it has no way to apply: {r}"
    );
}

#[test]
fn an_unknown_palette_is_refused_not_ignored() {
    let mut h = Host::new(Some(Palette::LIGHT));
    let r = call(&mut h, "app.setPalette", json!({ "name": "sepia" }));
    println!("{r}");
    assert_eq!(r["error"]["code"], -32602, "expected invalid params: {r}");
    assert_eq!(h.palette, Some(Palette::LIGHT), "a refused palette still changed the host");
}

/// A host that publishes palettes of its own — M62/T62.3, as the shell's
/// session does for a program's `Program::palettes`.
const BRAND: Palette = Palette::DARK.with(fulgurite::style::Role::Accent, fulgurite::display::Color(1, 2, 3, 255));
const OWN: &[(&str, Palette)] = &[("light", Palette::LIGHT), ("brand", BRAND)];

struct Themed(Host);

impl AgentHost for Themed {
    fn input_capacity(&self) -> usize {
        64
    }
    fn tree(&self) -> TreeRef<'_> {
        self.0.tree()
    }
    fn frame_to(&mut self, agent: &mut fulgurite_agent::Agent) -> bool {
        self.0.frame_to(agent)
    }
    fn enqueue(&mut self, ev: Event) {
        self.0.enqueue(ev)
    }
    fn pump(&mut self) -> (u64, bool) {
        self.0.pump()
    }
    fn set_palette(&mut self, p: Palette) -> bool {
        self.0.set_palette(p)
    }
    fn palettes(&self) -> &[(&'static str, Palette)] {
        OWN
    }
}

/// A forwarder over another host: `fwd` says whether it forwards
/// `palettes` — the method a wrapper must not leave to its default.
struct Forward<'a> {
    inner: &'a mut dyn AgentHost,
    fwd: bool,
}

impl AgentHost for Forward<'_> {
    fn input_capacity(&self) -> usize {
        self.inner.input_capacity()
    }
    fn tree(&self) -> TreeRef<'_> {
        self.inner.tree()
    }
    fn frame_to(&mut self, agent: &mut fulgurite_agent::Agent) -> bool {
        self.inner.frame_to(agent)
    }
    fn enqueue(&mut self, ev: Event) {
        self.inner.enqueue(ev)
    }
    fn pump(&mut self) -> (u64, bool) {
        self.inner.pump()
    }
    fn set_palette(&mut self, p: Palette) -> bool {
        self.inner.set_palette(p)
    }
    fn palettes(&self) -> &[(&'static str, Palette)] {
        if self.fwd {
            self.inner.palettes()
        } else {
            Palette::NAMED
        }
    }
}

/// **The names are the host's** (M62/T62.3): a host's own palette is
/// selected by its own name, the core's `high-contrast` by default, and a
/// forwarder that does not forward the list loses the host's names.
#[test]
fn set_palette_selects_from_the_palettes_the_host_publishes() {
    let mut h = Themed(Host::new(Some(Palette::LIGHT)));
    let r = call(&mut h, "app.setPalette", json!({ "name": "brand" }));
    println!("brand: {r}");
    assert_eq!(r["result"]["applied"], true, "{r}");
    assert_eq!(h.0.palette, Some(BRAND), "the host's own palette was not the one set");
    let r = call(&mut h, "app.setPalette", json!({ "name": "dark" }));
    assert_eq!(r["error"]["data"]["known"], json!(["light", "brand"]), "the refusal does not list the host's names: {r}");

    // The default list is the core's three.
    let mut d = Host::new(Some(Palette::LIGHT));
    let r = call(&mut d, "app.setPalette", json!({ "name": "high-contrast" }));
    assert_eq!(r["result"]["applied"], true, "{r}");
    assert_eq!(d.palette, Some(Palette::HIGH_CONTRAST));

    // Through a forwarder: forwarded, the host's name works; not
    // forwarded, it is unknown.
    let mut inner = Themed(Host::new(Some(Palette::LIGHT)));
    let r = call(&mut Forward { inner: &mut inner, fwd: true }, "app.setPalette", json!({ "name": "brand" }));
    assert_eq!(r["result"]["applied"], true, "a forwarding host lost the inner host's names: {r}");
    let r = call(&mut Forward { inner: &mut inner, fwd: false }, "app.setPalette", json!({ "name": "brand" }));
    println!("unforwarded: {r}");
    assert_eq!(r["error"]["code"], -32602, "a host that does not forward `palettes` still found `brand`: {r}");
}
