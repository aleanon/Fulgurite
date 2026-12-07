//! The protocol's *domain*, not its vocabulary.
//!
//! Every other agent test supplies parameters the implementation would
//! produce: `since` takes only 0, 1, and `frame - 1`. Two `since + 1`
//! expressions therefore ran on nothing but small integers, and both
//! panicked in debug on `u64::MAX` — one of them reachable with a single
//! recorded frame, the other only once the 256-entry log ring has
//! dropped something, which is exactly the long session an agent
//! attaches to. `docs/plan-review-fixes.md` F1.3.
//!
//! An agent is untrusted input. Everything here asserts the host stays
//! up and answers, never that it computes a particular number.
//!
//! **That is true of the socket as well as of dispatch since M39.** The
//! transport (`fulgurite_agent::transport`) ends a connection on any
//! line that is not a JSON object, so a web page's HTTP request no longer
//! reaches `dispatch` at all; its gates are `tests/transport.rs`. What
//! reaches this file is a well-framed request, which is still untrusted.
//! And a live session answers a panic *in the agent* with `-32603`
//! rather than dying (M39/T39.5,
//! `crates/fulgurite-shell/tests/agent_panic.rs`).

use fulgurite_widgets::ops::{Fixed, Label, Spacer};
use fulgurite::{pass, Constraints, NodeState, StaticTree, Widget};
use fulgurite_agent::{Agent, TreeMut, TreeRef};
use serde_json::{json, Value};

#[derive(StaticTree, Default)]
#[widget(row, spacing = 2.0)]
struct Bar {
    #[widget_id("title")]
    title: Label,
    pad: Spacer,
    #[widget_id("badge")]
    badge: Fixed,
}

const VIEW: Constraints = Constraints { min_w: 0.0, max_w: 800.0, min_h: 0.0, max_h: 600.0 };

struct Fixture {
    app: Bar,
    states: [NodeState; Bar::NODE_COUNT],
    styles: Vec<fulgurite::Style>,
    agent: Agent,
}

impl Fixture {
    fn new() -> Self {
        let app = Bar::default();
        let styles = pass::default_styles(&app);
        let mut f = Fixture {
            app,
            states: [NodeState::default(); Bar::NODE_COUNT],
            styles,
            agent: Agent::new(),
        };
        f.frame();
        f
    }

    fn frame(&mut self) {
        pass::layout(&mut self.app, &self.styles, &mut self.states, VIEW);
        let mut tree = TreeMut::of_root(&mut self.app, &self.styles, &self.states, None);
        self.agent.frame_done(&mut tree, fulgurite_agent::FrameTiming::passes(1, 1));
    }

    /// Churn enough frames that the audit's log ring drops entries —
    /// the precondition for reaching `audit.rs`'s `since + 1`.
    fn churn(&mut self, frames: usize) {
        for i in 0..frames {
            // Alternate a lint on and off so transitions keep pushing.
            self.app.badge.w = if i % 2 == 0 { 0.0 } else { 40.0 };
            self.app.badge.h = if i % 2 == 0 { 0.0 } else { 10.0 };
            self.frame();
        }
    }

    fn raw(&self, req: Value) -> Value {
        let tree = TreeRef::of_root(&self.app, &self.styles, &self.states);
        self.agent.dispatch(&tree, &req)
    }
}

/// Every value that has ever been mistaken for a frame number.
fn hostile_since() -> Vec<Value> {
    vec![
        json!(u64::MAX),
        json!(u64::MAX - 1),
        json!(i64::MAX),
        json!(-1),
        json!(1.5),
        json!("abc"),
        json!(null),
        json!([]),
        json!({}),
    ]
}

const SINCE_METHODS: [&str; 3] = ["ui.lastChange", "ui.lastDamage", "app.logs"];

/// A response is well-formed if it is a JSON-RPC envelope carrying
/// exactly one of `result` or `error`. Nothing here cares which.
fn assert_answered(resp: &Value, what: &str) {
    assert_eq!(resp["jsonrpc"], "2.0", "{what}: not an envelope: {resp}");
    let has_result = resp.get("result").is_some();
    let has_error = resp.get("error").is_some();
    assert!(has_result ^ has_error, "{what}: must carry exactly one of result/error: {resp}");
}

#[test]
fn a_hostile_since_never_takes_the_host_down() {
    let f = Fixture::new();
    for m in SINCE_METHODS {
        for s in hostile_since() {
            let resp = f.raw(json!({
                "jsonrpc": "2.0", "id": 1, "method": m, "params": { "since": s }
            }));
            assert_answered(&resp, &format!("{m} since={s}"));
        }
    }
}

#[test]
fn a_hostile_since_survives_a_dropped_log_ring() {
    // `audit.rs`'s `since + 1` sits behind `self.dropped > 0`, so it is
    // unreachable until the 256-entry ring overflows. Every agent test
    // before this one stopped well short.
    let mut f = Fixture::new();
    f.churn(400);
    for m in SINCE_METHODS {
        for s in hostile_since() {
            let resp = f.raw(json!({
                "jsonrpc": "2.0", "id": 1, "method": m, "params": { "since": s }
            }));
            assert_answered(&resp, &format!("churned {m} since={s}"));
        }
    }
}

#[test]
fn malformed_envelopes_are_answered_not_panicked() {
    let f = Fixture::new();
    let reqs = vec![
        json!({}),
        json!({ "jsonrpc": "2.0" }),
        json!({ "jsonrpc": "2.0", "id": 1 }),
        json!({ "jsonrpc": "2.0", "id": 1, "method": "" }),
        json!({ "jsonrpc": "2.0", "id": 1, "method": "no.such.method" }),
        json!({ "jsonrpc": "2.0", "id": 1.5, "method": "ui.lastChange" }),
        json!({ "jsonrpc": "2.0", "id": 1, "method": "ui.lastChange", "params": "not an object" }),
        json!({ "jsonrpc": "2.0", "id": 1, "method": "ui.lastChange", "params": [] }),
        json!({ "jsonrpc": "2.0", "id": 1, "method": 42 }),
        json!("not an object at all"),
        json!([1, 2, 3]),
    ];
    for r in reqs {
        let resp = f.raw(r.clone());
        assert_eq!(resp["jsonrpc"], "2.0", "not an envelope for {r}: {resp}");
    }
}

#[test]
fn hostile_selectors_are_answered_not_panicked() {
    let f = Fixture::new();
    for sel in [
        json!(""),
        json!("   "),
        json!("~"),
        json!("#"),
        json!("@:"),
        json!("@a:99999999999999999999"),
        json!("99999999999999999999999999"),
        json!("#\u{0}"),
        json!(json!({ "not": "a string" })),
        json!("#".repeat(4096)),
    ] {
        for m in ["ui.resolve", "ui.getLayout"] {
            let resp = f.raw(json!({
                "jsonrpc": "2.0", "id": 1, "method": m, "params": { "selector": sel }
            }));
            assert_eq!(resp["jsonrpc"], "2.0", "{m} {sel}: {resp}");
        }
    }
}

/// `input.*` needs a host, so it goes through `dispatch_input` with a
/// minimal one rather than the read-only fixture above.
mod input_limits {
    use super::*;
    use fulgurite::{Event, InputQueue};
    use fulgurite_agent::AgentHost;

    struct Bare {
        app: Bar,
        states: [NodeState; Bar::NODE_COUNT],
        styles: Vec<fulgurite::Style>,
        queue: InputQueue<64>,
        frame: u64,
        /// A 16 x 16 RGBA frame, so the methods that read pixels
        /// (`ui.regionHash`) get past "this host does not render".
        pixels: Vec<u8>,
        /// What `frame` reports as its size: 16 x 16, or a zero
        /// dimension for the M91/R-l-16 test.
        size: (u32, u32),
    }

    impl AgentHost for Bare {
        fn input_capacity(&self) -> usize {
            self.queue.capacity()
        }
        fn tree(&self) -> TreeRef<'_> {
            TreeRef::of_root(&self.app, &self.styles, &self.states)
        }
        fn frame_to(&mut self, agent: &mut fulgurite_agent::Agent) -> bool {
            let mut tree = fulgurite_agent::TreeMut::of_root(&mut self.app, &self.styles, &self.states, None);
            agent.frame_done(&mut tree, Default::default());
            true
        }
        fn enqueue(&mut self, ev: Event) {
            self.queue.push(ev);
        }
        fn pump(&mut self) -> (u64, bool) {
            while self.queue.pop().is_some() {}
            self.frame += 1;
            (self.frame, false)
        }
        fn frame(&mut self) -> Option<(u32, u32, &[u8])> {
            let (w, h) = self.size;
            Some((w, h, &self.pixels[..(w * h * 4) as usize]))
        }
        fn presented(&mut self) -> Option<(u32, u32, Vec<u8>)> {
            let (w, h) = self.size;
            Some((w, h, self.pixels[..(w * h * 4) as usize].to_vec()))
        }
    }

    fn bare() -> Bare {
        let app = Bar::default();
        let styles = pass::default_styles(&app);
        Bare {
            app,
            states: [NodeState::default(); Bar::NODE_COUNT],
            styles,
            queue: InputQueue::default(),
            frame: 0,
            pixels: (0..16 * 16 * 4).map(|i| i as u8).collect(),
            size: (16, 16),
        }
    }

    /// **A frame with a zero dimension is refused by `ui.screenshot`, not
    /// a panic and not an image nothing opens** — M91/R-l-16.
    ///
    /// `encode_rgba` split the pixels with `chunks_exact(width * 4)`,
    /// which panics on a chunk size of 0; with height 0 it wrote a zlib
    /// stream with no deflate block under an IHDR the PNG specification
    /// forbids. The window clamps its size to 1; a headless host or a
    /// custom `AgentHost` does not, and a `TestApp` has no `catch_unwind`.
    /// Each row prints `size, source -> answer`; the last two are the
    /// accept direction.
    #[test]
    fn a_zero_sized_frame_is_refused_by_ui_screenshot() {
        let agent = Agent::new();
        let mut wrong = Vec::new();
        for (w, h) in [(0u32, 10u32), (10, 0), (0, 0), (16, 16)] {
            for source in ["canvas", "surface"] {
                let mut host = bare();
                host.size = (w, h);
                let req = json!({ "jsonrpc": "2.0", "id": 1, "method": "ui.screenshot",
                                  "params": { "source": source } });
                let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| agent.dispatch_input(&mut host, &req)));
                let good = w > 0 && h > 0;
                match r {
                    Err(e) => {
                        let msg = e.downcast_ref::<&str>().map(|s| s.to_string()).or_else(|| e.downcast_ref::<String>().cloned()).unwrap_or_default();
                        println!("{w}x{h}, {source} -> PANICKED: {msg}");
                        wrong.push(format!("{w}x{h} {source}: panicked: {msg}"));
                    }
                    Ok(r) if good => {
                        let b64 = r["result"]["image_base64"].as_str().unwrap_or("");
                        println!("{w}x{h}, {source} -> a {} x {} image, {} base64 chars", r["result"]["width"], r["result"]["height"], b64.len());
                        // The PNG signature, in base64.
                        if !b64.starts_with("iVBORw0KGgo") || r["result"]["width"] != 16 {
                            wrong.push(format!("{w}x{h} {source}: a real frame was not answered with its PNG: {r}"));
                        }
                    }
                    Ok(r) => {
                        println!("{w}x{h}, {source} -> {}", if r.get("error").is_some() { r["error"]["message"].to_string() } else { format!("a result of {} base64 chars", r["result"]["image_base64"].as_str().map_or(0, str::len)) });
                        if r.get("error").is_none() || r["error"]["code"] != -32602 {
                            wrong.push(format!("{w}x{h} {source}: answered an image for a frame with no pixels"));
                        }
                    }
                }
            }
        }
        println!("{} of 8 answers wrong (bound 0)", wrong.len());
        assert!(wrong.is_empty(), "ui.screenshot on a zero-sized frame: {wrong:#?}");
    }

    /// **A reversed `ui.regionHash` rect is refused, not a panic** —
    /// M91/T91.7, R-agent-4.
    ///
    /// The method sliced each row `[x0 .. x1]` as given, so x0 > x1
    /// panicked on the slice. The window's `catch_unwind` survived it; a
    /// `TestApp` or any host without one did not. Nothing here sent the
    /// method before: `TestApp::call` is private, and `Bare` answered
    /// "this host does not render" before the slice, so `Bare` renders a
    /// 16 x 16 frame now. Each row prints `rect -> answer`; the last two
    /// are the accept direction, and a well-formed rect hashes pixels.
    #[test]
    fn a_reversed_region_hash_rect_is_refused() {
        let agent = Agent::new();
        let mut h = bare();
        let ask = |h: &mut Bare, rect: Value| {
            let req = json!({ "jsonrpc": "2.0", "id": 1, "method": "ui.regionHash",
                              "params": { "rect": rect } });
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| agent.dispatch_input(h, &req)))
        };
        let mut wrong = Vec::new();
        for rect in [json!([10, 0, 0, 10]), json!([0, 10, 10, 0]), json!([10, 10, 0, 0])] {
            match ask(&mut h, rect.clone()) {
                Err(e) => {
                    let msg = e.downcast_ref::<String>().cloned().unwrap_or_default();
                    println!("{rect} -> PANICKED: {msg}");
                    wrong.push(format!("{rect}: panicked: {msg}"));
                }
                Ok(resp) => {
                    println!("{rect} -> {resp}");
                    if resp["error"]["code"] != -32602 {
                        wrong.push(format!("{rect}: not -32602: {resp}"));
                    }
                }
            }
        }
        assert!(wrong.is_empty(), "a reversed rect was not refused: {wrong:?}");

        let ok = ask(&mut h, json!([0, 0, 10, 10])).expect("a well-formed rect panicked");
        println!("[0,0,10,10] -> {ok}");
        assert_eq!(ok["result"]["pixels"], 100, "the accept direction: a 10 x 10 rect hashes 100 pixels: {ok}");
        let empty = ask(&mut h, json!([5, 5, 5, 5])).expect("an empty rect panicked");
        println!("[5,5,5,5] -> {empty}");
        assert_eq!(empty["result"]["pixels"], 0, "an empty rect is an answer of 0 pixels: {empty}");
    }

    #[test]
    fn input_type_refuses_an_unbounded_string() {
        let agent = Agent::new();
        let mut h = bare();

        let ok = agent.dispatch_input(
            &mut h,
            &json!({ "jsonrpc": "2.0", "id": 1, "method": "input.type",
                     "params": { "text": "hello" } }),
        );
        assert_eq!(ok["result"]["chars"], 5, "ordinary typing is unaffected");

        // One JSON character was one queued event, with no cap: 2M chars
        // measured as 2M events. A keyboard cannot do that.
        let huge = "x".repeat(100_000);
        let resp = agent.dispatch_input(
            &mut h,
            &json!({ "jsonrpc": "2.0", "id": 1, "method": "input.type",
                     "params": { "text": huge } }),
        );
        assert_eq!(resp["error"]["code"], -32602, "refused: {resp}");
        assert_eq!(resp["error"]["data"]["chars"], 100_000);
    }

    /// **The envelope is validated, and a coordinate must be finite** —
    /// M39/T39.0 (R14-F7).
    ///
    /// `dispatch` took the method as `as_str().unwrap_or("")`, so a
    /// batch, a bare number or a non-string method fell through to
    /// "unknown method ``", a request with no `id` was answered, and
    /// `jsonrpc: "1.0"` was accepted. Four sites cast a coordinate
    /// `as f32` with no finiteness check, so `x: 1e300` was a success
    /// answered `at: [null, null]`. Every row prints `input -> code
    /// (expected)`; the last row is the accept direction.
    #[test]
    fn the_envelope_is_validated() {
        let agent = Agent::new();
        let mut h = bare();
        let click = json!({ "jsonrpc": "2.0", "id": 1, "method": "input.click",
                            "params": { "x": 1.0, "y": 1.0 } });
        let rows: Vec<(Value, Option<i64>)> = vec![
            (json!([]), Some(-32600)),
            (json!([click.clone()]), Some(-32600)),
            (json!(5), Some(-32600)),
            (json!({ "jsonrpc": "2.0", "id": 1, "method": 5 }), Some(-32600)),
            (json!({ "jsonrpc": "1.0", "id": 1, "method": "ui.lastChange" }), Some(-32600)),
            (json!({ "jsonrpc": "2.0", "method": "input.click", "params": { "x": 1.0, "y": 1.0 } }),
             Some(-32600)),
            (json!({ "jsonrpc": "2.0", "id": 1, "method": "ui.lastChange", "params": "x" }),
             Some(-32600)),
            (json!({ "jsonrpc": "2.0", "id": 1, "method": "input.click",
                     "params": { "x": 1e300, "y": 0.0 } }), Some(-32602)),
            (json!({ "jsonrpc": "2.0", "id": 1, "method": "input.scroll",
                     "params": { "x": 1.0, "y": 1.0, "dy": 1e39 } }), Some(-32602)),
            (json!({ "jsonrpc": "2.0", "id": 1, "method": "ui.probe",
                     "params": { "x": 1e300, "y": 0.0 } }), Some(-32602)),
            (json!({ "jsonrpc": "2.0", "id": 1, "method": "ui.explain",
                     "params": { "selector": "#title", "at": [1e300, 0.0] } }), Some(-32602)),
            // The accept row: a well-formed click is still a result.
            (click, None),
        ];
        let mut failed = Vec::new();
        for (req, want) in rows {
            let resp = agent.dispatch_input(&mut h, &req);
            let got = resp["error"]["code"].as_i64();
            let shown = |c: Option<i64>| c.map_or("result".to_string(), |c| c.to_string());
            println!("{req} -> {} (expected {})", shown(got), shown(want));
            if got != want {
                failed.push(format!("{req}: got {} want {} ({resp})", shown(got), shown(want)));
            }
        }
        assert!(failed.is_empty(), "the envelope is not validated:\n{}", failed.join("\n"));
    }
}
