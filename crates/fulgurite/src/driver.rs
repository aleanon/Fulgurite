//! **The frame's order, written once** — M92/T92.30
//! (`docs/seams-decision.md` §1, R-g-emb-5).
//!
//! The passes are in [`crate::pass`], and until this module the sequence
//! that calls them — tick, intake, dispatch, the drains, the marks,
//! `update`, the idle skip, layout, place, paint, the overlay settle —
//! existed once in the `std` host and once, by hand and with steps
//! missing, in every firmware. [`Driver`] is that sequence and the state
//! it needs between frames, with no allocator: a firmware and the `std`
//! host run the same code, in the same order.
//!
//! **What a host lends, per call** ([`Parts`]): the application, the
//! style and state arrays, the input state, the palette, and the surface
//! size and scale. **What it passes**: a measurer, a sink, elapsed
//! milliseconds. There is no clock trait: time goes in as a `dt` and a
//! deadline comes out as a number of milliseconds
//! ([`Driver::deadline_ms`]).
//!
//! **What a host adds** is [`Hooks`]: eleven named points in the order,
//! every one required, statically dispatched. A host with nothing to do
//! at a point writes an empty body and pays nothing for it; a point
//! added later breaks every host at compile time instead of being
//! dropped by a wildcard. The `std` host's inbox, spawner,
//! subscriptions, menus, key hook, sheet key, visibility watch and
//! shadow oracle are all hooks; a firmware's are empty.
//!
//! **The driver names no capacity.** The input queue's is `Q`, the
//! overlay sink's and the invalidation's are their own types', and the
//! application's tables arrive with their lengths erased
//! ([`crate::deferred`]).
//!
//! **The stream two hosts agree on** is what [`crate::Recording`] hands
//! [`Retention::observe`] and [`Retention::observe_dep`] under
//! [`crate::Scaled`], for the tree, every overlay round and the focus
//! ring (`docs/seams-decision.md` §2). [`Digest`] is the retention that
//! folds it, so a gate compares two hosts by building both with it.
//!
//! The order, `D` the driver's own step and `H` a hook:
//!
//! ```text
//!  1. D  tick: timers into the outbox; the three clocks; App::tick
//!  2. D  settle overlay focus
//!  3.    per event: H app_event for a menu, theme or navigation event;
//!        else D dispatch, then
//!        H claimed if a node took it and H unclaimed if none did;
//!        D long-press feed, touch promotion, linger and wheel-end arming
//!  4. H  after_dispatch
//!  5. D  drain the outbox: App::now first, H spawn for the rest
//!  6. D  mark what was handled; mark hover, press and focus moves, and
//!        re-cascade and mark what they restyle (H sheet; M62/T62.7a)
//!  7. H  deferred_in; D marks for what it applied
//!  8. D  App::update_marked
//!  9. H  after_update; D re-cascade and mark what a widget's own state
//!        change restyles (H sheet; M62/T62.7b)
//! 10. D  the idle skip; on a skip, H finished and return
//! 11. D  arena cascade (H sheet); layout; place; H placed
//! 12. D  paint: Scaled(Recording(sink, retain)), overlays, focus ring
//! 13. D  focus owed; Retention::finish
//! 14. H  finished
//! 15. D  remember and clear the marks; settle overlays; a widget state
//!        layout changed, re-cascaded and marked for the next frame
//! 16. D  the tick(0) query
//! ```
//!
//! [`Driver::tick`] is step 1, [`Driver::pump`] steps 2 to 15, and
//! [`Driver::frame`] all sixteen. H `stage` is called as each timed
//! stage ends.
// M97/T97.9 (R-k-gates-2): `let _ = f()` and `let _: T = f()` over a
// `#[must_use]` dispatch answer are refused here, a bare call by rustc's
// `unused_must_use`; every other shape that does not consume the answer
// (`_ = f()`, `let _x = f()`, `let _ = !f()`, `if f() {}`), in every module,
// by `tools/source-index/tests/dispatch_answers.rs` (M98/T98.10, `just
// scans`), which lists the shapes of use and refuses the rest.
#![deny(clippy::let_underscore_must_use)]

use crate::cx::{LayoutCx, TextMeasure};
use crate::desc::{Constraints, NodeDesc, NodeState, Point, Size};
use crate::display::{Painter, Rect};
use crate::event::{App, Event, InputRing, InputState, TouchPhase, Wrote};
use crate::gesture::LongPress;
use crate::invalidate::{Invalidation, Marks};
use crate::overlay::OverlaySink;
use crate::pass::{self, Consumed};
use crate::retain::{Damage, Retention};
use crate::style::{subtree_range, Interaction, Palette, Restyled, Style};
use crate::widget::{Node, Widget};

/// What a host lends the driver for one call. The host owns all of it.
pub struct Parts<'a, A: App> {
    pub app: &'a mut A,
    pub styles: &'a mut [Style],
    pub states: &'a mut [NodeState],
    /// Focus, capture and modifiers. Lent, not owned by the driver:
    /// dispatch takes it as an argument, and a host reads it between
    /// frames (where focus is, what the cursor is over).
    pub input: &'a mut InputState,
    /// The palette roles resolve against. Lent mutably since M92/T92.32:
    /// [`Hooks::after_update`] may replace it (a palette keyed on
    /// state), and the rest of the frame is cascaded, laid out and
    /// painted under the new one.
    pub palette: &'a mut Palette,
    /// The surface, in **physical** pixels.
    pub size: (u32, u32),
    /// Physical pixels per logical pixel.
    pub scale: f32,
    /// **What the platform covers at each edge** — M92/T92.53
    /// (R-g-mob-5): left, top, right and bottom, in physical pixels, of
    /// the surface a status bar, a cutout or a soft keyboard sits over.
    /// The root is laid out in what is left ([`Parts::limits`]) and placed
    /// at its corner ([`Parts::origin`]); `[0; 4]` on a desktop, where the
    /// window's surface is all the window's.
    pub insets: [u32; 4],
}

/// **The area a frame lays out in** — M92/T92.53: where the root is
/// placed, in logical pixels, and the limits it is laid out under. The
/// surface, less `insets` (physical, `[left, top, right, bottom]`), over
/// the scale; an inset wider than the surface leaves an empty area, never
/// a negative one.
pub fn area(size: (u32, u32), scale: f32, insets: [u32; 4]) -> (Point, Constraints) {
    let [l, t, r, b] = insets;
    let w = size.0.saturating_sub(l.saturating_add(r));
    let h = size.1.saturating_sub(t.saturating_add(b));
    let at = Point { x: l.min(size.0) as f32 / scale, y: t.min(size.1) as f32 / scale };
    (at, Constraints { min_w: 0.0, max_w: w as f32 / scale, min_h: 0.0, max_h: h as f32 / scale })
}

impl<A: App> Parts<'_, A> {
    /// The logical viewport: the physical surface less its insets, divided
    /// by the scale.
    pub fn limits(&self) -> Constraints {
        area(self.size, self.scale, self.insets).1
    }

    /// Where the root is placed, in logical pixels: the top-left inset
    /// (M92/T92.53).
    pub fn origin(&self) -> Point {
        area(self.size, self.scale, self.insets).0
    }
}

/// What a hook is lent for the length of its call: the host's [`Parts`]
/// and the driver's own marks.
pub struct Cx<'a, A: App, I: Invalidation> {
    pub app: &'a mut A,
    pub styles: &'a mut [Style],
    pub states: &'a mut [NodeState],
    pub input: &'a mut InputState,
    pub invalidation: &'a mut I,
    pub palette: &'a mut Palette,
    pub size: (u32, u32),
    pub scale: f32,
    /// [`Parts::insets`] (M92/T92.53).
    pub insets: [u32; 4],
    /// The driver's widget-state snapshot ([`Driver::widgets`],
    /// M62/T62.7b): a hook that takes a new sheet re-lists it
    /// ([`WidgetStates::watch`](crate::style::WidgetStates::watch)) before
    /// it cascades, and every cascade it runs reads it.
    #[cfg(feature = "alloc")]
    pub widgets: &'a mut crate::style::WidgetStates,
}

/// What [`Hooks::deferred_in`] applied.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Applied {
    /// A message changed something: the driver marks as it does for
    /// [`App::now`]'s — everything for an unsplit application, nothing
    /// more for a split one, whose bindings say where it landed.
    pub changed: bool,
    /// More is waiting than this frame took; [`Driver::more`] asks for
    /// another.
    pub more: bool,
}

/// A timed stage of [`Driver::pump`], handed to [`Hooks::stage`] **as it
/// ends**. A host that times frames reads a clock there; one that counts
/// passes counts here.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stage {
    /// Steps 2 to 10: intake, the drains, the marks and `update`.
    Input,
    /// The arena cascade; `styled` is whether any arena was.
    Cascade { styled: bool },
    Layout,
    Place,
    /// Step 12 and the first half of 13.
    Paint,
    /// `Retention::finish` through the settle: the frame's end.
    Finish,
    /// The idle skip took the frame: nothing after [`Stage::Input`] ran.
    Skipped,
}

/// What one [`Driver::pump`] did.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Frame {
    /// An event was consumed, or a hook handled one.
    pub handled: bool,
    /// The idle skip took it: nothing was laid out or painted, and the
    /// sink was not touched.
    pub skipped: bool,
    pub damage: Damage,
    /// [`App::tick`]`(0)` answered `true`: something is still moving.
    /// Asked by [`Driver::frame`] only; `false` from [`Driver::pump`].
    pub animating: bool,
    /// [`Driver::more`] at the frame's end.
    pub more: bool,
}

/// **The host's points in the order.** Every method is required (plan
/// §1 rule 4): a host with nothing to do writes an empty body, which
/// static dispatch removes.
///
/// `Sink` is the painter the host's frames go to. The driver paints into
/// it as a `dyn Painter`; naming the type is what lets
/// [`Hooks::placed`] prepare it and [`Hooks::finished`] read it.
pub trait Hooks<A: App, I: Invalidation> {
    type Sink: Painter;

    /// An event addressed to the application and not to a node
    /// ([`Event::Menu`], [`Event::Theme`], [`Event::Navigate`]). Whether
    /// it was handled.
    fn app_event(&mut self, cx: &mut Cx<'_, A, I>, ev: &Event) -> bool;
    /// A node took the event just dispatched, so it counts as handled;
    /// `by` is every node that has consumed one this pump. Where a host
    /// asks those nodes for what they chose (a drawn menu's entry).
    /// **Whether an application handler ran** (a menu's), which an
    /// unsplit application marks as everything (M92/T92.62).
    fn claimed(&mut self, cx: &mut Cx<'_, A, I>, by: &Consumed) -> bool;
    /// No node took `ev`: the application's own keys. Whether one did.
    fn unclaimed(&mut self, cx: &mut Cx<'_, A, I>, ev: &Event) -> bool;
    /// Every queued event has been dispatched. What a host delivers
    /// between input and the outbox: visibility changes, a cancel,
    /// subscriptions. Whether a handler ran.
    fn after_dispatch(&mut self, cx: &mut Cx<'_, A, I>, by: &mut Consumed) -> bool;
    /// A descriptor [`App::now`] declined: a job's, where there are
    /// jobs; counted where there are none.
    fn spawn(&mut self, cx: &mut Cx<'_, A, I>, d: crate::deferred::Descriptor);
    /// Results from outside the frame, applied before `update`.
    fn deferred_in(&mut self, cx: &mut Cx<'_, A, I>) -> Applied;
    /// `update` has run; layout has not. A sheet keyed on state.
    fn after_update(&mut self, cx: &mut Cx<'_, A, I>);
    /// The sheet the arena cascade reads. Asked after
    /// [`Hooks::after_update`], which may have replaced it.
    ///
    /// **Also asked whenever the pointer, the press or the focus moves**
    /// (M62/T62.7a), for the state re-cascade, so it should not walk the
    /// rules: a `const` sheet is one already, and a host that owns its
    /// rules keeps them in a `style::SheetBuf` (an `alloc` type, so not linked from the leaf tier).
    fn sheet(&self) -> crate::style::Stylesheet<'_>;
    /// The tree is laid out and placed, and paint is next: `window` is
    /// the logical viewport, and `sink` is about to receive the frame —
    /// a sink that keeps commands is cleared here, since a skipped frame
    /// never reaches this point and keeps what it holds.
    fn placed(&mut self, cx: &mut Cx<'_, A, I>, window: Rect, sink: &mut Self::Sink);
    /// The frame is closed: painted and observed, or skipped. Before the
    /// marks clear and the overlays settle.
    fn finished(
        &mut self,
        cx: &mut Cx<'_, A, I>,
        f: &Frame,
        metrics: &mut dyn TextMeasure,
        sink: &mut Self::Sink,
    );
    /// A timed stage ended.
    fn stage(&mut self, s: Stage);
}

/// The frame's order and the state it keeps between frames. See the
/// module docs.
///
/// `R` is how much of a frame is retained, `I` which subtrees changed,
/// `O` where a popup waits for the overlay phase ([`crate::NoOverlays`]
/// for a tree without one) and `Q` the slots events queue in between
/// frames: `[Event; 16]` for a device, which is sixteen of them inline,
/// or a `Vec<Event>` for a host that sizes its queue when it runs
/// ([`InputRing`]; M92/T92.99). The application is a parameter of each call, not of the
/// type: the driver stores no application, hook, painter or measurer,
/// so it holds no code reference and survives a hot swap as data.
pub struct Driver<R: Retention, I: Invalidation, O: OverlaySink, Q> {
    /// Input waiting for the next pump. [`Driver::post`] merges moves.
    pub queue: InputRing<Q>,
    /// What the last paint deferred to the overlay phase: what can be
    /// clicked is what was drawn.
    pub overlays: O,
    pub retain: R,
    pub invalidation: I,
    /// The overlay focus was last moved into, and where it came from.
    overlay_focus: Option<(u32, Option<u32>)>,
    /// An overlay opened or closed on the last paint and focus is owed a
    /// move next frame.
    focus_owed: bool,
    /// The node that took the last wheel, and how long until its gesture
    /// counts as ended.
    scroll_end: Option<(u32, f32)>,
    /// The node the pointer rests on, and how long until that is hover
    /// intent.
    linger: Option<(u32, f32)>,
    /// A consumed wheel or key may have scrolled content under a pointer
    /// that did not move: the next intake asks the hover again, once the
    /// layout has moved it — M95/T95.10 (R-i-frame-3).
    rehover: bool,
    /// The same, owed from outside a pump ([`Driver::owe_rehover`]): the
    /// next intake promotes it to `rehover`, so the ask waits for the
    /// layout that pump makes — M97/T97.2 (R-k-core-frame-4).
    rehover_owed: bool,
    /// **What the last pump's input consumed, and who took it** —
    /// M99/T99.7: the frame's [`Consumed`] after dispatch and
    /// `after_dispatch`, kept for the host to read
    /// (`Host::take_consumed`) beside `Frame::handled`, which says only
    /// that something did. A platform's Click on a row, which runs outside
    /// a pump, leaves its own here.
    pub last_consumed: Consumed,
    long_press: LongPress,
    /// The touch id that drives the pointer.
    primary_touch: Option<u32>,
    /// The primary touch asked for a context menu, so its lift cancels.
    touch_spent: bool,
    /// An arena still owes the cascade a pass.
    arenas_dirty: bool,
    last_damage: Damage,
    last_marks: Marks,
    last_arenas_owed: bool,
    /// Measurer answers layout repaired, ever (M92/T92.96): see
    /// [`Driver::layout_repairs`].
    layout_repairs: u32,
    /// The last frame left work for another: a capped drain, or an
    /// overlay settled after paint.
    more: bool,
    /// The interaction the styles were last cascaded under (M62/T62.7a):
    /// what [`crate::style::restyle_states`] diffs against, so a move made
    /// outside a pump is restyled by the next one.
    styled: Interaction<'static>,
    /// What the last state re-cascade did ([`Driver::last_restyled`]).
    last_restyled: Restyled,
    /// **The widget states the styles were cascaded under** (M62/T62.7b,
    /// [`crate::style::WidgetStates`]): what the cascade reads a
    /// `:checked` or an `:expanded` from, and what each pump compares with
    /// the tree. A host that takes a sheet re-lists it
    /// ([`WidgetStates::watch`](crate::style::WidgetStates::watch)) and
    /// cascades under it (`Interaction::with_widgets`). Only with `alloc`.
    #[cfg(feature = "alloc")]
    pub widgets: crate::style::WidgetStates,
    /// What the last widget-state re-cascade did
    /// ([`Driver::last_widget_restyled`]).
    #[cfg(feature = "alloc")]
    last_widget_restyled: Restyled,
    /// The row density layout runs at (M92/T92.56,
    /// [`LayoutCx::density`]): `1.0` unless the host set one. Only with
    /// `alloc`, as the context's field is.
    #[cfg(feature = "alloc")]
    density: f32,
}

impl<R: Retention, I: Invalidation + Default, O: OverlaySink + Default, Q> Default for Driver<R, I, O, Q>
where
    InputRing<Q>: Default,
{
    /// Everything marked and all of the surface damaged: the first
    /// frame is whole. For a queue with a capacity of its own, which is
    /// an inline array's; a heap queue has none until it is given one
    /// ([`Driver::with_queue`]).
    fn default() -> Self {
        Self::with_queue(InputRing::default())
    }
}

impl<R: Retention, I: Invalidation + Default, O: OverlaySink + Default, Q> Driver<R, I, O, Q> {
    /// [`Driver::default`], around `queue`: how a host whose queue is
    /// sized at run time builds its driver (M92/T92.99).
    pub fn with_queue(queue: InputRing<Q>) -> Self {
        Driver {
            queue,
            overlays: O::default(),
            retain: R::default(),
            invalidation: I::default(),
            overlay_focus: None,
            focus_owed: false,
            scroll_end: None,
            rehover: false,
            rehover_owed: false,
            last_consumed: Consumed::default(),
            linger: None,
            long_press: LongPress::default(),
            primary_touch: None,
            touch_spent: false,
            arenas_dirty: true,
            last_damage: Damage::All,
            last_marks: Marks { all: false, ranges: 0 },
            last_arenas_owed: false,
            layout_repairs: 0,
            more: false,
            styled: Interaction::NONE,
            last_restyled: Restyled::default(),
            #[cfg(feature = "alloc")]
            widgets: crate::style::WidgetStates::new(),
            #[cfg(feature = "alloc")]
            last_widget_restyled: Restyled::default(),
            #[cfg(feature = "alloc")]
            density: 1.0,
        }
    }
}

/// The input state whose changes a pump marks without a handler having
/// run (M25/T25.0).
#[derive(Clone, Copy, PartialEq)]
struct PointerFocus {
    hovered: Option<u32>,
    pressed: Option<u32>,
    focus: Option<u32>,
    focus_visible: bool,
}

impl PointerFocus {
    fn of(input: &InputState) -> Self {
        PointerFocus {
            hovered: input.hovered,
            pressed: input.pressed,
            focus: input.focus,
            focus_visible: input.focus_visible,
        }
    }

    /// Everything but the hover, for the idle skip: a hover that
    /// [`shows_hover`] says nothing shows marks nothing, and the skip's
    /// own check of the marks covers one that does (M92/T92.62).
    fn except_hover(self) -> Self {
        PointerFocus { hovered: None, ..self }
    }
}

/// Whether a change of node `n`'s `hovered` bit can change what is drawn
/// — M92/T92.62 (R-g-frame-3): its style dims or blends on hover
/// (`hover_dim`, `transition`), it is a container (its hit may have
/// landed on content off the table, a repeater's row), or it or an
/// ancestor carries [`NodeDesc::READS_HOVER`]. `None`, or an index the
/// table no longer has, shows nothing.
pub fn shows_hover(table: &[NodeDesc], styles: &[Style], n: Option<u32>) -> bool {
    let Some(n) = n.map(|n| n as usize).filter(|&n| n < table.len() && n < styles.len()) else {
        return false;
    };
    let s = &styles[n];
    if s.hover_dim > 0.0 || s.transition > 0 || table[n].flags & NodeDesc::CONTAINER != 0 {
        return true;
    }
    let mut k = n;
    loop {
        if table[k].flags & NodeDesc::READS_HOVER != 0 {
            return true;
        }
        match table[k].parent {
            p if (p as usize) < table.len() => k = p as usize,
            _ => return false,
        }
    }
}

/// Mark the subtree rooted at node `i`, if there is one and it is still
/// in the table — a hot reload can shrink the tree under an index.
pub fn mark_node<I: Invalidation>(inv: &mut I, table: &[NodeDesc], i: Option<u32>) {
    if let Some(i) = i {
        let i = i as usize;
        if i < table.len() {
            inv.mark(subtree_range(table, i));
        }
    }
}

/// The pointer events the primary touch stands for (M44/T44.4). A
/// **spent** touch — one whose long press asked for a context menu
/// (M90/T90.3) — ends in a `PointerCancel`, not a release.
///
/// **A lifted finger is over nothing** (M92/T92.51, R-g-mob-8): its
/// release or cancel is followed by `PointerLeft`, so the control it
/// tapped does not keep its hover shade until the next touch lands
/// elsewhere.
fn promote_touch(primary: &mut Option<u32>, spent: &mut bool, ev: &Event) -> [Option<Event>; 2] {
    let Event::Touch { id, x, y, phase } = *ev else { return [None, None] };
    match phase {
        TouchPhase::Begin if primary.is_none() => {
            *primary = Some(id);
            *spent = false;
            [Some(Event::PointerMove { x, y }), Some(Event::down(x, y))]
        }
        TouchPhase::Move if *primary == Some(id) => [Some(Event::PointerMove { x, y }), None],
        TouchPhase::End if *primary == Some(id) => {
            *primary = None;
            if core::mem::take(spent) {
                return [Some(Event::PointerCancel { x, y }), Some(Event::PointerLeft)];
            }
            [Some(Event::up(x, y)), Some(Event::PointerLeft)]
        }
        TouchPhase::Cancel if *primary == Some(id) => {
            *primary = None;
            *spent = false;
            [Some(Event::PointerCancel { x, y }), Some(Event::PointerLeft)]
        }
        _ => [None, None],
    }
}

/// **The one focus ring**, drawn after the tree and its overlays
/// (M57/A6). Only for keyboard focus, and not over an overlay focus is
/// not inside: a trigger keeps focus while its menu is open, and a ring
/// drawn after the overlays would cross the menu's edge.
///
/// **Clipped as the node is** — M95/T95.9 (R-i-frame-2). Drawn after the
/// tree, the ring is under none of the clips the node was painted under,
/// so a control scrolled out of a `ScrollView` had its ring drawn below
/// the scroller, over whatever lay there. It is clipped to every ancestor
/// that clips its children ([`crate::ops::clips_at`]), up to one that
/// floats them (a popup's content is out of flow, and what holds the
/// popup does not clip it), and not drawn when nothing of that is left.
pub fn paint_focus_ring<A: App>(
    tree: &A::Tree,
    input: &InputState,
    states: &[NodeState],
    overlays: &impl OverlaySink,
    palette: &Palette,
    out: &mut dyn Painter,
) {
    if let Some(r) = focus_ring_of::<A>(tree, input, states, overlays, palette) {
        r.paint(out);
    }
}

/// **The focus ring a frame draws**, as data — M99/T99.2
/// (`docs/plan-review-fixes-a78486f0.md`, R-n-agent-2): what
/// [`paint_focus_ring`] strokes, so the agent's journal can compare two
/// frames' rings without painting either. Logical pixels, as the tree's.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct FocusRing {
    /// The focused node it is drawn around.
    pub node: u32,
    /// Its outer edge; the stroke fills `width` inside it.
    pub rect: crate::display::Rect,
    /// What its clipping ancestors leave of the window, or `None` when no
    /// ancestor clips it.
    pub clip: Option<crate::display::Rect>,
    pub color: crate::display::Color,
    pub width: f32,
    pub radius: f32,
}

impl FocusRing {
    /// Stroke it, under its clip.
    pub fn paint(&self, out: &mut dyn Painter) {
        if let Some(c) = self.clip {
            out.push_clip(c);
        }
        out.stroked_rect(self.rect, self.color, self.radius, self.width);
        if self.clip.is_some() {
            out.pop_clip();
        }
    }
}

/// **The ring [`paint_focus_ring`] draws, or `None` when it draws none**
/// — M99/T99.2: focus not visible, no focus, a node with no ring
/// (`focus_ring` 0) or no area ([`crate::ops::ring_of`]), a focused node
/// outside the topmost non-passive overlay, or a clip that leaves nothing.
/// The one function the driver paints from and the agent's journal
/// compares, so the two cannot disagree about when a ring shows.
pub fn focus_ring_of<A: App>(
    tree: &A::Tree,
    input: &InputState,
    states: &[NodeState],
    overlays: &impl OverlaySink,
    palette: &Palette,
) -> Option<FocusRing> {
    if !input.focus_visible {
        return None;
    }
    let f = input.focus?;
    let s = states.get(f as usize)?;
    let (rect, radius, width) = crate::ops::ring_of(s)?;
    let table = <A::Tree as Widget>::SUB_TABLE;
    // **The topmost non-passive overlay** — M96/T96.0, R-j-frame-2
    // (`pass::top_active`): a tooltip opens on its control's keyboard
    // focus, and as the topmost entry it suppressed the very ring it was
    // shown beside.
    if let Some(top) = pass::top_active(tree, states, overlays) {
        if !subtree_range(table, top.node as usize).contains(&(f as usize)) {
            return None;
        }
    }
    let mut clip: Option<crate::display::Rect> = None;
    let mut i = f as usize;
    while i < table.len() && table[i].parent != crate::desc::NO_PARENT {
        i = table[i].parent as usize;
        let Some(p) = states.get(i) else { break };
        let n = tree.node(i);
        if n.floats_children() {
            break;
        }
        if crate::ops::clips_at(n, p) {
            let b = crate::ops::rect_of(p);
            clip = Some(match clip {
                None => b,
                Some(c) => [c[0].max(b[0]), c[1].max(b[1]), c[2].min(b[2]), c[3].min(b[3])],
            });
        }
    }
    if let Some(c) = clip {
        if !(c[2] > c[0] && c[3] > c[1]) {
            return None;
        }
    }
    Some(FocusRing { node: f, rect, clip, color: palette.focus, width, radius })
}

/// Reborrow a [`Parts`] and the driver's marks as a hook's [`Cx`].
macro_rules! cx {
    ($p:expr, $d:expr) => {
        Cx {
            app: &mut *$p.app,
            styles: &mut *$p.styles,
            states: &mut *$p.states,
            input: &mut *$p.input,
            invalidation: &mut $d.invalidation,
            palette: &mut *$p.palette,
            size: $p.size,
            scale: $p.scale,
            insets: $p.insets,
            #[cfg(feature = "alloc")]
            widgets: &mut $d.widgets,
        }
    };
}

impl<R: Retention, I: Invalidation, O: OverlaySink, Q: AsRef<[Event]> + AsMut<[Event]>> Driver<R, I, O, Q> {
    /// Queue one input for the next pump. Moves merge and releases are
    /// kept ([`InputRing::push_merged`]); what is refused is counted
    /// there.
    pub fn post(&mut self, ev: Event) {
        self.queue.push_merged(ev);
    }

    /// Mark everything changed, and owe the arenas a cascade: the
    /// answer whenever the blast radius is not known.
    pub fn invalidate_all(&mut self) {
        self.arenas_dirty = true;
        self.invalidation.mark_all();
    }

    /// An arena may be new: the next painted frame cascades those inside
    /// its marks.
    pub fn owe_arenas(&mut self) {
        self.arenas_dirty = true;
    }

    /// **Positions moved under the pointer outside a pump** — M97/T97.2,
    /// R-k-core-frame-4: a resize, a scale, insets or a density change,
    /// or a reveal an edit made with no dispatch (`Host::compose`). The
    /// next pump lays the tree out where it now is, and the one after
    /// asks the hover again at a pointer that never moved, as a consumed
    /// wheel does: hover stayed on whatever was under the pointer before.
    pub fn owe_rehover(&mut self) {
        self.rehover_owed = true;
    }

    /// Nothing retained describes the next frame (a resize, a scale
    /// change, a surface someone else drew on): retention is reset, the
    /// damage is everything and everything is marked.
    pub fn reset(&mut self) {
        self.retain.reset();
        self.last_damage = Damage::All;
        self.invalidation.mark_all();
    }

    /// The touch that drives the pointer, while one is down: the id a
    /// `Cancel` must carry to end it (M102/T102.19).
    pub fn primary_touch(&self) -> Option<u32> {
        self.primary_touch
    }

    /// Forget the touch that drives the pointer and its long press. A
    /// host that swallowed the touch's lift calls this, or every later
    /// finger is a second one.
    pub fn forget_touch(&mut self) {
        self.primary_touch = None;
        self.touch_spent = false;
        self.long_press = LongPress::default();
    }

    /// The pointer has rested, now: a pending hover intent is due at the
    /// next tick. `false` when none was pending.
    pub fn rest_now(&mut self) -> bool {
        let Some((n, _)) = self.linger else { return false };
        self.linger = Some((n, 0.0));
        true
    }

    /// What the last frame damaged.
    pub fn damage(&self) -> Damage {
        self.last_damage
    }

    /// What the last frame had marked when it cleared (M29/T29.3).
    pub fn last_marks(&self) -> Marks {
        self.last_marks
    }

    /// Whether the last frame owed the arenas a cascade (M29/T29.4).
    pub fn last_arenas_owed(&self) -> bool {
        self.last_arenas_owed
    }

    /// **Lay interactive rows out `density` times their desktop size** —
    /// M92/T92.56 (R-g-widgets-7): [`crate::cx::TOUCH_DENSITY`] on a touch
    /// screen. Whether it changed; a host that changes it marks everything,
    /// since every row-metric widget lays out again. A non-finite or
    /// non-positive value is `1.0`. Below `alloc` it is ignored and
    /// [`Driver::density`] stays `1.0`: no leaf tree has such a widget.
    pub fn set_density(&mut self, density: f32) -> bool {
        let d = if density.is_finite() && density > 0.0 { density } else { 1.0 };
        #[cfg(feature = "alloc")]
        {
            let changed = self.density != d;
            self.density = d;
            changed
        }
        #[cfg(not(feature = "alloc"))]
        {
            let _ = d;
            false
        }
    }

    /// The row density layout runs at.
    pub fn density(&self) -> f32 {
        #[cfg(feature = "alloc")]
        {
            self.density
        }
        #[cfg(not(feature = "alloc"))]
        {
            1.0
        }
    }

    /// How many measurer answers layout has repaired, ever — M92/T92.96
    /// (R-g-robust-10): a width, height or line height that was NaN,
    /// infinite or negative, answered as 0 by [`crate::cx::Finite`].
    /// Non-zero means a text measurer is broken; the frame still lays
    /// out, and this is the signal that it did so on repaired numbers.
    pub fn layout_repairs(&self) -> u32 {
        self.layout_repairs
    }

    /// Whether the host should ask for another frame now: a hook's
    /// drain hit its cap, an overlay settled after paint, or focus is
    /// owed a move into or out of one.
    pub fn more(&self) -> bool {
        self.more || self.focus_owed
    }

    /// **How long until the driver's soonest clock is due**, in
    /// milliseconds from the last tick: the application's timers, a
    /// wheel gesture waiting to end, hover intent, a held touch. `extra`
    /// is the host's own (the application's wake, a delivery it owes);
    /// `None` when nothing is pending anywhere.
    pub fn deadline_ms<A: App>(&self, app: &mut A, extra: Option<f32>) -> Option<f32> {
        let mut soonest = extra;
        let mut fold = |d: Option<f32>| {
            if let Some(d) = d {
                soonest = Some(soonest.map_or(d, |s| s.min(d)));
            }
        };
        fold(app.timers().and_then(|t| t.earliest()));
        fold(self.scroll_end.map(|(_, l)| l.max(0.0)));
        fold(self.linger.map(|(_, l)| l.max(0.0)));
        fold(self.long_press.remaining_ms());
        soonest
    }

    /// **Step 1.** Advance by `dt_ms`: the application's timers fire
    /// into its outbox ([`crate::deferred::fire`]), the wheel-end,
    /// hover-intent and long-press clocks run, and [`App::tick`] is
    /// asked. Answers the timers' account and whether anything moved.
    ///
    /// A tick that advanced and changed something marks the tree
    /// (M34/T34.0): `App::tick` may write any widget and reports a
    /// `bool`. A zero `dt` is a pure query and marks nothing.
    pub fn tick<A: App>(&mut self, p: &mut Parts<'_, A>, dt_ms: f32) -> (crate::deferred::Advanced, bool) {
        let done = crate::deferred::fire(p.app, dt_ms);
        let mut ended = false;
        if let Some((n, left)) = self.scroll_end {
            ended |= self.clock(p, n, left - dt_ms, Event::ScrollEnd, false);
        }
        if let Some((n, left)) = self.linger {
            ended |= self.clock(p, n, left - dt_ms, Event::Linger, true);
        }
        // The primary touch has been held still (M90/T90.3): a context
        // request at the touch point, and the touch is spent whether or
        // not anything took it. Only the primary is spent (M91/T91.14).
        if let Some(_at) = self.long_press.tick(dt_ms) {
            if self.primary_touch.is_some() && self.long_press.touch() == self.primary_touch {
                self.touch_spent = true;
            }
            // The pass is `std`'s until it is un-gated
            // (`docs/seams-decision.md` §1).
            #[cfg(feature = "std")]
            {
                let mut consumed = Consumed::default();
                if pass::request_context_at(p.app, p.states, p.input, &self.overlays, _at, &mut consumed) {
                    self.mark_consumed::<A>(&consumed, 0);
                    ended = true;
                }
            }
        }
        let ticked = p.app.tick(dt_ms);
        if ticked && dt_ms > 0.0 {
            self.invalidate_all();
        }
        (done, ticked || done.fired() > 0 || ended)
    }

    /// One of the two node clocks: store what is left, or deliver `ev`
    /// to node `n` and mark where it was consumed.
    fn clock<A: App>(&mut self, p: &mut Parts<'_, A>, n: u32, left: f32, ev: Event, linger: bool) -> bool {
        let slot = if linger { &mut self.linger } else { &mut self.scroll_end };
        if left > 0.0 {
            *slot = Some((n, left));
            return false;
        }
        *slot = None;
        let mut consumed = Consumed::default();
        // Bounded by an open modal (M98/T98.1): a rest on a dialog's words
        // is not a page ancestor's.
        let trap = pass::modal_span(&*p.app, p.states, &self.overlays);
        if pass::deliver(p.app, n, ev, p.input.mods, trap, &mut consumed) {
            self.mark_consumed::<A>(&consumed, 0);
            return true;
        }
        false
    }

    /// Mark the subtree of every node `consumed` holds from `from` on.
    fn mark_consumed<A: App>(&mut self, consumed: &Consumed, from: usize) {
        let table = <A::Tree as Widget>::SUB_TABLE;
        for &k in &consumed.nodes()[from..] {
            self.invalidation.mark(subtree_range(table, k as usize));
        }
    }

    /// Focus into an overlay that opened, and back when it closes
    /// (M57/A12). The overlays are what the last paint deferred, so this
    /// runs at the head of a pump. Restored only if it was moved.
    ///
    /// `pass::settle_overlays` makes the same moves while it has a free
    /// return slot; past its four, this is the only one that does
    /// (M96/T96.0, R-j-close-2).
    fn settle_overlay_focus<A: App>(&mut self, p: &mut Parts<'_, A>) {
        self.focus_owed = false;
        let table = <A::Tree as Widget>::SUB_TABLE;
        // The topmost non-passive overlay (M96/T96.0, `pass::top_active`):
        // a passive one is never focused (M95/T95.2), and one shown over a
        // menu that closed must not keep focus from coming back.
        let top = pass::top_active(p.app.tree(), p.states, &self.overlays).map(|at| at.node);
        let before = p.input.focus;
        match (top, self.overlay_focus) {
            (Some(t), held) if held.map(|(o, _)| o) != Some(t) => {
                let span = subtree_range(table, t as usize);
                if p.input.focus.is_some_and(|f| span.contains(&(f as usize))) {
                    return;
                }
                if let Some(f) = pass::next_focusable_in(table, p.states, p.styles, None, &pass::FocusScope::subtree(table, t as usize)) {
                    let from = held.map_or(p.input.focus, |(_, from)| from);
                    self.overlay_focus = Some((t, from));
                    p.input.focus = Some(f);
                }
            }
            (None, Some((o, from))) => {
                self.overlay_focus = None;
                // Back only if focus is gone or still inside what
                // closed, not if the press that closed it focused
                // something else.
                let span = subtree_range(table, o as usize);
                if p.input.focus.is_none_or(|f| span.contains(&(f as usize))) {
                    p.input.focus = from.filter(|&f| (f as usize) < table.len());
                }
            }
            _ => return,
        }
        self.focus_moved(p, before);
    }

    /// **The one funnel for a focus move the driver makes** — M94/T94.1
    /// (`docs/plan-review-fixes-282f4ac4.md`, R-h-frame-1, R-h-frame-2,
    /// R-h-gates-4). Dispatch tells and marks its own moves
    /// (`pass::dispatch_overlaid_into` fills the frame's `Consumed`);
    /// every move the driver makes outside dispatch — the overlay settles
    /// at the head of a pump and after paint, and
    /// [`Driver::settle_overlay_focus`] — comes here, which:
    ///
    /// - publishes the focus bit ([`pass::publish_focus`]);
    /// - **tells** the node focus left and the node it reached
    ///   ([`pass::tell_focus`]). The two `settle_overlays` calls told
    ///   nobody, so a non-passive `Popup` opened from code took focus
    ///   from a composing `TextInput` and its preedit stayed provisional
    ///   (R-h-frame-1);
    /// - **marks** the old and the new holder's subtrees, as
    ///   `mark_pointer_focus` marks a move dispatch made.
    ///
    /// **The `Consumed` the telling fills is not marked.** R-h-frame-2
    /// said `settle_overlay_focus` discarding it could leave a consumer
    /// stale, and T94.1 could not show it. `Event::Focus` bubbles, so its
    /// consumer is the old or new holder or one of its ancestors: the
    /// holder is under its own mark, and an ancestor is on the path the
    /// layout walk takes to reach that mark. A `Tooltip` losing focus and
    /// a `PickList` opening on focus (both consumed at the composite,
    /// above the focused part) drew the same under `Boundaries` as under
    /// `Everything` with no consumer mark. It closed `not-reproduced`
    /// (`docs/plan-review-fixes-282f4ac4.md` §6).
    ///
    /// Answers whether focus moved. The marks land on this frame when
    /// called before layout, and on the next when called after step 15's
    /// clear, which asks for that frame.
    fn focus_moved<A: App>(&mut self, p: &mut Parts<'_, A>, before: Option<u32>) -> bool {
        if p.input.focus == before {
            return false;
        }
        pass::publish_focus(p.states, p.input);
        let mut consumed = Consumed::default();
        let trap = pass::modal_span(&*p.app, p.states, &self.overlays);
        pass::tell_focus(p.app, p.input, before, trap, &mut consumed);
        let table = <A::Tree as Widget>::SUB_TABLE;
        mark_node(&mut self.invalidation, table, before);
        mark_node(&mut self.invalidation, table, p.input.focus);
        true
    }

    /// Dispatch one event now, outside the queue: an overlay takes
    /// pointer hits first, Escape closes the topmost, and a press
    /// outside every open one dismisses them. Whether a node took it.
    #[must_use = "what consumed the event is in `consumed`; a caller that drops the answer never marks it (M97/T97.9)"]
    pub fn dispatch_now<A: App>(&mut self, p: &mut Parts<'_, A>, ev: &Event, consumed: &mut Consumed) -> bool {
        pass::dispatch_overlaid_into(p.app, p.styles, p.states, p.input, &self.overlays, ev, consumed)
    }

    /// **Steps 2 and 3**: settle overlay focus, then every queued event,
    /// in the order it arrived. Marks nothing.
    fn intake<A: App, H: Hooks<A, I>>(
        &mut self,
        p: &mut Parts<'_, A>,
        h: &mut H,
        handled: &mut bool,
        consumed: &mut Consumed,
    ) {
        // Focus back from an overlay that closed without input
        // (M44/T44.9), then into one the last paint opened (M57/A12).
        // Through the funnel (M94/T94.1): the settle's own move is told
        // and marked as `settle_overlay_focus`'s is.
        let was = p.input.focus;
        pass::settle_overlays(&*p.app, p.styles, p.states, p.input, &self.overlays);
        self.focus_moved(p, was);
        self.settle_overlay_focus(p);
        // **Hover follows content that moved under a still pointer** —
        // M95/T95.10 (R-i-frame-3). Hover was re-tracked only on a move,
        // a press and a leave, so a wheel that scrolled a list under a
        // pointer left the hover on the row that scrolled away. A frame
        // that consumed a wheel or a key owes the next one the move a
        // still pointer would have made, at the pointer, through the
        // ordinary path (the hovered bits, the node left told, a
        // virtualizer's row): before the queue, on the layout that moved
        // the content. Not under a capture, whose hover is the gesture's;
        // and **only when what is under the pointer changed** — node or
        // row — since a move re-asks `Event::Hover`, and a menu bar
        // switches its open menu to the title under a hovering pointer:
        // a key that moved the bar on would be undone by a pointer that
        // never moved (`menu_bar.rs`).
        if core::mem::take(&mut self.rehover) && p.input.capture.is_none() {
            if let Some(at) = p.input.pointer {
                let hit = pass::hit_test_overlaid(p.app.tree(), p.states, &self.overlays, at.x, at.y);
                // **What it consumed is marked** — M96/T96.1, R-j-frame-1.
                // This discarded the answer, so `handled` stayed false and
                // `mark_handled` never ran: a repeater that took the
                // `Hover` and moved its hot row is one node before and
                // after (only the row differs), so nothing marked it, and
                // under `Boundaries` the row that scrolled away kept its
                // `:hovered` look. Marked here, not folded into `handled`:
                // `Frame::handled` answers whether *input* landed, and a
                // still pointer is not input. `consumed` holds only this
                // move's consumers so far: the settles above push nothing.
                let moved = hit.map(|h| (h.node, h.inner)) != p.input.hovered.map(|n| (n, p.input.hover_inner));
                if moved && self.dispatch_now(p, &Event::PointerMove { x: at.x, y: at.y }, consumed) {
                    self.mark_handled::<A>(consumed);
                }
            }
        }
        // Owed from outside the pump: asked on the next one, after this
        // pump's layout has put the content where it moved to.
        // take: a flag, read and cleared; it holds no buffer.
        self.rehover |= core::mem::take(&mut self.rehover_owed);
        while let Some(ev) = self.queue.pop() {
            // A native menu activation is the application's (M90/T90.4),
            // and so are the desktop's theme (M92/T92.94) and a request to
            // go back or forward (M104/T104.20, issue #23).
            if let Event::Menu { .. } | Event::Theme { .. } | Event::Navigate { .. } = ev {
                if h.app_event(&mut cx!(p, self), &ev) {
                    *handled = true;
                    consumed.note_ran();
                }
                continue;
            }
            let mark = consumed.mark();
            let took = self.dispatch_now(p, &ev, consumed);
            // A key nothing took is the application's (M60/T60.1), and a
            // node that took one may have chosen a menu entry. Either is
            // an application handler (`Consumed::ran`, M92/T92.62).
            let ran = if took {
                h.claimed(&mut cx!(p, self), consumed)
            } else {
                h.unclaimed(&mut cx!(p, self), &ev)
            };
            if ran {
                consumed.note_ran();
            }
            *handled |= took || ran;
            // The primary touch drives the pointer (M44/T44.4). The raw
            // `Touch` went first, so a recogniser still sees every
            // finger; the long press sees every touch (M90/T90.3).
            if let Event::Touch { .. } = ev {
                self.long_press.feed(&ev);
                for synth in promote_touch(&mut self.primary_touch, &mut self.touch_spent, &ev).into_iter().flatten() {
                    if self.dispatch_now(p, &synth, consumed) {
                        if h.claimed(&mut cx!(p, self), consumed) {
                            consumed.note_ran();
                        }
                        *handled = true;
                    }
                }
            }
            // A move restarts the wait for hover intent on whatever the
            // pointer is over now.
            if let Event::PointerMove { .. } | Event::PointerLeft = ev {
                self.linger = p.input.hovered.map(|n| (n, crate::event::LINGER_MS));
            }
            // Input someone took may move content under the pointer: a
            // wheel scrolls (M95/T95.10), and input to the focus -- a key,
            // a character, an action -- may reveal it (M97/T97.2,
            // R-k-core-frame-4: a character or an action that revealed
            // left hover where it was). `Event::moves_content`, exhaustive.
            if took && ev.moves_content() {
                self.rehover = true;
            }
            // A wheel someone took: its gesture ends when no other comes
            // for `SCROLL_END_MS` (M57/B40). **Who took it**, not what it
            // appended (M95/T95.10, R-i-frame-5): the set de-duplicates,
            // so a repeater that took a move's `Hover` earlier in the pump
            // appended nothing for the wheel and no clock started.
            if let Event::Scroll { .. } = ev {
                if let Some(n) = consumed.taker_since(mark) {
                    self.scroll_end = Some((n, crate::event::SCROLL_END_MS));
                }
            }
        }
    }

    /// Mark what a handled event may have changed.
    ///
    /// **A handler that ran invalidates everything** (T16.7), for an
    /// unsplit application: a handler is `fn(&mut App, &EventCtx)`, so
    /// it may touch any field, and narrowing the mark to the node that
    /// was clicked would narrow it to where the *event* landed rather
    /// than where the *change* did — different nodes as soon as a
    /// button edits a label elsewhere. Narrowed for a split application
    /// (M29/T29.6): its handlers cannot reach the tree, so what changed
    /// is the nodes that consumed the event, plus what the bindings
    /// mark.
    ///
    /// **Only a handler that ran, for an unsplit application** —
    /// M92/T92.62 (R-g-frame-4). An event can be handled with no
    /// application code running at all: a widget consumed it (a scroller
    /// took a wheel, a field a character), and its `on_event` has only
    /// `&mut self`; or dispatch took it for itself (a modifier change, a
    /// focus move). Those change the consuming nodes, which are marked;
    /// [`Consumed::ran`] is what says application code ran, and only
    /// then is an unsplit application's whole tree marked.
    pub fn mark_handled<A: App>(&mut self, consumed: &Consumed) {
        if consumed.overflowed() || (consumed.ran() && !A::STATE_IS_SPLIT) {
            self.invalidation.mark_all();
        } else {
            self.mark_consumed::<A>(consumed, 0);
        }
        // Owed either way, and paid only inside the marks (M53/T53.2);
        // not for an event nothing consumed and no handler answered.
        if consumed.ran() || consumed.overflowed() || !consumed.nodes().is_empty() {
            self.arenas_dirty = true;
        }
    }

    /// Mark the nodes whose pointer or focus bits moved since `before`,
    /// old node and new, and answer the state now.
    ///
    /// **State no handler reports** (M25/T25.0). Dispatch writes
    /// `hovered`, `pressed`, `focused` and `focus_visible` whether or
    /// not anything handled the event, and the paint that depends on
    /// them — the hover and press shade, the focus ring — is resolved
    /// in `layout`. With only the handled mark, a hover or a press
    /// under `Boundaries` skipped the node and painted last frame's
    /// shade, and `Everything` hid it. Marked precisely, because unlike
    /// a handler the blast radius is known: a pointer-state bit changes
    /// what exactly one node paints.
    ///
    /// **A hover is marked only where something shows it** — M92/T92.62
    /// (R-g-frame-3). Most nodes paint nothing different when the pointer
    /// is over them (a plain `Label` has `hover_dim` 0), and marking them
    /// cost the frame a whole place and paint for no pixel. So the old and
    /// the new hovered node are marked when [`shows_hover`] says one of
    /// them can show it, and otherwise the bit moves in the state array
    /// (where dispatch wrote it, and where the agent reads it) and the
    /// frame is idle.
    fn mark_pointer_focus<A: App>(&mut self, input: &InputState, styles: &[Style], before: PointerFocus) -> PointerFocus {
        let after = PointerFocus::of(input);
        if after != before {
            let table = <A::Tree as Widget>::SUB_TABLE;
            let inv = &mut self.invalidation;
            if after.hovered != before.hovered {
                for n in [before.hovered, after.hovered] {
                    if shows_hover(table, styles, n) {
                        mark_node(inv, table, n);
                    }
                }
            }
            if after.pressed != before.pressed {
                mark_node(inv, table, before.pressed);
                mark_node(inv, table, after.pressed);
            }
            if after.focus != before.focus || after.focus_visible != before.focus_visible {
                // **The node focus left** (M94/T94.1, R-h-gates-4): paint
                // reads the focus bit live on every frame that is not
                // skipped, so this mark is for what *layout* reads from
                // it in a node that declines the blur event — a
                // `NumberInput` commits on blur there. Pinned by
                // `focus_funnel.rs`; nothing failed without it before.
                mark_node(inv, table, before.focus);
                mark_node(inv, table, after.focus);
            }
        }
        after
    }

    /// **Re-cascade what the interaction's change can restyle, and mark
    /// it** — M62/T62.7a: [`crate::style::restyle_states`] between the
    /// interaction the styles were cascaded under and the one in force,
    /// against the host's sheet. A sheet with no `:state` part
    /// ([`Stylesheet::states`](crate::style::Stylesheet::states)) does
    /// nothing, and neither does an unchanged interaction.
    fn restyle_states<A: App, H: Hooks<A, I>>(&mut self, p: &mut Parts<'_, A>, h: &H) {
        let now = Interaction::of(p.input);
        self.last_restyled = Restyled::default();
        if now == self.styled {
            return;
        }
        let sheet = h.sheet();
        if sheet.states().intersects(crate::style::StateSet::INPUT) {
            let inv = &mut self.invalidation;
            // Under the widget states the styles hold (M62/T62.7b), on
            // both sides: an input change restyles nothing a widget did.
            #[cfg(feature = "alloc")]
            let (was, now) = (self.styled.with_widgets(self.widgets.as_slice()), now.with_widgets(self.widgets.as_slice()));
            #[cfg(not(feature = "alloc"))]
            let was = self.styled;
            self.last_restyled =
                crate::style::restyle_states::<A::Tree>(sheet, p.palette, p.styles, &was, &now, &mut |r| inv.mark(r));
        }
        self.styled = now.input();
    }

    /// **Re-cascade what a widget's own state change can restyle, and mark
    /// it** — M62/T62.7b: [`crate::style::restyle_widget_states`] over the
    /// snapshot ([`Driver::widgets`]) against the host's sheet. A sheet
    /// that names no widget state and no dynamic class (M64/T64.8), which
    /// leaves the snapshot empty, or a snapshot that agrees with the tree,
    /// does nothing. Whether anything was re-cascaded.
    #[cfg(feature = "alloc")]
    fn restyle_widgets<A: App, H: Hooks<A, I>>(&mut self, p: &mut Parts<'_, A>, h: &H) -> bool {
        self.last_widget_restyled = Restyled::default();
        if self.widgets.as_slice().is_empty() {
            return false;
        }
        let sheet = h.sheet();
        let inv = &mut self.invalidation;
        self.last_widget_restyled = crate::style::restyle_widget_states(
            p.app.tree(),
            sheet,
            p.palette,
            &self.styled,
            &mut self.widgets,
            p.styles,
            &mut |r| inv.mark(r),
        );
        self.last_widget_restyled.roots > 0
    }

    /// **What the last widget-state re-cascade did** — M62/T62.7b: how
    /// many subtrees, and how many nodes, a widget's own state change
    /// re-cascaded on the last pump ([`crate::style::restyle_widget_states`]),
    /// summed over its two points (before layout, and after the frame).
    #[cfg(feature = "alloc")]
    pub fn last_widget_restyled(&self) -> Restyled {
        self.last_widget_restyled
    }

    /// **What the last state re-cascade did** — M62/T62.7a: how many
    /// subtrees, and how many nodes, the pointer's, the press's or the
    /// focus's last move re-cascaded ([`crate::style::restyle_states`]).
    /// Zero when nothing moved, or the sheet names no state.
    pub fn last_restyled(&self) -> Restyled {
        self.last_restyled
    }

    /// **The styles were cascaded whole, under `live`** — what a host
    /// says after a full cascade outside the frame (a sheet set, a
    /// palette changed), so the next pump diffs against the interaction
    /// that cascade read. Saying nothing is safe — the next pump then
    /// re-cascades what the difference reaches, once more — but costs it.
    pub fn styled_under(&mut self, live: Interaction<'_>) {
        self.styled = live.input();
    }

    /// **Input outside a pump**, with the marks a pump would make for
    /// it (M91/T91.9): what a host runs before it applies a composition
    /// step or a paste, so input queued earlier lands first. Whether
    /// anything was handled; an empty queue does nothing.
    pub fn intake_now<A: App, H: Hooks<A, I>>(&mut self, mut p: Parts<'_, A>, h: &mut H) -> bool {
        if self.queue.is_empty() {
            return false;
        }
        let before = PointerFocus::of(p.input);
        let (mut handled, mut consumed) = (false, Consumed::default());
        self.intake(&mut p, h, &mut handled, &mut consumed);
        if handled {
            self.mark_handled::<A>(&consumed);
        }
        self.mark_pointer_focus::<A>(p.input, p.styles, before);
        self.restyle_states(&mut p, h);
        handled
    }

    /// **Steps 2 to 15: one frame.** Drain input, run the drains and the
    /// bindings, and — unless nothing changed under a strategy that can
    /// skip — lay out, place and paint into `sink`.
    pub fn pump<A: App, H: Hooks<A, I>>(
        &mut self,
        mut p: Parts<'_, A>,
        h: &mut H,
        metrics: &mut dyn TextMeasure,
        sink: &mut H::Sink,
    ) -> Frame {
        let p = &mut p;
        let mut handled = false;
        let mut consumed = Consumed::default();
        let before = PointerFocus::of(p.input);
        self.intake(p, h, &mut handled, &mut consumed);

        // 4. What the host delivers between input and the outbox. A
        // handler it ran is the application's.
        if h.after_dispatch(&mut cx!(p, self), &mut consumed) {
            handled = true;
            consumed.note_ran();
        }
        self.last_consumed = consumed;

        // 5. The outbox, drained after dispatch (M28/T28.4): a
        // descriptor a handler pushed this frame is answered or spawned
        // on this frame. `App::now` first (M92/T92.31).
        let now_changed = {
            let (styles, states, input, inv) = (&mut *p.styles, &mut *p.states, &mut *p.input, &mut self.invalidation);
            let (palette, size, scale, insets) = (&mut *p.palette, p.size, p.scale, p.insets);
            #[cfg(feature = "alloc")]
            let widgets = &mut self.widgets;
            crate::deferred::drain(p.app, |app, d| {
                h.spawn(
                    &mut Cx {
                        app,
                        styles,
                        states,
                        input,
                        invalidation: inv,
                        palette,
                        size,
                        scale,
                        insets,
                        #[cfg(feature = "alloc")]
                        widgets,
                    },
                    d,
                )
            })
            .changed
        };

        // 6. A handler that ran, and state no handler reports.
        if handled {
            self.mark_handled::<A>(&consumed);
        }
        let after = self.mark_pointer_focus::<A>(p.input, p.styles, before);
        self.restyle_states(p, h);

        // 7. Deferred results, before `update`, so a message and the
        // bindings that present it settle in one frame (M28/T28.2).
        let applied = h.deferred_in(&mut cx!(p, self));
        let applied_changed = applied.changed | now_changed;
        if applied_changed {
            // A split application's `apply` received only the state, so
            // the bindings say where it landed (M29/T29.6).
            if !A::STATE_IS_SPLIT {
                self.invalidation.mark_all();
            }
            self.arenas_dirty = true;
        }
        self.more = applied.more || self.rehover;

        // 8. What the bindings wrote, and where (M29/T29.3).
        let inv = &mut self.invalidation;
        match p.app.update_marked(&mut |r| inv.mark(r)) {
            Wrote::Nothing => {}
            Wrote::Marked => self.arenas_dirty = true,
            Wrote::Everything => self.invalidate_all(),
        }

        // 9. A sheet keyed on state (M60/T60.2).
        h.after_update(&mut cx!(p, self));
        // 9b. What a widget's own state change restyles (M62/T62.7b), under
        // the sheet `after_update` left.
        #[cfg(feature = "alloc")]
        self.restyle_widgets(p, h);
        h.stage(Stage::Input);

        // 10. An idle pump does nothing (M53/T53.3): nothing marked,
        // handled, applied or owed, so this frame would lay out nothing
        // and paint what the sink already holds. Only under a strategy
        // that can skip.
        if I::CAN_SKIP
            && !(consumed.ran() || consumed.overflowed() || !consumed.nodes().is_empty())
            && after.except_hover() == before.except_hover()
            && !applied_changed
            && !self.arenas_dirty
            && self.invalidation.marks() == Marks::default()
        {
            self.last_damage = self.retain.still();
            self.last_marks = Marks::default();
            self.last_arenas_owed = false;
            h.stage(Stage::Skipped);
            let f = Frame { handled, skipped: true, damage: self.last_damage, animating: false, more: self.more() };
            // Judged like a painted frame: what the sink holds is what
            // is on screen.
            h.finished(&mut cx!(p, self), &f, metrics, sink);
            return f;
        }

        // 11. The arenas, if any are owed, before layout; only the
        // marked nodes are asked (M53/T53.2). **An empty sheet is still
        // cascaded under a palette other than LIGHT** (M94/T94.5,
        // R-h-style-2): a new arena's style row is seeded under LIGHT
        // (`Arena::ensure_style`), and this cascade is the only thing that
        // puts the host's palette into its roles, so a `List` filled after
        // `set_palette(DARK)` in an application with no stylesheet painted
        // LIGHT's text on a dark page. Under LIGHT with no rule the cascade
        // would write the seed it starts from, so it is skipped there.
        self.last_arenas_owed = self.arenas_dirty;
        let mut styled = false;
        if self.arenas_dirty {
            self.arenas_dirty = false;
            let sheet = h.sheet();
            if !sheet.is_empty() || *p.palette != crate::style::Palette::LIGHT {
                styled = crate::style::cascade_arenas_marked(p.app.tree_mut(), sheet, p.palette, self.invalidation.view())
                    > 0;
            }
        }
        h.stage(Stage::Cascade { styled });

        let (origin, limits) = area(p.size, p.scale, p.insets);
        {
            let cx = LayoutCx::with_changed(metrics, self.invalidation.view())
                .with_palette(p.palette)
                // The measurer's answer depends on the scale, so the
                // memo's key carries it (M26/T26.17 #12).
                .with_scale(p.scale)
                // Rows a finger can hit, where the host asked (M92/T92.56).
                .with_density(self.density())
                // The window, so a popup stays on it (M57/A18): the part
                // of it no inset covers (M92/T92.53).
                .with_viewport(origin, Size { w: limits.max_w, h: limits.max_h });
            // The tree beside the state its row binds read (M92/T92.90).
            let (tree, state) = p.app.layout_parts();
            let mut cx = cx.with_state(state);
            tree.layout(&mut cx, limits, p.styles, p.states, 0);
            h.stage(Stage::Layout);
            // `place` takes no `Changed`: the same whole-tree walk
            // however clean the frame is.
            // At the top-left inset (M92/T92.53), so every position a
            // pointer, a caret, the agent or a screen reader reads is
            // already the surface's.
            tree.place(origin, p.styles, p.states, 0);
            self.layout_repairs = self.layout_repairs.saturating_add(cx.text.repairs());
        }
        h.stage(Stage::Place);
        let window = [origin.x, origin.y, origin.x + limits.max_w, origin.y + limits.max_h];
        h.placed(&mut cx!(p, self), window, sink);
        pass::debug_assert_finite(p.states);

        // 12. Logical geometry in, physical commands out, with retention
        // observing the stream **after** `Scaled` has multiplied it:
        // `paint → Scaled(Recording(sink))` (M40/T40.1).
        self.paint::<A>(p, sink, true);

        // 13. An overlay opened or closed in this paint: focus owes it a
        // move, which the next pump makes (M57/A12).
        {
            // The topmost non-passive overlay, as the settle asks it
            // (M96/T96.0, `pass::top_active`).
            let top = pass::top_active(p.app.tree(), p.states, &self.overlays).map(|at| at.node);
            let held = self.overlay_focus.map(|(o, _)| o);
            let table = <A::Tree as Widget>::SUB_TABLE;
            let opened = top.is_some_and(|t| {
                let span = subtree_range(table, t as usize);
                held != Some(t)
                    && pass::next_focusable_in(table, p.states, p.styles, None, &pass::FocusScope::subtree(table, t as usize)).is_some()
                    && !p.input.focus.is_some_and(|f| span.contains(&(f as usize)))
            });
            self.focus_owed = opened || (top.is_none() && held.is_some());
        }
        h.stage(Stage::Paint);
        self.last_damage = self.retain.finish();

        // 14. The frame is closed.
        let mut f = Frame { handled, skipped: false, damage: self.last_damage, animating: false, more: false };
        h.finished(&mut cx!(p, self), &f, metrics, sink);

        // 15. The marks describe what changed since the last frame, so
        // they are spent once layout has read them.
        self.last_marks = self.invalidation.marks();
        self.invalidation.clear();
        // An overlay opened or closed this frame (M44/T44.9): settled
        // after the clear, so the focus it records is right the moment
        // this returns, and the nodes it moved between are marked for
        // the next frame, which it asks for.
        // Through the funnel (M94/T94.1, R-h-frame-1): a non-passive
        // overlay takes focus here, and the node it took it from is told.
        if pass::overlays_unsettled(p.input, &self.overlays) {
            let was = p.input.focus;
            pass::settle_overlays(&*p.app, p.styles, p.states, p.input, &self.overlays);
            self.focus_moved(p, was);
            self.more = true;
        }
        // A widget that changed its own state in layout (M62/T62.7b): a
        // chooser closes on a choice there, which no mark records.
        // Re-cascaded and marked after the clear, like the settle above, so
        // the next frame lays it out, and asked for.
        #[cfg(feature = "alloc")]
        {
            let before = self.last_widget_restyled;
            if self.restyle_widgets(p, h) {
                self.more = true;
            }
            let after = self.last_widget_restyled;
            self.last_widget_restyled =
                Restyled { roots: before.roots + after.roots, nodes: before.nodes + after.nodes };
        }
        h.stage(Stage::Finish);
        f.more = self.more();
        f
    }

    /// Step 12's walk: the tree, every overlay round and the focus ring,
    /// scaled to physical pixels; observed by retention when `observed`.
    fn paint<A: App>(&mut self, p: &mut Parts<'_, A>, sink: &mut dyn Painter, observed: bool) {
        if observed {
            let mut rec = crate::Recording::new(sink, &mut self.retain);
            let mut out = crate::Scaled::new(&mut rec, p.scale);
            pass::paint_overlaid(p.app.tree(), p.states, &mut out, &mut self.overlays);
            paint_focus_ring::<A>(p.app.tree(), p.input, p.states, &self.overlays, p.palette, &mut out);
        } else {
            let mut out = crate::Scaled::new(sink, p.scale);
            pass::paint_overlaid(p.app.tree(), p.states, &mut out, &mut self.overlays);
            paint_focus_ring::<A>(p.app.tree(), p.input, p.states, &self.overlays, p.palette, &mut out);
        }
    }

    /// **Paint the frame already laid out into another sink**,
    /// unobserved by retention: the same walk as a pump's paint — the
    /// tree, the overlays, the focus ring, under [`crate::Scaled`] — and
    /// nothing else. No pass before paint runs, the damage and the
    /// retained frame are as the last pump left them, and the overlays
    /// are re-deferred to the same list.
    ///
    /// For a host that draws one frame more than once: a device pushing
    /// a frame to its panel band by band, where each band is a second
    /// paint walk and retention must not see the frame twice.
    pub fn replay<A: App>(&mut self, mut p: Parts<'_, A>, sink: &mut dyn Painter) {
        self.paint::<A>(&mut p, sink, false);
    }

    /// **All sixteen steps: what a host loop calls.** Tick by `dt_ms`,
    /// pump, then ask [`App::tick`]`(0)` whether anything is still
    /// moving ([`Frame::animating`]).
    pub fn frame<A: App, H: Hooks<A, I>>(
        &mut self,
        mut p: Parts<'_, A>,
        h: &mut H,
        dt_ms: f32,
        metrics: &mut dyn TextMeasure,
        sink: &mut H::Sink,
    ) -> Frame {
        self.tick(&mut p, dt_ms);
        let parts = Parts {
            app: &mut *p.app,
            styles: &mut *p.styles,
            states: &mut *p.states,
            input: &mut *p.input,
            palette: &mut *p.palette,
            size: p.size,
            scale: p.scale,
            insets: p.insets,
        };
        let mut f = self.pump(parts, h, metrics, sink);
        f.animating = p.app.tick(0.0);
        f
    }
}

/// **The stream, folded** — the retention a gate builds two hosts with
/// to compare them (`docs/seams-decision.md` §2).
///
/// [`Retention::observe`] folds each command's hash and the four bit
/// patterns of its ink; [`Retention::observe_dep`] folds a glass panel's
/// source. [`Retention::finish`] latches the frame — [`Digest::last`] is
/// its fold and how many commands it had — and answers [`Damage::All`],
/// as [`crate::Rebuild`] does: this retention compares nothing.
///
/// FNV-1a over 64-bit words, so the fold is order-sensitive: two frames
/// that draw the same commands in a different order do not agree.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Digest {
    hash: u64,
    cmds: u32,
    last: (u64, u32),
}

impl Default for Digest {
    fn default() -> Self {
        Digest { hash: Self::SEED, cmds: 0, last: (Self::SEED, 0) }
    }
}

impl Digest {
    const SEED: u64 = 0xcbf2_9ce4_8422_2325;

    fn fold(&mut self, v: u64) {
        self.hash = (self.hash ^ v).wrapping_mul(0x0100_0000_01b3);
    }

    /// The last finished frame: its fold, and how many commands it had.
    /// A frame the idle skip took leaves this as it was.
    pub fn last(&self) -> (u64, u32) {
        self.last
    }
}

impl Retention for Digest {
    fn observe(&mut self, hash: u64, ink: Rect) {
        self.cmds += 1;
        self.fold(hash);
        for v in ink {
            self.fold(v.to_bits() as u64);
        }
    }
    /// Tagged, so a source is not mistaken for an ink.
    fn observe_dep(&mut self, src: Rect) {
        self.fold(0xD);
        for v in src {
            self.fold(v.to_bits() as u64);
        }
    }
    fn finish(&mut self) -> Damage {
        self.last = (self.hash, self.cmds);
        self.hash = Self::SEED;
        self.cmds = 0;
        Damage::All
    }
    fn take_damage_for_age(&mut self, _: u8) -> Damage {
        Damage::All
    }
    fn reset(&mut self) {}
    fn still(&mut self) -> Damage {
        Damage::All
    }
}
