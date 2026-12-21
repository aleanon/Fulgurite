//! The widget vocabulary — `Label`, `Fixed`, `Spacer`, `Button`.
//!
//! These lived in `crate::ops` until M30, alongside the layout
//! helpers the derive calls. That module's rustdoc called the pairing a
//! wart and named the fix — *"splitting the two into a widgets module
//! and a hidden private one is the honest end state
//! (`docs/plan-review-fixes.md` F6.1)"* — and deferred it for churn.
//! Moving every widget into this crate made the split compulsory, so
//! F6.1 is closed here: the machinery stayed in `crate::ops`,
//! and this is the vocabulary.
//!
//! The name is kept rather than improved. `ops` is where a reader who
//! knows this codebase will look for `Label`, and a rename would cost
//! every `use` line in the workspace a second edit for no gain that a
//! re-export could not give.

use fulgurite::cx::LayoutCx;
use fulgurite::desc::{Constraints, NodeDesc, NodeState, Size, NO_PARENT};
use fulgurite::display::{Color, Painter};
use fulgurite::event::{EventCtx, Handlers, NodeSel};
use fulgurite::ops::{border, fill, rect_of};
use fulgurite::style::{Length, Seed, Style};
use fulgurite::text::{Dirty, MeasureKey, Measured, TextStorage};
use fulgurite::widget::{Node, Widget};

/// A run of text.
///
/// Generic over storage so each profile can choose (`docs/
/// layout-and-storage-decisions.md` §1); defaults to `&'static str` so
/// the `no_std` profile is the path of least resistance. `text` carries
/// a dirty bit and `measure` memoizes, because shaping is the expensive
/// part of a real frame — the reason text lives here rather than in a
/// sibling field reached by a getter.
///
/// **The text is a presentation copy.** The application owns the string
/// and `#[bind]` writes it here through `TextTarget`; the widget never
/// changes it on its own. `TextInput` is the opposite case, for the same
/// rule: there the text originates at the widget, because the user typed
/// it.
///
/// **It reads `Style::line_height`** (M80/T80.2): at 0 it measures and
/// paints at the face's own spacing, as it always did; set, it measures
/// `lines × pitch` (`fulgurite::cx::measure_spaced`) and hands the byte
/// to `Painter::text_run`, so the renderer places the lines on the same
/// pitch the box was measured at.
///
/// **It reads `Style::text_flow`'s overflow** (M80/T80.3): under `Clip` or `Ellipsis`
/// it is one line, cut in layout at a grapheme boundary by
/// [`crate::fit::cut`], and paints the prefix (then `…`; before it, at the
/// left, when the measurer lays the prefix out right to left — M81/T81.3,
/// [`crate::fit::rtl`]). The cut is made
/// inside the memo's miss, so a still frame cuts nothing, and against the
/// width the label will **occupy** — its own resolved width less its
/// padding, not the width its parent offered (a `Fixed(90)` label in a
/// 200 px column measured at 200 before M80/T80.3, and painted past its
/// box). `observe` still publishes the whole text: a reader is not short
/// of room. **Without an allocator it reads every mode as `Wrap`** (K80b's
/// fallback; see `measure_label`).
///
/// **It reads `Style::text_flow`'s decoration** (M64/T64.12), where the
/// build keeps one: a line under or through each line of its ink, drawn by
/// the renderer at the face's own position from the look byte it hands
/// over unread. A cut line keeps it on both its runs.
pub struct Label<S: TextStorage = &'static str> {
    pub text: Dirty<S>,
    measure: Measured,
    /// The cut, from layout — M80/T80.3: the prefix's end byte
    /// (`u32::MAX` = paint the whole text, as before `overflow` existed)
    /// and where the `…` starts from the content box's left edge — the
    /// prefix's pen end, not its box (`fit::cut`) — which
    /// is negative under `Clip` (no mark), and at or below `RTL_MARK`
    /// for a right-to-left cut whose mark sits at the left (M81/T81.3,
    /// `cut_places`). **+8 B per `Label`** where
    /// there is an allocator; **absent in the leaf tier**, which reads
    /// every `TextOverflow` as `Wrap` (K80b's fallback,
    /// `docs/results-embedded.md` M80/T80.3).
    #[cfg(feature = "alloc")]
    fit: (u32, f32),
    /// **Its dynamic classes** — M64/T64.8: which of the classes its field
    /// declares `dynamic(..)` are on, bit `k` for the `k`-th, written by
    /// `#[bind(ui.value.classes, ..)]`'s value form and answered from
    /// `style_state`. With `std`: a host; the firmware tiers, the alloc
    /// tier's included, keep no byte for it.
    #[cfg(feature = "std")]
    pub classes: fulgurite::style::Classes,
}

impl<S: TextStorage + Default> Default for Label<S> {
    fn default() -> Self {
        Label::new(S::default())
    }
}

/// Whether `Label` reads [`Style::text_flow`]'s overflow: where there is an
/// allocator. The leaf tier reads every mode as `Wrap` (K80b's fallback),
/// so its seed does not declare the bit and the sheet lint reports an
/// `overflow` rule there as the no-op it is.
const LABEL_OVERFLOW: fulgurite::style::Fields =
    if cfg!(feature = "alloc") { fulgurite::style::Fields::OVERFLOW } else { fulgurite::style::Fields::NONE };

/// Whether `Label` (M63/T63.3) and `Button` (M104/T104.3, #1) read
/// [`Style::text_flow`]'s alignment: where the build honours one
/// ([`fulgurite::ops::HONOURS_TEXT_ALIGN`]). Without it no alignment is
/// stored, so the seed does not declare the bit and the sheet lint reports
/// a `text-align` rule as the no-op it is.
const LABEL_ALIGN: fulgurite::style::Fields =
    if fulgurite::ops::HONOURS_TEXT_ALIGN { fulgurite::style::Fields::TEXT_ALIGN } else { fulgurite::style::Fields::NONE };

/// A button's text flow: its label centred (M104/T104.3), which is where
/// `Button::paint` has always put it, so a button no rule aligns paints as
/// it did. A build without `rich-style` keeps no alignment, and the button
/// centres whatever it holds.
const BUTTON_FLOW: fulgurite::style::TextFlow =
    fulgurite::style::TextFlow::new(fulgurite::style::TextOverflow::Wrap, fulgurite::style::TextAlign::Center);

/// `Label::fit` when nothing is cut.
const UNCUT: (u32, f32) = (u32::MAX, -1.0);

/// `Label::fit`'s mark offset at and below which the cut is right to left
/// (M81/T81.3): the `…` sits at the content box's left edge and the prefix
/// starts `RTL_MARK - offset` px in, the mark's width. `-1.0` is `Clip`'s
/// no-mark, and a left-to-right mark is never negative.
const RTL_MARK: f32 = -2.0;

/// Where a cut's prefix and `…` start from the content box's left edge,
/// from `Label::fit`'s mark offset: `(prefix, Some(mark))`, or no mark
/// under `Clip`.
#[inline]
fn cut_places(mark: f32) -> (f32, Option<f32>) {
    if mark <= RTL_MARK {
        (RTL_MARK - mark, Some(0.0))
    } else if mark >= 0.0 {
        (0.0, Some(mark))
    } else {
        (0.0, None)
    }
}

/// The width a label's text is measured and cut against — M80/T80.3: the
/// width the node will occupy (its `width` resolved under `limits`, which
/// for `Shrink` is the offer and for `Fixed` its own) less its padding.
/// Until then `Label` measured against the offer and ignored its padding,
/// so a fixed-width label wrapped as wide as its parent and painted past
/// its own box (`docs/plan-text-fit.md`, "What building found", T80.2).
///
/// **The width half of `resolve_self`, written out**: only `Fixed` differs
/// from the offer (`Shrink` and `Fill` resolve to it, a hidden label lays
/// out to nothing whatever it measured), and this runs on every layout,
/// memo hit included. Calling `resolve_self` here cost the
/// "layout, memo warm" arm of `--bin bindings` about 1.1 ns of a 7.8 ns hit,
/// outside the parent's spread (K80c, `docs/results-text.md` M80/T80.3).
///
/// `pub(crate)` for `Selectable` (M80/T80.4), which shapes its clusters
/// against the same room so a cluster's line is the painted run's.
///
/// **A label with size limits asks the kit** (M63/T63.1): a `max-width`
/// narrows the room as a `Fixed` width does, or the label wraps at its
/// offer and its box clips the text. That is
/// [`fulgurite::ops::within_own_size`]'s width, behind the same compare it
/// makes, so a label with no limits pays what it paid before
/// (`crates/fulgurite/tests/size_limits.rs`).
#[inline]
pub(crate) fn text_room(limits: Constraints, style: &Style) -> f32 {
    if fulgurite::ops::HONOURS_LIMITS && !style.limits.is_none() {
        return limited_room(limits.min_w, limits.max_w, limits.min_h, limits.max_h, style);
    }
    let own = match style.width {
        Length::Fixed(v) => fulgurite::num::clamp(v, limits.min_w, limits.max_w),
        _ => limits.max_w,
    };
    (own - style.padding.left - style.padding.right).max(0.0)
}

/// [`text_room`] for a label with size limits, out of line and cold, so
/// the room of a label without them stays the few instructions it was.
/// **The offer goes as four scalars** for `ops::limited_offer`'s reason:
/// passed as a `Constraints`, the label copied its whole offer with one
/// 16-byte load the caller had just stored field by field, and that
/// store-forwarding stall was the `grid` bench's layout 20.40 → 30.48 µs
/// (`docs/plan-style-capabilities.md` T63.1).
#[inline(never)]
#[cold]
fn limited_room(min_w: f32, max_w: f32, min_h: f32, max_h: f32, style: &Style) -> f32 {
    let pad = style.padding.left + style.padding.right;
    (fulgurite::ops::limited_offer(min_w, max_w, min_h, max_h, style).max_w - pad).max(0.0)
}

/// The offer, with its width replaced by the room the text gets. The memo
/// keys on that width (and the height only where the label clips or
/// elides, M92/T92.60), so a padding or width restyle under the same offer
/// re-measures and a later sibling's moved maximum height does not.
///
/// **Always inlined** (M63/T63.1): out of line it took its offer by
/// pointer and read it back with one wide load — the stall
/// [`limited_room`] describes — once per label per layout.
#[inline(always)]
fn text_limits(limits: Constraints, style: &Style) -> Constraints {
    Constraints { max_w: text_room(limits, style), ..limits }
}

/// The label's content box and its cut, measured — one function so
/// `layout` and `probe` cannot measure different labels.
///
/// **The leaf tier reads every `TextOverflow` as `Wrap`** — K80b's own
/// fallback (`docs/plan-text-fit.md`): the cut cost the paint-only
/// firmware about 2 KB of `.text` against M80a's 1,024 B, so with no
/// allocator a `Clip` or `Ellipsis` label wraps as it did before the field
/// existed (`docs/results-embedded.md` M80/T80.3).
fn measure_label(cx: &mut LayoutCx, text: &str, s: &Style, room: f32) -> (Size, (u32, f32)) {
    let scale = cx.scale();
    let (px, wt, lh) = (s.font_size, s.font_weight, s.line_height);
    #[cfg(not(feature = "alloc"))]
    {
        (fulgurite::cx::measure_spaced(&mut cx.text, scale, text, px, wt, lh, room), UNCUT)
    }
    #[cfg(feature = "alloc")]
    measure_cut(cx, text, s, room, scale, px, wt, lh)
}

/// [`measure_label`] where there is an allocator: `Wrap`, or the cut.
#[cfg(feature = "alloc")]
#[allow(clippy::too_many_arguments)]
fn measure_cut(cx: &mut LayoutCx, text: &str, s: &Style, room: f32, scale: f32, px: f32, wt: f32, lh: u8) -> (Size, (u32, f32)) {
    use fulgurite::style::TextOverflow;
    let mark = match s.text_flow.overflow() {
        TextOverflow::Wrap => {
            return (fulgurite::cx::measure_spaced(&mut cx.text, scale, text, px, wt, lh, room), UNCUT);
        }
        TextOverflow::Clip => false,
        TextOverflow::Ellipsis => true,
    };
    match crate::fit::cut(&mut cx.text, text, px, wt, room, mark) {
        // One line that fits: measured exactly as `Wrap` measures it, so an
        // untruncated `Ellipsis` label paints what a `Wrap` one does.
        None => (fulgurite::cx::measure_spaced(&mut cx.text, scale, text, px, wt, lh, room), UNCUT),
        Some((end, w)) => {
            // One line tall: the prefix's height and the mark's, whichever
            // inks taller, at the pitch.
            let prefix = text.get(..end).unwrap_or("");
            let line = fulgurite::cx::measure_spaced(&mut cx.text, scale, prefix, px, wt, lh, f32::INFINITY);
            let e = fulgurite::cx::measure_spaced(&mut cx.text, scale, crate::fit::ELLIPSIS, px, wt, lh, f32::INFINITY);
            let h = line.h.max(e.h);
            if mark {
                // The mark at the paragraph direction's end (M81/T81.3):
                // left of a right-to-left prefix, which then starts after
                // it — encoded as `RTL_MARK - e.w` (see `cut_places`).
                let rtl = !prefix.is_empty() && crate::fit::rtl(&mut cx.text, prefix, px, wt);
                (Size { w: w + e.w, h }, (end as u32, if rtl { RTL_MARK - e.w } else { w }))
            } else {
                (Size { w, h }, (end as u32, -1.0))
            }
        }
    }
}

impl<S: fulgurite::text::TextBuffer> fulgurite::bind::TextTarget for Label<S> {
    /// The binding seam — M30. `#[bind]` writes through this rather
    /// than through the inherent method, because core cannot name this
    /// type since the widgets moved out.
    fn set_str(&mut self, text: &str) -> bool {
        Label::set_str(self, text)
    }
}

impl<S: TextStorage> Label<S> {
    pub fn new(text: S) -> Self {
        Label {
            text: Dirty::new(text),
            measure: Measured::new(),
            #[cfg(feature = "alloc")]
            fit: UNCUT,
            #[cfg(feature = "std")]
            classes: fulgurite::style::Classes::NONE,
        }
    }

    /// Replace the text, marking it for re-measurement. **Compares
    /// first**, as [`Label::set_str`] does, and answers whether the text
    /// changed: identical text keeps the measurement memo (M92/T92.99;
    /// it returned nothing and dirtied the label whatever it was given).
    pub fn set(&mut self, text: S) -> bool {
        if self.text.get().as_ref() == text.as_ref() {
            return false;
        }
        self.text.set(text);
        true
    }

    /// Replace the text from a borrowed string, reusing the storage's
    /// allocation where it can. **Compares first**: identical text does
    /// not touch the dirty bit, so the measurement memo survives.
    /// Returns whether the text changed.
    ///
    /// The compare used to live only in `fulgurite::bind`, which meant the
    /// obvious way to write a repeater's bind function —
    /// `row.label.set_str(..)` — dirtied every visible row on every
    /// layout and defeated the memo entirely: 62 needless text
    /// measurements per *idle* frame for a 31-row window. Nothing in
    /// the bind's signature steered an author away from it. Comparing
    /// here is the only sane default for a memoized field
    /// (`docs/plan-review-fixes.md` F4.6).
    ///
    /// Requires [`TextBuffer`](fulgurite::text::TextBuffer), so
    /// `Label<&'static str>` does not have this method: that storage can
    /// only accept a new value by leaking.
    pub fn set_str(&mut self, text: &str) -> bool
    where
        S: fulgurite::text::TextBuffer,
    {
        if self.text.get().as_ref() == text {
            return false;
        }
        self.text.get_mut().set_from_str(text);
        true
    }

    pub fn as_str(&self) -> &str {
        self.text.get().as_ref()
    }

    /// The part of the text the last layout painted, and whether it was
    /// cut — M80/T80.3, the same answer `AppBar::shown_title` gives. The
    /// whole text and `false` under `Wrap`, or when it fits.
    pub fn shown(&self) -> (&str, bool) {
        let t = self.text.get().as_ref();
        let end = self.fit().0;
        if end == u32::MAX {
            return (t, false);
        }
        (t.get(..end as usize).unwrap_or(""), true)
    }

    /// The label's ground: its background and border — the first half of
    /// [`Node::paint`], split out (M80/T80.4) so `Selectable` can paint its
    /// selection tint between the ground and the run. **`pub(crate)` and
    /// inlined**: the split must compile to the same leaf code, which
    /// `just firmware-delta` holds at 0 B on all four binaries.
    #[inline]
    pub(crate) fn paint_ground(&self, st: &[NodeState], i: usize, out: &mut dyn Painter) {
        let r = rect_of(&st[i]);
        fill(st, i, out);
        out.rounded_rect(r, st[i].bg, st[i].radius);
        border(st, i, out);
    }

    /// The label's run, inside its padding box — the second half of
    /// [`Node::paint`] (see [`Label::paint_ground`]), its lines placed by
    /// `look`: [`NodeState::text_look`] for a `Label` (M63/T63.3, and its
    /// decoration since M64/T64.12), and [`TextLook::START`] for
    /// `Selectable`, whose selection rows are measured from each line's
    /// start and whose seed declares neither field.
    ///
    /// [`TextLook::START`]: fulgurite::style::TextLook::START
    #[inline]
    pub(crate) fn paint_run(&self, st: &[NodeState], i: usize, out: &mut dyn Painter, look: fulgurite::style::TextLook) {
        let r = rect_of(&st[i]);
        // Text sits inside the padding box; `layout` sized the node to
        // include it. At the pitch `record_painted` stamped (M80/T80.2):
        // the renderer places the lines, so the box `layout` measured and
        // the lines painted come from one rule.
        //
        // Cut (M80/T80.3): the prefix layout kept, then the `…` where
        // layout measured the prefix to end — two ordinary runs, as
        // `AppBar` paints its title, so each is damaged by its own rect
        // and neither reaches past the node.
        let p = st[i].pad;
        let content = [r[0] + p.0, r[1] + p.1, r[2] - p.2, r[3] - p.3];
        let t = self.text.get().as_ref();
        let (px, wt, lh, fg) = (st[i].font_size, st[i].font_weight, st[i].line_height, st[i].fg);
        let (end, mark) = self.fit();
        if end == u32::MAX {
            // The look unread (M64/T64.12): the alignment and the decoration
            // are one raw byte the renderer decodes.
            out.text_run(content, t, px, wt, lh, look, fg);
            return;
        }
        // A cut line fills its room to within one grapheme, so it is placed
        // at the start whatever the alignment says: the prefix and the `…`
        // are two runs, and aligning each in its own rect would move the
        // prefix over the mark. The decoration is kept, on both.
        let start = look.with_align(fulgurite::style::TextAlign::Start);
        // `get`, not an index: a reload restores the text without the dirty
        // bit, and a cut from the old text must not panic before the next
        // layout recomputes it.
        let (at, mark) = cut_places(mark);
        out.text_run([content[0] + at, content[1], content[2], content[3]], t.get(..end as usize).unwrap_or(""), px, wt, lh, start, fg);
        if let Some(m) = mark {
            out.text_run([content[0] + m, content[1], content[2], content[3]], crate::fit::ELLIPSIS, px, wt, lh, start, fg);
        }
    }

    /// The cut, or [`UNCUT`] in the leaf tier, which never cuts.
    #[inline]
    fn fit(&self) -> (u32, f32) {
        #[cfg(feature = "alloc")]
        {
            self.fit
        }
        #[cfg(not(feature = "alloc"))]
        {
            UNCUT
        }
    }

    /// Whether the memo would serve a layout under `limits` and `style`
    /// without re-measuring.
    ///
    /// Takes the style since M26/T26.3, and not for symmetry: a memo that
    /// is warm at 16 px is cold at 32, so "is it warm" has no answer
    /// without the style being asked about. A version that assumed the
    /// default would have been the defect again, in the test API.
    ///
    /// And the measurer since M45/T45.2: pass the generation of the one
    /// the frame measured with (`TextMeasure::generation`, 0 for a
    /// stand-in).
    pub fn measure_is_warm(&self, limits: Constraints, style: &Style, scale: f32, generation: u32) -> bool {
        !self.text.is_dirty()
            && self.measure.is_warm(MeasureKey::of(text_room(limits, style), limits.max_h, style, scale, generation))
    }
}

impl<S: TextStorage> Widget for Label<S> {
    const ARENA_NAMES: fulgurite::widget::ArenaNames = fulgurite::widget::ArenaNames::NONE;
    const NODE_COUNT: usize = 1;
    const DEPTH: usize = 1;
    const STACK: usize = ::fulgurite::desc::LEAF_STACK_BYTES;
    const IS_RIGID: bool = false;
    const SUB_TABLE: &'static [NodeDesc] = &[NodeDesc::new(0, NO_PARENT, 0, 0, 0)];

    const KIND: &'static str = "label";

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
            fulgurite::style::Fields::BACKGROUND_FILL,
            fulgurite::style::Fields::RADIUS,
            fulgurite::style::Fields::FONT_SIZE,
            fulgurite::style::Fields::FONT_WEIGHT,
            fulgurite::style::Fields::PRESSED_DIM,
            fulgurite::style::Fields::HOVER_DIM,
            fulgurite::style::Fields::TRANSITION,
            fulgurite::style::Fields::LINE_HEIGHT,
        ]).union(LABEL_OVERFLOW).union(LABEL_ALIGN).union(fulgurite::style::Fields::TEXT_DECORATION_HONOURED)).with_roles(fulgurite::style::SeedRoles::NONE.color(fulgurite::style::Role::Text))];
}

impl<S: TextStorage> Node for Label<S> {
    /// Its dynamic classes (M64/T64.8), the only state a label has.
    #[cfg(feature = "std")]
    fn style_state(&self) -> fulgurite::style::StateSet {
        self.classes.state()
    }

    fn layout(
        &mut self,
        cx: &mut LayoutCx,
        limits: Constraints,
        style: &[Style],
        st: &mut [NodeState],
        i: usize,
    ) -> Size {
        // The memo is the whole reason text is owned here: with real
        // shaping (M5) this call is the expensive one, and it must not
        // run for text that has not changed under limits that have not
        // changed.
        //
        // The key holds the size and weight as well as the limits
        // (M26/T26.3). Until then only the limits were in it, and the size
        // and weight were read in the closure below — so a restyle that
        // changed either, under the same limits, was served the old box.
        //
        // **At a line height, `lines × pitch`** — M80/T80.2. The key holds
        // the byte (`MeasureKey`'s `flow`), and the measurement shapes into
        // a line counter rather than taking the face's own spacing; 0 is
        // `measure_weighted` exactly, so a label that sets nothing measures
        // as it always did.
        //
        // **And the cut** — M80/T80.3: under `Clip`/`Ellipsis` the miss
        // also decides where the line ends, so it is keyed exactly as the
        // box is (the overflow byte is in `flow`) and a still frame cuts
        // nothing. Both are measured against the width the label occupies,
        // not the width it was offered (`text_room`).
        let text = self.text.get().as_ref();
        let dirty = self.text.is_dirty();
        let tl = text_limits(limits, &style[i]);
        let key = MeasureKey::new(cx, tl.max_w, tl.max_h, &style[i]);
        #[cfg(feature = "alloc")]
        let fit = &mut self.fit;
        let content = self.measure.get_or(key, dirty, || {
            let (size, _cut) = measure_label(cx, text, &style[i], tl.max_w);
            #[cfg(feature = "alloc")]
            {
                *fit = _cut;
            }
            size
        });
        self.text.clear_dirty();
        let pad = style[i].padding;
        let boxed = Size { w: content.w + pad.horizontal(), h: content.h + pad.vertical() };
        fulgurite::ops::settle(st, i, limits, boxed, &style[i])
    }

    fulgurite::observe_items! {
    /// Measure without touching the memo — see [`Node::probe`]. The
    /// dirty bit is left alone too: a probe is a question, not a frame.
    fn probe(
        &mut self,
        cx: &mut LayoutCx,
        limits: Constraints,
        style: &[Style],
        st: &mut [NodeState],
        i: usize,
    ) -> Size {
        // The same measurement `layout` makes — size, weight, padding —
        // or the audit compares the frame against a different label.
        // Until 2026-09-03 this measured at 16 px regular with no
        // padding, so a probe of the tally's 76 px value asked for a
        // box a fifth its size.
        let text = self.text.get().as_ref();
        let (content, _cut) = measure_label(cx, text, &style[i], text_room(limits, &style[i]));
        let pad = style[i].padding;
        let boxed = Size { w: content.w + pad.horizontal(), h: content.h + pad.vertical() };
        fulgurite::ops::settle(st, i, limits, boxed, &style[i])
    }
    }
    fn paint(&self, st: &[NodeState], i: usize, out: &mut dyn Painter) {
        self.paint_ground(st, i, out);
        self.paint_run(st, i, out, st[i].text_look);
    }
    fulgurite::leaf_common!(Label<S>, 0);

    fulgurite::a11y_items! {
    fn observe(
        &self,
        _st: &[NodeState],
        _i: usize,
        _id: u64,
        node: &mut fulgurite::observe::accesskit::Node,
        _extra: &mut fulgurite::observe::ObsVec<(fulgurite::observe::accesskit::NodeId, fulgurite::observe::accesskit::Node)>,
    ) {
        node.set_role(fulgurite::observe::accesskit::Role::Label);
        node.set_value(self.text.get().as_ref());
    }
    }
}

/// Fixed-size box: the rigid leaf (§2's relayout boundary, const-known).
pub struct Fixed {
    pub w: f32,
    pub h: f32,
}

impl Default for Fixed {
    fn default() -> Self {
        Fixed { w: 24.0, h: 24.0 }
    }
}

impl Widget for Fixed {
    const ARENA_NAMES: fulgurite::widget::ArenaNames = fulgurite::widget::ArenaNames::NONE;
    const NODE_COUNT: usize = 1;
    const DEPTH: usize = 1;
    const STACK: usize = ::fulgurite::desc::LEAF_STACK_BYTES;
    const IS_RIGID: bool = true;
    const SUB_TABLE: &'static [NodeDesc] = &[NodeDesc::new(0, NO_PARENT, 0, 0, NodeDesc::RIGID)];

    const KIND: &'static str = "fixed";

    const SEEDS: &'static [Seed] =
        &[Seed::new(Self::KIND, Self::type_defaults, fulgurite::style::Fields::of(&[
            fulgurite::style::Fields::WIDTH,
            fulgurite::style::Fields::HEIGHT,
            fulgurite::style::Fields::CURSOR,
            fulgurite::style::Fields::VISIBLE,
            fulgurite::style::Fields::COLOR,
        ]))];
}

impl Node for Fixed {
    fn layout(
        &mut self,
        _cx: &mut LayoutCx,
        limits: Constraints,
        style: &[Style],
        st: &mut [NodeState],
        i: usize,
    ) -> Size {
        let content = Size { w: self.w, h: self.h };
        fulgurite::ops::settle(st, i, limits, content, &style[i])
    }
    fn paint(&self, st: &[NodeState], i: usize, out: &mut dyn Painter) {
        out.rect(rect_of(&st[i]), st[i].fg);
    }
    fulgurite::leaf_common!(Fixed, NodeDesc::RIGID);

    fulgurite::a11y_items! {
    /// **Hidden from a reader on purpose** — M57/D7. It is layout, not
    /// content; published as a nameless `GenericContainer` it read as a
    /// control that says nothing, and the live accessibility sweep
    /// flagged every filler in the showcase's grid rows.
    fn observe(
        &self,
        _st: &[NodeState],
        _i: usize,
        _id: u64,
        node: &mut fulgurite::observe::accesskit::Node,
        _extra: &mut fulgurite::observe::ObsVec<(fulgurite::observe::accesskit::NodeId, fulgurite::observe::accesskit::Node)>,
    ) {
        node.set_hidden();
    }
    }
}

/// Fills whatever its parent hands it.
#[derive(Default)]
pub struct Spacer;

impl Widget for Spacer {
    const ARENA_NAMES: fulgurite::widget::ArenaNames = fulgurite::widget::ArenaNames::NONE;
    const NODE_COUNT: usize = 1;
    const DEPTH: usize = 1;
    const STACK: usize = ::fulgurite::desc::LEAF_STACK_BYTES;
    const IS_RIGID: bool = false;
    const SUB_TABLE: &'static [NodeDesc] = &[NodeDesc::new(0, NO_PARENT, 0, 0, 0)];

    const KIND: &'static str = "spacer";

    /// The one leaf that is filler rather than content.
    fn type_defaults() -> Style {
        Style { width: Length::FILL, height: Length::FILL, ..Style::default() }
    }

    const SEEDS: &'static [Seed] =
        &[Seed::new(Self::KIND, Self::type_defaults, fulgurite::style::Fields::of(&[
            fulgurite::style::Fields::WIDTH,
            fulgurite::style::Fields::HEIGHT,
            fulgurite::style::Fields::VISIBLE,
        ]))
        // Paints nothing, so an opacity on it does nothing (M63/T63.4).
        .unfaded()];
}

impl Node for Spacer {
    fn layout(
        &mut self,
        _cx: &mut LayoutCx,
        limits: Constraints,
        style: &[Style],
        st: &mut [NodeState],
        i: usize,
    ) -> Size {
        // A spacer is filler by default; its style says so, and
        // `resolve_self` turns that into "take the whole limit".
        fulgurite::ops::settle(st, i, limits, Size::default(), &style[i])
    }
    fn paint(&self, _st: &[NodeState], _i: usize, _out: &mut dyn Painter) {
        // A spacer is empty space; it draws nothing.
    }

    // `nohit`: a spacer is not a click target.
    // Hit testing follows painting — you cannot click what was never
    // drawn. A row or a column hides the difference, because its
    // children cannot overlap and claiming a transparent gap only ever
    // returns the parent. A `stack` does not: a `Spacer` at `FILL` in a
    // layer above the content is invisible, covers the whole window,
    // and is hit *first* because a stack walks its children in reverse.
    // It swallowed every click and every wheel event in
    // `examples/glass` (found 2026-09-11).
    fulgurite::leaf_common!(Spacer, 0, nohit);

    fulgurite::a11y_items! {
    /// **Hidden from a reader on purpose** — M57/D7. It is layout, not
    /// content; published as a nameless `GenericContainer` it read as a
    /// control that says nothing, and the live accessibility sweep
    /// flagged every filler in the showcase's grid rows.
    fn observe(
        &self,
        _st: &[NodeState],
        _i: usize,
        _id: u64,
        node: &mut fulgurite::observe::accesskit::Node,
        _extra: &mut fulgurite::observe::ObsVec<(fulgurite::observe::accesskit::NodeId, fulgurite::observe::accesskit::Node)>,
    ) {
        node.set_hidden();
    }
    }
}

/// A clickable leaf. `on_click` is a plain `fn` pointer, never a closure:
/// it cannot capture, so the new build's boot re-supplies it across a hot
/// reload
/// (`docs/events-decision.md`). Payload a closure would have captured
/// arrives in [`EventCtx`] — notably `ctx.row` inside a repeater.
///
/// **The wiring convention** (M92/T92.99, R-g-api-11), which every widget
/// in this crate that runs application code follows: a handler is a
/// public field named `on_` and the event, of type
/// `Option<fn(&mut S, &EventCtx)>`, and `None` until the application
/// assigns it. `Default` therefore says what it means: a control nobody
/// wired has no handler, its press is nobody's, and the agent's lint
/// reports it (`W1014`) rather than leaving it to look present and do
/// nothing. No constructor takes a handler, and there is no placeholder
/// function to compare against.
pub struct Button<S: 'static, T: TextStorage = &'static str, const ROW: bool = false> {
    pub label: T,
    /// Run on activation: a click, Enter or Space. `None` until wired.
    pub on_click: Option<fn(&mut S, &EventCtx)>,
    /// The label's measured box and what it was measured under. `label`
    /// is a plain field, not a `Dirty<_>`, so the key carries a content
    /// hash instead of a dirty bit — a few bytes per frame against a
    /// shaping call that allocates. Until 2026-09-03 a button never
    /// measured at all: width was `0.62 em × chars`, the text box was
    /// `font_size` tall, and every label sat 4 px low
    /// (`docs/results-frame-cost.md`).
    ///
    /// Keyed on a [`MeasureKey`] and a hash of the label's bytes
    /// (`fulgurite::display::hash_bytes`; until M46/T46.1 a linear
    /// fold, on which `"x"` and `"\0x"` shared a width). The hash stands
    /// in for the dirty bit a `Label` has and a `Button` does not. This was a private `ButtonKey` holding the same three fields
    /// the label's memo left out, so the right key and the wrong one sat
    /// in the same file until M26/T26.3 gave both widgets the one type.
    measured: fulgurite::text::FoldedText,
    /// **Its dynamic classes** — M64/T64.8, as `Label`'s.
    #[cfg(feature = "std")]
    pub classes: fulgurite::style::Classes,
    /// **A name that is not the text it shows** (M94/T94.20,
    /// R-h-close-34): a `Select`'s trigger shows the chosen option, and a
    /// reader must hear what is being chosen. Empty by default, when the
    /// label is the name; set, it is the name and the label is the value.
    /// Zero-sized without the core's `a11y`; written by
    /// [`Button::set_name`].
    name: fulgurite::widget::SpokenName,
}

impl<S, T: TextStorage, const ROW: bool> Default for Button<S, T, ROW> {
    fn default() -> Self {
        Button {
            label: T::default(),
            on_click: None,
            measured: fulgurite::text::FoldedText::new(),
            #[cfg(feature = "std")]
            classes: fulgurite::style::Classes::NONE,
            name: fulgurite::widget::SpokenName::NONE,
        }
    }
}

/// M64/T64.8: a `Label` carries dynamic classes.
#[cfg(feature = "std")]
impl<S: TextStorage> fulgurite::style::HasClasses for Label<S> {}

/// M64/T64.8: a `Button` carries dynamic classes.
#[cfg(feature = "std")]
impl<S: 'static, T: TextStorage, const ROW: bool> fulgurite::style::HasClasses for Button<S, T, ROW> {}

impl<S: 'static, T: TextStorage, const ROW: bool> Button<S, T, ROW> {
    /// Name this button for a screen reader when the text it shows is
    /// not its name (M94/T94.20, R-h-close-34): the name is announced and
    /// the text published as the value. A no-op in a build without
    /// `a11y`, which carries no name.
    pub fn set_name(&mut self, name: &'static str) {
        self.name = fulgurite::widget::SpokenName::new(name);
    }

    /// The width a label is measured in: the box less its padding
    /// ([`text_room`], R-h-widgets-4), or for a menu row, which reads no
    /// padding (`SEEDS`, R-h-close-2), the whole box. Measured less a
    /// padding nothing declares, a row's long label wrapped earlier than
    /// its box and `W1010` called the rule that did it unread
    /// (R-h-close-29).
    fn label_room(limits: Constraints, style: &Style) -> f32 {
        if ROW {
            text_room(limits, &Style { padding: fulgurite::style::Edges::ZERO, ..*style })
        } else {
            text_room(limits, style)
        }
    }
}

impl<S: 'static, T: TextStorage, const ROW: bool> Widget for Button<S, T, ROW> {
    const ARENA_NAMES: fulgurite::widget::ArenaNames = fulgurite::widget::ArenaNames::NONE;
    const NODE_COUNT: usize = 1;
    const DEPTH: usize = 1;
    const STACK: usize = ::fulgurite::desc::LEAF_STACK_BYTES;
    const IS_RIGID: bool = false;
    const SUB_TABLE: &'static [NodeDesc] =
        &[NodeDesc::new(0, NO_PARENT, 0, 0, NodeDesc::FOCUSABLE)];

    /// `ROW` is a **menu row** — `Select`'s — M57/C1. The same control,
    /// with its own kind and look: full width, flat, a hover tint over the
    /// menu's own colour. The showcase had to style menu rows with a
    /// `Kind("button")` rule, which also reached every button it did not
    /// name field by field — and set `hover_dim(0.0)` on all of them, so
    /// no demo button showed hover (`docs/widget-audit.md`, Button). A row
    /// with its own kind is styled by its widget, and a sheet that wants
    /// to restyle rows says `Kind("selectrow")`.
    const KIND: &'static str = if ROW { "selectrow" } else { "button" };

    fn type_defaults() -> Style {
        if ROW {
            return Style {
                // The whole row: the repeater's row extent is the height.
                width: fulgurite::style::Length::FILL,
                height: fulgurite::style::Length::FILL,
                // No padding (R-h-close-29): a row reads none (`SEEDS`),
                // and the `left 14, right 10` it kept was read by nothing.
                pressed_dim: 0.18,
                hover_dim: 0.08,
                cursor: fulgurite::style::Cursor::Pointer,
                background: Color(255, 255, 255, 255),
                color: Color(15, 23, 42, 255),
                font_size: 14.0,
                text_flow: BUTTON_FLOW,
                ..Style::default()
            };
        }
        Style {
            padding: fulgurite::style::Edges { left: 14.0, right: 14.0, top: 9.0, bottom: 9.0 },
            // A control that does not change while held reads as broken,
            // and it is the one GUI-theory check `scripts/ui_check.py`
            // could not make before C6.
            pressed_dim: 0.18,
            // 0.12, not 0.07 (M57/B10): at least 1.2:1 against the rest
            // shade on the lightest body and on the accent, where 0.07
            // was a hover nobody could see.
            hover_dim: 0.12,
            // A hand over something clickable (T14.6).
            cursor: fulgurite::style::Cursor::Pointer,
            background: Color(226, 232, 240, 255),
            color: Color(15, 23, 42, 255),
            radius: 8.0,
            text_flow: BUTTON_FLOW,
            ..Style::default()
        }
    }

    /// **A menu row reads no `padding`** (measured, `tests/style_reads.rs`,
    /// M94/T94.12, R-h-close-2): it fills its row on both axes and centres
    /// its label in the box, so the inset moves nothing, and a
    /// `selectrow { padding: .. }` rule is reported by `W1010`. A button
    /// shrinks to its label plus its padding, so it reads it.
    const SEEDS: &'static [Seed] =
        &[Seed::new(Self::KIND, Self::type_defaults, fulgurite::style::Fields::of(&[
            fulgurite::style::Fields::WIDTH,
            fulgurite::style::Fields::HEIGHT,
            if ROW { fulgurite::style::Fields::NONE } else { fulgurite::style::Fields::PADDING },
            fulgurite::style::Fields::CURSOR,
            fulgurite::style::Fields::FOCUS_RING,
            fulgurite::style::Fields::VISIBLE,
            fulgurite::style::Fields::COLOR,
            fulgurite::style::Fields::BACKGROUND,
            fulgurite::style::Fields::BORDER,
            fulgurite::style::Fields::BACKGROUND_FILL,
            fulgurite::style::Fields::RADIUS,
            fulgurite::style::Fields::FONT_SIZE,
            fulgurite::style::Fields::FONT_WEIGHT,
            fulgurite::style::Fields::PRESSED_DIM,
            fulgurite::style::Fields::HOVER_DIM,
            fulgurite::style::Fields::TRANSITION,
        ]).union(LABEL_ALIGN))
        // A row sits on its menu's raised panel; a button on the page.
        .with_roles(fulgurite::style::SeedRoles::NONE.color(fulgurite::style::Role::Text).background(
            if ROW { fulgurite::style::Role::Raised } else { fulgurite::style::Role::Surface },
        ))];
}

impl<S: 'static, T: TextStorage, const ROW: bool> Node for Button<S, T, ROW> {
    /// Its dynamic classes (M64/T64.8), the only state a button answers.
    #[cfg(feature = "std")]
    fn style_state(&self) -> fulgurite::style::StateSet {
        self.classes.state()
    }

    fn layout(
        &mut self,
        cx: &mut LayoutCx,
        limits: Constraints,
        style: &[Style],
        st: &mut [NodeState],
        i: usize,
    ) -> Size {
        let label = self.label.as_ref();
        let px = style[i].font_size;
        let weight = style[i].font_weight;
        // In the offer less the padding, where `paint` centres it
        // (R-h-widgets-4, `Toast`'s sibling): measured at the whole offer,
        // a label that wraps started inside the left padding.
        let room = Self::label_room(limits, &style[i]);
        let key = MeasureKey::new(cx, room, limits.max_h, &style[i]);
        // The fold stands in for the dirty bit a `Label` has and a
        // `Button` does not — in `FoldedText` since M26/T26.8, because
        // `Badge` and `Chip` needed the same thing and had none.
        let text = self.measured.get_or(key, label, || {
            cx.text.measure_weighted(label, px, weight, room)
        });
        let pad = style[i].padding;
        let content = Size { w: text.w + pad.horizontal(), h: text.h + pad.vertical() };
        fulgurite::ops::settle(st, i, limits, content, &style[i])
    }
    fn paint(&self, st: &[NodeState], i: usize, out: &mut dyn Painter) {
        // **A zero-area button draws nothing** — M91, R-close-3. The label
        // below is drawn at its *measured* size, not the box's, so a
        // button styled `visible: false` (0x0, `ops::hide_subtree`'s
        // contract: "a zero-area node paints nothing a renderer can see")
        // still painted its label at its position.
        if st[i].size.w <= 0.0 || st[i].size.h <= 0.0 {
            return;
        }
        let r = rect_of(&st[i]);
        fill(st, i, out);
        out.rounded_rect(r, st[i].bg, st[i].radius);
        border(st, i, out);
        // Centre the *measured* line box in the button. The line box,
        // not the ink: that is what every toolkit centres, and it puts
        // capitals a hair below centre in faces with a deep descent
        // (Noto Sans: 0.03 em) — the same hair a browser leaves.
        //
        // **The rect ends at the content box** (M100/T100.2, R-o-close-8):
        // a renderer lays a run out in its rect, and `layout` measured and
        // wrapped the label in the padded room, so the rect reaching the
        // box's edge let a long label re-wrap wider and ink the right
        // padding. At least the measured width, so a centred line never
        // re-wraps narrower. A menu row reads no padding (it fills its box
        // and centres its label, R-h-close-2), so its room is the box.
        let text = self.measured.size();
        let y = r[1] + ((r[3] - r[1]) - text.h).max(0.0) / 2.0;
        // **`text-align`** (M104/T104.3, #1), where the build keeps one
        // (`HONOURS_TEXT_ALIGN`, `rich-style`; a firmware folds this away):
        // `Start` and `End` place each line in the content box, as a
        // `Label`'s run does; `Center`, the type's default, keeps the
        // measured line box centred in the whole box below, byte for byte.
        // Only the alignment: the seed declares no decoration.
        if fulgurite::ops::HONOURS_TEXT_ALIGN {
            let align = st[i].text_look.align();
            if align != fulgurite::style::TextAlign::Center {
                let (pl, pr) = if ROW { (0.0, 0.0) } else { (st[i].pad.0, st[i].pad.2) };
                let (left, right) = (r[0] + pl, r[2] - pr);
                out.text_run(
                    [left, y, right.max(left + text.w), y + text.h],
                    self.label.as_ref(),
                    st[i].font_size,
                    st[i].font_weight,
                    0,
                    fulgurite::style::TextLook::from_align(align),
                    st[i].fg,
                );
                return;
            }
        }
        let x = r[0] + ((r[2] - r[0]) - text.w).max(0.0) / 2.0;
        out.text_weighted(
            [x, y, (x + text.w).max(r[2] - if ROW { 0.0 } else { st[i].pad.2 }), y + text.h],
            self.label.as_ref(),
            st[i].font_size,
            st[i].font_weight,
            st[i].fg,
        );
    }
    fulgurite::observe_items! {
    /// Measure without touching the memo — see [`Node::probe`].
    fn probe(
        &mut self,
        cx: &mut LayoutCx,
        limits: Constraints,
        style: &[Style],
        st: &mut [NodeState],
        i: usize,
    ) -> Size {
        let text = cx.text.measure_weighted(
            self.label.as_ref(),
            style[i].font_size,
            style[i].font_weight,
            Self::label_room(limits, &style[i]),
        );
        let pad = style[i].padding;
        let content = Size { w: text.w + pad.horizontal(), h: text.h + pad.vertical() };
        fulgurite::ops::settle(st, i, limits, content, &style[i])
    }
    }
    fulgurite::leaf_common!(Button<S, T, ROW>, NodeDesc::FOCUSABLE);

    fulgurite::observe_items! {
    /// Whether nobody wired it, for `W1014` (M92/T92.99).
    fn stats(&self, out: &mut fulgurite::desc::NodeStats) {
        out.unwired = self.on_click.is_none().then_some("on_click");
    }
    }

    fulgurite::a11y_items! {
    fn observe(
        &self,
        _st: &[NodeState],
        _i: usize,
        _id: u64,
        node: &mut fulgurite::observe::accesskit::Node,
        _extra: &mut fulgurite::observe::ObsVec<(fulgurite::observe::accesskit::NodeId, fulgurite::observe::accesskit::Node)>,
    ) {
        node.set_role(fulgurite::observe::accesskit::Role::Button);
        // A name of its own, and the text it shows as the value (a
        // `Select`'s trigger, M94/T94.20); otherwise the text is the name.
        if self.name.get().is_empty() {
            node.set_label(self.label.as_ref());
        } else {
            node.set_label(self.name.get());
            node.set_value(self.label.as_ref());
        }
        // Only a wired button can be clicked (M92/T92.99): one with no
        // handler announces no action it would then ignore, as a `Chip`
        // with no `on_click` never did.
        if self.on_click.is_some() {
            node.add_action(fulgurite::observe::accesskit::Action::Click);
        }
    }
    }
}

macro_rules! no_handlers {
    (Label<S2>) => {
        impl<S, S2: TextStorage> Handlers<S> for Label<S2> {
            fn handler(&self, _sel: NodeSel) -> Option<fn(&mut S, &EventCtx)> {
                None
            }
        }
    };
    ($ty:ty) => {
        impl<S> Handlers<S> for $ty {
            fn handler(&self, _sel: NodeSel) -> Option<fn(&mut S, &EventCtx)> {
                None
            }
        }
    };
}

no_handlers!(Label<S2>);
no_handlers!(Fixed);
no_handlers!(Spacer);

/// Only for its *own* state type — a `Button<A>` inside a `B`-rooted
/// tree fails to satisfy the derive's `Handlers<S>` bound, which is the
/// compile-time form of the old dispatch safety contract.
impl<S: 'static, T: TextStorage, const ROW: bool> Handlers<S> for Button<S, T, ROW> {
    fn handler(&self, _sel: NodeSel) -> Option<fn(&mut S, &EventCtx)> {
        self.on_click
    }
}
