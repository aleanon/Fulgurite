//! **The locator answers for what it found** — M95/T95.18
//! (R-i-agent-1 to -3, `docs/results-review-7536906f.md`).
//!
//! Ported from the review's probe
//! (`target/review-probes/r4-agent-reload-macros/clickprobe`): a stack
//! holding `#save` under `#cover`, both buttons with click counters, so a
//! press at `#save`'s centre is taken by `#cover`.
//!
//! - **R-i-agent-1.** A click by selector reported only `handled`, and
//!   `TestApp::click("#save")` answered Ok while `#cover`'s handler ran
//!   and `#save`'s did not. The pointer methods now say which node the
//!   press lands on and whether it is inside the one the selector named,
//!   and `TestApp::click` fails when it is not.

use fulgurite::event::{Event, EventCtx, InputQueue};
use fulgurite::{pass, Constraints, NodeState, StaticTree, Style, Widget};
use fulgurite_agent::harness::TestApp;
use fulgurite_agent::{Agent, AgentHost, TreeRef};
use fulgurite_widgets::ops::{Button, Label};
use serde_json::{json, Value};

#[derive(StaticTree, Default)]
#[widget(stack)]
struct Layered {
    #[widget_id("save")]
    save: Button<App>,
    #[widget_id("cover")]
    cover: Button<App>,
}

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct Ui {
    #[widget_id("head")]
    head: Label,
    panel: Layered,
    #[widget_id("free")]
    free: Button<App>,
}

#[derive(Default)]
struct App {
    ui: Ui,
    saves: u32,
    covers: u32,
    frees: u32,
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

const VIEW: Constraints = Constraints { min_w: 0.0, max_w: 300.0, min_h: 0.0, max_h: 300.0 };

struct Host {
    app: App,
    states: [NodeState; Ui::NODE_COUNT],
    styles: Vec<Style>,
    input: fulgurite::event::InputState,
    queue: InputQueue<64>,
    frame: u64,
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
            handled |= pass::dispatch(&mut self.app, &self.styles, &mut self.states, &mut self.input, &ev);
        }
        pass::layout(&mut self.app.ui, &self.styles, &mut self.states, VIEW);
        self.frame += 1;
        (self.frame, handled)
    }
}

fn host() -> Host {
    let mut app = App::default();
    app.ui.head.set("title");
    app.ui.panel.save.label = "save";
    app.ui.panel.save.on_click = Some(|a: &mut App, _: &EventCtx| a.saves += 1);
    app.ui.panel.cover.label = "an overlay that covers save";
    app.ui.panel.cover.on_click = Some(|a: &mut App, _: &EventCtx| a.covers += 1);
    app.ui.free.label = "free";
    app.ui.free.on_click = Some(|a: &mut App, _: &EventCtx| a.frees += 1);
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

fn rpc(h: &mut Host, method: &str, params: Value) -> Value {
    Agent::new().dispatch_input(h, &json!({ "jsonrpc": "2.0", "id": 1, "method": method, "params": params }))
}

/// The setup first: `#save`'s centre lies inside `#cover`, so the cover
/// takes the press. Without this the test could pass on a layout where
/// nothing covers anything.
fn assert_covered(h: &Host) {
    let s = &h.states;
    let t = h.tree();
    let at = |w: &str| t.table.iter().position(|d| d.wid == w).unwrap();
    let (save, cover) = (at("save"), at("cover"));
    let c = (s[save].pos.x + s[save].size.w / 2.0, s[save].pos.y + s[save].size.h / 2.0);
    let inside = c.0 >= s[cover].pos.x
        && c.0 < s[cover].pos.x + s[cover].size.w
        && c.1 >= s[cover].pos.y
        && c.1 < s[cover].pos.y + s[cover].size.h;
    println!(
        "setup: #save at {:?} {:?}, #cover at {:?} {:?}, #save's centre {c:?} inside #cover: {inside}",
        s[save].pos, s[save].size, s[cover].pos, s[cover].size
    );
    assert!(inside, "the fixture must put #save's centre under #cover");
}

#[test]
fn a_click_by_selector_fails_when_another_control_takes_it() {
    let mut h = host();
    assert_covered(&h);
    let r = TestApp::new(&mut h).click("#save");
    println!(
        "TestApp::click(\"#save\") -> {:?}; saves {}, covers {}",
        r.as_ref().map_err(|e| e.why.lines().next().unwrap_or("").to_owned()),
        h.app.saves,
        h.app.covers
    );
    // The press did land, on the cover: `handled` alone could not tell.
    assert_eq!((h.app.saves, h.app.covers), (0, 1), "the cover took the press");
    let e = r.expect_err("TestApp::click(\"#save\") answered Ok while #cover took the click");
    assert!(e.why.contains("cover"), "the failure names what took the click: {}", e.why);

    // The other direction: a control nothing covers is clicked, Ok.
    TestApp::new(&mut h).click("#free").expect("#free is not covered");
    TestApp::new(&mut h).click("#cover").expect("#cover is on top");
    assert_eq!((h.app.saves, h.app.covers, h.app.frees), (0, 2, 1));
}

/// The wire's half: every pointer method by selector names the node the
/// point lands on and whether it is the one asked for; by coordinates it
/// names the node and claims nothing.
#[test]
fn the_pointer_methods_name_the_node_the_press_lands_on() {
    let mut h = host();
    assert_covered(&h);
    let mut wrong = 0;
    for method in ["input.click", "input.pointerDown", "input.pointerUp", "input.hover"] {
        for (sel, reached) in [("#save", false), ("#cover", true), ("#free", true)] {
            let r = rpc(&mut h, method, json!({ "selector": sel }));
            let res = &r["result"];
            let ok = res["reached"] == Value::Bool(reached) && res["hit"].is_object();
            println!("{method} {sel}: reached {} hit {} (want reached {reached}){}", res["reached"], res["hit"], if ok { "" } else { "  WRONG" });
            wrong += !ok as usize;
        }
        let r = rpc(&mut h, method, json!({ "x": 5.0, "y": 5.0 }));
        let ok = r["result"].get("reached").is_none() && r["result"]["hit"].is_object();
        println!("{method} by x/y: {}{}", r["result"], if ok { "" } else { "  WRONG" });
        wrong += !ok as usize;
    }
    println!("wrong {wrong} / 16 (bound 0)");
    assert_eq!(wrong, 0);
}

/// **R-i-agent-2: a kind no node carries is refused, not "not found".**
/// `parse_selector` took any bare word as a kind and ANDed it in, so
/// `#cover Buton` matched nothing and `expect_absent` passed with `#cover`
/// on screen. A kind is checked against the kinds this tree's nodes carry
/// (there is no registry of every kind a crate could define), and one
/// none carries is `INVALID_PARAMS` with the kinds there are.
#[test]
fn a_kind_no_node_carries_is_refused() {
    let mut h = host();
    // (selector, what it is, expect_absent passes, a word the failure names)
    let cases: [(&str, &str, bool, &str); 5] = [
        ("#cover Buton", "a mistyped kind beside an id that is there", false, "-32602"),
        ("Buton", "a mistyped kind alone", false, "-32602"),
        ("#cover button", "the id with its kind", false, "resolved"),
        ("#nope button", "an id no node carries, with a kind that is there", true, ""),
        ("#cover label", "the id with a kind it does not have, which the tree has", true, ""),
    ];
    let mut wrong = 0;
    for (sel, what, pass, names) in cases {
        let r = TestApp::new(&mut h).expect_absent(sel);
        let why = r.as_ref().err().map(|e| e.why.lines().next().unwrap_or("").to_owned()).unwrap_or_default();
        let ok = r.is_ok() == pass && (pass || why.contains(names));
        println!("expect_absent({sel:?}) [{what}] -> {}{}", if r.is_ok() { "Ok".into() } else { format!("Err({why})") }, if ok { "" } else { "  WRONG" });
        wrong += !ok as usize;
    }
    let r = rpc(&mut h, "ui.resolve", json!({ "selector": "#cover Buton" }));
    let kinds = r["error"]["data"]["available_kinds"].to_string();
    println!("ui.resolve #cover Buton -> {r}");
    assert!(kinds.contains("button"), "the refusal lists the kinds there are: {r}");
    println!("wrong {wrong} / {} (bound 0)", cases.len());
    assert_eq!(wrong, 0);
}

/// **R-i-agent-3: a text with a space has a quoted form.** `~=text` ran
/// to the next whitespace, so `~=an overlay that covers save` was `~=an`
/// AND three kinds, and the button that shows exactly that text could not
/// be named. A quote runs to the next unescaped `"`.
#[test]
fn a_quoted_text_term_holds_spaces() {
    let mut h = host();
    // (selector, the wid it must resolve to, or the error code it must
    // answer)
    let cases: [(&str, Result<&str, i64>); 9] = [
        (r#"~="an overlay that covers save""#, Ok("cover")),
        (r#"~"overlay that""#, Ok("cover")),
        (r#"#panel_none ~="save""#, Err(-32001)),
        (r#"~="save" button"#, Ok("save")),
        (r#"~="an \"escaped\" quote""#, Err(-32001)),
        (r#"~="unclosed"#, Err(-32602)),
        (r#"~=x"y""#, Err(-32602)),
        (r#"#cover > ~="nothing > here""#, Err(-32001)),
        // Unquoted stays a word: the rest is kinds, which this tree lacks.
        ("~=an overlay that covers save", Err(-32602)),
    ];
    let mut wrong = 0;
    for (sel, want) in cases {
        let r = rpc(&mut h, "ui.resolve", json!({ "selector": sel }));
        let got: Result<String, i64> = match r.get("error") {
            Some(e) => Err(e["code"].as_i64().unwrap()),
            None => Ok(r["result"]["wid"].as_str().unwrap_or("").to_owned()),
        };
        let ok = match (&got, want) {
            (Ok(w), Ok(v)) => w == v,
            (Err(c), Err(d)) => *c == d,
            _ => false,
        };
        println!("ui.resolve {sel:?} -> {got:?} (want {want:?}){}", if ok { "" } else { "  WRONG" });
        wrong += !ok as usize;
    }
    // The harness's half: present with its spaces, so not absent.
    let r = TestApp::new(&mut h).expect_absent(r#"~="an overlay that covers save""#);
    println!("expect_absent(~=\"an overlay that covers save\") -> {:?}", r.as_ref().err().map(|e| e.why.lines().next().unwrap_or("").to_owned()));
    wrong += r.is_ok() as usize;
    TestApp::new(&mut h).expect_absent(r#"~="no such label here""#).expect("a quoted text no node shows is absent");
    TestApp::new(&mut h).click(r#"~="an overlay that covers save""#).expect("a click by quoted text");
    assert_eq!(h.app.covers, 1);
    println!("wrong {wrong} / 10 (bound 0)");
    assert_eq!(wrong, 0);
}
