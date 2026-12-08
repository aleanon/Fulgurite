//! The §9 observability surface: the tree exposed as an AccessKit tree,
//! plus a JSON dump carrying source provenance for agents and tooling.
//!
//! **Two features since M54/T54.1** (`docs/plan-a11y-platform.md` §2.1).
//! The module and the accesskit walk are `a11y` — what a screen reader
//! needs, and all a release application links for one. The JSON view
//! (`dump`, `tree_json`, `node_json`, `state_json`) is `observe`,
//! which implies `a11y` and adds `serde_json` and the `NodeDesc.src`
//! stamp for agents. (Named without links here: under `a11y` alone they
//! do not exist, and `cargo doc --features a11y` must still resolve.)
//!
//! One implementation serves screen readers and coding agents alike — no
//! bespoke agent channel. **Including the state a widget publishes**
//! (M48/T48.5, T48.6): `node_json` and `state_json` are the one
//! serialiser behind `dump`, `ui.getTree`, `ui.resolve` and
//! `ui.getLayout`, so a checked box reads checked on every path. Node identity is positional and survives hot
//! reload: main-table nodes are `table index + 1`; repeater instances get
//! row-stable synthetic ids, so "the third row" keeps its id across
//! scrolls *and* dylib swaps.
//!
//! Action synthesis (§9's "synthesize events") arrived with the event
//! system: interactive kinds advertise their `accesskit::Action`s here,
//! and the agent synthesizes them as ordinary queued input.

// `alloc`, not the std prelude: this crate is `no_std` when the
// `std` feature is off (M13/T13.1), and absent entirely without the
// `alloc` feature (T13.4).
#[cfg(feature = "alloc")]
use alloc::vec::Vec;

pub use accesskit;

pub use accesskit::{Node as AkNode, NodeId};
/// For derive- and macro-emitted walks (M35/T35.1): they expand in the
/// user's crate, which may be `no_std` even when `observe` is on in a
/// unified workspace build, so they name `Vec` through this crate.
pub use alloc::vec::Vec as ObsVec;
/// The `alloc` crate, for the same reason (M92/T92.23): a widget crate
/// built without its own `alloc` feature has no `extern crate alloc`, and
/// its accessibility entry still formats a value when the core's `a11y`
/// is on. Inside `a11y_items!` it writes
/// `fulgurite::observe::alloc::format!`. The core's `a11y` implies its
/// `std`, so there is an allocator wherever this is reachable.
pub extern crate alloc;
use accesskit::{ActionRequest, Rect, Role, TreeId, TreeInfo, TreeUpdate};

use crate::desc::{NodeDesc, NodeState};
use crate::widget::{Node, Widget};

/// **Publish a node's widget states** — M62/T62.7b: `toggled` from
/// `:checked`/`:unchecked`, `expanded` from `:expanded`/`:collapsed`,
/// `readOnly` from `:readonly` (M64/T64.6), and nothing for a state the
/// set does not carry.
///
/// What a widget that overrides
/// [`Node::style_state`] calls from its
/// `observe`, with that answer, so the agent and a screen reader read the
/// state the stylesheet matches on, from one place
/// (`docs/lss-selectors-decision.md` §3.3). `tests/style_state_agrees.rs`
/// in the widgets crate holds the two equal on every widget that answers.
pub fn publish_style_state(node: &mut AkNode, s: crate::style::StateSet) {
    use crate::style::StateSet;
    if s.intersects(StateSet::CHECKED) {
        node.set_toggled(accesskit::Toggled::True);
    } else if s.intersects(StateSet::UNCHECKED) {
        node.set_toggled(accesskit::Toggled::False);
    }
    if s.intersects(StateSet::EXPANDED) {
        node.set_expanded(true);
    } else if s.intersects(StateSet::COLLAPSED) {
        node.set_expanded(false);
    }
    // M64/T64.6: `:readonly`, the agent's `readOnly`.
    if s.intersects(StateSet::READONLY) {
        node.set_read_only();
    }
}

fn bounds_of(st: &NodeState) -> Rect {
    Rect {
        x0: st.pos.x as f64,
        y0: st.pos.y as f64,
        x1: (st.pos.x + st.size.w) as f64,
        y1: (st.pos.y + st.size.h) as f64,
    }
}

/// Emit a subtree's nodes into `out`, with ids assigned by `id_of`.
///
/// The walker pre-fills role `GenericContainer`, absolute bounds and
/// table children; each widget's `observe` then overrides what it knows
/// better and may push extra subtrees (a repeater's window).
///
/// **Statically dispatched where the widget has a walk of its own** —
/// M35/T35.1 (`docs/plan-observe-cost.md`). `List` and `Repeat` call this
/// once per row, and the table walk below reaches each row as a
/// `&dyn Node`: the coercion builds the row widget's vtable, the vtable
/// takes the addresses of its `layout` and `paint`, and LLVM stops
/// inlining them into the container's per-row loop — the whole of
/// `observe`'s compiled-in cost (`docs/results-competitive.md` §7). A
/// widget that answers [`Node::observe_walk`] is never coerced.
pub fn emit_subtree<W: Widget>(
    tree: &W,
    st: &[NodeState],
    id_of: &dyn Fn(usize) -> u64,
    out: &mut Vec<(NodeId, AkNode)>,
) {
    // **One unconditional call.** The first version fell back to the
    // table walk when `observe_walk` answered `false`, and the fallback's
    // `&dyn Node` coercion — in a branch that is dead for any widget with
    // a walk — was enough to keep `Label::paint` address-taken in the
    // `List` probe (`just observe-inlining`). The fallback now lives in
    // `observe_walk`'s default body, which is never compiled for a type
    // that overrides it.
    tree.observe_walk(W::SUB_TABLE, st, id_of, out);
}

/// The whole tree, from its root: the static walk if the root has one,
/// the table walk otherwise — M35/T35.1. What the agent calls, so the
/// agent and `snapshot` walk one way.
pub fn emit_root(
    table: &[NodeDesc],
    root: &dyn Node,
    st: &[NodeState],
    id_of: &dyn Fn(usize) -> u64,
    out: &mut Vec<(NodeId, AkNode)>,
) {
    let from = out.len();
    root.observe_walk(table, st, id_of, out);
    inherit_disabled(&mut out[from..]);
    hide_clipped(&mut out[from..]);
}

/// **A disabled node's subtree is disabled** (M91, R-l-2), applied to a
/// whole emitted tree: every descendant is marked disabled, and the node
/// and every descendant lose **every** action, as dispatch refuses every
/// action on them, `ScrollPage` included (`pass::disabled_at`;
/// M99/T99.8, R-n-shell-3, Q6 (a)). Only `Focus` went until M99, so a
/// disabled button still offered Click and a disabled slider Increment,
/// and the platform was refused each. Here and not in [`emit_node`]
/// because a widget's `observe` adds its actions after `emit_node` marks
/// the node.
///
/// A pass over the finished tree, not a flag in [`emit_node`], because
/// the static walks hand each field its *own* table and state slice: a
/// button in a derived struct under a disabled container cannot see the
/// container from inside `emit_node`, and neither can a repeater's row.
/// Until M91 such a button was announced enabled, with `Focus`, while a
/// press on it did nothing. Free when nothing is disabled: one scan.
fn inherit_disabled(nodes: &mut [(NodeId, AkNode)]) {
    if !nodes.iter().any(|(_, n)| n.is_disabled()) {
        return;
    }
    let mut by_id: Vec<(u64, usize)> = nodes.iter().enumerate().map(|(k, (id, _))| (id.0, k)).collect();
    by_id.sort_unstable();
    let mut stack: Vec<usize> =
        nodes.iter().enumerate().filter(|(_, (_, n))| n.is_disabled()).map(|(k, _)| k).collect();
    for &k in &stack {
        nodes[k].1.clear_actions();
    }
    let mut kids: Vec<NodeId> = Vec::new();
    while let Some(k) = stack.pop() {
        kids.clear();
        kids.extend_from_slice(nodes[k].1.children());
        for c in &kids {
            let Ok(p) = by_id.binary_search_by_key(&c.0, |e| e.0) else { continue };
            let j = by_id[p].1;
            let n = &mut nodes[j].1;
            n.clear_actions();
            if !n.is_disabled() {
                n.set_disabled();
                stack.push(j);
            }
        }
    }
}

/// The framework's action for a platform's request — M54/T54.4; in the
/// core since M92/T92.96, so the window and the role table's test read
/// one mapping. `Click` is `Default`; a `SetValue` carries a number,
/// narrowed to `f32` (`Event` is 16 B and the firmware links no
/// soft-`f64`), or text that parses as one; the four scroll requests are
/// a page each ([`crate::event::Action::ScrollPage`]); anything the
/// framework has no word for is `None` and is not routed.
pub fn action_of(req: &ActionRequest) -> Option<(u64, crate::event::Action)> {
    use crate::event::Action;
    use accesskit::{Action as Ak, ActionData};
    let a = match req.action {
        Ak::Click => Action::Default,
        Ak::Increment => Action::Increment,
        Ak::Decrement => Action::Decrement,
        Ak::Expand => Action::Expand,
        Ak::Collapse => Action::Collapse,
        Ak::Focus => Action::Focus,
        // M90/T90.3: a context request inside the target.
        Ak::ShowContextMenu => Action::ContextMenu,
        // M92/T92.96 (R-g-close-35): a page along the scroller's axis,
        // whatever unit the request names.
        Ak::ScrollDown => Action::ScrollPage { dx: 0, dy: 1 },
        Ak::ScrollUp => Action::ScrollPage { dx: 0, dy: -1 },
        Ak::ScrollRight => Action::ScrollPage { dx: 1, dy: 0 },
        Ak::ScrollLeft => Action::ScrollPage { dx: -1, dy: 0 },
        // A value sent as text (M92/T92.96, R-g-close-37): a spin button
        // publishes its value as text beside the number, and a platform
        // may set it the same way. Text that is not a finite number is
        // not routed.
        Ak::SetValue => match &req.data {
            Some(ActionData::NumericValue(v)) => Action::SetValue(*v as f32),
            Some(ActionData::Value(t)) => match t.trim().parse::<f32>() {
                Ok(v) if v.is_finite() => Action::SetValue(v),
                _ => return None,
            },
            _ => return None,
        },
        _ => return None,
    };
    Some((req.target_node.0, a))
}

/// **What a clipping node clips away is hidden** — M92/T92.96
/// (R-g-close-35), applied to a whole emitted tree as
/// [`inherit_disabled`] is.
///
/// A node that says it clips its children (`set_clips_children`, which a
/// `ScrollView` publishes, and [`emit_node`] for a derived container styled
/// `overflow: clip`, M64/T64.11) shows only what lies inside its bounds, so a
/// descendant whose bounds miss them — a row scrolled out of view — is
/// marked hidden, with its subtree: a screen reader skips it as the
/// person does, and the scroll actions are how it is reached. Clips nest:
/// a descendant is tested against every clip above it, intersected. A
/// node with no bounds is left alone. Free when nothing clips: one scan.
fn hide_clipped(nodes: &mut [(NodeId, AkNode)]) {
    if !nodes.iter().any(|(_, n)| n.clips_children()) {
        return;
    }
    let mut by_id: Vec<(u64, usize)> = nodes.iter().enumerate().map(|(k, (id, _))| (id.0, k)).collect();
    by_id.sort_unstable();
    let overlap = |a: Rect, b: Rect| Rect { x0: a.x0.max(b.x0), y0: a.y0.max(b.y0), x1: a.x1.min(b.x1), y1: a.y1.min(b.y1) };
    // (node, the clip its children are tested against, whether it is
    // already hidden by an ancestor), from every outermost clipper down.
    let mut stack: Vec<(usize, Option<Rect>, bool)> = Vec::new();
    let mut is_child = alloc::vec![false; nodes.len()];
    for (_, n) in nodes.iter() {
        for c in n.children() {
            if let Ok(p) = by_id.binary_search_by_key(&c.0, |e| e.0) {
                is_child[by_id[p].1] = true;
            }
        }
    }
    stack.extend(is_child.iter().enumerate().filter(|(_, c)| !**c).map(|(k, _)| (k, None, false)));
    let mut kids: Vec<NodeId> = Vec::new();
    while let Some((k, clip, hidden)) = stack.pop() {
        let n = &nodes[k].1;
        let mut clip = clip;
        if n.clips_children() {
            if let Some(b) = n.bounds() {
                clip = Some(clip.map_or(b, |c| overlap(c, b)));
            }
        }
        kids.clear();
        kids.extend_from_slice(n.children());
        for c in &kids {
            let Ok(p) = by_id.binary_search_by_key(&c.0, |e| e.0) else { continue };
            let j = by_id[p].1;
            let out = hidden
                || match (clip, nodes[j].1.bounds()) {
                    (Some(c), Some(b)) => b.x1 <= c.x0 || b.x0 >= c.x1 || b.y1 <= c.y0 || b.y0 >= c.y1,
                    _ => false,
                };
            if out {
                nodes[j].1.set_hidden();
            }
            stack.push((j, clip, out));
        }
    }
}

/// One node's entry: bounds, the hidden flag, its table children, then
/// `observe`, which may push extra subtrees first. Shared by the table
/// walk and every static walk, so the two cannot drift apart.
pub fn emit_node(
    table: &[NodeDesc],
    st: &[NodeState],
    i: usize,
    id_of: &dyn Fn(usize) -> u64,
    out: &mut Vec<(NodeId, AkNode)>,
    observe: impl FnOnce(&mut AkNode, &mut Vec<(NodeId, AkNode)>),
) {
    let d = &table[i];
    let mut n = AkNode::new(Role::GenericContainer);
    n.set_bounds(bounds_of(&st[i]));
    // A node with no area has nothing to announce, and a subtree that is
    // *absent* — an empty `Option`, the hidden branch of an `Either`, a
    // node styled `visible: false` — is expressed exactly that way:
    // `hide_subtree` zeroes it every frame. Left unmarked, a screen
    // reader walks into the branch the user is not looking at and reads
    // it out. `set_hidden` keeps the node in the tree, so nothing is
    // orphaned, and tells the reader to skip it. Added 2026-09-04 with
    // `Either`'s merged table (T8.0), which put a second branch on the
    // table for the first time — but `Option` had the same hole since M4.
    if st[i].size.w <= 0.0 || st[i].size.h <= 0.0 {
        n.set_hidden();
    }
    // M64/T64.11: a derived container styled `overflow: clip` clips as a
    // `ScrollView` does, so [`hide_clipped`] hides what it clips away.
    if crate::ops::clips(&st[i]) {
        n.set_clips_children();
    }
    // **Focus is dispatch's, so it is published here** (M54/T54.4): every
    // focusable node takes `Event::Action { action: Focus }` through the
    // same path Tab uses, whatever widget it is.
    // Only on screen and enabled: dispatch refuses a node that is not
    // (C5), or that is disabled or inside a disabled node (M91/T91.10).
    // One answer for both flags (M91, R-l-2): the walk up `table`, which
    // is as far as this node can see; [`emit_root`] carries a disabled
    // ancestor the rest of the way down.
    let disabled = crate::pass::disabled_at(table, st, i);
    if d.is_focusable() && st[i].size.w > 0.0 && st[i].size.h > 0.0 && !disabled {
        n.add_action(accesskit::Action::Focus);
    }
    // M57/A16: a disabled control is announced as one — the one place
    // every node passes, so no widget can forget it.
    if disabled {
        n.set_disabled();
    }
    if d.child_count > 0 {
        let mut c = d.first_child as usize;
        loop {
            n.push_child(NodeId(id_of(c)));
            if table[c].next_sibling == 0 {
                break;
            }
            c = table[c].next_sibling as usize;
        }
    }
    observe(&mut n, out);
    out.push((NodeId(id_of(i)), n));
}

/// Same, for a table that is not a widget's own `SUB_TABLE` (runtime
/// assembly concatenates one).
pub fn emit_table(
    table: &[NodeDesc],
    tree: &dyn Node,
    st: &[NodeState],
    id_of: &dyn Fn(usize) -> u64,
    out: &mut Vec<(NodeId, AkNode)>,
) {
    for i in 0..table.len() {
        emit_node(table, st, i, id_of, out, |n, o| tree.node(i).observe(st, i, id_of(i), n, o));
    }
}

/// Full accessibility snapshot, ready for an AccessKit adapter or agent.
///
/// Focus is reported as the root. A shell that tracks focus should call
/// [`snapshot_focused`] instead — a screen reader follows the `focus`
/// field, so reporting the root means "nothing is focused" no matter
/// what the app believes.
pub fn snapshot<W: Widget>(tree: &W, st: &[NodeState]) -> TreeUpdate {
    snapshot_focused(tree, st, None)
}

/// [`snapshot`], with the focused node's main-table index.
///
/// `None`, or an index past the table, reports the root — the same
/// "nothing focused" a shell without focus tracking gives. Node ids are
/// `index + 1` because AccessKit reserves no id but 0 is a poor
/// sentinel; the root of the emitted tree is id 1.
pub fn snapshot_focused<W: Widget>(
    tree: &W,
    st: &[NodeState],
    focus: Option<u32>,
) -> TreeUpdate {
    let mut nodes = Vec::with_capacity(W::SUB_TABLE.len());
    emit_subtree(tree, st, &|i| (i + 1) as u64, &mut nodes);
    inherit_disabled(&mut nodes);
    hide_clipped(&mut nodes);
    let focus = match focus {
        Some(i) if (i as usize) < W::SUB_TABLE.len() => NodeId(i as u64 + 1),
        _ => NodeId(1),
    };
    TreeUpdate { nodes, tree: Some(TreeInfo::new(NodeId(1))), tree_id: TreeId::ROOT, focus }
}

/// The platform window's own node in [`platform_tree`] — M54/T54.2.
///
/// Outside both id spaces: a main-table node is `index + 1` (below 2³²)
/// and a synthesised instance sets bit 63 ([`instance_id`]; a nested one
/// sets 62 beside it), so bit 62 alone names nothing else.
pub const WINDOW_NODE: NodeId = NodeId(1 << 62);

/// **The tree a platform adapter sends** — M54/T54.2
/// (`docs/plan-a11y-platform.md` §2.2).
///
/// [`emit_root`]'s nodes under one `Window` node named `title`, with
/// every bound multiplied by `scale`: layout is logical, and a platform
/// accessibility API — AT-SPI, UI Automation, NSAccessibility, which
/// `accesskit_winit` bridges — places a node in the window's **physical**
/// pixels, so an unscaled tree puts every control's highlight in the
/// wrong place at any scale but 1.0. `focus` is a main-table index, or
/// `None` for the window itself.
pub fn platform_tree(
    table: &[NodeDesc],
    root: &dyn Node,
    st: &[NodeState],
    focus: Option<u32>,
    scale: f32,
    title: &str,
) -> TreeUpdate {
    let mut nodes: Vec<(NodeId, AkNode)> = Vec::with_capacity(table.len() + 1);
    emit_root(table, root, st, &|i| (i + 1) as u64, &mut nodes);
    let k = scale as f64;
    for (id, n) in nodes.iter_mut() {
        if let Some(b) = n.bounds() {
            n.set_bounds(Rect { x0: b.x0 * k, y0: b.y0 * k, x1: b.x1 * k, y1: b.y1 * k });
        }
        // **A row's control advertises only its click** (M92/T92.96,
        // R-g-close-36). An id inside an arena names no table node, so a
        // window can deliver it nothing but the row's own activation
        // ([`instance_of`], then `Host::activate_row`: the pass-2 walk
        // started at the row, M99/T99.7, R-n-shell-1); a row's state is rebound from the
        // application's data every frame, so a value set on its control
        // would not outlive the frame anyway. A slider in a row advertised
        // `Increment`, `SetValue` and `Focus`, and the window answered
        // `false` to each.
        if id.0 & INSTANCE_SYNTH != 0 {
            let click = n.supports_action(accesskit::Action::Click);
            n.clear_actions();
            if click {
                n.add_action(accesskit::Action::Click);
            }
        }
    }
    let mut window = AkNode::new(Role::Window);
    window.set_label(title);
    if !table.is_empty() {
        window.push_child(NodeId(1));
    }
    nodes.push((WINDOW_NODE, window));
    let focus = match focus {
        Some(i) if (i as usize) < table.len() => NodeId(i as u64 + 1),
        _ => WINDOW_NODE,
    };
    TreeUpdate { nodes, tree: Some(TreeInfo::new(WINDOW_NODE)), tree_id: TreeId::ROOT, focus }
}

/// The main-table index an AccessKit [`NodeId`] refers to, if it names a
/// main-table node. The inverse of the `index + 1` above; an id an
/// adapter invented, or one naming a synthesized instance, gives `None`.
pub fn index_of_node<W: Widget>(id: NodeId) -> Option<usize> {
    let i = id.0.checked_sub(1)? as usize;
    (i < W::SUB_TABLE.len()).then_some(i)
}

#[cfg(feature = "observe")]
/// Agent-facing JSON view of the same snapshot, joined with provenance,
/// author ids and kind names — so the agent view and the screen-reader
/// view cannot drift, one being derived from the other.
///
/// **That is true since M48/T48.5 and was not before**: the agent's
/// `ui.getTree` built the same JSON with a second hand-written copy of
/// this function. Both now call [`node_json`], and an equality test in
/// `fulgurite-agent` holds them byte-identical.
pub fn dump<W: Widget>(tree: &W, st: &[NodeState]) -> serde_json::Value {
    let update = snapshot(tree, st);
    tree_json(W::SUB_TABLE, st, &update.nodes)
}

#[cfg(feature = "observe")]
/// `{"root": 1, "nodes": [..]}` over emitted nodes — what [`dump`] and
/// the agent's `ui.getTree` both answer (M48/T48.5).
pub fn tree_json(table: &[NodeDesc], st: &[NodeState], nodes: &[(NodeId, AkNode)]) -> serde_json::Value {
    let nodes: Vec<serde_json::Value> = nodes.iter().map(|(id, n)| node_json(table, st, *id, n)).collect();
    serde_json::json!({ "root": 1, "nodes": nodes })
}

#[cfg(feature = "observe")]
/// **The one serialiser for a node** — M48/T48.5 (R15-F10).
///
/// Identity and geometry — `id`, `role`, `value`, `label`, `bounds`,
/// `children` — then everything [`state_json`] adds, then provenance
/// (`src`, `wid`) for a main-table node. Every field but `id` and `role`
/// is added only when present, so a script that read the old fields
/// reads them unchanged.
pub fn node_json(table: &[NodeDesc], st: &[NodeState], id: NodeId, n: &AkNode) -> serde_json::Value {
    let mut o = serde_json::Map::new();
    o.insert("id".into(), (id.0).into());
    o.insert("role".into(), format!("{:?}", n.role()).into());
    if let Some(v) = n.value() {
        o.insert("value".into(), v.into());
    }
    if let Some(l) = n.label() {
        o.insert("label".into(), l.into());
    }
    if let Some(b) = n.bounds() {
        o.insert("bounds".into(), serde_json::json!([b.x0, b.y0, b.x1, b.y1]));
    }
    let children: Vec<u64> = n.children().iter().map(|c| c.0).collect();
    if !children.is_empty() {
        o.insert("children".into(), children.into());
    }
    state_json(n, &mut o);
    let idx = (id.0 as usize).wrapping_sub(1);
    if id.0 & (1 << 63) == 0 && idx < table.len() {
        let src = table[idx].src;
        if !src.file.is_empty() {
            o.insert("src".into(), format!("{}:{}", src.file, src.line).into());
        }
        if !table[idx].wid.is_empty() {
            o.insert("wid".into(), table[idx].wid.into());
        }
        // M57/D3: a keyboard can stop here, and whether it is on it — so
        // a keyboard-only drive can assert that Tab reached a widget.
        if table[idx].is_focusable() {
            o.insert("focusable".into(), true.into());
        }
        if st.get(idx).is_some_and(|s| s.focused) {
            o.insert("focused".into(), true.into());
        }
    }
    serde_json::Value::Object(o)
}

#[cfg(feature = "observe")]
/// The state a widget publishes and a screen reader announces — M48/T48.5
/// (R15-F10, R13-F4). Written into `o` only when the node carries it:
///
/// - `toggled`: `"true"`, `"false"` or `"mixed"` — a checkbox, switch or
///   radio, which set it in **both** states, so an unchecked box reads
///   `"false"` rather than omitting the field;
/// - `numeric`: `{value, min, max, step}`, each present when set — a
///   slider, a number field, a progress bar;
/// - `expanded`, `modal`, `hidden`, `disabled`, `busy`: flags;
/// - `readOnly`: a text entry that shows and focuses but edits nothing (a
///   pick list's trigger, M57/B20), so a reader knows not to expect a
///   caret or an input method there (M80/T80.5's follow-up);
/// - `actions`: the advertised action names (`"click"`, `"increment"` …).
///
/// Until T48.5 every agent reply that serialised a node dropped all of
/// these: a checked box and a moved slider were invisible to
/// `ui.getTree`, `ui.resolve` and `ui.getLayout` alike. `ui.resolve` and
/// `ui.getLayout` call this too (T48.6), so the second call path cannot
/// drift from the first.
pub fn state_json(n: &AkNode, o: &mut serde_json::Map<String, serde_json::Value>) {
    use accesskit::{Action, Toggled};
    if let Some(t) = n.toggled() {
        let t = match t {
            Toggled::True => "true",
            Toggled::False => "false",
            Toggled::Mixed => "mixed",
        };
        o.insert("toggled".into(), t.into());
    }
    let numeric = [
        ("value", n.numeric_value()),
        ("min", n.min_numeric_value()),
        ("max", n.max_numeric_value()),
        ("step", n.numeric_value_step()),
    ];
    if numeric.iter().any(|(_, v)| v.is_some()) {
        let mut m = serde_json::Map::new();
        for (k, v) in numeric {
            if let Some(v) = v {
                m.insert(k.into(), v.into());
            }
        }
        o.insert("numeric".into(), serde_json::Value::Object(m));
    }
    if let Some(e) = n.is_expanded() {
        o.insert("expanded".into(), e.into());
    }
    for (k, on) in [
        ("modal", n.is_modal()),
        ("hidden", n.is_hidden()),
        ("disabled", n.is_disabled()),
        ("busy", n.is_busy()),
        ("readOnly", n.is_read_only()),
    ] {
        if on {
            o.insert(k.into(), true.into());
        }
    }
    const ACTIONS: [(Action, &str); 13] = [
        (Action::Click, "click"),
        (Action::Focus, "focus"),
        (Action::Expand, "expand"),
        (Action::Collapse, "collapse"),
        (Action::Increment, "increment"),
        (Action::Decrement, "decrement"),
        (Action::SetValue, "setValue"),
        (Action::ScrollIntoView, "scrollIntoView"),
        (Action::ShowContextMenu, "showContextMenu"),
        (Action::ScrollDown, "scrollDown"),
        (Action::ScrollUp, "scrollUp"),
        (Action::ScrollRight, "scrollRight"),
        (Action::ScrollLeft, "scrollLeft"),
    ];
    let actions: Vec<&str> = ACTIONS.iter().filter(|(a, _)| n.supports_action(*a)).map(|(_, s)| *s).collect();
    if !actions.is_empty() {
        o.insert("actions".into(), actions.into());
    }
}

/// The synthetic AccessKit id for one node of one instance of an
/// off-table container.
///
/// `1<<63 | node<<44 | row<<12 | template`: 18, 32 and 12 bits, each
/// checked in every build (a value past its field panics, naming it). The
/// high bit marks the id as
/// synthetic; `node` is the owning container's table index (plus one,
/// since AccessKit reserves 0); `row` is the instance the container
/// chose to expose — a repeater's row, a list's item index, an
/// `Either`'s side.
///
/// **An arena inside an arena** (M91, R-l-1): when `container_node` is
/// itself a synthetic id — a repeater inside a repeater's row — the
/// result is `1<<63 | 1<<62 | outer<<44 | path<<12 | template`. `outer`
/// is the outermost *table* container, carried down unchanged, and
/// `path` is a 32-bit mix of the parent's row and template with this
/// row, so it is stable across scrolls and swaps like any other row id.
/// Bit 62 ([`INSTANCE_NESTED`]) says the row field is that mix and not a
/// row. Until M91 the parent id was shifted by 44 unmasked, which kept
/// its low 20 bits and dropped the outer container: the first inner leaf
/// of two sibling repeaters got one id, and so did outer rows 256 apart.
/// A 32-bit mix can still collide, at about `n² / 2³³` for `n` nested
/// instances in one outer container; no pair of the main-table space,
/// the top-level instance space and the nested space can.
///
/// **Defined once, here.** Three containers had written this bit layout
/// out by hand and `fulgurite-agent` had a fourth copy, under a
/// comment citing a function that no longer existed. Nothing checked the
/// four agreed, and when they disagree `ui.probe` and `ui.getTree`
/// return different ids for the same node — the exact failure the agent
/// crate's docs claim is impossible
/// (`docs/plan-review-fixes.md` F4.4).
#[inline]
pub fn instance_id(container_node: u64, row: u64, template_node: usize) -> u64 {
    const SYNTH: u64 = 1 << 63;
    // **Every field is checked, in every build** (M92/T92.96,
    // R-g-close-37). A value past its field shifted into the neighbour's
    // bits — row 2^32 of container 4 was row 0 of container 5, and
    // template node 4,096 was row 1's node 0 — and two nodes reached a
    // platform adapter under one id. The container was checked in debug
    // builds only, the row and the template not at all.
    assert!(template_node < 1 << 12, "template node {template_node} overflows instance_id's 12 bits");
    if container_node & SYNTH == 0 {
        // A table container: 18 bits, so bit 62 stays the nested flag.
        assert!(container_node < 1 << 18, "a table of {container_node} nodes overflows instance_id's 18 bits");
        assert!(row < 1 << 32, "row {row} overflows instance_id's 32 bits");
        return SYNTH | (container_node << 44) | (row << 12) | template_node as u64;
    }
    let outer = container_node & (0x3_FFFF << 44);
    // splitmix64's finaliser over the parent's row-and-template bits and
    // this row: deterministic, `no_std`, and every input bit reaches the
    // 32 that are kept.
    let mut x = (container_node & ((1 << 44) - 1)) ^ row.wrapping_mul(0x9E37_79B9_7F4A_7C15);
    x ^= x >> 30;
    x = x.wrapping_mul(0xBF58_476D_1CE4_E5B9);
    x ^= x >> 27;
    x = x.wrapping_mul(0x94D0_49BB_1331_11EB);
    x ^= x >> 31;
    SYNTH | INSTANCE_NESTED | outer | ((x & 0xFFFF_FFFF) << 12) | template_node as u64
}

/// **The three fields of a top-level [`instance_id`]** — M99/T99.7
/// (R-n-shell-1): the owning container's **table index** (the id's
/// `node` field less one), the row, and the template node. `None` for a
/// main-table id, the window's node, and a **nested** instance (bit 62),
/// whose row field is a mix of the path to it and names no row: those
/// cannot be decoded, so a platform's action on one is refused.
pub fn instance_of(id: u64) -> Option<(u32, u64, u32)> {
    if id & INSTANCE_SYNTH == 0 || id & INSTANCE_NESTED != 0 {
        return None;
    }
    let container = (id >> 44) & 0x3_FFFF;
    let owner = container.checked_sub(1)?;
    Some((owner as u32, (id >> 12) & 0xFFFF_FFFF, (id & 0xFFF) as u32))
}

/// Bit 63 of an [`instance_id`]: the id is synthesised, not a table
/// index plus one.
const INSTANCE_SYNTH: u64 = 1 << 63;

/// Bit 62 of an [`instance_id`]: the instance is inside another arena,
/// so its row field is a mix of the path to it, not a row (M91, R-l-1).
/// Alone, without bit 63, the bit is [`WINDOW_NODE`].
pub const INSTANCE_NESTED: u64 = 1 << 62;
