//! **Read-only text a reader can select and copy** — M80/T80.4
//! (`docs/plan-text-fit.md`, "Read-only selection is `Selectable<S>`").
//!
//! A [`Label`] that takes focus, answers a press with a caret and a drag
//! with a selection, and hands the selection to a copy. It is **one table
//! entry, sharing its label's index**: focusability is the const
//! `NodeDesc::FOCUSABLE` flag on that entry, and no `Node` method exposes
//! a child's text, so "make any child selectable" has no mechanism. The
//! widget owns its label, lays it out and paints it at the same index,
//! and **answers [`Node::selection`] itself** — `Host::copy` asks the
//! focused index, so the answer is this widget's, as it is
//! `NumberInput`'s for the field it shares an index with.
//!
//! **Ctrl+X is a copy.** A selection makes the window's shortcut decision
//! answer Cut, which sets the clipboard and then posts a `Backspace`; this
//! widget does not handle `Backspace` or `Delete`, so the text reaches the
//! clipboard and nothing changes (`docs/plan-text-fit.md`, "Ctrl+X on a
//! `Selectable` is a copy").
//!
//! **Where the rows are.** The label's run is painted by the renderer, so
//! the tint must land on the rows the renderer used: at a line height
//! (`Style::line_height`) the pitch and the half-deficit shift the placer
//! applies (`fulgurite::cx::pitched_height`); at 0, the content height
//! over the line count, because the painter advances by the face's
//! ceil'd new-line size and `TextMeasure::line_height` does not round.
//!
//! **Allocator tier only**, beside `Select` and `RichText`: its cluster
//! list is a `Vec`, so the leaf firmware does not link it. Not over
//! `RichText` or `Markdown`, which paint word by word, so one cluster list
//! does not describe them (deferred, `docs/plan-text-fit.md`).

use alloc::vec::Vec;

use fulgurite::cx::{Cluster, LayoutCx};
use fulgurite::desc::{Constraints, NodeDesc, NodeState, Size, NO_PARENT};
use fulgurite::display::{Color, Painter};
use fulgurite::event::{Event, EventCtx, Key, Mods};
use fulgurite::style::{Seed, Style};
use fulgurite::text::{MeasureKey, TextStorage};
use fulgurite::widget::{Node, Widget};

use crate::ops::Label;

/// A [`Label`] whose text can be selected with the pointer or the
/// keyboard, and copied.
///
/// A press puts the caret where it landed, a drag (under the pointer
/// capture a consumed press takes) extends the selection, a double press
/// selects the word under it (`edit::word_at`), a triple press or Ctrl+A
/// (Cmd+A) the whole text, and losing focus clears it. While it is
/// focused, Shift with Left, Right, Up, Down, Home or End moves the caret
/// and keeps the anchor (M98/T98.20); a plain arrow is not its, and walks
/// the focus group. The selection is
/// tinted behind the run (the label's ground first, then the tint, then
/// the glyphs, through `Label`'s paint split).
///
/// **Ctrl+X degrades to copy**: `Backspace` and `Delete` are not handled,
/// so the window's Cut copies and its follow-up delete does nothing.
///
/// Styled as its own kind, `selectable`, reading what a `Label` reads.
pub struct Selectable<S: TextStorage = &'static str> {
    /// The text and its layout. Public, as on every wrapper here; a text
    /// set through it directly is caught by the label's dirty bit.
    pub label: Label<S>,
    /// The highlight's colour; the palette's `selection` role when `None`
    /// (M64/T64.12; it was [`tint_of`] the text colour).
    pub selection_color: Option<Color>,
    /// The palette's selection role, as the last layout read it
    /// (M64/T64.12): what the highlight is when `selection_color` is
    /// `None`. Read at layout because paint has no palette; a palette swap
    /// re-lays the whole tree (`Host::set_palette`), so it follows.
    theme_selection: Color,
    /// The shown text's clusters, shaped against the room the label wraps
    /// in, so a cluster's `line` is the painted run's line.
    clusters: Vec<Cluster>,
    /// The trailing edge of each line's last character, by line: its
    /// right edge, or its left in a right-to-left run (M81/T81.5).
    line_ends: Vec<f32>,
    /// What `clusters` was shaped under: the key the label's memo uses,
    /// and the shown text's length. A still frame reshapes nothing.
    shaped: Option<(MeasureKey, u32)>,
    /// Row pitch and the first row's offset from the content box's top.
    rows: (f32, f32),
    /// The content box's offset in the node (padding left, top), for a
    /// pointer's local coordinates.
    pad: (f32, f32),
    /// The font size the last layout shaped at — M96/T96.15 (R-j-text-3):
    /// with no clusters (the `BlockMetrics` stand-in), a press finds a
    /// character at half of it a column, where the block canvas draws it.
    px: f32,
    anchor: usize,
    caret: usize,
}

impl<S: TextStorage + Default> Default for Selectable<S> {
    fn default() -> Self {
        Selectable::new(S::default())
    }
}

impl<S: TextStorage> Selectable<S> {
    pub fn new(text: S) -> Self {
        Selectable {
            label: Label::new(text),
            selection_color: None,
            theme_selection: fulgurite::style::Palette::LIGHT.selection,
            clusters: Vec::new(),
            line_ends: Vec::new(),
            shaped: None,
            rows: (0.0, 0.0),
            pad: (0.0, 0.0),
            px: 0.0,
            anchor: 0,
            caret: 0,
        }
    }

    pub fn as_str(&self) -> &str {
        self.label.as_str()
    }

    /// The selected byte range, if any (empty is none).
    pub fn selection(&self) -> Option<core::ops::Range<usize>> {
        let (a, b) = (self.anchor.min(self.caret), self.anchor.max(self.caret));
        (a < b).then_some(a..b)
    }

    /// The selected text, if any — what a copy takes.
    pub fn selected_str(&self) -> Option<&str> {
        self.selection().and_then(|r| self.label.shown().0.get(r))
    }

    /// Select the whole shown text. Returns whether the selection changed.
    pub fn select_all(&mut self) -> bool {
        let n = self.label.shown().0.len();
        let changed = self.selection() != (n > 0).then_some(0..n);
        self.anchor = 0;
        self.caret = n;
        changed
    }

    /// Drop the selection. Returns whether there was one.
    pub fn clear_selection(&mut self) -> bool {
        let had = self.selection().is_some();
        self.anchor = self.caret;
        had
    }

    /// Keep the caret and the anchor inside the shown text and on a
    /// character boundary — a bind that shortens the text must not leave
    /// a selection reaching past its end (or a copy slicing mid-character).
    fn clamp(&mut self) {
        let s = self.label.shown().0;
        self.anchor = crate::edit::floor_boundary(s, self.anchor);
        self.caret = crate::edit::floor_boundary(s, self.caret);
    }

    /// The byte nearest a point in the content box: the row it falls in,
    /// then the nearest cluster boundary on that row — a leading edge, a
    /// direction change's trailing edge, or the row's end (so a press past
    /// a line's last character lands after it, at the left of a
    /// right-to-left one: M81/T81.5) — that is a grapheme boundary
    /// (M91/T91.25).
    ///
    /// **With no clusters (the stand-in), the nearest column** of the one
    /// row the block canvas draws the run in (M96/T96.15, R-j-text-3): it
    /// answered 0, so a drag selected nothing.
    fn offset_at(&self, x: f32, y: f32) -> usize {
        let cl = &self.clusters;
        let Some(last) = cl.last() else {
            let t = self.label.shown().0;
            let adv = self.px * 0.5;
            let mut best = (f32::INFINITY, t.len());
            for (col, (b, _)) in t.char_indices().chain(core::iter::once((t.len(), ' '))).enumerate() {
                let d = (col as f32 * adv - x).abs();
                if d < best.0 && crate::edit::is_boundary(t, b) {
                    best = (d, b);
                }
            }
            return best.1;
        };
        let (pitch, top) = self.rows;
        let max_line = last.line;
        let line = if pitch > 0.0 { ((y - top) / pitch).max(0.0) as u32 } else { 0 };
        let line = fulgurite::cx::line_ix(line.min(fulgurite::cx::line_u32(max_line)) as usize);
        let len = self.label.shown().0.len();
        let mut best = (f32::INFINITY, len);
        let text = self.label.shown().0;
        for (k, c) in cl.iter().enumerate() {
            if c.line != line {
                continue;
            }
            // Only a grapheme boundary (M91/T91.25, R-widgets-text-4): a
            // cluster per character put a press inside a flag, and a copy
            // took half of it. Asked only of a cluster that would win.
            let d = (c.x - x).abs();
            if d < best.0 && crate::edit::is_boundary(text, c.byte as usize) {
                best = (d, c.byte as usize);
            }
            // The row's end: after its last character, which is where the
            // next row starts.
            let next_line = cl.get(k + 1).is_none_or(|n| n.line != line);
            if next_line {
                let end = self.line_ends.get(line as usize).copied().unwrap_or(c.x);
                let to = cl.get(k + 1).map_or(len, |n| n.byte as usize);
                if (end - x).abs() < best.0 {
                    best = ((end - x).abs(), to);
                }
            }
        }
        best.1
    }

    /// **Where a shifted key puts the caret** — M98/T98.20
    /// (R-m-widgets-text-3, Q7 (a)): Left and Right a grapheme, Home and
    /// End the ends of the caret's row, Up and Down the nearest offset a
    /// row above or below at the caret's x, each through
    /// [`offset_at`](Self::offset_at), the press's own rule. With no
    /// clusters (the stand-in), Home and Up go to the start and End and
    /// Down to the end of the one row.
    fn moved(&self, key: Key) -> usize {
        let t = self.label.shown().0;
        let caret = self.caret.min(t.len());
        match key {
            Key::Left => return crate::edit::prev_boundary(t, caret).unwrap_or(caret),
            Key::Right => return crate::edit::next_boundary(t, caret).unwrap_or(caret),
            _ => {}
        }
        // The caret's row and x: the cluster at its byte, else the last
        // one before it.
        let Some(c) = self.clusters.iter().rev().find(|c| c.byte as usize <= caret) else {
            return if matches!(key, Key::Home | Key::Up) { 0 } else { t.len() };
        };
        let (pitch, top) = self.rows;
        let line = fulgurite::cx::line_u32(c.line) as f32;
        let x = if c.byte as usize == caret { c.x } else { self.line_ends.get(c.line as usize).copied().unwrap_or(c.x) };
        let row = |l: f32| top + (l + 0.5) * pitch;
        match key {
            Key::Home => self.offset_at(-1.0e6, row(line)),
            Key::End => self.offset_at(1.0e6, row(line)),
            Key::Up if line > 0.0 => self.offset_at(x, row(line - 1.0)),
            Key::Up => 0,
            Key::Down => {
                let last = self.clusters.last().map_or(0, |l| fulgurite::cx::line_u32(l.line)) as f32;
                if line < last { self.offset_at(x, row(line + 1.0)) } else { t.len() }
            }
            _ => caret,
        }
    }

    /// The selection as rects, `(x0, x1, line)` in the content box: a
    /// partial first row, whole middle rows, a partial last one — and,
    /// over a row that changes direction, **one rect per visually
    /// contiguous span** (M81/T81.5, [`crate::caret::spans`], the rule
    /// `TextInput` and `TextArea` tint by). It was each row from the
    /// first selected offset's x to the last's, which over a mixed run
    /// tinted the unselected letters between the parts. A row's last
    /// character ends at its `line_ends` entry.
    ///
    /// **With no clusters, the stand-in's one row** (M96/T96.15,
    /// R-j-close-5): from the selection's first column to its last, at
    /// half the font size a column, where the block canvas draws them. It
    /// walked the empty cluster list and painted nothing.
    fn tint_rows(&self, sel: core::ops::Range<usize>, mut f: impl FnMut(f32, f32, fulgurite::cx::LineIx)) {
        if self.clusters.is_empty() {
            let (t, adv) = (self.label.shown().0, self.px * 0.5);
            let col = |at: usize| t.get(..at).map_or(0, |h| h.chars().count()) as f32 * adv;
            let (a, b) = (col(sel.start), col(sel.end));
            if b > a {
                f(a, b, 0);
            }
            return;
        }
        crate::caret::spans(&self.clusters, sel, &self.line_ends, 0, &mut f);
    }
}

/// A highlight derived from the text colour: [`crate::input::selection_tint`]'s
/// colour (the text's own) at **40** alpha, not its 64. **No longer the
/// default** since M64/T64.12, which is the palette's `selection` role; kept
/// for an application that sets `selection_color` to it.
///
/// Measured, not chosen: at 64 the showcase's dark palette put this
/// widget's text at **3.62:1** over its own tint, under AA's 4.5, in
/// `every_demo_text_reads_in_both_palettes` (M57's D4 gate; light
/// light-on-dark text over a light-tinted dark ground is the bad case).
/// At 40 both palettes pass (`docs/results-text.md` M80/T80.4). A field's
/// tint is drawn under text too and was never measured, because no demo
/// opens with a field's text selected; that is recorded, not changed here.
pub fn tint_of(fg: Color) -> Color {
    let t = crate::input::selection_tint(fg);
    Color(t.0, t.1, t.2, TINT_ALPHA)
}

/// [`tint_of`]'s alpha.
pub const TINT_ALPHA: u8 = 40;

impl<S: fulgurite::text::TextBuffer> fulgurite::bind::TextTarget for Selectable<S> {
    /// The binding seam, as `Label`'s, and **the selection follows the
    /// text**: a bind that replaces it clamps the caret and the anchor to
    /// the new text's length and character boundaries, so a copy never
    /// slices past the end or inside a character.
    fn set_str(&mut self, text: &str) -> bool {
        let changed = self.label.set_str(text);
        if changed {
            self.clamp();
        }
        changed
    }
}

impl<S: TextStorage> Widget for Selectable<S> {
    const ARENA_NAMES: fulgurite::widget::ArenaNames = fulgurite::widget::ArenaNames::NONE;
    const NODE_COUNT: usize = 1;
    const DEPTH: usize = 1;
    /// Measured over [`fulgurite::desc::LEAF_STACK_BYTES`]: 792 B as a tree of
    /// its own under qemu with `alloc`, 376 B over the base (M98/T98.24,
    /// `docs/results-embedded.md`, "The stack model per derived type").
    const STACK: usize = 400;
    const IS_RIGID: bool = false;
    const SUB_TABLE: &'static [NodeDesc] = &[NodeDesc::new(0, NO_PARENT, 0, 0, NodeDesc::FOCUSABLE)];

    const KIND: &'static str = "selectable";

    /// A label's look with an I-beam: the pointer says the text can be
    /// selected.
    fn type_defaults() -> Style {
        Style { cursor: fulgurite::style::Cursor::Text, ..Style::default() }
    }

    /// What the label it lays out reads — the same list as `Label`'s,
    /// overflow included (this tier always has the cut) — and what a
    /// focusable label adds (M94/T94.12, R-h-close-3, measured by
    /// `tests/style_reads.rs`): the host's ring around it (`focus_ring`),
    /// and the fill its ground paints (`background_fill`).
    const SEEDS: &'static [Seed] =
        &[Seed::new(Self::KIND, Self::type_defaults, fulgurite::style::Fields::of(&[
            fulgurite::style::Fields::WIDTH,
            fulgurite::style::Fields::HEIGHT,
            fulgurite::style::Fields::PADDING,
            fulgurite::style::Fields::CURSOR,
            fulgurite::style::Fields::VISIBLE,
            fulgurite::style::Fields::COLOR,
            fulgurite::style::Fields::BACKGROUND,
            fulgurite::style::Fields::BORDER,
            fulgurite::style::Fields::RADIUS,
            fulgurite::style::Fields::FONT_SIZE,
            fulgurite::style::Fields::FONT_WEIGHT,
            fulgurite::style::Fields::PRESSED_DIM,
            fulgurite::style::Fields::HOVER_DIM,
            fulgurite::style::Fields::TRANSITION,
            fulgurite::style::Fields::LINE_HEIGHT,
            fulgurite::style::Fields::OVERFLOW,
            fulgurite::style::Fields::FOCUS_RING,
            fulgurite::style::Fields::BACKGROUND_FILL,
        ]))
        .with_roles(fulgurite::style::SeedRoles::NONE.color(fulgurite::style::Role::Text))];
}

impl<S: TextStorage> Node for Selectable<S> {
    fn layout(
        &mut self,
        cx: &mut LayoutCx,
        limits: Constraints,
        style: &[Style],
        st: &mut [NodeState],
        i: usize,
    ) -> Size {
        // The label's dirty bit is read before its layout clears it: a
        // text set straight through `label` of the same length is still a
        // new text.
        let dirty = self.label.text.is_dirty();
        self.theme_selection = cx.palette.selection;
        let size = self.label.layout(cx, limits, style, st, i);
        let s = &style[i];
        self.pad = (s.padding.left, s.padding.top);
        let room = crate::ops::text_room(limits, s);
        let tl = Constraints { max_w: room, ..limits };
        let shown = self.label.shown().0;
        let key = (MeasureKey::new(cx, tl.max_w, tl.max_h, s), shown.len() as u32);
        if dirty || self.shaped != Some(key) {
            let (px, wt) = (s.font_size, s.font_weight);
            self.px = px;
            self.clusters.clear();
            let run = cx.text.shape(shown, px, wt, room, &mut self.clusters);
            // Each line's end: its last character's leading edge plus that
            // character's width (a cluster carries only its leading edge),
            // to the left when the character runs right to left (M81/T81.5).
            // A direction change's or the text's end point is a cluster
            // already, and adds no width.
            self.line_ends.clear();
            for (k, c) in self.clusters.iter().enumerate() {
                let last_on_line = self.clusters.get(k + 1).is_none_or(|n| n.line != c.line);
                if !last_on_line {
                    continue;
                }
                let to = self.clusters.get(k + 1).map_or(shown.len(), |n| n.byte as usize);
                let ch = shown.get(c.byte as usize..to).unwrap_or("").trim_end_matches(fulgurite::text::ends_line);
                let w = if ch.is_empty() { 0.0 } else { cx.text.measure_weighted(ch, px, wt, f32::INFINITY).w };
                while self.line_ends.len() < c.line as usize {
                    self.line_ends.push(c.x);
                }
                self.line_ends.push(if c.rtl { c.x - w } else { c.x + w });
            }
            let lines = self.clusters.last().map_or(0, |c| fulgurite::cx::line_u32(c.line) + 1);
            self.rows = if lines == 0 {
                // No clusters: the stand-in, whose block canvas draws the
                // run as one row of the font size (M96/T96.15,
                // R-j-close-5); a tint zero tall showed nothing.
                (px, 0.0)
            } else if s.line_height != 0 {
                // The placer's rows: `pitch` apart, all shifted down by
                // half the deficit below the face's spacing.
                let k = cx.scale();
                let k = if k.is_finite() && k > 0.0 { k } else { 1.0 };
                let nls = fulgurite::num::ceil(cx.text.line_height(px) * k) / k;
                let p = fulgurite::cx::pitch(s.line_height, px);
                (p, (nls - p).max(0.0) / 2.0)
            } else {
                // The face's own spacing: the run's height over its lines,
                // which is the ceil'd new-line size the painter advances by.
                (run.h / lines as f32, 0.0)
            };
            self.shaped = Some(key);
            self.clamp();
        }
        size
    }

    fulgurite::observe_items! {
    /// Forwarded to the label's probe, which touches no memo; the shaped
    /// clusters are left as the frame left them.
    fn probe(
        &mut self,
        cx: &mut LayoutCx,
        limits: Constraints,
        style: &[Style],
        st: &mut [NodeState],
        i: usize,
    ) -> Size {
        self.label.probe(cx, limits, style, st, i)
    }
    }

    fn paint(&self, st: &[NodeState], i: usize, out: &mut dyn Painter) {
        // Ground, then the tint, then the glyphs: a highlight painted after
        // the run would hide the text it marks.
        self.label.paint_ground(st, i, out);
        // **Not when hidden** (R-j-close-6): the tint is placed from the
        // node's position at the row pitch, not clipped to its box, so a
        // hidden selectable with a selection (size 0x0) painted a band of
        // tint where it would have been.
        let s = &st[i];
        if let Some(sel) = self.selection().filter(|_| s.size.w > 0.0 && s.size.h > 0.0) {
            let r = fulgurite::ops::rect_of(s);
            let (ox, oy) = (r[0] + s.pad.0, r[1] + s.pad.1);
            let (pitch, top) = self.rows;
            // Faded with a disabled selectable (M97/T97.6, R-k-close-9).
            let tint = fulgurite::ops::shown(s, self.selection_color.unwrap_or(self.theme_selection));
            self.tint_rows(sel, |x0, x1, line| {
                let y = oy + top + line as f32 * pitch;
                out.rect([ox + x0, y, ox + x1, y + pitch], tint);
            });
        }
        self.label.paint_run(st, i, out, fulgurite::style::TextLook::START);
    }

    /// Press, drag, double and triple press, Ctrl+A, Shift with the
    /// arrows, Home and End, and a lost focus.
    /// Returns `true` only when the selection or the caret moved (a press
    /// always claims the gesture, so the drag that follows is this node's).
    fn on_event(&mut self, ev: &Event, cx: &EventCtx) -> bool {
        let at = |me: &Self| me.offset_at(cx.local.x - me.pad.0, cx.local.y - me.pad.1);
        match ev {
            Event::PointerDown { .. } if cx.clicks >= 3 => {
                self.select_all();
                true
            }
            Event::PointerDown { .. } if cx.clicks == 2 => {
                let w = crate::edit::word_at(self.label.shown().0, at(self));
                self.anchor = w.start;
                self.caret = w.end;
                true
            }
            Event::PointerDown { .. } => {
                let to = at(self);
                if !cx.mods.has(Mods::SHIFT) {
                    self.anchor = to;
                }
                self.caret = to;
                true
            }
            // Only while this node holds the capture its press took.
            Event::PointerMove { .. } => {
                let to = at(self);
                core::mem::replace(&mut self.caret, to) != to
            }
            Event::Key { key: Key::Char('a'), down: true } if cx.mods.has(Mods::CTRL) || cx.mods.has(Mods::META) => {
                self.select_all();
                true
            }
            // **Shift and the arrows, Home and End extend the selection**
            // while focused (M98/T98.20, Q7 (a)): the caret moves, the
            // anchor stays. Only the shifted keys are this node's, so a
            // plain arrow still walks focus through the group; a shifted
            // one is taken even where the caret cannot move, so it does
            // not walk focus away mid-selection.
            Event::Key { key: k @ (Key::Left | Key::Right | Key::Up | Key::Down | Key::Home | Key::End), down: true }
                if cx.mods.has(Mods::SHIFT) =>
            {
                self.caret = self.moved(*k);
                true
            }
            Event::Key { key: Key::Escape, down: true } => self.clear_selection(),
            Event::Focus { gained: false } => self.clear_selection(),
            // `Backspace` and `Delete` fall through, unhandled: the text is
            // read-only, and a Cut's follow-up delete must change nothing.
            _ => false,
        }
    }

    /// Its own selection: the host asks the focused index, which is this
    /// node's (it shares the label's).
    fn selection(&self) -> Option<&str> {
        self.selected_str()
    }

    fulgurite::leaf_common!(Selectable<S>, NodeDesc::FOCUSABLE);

    fulgurite::a11y_items! {
    /// A label to a reader, with the whole text as its value — the cut, if
    /// any, is paint's.
    fn observe(
        &self,
        _st: &[NodeState],
        _i: usize,
        _id: u64,
        node: &mut fulgurite::observe::accesskit::Node,
        _extra: &mut fulgurite::observe::ObsVec<(fulgurite::observe::accesskit::NodeId, fulgurite::observe::accesskit::Node)>,
    ) {
        node.set_role(fulgurite::observe::accesskit::Role::Label);
        node.set_value(self.label.as_str());
    }
    }
}

impl<S, S2: TextStorage> fulgurite::event::Handlers<S> for Selectable<S2> {
    fn handler(&self, _sel: fulgurite::event::NodeSel) -> Option<fn(&mut S, &EventCtx)> {
        None
    }
}
