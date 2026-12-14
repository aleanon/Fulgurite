//! `fulgurite-agent` — the JSON-RPC 2.0 agent protocol (parity plan
//! P0/P1, `docs/plan-agent-parity.md`).
//!
//! Mirrors `lumen-agent`'s envelope and method vocabulary where the
//! semantics coincide, so agent tooling transfers. Dispatch is
//! in-process; the socket every live endpoint serves it on is
//! [`transport`] (M39), newline-delimited JSON over TCP, which ends a
//! connection on any line that is not a JSON object. Queries run over an
//! already-laid-out tree, and `input.*` goes through the host's one
//! queue.
//!
//! **The envelope is validated at dispatch** (M39/T39.4): a request is
//! an object with `jsonrpc: "2.0"`, an `id` (string, number or null), a
//! string `method`, and `params` absent or an object — anything else is
//! `-32600`, so a batch and a notification are refused rather than run.
//! A coordinate must be finite and within ±1e7, or it is `-32602`.
//!
//! Selector grammar (space-separated terms, all must match):
//! - `#save`        author id (`#[widget_id("save")]`)
//! - `label`        widget kind name; one no node in the tree carries is
//!   `-32602`, naming the kinds there are (M95/T95.18)
//! - `~text`        the text it shows contains "text" (value *or* label)
//! - `~=text`       the text it shows is "text", trimmed
//! - `~"a b"`, `~="a b"` the same, for a text holding spaces: a quote
//!   runs to the next unescaped `"`, with `\"` and `\\` inside
//!   (M95/T95.18)
//! - `#a > #b`     the `#b` **inside** `#a`; a part id need only be
//!   unique within its owner (M27/T27.0). **Both sides are required**:
//!   `#a >` and `> #b` are `-32602` (M39/T39.6)
//! - `@app.rs:42`   source provenance (file suffix, optional line)
//! - `7`            table index
//!
//! `ui.explain` answers the question those selectors are usually asked
//! in service of — "I clicked it and nothing happened" — by running the
//! real hit test rather than by describing the tree.
//!
//! **A pointer method by selector says where its press landed**
//! (M95/T95.18, R-i-agent-1): `hit` names the node the host's hit test
//! ([`AgentHost::hit_at`]) puts the point on, and `reached` whether that
//! is the node the selector named or inside it. `handled` alone answered
//! `true` when a control drawn over the named one took the press.
//!
//! Resolution errors teach (Lumen's ergonomic, adopted): not-found
//! carries the nearest misses, ambiguity carries the candidates.
//! A repeater's rows are selectable too: `~text` matches the node a row
//! publishes, and `#list > %3` names a row by index (M24/T24.4). The
//! terms that read the const table — `#id`, a kind, `@file:line`, an
//! index — match the row's template only.
//!
//! **The method set** is what `Agent::dispatch` and
//! `Agent::dispatch_input` answer, plus the window's own `app.quit`,
//! `app.reloads`, `app.presents` and `app.fonts` (`fulgurite-winit`'s
//! `answer_agent`);
//! `scripts/check_agent_methods.sh` holds the skill and the book to it
//! (M48/T48.14).
#![forbid(unsafe_code)]

use fulgurite::desc::{NodeDesc, NodeState};
use fulgurite::event::{Event, Key};
use fulgurite::hit::Hit;
use fulgurite::observe::{self, accesskit};
use fulgurite::widget::Node;
use fulgurite::{pass, Widget};
use serde_json::{json, Map, Value};

mod audit;
/// M12/T12.1: the locator and expectation API application tests use.
pub mod harness;
mod journal;
pub mod png;
pub mod session;
pub mod trace;
/// M39: the one socket every agent endpoint serves through.
pub mod transport;

use audit::Auditor;
use journal::{Coalesced, Journal};

/// A laid-out tree, borrowed for one dispatch.
///
/// The widget itself plus its structural table and layout output — no
/// base pointer and no kind list, since traversal recurses
/// (`docs/results-traversal.md`).
#[derive(Clone, Copy)]
pub struct TreeRef<'a> {
    pub root: &'a dyn Node,
    pub table: &'a [NodeDesc],
    pub states: &'a [NodeState],
    pub styles: &'a [fulgurite::Style],
    /// The stylesheet in force and what the sheet lint found in it —
    /// M25/T25.2. Empty unless a host supplies them with
    /// [`TreeRef::with_sheet`]; `ui.lint` reports the findings as
    /// `W1010`.
    pub sheet: &'a [fulgurite::Rule],
    pub sheet_findings: &'a [fulgurite::style::SheetFinding],
    /// One [`Seed`](fulgurite::style::Seed) per table index — the
    /// kind and defaults of the node that *belongs* at each index,
    /// M26/T26.2.
    ///
    /// **Reporting reads kinds from here, never from the instance.** A
    /// node inside an inactive enum variant has no live instance, so
    /// `Node::node(i)` answers with the container standing in for it and
    /// `kind_name` then reports the container's kind for every hidden
    /// node. That is the defect M24/T24.1 fixed in the cascade, and this
    /// is the same fix in the surface next door. `live_nodes` is the one
    /// exception and says why at its own definition.
    ///
    /// Same length as `table`, by construction: both come from `W` in
    /// [`TreeRef::of_root`].
    pub seeds: &'a [fulgurite::style::Seed],
    /// The fill table the frame paints with, resolved — M82/T82.3.
    /// Empty unless a host supplies it with [`TreeRef::with_fills`]
    /// (`Host::fills`). The journal paints leaves into its own list, not
    /// the host's, so without the table a node's `ops::fill` finds no
    /// entry there and a fill change is a change the journal cannot see.
    /// It records from [`TreeMut::as_ref`], which carries
    /// [`TreeMut::fills`]; this view's copy is the dispatch side's.
    pub fills: &'a [fulgurite::style::Fill],
}

/// Which indices `Node::node` actually answers *for*, into `out`.
///
/// `Node::node(i)` answers with the nearest enclosing **container** when
/// `i` falls inside a branch that is not currently laid out — an
/// `Option::None`, an inactive enum variant, a closed `Popup`. That is
/// deliberate: the agent still walks those indices and reports them, so
/// a tree dump names every node whichever variant is showing.
///
/// **But that stand-in must never be painted or probed at `i`.** It lays
/// its own children out from `i` rather than from its own index, so the
/// deeper the hidden node the further past the end of `states` it
/// writes — a release-build panic the first time a real tree put an enum
/// switch near the end of the table (M24/T24.3). Earlier trees escaped
/// by luck: no hidden subtree, or one near enough the start that the
/// overrun stayed in bounds and quietly hashed the wrong node.
///
/// # Why not "zero area"
///
/// Tried first, and wrong. A hidden branch *is* zeroed by `layout`, but
/// so is a leaf that has content and was given no room — which is
/// exactly `W1001`, the lint this crate exists to make possible. Both
/// look identical from the state array, and gating on area turned the
/// invisible-content lint off.
///
/// # What it actually tests — by structure (M48/T48.7)
///
/// A node is a stand-in iff the object `node(i)` returns has a subtree
/// **larger** than the table's subtree at `i`
/// ([`Node::node_count`] against
/// one reverse pass over the table). A stand-in is always an ancestor
/// object, and an ancestor's subtree strictly contains `i`; a live node's
/// object has exactly the table's subtree. That is a fact about the
/// table, not an inference from addresses.
///
/// It replaced an identity rule — "the same address *and* kind as the
/// parent's" — whose rustdoc said its residue "needs a type to contain
/// itself". It did not: `Glass<Glass<Label>>` puts the inner glass at
/// offset 0 of the outer with the same kind, so it and everything under
/// it read as hidden and the journal stopped seeing the label (R13-F5,
/// `tests/nested_wrappers.rs`); `Card<Card<..>>` and
/// `ScrollView<ScrollView<..>>` likewise. A zero-sized first field
/// (`struct Row { s: Spacer }`) shares its parent's address and is live
/// by this rule without a special case: its object's count is its own.
///
/// A part its owner paints itself — a `Picker`'s trigger, whose `node()`
/// is the picker — is a stand-in by this rule too, which is what it is:
/// the owner answers for it (the journal signs such an owner by painting
/// it, `journal.rs`).
///
/// O(n): one `node()` call per index, against `sizes` from
/// [`subtree_sizes`] — which depend on the table alone, so a per-frame
/// caller computes them once per table (`Agent::frame_done` does), and
/// both are scratch it keeps, so a frame allocates nothing (M48/T48.8).
pub fn live_nodes_with(root: &dyn Node, table: &[NodeDesc], sizes: &[u32], out: &mut Vec<bool>) {
    // **The one place that must keep asking the instance** — M26/T26.2.
    // Everything that *reports* a kind reads `TreeRef::seeds`, because a
    // hidden node's instance is its container standing in. Here the
    // stand-in is precisely what is being detected.
    debug_assert_eq!(sizes.len(), table.len(), "sizes are for another table");
    out.clear();
    out.resize(table.len(), true);
    for i in 0..table.len() {
        let own = root.node(i).node_count() == sizes[i] as usize;
        let p = table[i].parent;
        // A stand-in *and* everything under it: the parent's liveness
        // carries down, one pass in table order (parents first).
        out[i] = own && (p == fulgurite::NO_PARENT || out[p as usize]);
    }
}

/// Every node's subtree size in `table`, itself included — M48/T48.7.
///
/// Pre-order: every child follows its parent, so one reverse pass has
/// each node's size complete before it is added to its parent's.
pub fn subtree_sizes(table: &[NodeDesc], sizes: &mut Vec<u32>) {
    sizes.clear();
    sizes.resize(table.len(), 1);
    for i in (1..table.len()).rev() {
        let p = table[i].parent;
        if p != fulgurite::NO_PARENT {
            sizes[p as usize] += sizes[i];
        }
    }
}

/// [`live_nodes_with`] with its own scratch — for a one-off caller (a
/// test, a probe). The per-frame callers share `Agent`'s.
pub fn live_nodes(root: &dyn Node, table: &[NodeDesc], out: &mut Vec<bool>) {
    let mut sizes = Vec::new();
    subtree_sizes(table, &mut sizes);
    live_nodes_with(root, table, &sizes, out);
}

impl<'a> TreeRef<'a> {
    pub fn of_root<W: Widget>(
        root: &'a W,
        styles: &'a [fulgurite::Style],
        states: &'a [NodeState],
    ) -> Self {
        TreeRef {
            root,
            table: W::SUB_TABLE,
            states,
            styles,
            sheet: &[],
            sheet_findings: &[],
            seeds: W::SEEDS,
            fills: &[],
        }
    }

    /// The same view, carrying the stylesheet in force and its lint
    /// findings (M25/T25.2) — what `fulgurite_shell::Host::stylesheet`
    /// and `Host::sheet_findings` return.
    pub fn with_sheet(
        mut self,
        sheet: &'a [fulgurite::Rule],
        findings: &'a [fulgurite::style::SheetFinding],
    ) -> Self {
        self.sheet = sheet;
        self.sheet_findings = findings;
        self
    }

    /// The same view, carrying the frame's resolved fill table —
    /// M82/T82.3, what `fulgurite_shell::Host::fills` returns. The
    /// journal paints with it, so a leaf's fill is in its signature and a
    /// container's resolved entry is folded into its own.
    pub fn with_fills(mut self, fills: &'a [fulgurite::style::Fill]) -> Self {
        self.fills = fills;
        self
    }
}

/// The same view at a frame boundary, where the host owns the tree
/// mutably. The audit's intrinsic probe needs it: measuring what a node
/// *wants* to be means calling `layout`, which takes `&mut self`.
pub struct TreeMut<'a> {
    pub root: &'a mut dyn Node,
    pub table: &'a [NodeDesc],
    pub states: &'a [NodeState],
    pub styles: &'a [fulgurite::Style],
    /// As [`TreeRef::seeds`] — M26/T26.2.
    pub seeds: &'a [fulgurite::style::Seed],
    /// As [`TreeRef::fills`] — M82/T82.3. The journal records from
    /// [`TreeMut::as_ref`], so this, not the dispatch view's, is the table
    /// a frame's signatures are painted with.
    pub fills: &'a [fulgurite::style::Fill],
    /// **The focus ring this frame drew** — M99/T99.2 (R-n-agent-2,
    /// `fulgurite::driver::focus_ring_of`), or `None` when it drew none.
    /// The host paints it after the tree, from its input, overlays and
    /// palette, none of which this view carries, so it is handed in: the
    /// journal reports a change of it as a `"focusRing"` entry and damages
    /// its old and new rects. **Not optional to pass**: a host that drew a
    /// ring and passed `None` would report a frame whose ring moved as
    /// unchanged, which is the defect this field closes.
    pub ring: Option<fulgurite::driver::FocusRing>,
}

impl<'a> TreeMut<'a> {
    /// The view over `root`, with the ring the frame drew (see
    /// [`TreeMut::ring`]): `fulgurite::driver::focus_ring_of`'s answer for
    /// a host that paints one, and `None` for one that paints no ring.
    pub fn of_root<W: Widget>(
        root: &'a mut W,
        styles: &'a [fulgurite::Style],
        states: &'a [NodeState],
        ring: Option<fulgurite::driver::FocusRing>,
    ) -> Self {
        TreeMut { root, table: W::SUB_TABLE, states, styles, seeds: W::SEEDS, fills: &[], ring }
    }

    /// The same view, carrying the frame's resolved fill table —
    /// M82/T82.3 ([`TreeRef::with_fills`]).
    pub fn with_fills(mut self, fills: &'a [fulgurite::style::Fill]) -> Self {
        self.fills = fills;
        self
    }

    pub fn as_ref(&self) -> TreeRef<'_> {
        TreeRef {
            root: &*self.root,
            table: self.table,
            states: self.states,
            styles: self.styles,
            sheet: &[],
            sheet_findings: &[],
            seeds: self.seeds,
            fills: self.fills,
        }
    }
}

/// Per-session agent state: frame counter, frame timings, and the
/// change journal (P2), all fed by the host at each frame boundary.
pub struct Agent {
    pub frame: u64,
    /// **This agent's session**, drawn at random by [`Agent::new`] —
    /// M95/T95.18 (R-i-agent-4). Every reply that names a journal frame
    /// names it too (`session`, 16 hex digits), and a cursor handed back
    /// with another session's is answered as a reset: frame numbers
    /// restart with each session, so a number alone cannot say whose
    /// journal it indexes.
    session: u64,
    /// The last `PERF_RING` frames' timings, oldest overwritten. Sized
    /// once in `new`; `frame_done` never grows it.
    perf: Vec<FrameTiming>,
    perf_next: usize,
    journal: Journal,
    auditor: Auditor,
    /// Scratch the journal and the auditor share — M48/T48.8 (R14-F4):
    /// which nodes `node()` answers for, and the table's subtree sizes,
    /// computed once per table (`sized_for`). Each allocated per call
    /// until then — 4.04 allocations per `frame_done` against a
    /// documented zero (`tests/alloc_frame_done.rs`).
    live: Vec<bool>,
    sizes: Vec<u32>,
    sized_for: (usize, usize),
}

/// Frames `app.perf` summarises. Two seconds at 60 Hz: enough for a
/// p95 that means something, small enough to copy and sort per query.
const PERF_RING: usize = 128;

/// Where one frame's time went, as the host measured it. All in
/// nanoseconds; **a host that did not measure a stage reports `None`**,
/// which `app.perf` answers as `null` — never `0`, which a budget check
/// passes (M48/T48.3, R13-F2: every turnkey window reported zeros for
/// every stage, and `scripts/ui_check.py`'s budgets passed on them).
/// `input_latency_ns` is `None` for a frame that consumed no input.
///
/// `input_latency_ns` is the number a person feels: from the oldest
/// input this frame consumed arriving at the shell to the frame that
/// shows its effect being presented. Layout and paint are microseconds
/// here; the first live tally still took most of a second to react,
/// and no field the agent then had could see why
/// (`docs/results-frame-cost.md`).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct FrameTiming {
    pub layout_ns: Option<u64>,
    pub paint_ns: Option<u64>,
    /// Display list to pixels.
    pub render_ns: Option<u64>,
    /// Pixels to the surface.
    pub present_ns: Option<u64>,
    /// The whole redraw, input drain to presented.
    pub frame_ns: Option<u64>,
    pub input_latency_ns: Option<u64>,
    /// Pixels the frame actually redrew — the area of the damage
    /// regions, or the viewport when everything was redrawn, in
    /// **physical** pixels (M40/T40.1; before it, logical rects counted
    /// as physical, short by the scale squared). Not comparable with
    /// `ui.lastDamage`, which is the journal's, in logical pixels.
    /// `None` from a host that renders whole frames and does not track
    /// damage.
    ///
    /// Here because "why is this frame slow" is answered by *how much*
    /// was drawn far more often than by which stage drew it, and a
    /// partial-redraw path that has quietly degraded to full frames is
    /// otherwise invisible: every stage still looks reasonable.
    pub damaged_px: Option<u64>,
    /// The renderer's **running** count of frames drawn with glyphs or
    /// images missing because an atlas could not hold them — the GPU
    /// backend's `AtlasStats::give_ups` (M51/T51.1, R9-F1). Not a
    /// per-frame stage, so `app.perf` reports it once, as
    /// `atlas_give_ups` beside `last`, from the newest frame that carried
    /// one. `None` from the software canvas, which has no atlas; a
    /// non-zero value means a frame was shown with text missing.
    pub atlas_give_ups: Option<u64>,
}

impl FrameTiming {
    /// Layout and paint only — what a headless host can measure.
    pub fn passes(layout_ns: u64, paint_ns: u64) -> Self {
        FrameTiming { layout_ns: Some(layout_ns), paint_ns: Some(paint_ns), ..Default::default() }
    }

    fn json(&self) -> Value {
        json!({
            "layout_ns": self.layout_ns,
            "paint_ns": self.paint_ns,
            "render_ns": self.render_ns,
            "present_ns": self.present_ns,
            "frame_ns": self.frame_ns,
            "input_latency_ns": self.input_latency_ns,
            "damaged_px": self.damaged_px,
            "atlas_give_ups": self.atlas_give_ups,
        })
    }
}

impl Default for Agent {
    fn default() -> Self {
        Self::new()
    }
}

const NOT_FOUND: i64 = -32001;
const AMBIGUOUS: i64 = -32002;
const INVALID_PARAMS: i64 = -32602;

/// Longest string `input.type` will turn into queued events in one call.
///
/// Generous for anything a person would type or paste, and small enough
/// that the queue cannot be used to exhaust the host's memory. See the
/// method for why this exists.
const MAX_TYPE_CHARS: usize = 4096;

/// How many events an input method queues before it pumps — M44/T44.5.
///
/// Half the host's queue ([`AgentHost::input_capacity`]), and never
/// less than one, so a burst leaves room for whatever the host had
/// queued already. `input.type` and `input.fill` used to queue every
/// character and pump once, into a 64-slot queue: 100 characters left 64
/// in the field and a reply saying 100. It was half of a constant 64
/// until M92/T92.99 made the capacity the program's.
fn input_chunk(host: &dyn AgentHost) -> usize {
    (host.input_capacity() / 2).max(1)
}

/// Queue `events`, pumping every [`input_chunk`] and once at the end.
/// Returns the last frame's number and whether anything took an event.
fn feed(host: &mut dyn AgentHost, events: impl IntoIterator<Item = Event>) -> (u64, bool) {
    let chunk = input_chunk(host);
    let mut handled = false;
    let mut queued = 0;
    for ev in events {
        if queued == chunk {
            handled |= host.pump().1;
            queued = 0;
        }
        host.enqueue(ev);
        queued += 1;
    }
    let (frame, h) = host.pump();
    (frame, handled | h)
}

/// A fill's text as the keys a keyboard would send — M91/T91.87
/// (R-close-9). A line ending — every character
/// [`fulgurite::text::ends_line`] names, `\r\n` as one (M100/T100.8,
/// R-o-agent-reload-macros-1) — is one Enter, pressed and released, as
/// `Host::paste_with` types a paste; everything else is an `Event::Text`.
/// A text area takes a line break only as Enter, so typing `'\n'` as text
/// dropped every break a fill carried, and typing U+2028 as text left the
/// read-back ([`fill_value`]) comparing against a character the field
/// had stored as `\n`.
fn fill_events(text: &str) -> impl Iterator<Item = Event> + '_ {
    let mut chars = text.chars().peekable();
    core::iter::from_fn(move || {
        let ch = chars.next()?;
        // line-break: the predicate decides the break; `'\r'` only pairs a CRLF into one Enter, as every measurer reads it.
        Some(if fulgurite::text::ends_line(ch) {
            if ch == '\r' && chars.peek() == Some(&'\n') {
                chars.next();
            }
            (Event::Key { key: Key::Enter, down: true }, Some(Event::Key { key: Key::Enter, down: false }))
        } else {
            (Event::Text { ch }, None)
        })
    })
    .flat_map(|(a, b)| core::iter::once(a).chain(b))
}

/// The value a fill of `text` leaves in a multi-line field: every line
/// ending [`fulgurite::text::ends_line`] names is one `\n`, `\r\n` too,
/// because each was typed as one Enter.
fn fill_value(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut chars = text.chars().peekable();
    // line-break: the predicate decides the break; `'\r'` only pairs a CRLF into one `\n`, as `fill_events` types it.
    while let Some(ch) = chars.next() {
        if fulgurite::text::ends_line(ch) {
            if ch == '\r' && chars.peek() == Some(&'\n') {
                chars.next();
            }
            out.push('\n');
        } else {
            out.push(ch);
        }
    }
    out
}

/// **Whether the node at main-table index `i` takes a line break** —
/// M100/T100.9 (R-o-agent-reload-macros-2): a multi-line text field, as it
/// publishes itself (`MultilineTextInput`). A single-line field filters a
/// break out of a value and takes an Enter as a submit, so a method that
/// sends text refuses a break into any other node **before it posts
/// anything**, which is `Host::paste_as_typing`'s rule (M94/T94.7).
fn takes_breaks(ix: &Index<'_>, i: usize) -> bool {
    ix.entries.iter().any(|e| e.idx == Some(i) && e.node.role() == accesskit::Role::MultilineTextInput)
}

/// The refusal [`takes_breaks`] answers no to, one sentence for every
/// method that sends text.
fn no_breaks(method: &str, at: Value) -> (i64, String, Value) {
    (
        INVALID_PARAMS,
        format!(
            "`{method}`'s `text` holds a line break, and the node it would reach takes none (a single-line \
             field drops it and takes Enter as a submit); nothing was sent"
        ),
        json!({ "at": at }),
    )
}

/// How many inputs the host lost between two readings of its drop
/// count, or `None` from a host that cannot say.
fn lost(before: Option<u32>, after: Option<u32>) -> Option<u32> {
    Some(after?.saturating_sub(before?))
}
const METHOD_NOT_FOUND: i64 = -32601;

/// **What each method is** — M99/T99.6 (R-n-agent-6): whether it changes
/// state, and whose it is. A recording keeps every step
/// ([`session::Recording::note`]); a query changes nothing, and replaying
/// one would assert on the recorder's answers rather than the app's.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MethodClass {
    /// Reads the tree, the frame or the host, and changes nothing.
    Query,
    /// Changes the application's or the host's state: a recording keeps it.
    Step,
    /// The window's (`fulgurite-winit` answers it before the session is
    /// asked), and changes nothing. Any other host refuses it by name.
    WindowQuery,
    /// The window's, and changes it (closes it, ends the process). A
    /// recording keeps it, and a replay against a host refuses it by name
    /// ([`session::ReplayError::WindowOnly`]).
    WindowStep,
}

/// **Every method this protocol routes, with its class** — M99/T99.6.
///
/// The one list: [`Agent::dispatch_input`] refuses a name it does not
/// hold, and answers a window's method by name, from it; a recording
/// keeps a method by its class. It was a prefix (`input.*`), so
/// `app.setPalette` and `app.retry` were dropped from every recording.
/// A `match` over `&str` always has a `_` arm and cannot be held
/// exhaustive by the compiler, so `tools/source-index/tests/methods.rs`
/// reads the routers' arms (`Agent::handle`, `Agent::handle_input`,
/// `Agent::dispatch_input`'s comparisons, and the window's
/// `answer_agent`) and holds them equal to this table.
pub const METHODS: &[(&str, MethodClass)] = &[
    ("ui.getTree", MethodClass::Query),
    ("ui.getLayout", MethodClass::Query),
    ("ui.resolve", MethodClass::Query),
    ("ui.explain", MethodClass::Query),
    ("ui.getAppliedStyles", MethodClass::Query),
    ("ui.probe", MethodClass::Query),
    ("ui.probeRegion", MethodClass::Query),
    ("ui.lint", MethodClass::Query),
    ("ui.lastChange", MethodClass::Query),
    ("ui.lastDamage", MethodClass::Query),
    ("ui.waitSettled", MethodClass::Query),
    ("ui.contrast", MethodClass::Query),
    ("ui.screenshot", MethodClass::Query),
    ("ui.regionHash", MethodClass::Query),
    ("app.logs", MethodClass::Query),
    ("app.diagnostics", MethodClass::Query),
    ("app.perf", MethodClass::Query),
    ("app.failure", MethodClass::Query),
    ("app.shadow", MethodClass::Query),
    // Repaints what is already drawn: the frame it asks for is the same.
    ("app.repaintAll", MethodClass::Query),
    ("app.setPalette", MethodClass::Step),
    ("app.retry", MethodClass::Step),
    ("input.click", MethodClass::Step),
    ("input.compose", MethodClass::Step),
    ("input.fill", MethodClass::Step),
    ("input.hover", MethodClass::Step),
    ("input.invokeAction", MethodClass::Step),
    ("input.key", MethodClass::Step),
    ("input.paste", MethodClass::Step),
    ("input.pointerDown", MethodClass::Step),
    ("input.pointerUp", MethodClass::Step),
    ("input.scroll", MethodClass::Step),
    ("input.scrollIntoView", MethodClass::Step),
    ("input.type", MethodClass::Step),
    ("app.windows", MethodClass::WindowQuery),
    ("app.tray", MethodClass::WindowQuery),
    ("app.reloads", MethodClass::WindowQuery),
    ("app.presents", MethodClass::WindowQuery),
    ("app.fonts", MethodClass::WindowQuery),
    ("app.imeArea", MethodClass::WindowQuery),
    ("app.copy", MethodClass::WindowQuery),
    ("app.close", MethodClass::WindowStep),
    ("app.quit", MethodClass::WindowStep),
];

/// **The methods that send text** — M100/T100.9
/// (R-o-agent-reload-macros-2): the [`METHODS`] rows that read a `text`
/// parameter and deliver it to a field. [`MethodClass`] says whether a
/// method changes state, not whether it carries text, so this is the
/// table's text-carrying mark. `tools/source-index/tests/methods.rs`
/// refuses a router arm that reads `text` and is not listed here, and
/// `crates/fulgurite-shell/tests/text_methods.rs` sends every one of them
/// each line break into a single-line and a multi-line field: no Enter
/// reaches the single-line field, the multi-line one stores `\n`.
pub const TEXT_METHODS: &[&str] = &["input.compose", "input.fill", "input.paste", "input.type"];

/// `method`'s class in [`METHODS`], or `None` for a name it does not hold.
pub fn method_class(method: &str) -> Option<MethodClass> {
    METHODS.iter().find(|(m, _)| *m == method).map(|&(_, c)| c)
}
const INVALID_REQUEST: i64 = -32600;

/// Largest coordinate magnitude a method accepts (M39/T39.4). Far past
/// any window, and small enough that an `f32` still resolves a pixel.
const MAX_COORD: f64 = 1e7;

/// **The envelope, validated** — M39/T39.4 (R14-F7). The request's `id`
/// and `method`, or the `-32600` reply that refuses it.
///
/// One function, called first by both [`Agent::dispatch`] and
/// [`Agent::dispatch_input`], so an in-process caller (`TestApp`, a
/// replayed recording) gets the same answer as the socket. Until M39 the
/// method was read as `as_str().unwrap_or("")`, so a batch, a bare number
/// or a non-string method fell through to "unknown method ``", a request
/// with no `id` was executed and answered, and `jsonrpc: "1.0"` was
/// accepted.
///
/// **A request with no `id` is refused, not run silently.** JSON-RPC
/// says a notification gets no reply; a write method that runs and says
/// nothing is the worse surprise, and no client sends one. A batch is
/// refused because its `input.*` steps would run with no frame between
/// them (`docs/plan-agent-transport.md` §2.4).
fn envelope(req: &Value) -> Result<(Value, &str), Value> {
    let refuse = |id: &Value, message: &str| {
        json!({ "jsonrpc": "2.0", "id": id, "error": {
            "code": INVALID_REQUEST, "message": message, "data": Value::Null } })
    };
    let Some(obj) = req.as_object() else {
        return Err(refuse(
            &Value::Null,
            if req.is_array() {
                "batches are not supported: send one request per line"
            } else {
                "a request is a JSON object"
            },
        ));
    };
    // An id of the wrong type is not echoed: it is not an id.
    let id = match obj.get("id") {
        Some(v @ (Value::String(_) | Value::Number(_) | Value::Null)) => Some(v.clone()),
        Some(_) => return Err(refuse(&Value::Null, "`id` must be a string, a number or null")),
        None => None,
    };
    let shown = id.clone().unwrap_or(Value::Null);
    if obj.get("jsonrpc").and_then(Value::as_str) != Some("2.0") {
        return Err(refuse(&shown, "`jsonrpc` must be \"2.0\""));
    }
    let Some(id) = id else {
        return Err(refuse(&shown, "a request needs an `id`: notifications are not supported"));
    };
    let Some(method) = obj.get("method").and_then(Value::as_str) else {
        return Err(refuse(&id, "`method` must be a string"));
    };
    if !matches!(obj.get("params"), None | Some(Value::Object(_))) {
        return Err(refuse(&id, "`params` must be an object when present"));
    }
    Ok((id, method))
}

/// A coordinate, **finite and within [`MAX_COORD`]** — M39/T39.4. Four
/// sites cast `as f32` with no check, so `x: 1e300` was a success
/// answered `at: [null, null]`.
fn coord(v: f64, key: &str) -> Result<f32, (i64, String, Value)> {
    if v.is_finite() && v.abs() <= MAX_COORD {
        Ok(v as f32)
    } else {
        Err((INVALID_PARAMS, format!("`{key}` must be a finite number within ±1e7, got {v}"), Value::Null))
    }
}

type RpcResult = Result<Value, (i64, String, Value)>;

/// A session id no other agent is likely to hold: `std`'s random hash
/// keys, which each `RandomState` draws afresh (seeded per thread from
/// the OS, then stepped). Not a counter: a hot-reloaded library carries
/// its own copy of every static, so a counter would restart with it and
/// name the new session as the old one.
fn new_session() -> u64 {
    use std::hash::{BuildHasher, Hasher};
    let mut h = std::collections::hash_map::RandomState::new().build_hasher();
    h.write_u64(0x6a09_e667_f3bc_c908);
    h.finish()
}

impl Agent {
    pub fn new() -> Self {
        Agent {
            frame: 0,
            session: new_session(),
            perf: Vec::with_capacity(PERF_RING),
            perf_next: 0,
            journal: Journal::default(),
            auditor: Auditor::default(),
            live: Vec::new(),
            sizes: Vec::new(),
            sized_for: (0, usize::MAX),
        }
    }

    /// Measure text the way the host does. The ambient audit's
    /// intrinsic-size probe uses this; left at the block stand-in, a
    /// host laying out with a real face gets truncation findings for
    /// labels that fit.
    pub fn set_text_measure(&mut self, measure: Box<dyn fulgurite::TextMeasure>) {
        self.auditor.measure = measure;
    }

    /// **The host's row density** — M92/T92.56: the audit's probe lays a
    /// leaf out again to restore what it disturbed, and a widget keeps its
    /// row extent from layout, so the probe must lay out at the density
    /// the frame did or it leaves desktop rows behind it. The host calls
    /// this before each frame it records; `1.0` until then.
    pub fn set_density(&mut self, density: f32) {
        self.auditor.density = density;
    }

    /// **The host's palette in force** — M64/T64.12: a widget may read a
    /// palette role at layout for its paint (`Selectable`'s highlight is
    /// the `selection` role), so the audit's probe lays a leaf out again
    /// under the frame's palette, as it does at the frame's density. The
    /// host calls this before each frame it records; `Palette::LIGHT`
    /// until then.
    pub fn set_palette(&mut self, palette: fulgurite::style::Palette) {
        self.auditor.palette = palette;
    }

    /// The most recent frame's timings.
    pub fn last_timing(&self) -> FrameTiming {
        if self.perf.is_empty() {
            return FrameTiming::default();
        }
        self.perf[(self.perf_next + self.perf.len() - 1) % self.perf.len()]
    }

    /// **The frame an `input.*` reply names** — M48/T48.1 (R13-F3,
    /// `docs/plan-agent-truth.md` §2.1): the first journal frame that
    /// includes the input, `self.frame + 1`, because the journal records
    /// the frame the host draws after the pump the reply ran.
    ///
    /// It was the host's own counter, which moves twice per input in a
    /// window — once for the pump inside the RPC and once for the redraw
    /// after it — while this one moves once per `frame_done`. The two
    /// drifted apart on every click after the first, and
    /// `since = reply.frame - 1` found nothing (`tests/agent_frames.rs`
    /// in the shell). Only this counter means anything to `since`; the
    /// host's number stays in the reply as `host_frame`, for debugging.
    /// Two inputs answered before one redraw both name the same frame,
    /// correctly: both land in it.
    pub fn reply_frame(&self) -> u64 {
        self.frame + 1
    }

    /// `app.perf`: the last frame, and p50/p95/max over the ring — the
    /// summary a latency budget is checked against — plus
    /// `atlas_give_ups`, the renderer's running count from the newest
    /// frame that carried one (M51/T51.1; see
    /// [`FrameTiming::atlas_give_ups`]).
    fn perf(&self, params: &Value) -> RpcResult {
        // An empty window is `null`, not 0: a stage nothing measured
        // must not read as a stage that took no time (M48/T48.3).
        fn pct(sorted: &[u64], p: f64) -> Option<u64> {
            if sorted.is_empty() {
                return None;
            }
            Some(sorted[((sorted.len() - 1) as f64 * p).round() as usize])
        }
        type Get = fn(&FrameTiming) -> Option<u64>;
        let mut summary = Map::new();
        let fields: [(&str, Get); 7] = [
            ("layout_ns", |t| t.layout_ns),
            ("paint_ns", |t| t.paint_ns),
            ("render_ns", |t| t.render_ns),
            ("present_ns", |t| t.present_ns),
            ("frame_ns", |t| t.frame_ns),
            ("input_latency_ns", |t| t.input_latency_ns),
            ("damaged_px", |t| t.damaged_px),
        ];
        for (name, get) in fields {
            let mut v: Vec<u64> = self.perf.iter().filter_map(get).collect();
            v.sort_unstable();
            summary.insert(
                name.into(),
                json!({
                    "p50": pct(&v, 0.5),
                    "p95": pct(&v, 0.95),
                    "max": v.last().copied(),
                    "n": v.len(),
                }),
            );
        }
        let mut out = json!({
            "frame": self.frame,
            "last": self.last_timing().json(),
            "window": summary,
            "samples": self.perf.len(),
            // A running count, so the newest frame that has one is the
            // answer; `null` when no frame came from a renderer with an
            // atlas (M51/T51.1).
            "atlas_give_ups": self.perf.iter().rev().find_map(|t| t.atlas_give_ups),
        });
        // `since`: what the surface presented over the journal frames
        // after it — M48/T48.4. The drive asks this of an action's frames
        // and prints it beside the journal's own (logical) damage, which
        // is a different quantity (M40 §2.1).
        if params.get("since").and_then(Value::as_u64).is_some() {
            let (since, foreign) = self.cursor(params)?;
            let n = self.frame.saturating_sub(since).min(self.perf.len() as u64) as usize;
            let len = self.perf.len();
            let (mut px, mut measured) = (0u64, 0usize);
            let mut latency = Vec::new();
            for k in 0..n {
                let t = &self.perf[(self.perf_next + len - 1 - k) % len];
                if let Some(d) = t.damaged_px {
                    px += d;
                    measured += 1;
                }
                if let Some(l) = t.input_latency_ns {
                    latency.push(l);
                }
            }
            // Oldest first, as the frames were drawn.
            latency.reverse();
            out["since"] = json!({
                "since": since,
                "frames": n,
                "truncated": self.frame.saturating_sub(since) > n as u64,
                // A cursor past this agent's frame is from another one
                // (a pre-swap session's): flagged, not read as "no
                // frames since" (M94/T94.21, R-h-agent-2's sibling).
                "reset": since > self.frame || foreign,
                "damaged_px": if measured > 0 { json!(px) } else { Value::Null },
                // M92/T92.67: the input latency of each of those frames
                // that consumed input, so a drive can time one action's
                // input where `last` may be a later, idle frame.
                "input_latency_ns": latency,
            });
        }
        Ok(out)
    }

    /// Record a completed frame: the host calls this after layout +
    /// paint, and it is what makes `ui.lastChange`/`ui.lastDamage`
    /// answerable.
    ///
    /// Runs both the journal's diff and the ambient audit — the audit is
    /// the larger half, and this doc omitted it entirely until
    /// 2026-09-02. Measured at 901 nodes: 46 µs against a 7.3 µs frame
    /// with few findings, 54 µs with 132 (`docs/results-agent-cost.md`).
    /// **Zero allocations in steady state** either way — claimed since
    /// 2026-09-02, false by 4.04 per call until M48/T48.8 moved the
    /// liveness mask onto `Agent`, and asserted since by
    /// `tests/alloc_frame_done.rs` -- on idle frames only, until M91/T91.54
    /// gave it a changing leg and the journal one ring for every frame's
    /// changes. A dev surface, not a release path.
    ///
    /// **The audit re-lays leaves out at scale 1**, with the measure
    /// [`Agent::set_text_measure`] installed: a host at any other scale
    /// calls [`Agent::frame_done_measured`], with the block stand-in if it
    /// has no face. `fulgurite-shell`'s session did not, and a `Divider`
    /// in a clean subtree painted snapped for scale 1 after it (M95/T95.3,
    /// R-i-shell-1, `fulgurite-shell/tests/audit_scale.rs`).
    pub fn frame_done(&mut self, tree: &mut TreeMut, timing: FrameTiming) {
        self.frame += 1;
        if self.perf.len() < PERF_RING {
            self.perf.push(timing);
        } else {
            self.perf[self.perf_next] = timing;
        }
        self.perf_next = (self.perf_next + 1) % PERF_RING;
        self.record_frame(tree, None);
    }

    /// [`Agent::frame_done`], with the **host's own text measure and
    /// display scale for this frame** — M57/A3 (`docs/plan-widget-fixes.md`).
    ///
    /// The audit re-lays leaves out to find their natural size, and a
    /// widget keeps what its last layout computed. Measured with anything
    /// but what the host laid out with, it left `W1005` reporting labels
    /// that fit and — worse — widgets painting from the wrong widths
    /// (`docs/widget-audit.md` X1). A host that has a real face should
    /// call this rather than install a second copy of it with
    /// [`Agent::set_text_measure`], because the scale moves with the
    /// window and a copy would not.
    pub fn frame_done_measured(
        &mut self,
        tree: &mut TreeMut,
        timing: FrameTiming,
        measure: &mut dyn fulgurite::TextMeasure,
        scale: f32,
    ) {
        self.frame += 1;
        if self.perf.len() < PERF_RING {
            self.perf.push(timing);
        } else {
            self.perf[self.perf_next] = timing;
        }
        self.perf_next = (self.perf_next + 1) % PERF_RING;
        self.record_frame(tree, Some((measure, scale)));
    }

    /// The journal and the audit for one frame, over `live` computed once
    /// and shared (M48/T48.8); `host` is the measure and scale M57/A3
    /// passes when the host has them.
    fn record_frame(&mut self, tree: &mut TreeMut, host: Option<(&mut dyn fulgurite::TextMeasure, f32)>) {
        let key = (tree.table.as_ptr() as usize, tree.table.len());
        if self.sized_for != key {
            subtree_sizes(tree.table, &mut self.sizes);
            self.sized_for = key;
        }
        live_nodes_with(&*tree.root, tree.table, &self.sizes, &mut self.live);
        let structural_reset = self.journal.record(self.frame, &tree.as_ref(), &self.live, tree.ring);
        self.auditor.record(self.frame, tree, structural_reset, &self.live, host);
    }

    /// Dispatch one JSON-RPC 2.0 request, returning the response object.
    pub fn dispatch(&self, tree: &TreeRef, req: &Value) -> Value {
        let (id, method) = match envelope(req) {
            Ok(ok) => ok,
            Err(refused) => return refused,
        };
        let params = req.get("params").cloned().unwrap_or_else(|| json!({}));

        match self.handle(tree, method, &params) {
            Ok(result) => json!({ "jsonrpc": "2.0", "id": id, "result": self.stamped(result) }),
            Err((code, message, data)) => json!({
                "jsonrpc": "2.0", "id": id,
                "error": { "code": code, "message": message, "data": data }
            }),
        }
    }

    /// Dispatch including the `input.*` methods, which need somewhere to
    /// put events. Everything the agent synthesizes goes through the
    /// host's **one queue** — never straight into a handler — so an agent
    /// session replays as a test (plan E4).
    pub fn dispatch_input(&self, host: &mut dyn AgentHost, req: &Value) -> Value {
        let (id, method) = match envelope(req) {
            Ok(ok) => ok,
            Err(refused) => return refused,
        };
        // **Routed from the table** (M99/T99.6): a name it does not hold is
        // unknown, and a window's method is refused by name, since only
        // `fulgurite-winit`'s `answer_agent` answers it.
        let refused = match method_class(method) {
            None => Some(format!("unknown method `{method}`")),
            Some(MethodClass::WindowQuery | MethodClass::WindowStep) => {
                Some(format!("`{method}` is the window's: `fulgurite-winit` answers it, and this host has no window"))
            }
            Some(MethodClass::Query | MethodClass::Step) => None,
        };
        if let Some(message) = refused {
            return json!({ "jsonrpc": "2.0", "id": id, "error": {
                "code": METHOD_NOT_FOUND, "message": message, "data": Value::Null } });
        }
        // M36: a panic is host state, so these answer from the host.
        if method == "app.failure" {
            return json!({ "jsonrpc": "2.0", "id": id, "result": host.failure() });
        }
        if method == "app.retry" {
            let retried = host.retry();
            host.pump();
            return json!({ "jsonrpc": "2.0", "id": id, "result": { "retried": retried } });
        }
        // **While a panic is shown, input is refused** (M36 §2.2): pumping
        // would be an automatic retry.
        if method.starts_with("input.") && !host.failure()["failure"].is_null() {
            return json!({ "jsonrpc": "2.0", "id": id, "error": {
                "code": INVALID_PARAMS,
                "message": "the application panicked — read app.failure, then call app.retry",
                "data": Value::Null,
            }});
        }
        // M48/T48.2: settling is host state — the last frame's animation,
        // the inbox, jobs in flight, the next timer.
        if method == "ui.waitSettled" {
            if let Some(mut result) = host.settled() {
                result["frame"] = self.frame.into();
                result["session"] = self.session().into();
                return json!({ "jsonrpc": "2.0", "id": id, "result": result });
            }
        }
        if method == "app.shadow" {
            let result = host.shadow().unwrap_or_else(|| json!({ "supported": false }));
            return json!({ "jsonrpc": "2.0", "id": id, "result": result });
        }
        // M54/T54.5: the contrast of the text a frame painted, measured on
        // the display list against the ground under each run. `selector`
        // narrows it to that node's box; without one, the whole frame.
        if method == "ui.contrast" {
            let params = req.get("params").cloned().unwrap_or_else(|| json!({}));
            let rect = match params.get("selector").and_then(Value::as_str) {
                None => None,
                Some(sel) => {
                    let tree = host.tree();
                    let ix = Index::build(&tree);
                    match resolve_one(&ix, sel) {
                        Ok(e) => e.bounds().map(|b| [b.x0 as f32, b.y0 as f32, b.x1 as f32, b.y1 as f32]),
                        Err((code, message, data)) => {
                            return json!({ "jsonrpc": "2.0", "id": id, "error": {
                                "code": code, "message": message, "data": data } })
                        }
                    }
                }
            };
            let result = host.contrast(rect).unwrap_or_else(|| json!({ "supported": false }));
            return json!({ "jsonrpc": "2.0", "id": id, "result": result });
        }
        // M42/T42.1: the tree answers the diagnostics; the host adds which
        // process it is, so a drive can check it drove the build it
        // launched rather than whatever held the port.
        if method == "app.diagnostics" {
            let mut reply = {
                let tree = host.tree();
                self.dispatch(&tree, req)
            };
            if let Some(result) = reply.get_mut("result") {
                result["process"] = host.process_info();
                // M44/T44.5: input the host's queue lost for want of
                // room, ever; `null` from a host that cannot say.
                result["dropped_inputs"] = json!(host.dropped_inputs());
                // M92/T92.54: the lifecycle the window told the host.
                result["lifecycle"] = match host.lifecycle_seen() {
                    Some([s, r, m]) => json!({ "suspended": s, "resumed": r, "low_memory": m }),
                    None => Value::Null,
                };
                // M92/T92.36: what the application's own tables (its
                // outbox, timers, subscription set and, since T92.91,
                // its request queue, each at a capacity it chose) have
                // refused, ever; `null` from a
                // host that cannot say.
                result["deferred"] = match host.refusals() {
                    Some(r) => json!({
                        "outbox_refused": r.outbox,
                        "timers_refused": r.timers,
                        "subscriptions_refused": r.subscriptions,
                        "timer_firings_coalesced": r.coalesced,
                        "requests_refused": r.requests,
                    }),
                    None => Value::Null,
                };
                // M90/T90.2: how many overlays the last frame painted,
                // `null` from a host that cannot say. A right press
                // outside an open one dismisses it, so the secondary-button
                // leg of `just widget-drive` reads this before it sends one.
                result["open_overlays"] = json!(host.open_overlays());
                // M92/T92.96 (R-g-robust-10): text-measurer answers the
                // layout repaired to 0, ever; `null` from a host that
                // cannot say. Non-zero is a broken measurer.
                result["layout_repairs"] = json!(host.layout_repairs());
            }
            return reply;
        }
        // **The two query methods that hit-test ask the host** —
        // M96/T96.16 (R-j-agent-1): only the host knows which overlays its
        // last frame painted (`AgentHost::hit_at`), and the tree walk put
        // a point on an open menu's row on whatever lies beneath it, while
        // `input.click` at the same point landed on the row.
        if method == "ui.probe" || method == "ui.explain" {
            let params = req.get("params").cloned().unwrap_or_else(|| json!({}));
            let host: &dyn AgentHost = &*host;
            let tree = host.tree();
            let at = |x: f32, y: f32| host.hit_at(x, y);
            let r = if method == "ui.probe" { self.probe(&tree, &params, &at) } else { self.explain(&tree, &params, &at) };
            return match r {
                Ok(result) => json!({ "jsonrpc": "2.0", "id": id, "result": self.stamped(result) }),
                Err((code, message, data)) => json!({
                    "jsonrpc": "2.0", "id": id,
                    "error": { "code": code, "message": message, "data": data }
                }),
            };
        }
        // The host-backed methods: they read the frame or change the host.
        if !method.starts_with("input.")
            && method != "ui.screenshot"
            && method != "ui.regionHash"
            && method != "app.repaintAll"
            && method != "app.setPalette"
        {
            let tree = host.tree();
            return self.dispatch(&tree, req);
        }
        let params = req.get("params").cloned().unwrap_or_else(|| json!({}));
        match self.handle_input(host, method, &params) {
            Ok(result) => json!({ "jsonrpc": "2.0", "id": id, "result": self.stamped(result) }),
            Err((code, message, data)) => json!({
                "jsonrpc": "2.0", "id": id,
                "error": { "code": code, "message": message, "data": data }
            }),
        }
    }

    fn handle_input(&self, host: &mut dyn AgentHost, method: &str, params: &Value) -> RpcResult {
        match method {
            // M25/T25.3: swap the palette a running window's looks are
            // resolved against. By name, because a palette is a theme an
            // agent chooses rather than seven colours it should have to
            // spell; `applied: false` from a host that cannot, so a caller
            // does not mistake "unsupported" for "done".
            "app.setPalette" => {
                // **The names are the host's** (M62/T62.3): a program
                // publishes its palettes (`Program::palettes`), so a `.lss`
                // theme and `high-contrast` are selectable; this was a
                // literal match on `light` and `dark`.
                let known: Vec<&str> = host.palettes().iter().map(|(n, _)| *n).collect();
                let name = params.get("name").and_then(Value::as_str).ok_or((
                    INVALID_PARAMS,
                    "missing `name`".into(),
                    json!({ "known": known }),
                ))?;
                let Some(&(_, palette)) = host.palettes().iter().find(|(n, _)| *n == name) else {
                    return Err((INVALID_PARAMS, format!("unknown palette `{name}`"), json!({ "known": known })));
                };
                let applied = host.set_palette(palette);
                let host_frame = host.pump().0;
                Ok(json!({ "applied": applied, "palette": name, "frame": self.reply_frame(), "host_frame": host_frame }))
            }
            // **An input-method step** — M48/T48.13. `{text, commit}`, or
            // `{cancel: true}`: a preedit, a commit, or the composition
            // abandoned, through `AgentHost::compose` — the same
            // `Host::compose` the window routes `Ime::*` to — and then a
            // pump, as the window's redraw does. Without it IME was
            // covered by headless gates only, and the shadow oracle could
            // never see a live compose frame (R1-F2's, M41/T41.1).
            //
            // **A preedit takes the input method's cursor** (M100/T100.31,
            // R-o-platform-2): `cursor: [start, end]`, a byte range inside
            // `text`, as winit's `Ime::Preedit` carries it; absent, the
            // caret stays at the preedit's end. Any other shape is refused,
            // and so is a cursor on a commit or a cancel, which have none.
            "input.compose" => {
                let cancel = params.get("cancel").and_then(Value::as_bool).unwrap_or(false);
                let commit = params.get("commit").and_then(Value::as_bool).unwrap_or(false);
                let text = params.get("text").and_then(Value::as_str);
                let cursor = match params.get("cursor") {
                    None | Some(Value::Null) => None,
                    Some(v) => match v.as_array().map(Vec::as_slice) {
                        Some([a, b]) if !cancel && !commit && a.as_u64().is_some() && b.as_u64().is_some() => {
                            Some((a.as_u64().unwrap_or(0) as usize, b.as_u64().unwrap_or(0) as usize))
                        }
                        _ => {
                            return Err((
                                INVALID_PARAMS,
                                "`cursor` is `[start, end]`, two byte offsets, and only on a preedit".into(),
                                Value::Null,
                            ))
                        }
                    },
                };
                let step = match (cancel, text) {
                    (true, _) => fulgurite::event::Composition::Cancel,
                    (false, Some(t)) if commit => fulgurite::event::Composition::Commit(t),
                    (false, Some(t)) => fulgurite::event::Composition::Preedit(t, cursor),
                    (false, None) => {
                        return Err((INVALID_PARAMS, "missing `text` (or `cancel: true`)".into(), Value::Null))
                    }
                };
                if text.is_some_and(|t| t.chars().count() > MAX_TYPE_CHARS) {
                    return Err((INVALID_PARAMS, format!("`text` is over {MAX_TYPE_CHARS} characters"), Value::Null));
                }
                let changed = host.compose(step).ok_or((
                    INVALID_PARAMS,
                    "this host cannot route an input-method step".into(),
                    Value::Null,
                ))?;
                let host_frame = host.pump().0;
                Ok(json!({ "frame": self.reply_frame(), "host_frame": host_frame, "changed": changed }))
            }
            // `clicks` (1 to 3, default 1) makes it a double or triple
            // click (M45/T45.6): one press and release per click, the
            // n-th press carrying `clicks: n`, all in one pump — what the
            // window's click counter produces for presses in quick
            // succession.
            // **An assistive technology's action** — M54/T54.4 (R15-F2).
            // It was `input.click` under another name, so `increment` on
            // a slider was a click at its centre. Now it queues the same
            // `Event::Action` the window's platform adapter does
            // (`Host::action`), dispatched from the node like a key.
            // `action`: default (the default), increment, decrement,
            // setValue (with `value`), expand, collapse, focus, and
            // contextMenu (M90/T90.4: AccessKit's `ShowContextMenu`, which
            // no AT-SPI call can produce today, so a drive sends it here,
            // where the adapter's request would enter). A row's node (an
            // arena's row, a link) has no table index and takes only
            // `default` (`docs/plan-a11y-platform.md` §2.4), as the row's
            // own activation (`AgentHost::activate_row`, M99/T99.7,
            // R-n-shell-1), refused for a row the window would refuse:
            // hidden, offering no click, or nested. It was a press at the
            // row's centre, which reached whatever lay there.
            "input.invokeAction" => {
                let action = action_param(params)?;
                let (idx, id, shown) = {
                    let tree = host.tree();
                    let ix = Index::build(&tree);
                    let e = resolve_one(&ix, selector_param(params)?)?;
                    (e.idx, e.id, !e.node.is_hidden() && !e.node.is_disabled() && e.node.supports_action(accesskit::Action::Click))
                };
                match idx {
                    Some(i) => {
                        host.enqueue(Event::Action { node: i as u32, action });
                        let (f, h) = host.pump();
                        Ok(json!({ "frame": self.reply_frame(), "host_frame": f, "handled": h, "node": i }))
                    }
                    None if action == fulgurite::Action::Default => {
                        let Some((owner, row, template)) = observe::instance_of(id).filter(|_| shown) else {
                            return Err((
                                INVALID_PARAMS,
                                "a row the window cannot act on: hidden, disabled, offering no click, or nested in another row".into(),
                                Value::Null,
                            ));
                        };
                        let Some(ran) = host.activate_row(owner, row, template) else {
                            return Err((INVALID_PARAMS, "this host lends no route to a row's activation".into(), Value::Null));
                        };
                        let (f, h) = host.pump();
                        Ok(json!({ "frame": self.reply_frame(), "host_frame": f, "handled": ran || h, "row": [owner, row, template] }))
                    }
                    None => Err((
                        INVALID_PARAMS,
                        "a repeater row takes only the `default` action: it holds no state of its own".into(),
                        Value::Null,
                    )),
                }
            }
            // `button`: "left" (the default), "right" or "middle" — M90/T90.1
            // (G25). Each of the three pointer methods queues the button
            // it is asked for and echoes it in the reply; until then they
            // all queued `Left`, so no drive could right-click at all.
            "input.click" => {
                let (button, name) = button_param(params)?;
                let p = self.point_param(host, params)?;
                let (x, y) = (p.x, p.y);
                let landing = p.landing(host);
                let n = match params.get("clicks") {
                    None => 1,
                    Some(v) => match v.as_u64() {
                        Some(n @ 1..=3) => n as u8,
                        _ => {
                            return Err((INVALID_PARAMS, "`clicks` must be 1, 2 or 3".into(), v.clone()))
                        }
                    },
                };
                for k in 1..=n {
                    host.enqueue(Event::PointerDown { x, y, button, clicks: k });
                    host.enqueue(Event::PointerUp { x, y, button });
                }
                let (f, h) = host.pump();
                let mut r = json!({ "frame": self.reply_frame(), "host_frame": f, "handled": h, "at": [x, y], "button": name });
                landing.into_reply(&mut r);
                Ok(r)
            }
            // A press held open, and its release — the two halves of a
            // click, separately. Without them an agent cannot observe a
            // pressed control at all: `input.click` queues down and up
            // into the same pump, so the frame it returns has already
            // released. `ui_check.py press` is the caller.
            // Both take `button` as `input.click` does (M90/T90.1).
            "input.pointerDown" => {
                let (button, name) = button_param(params)?;
                let p = self.point_param(host, params)?;
                let (x, y) = (p.x, p.y);
                let landing = p.landing(host);
                host.enqueue(Event::PointerDown { x, y, button, clicks: 1 });
                let (f, h) = host.pump();
                let mut r = json!({ "frame": self.reply_frame(), "host_frame": f, "handled": h, "at": [x, y], "button": name });
                landing.into_reply(&mut r);
                Ok(r)
            }
            "input.pointerUp" => {
                let (button, name) = button_param(params)?;
                let p = self.point_param(host, params)?;
                let (x, y) = (p.x, p.y);
                let landing = p.landing(host);
                host.enqueue(Event::PointerUp { x, y, button });
                let (f, h) = host.pump();
                let mut r = json!({ "frame": self.reply_frame(), "host_frame": f, "handled": h, "at": [x, y], "button": name });
                landing.into_reply(&mut r);
                Ok(r)
            }
            "input.hover" => {
                let p = self.point_param(host, params)?;
                let (x, y) = (p.x, p.y);
                let landing = p.landing(host);
                host.enqueue(Event::PointerMove { x, y });
                let (f, h) = host.pump();
                // `rest: true` -- and the pointer stays long enough for
                // hover intent to arrive, without the wait: `Event::Linger`
                // is delivered now and the result pumped. `rested` says
                // whether one was pending.
                if params.get("rest").and_then(Value::as_bool) == Some(true) {
                    let rested = host.rest().ok_or((
                        INVALID_PARAMS,
                        "`rest`: this host has no hover-intent clock to advance".into(),
                        Value::Null,
                    ))?;
                    let (f, _) = host.pump();
                    let mut r = json!({ "frame": self.reply_frame(), "host_frame": f, "handled": h,
                                        "at": [x, y], "rested": rested });
                    landing.into_reply(&mut r);
                    return Ok(r);
                }
                let mut r = json!({ "frame": self.reply_frame(), "host_frame": f, "handled": h, "at": [x, y] });
                landing.into_reply(&mut r);
                Ok(r)
            }
            "input.scroll" => {
                let p = self.point_param(host, params)?;
                let (x, y) = (p.x, p.y);
                let landing = p.landing(host);
                let dy = match params.get("dy") {
                    None => 0.0,
                    Some(v) => coord(v.as_f64().unwrap_or(f64::NAN), "dy")?,
                };
                // `dx` (M92/T92.93): the horizontal half, which the event
                // keeps in sixteenths of a pixel across ±`Pan::MAX_PX`. A
                // distance beyond that is refused rather than clamped: a
                // drive that asked for 5 000 px must not be told it sent
                // them. The reply's `dx` is what the event carries.
                let dx = match params.get("dx") {
                    None => fulgurite::Pan::ZERO,
                    Some(v) => {
                        let px = coord(v.as_f64().unwrap_or(f64::NAN), "dx")?;
                        if px.abs() > fulgurite::Pan::MAX_PX {
                            return Err((
                                INVALID_PARAMS,
                                format!("`dx` {px} is beyond what one scroll event carries (±{} px)", fulgurite::Pan::MAX_PX),
                                Value::Null,
                            ));
                        }
                        fulgurite::Pan::from_px(px)
                    }
                };
                host.enqueue(Event::Scroll { x, y, dx, dy });
                let (f, h) = host.pump();
                let mut r = json!({ "frame": self.reply_frame(), "host_frame": f, "handled": h, "at": [x, y],
                                    "dx": dx.px(), "dy": dy });
                landing.into_reply(&mut r);
                Ok(r)
            }
            "input.key" => {
                let name = params.get("key").and_then(Value::as_str).ok_or((
                    INVALID_PARAMS,
                    "missing `key`".into(),
                    Value::Null,
                ))?;
                let key = parse_key(name).ok_or_else(|| {
                    (INVALID_PARAMS, format!("unknown key `{name}`"), json!({ "known": KEY_NAMES }))
                })?;
                // **Without `down`, a whole press: down, then up** —
                // M57/A10. A host tracks which activation keys are held,
                // and a second down with no up between is an auto-repeat
                // that does not activate; an agent that sent only downs
                // would have pressed Enter once however often it asked.
                // `handled` is the down's answer. `down: true` or `false`
                // sends that half alone, for a test of the halves.
                let half = params.get("down").and_then(Value::as_bool);
                // `mods`, a list of "shift", "ctrl", "alt" and "meta", are
                // held for this key and released after it (M45/T45.6,
                // M57/B8), so Ctrl+Left is one call rather than three.
                let mods = match params.get("mods") {
                    None => None,
                    Some(v) => Some(parse_mods(v)?),
                };
                // Pumped on their own (M90/T90.5): a `Modifiers` event is
                // always handled — dispatch records it — so pumped with the
                // key it made `handled` true for every chord, and a drive
                // could not tell an accelerator that fired from one that
                // did not.
                if let Some(m) = mods {
                    host.enqueue(Event::Modifiers(m));
                    host.pump();
                }
                host.enqueue(Event::Key { key, down: half.unwrap_or(true) });
                let (mut f, h) = host.pump();
                if half.is_none() {
                    host.enqueue(Event::Key { key, down: false });
                    f = host.pump().0;
                }
                if mods.is_some() {
                    host.enqueue(Event::Modifiers(fulgurite::event::Mods::NONE));
                    f = host.pump().0;
                }
                Ok(json!({ "frame": self.reply_frame(), "host_frame": f, "handled": h }))
            }
            // P5 of docs/plan-agent-parity.md, arriving with the first
            // host that renders. The image is a PNG so the agent can
            // open it without leaving the protocol.
            "ui.screenshot" => {
                // `source: "surface"` reads the window back from the
                // display server instead of returning the canvas — the
                // only way to see the blit and the present, which every
                // other method is downstream of.
                let surface = params.get("source").and_then(Value::as_str) == Some("surface");
                // **A frame with no pixels is refused, not encoded**
                // (M91/R-l-16): a host may report a zero dimension (the
                // window clamps to 1; a headless one need not), and the
                // encoder answers `None` for it.
                let no_picture = |w: u32, h: u32, len: usize| {
                    (
                        INVALID_PARAMS,
                        format!("the frame is {w} x {h} in {len} bytes — nothing to screenshot"),
                        Value::Null,
                    )
                };
                let (w, h, png) = if surface {
                    let (w, h, rgba) = host.presented().ok_or((
                        INVALID_PARAMS,
                        "this host cannot read its window back (softbuffer implements it on \
                         X11 and Web only) — treat that as not checkable, not as a match"
                            .into(),
                        Value::Null,
                    ))?;
                    (w, h, png::encode_rgba(w, h, &rgba).ok_or_else(|| no_picture(w, h, rgba.len()))?)
                } else {
                    let (w, h, rgba) = host.frame().ok_or((
                        INVALID_PARAMS,
                        "this host does not render — nothing to screenshot".into(),
                        Value::Null,
                    ))?;
                    (w, h, png::encode_rgba(w, h, rgba).ok_or_else(|| no_picture(w, h, rgba.len()))?)
                };
                Ok(json!({
                    "width": w,
                    "height": h,
                    "format": "png",
                    "source": if surface { "surface" } else { "canvas" },
                    // Physical pixels per logical pixel: the image is in
                    // physical units and `ui.getLayout` is in logical
                    // ones, so a client comparing them needs this.
                    "scale": host.scale(),
                    "image_base64": png::base64(&png),
                }))
            }
            // A full repaint, for comparing against the damaged frame —
            // M57/D6.
            "app.repaintAll" => Ok(json!({ "repainted": host.repaint_all() })),
            // **Did these pixels change?** — M57/D1. A hash of the
            // canvas inside a logical rect, so a drive can assert that an
            // action's consequence *shows* without decoding a PNG of the
            // whole window twice per action. `[x0, y0, x1, y1]` in
            // logical px, scaled here; `pixels` is how many were hashed,
            // so an empty or off-screen rect is visible as 0. A reversed
            // rect (x0 > x1 or y0 > y1) is refused: x0 > x1 sliced a row
            // backwards and panicked (M91/T91.7, R-agent-4).
            "ui.regionHash" => {
                let rect = params.get("rect").and_then(Value::as_array).ok_or((
                    INVALID_PARAMS,
                    "missing `rect` [x0, y0, x1, y1]".into(),
                    Value::Null,
                ))?;
                let v = |k: usize| rect.get(k).and_then(Value::as_f64).unwrap_or(0.0) as f32;
                if v(0) > v(2) || v(1) > v(3) {
                    return Err((
                        INVALID_PARAMS,
                        format!(
                            "`rect` [{}, {}, {}, {}] is reversed: it is [x0, y0, x1, y1] with x0 <= x1 and y0 <= y1",
                            v(0),
                            v(1),
                            v(2),
                            v(3)
                        ),
                        json!({ "rect": rect }),
                    ));
                }
                // The scale first: `frame` borrows the host mutably
                // (M88/T88.2) for as long as `rgba` lives.
                let sc = host.scale();
                let (w, h, rgba) = host.frame().ok_or((
                    INVALID_PARAMS,
                    "this host does not render — nothing to hash".into(),
                    Value::Null,
                ))?;
                let clampx = |x: f32| ((x * sc).round().max(0.0) as u32).min(w);
                let clampy = |y: f32| ((y * sc).round().max(0.0) as u32).min(h);
                let (x0, x1, y0, y1) = (clampx(v(0)), clampx(v(2)), clampy(v(1)), clampy(v(3)));
                let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
                let mut pixels = 0u64;
                for y in y0..y1 {
                    let row = &rgba[((y * w + x0) * 4) as usize..((y * w + x1) * 4) as usize];
                    for b in row {
                        hash = (hash ^ *b as u64).wrapping_mul(0x100_0000_01b3);
                    }
                    pixels += (x1 - x0) as u64;
                }
                Ok(json!({ "hash": format!("{hash:016x}"), "pixels": pixels }))
            }
            // Replace a field's whole value in one call, through the
            // queue.
            //
            // `app.setValue` would be the obvious method and is
            // deliberately absent: it writes widget state behind the
            // queue's back, so a session using it would not replay,
            // which is the property the whole input surface exists for
            // (`docs/plan-agent-parity.md`). This does the same job with
            // real events — focus, Ctrl+A, one Backspace, then the text,
            // a line ending as Enter (`fill_events`, M91/T91.87; every
            // character `fulgurite::text::ends_line` names, M100/T100.8)
            // — so the
            // recording is still a
            // test. Measured before it existed: 23 RPCs to replace a
            // 20-character value, and the agent had to read the old
            // value first to know how many backspaces to send.
            "input.fill" => {
                let text = params.get("text").and_then(Value::as_str).ok_or((
                    INVALID_PARAMS,
                    "missing `text`".into(),
                    Value::Null,
                ))?;
                let n = text.chars().count();
                if n > MAX_TYPE_CHARS {
                    return Err((
                        INVALID_PARAMS,
                        format!("`text` is {n} characters; the limit is {MAX_TYPE_CHARS}"),
                        json!({ "chars": n, "limit": MAX_TYPE_CHARS }),
                    ));
                }
                let (x, y, existing) = {
                    let tree = host.tree();
                    let tree = &tree;
                    let ix = Index::build(tree);
                    let e = resolve_one(&ix, selector_param(params)?)?;
                    let i = e.idx.ok_or((
                        NOT_FOUND,
                        "selector resolved to virtualized content; fill it by coordinates and \
                         `input.type`"
                            .into(),
                        Value::Null,
                    ))?;
                    let st = &tree.states[i];
                    let (x, y) = (st.pos.x + st.size.w / 2.0, st.pos.y + st.size.h / 2.0);
                    // Refuse rather than type into whatever *is* there.
                    // A fill that misses its target does not merely fail:
                    // it sends a run of backspaces to whichever control
                    // holds focus, which is destructive and silent.
                    if !reaches_hit(tree, i, host.hit_at(x, y)) {
                        return Err((
                            NOT_FOUND,
                            "that control is not where a click would land, so filling it would \
                             type into something else — call `input.scrollIntoView` first, or \
                             ask `ui.explain` why"
                                .into(),
                            json!({ "at": [x, y] }),
                        ));
                    }
                    // **Refused before anything is posted** (M100/T100.9): a
                    // fill used to press Enter in a single-line field (which
                    // submitted it) and only then find, reading the value
                    // back, that the break was not kept.
                    // line-break: the predicate decides; this only asks whether `text` holds one.
                    if text.chars().any(fulgurite::text::ends_line) && !takes_breaks(&ix, i) {
                        return Err(no_breaks("input.fill", json!([x, y])));
                    }
                    let existing = e.node.value().map(|v| v.chars().count()).unwrap_or(0);
                    (x, y, existing)
                };
                // Chunked (M44/T44.5): the backspaces and the characters
                // together can exceed the host's queue, and a fill that
                // lost its tail used to blame the control for it.
                let before = host.dropped_inputs();
                // **Select everything, then one Backspace** (M91,
                // R-agent-3). It pressed End and one Backspace per
                // character, and End is the end of the *line*: over a
                // multi-line value the click's line lost its head and the
                // lines above it, the tail survived, and the read-back
                // then blamed the control. Ctrl+A is what both text
                // widgets take as select-all, whatever line the click
                // landed on.
                use fulgurite::event::Mods;
                let frame = feed(
                    host,
                    [
                        Event::down(x, y),
                        Event::up(x, y),
                        Event::Modifiers(Mods::CTRL),
                        Event::Key { key: Key::Char('a'), down: true },
                        Event::Key { key: Key::Char('a'), down: false },
                        Event::Modifiers(Mods::NONE),
                    ]
                    .into_iter()
                    .chain((existing > 0).then_some(Event::Key { key: Key::Backspace, down: true }))
                    .chain(fill_events(text)),
                )
                .0;
                let dropped = lost(before, host.dropped_inputs());
                if dropped.is_some_and(|d| d > 0) {
                    return Err((
                        INVALID_PARAMS,
                        "the host's input queue dropped part of the fill, so the field holds \
                         something other than the text; see `dropped_inputs` in \
                         `app.diagnostics`"
                            .into(),
                        json!({ "dropped": dropped, "at": [x, y] }),
                    ));
                }

                // Did it take? Checked by reading the value back, not by
                // asking whether the node *looks* editable: a `Label` is
                // not, a `Button` is focusable and is not either, and a
                // field may clamp or filter what it accepts. Only the
                // outcome knows.
                //
                // Without this the method reported success for doing
                // nothing — found by running it against a `Label` in the
                // live window, where it answered `cleared: 1, chars: 3`
                // and changed not one character. A silent no-op is the
                // failure mode this whole surface is built to refuse.
                let got = {
                    let tree = host.tree();
                    let ix = Index::build(&tree);
                    resolve_one(&ix, selector_param(params)?)
                        .ok()
                        .and_then(|e| e.node.value().map(|v| v.to_string()))
                        .unwrap_or_default()
                };
                if got != fill_value(text) {
                    return Err((
                        INVALID_PARAMS,
                        "that control did not accept the text — it is not an editable field, \
                         or it rejected the value"
                            .into(),
                        json!({ "wanted": text, "got": got, "at": [x, y] }),
                    ));
                }
                Ok(json!({
                    "frame": self.reply_frame(),
                    "host_frame": frame,
                    "at": [x, y],
                    "cleared": existing,
                    "chars": n,
                }))
            }
            // Scroll a control into its scrollers' viewports — the
            // prerequisite for `input.fill` and `input.click`, which aim at
            // a node's *centre*: a centre outside the viewport is a point
            // the hit test correctly rejects, so a control that has
            // scrolled away cannot be reached at all.
            //
            // **Through the framework's reveal request** (M99/T99.5,
            // R-n-agent-5; `AgentHost::reveal`, `pass::reveal`), which
            // every scroller answers on its own axis. It synthesized
            // vertical wheels over every `scrollview` ancestor until M99,
            // so a horizontal `ScrollView` never moved, and a repeater
            // row could not be named at all. A row is shown by naming its
            // repeater and the row's bounds. It is not a recorded gesture
            // a user could replay by hand: it is the reveal a focus move
            // or an edit makes.
            "input.scrollIntoView" => {
                let selector = selector_param(params)?.to_owned();
                let (node, rect) = {
                    let tree = host.tree();
                    let ix = Index::build(&tree);
                    let e = resolve_one(&ix, &selector)?;
                    match (e.idx, instance_of(e.id)) {
                        (Some(i), _) => (i, None),
                        (None, Some((container, _))) if e.id & fulgurite::observe::INSTANCE_NESTED == 0 => {
                            (container, Some(entry_rect(&tree, e)))
                        }
                        _ => {
                            return Err((
                                NOT_FOUND,
                                "selector resolved to a nested instance, whose row cannot be named".into(),
                                Value::Null,
                            ))
                        }
                    }
                };
                let moved = host.reveal(node, rect).ok_or((
                    METHOD_NOT_FOUND,
                    "this host cannot reveal a node (`AgentHost::reveal`)".into(),
                    Value::Null,
                ))?;
                let frame = host.pump().0;
                let tree = host.tree();
                let ix = Index::build(&tree);
                let e = resolve_one(&ix, &selector)?;
                let b = entry_rect(&tree, e);
                let (cx, cy) = ((b[0] + b[2]) / 2.0, (b[1] + b[3]) / 2.0);
                let reachable = match (e.idx, instance_of(e.id)) {
                    (Some(i), _) => reaches_hit(&tree, i, host.hit_at(cx, cy)),
                    (None, Some((container, row))) => host
                        .hit_at(cx, cy)
                        .is_some_and(|h| h.node as usize == container && h.inner.is_some_and(|inner| inner.row == row)),
                    _ => false,
                };
                Ok(json!({
                    "moved": moved,
                    "host_frame": frame,
                    "reachable": reachable,
                    "bounds": b,
                }))
            }
            "input.type" => {
                let text = params.get("text").and_then(Value::as_str).ok_or((
                    INVALID_PARAMS,
                    "missing `text`".into(),
                    Value::Null,
                ))?;
                // One JSON character becomes one queued Event. When this
                // limit was written the queue had no cap, and 2,000,000
                // chars measured as 2,000,000 events in 51 ms; it has had
                // one since M13 — 64 slots — so the limit now bounds the
                // *work* one call can ask for, and the characters are fed
                // in chunks the queue can hold (M44/T44.5). A real
                // keyboard has a rate limit; so does this. It is also the
                // one agent method whose *availability* effect a user
                // with a keyboard could not reproduce, which is the
                // invariant the input surface is otherwise held to
                // (`docs/plan-review-fixes.md` F2.6).
                let n = text.chars().count();
                if n > MAX_TYPE_CHARS {
                    return Err((
                        INVALID_PARAMS,
                        format!("`text` is {n} characters; the limit is {MAX_TYPE_CHARS}"),
                        json!({ "chars": n, "limit": MAX_TYPE_CHARS }),
                    ));
                }
                // `chars` is what **arrived**: the characters sent less
                // any the host's queue dropped, which it counts. It used
                // to be the length of the request whatever happened.
                // **A line break is a key, and only for a node that takes
                // one** (M100/T100.9, R-o-close-10): typed as an
                // `Event::Text` a `\n` was dropped by a text area, which
                // takes a break only as Enter, so into a focused
                // multi-line field a break is Enter ([`fill_events`]).
                // Into any other node it stays a character, which a
                // single-line field drops as `input.paste` does, and
                // which presses nothing: an Enter there would submit.
                // line-break: the predicate decides; this only asks whether `text` holds one.
                let breaks = text.chars().any(fulgurite::text::ends_line) && {
                    let tree = host.tree();
                    let ix = Index::build(&tree);
                    tree.states.iter().position(|s| s.focused).is_some_and(|i| takes_breaks(&ix, i))
                };
                let before = host.dropped_inputs();
                let (f, h) = if breaks {
                    feed(host, fill_events(text))
                } else {
                    feed(host, text.chars().map(|ch| Event::Text { ch }))
                };
                let dropped = lost(before, host.dropped_inputs());
                let delivered = n.saturating_sub(dropped.unwrap_or(0) as usize);
                Ok(json!({ "frame": self.reply_frame(), "host_frame": f, "handled": h, "chars": delivered, "sent": n, "dropped": dropped }))
            }
            // **A paste is one edit** — M45/T45.7. The string reaches the
            // focused node whole, through its `Node::paste`, and the
            // answer is what it kept: a `TextArea` keeps line breaks, a
            // `TextInput` drops them. `input.type` is the other thing — a
            // keystroke per character — and a recorded session keeps the
            // two apart, so a paste replays as a paste.
            "input.paste" => {
                let text = params.get("text").and_then(Value::as_str).ok_or((
                    INVALID_PARAMS,
                    "missing `text`".into(),
                    Value::Null,
                ))?;
                let n = text.chars().count();
                if n > MAX_TYPE_CHARS {
                    return Err((
                        INVALID_PARAMS,
                        format!("`text` is {n} characters; the limit is {MAX_TYPE_CHARS}"),
                        json!({ "chars": n, "limit": MAX_TYPE_CHARS }),
                    ));
                }
                let (f, kept) = host.paste(text).ok_or((
                    INVALID_REQUEST,
                    "this host cannot paste".into(),
                    json!({ "supported": false }),
                ))?;
                Ok(json!({ "frame": self.reply_frame(), "host_frame": f, "kept": kept, "chars": n }))
            }
            _ => Err((METHOD_NOT_FOUND, format!("unknown method `{method}`"), Value::Null)),
        }
    }

    /// `{x, y}` directly, or the centre of whatever `selector` resolves
    /// to — so agents can click by author id and never compute geometry.
    ///
    /// **And, by selector, what was named** (M95/T95.18, R-i-agent-1), so
    /// the pointer methods can say whether the point lands inside it
    /// ([`Aim::landing`]): the centre of `#save` is where `#cover` is,
    /// when `#cover` is drawn over it.
    fn point_param(&self, host: &dyn AgentHost, params: &Value) -> Result<Aim, (i64, String, Value)> {
        if let (Some(x), Some(y)) =
            (params.get("x").and_then(Value::as_f64), params.get("y").and_then(Value::as_f64))
        {
            return Ok(Aim { x: coord(x, "x")?, y: coord(y, "y")?, named: None });
        }
        let tree = host.tree();
        let tree = &tree;
        let ix = Index::build(tree);
        let e = resolve_one(&ix, selector_param(params)?)?;
        // **A pointer wants a point, not a table index** (M27/T27.0).
        // This required `idx` solely to reach `states[i]` for a centre
        // the entry's own bounds already carry — so every click, hover
        // and held press on a repeater row was refused, and the refusal
        // told the caller to compute coordinates instead. That advice is
        // the vacuous shape AGENT.md names, and `scripts/agent_drive.sh`
        // took it.
        //
        // The table path stays first: `states[i]` is what the hit test
        // will itself consult, and bounds are a `f64` round-trip through
        // AccessKit. Identical in practice, but there is no reason to
        // introduce a conversion for the case that never needed one.
        if let Some(i) = e.idx {
            let st = &tree.states[i];
            return Ok(Aim {
                x: st.pos.x + st.size.w / 2.0,
                y: st.pos.y + st.size.h / 2.0,
                named: Some(Named::Table(i)),
            });
        }
        let b = e.bounds().ok_or((
            NOT_FOUND,
            "selector resolved to a node with no bounds; pass x/y instead".into(),
            Value::Null,
        ))?;
        // A row is named by its container and row; a nested instance's
        // row field is a path, not a row (`instance_of`), so only its
        // container can be checked.
        let named = instance_of(e.id).map(|(container, row)| Named::Row {
            container,
            row: (e.id & fulgurite::observe::INSTANCE_NESTED == 0).then_some(row),
        });
        Ok(Aim { x: ((b.x0 + b.x1) / 2.0) as f32, y: ((b.y0 + b.y1) / 2.0) as f32, named })
    }

    fn handle(&self, tree: &TreeRef, method: &str, params: &Value) -> RpcResult {
        match method {
            "ui.getTree" => Ok(self.get_tree(tree)),
            "ui.getLayout" => self.get_layout(tree, params),
            "ui.resolve" => {
                let ix = Index::build(tree);
                let e = resolve_one(&ix, selector_param(params)?)?;
                Ok(ix.summary(e))
            }
            "ui.explain" => self.explain(tree, params, &|x, y| tree_hit(tree, x, y)),
            "ui.getAppliedStyles" => self.applied_styles(tree, params),
            "ui.probe" => self.probe(tree, params, &|x, y| tree_hit(tree, x, y)),
            "ui.probeRegion" => self.probe_region(tree, params),
            "ui.lint" => Ok(self.lint(tree)),
            "app.logs" => self.logs(params),
            "ui.lastChange" => self.last_change(tree, params),
            "ui.lastDamage" => self.last_damage(params),
            "app.diagnostics" => Ok(self.diagnostics(tree)),
            // A tree alone cannot say whether anything is moving: that is
            // host state (`AgentHost::settled`), which `dispatch_input`
            // asks before it gets here. **"Cannot say" is `null`**, never
            // the `true` that makes a poll pass (M48/T48.2, R13-F1).
            "ui.waitSettled" => Ok(json!({
                "settled": Value::Null,
                "frame": self.frame,
                "reason": "this host cannot say whether anything is still moving",
            })),
            "app.perf" => self.perf(params),
            _ => Err((METHOD_NOT_FOUND, format!("unknown method `{method}`"), Value::Null)),
        }
    }

    /// `ui.getTree`: the walk is `observe::emit_root` (M35/T35.1) and the
    /// JSON is `observe::tree_json` (M48/T48.5) — the same two functions
    /// `observe::dump` calls, so the agent's tree and the dump cannot
    /// drift. A private copy of the serialiser lived here until T48.5,
    /// and both copies dropped every state field a widget publishes.
    fn get_tree(&self, tree: &TreeRef) -> Value {
        let mut nodes = Vec::with_capacity(tree.table.len());
        observe::emit_root(tree.table, tree.root, tree.states, &|i| (i + 1) as u64, &mut nodes);
        observe::tree_json(tree.table, tree.states, &nodes)
    }

    fn get_layout(&self, tree: &TreeRef, params: &Value) -> RpcResult {
        let ix = Index::build(tree);
        let e = resolve_one(&ix, selector_param(params)?)?;
        let mut out = ix.summary_map(e);
        if let Some(i) = e.idx {
            let st = &tree.states[i];
            out.insert(
                "constraints".into(),
                json!({
                    "min_w": st.constraints.min_w, "max_w": st.constraints.max_w,
                    "min_h": st.constraints.min_h, "max_h": st.constraints.max_h,
                }),
            );
            out.insert("size".into(), json!([st.size.w, st.size.h]));
            out.insert("pos".into(), json!([st.pos.x, st.pos.y]));
        }
        Ok(Value::Object(out))
    }

    /// `ui.explain` — why a click on this node would or would not land.
    ///
    /// Deferred at P4 until "there is event routing to narrate"
    /// (`docs/plan-agent-parity.md`); M9 built the routing, so this is
    /// the narration. The question it answers is the one an agent
    /// actually has — *"I clicked #save and nothing happened"* — and the
    /// method by which it answers is the point: it runs the **real hit
    /// test** at the node's own centre and reports what came back. A
    /// narrative assembled from properties would be a second model of
    /// dispatch, free to drift from the first; asking the hit test a
    /// click asks cannot.
    ///
    /// **That hit test is `hit`**: [`AgentHost::hit_at`] through
    /// [`Agent::dispatch_input`], so an open popup, menu or veil is on top
    /// as it is for a click (M96/T96.16, R-j-agent-1: it was the plain
    /// tree walk, and a point on an open menu's row explained the node
    /// beneath it as reached). The tree-only [`Agent::dispatch`] has no
    /// host and walks the tree.
    ///
    /// `at` overrides the probe point, for "why did my click at *these*
    /// coordinates go somewhere else".
    fn explain(&self, tree: &TreeRef, params: &Value, hit: &dyn Fn(f32, f32) -> Option<Hit>) -> RpcResult {
        let ix = Index::build(tree);
        let e = resolve_one(&ix, selector_param(params)?)?;
        let Some(i) = e.idx else {
            return Err((
                INVALID_PARAMS,
                "that selector names a synthesized instance node, which has no table entry \
                    to explain; probe its coordinates instead"
                    .into(),
                Value::Null,
            ));
        };
        let st = &tree.states[i];
        let style = &tree.styles[i];
        let (w, h) = (st.size.w, st.size.h);

        let (px, py) = match params.get("at").and_then(Value::as_array) {
            Some(a) if a.len() == 2 => (
                coord(a[0].as_f64().unwrap_or(f64::NAN), "at[0]")?,
                coord(a[1].as_f64().unwrap_or(f64::NAN), "at[1]")?,
            ),
            _ => (st.pos.x + w / 2.0, st.pos.y + h / 2.0),
        };

        let hit = hit(px, py);
        // Is the node that was hit this one, or inside it? The table is
        // pre-order, so "inside" is an ancestor walk.
        let mut reached = None;
        if let Some(hh) = hit {
            let mut k = hh.node as usize;
            loop {
                if k == i {
                    reached = Some(hh.node);
                    break;
                }
                if tree.table[k].parent == fulgurite::desc::NO_PARENT {
                    break;
                }
                k = tree.table[k].parent as usize;
            }
        }

        let mut reasons: Vec<Value> = Vec::new();
        let mut push = |code: &str, detail: String| {
            reasons.push(json!({ "code": code, "detail": detail }));
        };
        if !style.visible {
            push(
                "hidden",
                "`Style::visible` is false: the subtree is laid out at zero size, painted \
                 nothing and rejected by hit testing"
                    .into(),
            );
        }
        if w <= 0.0 || h <= 0.0 {
            push(
                "no-area",
                format!(
                    "laid out {w:.0}x{h:.0}. A node with no area cannot be hit, whatever is \
                        inside it — check the parent's constraints, or `ui.lint` for \
                        W1001/W1005"
                ),
            );
        }
        if !tree.table[i].is_focusable() {
            push(
                "not-focusable",
                "this node takes no keyboard focus, so `input.key` will never reach it; \
                    pointer input still can"
                    .into(),
            );
        }
        match (hit, reached) {
            (None, _) => push(
                "nothing-there",
                format!(
                    "hit testing at [{px:.0},{py:.0}] found no node at all — the point is \
                    outside the root, or every candidate has zero area"
                ),
            ),
            (Some(hh), None) => {
                let other = hh.node as usize;
                let os = &tree.states[other];
                push(
                    "occluded",
                    format!(
                        "the point belongs to node {} (`{}`{}), laid out \
                            [{:.0},{:.0},{:.0},{:.0}] — it is in front of, or clipped over, \
                            the one you asked about",
                        other,
                        tree.seeds[other].kind,
                        if tree.table[other].wid.is_empty() {
                            String::new()
                        } else {
                            format!(" #{}", tree.table[other].wid)
                        },
                        os.pos.x,
                        os.pos.y,
                        os.pos.x + os.size.w,
                        os.pos.y + os.size.h,
                    ),
                );
            }
            (Some(_), Some(_)) => {}
        }

        let reachable = reached.is_some() && reasons.is_empty();
        let summary = if reachable {
            format!("a click at [{px:.0},{py:.0}] reaches this node")
        } else if reached.is_some() {
            format!(
                "a click at [{px:.0},{py:.0}] reaches this node, but {} condition(s) may \
                    still make it useless",
                reasons.len()
            )
        } else {
            format!("a click at [{px:.0},{py:.0}] does NOT reach this node")
        };

        Ok(json!({
            "summary": summary,
            "reachable": reachable,
            "probed_at": [px, py],
            "target": ix.summary(e),
            "hit": hit.map(|hh| self.hit_summary(tree, &hh)),
            "reasons": reasons,
        }))
    }

    /// `ui.getAppliedStyles` — the cascade's answer for one node.
    ///
    /// The other half of "why does it look like this". `src` provenance
    /// says *where the node came from*; this says what the stylesheet
    /// resolved for it, which is the question a wrong colour or a
    /// surprising size actually raises. Reported from the same `Style`
    /// row layout reads, not from a re-run of the cascade.
    fn applied_styles(&self, tree: &TreeRef, params: &Value) -> RpcResult {
        let ix = Index::build(tree);
        let e = resolve_one(&ix, selector_param(params)?)?;
        let Some(i) = e.idx else {
            return Err((
                INVALID_PARAMS,
                "instances share their template's style row; ask for the template".into(),
                Value::Null,
            ));
        };
        let s = &tree.styles[i];
        let st = &tree.states[i];
        let color = |c: fulgurite::Color| json!([c.0, c.1, c.2, c.3]);
        Ok(json!({
            "index": i,
            "width": format!("{:?}", s.width),
            "height": format!("{:?}", s.height),
            "padding": [s.padding.left, s.padding.top, s.padding.right, s.padding.bottom],
            "spacing": s.spacing,
            "color": color(s.color),
            "background": color(s.background),
            "radius": s.radius,
            "font_size": s.font_size,
            "font_weight": s.font_weight,
            "shadow": s.shadow,
            // M27/T27.1. Reported because a drive script has to be able
            // to ask "did the sheet's border reach this node" without
            // reading pixels — and because a `Style` field the agent
            // cannot see is a field no lint and no drive can check.
            "border_width": s.border_width,
            "border_color": color(s.border_color),
            // M80/T80.2: sixteenths of the font size, 0 for the face's
            // spacing -- so a drive can ask whether a line-height rule
            // reached the node, for the reason the border is here.
            "line_height": s.line_height,
            // M80/T80.3: `Wrap`, `Clip` or `Ellipsis`, for the same reason.
            "overflow": format!("{:?}", s.text_flow.overflow()),
            // M63/T63.3: `Start`, `Center` or `End`.
            "text_align": format!("{:?}", s.text_flow.align()),
            // M86/T86.1: tens of ms, 0 for instant -- so a drive can
            // refuse to test a transition the sheet never set (T86.3's
            // setup check) without reading pixels.
            "transition": s.transition,
            // M63/T63.4: the alpha out of 255 the subtree paints at, 255
            // for opaque (and on a build that keeps no opacity).
            "opacity": s.opacity.alpha(),
            "align": format!("{:?}", s.align),
            "visible": s.visible,
            "disabled": s.disabled,
            // The interaction state that changes what is painted (C6),
            // so a screenshot taken mid-gesture can be explained.
            "state": {
                "pressed": st.pressed,
                "hovered": st.hovered,
                "focused": st.focused,
                // Effective, as dispatch decides it: the node's or an
                // ancestor's (M91, R-l-2). The sheet's own value for this
                // node is the top-level `disabled` above.
                "disabled": fulgurite::pass::disabled_at(tree.table, tree.states, i),
                "painted_background": color(st.bg),
                // M86/T86.1: the running transition's level, `0` when
                // settled (`NodeState::paint_mix`'s low 16 bits).
                "pointer_mix": st.paint_mix & 0xFFFF,
                // M63/T63.4: the node's own fade, 255 minus its alpha
                // (`ops::fade_of`); `0` is opaque.
                "fade": fulgurite::ops::fade_of(st),
            },
        }))
    }

    /// `ui.probe` — what is under a point: the hit test a click asks
    /// (plan E1), not the AccessKit snapshot, so probe and click cannot
    /// disagree about what is under a point. **`hit` is
    /// [`AgentHost::hit_at`]** through [`Agent::dispatch_input`], overlays
    /// first as a click's dispatch has them (M96/T96.16, R-j-agent-1: it
    /// was the plain tree walk, and named the node under an open menu
    /// while a click there landed on the menu). The tree-only
    /// [`Agent::dispatch`] has no host and walks the tree.
    fn probe(&self, tree: &TreeRef, params: &Value, hit: &dyn Fn(f32, f32) -> Option<Hit>) -> RpcResult {
        let (x, y) = (coord(f64_param(params, "x")?, "x")?, coord(f64_param(params, "y")?, "y")?);
        match hit(x, y) {
            Some(h) => Ok(self.hit_summary(tree, &h)),
            None => Ok(Value::Null),
        }
    }

    /// A hit rendered with the same node ids `observe` uses, so agents can
    /// carry ids between `ui.getTree` and `ui.probe`.
    fn hit_summary(&self, tree: &TreeRef, h: &Hit) -> Value {
        let mut o = self.node_ident(tree, h.node);
        let st = &tree.states[h.node as usize];
        o.insert(
            "bounds".into(),
            json!([st.pos.x, st.pos.y, st.pos.x + st.size.w, st.pos.y + st.size.h]),
        );
        match h.inner {
            // Through `observe::instance_id`, not a fourth hand-written
            // copy of the bit layout — the comment here used to say it
            // mirrored a Repeat method deleted in M0,
            // and nothing checked the copies agreed (F4.4).
            Some(inn) => {
                let id = fulgurite::observe::instance_id(
                    h.node as u64 + 1,
                    inn.row,
                    inn.node as usize,
                );
                o.insert("id".into(), id.into());
                o.insert("row".into(), inn.row.into());
                o.insert("inner".into(), inn.node.into());
            }
            None => {
                o.insert("id".into(), (h.node as u64 + 1).into());
            }
        }
        Value::Object(o)
    }

    fn probe_region(&self, tree: &TreeRef, params: &Value) -> RpcResult {
        let (x, y) = (f64_param(params, "x")?, f64_param(params, "y")?);
        let (w, h) = (f64_param(params, "w")?, f64_param(params, "h")?);
        let ix = Index::build(tree);
        let hits: Vec<Value> = ix
            .entries
            .iter()
            .filter(|e| e.intersects(x, y, w, h))
            .take(100)
            .map(|e| ix.summary(e))
            .collect();
        Ok(Value::Array(hits))
    }

    /// P3: conditions currently true of the frame. Reads the set the
    /// audit computed at the last frame boundary, so the query is free.
    /// How many findings the last frame carried — for benchmarks that
    /// need to state the shape of the tree they measured.
    pub fn finding_count(&self) -> usize {
        self.auditor.current().len()
    }

    fn lint(&self, tree: &TreeRef) -> Value {
        let mut findings: Vec<Value> = self
            .auditor
            .current()
            .iter()
            .map(|f| {
                let mut o = self.node_ident(tree, f.idx);
                // Inside the owner's arena (M102/T102.3): the data row and
                // the template node, so two rows' findings are two keys.
                if let Some((row, inner)) = f.in_row() {
                    o.insert("row".into(), row.into());
                    o.insert("inner".into(), inner.into());
                }
                o.insert("code".into(), f.code.into());
                o.insert("message".into(), f.message().into());
                o.insert("detail".into(), f.detail());
                Value::Object(o)
            })
            .collect();
        // W1010 (M25/T25.2): per *rule*, not per node — the rule is what
        // is wrong, and an unmatched one has no node to name.
        for f in tree.sheet_findings {
            let Some(rule) = tree.sheet.get(f.rule) else { continue };
            let selector = format!("{:?}", rule.selector);
            // W1012 (M55/T55.5): a length the cascade repaired instead of
            // applying. Per rule and field, like W1010: the value is the
            // rule's.
            if let fulgurite::style::SheetIssue::Repaired(x) = f.issue {
                let to = if x.field == "padding" {
                    "0 for that edge"
                } else {
                    "that field's type default"
                };
                findings.push(json!({
                    "code": audit::codes::NON_FINITE_STYLE,
                    "rule": f.rule,
                    "selector": selector,
                    "message": format!(
                        "stylesheet rule {} ({selector}) sets {} to {}, which cannot be laid \
                         out; the cascade used {to} instead",
                        f.rule, x.field, x.value()
                    ),
                    "detail": { "field": x.field, "value": x.value().to_string() },
                }));
                continue;
            }
            let (message, fields) = match f.issue {
                fulgurite::style::SheetIssue::Unmatched => (
                    format!(
                        "stylesheet rule {} ({selector}) matches no node — check its spelling \
                         against the tree's kinds and ids (built-in kinds are lowercase)",
                        f.rule
                    ),
                    Vec::new(),
                ),
                fulgurite::style::SheetIssue::Unread(set) => {
                    let names: Vec<&str> = set.names().collect();
                    (
                        format!(
                            "stylesheet rule {} ({selector}) sets {} but no node it matches reads it",
                            f.rule,
                            names.join(", ")
                        ),
                        names,
                    )
                }
                fulgurite::style::SheetIssue::Repaired(_) => unreachable!("reported above"),
            };
            findings.push(json!({
                "code": audit::codes::SHEET_NO_EFFECT,
                "rule": f.rule,
                "selector": selector,
                "message": message,
                "detail": { "fields": fields },
            }));
        }
        // W1011 (M27/T27.3): two nodes with the same author id. Static —
        // it reads the const table and nothing else — so it is computed
        // here rather than by the per-frame auditor.
        //
        // **Asked of the resolver, since M91 (R-agent-5).** A duplicate
        // is only *unaddressable* when no selector can separate it, and
        // the most specific id selector a node has is the chain of its
        // id-bearing ancestors: `#a > #b > #x`. That chain is resolved,
        // and a node whose chain is ambiguous is reported. Two
        // `#chooser-trigger`s under `#a` and `#b` resolve one each
        // (M27/T27.0's third landing: the lint must not cry wolf at the
        // pattern the descendant step exists to support). Before this
        // the lint scoped an id to its nearest owner with an id, which
        // `>` does not: `#a > #x` matches at any depth, so an `#x` under
        // `#a` beside another under `#a > #b` was silent and had no
        // selector at all.
        //
        // One finding per set of nodes that cannot be told apart, on the
        // last of them, naming the first.
        let ix = Index::build(tree);
        // The chain of a node's id-bearing ancestors, outermost first.
        let chain_of = |i: usize| -> String {
            let mut chain = vec![tree.table[i].wid];
            let mut k = i;
            while tree.table[k].parent != fulgurite::desc::NO_PARENT {
                k = tree.table[k].parent as usize;
                if !tree.table[k].wid.is_empty() {
                    chain.push(tree.table[k].wid);
                }
            }
            chain.iter().rev().map(|w| format!("#{w}")).collect::<Vec<_>>().join(" > ")
        };
        let ambiguous = |sel: &str| match resolve_one(&ix, sel) {
            Err((AMBIGUOUS, _, data)) => {
                let mut with: Vec<u64> = data["candidates"]
                    .as_array()
                    .map(|c| c.iter().filter_map(|e| e["index"].as_u64()).collect())
                    .unwrap_or_default();
                with.sort_unstable();
                Some(with)
            }
            _ => None,
        };
        let mut reported: Vec<Vec<u64>> = Vec::new();
        for (i, d) in tree.table.iter().enumerate() {
            // An id on one node only resolves to it: the resolver is asked
            // only about ids the table holds twice, which kept a lint of
            // the showcase about five times cheaper than asking of every
            // id (M91, R-agent-5's commit has the figures).
            if d.wid.is_empty() || tree.table.iter().filter(|e| e.wid == d.wid).nth(1).is_none() {
                continue;
            }
            let selector = chain_of(i);
            let Some(with) = ambiguous(&selector) else { continue };
            if reported.contains(&with) {
                continue;
            }
            // Report on the set's last ambiguous member, as the lint
            // always has: a later one that is ambiguous too will.
            if with.iter().any(|&j| j as usize > i && ambiguous(&chain_of(j as usize)).is_some()) {
                continue;
            }
            let first = with.iter().copied().find(|&j| j as usize != i).unwrap_or(i as u64);
            reported.push(with);
            let mut o = self.node_ident(tree, i as u32);
            o.insert("code".into(), audit::codes::DUPLICATE_ID.into());
            o.insert(
                "message".into(),
                format!(
                    "author id `{}` is on node {i} and node {first}, and no selector tells them \
                     apart: its most specific one, `{selector}`, matches both — neither \
                     `#{}` nor any `#owner > #{}` addresses node {i}",
                    d.wid, d.wid, d.wid
                )
                .into(),
            );
            o.insert("detail".into(), json!({ "wid": d.wid, "first": first, "selector": selector }));
            findings.push(Value::Object(o));
        }
        json!({ "frame": self.frame, "findings": findings })
    }

    /// P3's push half: transitions, paged like Lumen's `app.logs`.
    fn logs(&self, params: &Value) -> RpcResult {
        let (since, foreign) = self.cursor(params)?;
        let (entries, truncated) = self.auditor.log_since(since);
        let entries: Vec<Value> = entries
            .iter()
            .map(|e| {
                let mut o = json!({
                    "frame": e.frame,
                    "event": e.event,
                    "code": e.code,
                    "index": e.idx,
                    "message": e.message,
                });
                if e.row != audit::MAIN {
                    o["row"] = e.row.0.into();
                    o["inner"] = e.row.1.into();
                }
                o
            })
            .collect();
        // `reset`: a cursor past this agent's frame, as `ui.lastChange`
        // flags it (M94/T94.21, R-h-agent-2's sibling).
        Ok(json!({
            "frame": self.frame,
            "since": since,
            "entries": entries,
            "truncated": truncated,
            "reset": since > self.frame || foreign,
        }))
    }

    /// The identity block every node-bearing response carries: index,
    /// kind, author id, and the source line to edit.
    fn node_ident(&self, tree: &TreeRef, idx: u32) -> Map<String, Value> {
        let mut o = Map::new();
        let i = idx as usize;
        o.insert("index".into(), i.into());
        if let Some(d) = tree.table.get(i) {
            o.insert("kind".into(), tree.seeds[i].kind.into());
            if !d.wid.is_empty() {
                o.insert("wid".into(), d.wid.into());
            }
            if !d.src.file.is_empty() {
                o.insert("src".into(), format!("{}:{}", d.src.file, d.src.line).into());
            }
        }
        o
    }

    /// `since` defaults to the previous frame, so a bare call means
    /// "what changed in the last frame".
    ///
    /// **The contract with `input.*`** — M48/T48.1 (R13-F3): a reply's
    /// `frame` is the first journal frame that includes its input
    /// ([`Agent::reply_frame`]), so `since = frame - 1` finds what the
    /// input changed once that frame has been drawn.
    fn since_param(&self, params: &Value) -> u64 {
        params.get("since").and_then(Value::as_u64).unwrap_or_else(|| self.frame.saturating_sub(1))
    }

    /// **A reply that names a journal frame names its session** —
    /// M95/T95.18 (R-i-agent-4): any result object with a `frame` gains
    /// `session`, so the client holding the frame as a cursor holds whose
    /// it is.
    fn stamped(&self, mut result: Value) -> Value {
        if let Some(o) = result.as_object_mut() {
            if o.contains_key("frame") {
                o.insert("session".into(), self.session().into());
            }
        }
        result
    }

    /// This agent's session as the wire carries it: 16 hex digits, a
    /// string because a JSON number past 2^53 does not survive every
    /// client.
    pub fn session(&self) -> String {
        format!("{:016x}", self.session)
    }

    /// The cursor a request names: `since` ([`Agent::since_param`]), and
    /// whether its `session` is another agent's — M95/T95.18
    /// (R-i-agent-4). A foreign cursor is read from the start, `since`
    /// 0, and its answer is flagged `reset`; without `session` the cursor
    /// is taken as this session's (the M94 rule, a cursor past the newest
    /// frame, still flags the case it can see). A `session` that is not a
    /// string is refused.
    fn cursor(&self, params: &Value) -> Result<(u64, bool), (i64, String, Value)> {
        let foreign = match params.get("session") {
            None | Some(Value::Null) => false,
            Some(Value::String(s)) => *s != self.session(),
            Some(v) => {
                return Err((INVALID_PARAMS, "`session` is the string a reply named".into(), v.clone()));
            }
        };
        Ok(if foreign { (0, true) } else { (self.since_param(params), false) })
    }

    /// P2: what changed since a frame, from the state diff — the
    /// agent-facing purpose of Lumen's dependency-graph queries, without
    /// a dependency graph.
    fn last_change(&self, tree: &TreeRef, params: &Value) -> RpcResult {
        let (since, foreign) = self.cursor(params)?;
        let report = self.journal.since(since);
        let changed: Vec<Value> = report
            .changed
            .iter()
            .map(|c| {
                // The focus ring is no node (M99/T99.2): an entry of its own
                // kind, with no index, whose geometry is the ring's rect.
                let mut o = if c.idx == journal::RING {
                    let mut o = Map::new();
                    o.insert("kind".into(), "focusRing".into());
                    o
                } else {
                    self.node_ident(tree, c.idx)
                };
                o.insert("change".into(), change_kind(c).into());
                o.insert(
                    "old".into(),
                    json!({ "size": [c.old.size.w, c.old.size.h], "pos": [c.old.pos.x, c.old.pos.y] }),
                );
                o.insert(
                    "new".into(),
                    json!({ "size": [c.new.size.w, c.new.size.h], "pos": [c.new.pos.x, c.new.pos.y] }),
                );
                Value::Object(o)
            })
            .collect();
        Ok(json!({
            "frame": self.frame,
            "since": since,
            "changed": changed,
            "truncated": report.truncated,
            "reset": report.reset || foreign,
            "oldest_frame": report.oldest_frame,
        }))
    }

    /// The union of everything that changed — Lumen's `ui.lastDamage`,
    /// derived from the same diff rather than from paint bookkeeping.
    ///
    /// **Logical pixels**, because the journal is `NodeState` geometry.
    /// It is which *nodes* changed, not what the surface redrew: that is
    /// retention's, in physical pixels (M40/T40.1), and it reaches the
    /// agent only as `app.perf`'s `damaged_px`. The two agree at a scale
    /// of 1.0 and nowhere else (`docs/damage-amplification-decision.md`).
    fn last_damage(&self, params: &Value) -> RpcResult {
        let (since, foreign) = self.cursor(params)?;
        let report = self.journal.since(since);
        let rect = journal::damage(&report.changed);
        let regions = journal::damage_regions(&report.changed);
        Ok(json!({
            "frame": self.frame,
            "since": since,
            // **`rect` is the bounding box of `regions`, and is the
            // weaker answer.** Kept because it is what every existing
            // caller reads, but a bound computed against it is a bound
            // against the wrong quantity: two small changes at opposite
            // corners bound to the whole window. Use `regions`.
            "rect": rect.map(|r| json!([r[0], r[1], r[2], r[3]])).unwrap_or(Value::Null),
            "regions": regions.as_slice().iter()
                .map(|r| json!([r[0], r[1], r[2], r[3]]))
                .collect::<Vec<_>>(),
            "nodes": report.changed.len(),
            "truncated": report.truncated,
            "reset": report.reset || foreign,
        }))
    }

    /// `app.diagnostics`: the frame, node counts, repeaters and byte
    /// sizes — and `process`, which a tree alone answers with
    /// `{"supported": false}` and a host replaces with
    /// [`AgentHost::process_info`] (pid, exe, strategy, features; M42).
    fn diagnostics(&self, tree: &TreeRef) -> Value {
        let ix = Index::build(tree);
        let rigid = tree.table.iter().filter(|d| d.is_rigid()).count();
        let containers = tree.table.iter().filter(|d| d.is_container()).count();
        let repeaters: Vec<Value> = (0..tree.table.len())
            .filter_map(|i| {
                let mut s = fulgurite::desc::NodeStats::default();
                tree.root.node(i).stats(&mut s);
                s.items.map(|items| {
                    json!({
                        "index": i,
                        "rows": items,
                        "window": s.materialized.unwrap_or(0),
                    })
                })
            })
            .collect();
        json!({
            "frame": self.frame,
            "nodes": tree.table.len(),
            "total_nodes": ix.entries.len(),
            "rigid": rigid,
            "containers": containers,
            "repeaters": repeaters,
            "table_bytes": std::mem::size_of_val(tree.table),
            "state_bytes": std::mem::size_of_val(tree.states),
            // A tree alone cannot say which process it is in; the
            // host-aware branch of `dispatch_input` replaces this with
            // `AgentHost::process_info` (M42/T42.1).
            "process": { "supported": false },
        })
    }
}

/// One past the last table node under `i`: descendants follow their
/// ancestor contiguously in the table, so this walks forward until a node
/// whose parent chain does not reach `i` (M42/T42.6, `ui.resolve`'s
/// `subtree`).
fn subtree_end(table: &[fulgurite::desc::NodeDesc], i: usize) -> usize {
    let under = |mut j: usize| loop {
        let p = table[j].parent;
        if p == fulgurite::desc::NO_PARENT || (p as usize) < i {
            return false;
        }
        if p as usize == i {
            return true;
        }
        j = p as usize;
    };
    let mut end = i + 1;
    while end < table.len() && under(end) {
        end += 1;
    }
    end
}

fn change_kind(c: &Coalesced) -> &'static str {
    match (c.geometry, c.content) {
        (true, true) => "both",
        (true, false) => "geometry",
        _ => "content",
    }
}

/// The plain tree walk, for the tree-only [`Agent::dispatch`], which has
/// no host to ask about overlays (M96/T96.16). [`Agent::dispatch_input`]
/// asks [`AgentHost::hit_at`] instead; `tests/agent_overlay_hit.rs` (in
/// `fulgurite-shell`) holds every other hit test in this file to that.
fn tree_hit(tree: &TreeRef, x: f32, y: f32) -> Option<Hit> {
    pass::hit_test(tree.root, tree.states, x, y)
}

/// The mutable host surface the `input.*` methods need.
///
/// It hands out the tree view as well as taking events, because the tree
/// lives *inside* the host: a caller cannot hold a `TreeRef` borrowed
/// from the host and pass `&mut host` at the same time. Handing the view
/// out per call keeps each read borrow short and ends it before anything
/// mutates.
///
/// Synthesized input enters the same queue as OS input, and `pump` is the
/// host's ordinary frame step — so nothing an agent does can take a path
/// a real user could not.
/// What `input.*` needs from whatever is driving the frames.
///
/// Named `AgentHost`, not `Host`: `fulgurite_shell::Host<A>` is a
/// different thing at the same layer, and two public types sharing a
/// name is a documentation hazard even before anything implements both
/// (`docs/plan-review-fixes.md` F6.5).
///
/// **Implemented by the shell's `session::Live`** since M37 — the live
/// window's view of a session, behind the shell's `agent` feature,
/// so a binary that does not ask for the agent does not unify `observe`
/// in (F2.5) — and by test hosts here. This paragraph said nothing
/// implemented it outside a test mock until M48/T48.14 found it stale.
pub trait AgentHost {
    fn tree(&self) -> TreeRef<'_>;

    /// Physical pixels per logical pixel (M10b).
    ///
    /// Everything this protocol reports as geometry is **logical**;
    /// `ui.screenshot` returns **physical** pixels. A client that
    /// compares one to the other — `scripts/ui_check.py` does, for
    /// centring, edges and contrast — must scale, and cannot unless the
    /// host says by how much. Reported through `app.diagnostics` and
    /// alongside every screenshot.
    fn scale(&self) -> f32 {
        1.0
    }
    /// The last rendered frame as RGBA8, if this host renders. `None`
    /// for a host that only lays out — which is what `ui.screenshot`
    /// reports as an error rather than a blank image. `&mut self` since
    /// M88/T88.2: a window on the GPU backend reads its target back on
    /// each call, so ask once per answer.
    fn frame(&mut self) -> Option<(u32, u32, &[u8])> {
        None
    }

    /// The pixels **actually on screen**, read back from the window's
    /// surface, if this host can.
    ///
    /// Not the same thing as [`AgentHost::frame`], and the difference is
    /// the point. `frame` returns the renderer's canvas — what the app
    /// *believes* it drew. This returns what the display server holds.
    /// Everything between the two (the blit, the damage rects, the
    /// present, the buffer's age) is invisible to every other method
    /// here, and on 2026-09-04 a bug in exactly that gap put another
    /// window's pixels on screen while `ui.screenshot`, `ui.lint` and
    /// every live check reported a perfect frame.
    ///
    /// `None` where a platform cannot read a window back (softbuffer
    /// implements it on X11 and Web only), so a caller must treat an
    /// absent answer as "not checkable here", never as "matches".
    fn presented(&mut self) -> Option<(u32, u32, Vec<u8>)> {
        None
    }

    /// Repaint the whole frame, ignoring damage, and present it — M57/D6.
    /// A drive compares the frame before and after: an incrementally
    /// damaged frame must equal a full repaint of the same state. `false`
    /// where a host cannot, which a caller reads as "not checkable here".
    fn repaint_all(&mut self) -> bool {
        false
    }
    /// **Where a press at `(x, y)` would land** — M95/T95.18
    /// (R-i-agent-1). The pointer methods ask it before they queue the
    /// press, and answer with the node and whether it is the one their
    /// selector named; `input.fill` refuses on it.
    ///
    /// Provided as the plain tree walk. A host that paints overlays
    /// (popups, menus, veils) answers with them on top, as its dispatch
    /// does (`pass::hit_test_overlaid`), or a row inside an open popup
    /// reads as covered by whatever lies beneath it.
    fn hit_at(&self, x: f32, y: f32) -> Option<Hit> {
        let tree = self.tree();
        pass::hit_test(tree.root, tree.states, x, y)
    }
    fn enqueue(&mut self, ev: Event);
    /// How many events this host's queue holds between two pumps —
    /// M92/T92.99 (R-g-close-20). A burst (`input.type`, `input.fill`) is
    /// fed half of it at a time, so what the host had queued already
    /// still fits.
    ///
    /// **Required**: the capacity is the program's since T92.99, and a
    /// provided answer of 64 would feed a host that holds sixteen thirty-
    /// two events between pumps, half of them refused.
    fn input_capacity(&self) -> usize;
    /// Drain the queue, re-lay out, record the frame.
    ///
    /// Returns the frame's number **and whether any node took an event**
    /// — `Host::pump`'s own answer, which this discarded until
    /// M27/T27.11.
    ///
    /// The second half is the only direct answer to "did that input
    /// land". Everything else a drive can ask is a *consequence*: a
    /// changed value, a damaged rect, a different readout — and an
    /// action whose correct outcome is that nothing happens has no
    /// consequence to check, so "it landed" and "it did nothing" were
    /// indistinguishable. `Tree`'s "pressing a leaf does nothing" stayed
    /// green under an injection that made a leaf toggle, because a leaf
    /// has no children and folding its bit changes nothing anyone can
    /// see. It reports, and now that is visible.
    ///
    /// **Required, not provided.** A default of `(self.pump(), false)`
    /// would make every test double answer "nothing was handled" and be
    /// believed — the provided-method trap `Deferring` fell into, one
    /// trait over.
    fn pump(&mut self) -> (u64, bool);

    /// **Hand `agent` the frame just pumped** — M99/T99.4 (R-n-agent-4):
    /// call [`Agent::frame_done`] (or [`Agent::frame_done_measured`], with
    /// the measure and scale the host laid out with) on a [`TreeMut`] over
    /// this host's tree, and answer `true`. Answer `false` for a host that
    /// cannot lend its tree mutably, and the caller says the per-frame
    /// answers are absent rather than writing empty ones.
    ///
    /// [`harness::TestApp`] calls it after every step that pumps, on the
    /// agent it holds. A window's own agent is fed by its loop
    /// (`Session::agent_frame_done`), so the live endpoint never calls
    /// this: a second call there would count each frame twice.
    ///
    /// **Required, not provided.** A provided `false` would leave every
    /// host the harness drives answering "no frame", which is the defect
    /// this method closes: the harness's agent was never handed a frame,
    /// so a failure trace's `ui.lint` could hold no per-frame audit code
    /// and its `ui.lastChange` and `ui.lastDamage` answered empty.
    fn frame_to(&mut self, agent: &mut Agent) -> bool;

    /// Paste `text` into the focused node as one edit, then draw the
    /// frame — M45/T45.7, the `input.paste` method. Returns the frame's
    /// number and the characters the node kept (`Host::paste_with`).
    ///
    /// `None` by default, for a host that cannot paste, which the method
    /// reports as an error rather than as "kept nothing": a drive that
    /// asserted an empty paste against a host that never pasted would be
    /// proving nothing.
    fn paste(&mut self, text: &str) -> Option<(u64, usize)> {
        let _ = text;
        None
    }

    /// **Show node `node`, or `rect` from it, in every scroller around
    /// it** — M99/T99.5 (R-n-agent-5), the `input.scrollIntoView` method:
    /// the framework's reveal request (`pass::reveal`), which each
    /// scroller answers on its own axis. `rect` is a repeater row's bounds
    /// in logical window coordinates, with `node` its repeater. `Some`
    /// whether any scroller moved; the caller pumps to lay them out.
    ///
    /// `None` by default, for a host that cannot, which the method reports
    /// as an error rather than as "already in view". The method scrolled
    /// by synthesized vertical wheels until M99, so a horizontal scroller
    /// never moved and answered unreachable. **A forwarding host must
    /// forward this**, or every reveal through it is refused.
    fn reveal(&mut self, _node: usize, _rect: Option<[f32; 4]>) -> Option<bool> {
        None
    }

    /// **A row's Click, run as the row's own activation** — M99/T99.7
    /// (R-n-shell-1): `owner`'s arena row `row` at template node
    /// `template` (`fulgurite::observe::instance_of`'s three fields), the
    /// window's route for a platform's Click (`Host::activate_row`).
    /// `input.invokeAction` on a row asks this; it pressed the row's
    /// centre until M99, which reached whatever lay there. `None` from a
    /// host that lends no route, which the method refuses by name. **A
    /// forwarding host must forward this.**
    fn activate_row(&mut self, _owner: u32, _row: u64, _template: u32) -> Option<bool> {
        None
    }

    /// Swap the palette looks are resolved against — M25/T25.3, the
    /// `app.setPalette` method.
    ///
    /// Returns whether the host applied it. `false` by default, for a host
    /// with no palette to set, which the method reports rather than
    /// pretending: a provided method that silently succeeds is how an
    /// agent comes to believe a window changed when it did not.
    fn set_palette(&mut self, _palette: fulgurite::style::Palette) -> bool {
        false
    }

    /// **The palettes `app.setPalette` selects from, by name** —
    /// M62/T62.3. [`Palette::NAMED`](fulgurite::style::Palette::NAMED) by
    /// default, the core's three, so a host with no list of its own
    /// answers the names it always did and `high-contrast` besides. A host
    /// whose program names its palettes answers those: the shell's session
    /// returns `Host::palettes`. **A forwarding host must forward this**,
    /// or the agent selects the core's palette under a theme's name.
    fn palettes(&self) -> &[(&'static str, fulgurite::style::Palette)] {
        fulgurite::style::Palette::NAMED
    }

    /// Route one input-method step to the focused node — M48/T48.13, the
    /// `input.compose` method; `Some(changed)`. **`None` by default, for
    /// a host that cannot**, which the method reports as an error rather
    /// than as "nothing changed".
    fn compose(&mut self, _c: fulgurite::event::Composition<'_>) -> Option<bool> {
        None
    }

    /// **Whether anything is still moving** — M48/T48.2, the
    /// `ui.waitSettled` method (`docs/plan-agent-truth.md` §2.2).
    ///
    /// An object with `settled` and each term that decided it —
    /// `animating`, `more_deferred`, `pending_tasks`,
    /// `next_deadline_ms`, `subscriptions` — so a caller told "no" learns
    /// why. The agent adds `frame`.
    ///
    /// **`None` by default, which the method reports as `settled: null`:
    /// "this host cannot say".** Not `false`, which would make every poll
    /// spin to its timeout, and not `true`, which is the defect this
    /// replaced: `ui.waitSettled` answered `true` in every state under a
    /// comment saying no animation scheduler existed, long after
    /// `App::tick` and the task inbox made one (R13-F1). Provided rather
    /// than required for the reason [`AgentHost::process_info`] gives:
    /// every implementor is a leaf holding a host, and the default says
    /// it does not know.
    fn settled(&mut self) -> Option<Value> {
        None
    }

    /// The shadow oracle's report — M34/T34.1, the `app.shadow` method.
    ///
    /// `None` by default, for a host built without the oracle, which the
    /// method reports as `supported: false` rather than as "no
    /// divergence": a drive that asserted "quiet" against a host that
    /// never compared anything would be proving nothing.
    fn shadow(&self) -> Option<Value> {
        None
    }

    /// The painted text's contrast, within `rect` (logical px) or over the
    /// whole frame — M54/T54.5, the `ui.contrast` method. `None` from a
    /// host with no display list to read, reported as `supported: false`.
    fn contrast(&self, _rect: Option<[f32; 4]>) -> Option<Value> {
        None
    }

    /// The panic being shown, if any — M36/T36.3, the `app.failure`
    /// method. `{"supported": false}` by default, for a host that cannot
    /// recover, so a drive does not mistake "cannot say" for "no panic".
    fn failure(&self) -> Value {
        json!({ "supported": false })
    }

    /// Retry after a panic — the `app.retry` method. `false` by default.
    fn retry(&mut self) -> bool {
        false
    }

    /// Which process this is — M42/T42.1, the `process` block of
    /// `app.diagnostics`: `{"supported": true, "strategy", "features",
    /// "pid", "exe", "os"}`, built by [`process_block`].
    ///
    /// **Provided**, with `{"supported": false}` as its default, and that
    /// is safe here for a reason the provided-method rule names: every
    /// implementation of this trait is a *leaf* that holds a host, not a
    /// wrapper that could forward, and the drive harness refuses
    /// `supported: false` (`scripts/live/launch.py`, rule 2 of
    /// `docs/plan-drive-identity.md` §0). A window that forgets to
    /// implement it fails loudly on its first drive.
    ///
    /// It exists because a drive could not tell which process it drove:
    /// the strategy was a label the script set for itself, and a leftover
    /// window holding the port answered for a build that never bound
    /// (R18-F1).
    fn process_info(&self) -> Value {
        json!({ "supported": false })
    }

    /// How many input events the host's queue has ever dropped —
    /// M44/T44.5, reported in `app.diagnostics` and used by `input.type`
    /// and `input.fill` to say what actually arrived. `None` by default,
    /// for a host that cannot say, which the replies report as `null`
    /// rather than as zero.
    fn dropped_inputs(&self) -> Option<u32> {
        None
    }

    /// How many times the host was told each lifecycle step —
    /// M92/T92.54, `[suspended, resumed, low memory]`, the `lifecycle`
    /// block of `app.diagnostics`. `None` by default, for a host that
    /// cannot say, which the reply reports as `null`.
    fn lifecycle_seen(&self) -> Option<[u32; 3]> {
        None
    }

    /// What the application's deferred-work tables have refused, ever —
    /// M92/T92.36, the `deferred` block of `app.diagnostics`. An
    /// application sizes its own outbox, timers and subscription set,
    /// and a full one refuses and counts; this is how a drive sees a
    /// capacity chosen too small. `None` by default, for a host that
    /// cannot say, which the reply reports as `null` rather than as
    /// zeros. Provided for the reason [`AgentHost::process_info`] gives.
    fn refusals(&self) -> Option<fulgurite::deferred::Refusals> {
        None
    }

    /// How many text-measurer answers the host's layout has repaired,
    /// ever — M92/T92.96, the `layout_repairs` field of `app.diagnostics`
    /// (`fulgurite_shell::Host::layout_repairs`). `None` by default, for a
    /// host that cannot say, reported as `null`; provided for the reason
    /// [`AgentHost::process_info`] gives.
    fn layout_repairs(&self) -> Option<u32> {
        None
    }

    /// How many overlays — popups, menus, veils — the last painted frame
    /// deferred — M90/T90.2, the `open_overlays` field of
    /// `app.diagnostics`. `None` by default, for a host that cannot say,
    /// reported as `null`; provided for the reason
    /// [`AgentHost::process_info`] gives (every implementor is a leaf).
    ///
    /// It exists for the secondary-button leg of `just widget-drive`: a
    /// right press outside every open overlay dismisses them, as a left
    /// press does, so "a right click changes nothing" is a claim only
    /// about a window with none open.
    fn open_overlays(&self) -> Option<usize> {
        None
    }

    /// Deliver a pending hover intent now instead of after `LINGER_MS` --
    /// `input.hover` with `rest: true`. `Some(delivered)`, or `None` by
    /// default, for a host with no hover-intent clock, which the method
    /// refuses rather than answering as if the pointer had rested.
    /// Provided for the reason [`AgentHost::process_info`] gives.
    fn rest(&mut self) -> Option<bool> {
        None
    }
}

/// The `process` block an [`AgentHost::process_info`] returns: the host's
/// invalidation strategy (its `type_name`), the features the build was
/// compiled with, and the pid and executable **as the process itself
/// reports them** — which is the point: a label the drive script sets for
/// itself proves nothing (M42/T42.1).
///
/// `os` is the target the binary was built for (`std::env::consts::OS`):
/// a drive that reaches an endpoint through a forwarded port, as the
/// Android leg does through `adb forward`, asserts it, so a desktop window
/// left holding the port cannot answer for the phone's (M92/T92.50).
pub fn process_block(strategy: &str, features: &[&str]) -> Value {
    json!({
        "supported": true,
        "strategy": strategy,
        "features": features,
        "pid": std::process::id(),
        "exe": std::env::current_exe().ok().map(|p| p.display().to_string()),
        "os": std::env::consts::OS,
    })
}

/// The keys `input.key` names. PageUp and PageDown since M44/T44.10: a
/// list's active row and a scroll view both answer them, and a drive that
/// could not press them could not check either.
/// `input.key`'s `mods`: a list of modifier names (M45/T45.6).
fn parse_mods(v: &Value) -> Result<fulgurite::event::Mods, (i64, String, Value)> {
    use fulgurite::event::Mods;
    let bad = || (INVALID_PARAMS, "`mods` is a list of \"shift\", \"ctrl\", \"alt\", \"meta\"".into(), v.clone());
    let mut m = Mods::NONE;
    for name in v.as_array().ok_or_else(bad)? {
        m = m.with(match name.as_str() {
            Some("shift") => Mods::SHIFT,
            Some("ctrl") => Mods::CTRL,
            Some("alt") => Mods::ALT,
            Some("meta") => Mods::META,
            _ => return Err(bad()),
        });
    }
    Ok(m)
}

/// Named keys; any single character is also a key, `Key::Char` —
/// M57/B8, so a shortcut (`a` with `mods: ["ctrl"]`) can be driven.
const KEY_NAMES: [&str; 28] = [
    "Enter",
    "Space",
    "Escape",
    "Tab",
    "Backspace",
    "Delete",
    "Left",
    "Right",
    "Up",
    "Down",
    "Home",
    "End",
    "PageUp",
    "PageDown",
    // M90/T90.3 (second review G21): Shift+F10 and the Menu key are how
    // a keyboard asks for a context menu, and "F10" was an unknown key.
    "Menu",
    "F1",
    "F2",
    "F3",
    "F4",
    "F5",
    "F6",
    "F7",
    "F8",
    "F9",
    "F10",
    "F11",
    "F12",
    "a single character",
];

fn parse_key(name: &str) -> Option<Key> {
    Some(match name {
        "Enter" => Key::Enter,
        "Space" => Key::Space,
        "Escape" => Key::Escape,
        "Tab" => Key::Tab,
        "Backspace" => Key::Backspace,
        "Delete" => Key::Delete,
        "PageUp" => Key::PageUp,
        "PageDown" => Key::PageDown,
        "Left" => Key::Left,
        "Right" => Key::Right,
        "Up" => Key::Up,
        "Down" => Key::Down,
        "Home" => Key::Home,
        "End" => Key::End,
        "Menu" => Key::Menu,
        // `F1` to `F12`, as `Key::F(n)` (M90/T90.3); `F0` and `F13` are
        // unknown keys, refused naming the value.
        f if f.len() > 1 && f.starts_with('F') && f[1..].bytes().all(|b| b.is_ascii_digit()) => match f[1..].parse::<u8>() {
            Ok(n @ 1..=12) => Key::F(n),
            _ => return None,
        },
        // One character, lower-cased as a key is: `Key::Char` names the
        // key, and Shift is a modifier.
        _ => {
            let mut cs = name.chars();
            match (cs.next(), cs.next()) {
                (Some(c), None) if !c.is_control() => Key::Char(Key::fold_char(c)),
                _ => return None,
            }
        }
    })
}

// ---- snapshot index ---------------------------------------------------------

#[derive(Clone)]
struct Entry {
    id: u64,
    node: accesskit::Node,
    /// Main-table index, when this is not a synthesized instance node.
    idx: Option<usize>,
}

impl Entry {
    fn bounds(&self) -> Option<accesskit::Rect> {
        self.node.bounds()
    }
    fn intersects(&self, x: f64, y: f64, w: f64, h: f64) -> bool {
        self.bounds().is_some_and(|b| b.x0 < x + w && b.x1 > x && b.y0 < y + h && b.y1 > y)
    }
}

struct Index<'a> {
    tree: &'a TreeRef<'a>,
    entries: Vec<Entry>,
}

impl<'a> Index<'a> {
    fn build(tree: &'a TreeRef<'a>) -> Self {
        let mut nodes = Vec::with_capacity(tree.table.len());
        observe::emit_root(tree.table, tree.root, tree.states, &|i| (i + 1) as u64, &mut nodes);
        let entries: Vec<Entry> = nodes
            .into_iter()
            .map(|(nid, node)| {
                let idx = if nid.0 & (1 << 63) == 0 { Some((nid.0 - 1) as usize) } else { None };
                Entry { id: nid.0, node, idx }
            })
            .collect();

        Index { tree, entries }
    }

    fn summary_map(&self, e: &Entry) -> Map<String, Value> {
        let mut o = Map::new();
        o.insert("id".into(), e.id.into());
        o.insert("role".into(), format!("{:?}", e.node.role()).into());
        if let Some(v) = e.node.value() {
            o.insert("value".into(), v.into());
        }
        // **And the label.** `ui.getTree` has carried one since M15 and
        // this summary never did, so `ui.resolve` on a `Button` — which
        // publishes `set_label`, not `set_value` — answered with no text
        // at all. Anything reading a control's text through `resolve`
        // got the empty string and could not tell that from a control
        // with no text (M27/T27.9).
        if let Some(l) = e.node.label() {
            o.insert("label".into(), l.into());
        }
        if let Some(b) = e.bounds() {
            o.insert("bounds".into(), json!([b.x0, b.y0, b.x1, b.y1]));
        }
        // **And the state** — M48/T48.6 (R13-F4): `toggled`, `numeric`,
        // `expanded` and the rest, from the same function `ui.getTree`
        // uses (`observe::state_json`). This summary wrote a fixed set of
        // fields and dropped them, so `ui.resolve` on a checked box and
        // `ui.getLayout` on a moved slider could not tell.
        observe::state_json(&e.node, &mut o);
        if let Some(i) = e.idx {
            let d = &self.tree.table[i];
            o.insert("index".into(), i.into());
            // `[first, end)`: this node and every table node under it, which
            // the table stores contiguously. So a drive can ask whether a
            // change landed *on this widget* — `ui.lastChange` reports
            // indices — rather than anywhere in the frame (M42/T42.6).
            o.insert("subtree".into(), json!([i, subtree_end(self.tree.table, i)]));
            o.insert("kind".into(), self.tree.seeds[i].kind.into());
            // **What a stylesheet's widget states read** — M62/T62.7b:
            // `Node::style_state`, asked of the node itself rather than
            // through `observe`, so a drive can hold it against the
            // `toggled` and `expanded` above, which a widget publishes from
            // it (`observe::publish_style_state`). Present only when the
            // node answers one.
            let s = self.tree.root.node(i).style_state();
            let names: Vec<&str> = [
                (fulgurite::style::StateSet::CHECKED, "checked"),
                (fulgurite::style::StateSet::UNCHECKED, "unchecked"),
                (fulgurite::style::StateSet::EXPANDED, "expanded"),
                (fulgurite::style::StateSet::COLLAPSED, "collapsed"),
            ]
            .iter()
            .filter(|(b, _)| s.intersects(*b))
            .map(|(_, n)| *n)
            .collect();
            if !names.is_empty() {
                o.insert("styleState".into(), names.into());
            }
            if !d.wid.is_empty() {
                o.insert("wid".into(), d.wid.into());
            }
            if !d.src.file.is_empty() {
                o.insert("src".into(), format!("{}:{}", d.src.file, d.src.line).into());
            }
        }
        o
    }

    fn summary(&self, e: &Entry) -> Value {
        Value::Object(self.summary_map(e))
    }
}

// ---- selectors --------------------------------------------------------------

enum Term<'s> {
    Wid(&'s str),
    Kind(&'s str),
    /// `~text` — the text this node *shows* contains `text`.
    ///
    /// **Reaches a repeater row by what it shows** (M27/T27.0), because
    /// it matches the AccessKit node rather than the const table, and a
    /// row has no table entry of its own. It was the only term that
    /// could until `Row` (`%k`) named a row by index and `TextIs` (`~=`)
    /// by its whole text. It read `value()` alone until
    /// 2026-09-18, and `Button` publishes `set_label` — so `~Switch`
    /// missed a menu row by one field while matching the `Label` beside
    /// it. Both are "the text the user sees"; one term for both is the
    /// honest reading, and is why this is no longer called
    /// `ValueContains`.
    TextContains(std::borrow::Cow<'s, str>),
    /// `~=text` — the text is the *whole* label or value, trimmed.
    ///
    /// **Because one name can be a prefix of another** (M27/T27.12).
    /// `~RichText` matched both `RichText` and `RichTextEditor` the
    /// moment the second existed, and "click the row named RichText"
    /// stopped being expressible — for the drive and for any agent
    /// driving the same window. Contains stays the default because it
    /// is what a person reaching for a selector means; this is the
    /// escape hatch for when it is not.
    TextIs(std::borrow::Cow<'s, str>),
    /// `%k` — row *k* of the repeater this is inside (M24/T24.4).
    ///
    /// **The one thing a part id cannot reach.** An arena row is a
    /// template instantiated per index and carries no `#[widget_id]` of
    /// its own, so until this the only way to name one was the text it
    /// happened to show — safe exactly while that text is unique in the
    /// window — or arithmetic over a resolved box, which is the
    /// "setup silently did not happen" shape this repository has been
    /// caught by twice (`scripts/agent_drive.sh` computed
    /// `box[1] + ROW_H * 8 + ROW_H / 2`).
    ///
    /// Written with the owner: `#menu > %3` is the fourth row of
    /// `#menu`, and `%3` alone is every repeater's fourth row at once —
    /// which `ui.resolve` reports as ambiguous rather than guessing.
    ///
    /// It names the row's **root**, not its cells (M91, R-agent-1); a
    /// cell is reached through its row, `#grid > %3 > ~name`.
    Row(u64),
    Src { file: &'s str, line: Option<u32> },
    TableIndex(usize),
}

/// The words of one step: split on whitespace **outside** a quoted text
/// (M95/T95.18, R-i-agent-3). A `"` opens a quote and the next unescaped
/// `"` closes it; inside one, `\"` is a quote and `\\` a backslash.
fn words(sel: &str) -> Result<Vec<&str>, String> {
    let mut out = Vec::new();
    let (mut start, mut quoted, mut escaped) = (None, false, false);
    for (i, c) in sel.char_indices() {
        if quoted {
            match (escaped, c) {
                (true, _) => escaped = false,
                (false, '\\') => escaped = true,
                (false, '"') => quoted = false,
                _ => {}
            }
            continue;
        }
        if c.is_whitespace() {
            if let Some(b) = start.take() {
                out.push(&sel[b..i]);
            }
            continue;
        }
        start.get_or_insert(i);
        if c == '"' {
            quoted = true;
        }
    }
    if quoted {
        return Err(format!("an unclosed `\"` in `{sel}`"));
    }
    if let Some(b) = start {
        out.push(&sel[b..]);
    }
    Ok(out)
}

/// A text term's text: as written, or unquoted when it is `"..."`.
///
/// **The quoted form is how a text holds a space** (M95/T95.18,
/// R-i-agent-3): `~=Save file` is `~=Save` AND a kind `file`, and since
/// T95.18's R-i-agent-2 a refusal; `~="Save file"` is the label "Save
/// file". A quote anywhere but at the start of a text term is refused,
/// so a stray one is never read as text.
fn text_of<'s>(raw: &'s str, text: &'s str) -> Result<std::borrow::Cow<'s, str>, String> {
    let Some(body) = text.strip_prefix('"') else {
        if text.contains('"') {
            return Err(format!("`{raw}`: a quote opens a text term's whole text, as in `~=\"Save file\"`"));
        }
        return Ok(std::borrow::Cow::Borrowed(text));
    };
    let mut out = String::with_capacity(body.len());
    let mut chars = body.chars();
    while let Some(c) = chars.next() {
        match c {
            '\\' => match chars.next() {
                Some(e @ ('"' | '\\')) => out.push(e),
                _ => return Err(format!("`{raw}`: inside quotes `\\` escapes only `\"` and `\\`")),
            },
            '"' => {
                if chars.next().is_some() {
                    return Err(format!("`{raw}`: text after the closing quote"));
                }
                return Ok(std::borrow::Cow::Owned(out));
            }
            c => out.push(c),
        }
    }
    Err(format!("an unclosed `\"` in `{raw}`"))
}

fn parse_selector(sel: &str) -> Result<Vec<Term<'_>>, String> {
    let mut terms = Vec::new();
    for raw in words(sel)? {
        let term = if let Some(id) = raw.strip_prefix('#') {
            Term::Wid(id)
        } else if let Some(k) = raw.strip_prefix('%') {
            Term::Row(
                k.parse().map_err(|_| format!("`{raw}`: a row is a number, as in `%3`"))?,
            )
        } else if let Some(text) = raw.strip_prefix("~=") {
            Term::TextIs(text_of(raw, text)?)
        } else if let Some(text) = raw.strip_prefix('~') {
            Term::TextContains(text_of(raw, text)?)
        } else if raw.contains('"') {
            return Err(format!("`{raw}`: a quote opens only a text term, as in `~=\"Save file\"`"));
        } else if let Some(loc) = raw.strip_prefix('@') {
            match loc.rsplit_once(':') {
                Some((file, line)) if line.chars().all(|c| c.is_ascii_digit()) => Term::Src {
                    file,
                    line: Some(line.parse().map_err(|_| format!("bad line in `{raw}`"))?),
                },
                _ => Term::Src { file: loc, line: None },
            }
        } else if raw.chars().all(|c| c.is_ascii_digit()) {
            Term::TableIndex(raw.parse().map_err(|_| format!("bad index `{raw}`"))?)
        } else {
            Term::Kind(raw)
        };
        terms.push(term);
    }
    if terms.is_empty() {
        return Err("empty selector".into());
    }
    Ok(terms)
}

fn matches(tree: &TreeRef, e: &Entry, term: &Term) -> bool {
    match term {
        Term::TextContains(t) => {
            e.node.value().is_some_and(|v| v.contains(t.as_ref()))
                || e.node.label().is_some_and(|v| v.contains(t.as_ref()))
        }
        // Trimmed on the node's side only: a caller writing `~=Switch`
        // means the row that says "Switch", and the showcase's menu
        // indents its rows with spaces.
        Term::TextIs(t) => {
            e.node.value().is_some_and(|v| v.trim() == t.as_ref())
                || e.node.label().is_some_and(|v| v.trim() == t.as_ref())
        }
        Term::TableIndex(i) => e.idx == Some(*i),
        // The row's **root** only: template node 0 (`instance_id`'s low
        // twelve bits). Every node of the row matched until M91
        // (R-agent-1), so a multi-node template — a grid row of cells —
        // was always ambiguous. A cell is reached through its row:
        // `#grid > %3 > ~name`.
        //
        // Never a nested instance (M91, R-l-1): its row field is a mix of
        // the path to it, not a row, so `%k` cannot name it.
        Term::Row(k) => {
            instance_of(e.id).is_some_and(|(_, row)| row == *k)
                && e.id & 0xFFF == 0
                && e.id & fulgurite::observe::INSTANCE_NESTED == 0
        }
        Term::Wid(_) | Term::Kind(_) | Term::Src { .. } => {
            let Some(i) = e.idx else { return false };
            let d = &tree.table[i];
            match term {
                Term::Wid(w) => d.wid == *w,
                Term::Kind(k) => tree.seeds[i].kind == *k,
                Term::Src { file, line } => {
                    d.src.file.ends_with(file) && line.is_none_or(|l| d.src.line == l)
                }
                _ => unreachable!(),
            }
        }
    }
}

/// What the error teaches when a term matched nothing.
fn nearest(tree: &TreeRef, term: &Term) -> Value {
    match term {
        Term::Wid(_) => {
            let ids: Vec<&str> =
                tree.table.iter().map(|d| d.wid).filter(|w| !w.is_empty()).collect();
            json!({ "available_ids": ids })
        }
        Term::Kind(_) => {
            let mut names: Vec<&str> = tree.seeds.iter().map(|s| s.kind).collect();
            names.sort_unstable();
            names.dedup();
            json!({ "available_kinds": names })
        }
        Term::Src { .. } => {
            let mut files: Vec<&str> = tree.table.iter().map(|d| d.src.file).collect();
            files.sort_unstable();
            files.dedup();
            json!({ "available_files": files })
        }
        Term::TableIndex(_) => json!({ "table_len": tree.table.len() }),
        Term::TextContains(_) | Term::TextIs(_) | Term::Row(_) => Value::Null,
    }
}

/// A resolved entry's bounds as `[x0, y0, x1, y1]`, logical: a table
/// node's from its state, a synthesized row's from what `observe`
/// published for it (M99/T99.5).
fn entry_rect(tree: &TreeRef, e: &Entry) -> [f32; 4] {
    match e.idx {
        Some(i) => {
            let st = &tree.states[i];
            [st.pos.x, st.pos.y, st.pos.x + st.size.w, st.pos.y + st.size.h]
        }
        None => e.bounds().map_or([0.0; 4], |b| [b.x0 as f32, b.y0 as f32, b.x1 as f32, b.y1 as f32]),
    }
}

/// Where a pointer method aims, and what its selector named — M95/T95.18
/// (R-i-agent-1).
struct Aim {
    x: f32,
    y: f32,
    /// `None` for a point given as `x`/`y`, which names nothing.
    named: Option<Named>,
}

/// What a selector named, for [`Aim::landing`].
#[derive(Clone, Copy)]
enum Named {
    Table(usize),
    /// A repeater row: its container's table index, and the row (`None`
    /// for a nested instance, whose row field is a path).
    Row { container: usize, row: Option<u64> },
}

/// The node a press at an [`Aim`] lands on, taken **before** the press
/// is queued, and whether it is inside the node the selector named.
struct Landing {
    hit: Value,
    reached: Option<bool>,
}

impl Aim {
    /// Ask the host's hit test — overlays first, as a press is
    /// ([`AgentHost::hit_at`]) — where this point lands.
    fn landing(&self, host: &dyn AgentHost) -> Landing {
        let tree = host.tree();
        let hit = host.hit_at(self.x, self.y);
        let reached = self.named.map(|n| match (n, hit) {
            (_, None) => false,
            (Named::Table(i), Some(h)) => is_at_or_inside(&tree, i, h.node as usize),
            (Named::Row { container, row }, Some(h)) => {
                h.node as usize == container
                    && match (row, h.inner) {
                        (Some(r), Some(inner)) => inner.row == r,
                        (Some(_), None) => false,
                        (None, _) => true,
                    }
            }
        });
        let hit = match hit {
            None => Value::Null,
            Some(h) => {
                let i = h.node as usize;
                let mut o = Map::new();
                o.insert("index".into(), json!(i));
                if let Some(seed) = tree.seeds.get(i) {
                    o.insert("kind".into(), seed.kind.into());
                }
                if let Some(d) = tree.table.get(i) {
                    if !d.wid.is_empty() {
                        o.insert("wid".into(), d.wid.into());
                    }
                }
                if let Some(inner) = h.inner {
                    o.insert("row".into(), json!(inner.row));
                }
                Value::Object(o)
            }
        };
        Landing { hit, reached }
    }
}

impl Landing {
    /// `hit` always; `reached` only when a selector named something.
    fn into_reply(self, r: &mut Value) {
        r["hit"] = self.hit;
        if let Some(reached) = self.reached {
            r["reached"] = Value::Bool(reached);
        }
    }
}

/// Whether a click that hits `hit` lands on node `i` or inside it.
///
/// `hit` is the host's ([`AgentHost::hit_at`]), the test a real press
/// asks, overlays first; this walks the parents of whatever came back.
/// Shared by `input.fill`, `input.scrollIntoView` and the pointer
/// methods ([`Aim::landing`]), so the method that *refuses to type into*
/// an unreachable control and the one that *clicks it* cannot disagree.
/// `ui.explain` answers from the tree alone, without the host's
/// overlays.
fn reaches_hit(tree: &TreeRef, i: usize, hit: Option<Hit>) -> bool {
    let Some(h) = hit else { return false };
    is_at_or_inside(tree, i, h.node as usize)
}

/// `k` is `i` or one of its descendants, by `parent`.
fn is_at_or_inside(tree: &TreeRef, i: usize, mut k: usize) -> bool {
    loop {
        if k == i {
            return true;
        }
        if tree.table[k].parent == fulgurite::desc::NO_PARENT {
            return false;
        }
        k = tree.table[k].parent as usize;
    }
}

/// The container node and row an [`fulgurite::observe::instance_id`]
/// names, or `None` for an ordinary table node.
///
/// The layout is that function's, read back: bit 63 marks an instance,
/// bit 62 a nested one, bits 44..=61 the container's main-table index,
/// bits 12..=43 the row. For a nested instance the container is the
/// *outermost* table container and the row is a mix of the path to it
/// (M91, R-l-1), so the container answers "inside" and the row means
/// nothing.
/// Kept next to the only two things that need it so the pair cannot
/// drift apart the way the four copies of the *encoder* did
/// (`docs/plan-review-fixes.md` F4.4).
fn instance_of(id: u64) -> Option<(usize, u64)> {
    // **The container is stored as its *node id*, not its index.**
    // `Repeat::observe` passes the id it was given and `Index::build`
    // hands out `i + 1`, so the table index is one less — and a zero
    // would mean no container at all, which cannot happen but is not
    // worth a panic to prove.
    (id >> 63 == 1).then(|| {
        let container = ((id >> 44) & 0x3_FFFF) as usize;
        (container.saturating_sub(1), (id >> 12) & 0xFFFF_FFFF)
    })
}

/// Is `j` inside `i`'s subtree — where `j` may be an **arena row**,
/// which has no table index at all.
///
/// A row's owner is the repeater it was instantiated by, and the
/// instance id carries it. Without this a descendant step reached every
/// node inside a widget *except* its rows — so `#grid > ~file-000.rs`
/// matched nothing however visible the row was, and the drives worked
/// around it with bare `~text` selectors that are safe only while the
/// text is unique in the window (M24/T24.4).
fn entry_is_inside(tree: &TreeRef, owner: usize, e: &Entry) -> bool {
    match e.idx {
        Some(j) => is_descendant(tree, owner, j),
        None => instance_of(e.id)
            .is_some_and(|(container, _)| container == owner || is_descendant(tree, owner, container)),
    }
}

/// Is `j` inside `i`'s subtree? `false` when `j == i`.
///
/// Walks `parent` rather than comparing index ranges: a merged table
/// (`Either`, `Select`, every wrapper in `fulgurite-widgets`) splices
/// children in, so a subtree is contiguous *in practice* and the walk is
/// what makes that not need to be true.
fn is_descendant(tree: &TreeRef, i: usize, j: usize) -> bool {
    let mut k = j;
    while k < tree.table.len() {
        let p = tree.table[k].parent;
        if p == fulgurite::desc::NO_PARENT {
            return false;
        }
        if p as usize == i {
            return true;
        }
        k = p as usize;
    }
    false
}

/// The first descendant step in `selector`: a `>` that is not inside a
/// text term (`~text` or `~=text`, which run to the next whitespace) nor
/// inside a quote (`~="a > b"`, which runs to its closing quote,
/// M95/T95.18). A `>` that starts a word, or follows a step, is a step
/// whatever comes after it, so `#a>~=x>0` is `#a` stepping into `~=x>0`.
fn step_split(selector: &str) -> Option<(&str, &str)> {
    let (mut word_start, mut in_text, mut quoted, mut escaped) = (true, false, false, false);
    for (i, c) in selector.char_indices() {
        if quoted {
            match (escaped, c) {
                (true, _) => escaped = false,
                (false, '\\') => escaped = true,
                (false, '"') => quoted = false,
                _ => {}
            }
            continue;
        }
        if c == '"' {
            quoted = true;
            word_start = false;
        } else if c.is_whitespace() {
            (word_start, in_text) = (true, false);
        } else if c == '>' && !in_text {
            return Some((&selector[..i], &selector[i + 1..]));
        } else {
            if word_start && c == '~' {
                in_text = true;
            }
            word_start = false;
        }
    }
    None
}

/// Resolve `selector` to one entry, or the error that names it **once**
/// (M98/T98.29, R-m-agent-reload-macros-3): the steps below name only
/// their own term, and a selector with a step is named here, as the
/// prefix of whatever its failing step said. Each level used to wrap its
/// inner error in its whole remaining selector, so a selector of k
/// resolving steps drew a reply of about k + 2 times the request.
fn resolve_one<'e>(ix: &'e Index<'_>, selector: &str) -> Result<&'e Entry, (i64, String, Value)> {
    if step_split(selector).is_none() {
        return resolve_step(ix, selector, false);
    }
    resolve_step(ix, selector, false).map_err(|(c, m, d)| (c, format!("in `{selector}`: {m}"), d))
}

/// One level of [`resolve_one`]: `nested` is set below a `>`, where an
/// error names only the failing term and the outermost level names the
/// whole selector.
fn resolve_step<'e>(ix: &'e Index<'_>, selector: &str, nested: bool) -> Result<&'e Entry, (i64, String, Value)> {
    // **`>` is a descendant step** — M27/T27.0's third landing.
    //
    // A part id lives on a *type's* table, so a composite instantiated
    // twice carries every id inside it twice and `W1011` reports both as
    // unaddressable. That had fired four times by the time this landed,
    // and the workaround each time was to split the type — which does
    // not scale and does not help an application that legitimately wants
    // two dropdowns.
    //
    // `#outer > #inner` says "the `#inner` **inside** `#outer`", so a
    // part id only has to be unique within its owner. The owner is
    // addressed the way it always was, by the `#[widget_id]` the
    // application gave *its* field, which is unique because the
    // application wrote it.
    //
    // `>` and not a space: a space already means "and", and changing
    // that would silently reinterpret every selector already written.
    //
    // **A `>` inside a `~` term is text** (M94/T94.21, R-h-agent-4): the
    // split was on the first `>` anywhere, so a label reading "x>0" could
    // not be reached by what it shows. [`step_split`] finds the first `>`
    // outside one.
    if let Some((head, tail)) = step_split(selector) {
        // **Both sides, or refused** (M39/T39.6): an empty side used to
        // recurse into "empty selector", and the error was then garbled by
        // the substitution below.
        if head.trim().is_empty() || tail.trim().is_empty() {
            // Named by the outermost level when this is it; below a `>`,
            // the empty side is the step's own.
            return Err((INVALID_PARAMS, "descendant step `>` needs a selector on both sides".into(), Value::Null));
        }
        let outer = resolve_step(ix, head.trim(), true)?;
        let entries = match (outer.idx, instance_of(outer.id)) {
            (Some(oi), _) => ix.entries.iter().filter(|e| entry_is_inside(ix.tree, oi, e)).cloned().collect(),
            // **A row's root owns the rest of its row** (M91, R-agent-1):
            // `#grid > %3 > ~name` is row 3's cell. `%k` names the root
            // alone, so this step is how a cell is reached; the nodes of
            // one instance share its container and row.
            (None, Some(row)) if outer.id & 0xFFF == 0 => ix
                .entries
                .iter()
                .filter(|e| e.id != outer.id && instance_of(e.id) == Some(row))
                .cloned()
                .collect(),
            _ => {
                return Err((
                    INVALID_PARAMS,
                    format!("`{}` names virtualized content that is not a row, which has \
                             no subtree to search; address the row with `%k`", head.trim()),
                    Value::Null,
                ));
            }
        };
        let inner = Index { tree: ix.tree, entries };
        // Resolved against the subtree, and the error passed up as it is:
        // [`resolve_one`] names the whole selector **once, as a prefix** —
        // not by `m.replace(tail, selector)`, which put the selector in
        // place of every occurrence of the tail in the message: every
        // character of it for an empty tail (a 1,079 B request drew a
        // 15,192 B reply), every `e` for `#x > e` (M39/T39.6, R14-F6) —
        // and not once a level, which grew with the steps (M98/T98.29).
        let e = resolve_step(&inner, tail.trim(), true)?;
        return ix
            .entries
            .iter()
            .find(|x| x.id == e.id)
            .ok_or((NOT_FOUND, format!("`{}` matched nothing", tail.trim()), Value::Null));
    }
    let terms = parse_selector(selector).map_err(|e| (INVALID_PARAMS, e, Value::Null))?;
    // **A kind no node carries is refused** (M95/T95.18, R-i-agent-2).
    // Any bare word is a kind, ANDed in, so `#cover Buton` matched
    // nothing and read as absence — `expect_absent` passed with `#cover`
    // on screen. No registry names every kind a crate could define, so
    // the check is the whole tree's kinds (not a step's subtree: `#a >
    // button` with no button inside `#a` is an honest miss), and the
    // refusal lists them.
    for t in &terms {
        if let Term::Kind(k) = t {
            if !ix.tree.seeds.iter().any(|s| s.kind == *k) {
                // Below a `>`, the bad term alone: the outermost level
                // names the selector (M98/T98.29).
                let m = if nested {
                    format!("`{k}` is no kind a node of this tree carries")
                } else {
                    format!("`{k}` in `{selector}` is no kind a node of this tree carries")
                };
                return Err((INVALID_PARAMS, m, nearest(ix.tree, t)));
            }
        }
    }
    let matched: Vec<&Entry> =
        ix.entries.iter().filter(|e| terms.iter().all(|t| matches(ix.tree, e, t))).collect();
    match matched.len() {
        1 => Ok(matched[0]),
        0 => {
            // Name the term that killed the match, and what was available.
            for t in &terms {
                if !ix.entries.iter().any(|e| matches(ix.tree, e, t)) {
                    return Err((
                        NOT_FOUND,
                        format!("selector `{selector}` matched nothing"),
                        nearest(ix.tree, t),
                    ));
                }
            }
            Err((NOT_FOUND, format!("selector `{selector}` matched nothing"), Value::Null))
        }
        _ => Err((
            AMBIGUOUS,
            format!("selector `{selector}` matched {} nodes", matched.len()),
            json!({ "candidates": matched.iter().take(10).map(|e| ix.summary(e)).collect::<Vec<_>>() }),
        )),
    }
}

// ---- param helpers ----------------------------------------------------------

/// `input.invokeAction`'s `action` (M54/T54.4): a name, and `value` for
/// `setValue`. Absent is `default`.
fn action_param(params: &Value) -> Result<fulgurite::Action, (i64, String, Value)> {
    use fulgurite::Action;
    let name = params.get("action").and_then(Value::as_str).unwrap_or("default");
    Ok(match name {
        "default" | "click" => Action::Default,
        "increment" => Action::Increment,
        "decrement" => Action::Decrement,
        "expand" => Action::Expand,
        "collapse" => Action::Collapse,
        "focus" => Action::Focus,
        // M90/T90.4: a reader's "show context menu".
        "contextMenu" => Action::ContextMenu,
        // M92/T92.96: a reader's scroll requests, a page each.
        "scrollDown" => Action::ScrollPage { dx: 0, dy: 1 },
        "scrollUp" => Action::ScrollPage { dx: 0, dy: -1 },
        "scrollRight" => Action::ScrollPage { dx: 1, dy: 0 },
        "scrollLeft" => Action::ScrollPage { dx: -1, dy: 0 },
        "setValue" => Action::SetValue(coord(f64_param(params, "value")?, "value")?),
        other => {
            return Err((
                INVALID_PARAMS,
                format!(
                    "unknown action `{other}`: default, increment, decrement, setValue, expand, collapse, focus, \
                     contextMenu, scrollDown, scrollUp, scrollRight, scrollLeft"
                ),
                Value::Null,
            ))
        }
    })
}

/// The pointer methods' `button` — M90/T90.1 (G25): `"left"` when
/// omitted, `"right"` or `"middle"`, and the name echoed in the reply.
/// Anything else — another string, a number — is `INVALID_PARAMS` naming
/// the value, never a silent left click.
fn button_param(params: &Value) -> Result<(fulgurite::event::PointerButton, &'static str), (i64, String, Value)> {
    use fulgurite::event::PointerButton;
    match params.get("button") {
        None => Ok((PointerButton::Left, "left")),
        Some(v) => match v.as_str() {
            Some("left") => Ok((PointerButton::Left, "left")),
            Some("right") => Ok((PointerButton::Right, "right")),
            Some("middle") => Ok((PointerButton::Middle, "middle")),
            _ => Err((INVALID_PARAMS, format!("unknown button {v}: left, right or middle"), v.clone())),
        },
    }
}

fn selector_param(params: &Value) -> Result<&str, (i64, String, Value)> {
    params.get("selector").and_then(Value::as_str).ok_or((
        INVALID_PARAMS,
        "missing `selector`".into(),
        Value::Null,
    ))
}

fn f64_param(params: &Value, key: &str) -> Result<f64, (i64, String, Value)> {
    params.get(key).and_then(Value::as_f64).ok_or((
        INVALID_PARAMS,
        format!("missing `{key}`"),
        Value::Null,
    ))
}
