//! **M12/T12.1: a locator and expectation API.**
//!
//! A test should read like the thing it tests:
//!
//! ```ignore
//! let mut app = TestApp::new(counter(), (320, 200));
//! app.click("#inc")?;
//! app.expect_text("#value", "1")?;
//! ```
//!
//! Everything underneath already existed — `Agent::dispatch_input`, the
//! selector grammar, the one input queue — and every test that used it
//! assembled JSON-RPC by hand. That is fine for framework tests and
//! wrong for application tests, which is the audience this is for.
//!
//! # Three properties, each learned the hard way here
//!
//! 1. **Errors teach.** `ui.resolve` already answers a miss with the
//!    nearest candidates and an ambiguity with all of them. The harness
//!    surfaces that text rather than flattening it to "assertion
//!    failed" — an assertion that says *what it looked for, what it
//!    found, and what was nearby* is the difference between a two-minute
//!    fix and an afternoon.
//! 2. **Assertions state the semantic first.** State, semantics and
//!    bounds before pixels — and that is a property of the API rather
//!    than of the person using it: [`TestApp::expect_text`](crate::harness::TestApp::expect_text) is easier to
//!    reach for than a screenshot comparison, deliberately.
//! 3. **No auto-wait, and this says so.** Every method below is
//!    synchronous: it pumps, and by the time it returns the *layout* is
//!    current. That is not the same as settled — animations, timers and
//!    deferred jobs outlive a pump, and this file's premise that "there
//!    is no animation scheduler" was false by the time it was written
//!    down (M48/T48.2, R13-F1). A test that waits on those asks the
//!    host's `ui.waitSettled`, which answers from them, or `null` from a
//!    host that cannot say; this harness does not poll on the caller's
//!    behalf.

use serde_json::{json, Value};

use crate::{Agent, AgentHost};

/// What went wrong, with enough context to fix it.
#[derive(Debug)]
pub struct Failure {
    /// What the harness was asked to do.
    pub what: String,
    /// What happened, in the protocol's own words — including the
    /// nearest candidates for a miss and every candidate for an
    /// ambiguity.
    ///
    /// When the failed step named a selector, `ui.explain`'s answer for
    /// it follows (M91/R-l-15): whether a click reaches the node, and
    /// what is in the way.
    pub why: String,
    /// The trace file this failure was appended to, after
    /// [`TestApp::trace_to`]. `None` without it, or when the file could
    /// not be written (`why` then says so).
    pub trace: Option<std::path::PathBuf>,
}

impl core::fmt::Display for Failure {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "{}: {}", self.what, self.why)?;
        match &self.trace {
            Some(p) => write!(f, "\n  trace: {}", p.display()),
            None => Ok(()),
        }
    }
}

impl std::error::Error for Failure {}

/// The result of every harness call. `?` in a test body reads as
/// "and then", which is the whole point.
pub type Expect<T = ()> = Result<T, Failure>;

/// One input [`TestApp::expect_unhandled`] sends: the input methods'
/// unhandled forms (M97/T97.23).
#[derive(Clone, Copy, Debug)]
pub enum Input<'a> {
    /// A key by name, as [`TestApp::press`] sends it.
    Press(&'a str),
    /// A click on what a selector names, as [`TestApp::click`] sends it.
    Click(&'a str),
}

/// A driver over any [`AgentHost`] — which is every host this
/// repository has, headless or windowed.
pub struct TestApp<'h, H: AgentHost> {
    host: &'h mut H,
    agent: Agent,
    /// Every step taken, for the failure message. A test that fails on
    /// its ninth assertion is much easier to read with the first eight
    /// listed.
    steps: Vec<String>,
    /// Where a failure's trace goes, and the test's name
    /// ([`TestApp::trace_to`]).
    trace: Option<(std::path::PathBuf, String)>,
    /// Whether the host lent its last frame to `agent`
    /// ([`AgentHost::frame_to`], M99/T99.4). A failure trace reads it:
    /// `false` leaves the per-frame answers out and says why.
    framed: bool,
}

impl<'h, H: AgentHost> TestApp<'h, H> {
    /// Drive `host`. It should already have been pumped once, so the
    /// first selector has a laid-out tree to resolve against.
    ///
    /// **Its agent is handed every frame** (M99/T99.4, R-n-agent-4): the
    /// one `host` holds now, and the one after every step that pumps, as
    /// [`AgentHost::frame_to`]. So a failure trace's `ui.lint` carries the
    /// frame's audit findings and its `ui.lastChange` and `ui.lastDamage`
    /// what the last step changed; before, the agent had seen frame 0 only
    /// and all three answered empty.
    pub fn new(host: &'h mut H) -> Self {
        let mut agent = Agent::new();
        let framed = host.frame_to(&mut agent);
        TestApp { host, agent, steps: Vec::new(), trace: None, framed }
    }

    /// Write a trace for every failure from here on: the standard set of
    /// [`Trace::collect_host`](crate::trace::Trace::collect_host),
    /// appended to `<dir>/<test>.trace.jsonl` at the moment a step fails
    /// (plan M12/T12.4; M91/R-l-15).
    ///
    /// A trace left by an earlier run of the same test is removed here,
    /// so the file is this run's or absent: **a passing run writes
    /// nothing.** A character of `test` outside `[A-Za-z0-9._-]` becomes
    /// `_` in the file name.
    pub fn trace_to(mut self, dir: impl Into<std::path::PathBuf>, test: &str) -> Self {
        let dir = dir.into();
        let _ = std::fs::remove_file(Self::trace_path(&dir, test));
        self.trace = Some((dir, test.to_owned()));
        self
    }

    fn trace_path(dir: &std::path::Path, test: &str) -> std::path::PathBuf {
        let name: String =
            test.chars().map(|c| if c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-') { c } else { '_' }).collect();
        dir.join(format!("{name}.trace.jsonl"))
    }

    /// The steps taken so far, oldest first.
    pub fn steps(&self) -> &[String] {
        &self.steps
    }

    fn call(&mut self, method: &str, params: Value) -> Expect<Value> {
        let req = json!({"jsonrpc": "2.0", "id": 1, "method": method, "params": params});
        let r = self.agent.dispatch_input(self.host, &req);
        // Every `input.*` method pumps (an error may have pumped too), and
        // a query does not: handing a frame after a query would answer the
        // next `ui.lastChange` with "nothing changed" (M99/T99.4).
        // (The namespace is split off rather than matched as a prefix
        // literal: `tests/harness.rs` reads every line naming an input
        // method as a step that sends one.)
        if method.split_once('.').is_some_and(|(ns, _)| ns == "input") {
            self.framed = self.host.frame_to(&mut self.agent);
        }
        if let Some(e) = r.get("error") {
            // **The protocol's own message, not a summary of it.** A
            // miss carries `nearest`; an ambiguity carries every
            // candidate. Flattening either to "not found" is what makes
            // a selector typo cost an afternoon.
            let selector = params.get("selector").and_then(Value::as_str).map(str::to_owned);
            return Err(self.fail(
                format!("{method} {params}"),
                serde_json::to_string(e).unwrap_or_else(|_| "<unprintable>".into()),
                selector.as_deref(),
            ));
        }
        Ok(r.get("result").cloned().unwrap_or(Value::Null))
    }

    /// Build the failure, **and write down what the frame knows about
    /// it now** (M91/R-l-15): with a `selector`, `ui.explain`'s answer
    /// goes into the text; after [`TestApp::trace_to`], the whole set
    /// goes to the trace file. Neither sends input nor pumps.
    fn fail(&mut self, what: String, why: String, selector: Option<&str>) -> Failure {
        let trail = if self.steps.is_empty() {
            String::new()
        } else {
            format!("\n  after: {}", self.steps.join(" -> "))
        };
        let (test, dir) = match &self.trace {
            Some((dir, test)) => (test.clone(), Some(dir.clone())),
            None => (String::new(), None),
        };
        let mut t = crate::trace::Trace::new(&test, &format!("{what}: {why}"));
        match (&dir, selector) {
            (Some(_), _) => {
                t.collect_host(&self.agent, self.host, selector, self.framed);
            }
            (None, Some(sel)) => {
                t.ask_host(&self.agent, self.host, "ui.explain", json!({ "selector": sel }));
            }
            (None, None) => {}
        }
        let detail = t.detail();
        let detail = if detail.is_empty() { detail } else { format!("\n{}", detail.trim_end()) };
        let (trace, unwritten) = match dir {
            None => (None, String::new()),
            Some(dir) => {
                use std::io::Write;
                let path = Self::trace_path(&dir, &test);
                let wrote = std::fs::create_dir_all(&dir)
                    .and_then(|()| std::fs::OpenOptions::new().create(true).append(true).open(&path))
                    .and_then(|mut f| f.write_all(t.to_jsonl().as_bytes()));
                match wrote {
                    Ok(()) => (Some(path), String::new()),
                    Err(e) => (None, format!("\n  trace not written to {}: {e}", path.display())),
                }
            }
        };
        Failure { what, why: format!("{why}{detail}{trail}{unwritten}"), trace }
    }

    /// Click the centre of whatever `selector` names.
    ///
    /// By author id through the protocol, so the path a real agent takes
    /// is the path the test takes.
    ///
    /// **It fails when the press lands on another control** — M95/T95.18
    /// (R-i-agent-1): a `#cover` drawn over `#save` took the click, ran
    /// its own handler, answered `handled`, and this returned Ok. The
    /// reply's `reached` says whether the node the press lands on is the
    /// one `selector` named or inside it, and `hit` names what it is.
    pub fn click(&mut self, selector: &str) -> Expect {
        let r = self.call("input.click", json!({ "selector": selector }))?;
        // **"Did that input land"** — the only direct answer, and the
        // only way to test an action whose correct outcome is that
        // nothing happens (M27/T27.10).
        if r.get("handled") == Some(&Value::Bool(false)) {
            return Err(self.fail(
                format!("click {selector}"),
                "the input reached no handler (`handled` was false)".into(),
                Some(selector),
            ));
        }
        if r.get("reached") == Some(&Value::Bool(false)) {
            return Err(self.fail(
                format!("click {selector}"),
                format!("the press landed on {}, which is not {selector} nor inside it", r["hit"]),
                Some(selector),
            ));
        }
        self.steps.push(format!("click {selector}"));
        Ok(())
    }

    /// Replace the value of whatever `selector` names with `text`.
    ///
    /// Through `input.fill`, which resolves the selector, clicks the
    /// control, replaces its value and reads it back — so a selector that
    /// names nothing, or a control that did not take the text, is an
    /// error. It sent `input.type` until M91 (R-agent-2), which reads only
    /// `text` and types into whatever holds focus: an unknown selector
    /// answered Ok and an unfocused field stayed empty.
    pub fn fill(&mut self, selector: &str, text: &str) -> Expect {
        self.call("input.fill", json!({ "selector": selector, "text": text }))?;
        self.steps.push(format!("fill {selector} {text:?}"));
        Ok(())
    }

    /// Press one key by name — `"Enter"`, `"Tab"`, `"Escape"`.
    ///
    /// **It fails when the key reaches no handler** — M97/T97.23
    /// (R-k-agent-reload-macros-4), as [`TestApp::click`] does: it read
    /// no reply, so Enter with nothing focused, or a shortcut nothing
    /// took, passed as though it had acted. A test whose right outcome is
    /// that a key does nothing says so with [`TestApp::expect_unhandled`].
    pub fn press(&mut self, key: &str) -> Expect {
        let r = self.call("input.key", json!({ "key": key }))?;
        if r.get("handled") == Some(&Value::Bool(false)) {
            return Err(self.fail(
                format!("press {key}"),
                "the key reached no handler (`handled` was false)".into(),
                None,
            ));
        }
        self.steps.push(format!("press {key}"));
        Ok(())
    }

    /// The refusing forms' twin: send `input` and **require that nothing
    /// took it** — M97/T97.23. An action whose right outcome is that
    /// nothing happens (a disabled control, a key with no binding, a
    /// press on a leaf) is tested here rather than through the raw agent
    /// call. It fails if the reply's `handled` is true, or carries no
    /// `handled` at all; and for a click, if the press landed on another
    /// node than the one named (M100/T100.19), as [`TestApp::click`] does.
    ///
    /// [`TestApp::fill`] has no twin: its read-back already refuses a
    /// control that did not take the text, and a fill that should change
    /// nothing is a value assertion, not an input one.
    pub fn expect_unhandled(&mut self, input: Input<'_>) -> Expect {
        let (method, params, what) = match input {
            Input::Press(key) => ("input.key", json!({ "key": key }), format!("press {key}")),
            Input::Click(sel) => ("input.click", json!({ "selector": sel }), format!("click {sel}")),
        };
        let r = self.call(method, params)?;
        // **The press must land on what it names** (M100/T100.19,
        // R-o-close-11): a click whose centre a scroller had clipped, or
        // that sat outside its parent, landed on something else, nothing
        // took it, and the step passed on a node it never touched -- the
        // setup that silently did not happen.
        if let Input::Click(sel) = input {
            if r.get("reached") == Some(&Value::Bool(false)) {
                return Err(self.fail(
                    format!("expect_unhandled {what}"),
                    format!("the press landed on {}, which is not {sel} nor inside it, so nothing taking it says nothing about {sel}", r["hit"]),
                    Some(sel),
                ));
            }
        }
        if r.get("handled") != Some(&Value::Bool(false)) {
            let sel = match input {
                Input::Click(sel) => Some(sel),
                Input::Press(_) => None,
            };
            return Err(self.fail(
                format!("expect_unhandled {what}"),
                format!("the input was handled (`handled` was {}), and this step requires that nothing took it", r["handled"]),
                sel,
            ));
        }
        self.steps.push(format!("{what} (unhandled)"));
        Ok(())
    }

    /// The text a node shows: a `Label`'s content or a `Button`'s
    /// caption, whichever it has.
    pub fn text(&mut self, selector: &str) -> Expect<String> {
        let r = self.call("ui.resolve", json!({ "selector": selector }))?;
        // `value` for a Label, `label` for a Button. A harness that knew
        // only one of the two would send its user to the tree dump to
        // find out which — which is how this method earns its existence.
        for k in ["value", "label"] {
            if let Some(v) = r.get(k).and_then(Value::as_str) {
                return Ok(v.to_string());
            }
        }
        Err(self.fail(
            format!("text of {selector}"),
            format!("that node shows no text; it resolved to {r}"),
            Some(selector),
        ))
    }

    /// Assert the text a node shows.
    pub fn expect_text(&mut self, selector: &str, want: &str) -> Expect {
        let got = self.text(selector)?;
        if got != want {
            return Err(self.fail(
                format!("expect_text {selector}"),
                format!("wanted {want:?}, found {got:?}"),
                Some(selector),
            ));
        }
        self.steps.push(format!("expect_text {selector} == {want:?}"));
        Ok(())
    }

    /// A node's logical bounds, `[x0, y0, x1, y1]`.
    pub fn bounds(&mut self, selector: &str) -> Expect<[f32; 4]> {
        let r = self.call("ui.resolve", json!({ "selector": selector }))?;
        let b = r.get("bounds").and_then(Value::as_array).cloned().unwrap_or_default();
        if b.len() != 4 {
            return Err(self.fail(
                format!("bounds of {selector}"),
                format!("no bounds in {r}"),
                Some(selector),
            ));
        }
        let mut out = [0.0f32; 4];
        for (i, v) in b.iter().enumerate() {
            out[i] = v.as_f64().unwrap_or(0.0) as f32;
        }
        Ok(out)
    }

    /// Assert a node is on screen, has area, and **can be reached**.
    ///
    /// The bounds half of "state, semantics and bounds before pixels" —
    /// and the cheapest real check there is, because a control that
    /// resolves, reports a box, and sits outside the window is the
    /// failure `AGENT.md` records from M16/T16.7: a `Fixed(220)` card in
    /// a 300 px window put a button at x=256, every click hit the root,
    /// and the oracle compared two identical no-ops.
    ///
    /// **Inside the window was not on screen** (M100/T100.19,
    /// R-o-agent-reload-macros-3): a node its `ScrollView` had clipped,
    /// below the scroller's box and inside the window, passed. Now a click
    /// at its centre must reach it or a node inside it (`ui.explain`, the
    /// hit test a click asks), which refuses both a node its scroller
    /// clipped and one laid out outside a parent that does not clip, since
    /// hit testing enters no node whose box the point is outside:
    /// M16/T16.7's shape. That reach implies the node's box meets the
    /// viewport and every clipping ancestor's (its centre is inside all of
    /// them), so no second, intersecting test is kept beside it. A node
    /// `ui.explain` cannot judge (a repeater row's instance, which has no
    /// table entry) is refused with its answer, not passed.
    pub fn expect_visible(&mut self, selector: &str, viewport: (f32, f32)) -> Expect {
        let b = self.bounds(selector)?;
        let (w, h) = (b[2] - b[0], b[3] - b[1]);
        if w <= 0.0 || h <= 0.0 {
            return Err(self.fail(
                format!("expect_visible {selector}"),
                format!("it has no area: {w} x {h}"),
                Some(selector),
            ));
        }
        if b[0] < 0.0 || b[1] < 0.0 || b[2] > viewport.0 || b[3] > viewport.1 {
            return Err(self.fail(
                format!("expect_visible {selector}"),
                format!(
                    "{b:?} is outside the {} x {} viewport",
                    viewport.0, viewport.1
                ),
                Some(selector),
            ));
        }
        let e = self.call("ui.explain", json!({ "selector": selector }))?;
        let missed: Vec<&str> = e
            .get("reasons")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(|r| r.get("code").and_then(Value::as_str))
            .filter(|c| matches!(*c, "occluded" | "nothing-there" | "hidden" | "no-area"))
            .collect();
        if !missed.is_empty() {
            return Err(self.fail(
                format!("expect_visible {selector}"),
                format!("{b:?} is in the viewport but cannot be reached ({}): {}", missed.join(", "), e["summary"]),
                Some(selector),
            ));
        }
        self.steps.push(format!("expect_visible {selector}"));
        Ok(())
    }

    /// Assert that `selector` names nothing.
    ///
    /// The accepting direction for every locator above: without it a
    /// harness whose resolution silently matched the root would pass
    /// every `expect_text` against the wrong node.
    ///
    /// **It passes on `NOT_FOUND` (-32001) alone** — M94/T94.11
    /// (R-h-agent-1). Any error used to count as absence, so a selector
    /// matching two nodes (`AMBIGUOUS`, -32002) and one that does not
    /// parse (`INVALID_PARAMS`, -32602) both passed: a test that a control
    /// is gone passed with the control present twice, or with its
    /// selector mistyped. Every other answer fails, naming the code and
    /// the agent's message.
    ///
    /// **A mistyped kind fails too** (M95/T95.18, R-i-agent-2): a bare
    /// word naming no kind any node of the tree carries is refused as
    /// INVALID_PARAMS, where it was a term that matched nothing, so
    /// `#cover Buton` passed with `#cover` present. A mistyped `#id` still
    /// answers NOT_FOUND: an id cannot be told from one that is absent.
    pub fn expect_absent(&mut self, selector: &str) -> Expect {
        let req = json!({"jsonrpc": "2.0", "id": 1, "method": "ui.resolve",
                         "params": {"selector": selector}});
        let r = self.agent.dispatch_input(self.host, &req);
        let Some(err) = r.get("error") else {
            return Err(self.fail(
                format!("expect_absent {selector}"),
                format!("it resolved to {}", r.get("result").cloned().unwrap_or(Value::Null)),
                // Nothing to explain: the node is there, which is the failure.
                None,
            ));
        };
        let code = err.get("code").and_then(Value::as_i64);
        if code != Some(crate::NOT_FOUND) {
            let name = match code {
                Some(crate::AMBIGUOUS) => "AMBIGUOUS",
                Some(crate::INVALID_PARAMS) => "INVALID_PARAMS",
                _ => "an error other than NOT_FOUND",
            };
            let message = err.get("message").and_then(Value::as_str).unwrap_or("");
            let code = code.map_or_else(|| "no code".to_owned(), |c| c.to_string());
            return Err(self.fail(
                format!("expect_absent {selector}"),
                format!("the agent answered {name} ({code}), not NOT_FOUND (-32001): {message}"),
                // An ambiguous selector is worth explaining: it names the
                // nodes it matched.
                Some(selector),
            ));
        }
        self.steps.push(format!("expect_absent {selector}"));
        Ok(())
    }
}
