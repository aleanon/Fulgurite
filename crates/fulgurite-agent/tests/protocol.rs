//! P0/P1 protocol tests: envelope, queries, selector ergonomics, hit
//! testing, diagnostics — all read-side, against a laid-out tree.

use fulgurite_widgets::ops::{Fixed, Label, Spacer};
use fulgurite::repeat::Repeat;
use fulgurite::{pass, Constraints, NodeState, StaticTree, Widget};
use fulgurite_agent::{Agent, TreeMut, TreeRef};
use serde_json::{json, Value};

#[derive(StaticTree, Default)]
#[widget(row, spacing = 2.0)]
struct RowT {
    icon: Fixed,
    name: Label,
}

#[derive(StaticTree, Default)]
#[widget(row, spacing = 2.0)]
struct Bar {
    #[widget_id("title")]
    title: Label,
    pad: Spacer,
    #[widget_id("badge")]
    badge: Fixed,
}

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct App {
    bar: Bar,
    #[widget_id("list")]
    list: Repeat<RowT, ()>,
    footer: Label,
}

const VIEW: Constraints = Constraints { min_w: 0.0, max_w: 800.0, min_h: 0.0, max_h: 600.0 };

fn bind(item: &mut RowT, row: usize, _: &()) {
    item.icon.w = 10.0;
    item.name.set(if row.is_multiple_of(2) { "even row" } else { "odd row" });
}

struct Fixture {
    app: App,
    states: [NodeState; App::NODE_COUNT],
    styles: Vec<fulgurite::Style>,
    agent: Agent,
}

impl Fixture {
    fn new() -> Self {
        let mut app = App { list: Repeat::new(100, 24.0, bind), ..Default::default() };
        app.bar.title.set("hello");
        app.footer.set("bye");
        let mut states = [NodeState::default(); App::NODE_COUNT];
        let styles = pass::default_styles(&app);
        pass::layout(&mut app, &styles, &mut states, VIEW);
        let mut agent = Agent::new();
        {
            let mut tm = TreeMut::of_root(&mut app, &styles, &states, None);
            agent.frame_done(&mut tm, fulgurite_agent::FrameTiming::passes(12_345, 6_789));
        }
        Fixture { app, states, styles, agent }
    }

    fn call(&self, method: &str, params: Value) -> Value {
        let tree = TreeRef::of_root(&self.app, &self.styles, &self.states);
        self.agent.dispatch(
            &tree,
            &json!({ "jsonrpc": "2.0", "id": 1, "method": method, "params": params }),
        )
    }

    fn result(&self, method: &str, params: Value) -> Value {
        let resp = self.call(method, params);
        assert!(resp.get("error").is_none(), "unexpected error: {resp}");
        resp["result"].clone()
    }

    fn error(&self, method: &str, params: Value) -> Value {
        let resp = self.call(method, params);
        assert!(resp.get("error").is_some(), "expected error, got: {resp}");
        resp["error"].clone()
    }
}

#[test]
fn envelope_and_unknown_method() {
    let f = Fixture::new();
    let resp = f.call("ui.getTree", json!({}));
    assert_eq!(resp["jsonrpc"], "2.0");
    assert_eq!(resp["id"], 1);
    let err = f.error("ui.noSuchMethod", json!({}));
    assert_eq!(err["code"], -32601);
}

#[test]
fn get_tree_carries_wids_and_provenance() {
    let f = Fixture::new();
    let text = f.result("ui.getTree", json!({})).to_string();
    assert!(text.contains(r#""wid":"title""#));
    assert!(text.contains(r#""wid":"list""#));
    assert!(text.contains("tests/protocol.rs:"));
    assert!(text.contains(r#""value":"hello""#));
}

#[test]
fn get_layout_by_author_id() {
    let f = Fixture::new();
    let r = f.result("ui.getLayout", json!({ "selector": "#title" }));
    assert_eq!(r["kind"], "label");
    assert_eq!(r["wid"], "title");
    assert_eq!(r["value"], "hello");
    assert_eq!(r["size"][1], 16.0); // label height
    assert!(r["src"].as_str().unwrap().contains("tests/protocol.rs"));
    assert!(r["constraints"]["max_w"].as_f64().unwrap() > 0.0);
}

#[test]
fn selector_terms_and_conjunction() {
    let f = Fixture::new();
    // kind alone is ambiguous (three labels)…
    let err = f.error("ui.resolve", json!({ "selector": "label" }));
    assert_eq!(err["code"], -32002);
    assert!(err["data"]["candidates"].as_array().unwrap().len() >= 2);
    // …value narrows it…
    let r = f.result("ui.resolve", json!({ "selector": "label ~bye" }));
    assert_eq!(r["index"], 1 + Bar::NODE_COUNT + 1); // footer
    // …and so does a table index or provenance term.
    let r = f.result("ui.resolve", json!({ "selector": "2" }));
    assert_eq!(r["wid"], "title");
    let r = f.result("ui.resolve", json!({ "selector": "repeat @tests/protocol.rs" }));
    assert_eq!(r["wid"], "list");
}

/// `ui.resolve` reports the node's table subtree as `[first, end)` — the
/// range a drive filters `ui.lastChange` by, so "it landed" means on
/// this widget (M42/T42.6). The bar is table node 1 with three children;
/// a leaf's range is itself; the root's is the whole table.
#[test]
fn resolve_reports_the_subtree_range() {
    let f = Fixture::new();
    let bar = f.result("ui.resolve", json!({ "selector": "1" }));
    let leaf = f.result("ui.resolve", json!({ "selector": "#title" }));
    let root = f.result("ui.resolve", json!({ "selector": "0" }));
    println!("bar {} leaf {} root {} (table {})", bar["subtree"], leaf["subtree"], root["subtree"], App::NODE_COUNT);
    assert_eq!(bar["subtree"], json!([1, 1 + Bar::NODE_COUNT]), "{bar}");
    assert_eq!(leaf["subtree"], json!([2, 3]), "{leaf}");
    assert_eq!(root["subtree"], json!([0, App::NODE_COUNT]), "{root}");
}

#[test]
fn not_found_teaches() {
    let f = Fixture::new();
    let err = f.error("ui.resolve", json!({ "selector": "#save" }));
    assert_eq!(err["code"], -32001);
    let ids = err["data"]["available_ids"].as_array().unwrap();
    assert!(ids.iter().any(|v| v == "title"), "lists real ids: {ids:?}");

    // A kind no node carries is refused, not "not found" (M95/T95.18,
    // R-i-agent-2): this tree has no button. The teaching is the same.
    let err = f.error("ui.resolve", json!({ "selector": "button" }));
    assert_eq!(err["code"], -32602);
    assert!(err["data"]["available_kinds"].to_string().contains("label"));
}

#[test]
fn probe_hits_the_deepest_node_including_instances() {
    let f = Fixture::new();
    // Title label sits at the top-left row of the bar.
    let r = f.result("ui.probe", json!({ "x": 1.0, "y": 8.0 }));
    assert_eq!(r["wid"], "title");

    // Below the bar, the repeater's instances live; a point inside the
    // first visible row must resolve to an instance (synthetic id).
    let bar_h = f.states[1].size.h as f64;
    let r = f.result("ui.probe", json!({ "x": 30.0, "y": bar_h + 4.0 }));
    let id = r["id"].as_u64().unwrap();
    assert!(id & (1 << 63) != 0, "instance id expected, got {r}");

    // Way outside: null.
    let r = f.result("ui.probe", json!({ "x": 5000.0, "y": 5000.0 }));
    assert!(r.is_null());
}

#[test]
fn probe_region_finds_intersections() {
    let f = Fixture::new();
    let hits = f.result("ui.probeRegion", json!({ "x": 0.0, "y": 0.0, "w": 800.0, "h": 10.0 }));
    let arr = hits.as_array().unwrap();
    assert!(arr.iter().any(|h| h["wid"] == "title"));
    assert!(!arr.iter().any(|h| h["value"] == "bye"), "footer is far below");
}

#[test]
fn diagnostics_and_perf() {
    let f = Fixture::new();
    let d = f.result("app.diagnostics", json!({}));
    assert_eq!(d["nodes"], App::NODE_COUNT);
    assert!(d["total_nodes"].as_u64().unwrap() > App::NODE_COUNT as u64, "instances counted");
    let rep = &d["repeaters"][0];
    assert_eq!(rep["rows"], 100);
    assert!(rep["window"].as_u64().unwrap() > 0);
    assert_eq!(d["frame"], 1);

    let p = f.result("app.perf", json!({}));
    assert_eq!(p["last"]["layout_ns"], 12_345);
    assert_eq!(p["last"]["paint_ns"], 6_789);
    assert_eq!(p["last"]["input_latency_ns"], serde_json::Value::Null, "no input this frame");
    assert_eq!(p["window"]["layout_ns"]["p95"], 12_345, "one sample: every percentile is it");
    assert_eq!(p["window"]["input_latency_ns"]["n"], 0);
    assert_eq!(p["samples"], 1);
    // M48/T48.2: a tree alone cannot say whether anything is moving, so
    // it answers `null` -- "cannot say" -- never the `true` a poll passes on.
    let w = f.result("ui.waitSettled", json!({}));
    println!("waitSettled from a bare tree: settled={}", w["settled"]);
    assert_eq!(w["settled"], Value::Null, "a host that cannot know answered {w}");

    // M42/T42.1: a tree alone cannot say which process it is in.
    assert_eq!(d["process"]["supported"], false, "a tree claimed a process: {d}");
}

/// M51/T51.1 (R9-F1): the GPU renderer's atlas give-up count reaches
/// `app.perf`. A running count, so the newest frame that carried one is
/// the answer, and a later frame from a renderer with no atlas does not
/// erase it; a session that never had one answers `null`, not 0.
#[test]
fn perf_reports_the_atlas_give_up_count() {
    let mut f = Fixture::new();
    let p = f.result("app.perf", json!({}));
    println!("no atlas yet: atlas_give_ups = {}", p["atlas_give_ups"]);
    assert_eq!(p["atlas_give_ups"], Value::Null, "a frame with no atlas reported a count: {p}");

    let frames = [Some(0), Some(3), None];
    for g in frames {
        let mut tm = TreeMut::of_root(&mut f.app, &f.styles, &f.states, None);
        let t = fulgurite_agent::FrameTiming { atlas_give_ups: g, ..fulgurite_agent::FrameTiming::passes(1, 1) };
        f.agent.frame_done(&mut tm, t);
    }
    let p = f.result("app.perf", json!({}));
    println!(
        "after frames carrying {frames:?}: atlas_give_ups = {} (want 3), last = {}",
        p["atlas_give_ups"], p["last"]["atlas_give_ups"]
    );
    assert_eq!(p["atlas_give_ups"], 3, "app.perf lost the renderer's give-up count: {p}");
    assert_eq!(p["last"]["atlas_give_ups"], Value::Null, "the last frame carried none");
}

/// A host over the fixture, with and without `process_info`.
struct Hosted<'a>(&'a Fixture, Option<Value>);

impl fulgurite_agent::AgentHost for Hosted<'_> {
    fn input_capacity(&self) -> usize {
        64
    }
    fn tree(&self) -> TreeRef<'_> {
        TreeRef::of_root(&self.0.app, &self.0.styles, &self.0.states)
    }
    /// Borrows a shared fixture, so it has no tree to lend mutably.
    fn frame_to(&mut self, _agent: &mut fulgurite_agent::Agent) -> bool {
        false
    }
    fn enqueue(&mut self, _ev: fulgurite::Event) {}
    fn pump(&mut self) -> (u64, bool) {
        (1, false)
    }
    fn process_info(&self) -> Value {
        match &self.1 {
            Some(v) => v.clone(),
            None => json!({ "supported": false }),
        }
    }
}

/// A host that does not implement `process_info` answers
/// `supported: false`, which the drive harness refuses (rule 2 of
/// `docs/plan-drive-identity.md` §0); one that does is merged into
/// `app.diagnostics` under `process`, beside the tree's own fields.
#[test]
fn diagnostics_carries_the_hosts_process_block() {
    let f = Fixture::new();
    let req = json!({ "jsonrpc": "2.0", "id": 1, "method": "app.diagnostics", "params": {} });

    struct Bare<'a>(&'a Fixture);
    impl fulgurite_agent::AgentHost for Bare<'_> {
        fn input_capacity(&self) -> usize {
            64
        }
        fn tree(&self) -> TreeRef<'_> {
            TreeRef::of_root(&self.0.app, &self.0.styles, &self.0.states)
        }
        /// Borrows a shared fixture, so it has no tree to lend mutably.
        fn frame_to(&mut self, _agent: &mut fulgurite_agent::Agent) -> bool {
            false
        }
        fn enqueue(&mut self, _ev: fulgurite::Event) {}
        fn pump(&mut self) -> (u64, bool) {
            (1, false)
        }
    }
    let bare = f.agent.dispatch_input(&mut Bare(&f), &req);
    println!("default: {}", bare["result"]["process"]);
    assert_eq!(bare["result"]["process"], json!({ "supported": false }), "{bare}");
    assert_eq!(bare["result"]["nodes"], App::NODE_COUNT, "the tree's fields are gone: {bare}");

    let block = fulgurite_agent::process_block("x::Everything", &["everything"]);
    let told = f.agent.dispatch_input(&mut Hosted(&f, Some(block)), &req);
    let p = &told["result"]["process"];
    println!("implemented: {p}");
    assert_eq!(p["supported"], true, "{told}");
    assert_eq!(p["strategy"], "x::Everything", "{told}");
    assert_eq!(p["features"], json!(["everything"]), "{told}");
    assert_eq!(p["pid"], std::process::id(), "{told}");
    assert!(p["exe"].as_str().is_some_and(|e| !e.is_empty()), "{told}");
    assert_eq!(p["os"], std::env::consts::OS, "{told}");
    assert_eq!(told["result"]["nodes"], App::NODE_COUNT, "{told}");
    let _ = Hosted(&f, None);
}

#[test]
fn invalid_params_are_rejected() {
    let f = Fixture::new();
    let err = f.error("ui.getLayout", json!({}));
    assert_eq!(err["code"], -32602);
    let err = f.error("ui.probe", json!({ "x": 1.0 }));
    assert_eq!(err["code"], -32602);
    let err = f.error("ui.resolve", json!({ "selector": "   " }));
    assert_eq!(err["code"], -32602);
}
