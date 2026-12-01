//! Content that paints on top of everything and is hit before it —
//! `docs/plan-capabilities.md` T15.0.
//!
//! # Why this is a phase and not a layout mode
//!
//! Two properties of the traversal defeat a widget-local overlay, and
//! neither is fixable inside a widget:
//!
//! - **A widget cannot escape an ancestor's clip.** `ScrollView::paint`
//!   pushes a clip, paints its content and pops it; a popup *inside*
//!   that subtree paints between those calls and is clipped by them. A
//!   dropdown inside a scrollable list is the commonest overlay there
//!   is, and it is exactly the case that fails.
//! - **A widget cannot paint above its later siblings.** Paint is a
//!   pre-order walk in declaration order, so a popup on child 2 is drawn
//!   before children 3..n and renders underneath them.
//!
//! A z-order layout mode fixes both and costs too much: it breaks the
//! invariant that **paint order is tree order**, which retention's
//! positional diff (T13.8) and the agent journal's per-node command
//! ranges both rest on, and it needs a node to have two parents in a
//! model whose premise is that the parent is a `const`.
//!
//! So **layout does not change at all**. [`pass::paint_overlaid`] runs
//! the ordinary walk, then repaints deferred subtrees *outside every
//! clip scope*. The stream is phase 1 then phase 2, both in table
//! order, so it stays deterministic and retention still holds. Opening
//! an overlay changes the stream's *length*, which `Incremental`
//! already answers with `Damage::All` — correct, and already built.
//!
//! [`pass::paint_overlaid`]: crate::pass::paint_overlaid
//!
//! # What it costs when nothing uses it
//!
//! Nothing. [`NoOverlays`] is a ZST whose [`OverlaySink::defer`] returns
//! `false`, so a widget that offers to defer paints inline instead and
//! the loop below never runs. That is the gating policy's second
//! mechanism — a type parameter, not a feature — and it is why this is
//! `no_std` with no allocator: [`Overlays`] is a fixed array.

/// How deep overlays may nest before the phase gives up.
///
/// A submenu inside a menu inside a popup is three. Deferrals made
/// *during* phase 2 are painted in the following round, so a chain
/// works; the cap stops a widget that defers itself from spinning.
pub const MAX_ROUNDS: usize = 4;

/// One deferral: the node to repaint in the overlay phase, addressed the
/// way a [`Hit`](crate::hit::Hit) addresses a node.
///
/// **`inner` is the arena origin**, and it exists because a popup defers
/// its *own* index from inside its own paint: inside an arena — a `List`
/// item, a `Repeat` row, a `Dyn` island — that index is the item's, not
/// the main table's. The pass used to repaint the main-table node with
/// that number, so a `Select` inside a `List` drew no menu at all
/// (M85/T85.6, `docs/plan-layout-input.md` "What building found (M85)").
/// The arena owner tells the painter which item it is painting
/// ([`Painter::in_arena`](crate::display::Painter::in_arena)), and
/// [`Deferring`] records `node` = the owner's main-table index and
/// `inner` = the row and the item-local node — exactly the pair a hit
/// inside that item answers, so [`Handlers`](crate::event::Handlers)
/// routes a press on the overlay the way it routes one on the row.
/// `Node::arena_node` (behind `alloc`) resolves it.
///
/// One level, as `Hit::inner` is: an arena inside an arena's item is
/// refused (the popup paints inline, clipped), for the reason an inner
/// hit drops a nested row.
///
/// **`fade` is the opacity in force where it deferred** (M63/T63.4): the
/// overlay phase paints the node outside every ancestor's call, so an
/// ancestor's [`Faded`](crate::display::Faded) would be lost; the deferral
/// carries it instead ([`Painter::defer`](crate::display::Painter::defer)),
/// and phase 2 wraps the repaint in it. Kept only where the build honours
/// an opacity ([`crate::ops::HONOURS_OPACITY`]); `0` elsewhere. A byte in
/// padding: `Deferred` stays 32 B on a host. **Not part of which node an
/// entry is** — [`Deferred::same_node`] compares the other two.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Deferred {
    /// Main-table node: the deferred node itself, or its arena's owner.
    pub node: u32,
    /// The row and the row-local node, when `node` is an arena owner.
    pub inner: Option<crate::hit::Inner>,
    /// 255 minus the alpha the deferred subtree paints at; `0` is opaque.
    pub fade: u8,
}

impl Deferred {
    /// A main-table node.
    pub const fn at(node: u32) -> Self {
        Deferred { node, inner: None, fade: 0 }
    }

    /// Whether `self` and `other` name the same node, whatever their fades.
    pub fn same_node(&self, other: &Deferred) -> bool {
        self.node == other.node && self.inner == other.inner
    }
}

/// Where a deferred subtree is recorded until the overlay phase.
///
/// Implemented twice: [`NoOverlays`] refuses every deferral and costs
/// nothing, [`Overlays<N>`] holds up to `N` in a fixed array.
pub trait OverlaySink {
    /// Record `d` to be painted in the overlay phase.
    ///
    /// **Returns whether it was recorded.** A widget that gets `false`
    /// must paint inline instead — that is what makes `NoOverlays` a
    /// working configuration rather than a broken one, and what makes a
    /// full [`Overlays<N>`] degrade to a clipped popup rather than a
    /// missing one.
    fn defer(&mut self, d: Deferred) -> bool;

    /// How many deferrals are recorded.
    fn len(&self) -> usize;

    fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// The `k`th deferral, in the order they were made — with its arena
    /// origin. **Required**: a sink that kept only the main-table index
    /// would hand phase 2 an arena owner to repaint whole, outside its
    /// clip, instead of the one node inside it.
    fn entry(&self, k: usize) -> Deferred;

    /// The `k`th deferral's main-table node: the deferred node, or the
    /// owner of the arena it lives in. What focus, Tab and the host's
    /// "which overlay is on top" read, since none of them can address a
    /// node inside an arena.
    fn at(&self, k: usize) -> u32 {
        self.entry(k).node
    }

    /// Forget them all. `paint_overlaid` calls this before phase 1, so
    /// a sink is reusable across frames without the host clearing it.
    fn clear(&mut self);

    /// How many deferrals were refused for lack of room since the last
    /// [`clear`](Self::clear).
    ///
    /// Non-zero means an overlay was painted inline — clipped, and
    /// possibly under a later sibling. Counted rather than silent, on
    /// the same rule `InputQueue::dropped` follows.
    fn refused(&self) -> u32 {
        0
    }
}

/// No overlays: every deferral is refused and the phase never runs.
///
/// The default, and a ZST. A tree that declares no overlay compiles to
/// exactly the code it did before T15.0.
#[derive(Clone, Copy, Debug, Default)]
pub struct NoOverlays;

impl OverlaySink for NoOverlays {
    fn defer(&mut self, _: Deferred) -> bool {
        false
    }
    fn len(&self) -> usize {
        0
    }
    fn entry(&self, _: usize) -> Deferred {
        // Unreachable through `paint_overlaid`, which guards on `len`.
        // A panic would be a worse answer than a harmless index for a
        // frame loop, so this returns the root.
        Deferred::at(0)
    }
    fn clear(&mut self) {}
}

/// Up to `N` deferred subtrees, in a fixed array.
///
/// `N` overlays cost `N * 16` bytes and no heap: a [`Deferred`] packed
/// as the node, the row and the row-local node (`u32::MAX` there for a
/// main-table deferral). `Overlays<8>` is 144 bytes, which is what a
/// menu with submenus needs. **`N * 24` where the build honours an
/// opacity** ([`crate::ops::HONOURS_OPACITY`], M63/T63.4), whose slot also
/// keeps the deferral's fade: `Overlays<8>` is 208 bytes there. Size it above the deepest stack of
/// simultaneously-open overlays, not at the number of overlay *widgets*
/// in the tree.
#[derive(Clone, Copy, Debug)]
pub struct Overlays<const N: usize> {
    buf: [Slot; N],
    len: usize,
    refused: u32,
}

/// One packed [`Deferred`]: `local == NOT_IN_ARENA` is `inner: None`.
#[derive(Clone, Copy, Debug)]
struct Slot {
    node: u32,
    local: u32,
    row: u64,
    #[cfg(feature = "opacity")]
    fade: u8,
}

const NOT_IN_ARENA: u32 = u32::MAX;

impl<const N: usize> Default for Overlays<N> {
    fn default() -> Self {
        let empty = Slot {
            node: 0,
            local: NOT_IN_ARENA,
            row: 0,
            #[cfg(feature = "opacity")]
            fade: 0,
        };
        Overlays { buf: [empty; N], len: 0, refused: 0 }
    }
}

impl<const N: usize> OverlaySink for Overlays<N> {
    fn defer(&mut self, d: Deferred) -> bool {
        if self.len == N {
            self.refused = self.refused.saturating_add(1);
            return false;
        }
        let (local, row) = match d.inner {
            None => (NOT_IN_ARENA, 0),
            Some(inn) => (inn.node, inn.row),
        };
        self.buf[self.len] = Slot {
            node: d.node,
            local,
            row,
            #[cfg(feature = "opacity")]
            fade: d.fade,
        };
        self.len += 1;
        true
    }
    fn len(&self) -> usize {
        self.len
    }
    fn entry(&self, k: usize) -> Deferred {
        let s = self.buf[k.min(N.saturating_sub(1))];
        Deferred {
            node: s.node,
            inner: (s.local != NOT_IN_ARENA).then_some(crate::hit::Inner { row: s.row, node: s.local }),
            #[cfg(feature = "opacity")]
            fade: s.fade,
            #[cfg(not(feature = "opacity"))]
            fade: 0,
        }
    }
    fn clear(&mut self) {
        self.len = 0;
        self.refused = 0;
    }
    fn refused(&self) -> u32 {
        self.refused
    }
}

/// A [`Painter`](crate::display::Painter) that routes deferrals to a
/// sink and forwards everything else.
///
/// The wrapper shape `Scaled` and `Recording` already use, and it
/// composes with them, outermost: `paint → Deferring(Scaled(Recording(sink)))`.
/// A faded subtree's [`Faded`](crate::display::Faded) sits above all three
/// (M63/T63.4), and hands [`Painter::defer`](crate::display::Painter::defer)
/// the fade this records.
/// `Recording` sits inside `Scaled` so that damage is physical
/// (M40/T40.1, R1-F1; [`crate::retain::Recording`]).
pub struct Deferring<'a, O: OverlaySink> {
    inner: &'a mut dyn crate::display::Painter,
    sink: &'a mut O,
    /// The node the overlay phase is currently painting, if any.
    ///
    /// Its own deferral is refused, which is what stops a widget that
    /// defers itself from being re-deferred forever: in phase 1 it is
    /// recorded, and in phase 2 it is told `false` and paints inline —
    /// which is correct there, because phase 2 already runs outside
    /// every clip.
    painting: Option<Deferred>,
    /// The arena item being painted — `(owner, row)` — set by
    /// [`Painter::in_arena`](crate::display::Painter::in_arena), and how
    /// deep in arenas the walk is. A deferral at depth 1 is recorded
    /// with its origin; at depth 2 or more its owner's index is itself
    /// item-local, so it is refused and paints inline.
    arena: Option<(u32, u64)>,
    depth: u8,
}

impl<'a, O: OverlaySink> Deferring<'a, O> {
    /// Phase 1: nothing is being repainted, so every deferral is taken.
    pub fn new(inner: &'a mut dyn crate::display::Painter, sink: &'a mut O) -> Self {
        Deferring { inner, sink, painting: None, arena: None, depth: 0 }
    }

    /// Phase 2, repainting `d`. `d`'s own deferral is refused; a
    /// *different* node deferred from inside it — a submenu — is taken
    /// and painted in the next round. A node inside an arena is
    /// repainted *inside* its item, so a submenu deferred from it is
    /// recorded against the same `(owner, row)`.
    pub fn repainting(
        inner: &'a mut dyn crate::display::Painter,
        sink: &'a mut O,
        d: Deferred,
    ) -> Self {
        let arena = d.inner.map(|inn| (d.node, inn.row));
        Deferring { inner, sink, painting: Some(d), arena, depth: arena.is_some() as u8 }
    }
}

impl<O: OverlaySink> crate::display::Painter for Deferring<'_, O> {
    fn rect(&mut self, rect: crate::display::Rect, color: crate::display::Color) {
        self.inner.rect(rect, color);
    }
    /// The one text forward: `text_weighted` and `text`
    /// reach it through their provided bodies (M80/T80.1), and it forwards
    /// the line pitch through `inner.text_run`, never `inner.text_weighted`,
    /// which would drop it — and the alignment (M63/T63.3) and the
    /// decoration (M64/T64.12) with it.
    #[allow(clippy::too_many_arguments)]
    fn text_run(
        &mut self,
        rect: crate::display::Rect,
        s: &str,
        size: f32,
        weight: f32,
        line_height: u8,
        look: crate::style::TextLook,
        color: crate::display::Color,
    ) {
        self.inner.text_run(rect, s, size, weight, line_height, look, color);
    }
    fn rounded_rect(
        &mut self,
        rect: crate::display::Rect,
        color: crate::display::Color,
        radius: f32,
    ) {
        self.inner.rounded_rect(rect, color, radius);
    }

    fn stroked_rect(
        &mut self,
        rect: crate::display::Rect,
        color: crate::display::Color,
        radius: f32,
        width: f32,
    ) {
        self.inner.stroked_rect(rect, color, radius, width);
    }
    fn shadow(
        &mut self,
        rect: crate::display::Rect,
        radius: f32,
        spread: f32,
        offset: Option<crate::desc::Point>,
        color: crate::display::Color,
    ) {
        self.inner.shadow(rect, radius, spread, offset, color);
    }
    // The four below are `Painter`'s *provided* methods, and forwarding
    // them is not optional -- **it was omitted, and the default bodies
    // silently rewrote the frame.** `line` and `image` default to no-ops
    // and `gradient` defaults to a flat fill of its first stop, so every
    // line and image painted under an overlay pass was dropped and every
    // gradient was flattened. Measured before the fix on a four-command
    // list: four commands in, two out.
    //
    // A provided body is the right answer for a *leaf* painter that
    // cannot draw the thing -- that is what `display.rs` says and it is
    // correct there. For a *wrapper* it is the wrong answer in every
    // case, because the wrapper can always forward, and the default
    // instead acts on the wrapper itself. `Scaled` and `Recording`
    // override all eleven; this type overrode seven, and the four it
    // missed are exactly the ones added after it (T15.2's image, T15.3's
    // line and gradient, T16.12's `clip_bounds`).
    //
    // `tests/overlay.rs::deferring_forwards_every_command` pins it.
    fn line(
        &mut self,
        a: crate::desc::Point,
        b: crate::desc::Point,
        width: f32,
        color: crate::display::Color,
    ) {
        self.inner.line(a, b, width, color);
    }
    fn gradient(
        &mut self,
        rect: crate::display::Rect,
        stops: crate::display::Stops,
        shape: crate::display::GradShape,
        corner: f32,
    ) {
        self.inner.gradient(rect, stops, shape, corner);
    }
    fn image(
        &mut self,
        rect: crate::display::Rect,
        id: crate::display::ImageId,
        tint: crate::display::Color,
        frame: u32,
    ) {
        self.inner.image(rect, id, tint, frame);
    }
    /// Culling must survive an overlay pass. The default is `None`,
    /// which means "cull nothing" -- correct for a painter with no
    /// surface, and a silent 8x regression in `List::paint` here
    /// (T16.12, `docs/plan-invalidation.md`).
    fn clip_bounds(&self) -> Option<crate::display::Rect> {
        self.inner.clip_bounds()
    }
    /// Forwarded, so a deferred node's fill paints in phase 2 as it
    /// would have inline — M82/T82.3 (`tests/overlay.rs`).
    fn fills(&self) -> &[crate::style::Fill] {
        self.inner.fills()
    }
    /// Forwarded, so a deferred node's paths paint in phase 2 — M82/T82.5.
    /// The transform is the path's own argument, so there is no scope to
    /// balance across the phases.
    fn path(
        &mut self,
        els: &[crate::display::PathEl],
        xf: crate::display::Affine,
        paint: crate::display::PathPaint,
    ) {
        self.inner.path(els, xf, paint);
    }
    fn glass(
        &mut self,
        rect: crate::display::Rect,
        radius: f32,
        material: crate::display::Material,
    ) {
        self.inner.glass(rect, radius, material);
    }
    fn push_clip(&mut self, rect: crate::display::Rect) {
        self.inner.push_clip(rect);
    }
    fn pop_clip(&mut self) {
        self.inner.pop_clip();
    }
    /// Forwarded, so a deferred node's shader paints in phase 2 as the
    /// bracket and not as the clip the provided body would turn it into —
    /// M83/T83.3 (`tests/shader_cmd.rs`, `deferring_forwards_the_bracket`).
    #[cfg(feature = "shader")]
    fn shader(&mut self, rect: crate::display::Rect, id: crate::display::ShaderId, uniforms: &[u8]) {
        self.inner.shader(rect, id, uniforms);
    }
    #[cfg(feature = "shader")]
    fn shader_end(&mut self) {
        self.inner.shader_end();
    }
    /// Records `fade` with the deferral (M63/T63.4), and refuses the node
    /// being repainted **whatever its fade**: phase 2 repaints it through a
    /// wrapper, so the fade it asks with then is the composed one, and a
    /// comparison that included it would re-defer the node every round.
    fn defer(&mut self, i: u32, fade: u8) -> bool {
        let fade = if crate::ops::HONOURS_OPACITY { fade } else { 0 };
        let d = match (self.depth, self.arena) {
            (0, _) => Deferred { node: i, inner: None, fade },
            (1, Some((owner, row))) => Deferred { node: owner, inner: Some(crate::hit::Inner { row, node: i }), fade },
            // Nested arenas: `owner` would be item-local. Inline instead.
            _ => return false,
        };
        if self.painting.is_some_and(|p| p.same_node(&d)) {
            return false;
        }
        self.sink.defer(d)
    }
    /// Where a deferral made now comes from — see [`Deferred`].
    fn in_arena(&mut self, at: Option<(u32, u64)>) {
        match at {
            Some(a) => {
                self.depth = self.depth.saturating_add(1);
                if self.depth == 1 {
                    self.arena = Some(a);
                }
            }
            None => {
                self.depth = self.depth.saturating_sub(1);
                if self.depth == 0 {
                    self.arena = None;
                }
            }
        }
    }
}
