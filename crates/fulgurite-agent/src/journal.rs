//! Frame-to-frame change journal — parity plan P2.
//!
//! Lumen answers "what changed" from a reactive dependency graph
//! (`ui.getDeps`, `ui.lastChange`, `ui.lastDamage`). This architecture has
//! no such graph and never will (§3: no rebuild, no signals), but it has
//! something the graph is a proxy for: two flat arrays that can simply be
//! compared. Per frame the journal records, for every node,
//!
//! - its geometry (`size`, `pos`) — "did it move or resize", and
//! - its paint checksum — "did its content change", which catches value
//!   edits that leave geometry identical (`"hello"` → `"world"`).
//!
//! Checksum inequality is a superset of geometry inequality (paint folds
//! geometry too), so the two flags classify a change as `geometry`,
//! `content`, or `both` — a distinction an agent can act on directly.
//!
//! **Cost, stated up front and measured** (Lumen's audit review found
//! its own lint path re-shaping text and deep-cloning trees per call —
//! the trap is real, and this file fell into a version of it):
//! recording a frame paints each *drawing* node once, a container its own
//! commands only (M99/T99.1), over three buffers retained
//! across frames, and every frame's changes in one ring (M91/T91.54: a
//! list per changed frame was one allocation each). **Zero allocations
//! in steady state**, idle or changing; the numbers are
//! in `docs/results-agent-cost.md`. No AccessKit snapshot is built here;
//! that happens only when a query arrives. Dev-surface budget, per §9.
//!
//! This paragraph used to claim "one extra paint-op dispatch per node
//! plus two small arrays". It was three fresh collections per call, and
//! signing a node by calling `paint` on it meant a container repainted
//! its whole subtree — 2.1–2.8x N commands per frame, O(N.depth) work
//! (`docs/plan-review-fixes.md` F2.2).
//!
//! Records live in a bounded ring, so an agent that polls slowly is told
//! `truncated: true` rather than handed a silent half-answer.
//!
//! **The contract** — M99/T99.0 (`docs/plan-review-fixes-a78486f0.md`):
//! every pixel the frames since a cursor changed is inside the damage
//! reported since it, the host's focus ring included. It is held over the
//! whole widget catalogue, every `.lss` property and every event kind, at
//! scales 1 and 2, by `crates/fulgurite-shell/tests/damage_covers.rs`,
//! which compares full renders of the window and not this file's own
//! account of itself. Its three findings are fixed: a container signed by
//! fields rather than by its paint (R-n-agent-1, M99/T99.1), the focus
//! ring the host draws reported by no one (-2, M99/T99.2: a [`RING`]
//! change, from `TreeMut::ring`), and damage taken from the box rather than
//! from what the commands ink (-3, M99/T99.3,
//! [`fulgurite::display::cmd_ink`]); that gate's `KNOWN` list is empty.

use std::collections::VecDeque;

use fulgurite::desc::NodeDesc;
use fulgurite::{Point, Size};

use crate::TreeRef;

/// Frames of history kept: about four seconds at 60 fps. An agent
/// polling slower gets `truncated: true`.
///
/// **256 since M48/T48.4**, from 64. A focused field's caret, or any
/// animation, draws a frame every 16 ms whether or not anyone asks, so
/// one drive action of a dozen requests — focus, press, release, read
/// back — spanned 107 journal frames under `Boundaries`, and
/// `ui.lastDamage` answered from a truncated history with no region at
/// all. A frame that changed nothing costs a record with an empty,
/// unallocated `Vec`.
const DEFAULT_CAPACITY: usize = 256;

#[derive(Clone, Copy)]
pub(crate) struct Geom {
    pub size: Size,
    pub pos: Point,
    /// **The clip the node is drawn under** — M64/T64.11: the intersection
    /// of every ancestor's rect that clips (`fulgurite::ops::clips_at`), or
    /// [`NO_CLIP`]. A child laid out past a clipping container's edge
    /// changes no pixel there, so its damage is [`Geom::ink`], not its
    /// rect. Part of the equality: a clip that moved changed what the node
    /// shows, though its own box did not.
    pub clip: [f32; 4],
    /// **The union of what its commands ink** — M99/T99.3 (R-n-agent-3,
    /// `fulgurite::display::cmd_ink`): a shadow past its box, a line's
    /// half-width, and, for a faded container, everything under it. Empty
    /// ([`NO_INK`]) for a node that drew nothing. **Not** part of the
    /// equality: what a node inks is its content, which its signature
    /// already carries, and a change of it alone is a `content` change.
    pub ink: [f32; 4],
}

/// Two frames' geometry is the same when the box and the clip are: see
/// [`Geom::ink`] for why the ink is left out.
impl PartialEq for Geom {
    fn eq(&self, o: &Geom) -> bool {
        self.size == o.size && self.pos == o.pos && self.clip == o.clip
    }
}

/// [`Geom::ink`] for a node that drew nothing: the empty rect `union`
/// starts from.
const NO_INK: [f32; 4] = [f32::INFINITY, f32::INFINITY, f32::NEG_INFINITY, f32::NEG_INFINITY];

/// The smallest rect holding both.
fn union(a: [f32; 4], b: [f32; 4]) -> [f32; 4] {
    [a[0].min(b[0]), a[1].min(b[1]), a[2].max(b[2]), a[3].max(b[3])]
}

/// The union of the ink of `list`'s commands from `from` on, each cut by
/// the clips the node pushed around it. **The clips count** (M99/T99.3):
/// a repeater materialises rows past its box and clips them to it, and a
/// node's ink taken without its own clips reported a dragged grid's thumb
/// at 8.06x its box (the live widget drive).
fn ink_from(list: &fulgurite::DisplayList, from: usize) -> [f32; 4] {
    use fulgurite::display::Bracket;
    // Clips nest in the stream; a node pushes a handful at most, so a
    // fixed stack and no allocation. Deeper than that is cut by the
    // deepest it holds, which errs wide.
    let mut stack = [NO_CLIP; 8];
    let mut depth = 0usize;
    let mut ink = NO_INK;
    for c in &list.cmds[from..] {
        // A shader's bracket cuts its fallback to its rect as a clip does
        // (`display::bracket`); the shader-drive read an animated view's
        // damage at 1.29x before it counted here.
        let open = match fulgurite::display::bracket(c) {
            Bracket::Open(rect) => Some(rect),
            Bracket::Close => {
                depth = depth.saturating_sub(1);
                continue;
            }
            Bracket::None => None,
        };
        if let Some(r) = fulgurite::display::cmd_ink(c) {
            let r = if depth == 0 { r } else { meet(r, stack[(depth - 1).min(7)]) };
            if r[2] > r[0] && r[3] > r[1] {
                ink = union(ink, r);
            }
        }
        if let Some(rect) = open {
            let top = if depth == 0 { NO_CLIP } else { stack[(depth - 1).min(7)] };
            if depth < 8 {
                stack[depth] = meet(top, rect);
            }
            depth += 1;
        }
    }
    ink
}

/// [`Geom::clip`] for a node under no clipping ancestor.
const NO_CLIP: [f32; 4] = [f32::NEG_INFINITY, f32::NEG_INFINITY, f32::INFINITY, f32::INFINITY];

impl Default for Geom {
    fn default() -> Self {
        Geom { size: Size::default(), pos: Point::default(), clip: NO_CLIP, ink: NO_INK }
    }
}

/// The area two rects share, empty (`x1 <= x0`) when they do not meet.
fn meet(a: [f32; 4], b: [f32; 4]) -> [f32; 4] {
    [a[0].max(b[0]), a[1].max(b[1]), a[2].min(b[2]), a[3].min(b[3])]
}

impl Geom {
    /// `[x0, y0, x1, y1]`, the node's absolute bounds.
    pub fn rect(&self) -> [f32; 4] {
        [self.pos.x, self.pos.y, self.pos.x + self.size.w, self.pos.y + self.size.h]
    }

    /// The part of [`Geom::rect`] its clip lets through: what a clipping
    /// node's children are drawn under (M64/T64.11).
    pub fn shown(&self) -> [f32; 4] {
        meet(self.rect(), self.clip)
    }

    /// **What a change of the node can damage**: what its commands ink,
    /// as far as its clip lets it through — M99/T99.3 (R-n-agent-3). It was
    /// [`Geom::shown`], the box, so a shadow's spread past it was never
    /// reported though the window repaints it (M64/T64.11 for the clip).
    pub fn ink(&self) -> [f32; 4] {
        meet(self.ink, self.clip)
    }
}

/// The [`Change::idx`] of the focus ring's pseudo-change — M99/T99.2
/// (R-n-agent-2): the ring is drawn by the host after the tree, around the
/// focused node, so it is no table index; `ui.lastChange` reports it as an
/// entry of kind `"focusRing"` with no index.
pub(crate) const RING: u32 = u32::MAX;

/// The ring as the journal compares it: its rect as the box and the ink,
/// under its clip. No ring inks nothing.
fn ring_geom(r: Option<fulgurite::driver::FocusRing>) -> Geom {
    match r {
        None => Geom::default(),
        Some(r) => Geom {
            size: Size { w: r.rect[2] - r.rect[0], h: r.rect[3] - r.rect[1] },
            pos: Point { x: r.rect[0], y: r.rect[1] },
            clip: r.clip.unwrap_or(NO_CLIP),
            ink: r.rect,
        },
    }
}

/// One node's change within one frame.
pub(crate) struct Change {
    pub idx: u32,
    pub old: Geom,
    pub new: Geom,
    pub geometry: bool,
    pub content: bool,
    /// The node drew something — in the frame before or in this one. A
    /// node that paints nothing (a spacer, a transparent container) can
    /// move without a pixel changing, so its move is a change but not
    /// damage (M56, `damage_regions`).
    pub paints: bool,
    /// **The rows that changed, for a repeater whose own paint did not**
    /// (M64/T64.15): their boxes, old and new, so a row's change damages
    /// the row and not the whole list. `None` damages the node's box.
    pub rows: Option<fulgurite::retain::Regions>,
}

/// A node's coalesced change across a queried interval: `old` is its
/// geometry at the start of the interval, `new` its geometry now, and the
/// flags are the union of everything observed in between. A node that
/// changed and reverted is still reported — it *did* change, and an agent
/// asking "what happened since frame 4" wants to know about the flicker.
pub(crate) struct Coalesced {
    pub idx: u32,
    pub old: Geom,
    pub new: Geom,
    pub geometry: bool,
    pub content: bool,
    /// See [`Change::paints`]; the union across the interval.
    pub paints: bool,
    /// See [`Change::rows`]; the union across the interval, and `None` if
    /// any change in it was the whole node's.
    pub rows: Option<fulgurite::retain::Regions>,
}

/// **One row of a repeater, as the journal signs it** — M64/T64.15
/// (`docs/lss-selectors-decision.md` §7). A repeater is one table node,
/// so it used to be signed as one: a hovered row's look, or the tint
/// before it, damaged the whole list. Its commands are split by the row
/// band each falls in instead — the band from the repeater's own extent
/// and scroll offset, so a row is told by its *data* index — and each
/// row is signed apart.
#[derive(Clone, Copy)]
pub(crate) struct RowSig {
    row: u64,
    rect: [f32; 4],
    hash: u64,
}

/// A repeater's rows in one frame: the hash of its commands that fall in
/// no single row's band (its own fill, its clip, a scrollbar), and the
/// range of its rows in that frame's [`RowSig`] list.
#[derive(Clone, Copy)]
pub(crate) struct Bands {
    node: u32,
    own: u64,
    from: u32,
    to: u32,
}

struct FrameRecord {
    frame: u64,
    /// The tree's structure changed under us (hot reload, a different
    /// tree): indices before this frame are not comparable to indices
    /// after it, and the baseline was re-seeded.
    reset: bool,
    /// How many of [`Journal::changes`] are this frame's: the records'
    /// counts, in order, partition that ring. A `Vec<Change>` per record
    /// was one allocation per changed frame, which the allocation gate's
    /// idle legs never built (M91/T91.54, R-agent-8).
    len: u32,
}

/// What a `since` query found.
pub(crate) struct Report {
    pub changed: Vec<Coalesced>,
    /// History did not reach back to `since` — the answer is partial.
    pub truncated: bool,
    /// A baseline reset happened inside the interval, or the interval
    /// starts after the newest frame (a cursor from another journal).
    pub reset: bool,
    pub oldest_frame: u64,
}

#[derive(Default)]
pub(crate) struct Journal {
    /// Structural identity of the table the baseline was taken from.
    fingerprint: u64,
    geom: Vec<Geom>,
    sums: Vec<u64>,
    /// Whether each node drew anything in the baseline frame.
    paints: Vec<bool>,
    records: VecDeque<FrameRecord>,
    /// Every recorded frame's changes, oldest first, one ring for all of
    /// them: a frame's are appended, and the oldest record's are dropped
    /// from the front when it leaves. Its capacity grows to the most the
    /// ring has held and stays, so a changing frame allocates nothing in
    /// steady state (M91/T91.54).
    changes: VecDeque<Change>,
    seeded: bool,
    /// This frame's measurement, retained across frames. Three
    /// collections were allocated and dropped per call before
    /// 2026-09-02 — 172 KB per frame at 1k nodes, on the dev path
    /// (`docs/plan-review-fixes.md` F2.2).
    next_geom: Vec<Geom>,
    next_sums: Vec<u64>,
    next_paints: Vec<bool>,
    /// Whether each node clips its children, this frame — retained, as
    /// the three above are (M64/T64.11).
    clips: Vec<bool>,
    list: fulgurite::DisplayList,
    /// The repeaters' rows, the baseline's and this frame's, retained and
    /// swapped as `geom` is (M64/T64.15).
    bands: Vec<Bands>,
    rows: Vec<RowSig>,
    next_bands: Vec<Bands>,
    next_rows: Vec<RowSig>,
    /// The focus ring the baseline frame drew (M99/T99.2).
    ring: Option<fulgurite::driver::FocusRing>,
}

/// Cheap structural identity of a table: shape only, no state. Detects a
/// swapped or reloaded tree, whose node indices mean something different.
fn fingerprint(table: &[NodeDesc]) -> u64 {
    let mut h = table.len() as u64;
    for d in table {
        h = h.wrapping_mul(0x9E37_79B9_7F4A_7C15).wrapping_add(
            d.first_child as u64 ^ ((d.parent as u64) << 16) ^ ((d.child_count as u64) << 48),
        );
    }
    h
}

/// Fill `geom` and `sums` for one frame, reusing all three buffers.
///
/// **Every node signs its own paint and nothing else — M27/T27.3.**
///
/// It used to fold: a container's signature was the mix of its
/// children's, so the table could be signed in one pass over the nodes
/// that actually draw instead of re-painting each subtree at every
/// depth. That solved the right problem and created two others, and both
/// were found by a drive script rather than by reading:
///
/// 1. **Damage amplified to the whole window.** A leaf's repaint flipped
///    every ancestor's folded signature, so every ancestor was reported
///    changed *with its own rect* — and the root's rect is the window.
///    A click on a 4 059 px² button reported 691 200 px² of damage,
///    **170x**, on a frame whose only real change was a 68x18 label.
/// 2. **A container's own paint was never signed at all.** The fold
///    contained its children and nothing of itself, so a container whose
///    background, shadow, radius — or, since M27/T27.1, whose border —
///    changed reported *nothing*. There was no test, because the fold
///    made every container look busy whenever anything under it moved.
///
/// So a container is signed by **its own paint**, with its table children
/// elided (`Painter::elides_children`, M99/T99.1, R-n-agent-1): each
/// container paints only what it draws itself, once, so the frame costs
/// O(N) commands and no fold. Until M99 it signed seven fields of its
/// state, which the derive's shadow had outgrown (its colour and offset
/// since M63/T63.6, the `disabled` shade since M97/T97.6) and a
/// hand-written container (a `ScrollView`'s track and thumb) never fit.
///
/// `child_count == 0` is the test for "paints arbitrary content", which
/// is deliberately true for the arena containers too: a `Repeat` has no
/// table children but does draw, and its window (and its clip) belong in
/// its own range. **Its rows are signed apart within it** (M64/T64.15,
/// [`RowSig`]): a change of rows alone damages those rows' boxes, not the
/// whole list.
#[allow(clippy::too_many_arguments)]
fn measure_into(
    tree: &TreeRef,
    geom: &mut Vec<Geom>,
    sums: &mut Vec<u64>,
    paints: &mut Vec<bool>,
    clips: &mut Vec<bool>,
    list: &mut fulgurite::DisplayList,
    live: &[bool],
    bands: &mut Vec<Bands>,
    rows: &mut Vec<RowSig>,
) {
    let n = tree.table.len();
    geom.clear();
    sums.clear();
    paints.clear();
    clips.clear();
    list.clear();
    bands.clear();
    rows.clear();
    // M82/T82.3: the frame's fill table, so a leaf's `ops::fill` paints
    // here what it paints on screen. `set_fills` reuses the buffer.
    list.set_fills(tree.fills);
    sums.resize(n, 0);
    paints.resize(n, false);

    for (i, (d, sum)) in tree.table.iter().zip(sums.iter_mut()).enumerate() {
        let st = tree.states[i];
        // The clip it is drawn under (M64/T64.11): its parent's, narrowed
        // by the parent's own rect if the parent clips. A parent precedes
        // its children in the table, so both are already written.
        let clip = match d.parent {
            fulgurite::desc::NO_PARENT => NO_CLIP,
            p => {
                let p = p as usize;
                if clips[p] { geom[p].shown() } else { geom[p].clip }
            }
        };
        geom.push(Geom { size: st.size, pos: st.pos, clip, ink: NO_INK });
        // Asked of a container that answers for itself, and of nothing
        // else: a leaf has no children to clip.
        clips.push(d.child_count > 0 && live[i] && fulgurite::ops::clips_at(tree.root.node(i), &st));
        // **Only nodes `node(i)` actually answers for.** For an index
        // inside a branch that is not laid out, it answers with the
        // enclosing container, and painting that container at `i` runs
        // off the end of `states` — see `crate::live_nodes`.
        if d.child_count == 0 && live[i] {
            let from = list.len();
            // Through the helper its parent paints it by, so a leaf's own
            // opacity is in its signature (M63/T63.4); an ancestor's is in
            // the ancestor's, below.
            fulgurite::ops::paint_child(tree.root.node(i), tree.states, i, list);
            *sum = list.hash_from(from);
            paints[i] = list.len() > from;
            geom[i].ink = ink_from(list, from);
            if paints[i] {
                sign_rows(tree, i, &st, list, from, bands, rows);
            }
        }
    }

    // A container's *own* paint: what it draws around its children, which
    // are signed on their own above.
    for (i, d) in tree.table.iter().enumerate() {
        if d.child_count == 0 {
            continue;
        }
        // **A container that paints a part itself is signed by painting
        // it** — M48/T48.4. A `Picker`'s trigger is a table node its
        // `Picker` draws: `node(trigger)` answers with the picker, so the
        // trigger is a stand-in and is never signed, and the picker's
        // state-only signature has none of the trigger's text or swatch.
        // Choosing a colour changed the trigger and the journal reported
        // nothing (the drive's picker rows, once a repainting action with
        // no damage over its widget began to fail). A part is told from a
        // hidden branch by its area: a hidden subtree is zeroed by
        // `layout`, and a part is laid out to be seen. Costs one paint of
        // such a container's subtree per frame, only where one exists.
        //
        // It paints if that paint drew anything — the M56 `paints` rule
        // below, for a part. The M56 merge found the two rules crossing:
        // this branch `continue`d past the line that sets `paints`, so a
        // chosen date was a change with no damage anywhere.
        if live[i] && owns_a_visible_part(tree, live, i) {
            let from = list.len();
            fulgurite::ops::paint_child(tree.root.node(i), tree.states, i, list);
            sums[i] = list.hash_from(from);
            paints[i] = list.len() > from;
            geom[i].ink = ink_from(list, from);
            continue;
        }
        // **Signed by its own paint** — M99/T99.1 (R-n-agent-1): the
        // container's `paint` into the scratch list with its table children
        // elided (`Painter::elides_children`), so what it draws itself is
        // what is hashed: the derive's shadow (its colour, offset and the
        // `disabled` shade included), fill, background, border and clip, or
        // a hand-written container's own (a `ScrollView`'s track and
        // thumb). It was seven fields of its state, which `ops::shadow` had
        // outgrown since M63/T63.6 and a hand-written container never fit.
        // A node `node(i)` does not answer for is not painted (see
        // `crate::live_nodes`).
        if !live[i] {
            sums[i] = 0;
            paints[i] = false;
            continue;
        }
        let st = &tree.states[i];
        let from = list.len();
        list.set_elide_children(true);
        tree.root.node(i).paint(tree.states, i, list);
        list.set_elide_children(false);
        // M63/T63.4: the container's fade, which every command under it is
        // painted through, so an ancestor-only opacity change damages the
        // container's box: the journal paints each leaf at its own index,
        // outside its ancestors' calls, and would otherwise see nothing.
        let fade = fulgurite::ops::fade_of(st);
        sums[i] = list.hash_from(from).wrapping_mul(0x9E37_79B9_7F4A_7C15).wrapping_add(fade as u64);
        // It paints if it drew anything but a clip's bracket: a transparent
        // container draws nothing. A faded container counts as painting,
        // though it may draw nothing itself: its fade is in every
        // descendant's pixels, so a change of it is a change over its box.
        paints[i] = fade != 0 || list.cmds[from..].iter().any(|c| !matches!(c, fulgurite::display::Cmd::PushClip { .. } | fulgurite::display::Cmd::PopClip));
        geom[i].ink = ink_from(list, from);
        if fade != 0 {
            geom[i].ink = union(geom[i].ink, geom[i].rect());
        }
    }
    // **A faded container inks everything under it** (M63/T63.4 with
    // M99/T99.3): its fade is in every descendant's pixels, a child's
    // shadow past the container's box included. Children follow their
    // parent in the table, so walking backwards folds each subtree into
    // its root before the root reaches its own parent.
    for i in (1..n).rev() {
        let p = tree.table[i].parent;
        if p == fulgurite::desc::NO_PARENT || !paints[p as usize] || fulgurite::ops::fade_of(&tree.states[p as usize]) == 0 {
            continue;
        }
        let ink = geom[i].ink();
        geom[p as usize].ink = union(geom[p as usize].ink, ink);
    }
}

/// **Sign a repeater's rows apart** (M64/T64.15, [`RowSig`]): each of
/// node `i`'s commands from `from` falls in one row's band, or in none (its
/// own). Only a node that virtualizes and reports its item extent; any
/// other is signed whole, as before.
fn sign_rows(
    tree: &TreeRef,
    i: usize,
    st: &fulgurite::NodeState,
    list: &fulgurite::DisplayList,
    from: usize,
    bands: &mut Vec<Bands>,
    rows: &mut Vec<RowSig>,
) {
    let node = tree.root.node(i);
    if !node.virtualizes() {
        return;
    }
    let mut stats = fulgurite::desc::NodeStats::default();
    node.stats(&mut stats);
    let Some(e) = stats.item_extent.filter(|e| e.is_finite() && *e > 0.0) else { return };
    let off = node.scroll_offset().unwrap_or(0.0);
    let mix = |h: u64, v: u64| (h ^ v).wrapping_mul(0x0100_0000_01B3).rotate_left(5);
    let start = rows.len();
    let mut own = 0u64;
    for k in from..list.len() {
        let h = list.hash_range(k, k + 1);
        let band = cmd_rect(&list.cmds[k]).and_then(|r| {
            let (a, b) = (((r[1] - st.pos.y + off) / e).floor(), ((r[3] - st.pos.y + off) / e - 1e-3).floor());
            (a == b && a >= 0.0 && r[3] > r[1]).then_some(a as u64)
        });
        match band {
            // A row damages its band and whatever its commands ink past it
            // (M99/T99.3): a row's shadow is banded by its box and drawn
            // by its spread.
            Some(row) => {
                let ink = fulgurite::display::cmd_ink(&list.cmds[k]).unwrap_or(NO_INK);
                match rows[start..].iter_mut().find(|s| s.row == row) {
                    Some(s) => {
                        s.hash = mix(s.hash, h);
                        s.rect = union(s.rect, ink);
                    }
                    None => {
                        let y = st.pos.y + row as f32 * e - off;
                        rows.push(RowSig { row, rect: union([st.pos.x, y, st.pos.x + st.size.w, y + e], ink), hash: mix(0, h) });
                    }
                }
            }
            None => own = mix(own, h),
        }
    }
    bands.push(Bands { node: i as u32, own, from: start as u32, to: rows.len() as u32 });
}

/// The rect a command is **banded** by, for [`sign_rows`]: its box, so a
/// row's shadow falls in the row it belongs to. What it damages is its
/// ink (`fulgurite::display::cmd_ink`, M99/T99.3), which `sign_rows`
/// unions into the row's rect. `None` for one that draws nothing of its
/// own (a clip's end).
fn cmd_rect(c: &fulgurite::display::Cmd) -> Option<[f32; 4]> {
    use fulgurite::display::Cmd;
    Some(match c {
        Cmd::Rect { rect, .. }
        | Cmd::Text { rect, .. }
        | Cmd::RoundedRect { rect, .. }
        | Cmd::StrokedRect { rect, .. }
        | Cmd::Shadow { rect, .. }
        | Cmd::Gradient { rect, .. }
        | Cmd::Image { rect, .. }
        | Cmd::Glass { rect, .. }
        | Cmd::PushClip { rect }
        | Cmd::Path { rect, .. } => *rect,
        // The box it inks, as retention damages it (M94d, R-h-close-52).
        Cmd::Line { a, b, width, .. } => fulgurite::raster::line_box(*a, *b, *width),
        _ => return None,
    })
}

/// **The rows of repeater `i` that changed between two frames** — their
/// boxes, old and new — or `None` when its own commands changed too, or it
/// was not signed by rows in either frame (M64/T64.15).
fn changed_rows(i: u32, old: (&[Bands], &[RowSig]), new: (&[Bands], &[RowSig])) -> Option<fulgurite::retain::Regions> {
    let find = |b: &[Bands]| b.binary_search_by_key(&i, |x| x.node).ok().map(|k| b[k]);
    let (ob, nb) = (find(old.0)?, find(new.0)?);
    if ob.own != nb.own {
        return None;
    }
    let (or, nr) = (&old.1[ob.from as usize..ob.to as usize], &new.1[nb.from as usize..nb.to as usize]);
    let mut out = fulgurite::retain::Regions::default();
    for n in nr {
        match or.iter().find(|o| o.row == n.row) {
            Some(o) if o.hash == n.hash && o.rect == n.rect => {}
            Some(o) => {
                out.push(o.rect);
                out.push(n.rect);
            }
            None => out.push(n.rect),
        }
    }
    for o in or.iter().filter(|o| !nr.iter().any(|n| n.row == o.row)) {
        out.push(o.rect);
    }
    (!out.is_empty()).then_some(out)
}

/// Whether container `i` has a direct child it paints itself: a node
/// `node()` does not answer for (a stand-in, `live` false) that is laid
/// out with area — see the part-signing branch in `measure_into`.
fn owns_a_visible_part(tree: &TreeRef, live: &[bool], i: usize) -> bool {
    let d = &tree.table[i];
    let mut c = d.first_child as usize;
    for _ in 0..d.child_count {
        let s = &tree.states[c];
        if !live[c] && s.size.w > 0.0 && s.size.h > 0.0 {
            return true;
        }
        if tree.table[c].next_sibling == 0 {
            break;
        }
        c = tree.table[c].next_sibling as usize;
    }
    false
}

impl Journal {
    /// Record one completed frame, diffing against the previous one.
    /// Returns true when the tree's structure changed under us, so the
    /// audit can re-seed its finding set in step (indices either side of
    /// a reload address different nodes).
    /// `live` is `crate::live_nodes_with`'s answer for this frame, which
    /// `Agent` keeps and shares with the auditor (M48/T48.8).
    ///
    /// `ring` is the focus ring the frame drew (`TreeMut::ring`): a change
    /// of it is recorded as a [`RING`] change, keyed on everything it is
    /// drawn from (its node, whether it shows, its rect, clip, colour,
    /// width and radius).
    pub fn record(&mut self, frame: u64, tree: &TreeRef, live: &[bool], ring: Option<fulgurite::driver::FocusRing>) -> bool {
        // Measured into the retained buffers, then swapped with the
        // baseline — so the two Vecs alternate roles instead of one pair
        // being allocated and the other dropped every frame.
        let mut clips = core::mem::take(&mut self.clips);
        let (mut geom, mut sums, mut paints, mut list) = (
            core::mem::take(&mut self.next_geom),
            core::mem::take(&mut self.next_sums),
            core::mem::take(&mut self.next_paints),
            core::mem::take(&mut self.list),
        );
        let (mut bands, mut rows) = (core::mem::take(&mut self.next_bands), core::mem::take(&mut self.next_rows));
        measure_into(tree, &mut geom, &mut sums, &mut paints, &mut clips, &mut list, live, &mut bands, &mut rows);
        self.list = list;
        self.clips = clips;
        let fp = fingerprint(tree.table);

        // First frame, or the tree's structure changed: seed a baseline.
        // Nothing is reported as "changed" — there is no comparable prior
        // state — but a structural reset is flagged so the agent knows why.
        if !self.seeded || fp != self.fingerprint {
            let reset = self.seeded;
            self.push(FrameRecord { frame, reset, len: 0 });
            self.fingerprint = fp;
            self.ring = ring;
            core::mem::swap(&mut self.geom, &mut geom);
            core::mem::swap(&mut self.sums, &mut sums);
            core::mem::swap(&mut self.paints, &mut paints);
            core::mem::swap(&mut self.bands, &mut bands);
            core::mem::swap(&mut self.rows, &mut rows);
            self.next_geom = geom;
            self.next_sums = sums;
            self.next_paints = paints;
            (self.next_bands, self.next_rows) = (bands, rows);
            self.seeded = true;
            return reset;
        }

        let mut len = 0u32;
        for i in 0..geom.len() {
            let moved = geom[i] != self.geom[i];
            let repainted = sums[i] != self.sums[i];
            if moved || repainted {
                len += 1;
                self.changes.push_back(Change {
                    idx: i as u32,
                    old: self.geom[i],
                    new: geom[i],
                    geometry: moved,
                    // Paint folds geometry, so a pure move also flips the
                    // checksum; "content" means changed beyond geometry.
                    content: repainted && !moved,
                    paints: paints[i] || self.paints[i],
                    // A repeater whose rows alone repainted damages them
                    // (M64/T64.15); a move is the whole node's.
                    rows: if repainted && !moved {
                        changed_rows(i as u32, (&self.bands, &self.rows), (&bands, &rows))
                    } else {
                        None
                    },
                });
            }
        }
        if ring != self.ring {
            let (old, new) = (ring_geom(self.ring), ring_geom(ring));
            let moved = old != new;
            len += 1;
            self.changes.push_back(Change {
                idx: RING,
                old,
                new,
                geometry: moved,
                // The same rect in another colour, width or radius.
                content: !moved,
                paints: true,
                rows: None,
            });
            self.ring = ring;
        }
        self.push(FrameRecord { frame, reset: false, len });
        core::mem::swap(&mut self.geom, &mut geom);
        core::mem::swap(&mut self.sums, &mut sums);
        core::mem::swap(&mut self.paints, &mut paints);
        core::mem::swap(&mut self.bands, &mut bands);
        core::mem::swap(&mut self.rows, &mut rows);
        self.next_geom = geom;
        self.next_sums = sums;
        self.next_paints = paints;
        (self.next_bands, self.next_rows) = (bands, rows);
        false
    }

    fn push(&mut self, rec: FrameRecord) {
        // The ring's whole capacity at once, on the first record: grown
        // by doubling it reallocated at 128 and 256 frames, which
        // `tests/alloc_frame_done.rs` read as 0.04 per call (M48/T48.8).
        if self.records.capacity() == 0 {
            self.records.reserve_exact(DEFAULT_CAPACITY + 1);
        }
        self.records.push_back(rec);
        while self.records.len() > DEFAULT_CAPACITY {
            if let Some(old) = self.records.pop_front() {
                self.changes.drain(..old.len as usize);
            }
        }
    }

    pub fn oldest_frame(&self) -> u64 {
        self.records.front().map_or(0, |r| r.frame)
    }

    /// Coalesce every change in `(since, now]`.
    pub fn since(&self, since: u64) -> Report {
        // Records for frames F_min..=F_max describe changes *arriving at*
        // those frames, so the interval is fully covered iff we still hold
        // the record for `since + 1`.
        let oldest = self.oldest_frame();
        let truncated = self.seeded && since.saturating_add(1) < oldest;

        let mut order: Vec<u32> = Vec::new();
        let mut acc: std::collections::HashMap<u32, Coalesced> = std::collections::HashMap::new();
        // A cursor past the newest frame is from another journal: a
        // client's, held across a hot swap, whose new session's agent
        // counts from 0 again. The interval it names was never recorded
        // here, so it is a reset, not "nothing changed" (M94/T94.21,
        // R-h-agent-2). Only while the new session is behind the cursor:
        // once it runs past, the number reads as one of its own, which is
        // why the agent carries a session beside it (`Agent::cursor`,
        // M95/T95.18, R-i-agent-4).
        let mut reset = self.seeded && since > self.records.back().map_or(0, |r| r.frame);

        let mut at = 0;
        for rec in &self.records {
            let span = at..at + rec.len as usize;
            at = span.end;
            if rec.frame <= since {
                continue;
            }
            reset |= rec.reset;
            for c in self.changes.range(span) {
                match acc.get_mut(&c.idx) {
                    Some(prev) => {
                        prev.new = c.new;
                        prev.geometry |= c.geometry;
                        prev.content |= c.content;
                        prev.paints |= c.paints;
                        prev.rows = match (prev.rows, c.rows) {
                            (Some(mut a), Some(b)) => {
                                for r in b.as_slice() {
                                    a.push(*r);
                                }
                                Some(a)
                            }
                            _ => None,
                        };
                    }
                    None => {
                        order.push(c.idx);
                        acc.insert(
                            c.idx,
                            Coalesced {
                                idx: c.idx,
                                old: c.old,
                                new: c.new,
                                geometry: c.geometry,
                                content: c.content,
                                paints: c.paints,
                                rows: c.rows,
                            },
                        );
                    }
                }
            }
        }

        let changed = order.into_iter().filter_map(|i| acc.remove(&i)).collect();
        Report { changed, truncated, reset, oldest_frame: oldest }
    }
}

/// Union of a coalesced report's old and new bounds — the damage rect.
/// The damaged **region set**, not its bounding box — M27/T27.3.
///
/// [`damage`] below unions every changed rect into one box, and M18's own
/// doc says why that is the wrong answer: *"a box union is not closed
/// under anything useful: a scrollbar thumb moving down the right edge,
/// unioned with a toolbar across the top, is the whole window."* M18
/// replaced the union with a bounded set in the renderer and **this
/// surface was never updated**, so `ui.lastDamage` kept reporting the
/// pre-M18 quantity — and a drive script that bounded a widget's damage
/// by it read the whole window for a click on a button, because the
/// readout at the top and the control in the middle bound to the frame.
///
/// Capped at [`fulgurite::retain::MAX_REGIONS`], exactly as the
/// renderer caps it, so what an agent sees is what a frame would redraw
/// rather than a more optimistic parallel answer.
///
/// **And only nodes that draw** (M56). A spacer or a transparent
/// container that moved changed no pixel — the renderer's damage, taken
/// from commands, never saw it — but its box went into this set, and a
/// centring stage's four spacers and its row, all as wide as the stage,
/// merged into the stage's whole inner box: 7.47x an accordion whose own
/// damage was 1.00x (`tests/damage_paints.rs`). The move is still a
/// change, and `ui.lastChange` still reports it.
///
/// **And only what its clip lets through** (M64/T64.11, [`Geom::ink`]): a
/// child laid out past a clipping container's edge draws nothing there, so
/// its change damages the container's box and no more.
pub(crate) fn damage_regions(changed: &[Coalesced]) -> fulgurite::retain::Regions {
    let mut set = fulgurite::retain::Regions::default();
    for c in changed.iter().filter(|c| c.paints) {
        each_damaged(c, |r| set.push(r));
    }
    set
}

/// Each rect `c` damages: its rows' boxes inside its box as its clip lets
/// it through, for a repeater whose rows alone changed (M64/T64.15,
/// [`Change::rows`]), and its old and new ink otherwise. **A row is cut
/// by the box, not by the repeater's ink** (M99/T99.3): a repeater draws
/// its rows under a clip of its box, and its ink is only what it draws
/// now, so a row that stopped drawing (hidden, or moved off by a margin)
/// would be cut to nothing where it used to be. An empty rect is skipped: a zero-area node
/// contributes nothing, but a node that *became* zero-area still damages
/// where it used to be — hence both rects, each filtered on its own.
fn each_damaged(c: &Coalesced, mut f: impl FnMut([f32; 4])) {
    let mut put = |r: [f32; 4]| {
        if r[2] > r[0] && r[3] > r[1] {
            f(r);
        }
    };
    match c.rows {
        Some(rows) => {
            for r in rows.as_slice() {
                put(meet(*r, union(c.old.shown(), c.new.shown())));
            }
        }
        None => {
            put(c.old.ink());
            put(c.new.ink());
        }
    }
}

pub(crate) fn damage(changed: &[Coalesced]) -> Option<[f32; 4]> {
    let mut acc: Option<[f32; 4]> = None;
    for c in changed.iter().filter(|c| c.paints) {
        each_damaged(c, |r| {
            acc = Some(match acc {
                None => r,
                Some(a) => [a[0].min(r[0]), a[1].min(r[1]), a[2].max(r[2]), a[3].max(r[3])],
            });
        });
    }
    acc
}
