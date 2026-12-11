//! Recording an agent session so it replays as a test — plan M12/T12.3.
//!
//! The invariant has held since E4: every synthesized input enters the
//! host's one queue, so a session *is* a script. What was missing is
//! that **nothing wrote the recording out**, and a claim nothing
//! exercises is the shape of claim this crate's own audit exists to
//! refuse. (It was exercised for a single click at the `Event` level —
//! `tests/input.rs` — which is narrower than the claim.)
//!
//! # Which level records, and why
//!
//! **The RPC level** — `("input.click", {"selector": "#inc"})` — not the
//! `Event` level.
//!
//! A selector survives layout drift: restyle the button, move it, and
//! `#inc` still names it. A recorded *coordinate* freezes the geometry
//! of the machine that recorded it, and the first thing that changes a
//! layout invalidates every step. The trade is the mirror image — a
//! selector breaks when an author *renames* the node — and that is the
//! better failure, because it is loud and it is a real change to the
//! app rather than an incidental one.
//!
//! # A list of calls is not enough to replay
//!
//! Five things decide what a replayed step does and none of them is a
//! step. They go in a [`Header`], and a replay against a
//! host that does not match it is a **hard error rather than a diff**:
//!
//! - **viewport** — a selector resolves to the node's laid-out centre,
//!   so a different size moves it;
//! - **stylesheet** — padding, radius and `font_size` reach `NodeState`
//!   and therefore the geometry, and a stylesheet is not an input;
//! - **palette** — looks resolve against it, so a host under another
//!   starts from another state (M99/T99.6); a palette changed during the
//!   session is a recorded step, as every step is ([`crate::METHODS`]);
//! - **start frame** — `scripts/live_gate.sh` warms a window with twenty
//!   clicks before any check, so a recording from a live session does
//!   not begin at `Default`;
//! - **measurer** — label width decides node size decides node centre.
//!   This repository has already been burned by exactly that mismatch:
//!   the audit measured with the block stand-in while the window laid
//!   out with a real face (`docs/results-frame-cost.md`).
//!
//! Timing is deliberately absent: there is no frame clock. The residue
//! is that an exported test must not assert on frame numbers, `app.perf`
//! figures, or `input.scrollIntoView`'s `host_frame`.
//!
//! # A replay that diverges is an error (M48/T48.10)
//!
//! Each step keeps a summary of its reply — `handled`, and the error code
//! if it failed — and [`Recording::replay`] compares **both**: a step
//! whose error code or `handled` differs from what was recorded is
//! [`ReplayError::Diverged`], naming the step. **A step refused when it
//! was recorded and refused the same way on replay replays green**
//! (M96/T96.16, R-j-agent-2, the owner's Q5): until then any error was a
//! divergence, so a session holding one ordinary refusal (a selector
//! miss before a retry, an `input.fill` refused as unreachable) could
//! never replay or export as a passing test, and the failure blamed a
//! step that behaved identically. A step that was refused and now
//! succeeds diverges too. The stylesheet is checked with the rest of the
//! header. [`Recording::export_test`] asserts every step's reply as
//! recorded — the error code, or no error and the recorded `handled` —
//! and ends on the recorded `ui.getTree`'s [`digest`].
//!
//! Until then a replay discarded every reply (`let _ =`), `check` took no
//! stylesheet although this doc listed it, and an export emitted `let _ =`
//! per step and a placeholder comment where its assertion belonged — so a
//! corrupted recording replayed `Ok`, a mismatched sheet replayed `Ok`,
//! and an export clicking a selector that no longer existed compiled and
//! passed (R13-F6, `tests/session_replay_fails.rs`).

use serde_json::{json, Value};

/// What a replay host must match for a recording to mean anything.
#[derive(Clone, Debug, PartialEq)]
pub struct Header {
    pub width: u32,
    pub height: u32,
    /// An author-chosen name for the stylesheet in force. Not the rules
    /// themselves: they are code, and a recording that carried them
    /// would be asserting on a copy rather than on the app.
    pub stylesheet: String,
    /// Which measurer laid the session out — `"block"` for the
    /// deterministic stand-in, a face name for a real stack.
    pub measurer: String,
    /// The palette in force when the recording began, by the name
    /// `app.setPalette` takes (`"light"`, `"dark"`, a program's own) —
    /// M99/T99.6. Looks resolve against it, so a host under another is a
    /// different starting state; a palette changed during the session is
    /// a recorded step.
    pub palette: String,
    /// The frame the recording began on. Non-zero means the host was
    /// already driven, and a fresh replay cannot reproduce it.
    pub start_frame: u64,
}

impl Header {
    pub fn to_json(&self) -> Value {
        json!({
            "width": self.width,
            "height": self.height,
            "stylesheet": self.stylesheet,
            "measurer": self.measurer,
            "palette": self.palette,
            "start_frame": self.start_frame,
        })
    }
}

/// What a step's reply said — M48/T48.10: enough to know whether a
/// replay did the same thing, and nothing an app's timing changes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct Outcome {
    /// The reply's `handled`, when the method reports one.
    pub handled: Option<bool>,
    /// The error code, when the step failed.
    pub error: Option<i64>,
}

impl Outcome {
    /// Summarise a JSON-RPC reply.
    pub fn of(reply: &Value) -> Self {
        Outcome {
            handled: reply.get("result").and_then(|r| r.get("handled")).and_then(Value::as_bool),
            error: reply.get("error").and_then(|e| e.get("code")).and_then(Value::as_i64),
        }
    }
}

impl core::fmt::Display for Outcome {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match (self.error, self.handled) {
            (Some(c), _) => write!(f, "error {c}"),
            (None, Some(h)) => write!(f, "handled {h}"),
            (None, None) => write!(f, "ok"),
        }
    }
}

/// A recorded session: a header and the `input.*` calls that followed,
/// each with what its reply said.
#[derive(Clone, Debug)]
pub struct Recording {
    pub header: Header,
    pub calls: Vec<(String, Value)>,
    /// One per call: what the recorded reply said (M48/T48.10).
    pub outcomes: Vec<Outcome>,
}

/// Why a recording cannot be replayed here, or did not replay.
#[derive(Debug, PartialEq)]
pub enum ReplayError {
    /// The host does not match the header. Never a diff — a session
    /// replayed against different geometry produces clicks that land
    /// somewhere else, and a *passing* run would be worse than a
    /// failing one.
    Mismatch { field: &'static str, recorded: String, host: String },
    /// The recording began mid-session and a fresh host cannot
    /// reproduce its starting state.
    NotFromStart(u64),
    /// Step `step` (1-based) did not do what it did when recorded: its
    /// error code or its `handled` differs — M48/T48.10; the error code is
    /// compared, not only its presence, since M96/T96.16 (R-j-agent-2).
    Diverged { step: usize, method: String, recorded: Outcome, got: Outcome },
    /// Step `step` (1-based) is the window's (`app.close`, `app.quit`):
    /// it means nothing on the host a replay runs against — M99/T99.6.
    WindowOnly { step: usize, method: String },
}

impl core::fmt::Display for ReplayError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            ReplayError::Mismatch { field, recorded, host } => write!(
                f,
                "recording was made with {field} = {recorded}, replay host has {host}: a click \
                 would land somewhere else, so this is refused rather than diffed"
            ),
            ReplayError::NotFromStart(n) => write!(
                f,
                "recording starts at frame {n}, not 0 — a fresh host cannot reproduce the state \
                 it began from; record from construction"
            ),
            ReplayError::Diverged { step, method, recorded, got } => write!(
                f,
                "step {step} (`{method}`) diverged: recorded {recorded}, replay {got}"
            ),
            ReplayError::WindowOnly { step, method } => write!(
                f,
                "step {step} (`{method}`) is the window's, and a replay runs against a host: refused, \
                 not run"
            ),
        }
    }
}

/// A stable 64-bit digest of a JSON value (FNV-1a over its text) — what
/// an exported test compares its final `ui.getTree` against.
pub fn digest(v: &Value) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in v.to_string().bytes() {
        h = (h ^ b as u64).wrapping_mul(0x0000_0100_0000_01b3);
    }
    h
}

impl Header {
    /// Check a host against this header — M48/T48.10 added the
    /// stylesheet, which the module doc had always listed.
    ///
    /// M99/T99.6 added the palette, which the session started under.
    pub fn check(&self, width: u32, height: u32, stylesheet: &str, measurer: &str, palette: &str) -> Result<(), ReplayError> {
        if self.palette != palette {
            return Err(ReplayError::Mismatch {
                field: "palette",
                recorded: self.palette.clone(),
                host: palette.to_owned(),
            });
        }
        if self.start_frame != 0 {
            return Err(ReplayError::NotFromStart(self.start_frame));
        }
        if (self.width, self.height) != (width, height) {
            return Err(ReplayError::Mismatch {
                field: "viewport",
                recorded: format!("{}x{}", self.width, self.height),
                host: format!("{width}x{height}"),
            });
        }
        if self.stylesheet != stylesheet {
            return Err(ReplayError::Mismatch {
                field: "stylesheet",
                recorded: self.stylesheet.clone(),
                host: stylesheet.to_owned(),
            });
        }
        if self.measurer != measurer {
            return Err(ReplayError::Mismatch {
                field: "measurer",
                recorded: self.measurer.clone(),
                host: measurer.to_owned(),
            });
        }
        Ok(())
    }
}

/// **What a recorded step is on a host** — M100/T100.36
/// (R-o-agent-reload-macros-4): the one answer [`Recording::replay`] and
/// [`Recording::export_fn`] both take, so the two cannot treat a class
/// differently. Matched without a `_` arm, so a new
/// [`MethodClass`](crate::MethodClass) is a compile error here until it is
/// decided.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OnHost {
    /// Dispatched, and its outcome compared with the recorded one.
    Run,
    /// The window's: refused by name ([`ReplayError::WindowOnly`]), and
    /// nothing after it runs.
    WindowOnly,
}

/// The [`OnHost`] of a recorded `method`. A name the table does not hold
/// runs, so its refusal (METHOD_NOT_FOUND, recorded) is compared as any
/// refusal is; [`Recording::note`] keeps none.
pub fn on_host(method: &str) -> OnHost {
    use crate::MethodClass;
    match crate::method_class(method) {
        None | Some(MethodClass::Query) | Some(MethodClass::Step) => OnHost::Run,
        Some(MethodClass::WindowQuery) | Some(MethodClass::WindowStep) => OnHost::WindowOnly,
    }
}

impl Recording {
    pub fn new(header: Header) -> Self {
        Recording { header, calls: Vec::new(), outcomes: Vec::new() }
    }

    /// Note one dispatched call and its reply. **Every step is kept**:
    /// a method [`METHODS`](crate::METHODS) classes as a step, the
    /// window's included (M99/T99.6, R-n-agent-6). Queries do not change
    /// state, and a replay that re-ran them would be asserting on the
    /// recorder's answers rather than the app's. It kept `input.*` only,
    /// so a session that set the dark palette before its clicks replayed
    /// under the host's default. A name the table does not hold is not
    /// kept: the agent refused it, and it changed nothing.
    pub fn note(&mut self, method: &str, params: &Value, reply: &Value) {
        if matches!(crate::method_class(method), Some(crate::MethodClass::Step | crate::MethodClass::WindowStep)) {
            self.calls.push((method.to_owned(), params.clone()));
            self.outcomes.push(Outcome::of(reply));
        }
    }

    pub fn len(&self) -> usize {
        self.calls.len()
    }

    pub fn is_empty(&self) -> bool {
        self.calls.is_empty()
    }

    /// Check a host against the header before replaying against it.
    pub fn check(&self, width: u32, height: u32, stylesheet: &str, measurer: &str, palette: &str) -> Result<(), ReplayError> {
        self.header.check(width, height, stylesheet, measurer, palette)
    }

    /// Replay every step against `host`, stopping at the first that
    /// diverges — answers a different error code, or a different
    /// `handled`, than it was recorded with. A step that was refused when
    /// recorded and is refused with the same code now replays green
    /// (M96/T96.16, R-j-agent-2).
    // The five header fields, one each, as `check` takes them (M99/T99.6
    // added the palette).
    #[allow(clippy::too_many_arguments)]
    pub fn replay(
        &self,
        agent: &crate::Agent,
        host: &mut dyn crate::AgentHost,
        width: u32,
        height: u32,
        stylesheet: &str,
        measurer: &str,
        palette: &str,
    ) -> Result<(), ReplayError> {
        self.check(width, height, stylesheet, measurer, palette)?;
        for (i, (method, params)) in self.calls.iter().enumerate() {
            // A window's step (closing it, ending the process) has no
            // meaning on a host: refused by name, not run (M99/T99.6).
            match on_host(method) {
                OnHost::Run => {}
                OnHost::WindowOnly => return Err(ReplayError::WindowOnly { step: i + 1, method: method.clone() }),
            }
            let req = json!({
                "jsonrpc": "2.0", "id": i + 1, "method": method, "params": params,
            });
            let got = Outcome::of(&agent.dispatch_input(host, &req));
            let recorded = self.outcomes.get(i).copied().unwrap_or_default();
            if got != recorded {
                return Err(ReplayError::Diverged { step: i + 1, method: method.clone(), recorded, got });
            }
        }
        Ok(())
    }

    /// The session as a runnable Rust test: [`Recording::export_fn`]
    /// under `#[test]`.
    ///
    /// Generated source rather than a data file, so it compiles: if the
    /// recording refers to a selector that no longer exists, the failure
    /// is a compile-or-assert in the repository rather than a file
    /// nobody runs. That is the difference between a script and a log.
    ///
    /// `final_tree` is `ui.getTree`'s `result` at the end of the recorded
    /// session; the test ends by comparing its own against its
    /// [`digest`]. `host_expr` must evaluate to a host implementing
    /// `AgentHost`; `host_props` to `(width, height, stylesheet,
    /// measurer, palette)` for that host, which the header is checked against.
    pub fn export_test(&self, fn_name: &str, host_expr: &str, host_props: &str, final_tree: &Value) -> String {
        format!("#[test]\n{}", self.export_fn(fn_name, host_expr, host_props, final_tree))
    }

    /// The body of [`Recording::export_test`] as a plain `fn` — so a test
    /// can include an export and run it where it must panic.
    ///
    /// A window's step ([`OnHost::WindowOnly`]) ends it with a `panic!`
    /// naming the step and [`ReplayError::WindowOnly`], as [`Recording::replay`]
    /// refuses it (M100/T100.36).
    ///
    /// Every recorded value is written as a Rust literal, not as JSON
    /// text, so any recorded string or number compiles (R-h-close-37;
    /// `tests/session_replay_fails.rs` includes an export of every C0
    /// control and an integer past `i32`).
    pub fn export_fn(&self, fn_name: &str, host_expr: &str, host_props: &str, final_tree: &Value) -> String {
        let h = &self.header;
        let mut out = String::new();
        out.push_str("// Generated by `Recording::export_test`. Re-record rather than edit.\n");
        out.push_str(&format!(
            "//\n// Recorded at {}x{}, stylesheet {:?}, measurer {:?}, palette {:?}.\n\
             // A host that does not match refuses to replay — see\n\
             // `fulgurite_agent::session`.\n",
            h.width, h.height, h.stylesheet, h.measurer, h.palette
        ));
        out.push_str(&format!("pub fn {fn_name}() {{\n"));
        out.push_str(&format!(
            "    let header = fulgurite_agent::session::Header {{ width: {}, height: {}, \
             stylesheet: {:?}.into(), measurer: {:?}.into(), palette: {:?}.into(), start_frame: {} }};\n",
            h.width, h.height, h.stylesheet, h.measurer, h.palette, h.start_frame
        ));
        out.push_str(&format!("    let (w, hgt, sheet, measurer, palette) = {host_props};\n"));
        out.push_str("    header.check(w, hgt, sheet, measurer, palette).expect(\"the host does not match the recording\");\n");
        out.push_str(&format!("    let mut host = {host_expr};\n"));
        out.push_str("    let agent = fulgurite_agent::Agent::new();\n");
        for (k, (method, params)) in self.calls.iter().enumerate() {
            let step = k + 1;
            // **A window's step ends the export with replay's refusal**
            // (M100/T100.36): it wrote the step as an ordinary one, so the
            // test failed as "failed" against METHOD_NOT_FOUND where
            // `replay` refuses it by name. Nothing after it is written, as
            // nothing after it replays.
            match on_host(method) {
                OnHost::Run => {}
                OnHost::WindowOnly => {
                    out.push_str("    let _ = (&mut host, &agent);\n");
                    out.push_str(&format!(
                        "    panic!(\"step {step} (`{{}}`) is the window's: a host cannot run it (ReplayError::WindowOnly); \
                         re-record without it\", {method:?});\n}}\n"
                    ));
                    return out;
                }
            }
            let o = self.outcomes.get(k).copied().unwrap_or_default();
            let mut p = String::new();
            rust_json(params, &mut p);
            out.push_str(&format!(
                "    let r = agent.dispatch_input(&mut host, &serde_json::json!({{\n        \
                 \"jsonrpc\": \"2.0\", \"id\": {step}, \"method\": {method:?}, \"params\": {p}\n    }}));\n"
            ));
            // The method is an argument, not part of the format string: a
            // recorded name holding `{` or `"` must not become format
            // syntax or end the literal.
            // A step refused when recorded is asserted refused the same
            // way (M96/T96.16, R-j-agent-2); every other step, unrefused.
            if let Some(code) = o.error {
                out.push_str(&format!(
                    "    assert_eq!(r[\"error\"][\"code\"], {code}, \"step {step} (`{{}}`) was refused with {code} when recorded: {{r}}\", {method:?});\n"
                ));
                continue;
            }
            out.push_str(&format!(
                "    assert!(r.get(\"error\").is_none(), \"step {step} (`{{}}`) failed: {{r}}\", {method:?});\n"
            ));
            if let Some(hd) = o.handled {
                out.push_str(&format!(
                    "    assert_eq!(r[\"result\"][\"handled\"], {hd}, \"step {step} (`{{}}`): handled\", {method:?});\n"
                ));
            }
        }
        out.push_str(
            "    let tree = agent.dispatch_input(&mut host, &serde_json::json!({\"jsonrpc\": \"2.0\", \
             \"id\": 0, \"method\": \"ui.getTree\"}));\n",
        );
        out.push_str(&format!(
            "    assert_eq!(fulgurite_agent::session::digest(&tree[\"result\"]), {:#x}, \
             \"the final tree differs from the recorded one\");\n",
            digest(final_tree)
        ));
        out.push_str("}\n");
        out
    }
}

/// `v` as tokens `serde_json::json!` reads back as `v` (M94/T94.24,
/// R-h-close-37). JSON's own text is not that: serde_json writes U+0008 as
/// `\b`, U+000C as `\f` and other C0 controls as `\u00XX`, which rustc
/// refuses, and an integer past `i32` is an untyped literal `json!`
/// overflows. So every string is a Rust literal (`{:?}` of the `str`), an
/// integer outside `i32` carries its type's suffix, and a float is written
/// by its `Debug`, which always reads as an `f64` literal (`199.0`, `1e300`). A value inside `i32`
/// and a string with nothing to escape read exactly as compact JSON.
fn rust_json(v: &Value, out: &mut String) {
    use core::fmt::Write;
    match v {
        Value::Null => out.push_str("null"),
        Value::Bool(b) => {
            let _ = write!(out, "{b}");
        }
        Value::Number(n) => {
            if let Some(i) = n.as_i64() {
                if i32::try_from(i).is_ok() {
                    let _ = write!(out, "{i}");
                } else {
                    let _ = write!(out, "{i}i64");
                }
            } else if let Some(u) = n.as_u64() {
                let _ = write!(out, "{u}u64");
            } else {
                let _ = write!(out, "{:?}", n.as_f64().unwrap_or(0.0));
            }
        }
        Value::String(t) => {
            let _ = write!(out, "{t:?}");
        }
        Value::Array(a) => {
            out.push('[');
            for (i, e) in a.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                rust_json(e, out);
            }
            out.push(']');
        }
        Value::Object(m) => {
            out.push('{');
            for (i, (k, e)) in m.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                let _ = write!(out, "{k:?}:");
                rust_json(e, out);
            }
            out.push('}');
        }
    }
}
