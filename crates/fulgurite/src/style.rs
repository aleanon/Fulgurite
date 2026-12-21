//! Computed style, in a parallel array — plan M1
//! (`docs/layout-and-storage-decisions.md` §3).
//!
//! Style lives *beside* the tree, not inside the widgets: a
//! `[Style; NODE_COUNT]` keyed by node index, exactly like `NodeState`.
//! Widgets stay small (style on every widget would make
//! `size_of::<Label>()` explode and turn §3's "values in the fields"
//! into "everything in the fields"), allocation stays at zero, and the
//! existing change journal diffs it for free.
//!
//! Computed style is *derived*: it is recomputed by the cascade, never
//! migrated across a hot reload.

// `alloc`, not the std prelude: this crate is `no_std` when the
// `std` feature is off (M13/T13.1), and absent entirely without the
// `alloc` feature (T13.4).
#[cfg(feature = "alloc")]
// The cascade witness (debug + alloc) and `SheetBuf` (M62/T62.7a) use it.
use alloc::vec::Vec;

use crate::desc::NodeDesc;

/// How a node claims space along one axis — iced's model, which needs no
/// iteration to resolve (`docs/layout-and-storage-decisions.md` §2).
///
/// **8 B**, set by `Fixed(f32)`; `Style` carries two, so a wider variant
/// would grow every node (`tests/cursor.rs`, `a_length_is_eight_bytes`).
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub enum Length {
    /// Exactly this many pixels.
    Fixed(f32),
    /// The node's own content size.
    #[default]
    Shrink,
    /// Share the remainder with other fills, in this ratio.
    /// `Fill` is `FillPortion(1)`.
    FillPortion(u16),
    /// Its content size, **at most** its share of the remainder in this
    /// ratio — M85/T85.1 (`docs/plan-layout-input.md`). A derived row or
    /// column counts the share over its `Flexible` and `FillPortion`
    /// children together and lays a `Flexible` child out once under that
    /// maximum, so it ends at `min(content, share)`.
    ///
    /// **What it leaves goes to the `FillPortion` children, never to
    /// another `Flexible`**, so every child is still laid out exactly
    /// once: `[Flexible(1) 80 px, FILL]` in 300 px reads 80/220, and
    /// `[Flexible(1) 80 px, Flexible(1) 400 px]` reads 80/150 where CSS's
    /// freeze loop would give the second 220
    /// (`docs/layout-and-storage-decisions.md` §2,
    /// `crates/fulgurite/tests/flexible.rs`). On the cross axis, and in
    /// a stack, wrap or grid — which divide nothing — it resolves as
    /// `Shrink`. `.lss` spells it `flexible` and `flexible(n)`.
    Flexible(u16),
}

impl Length {
    pub const FILL: Length = Length::FillPortion(1);

    #[inline]
    pub fn portion(&self) -> u16 {
        match self {
            Length::FillPortion(k) => *k,
            _ => 0,
        }
    }

    #[inline]
    pub fn is_fill(&self) -> bool {
        matches!(self, Length::FillPortion(_))
    }

    /// A `Flexible` length — M85/T85.1.
    #[inline]
    pub fn is_flexible(&self) -> bool {
        matches!(self, Length::Flexible(_))
    }

    /// A `Flexible` length's ratio; 0 for every other case, as
    /// [`Length::portion`] is for a non-fill.
    #[inline]
    pub fn flex_portion(&self) -> u16 {
        match self {
            Length::Flexible(k) => *k,
            _ => 0,
        }
    }
}

/// Per-side lengths, for padding.
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct Edges {
    pub left: f32,
    pub right: f32,
    pub top: f32,
    pub bottom: f32,
}

impl Edges {
    pub const ZERO: Edges = Edges { left: 0.0, right: 0.0, top: 0.0, bottom: 0.0 };

    pub const fn all(v: f32) -> Edges {
        Edges { left: v, right: v, top: v, bottom: v }
    }

    #[inline]
    pub fn horizontal(&self) -> f32 {
        self.left + self.right
    }

    #[inline]
    pub fn vertical(&self) -> f32 {
        self.top + self.bottom
    }
}

/// A node's size limits and aspect ratio — M63/T63.1
/// (`docs/plan-style-capabilities.md` §2.3, §8.3 item 14).
///
/// **They clamp the node's own box everywhere a box is decided**:
/// [`crate::ops::within_own_size`], which turns them into the limits the
/// content is offered, [`crate::ops::resolve_self`], which resolves the
/// box from the content, and the derive's cross-`Fill` stretch in `place`.
/// A clamp in `resolve_self` alone gives a `max-width` row's `Fill` child
/// the whole offer, which is M56's `Fixed` defect again; one the stretch
/// ignores is undone by `place` (`crates/fulgurite/tests/size_limits.rs`).
///
/// - **The offer's maximum wins over every limit, a limit's maximum over
///   the offer's minimum, and a minimum over a maximum**: a node is never
///   wider than its parent offers, a `max-height` `Fill` child of a column
///   stops at its maximum inside its tight share, and a `min_w` above
///   `max_w` raises the maximum to it, as CSS's `min-width` beats
///   `max-width`. A limit beats the node's own `Length`: `Fixed(300)`
///   under `max_w: 200` is 200 wide.
/// - **The ratio fills in an axis the node leaves to its content**: with
///   one axis `Shrink` or `Flexible` and the other decided (`Fixed`,
///   `Fill` under a finite offer, or a tight offer), the open axis is the
///   decided one through the ratio; with both open, the height follows the
///   width, as in CSS. With neither open it is ignored. When a limit cuts
///   the derived axis, the other follows it, so the ratio holds whenever a
///   box inside both axes' limits has it.
///
/// **Honoured only with the core's `rich-style` feature**, which `std`
/// implies ([`crate::ops::HONOURS_LIMITS`]): the no_std firmware stores a
/// limit and applies none, because the code that honours them cost
/// the interactive firmware 1,950 B against K4's 550
/// (`docs/plan-style-capabilities.md` T63.1).
///
/// **Compact, because `Style` is per node** (K63.1, §8.2 item 7): whole
/// logical px as `u16`, with `0` meaning **no limit** for all four —
/// `min_w: 0` is no minimum, which is the same thing, and a zero maximum
/// is spelled `width: 0px` (`.lss` refuses `max-width: 0px`). The ratio is
/// `width : height` as two whole numbers up to 255, `[0, 0]` for none, so
/// `16 / 9` is exact. Set through [`Patch::min_width`] and its siblings,
/// which round to whole px, and [`Patch::aspect_ratio`]; read through
/// [`Limits::min_w`] and its siblings. Judged by the
/// sheet lint as a width or a height ([`Patch::fields`]).
///
/// **The fields are private so the mask cannot lie.** Every write goes
/// through [`Limits::with`] or [`Limits::with_ratio`], which keep a
/// one-byte mask of the limits present, so [`Limits::is_none`] — asked of
/// every node in every layout — is one byte compare. The first build
/// tested the ten bytes themselves, which compiled to an eight-byte vector
/// load, two shuffles and two ORs per node; the mask is the byte that grew
/// `Style` 92 → 96 B (12 B for this type with its pad; `tests/cursor.rs`).
/// `docs/plan-style-capabilities.md` T63.1 has the counters.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct Limits {
    min_w: u16,
    max_w: u16,
    min_h: u16,
    max_h: u16,
    /// `width : height`; a zero in either is no ratio.
    ratio: [u8; 2],
    /// Which of the five are present, as [`Patch::MIN_WIDTH`] and its
    /// siblings: kept by every write, so [`Limits::is_none`] is one byte.
    set: u8,
}

impl Limits {
    /// No limit and no ratio: what every node has by default.
    pub const NONE: Limits = Limits { min_w: 0, max_w: 0, min_h: 0, max_h: 0, ratio: [0, 0], set: 0 };

    /// Whether this is [`Limits::NONE`]: **one byte compare** (the mask),
    /// because it is asked of every node in every layout.
    #[inline(always)]
    pub const fn is_none(&self) -> bool {
        self.set == 0
    }

    /// The minimum width in whole px, `0` for none.
    pub const fn min_w(&self) -> u16 {
        self.min_w
    }
    /// The maximum width, `0` for none.
    pub const fn max_w(&self) -> u16 {
        self.max_w
    }
    /// The minimum height, `0` for none.
    pub const fn min_h(&self) -> u16 {
        self.min_h
    }
    /// The maximum height, `0` for none.
    pub const fn max_h(&self) -> u16 {
        self.max_h
    }
    /// The ratio as `[w, h]`, `[0, 0]` for none.
    pub const fn ratio(&self) -> [u8; 2] {
        self.ratio
    }

    /// These limits with the one `bit` names ([`Patch::MIN_WIDTH`],
    /// [`Patch::MAX_WIDTH`], [`Patch::MIN_HEIGHT`], [`Patch::MAX_HEIGHT`])
    /// set to `v` whole px, `0` for none.
    pub const fn with(mut self, bit: u8, v: u16) -> Limits {
        match bit {
            Patch::MIN_WIDTH => self.min_w = v,
            Patch::MAX_WIDTH => self.max_w = v,
            Patch::MIN_HEIGHT => self.min_h = v,
            Patch::MAX_HEIGHT => self.max_h = v,
            _ => return self,
        }
        self.set = if v != 0 { self.set | bit } else { self.set & !bit };
        self
    }

    /// These limits with the ratio `[w, h]` ([`Limits::ratio_of`]); a zero
    /// in either is no ratio.
    pub const fn with_ratio(mut self, r: [u8; 2]) -> Limits {
        let on = r[0] != 0 && r[1] != 0;
        self.ratio = if on { r } else { [0, 0] };
        self.set = if on { self.set | Patch::ASPECT_RATIO } else { self.set & !Patch::ASPECT_RATIO };
        self
    }

    /// A length in px as a limit: whole px, saturating at 65,535, with a
    /// negative value or a NaN as `0`, no limit. `as` saturates and maps NaN
    /// to 0, which is exactly the rule.
    pub const fn px(v: f32) -> u16 {
        (v + 0.5) as u16
    }

    /// A ratio as `[w, h]`: the nearest fraction of two whole numbers up to
    /// 255, the smallest denominator on a tie, so `16.0 / 9.0` is `[16, 9]`
    /// and `1.5` is `[3, 2]`. Not finite, or not above zero, is `[0, 0]`,
    /// no ratio. Evaluated once per rule, when the sheet is built (at
    /// compile time for a `const` sheet), never per node.
    pub const fn ratio_of(r: f32) -> [u8; 2] {
        if !(r.is_finite() && r > 0.0) {
            return [0, 0];
        }
        let mut best = [0u8, 0u8];
        let mut err = f32::INFINITY;
        let mut den = 1u32;
        while den <= 255 {
            let n = r * den as f32 + 0.5;
            let num = if n < 1.0 { 1 } else if n > 255.0 { 255 } else { n as u32 };
            let e = num as f32 / den as f32 - r;
            let e = if e < 0.0 { -e } else { e };
            if e < err {
                err = e;
                best = [num as u8, den as u8];
            }
            den += 1;
        }
        best
    }
}

/// Eight of a [`Patch`]'s lengths and ratios, each present or not —
/// M64/T64.1 (`docs/plan-lss-parity.md`): `spacing`, `radius`,
/// `font_size`, `font_weight`, `shadow`, `pressed_dim`, `hover_dim` and
/// `line_height`.
///
/// **Bare `f32`s under one presence byte rather than eight
/// `Option<f32>`s**, which took 8 B each: the shape [`Limits`] and
/// [`Patch::padding_sides`] already have, and the bytes M64's
/// properties need (`docs/results-lss-parity.md` §6 has `Patch`'s size
/// before and after). An unset value is `0.0` and is never applied.
///
/// **The fields are private so the mask cannot lie**, as [`Limits`]'
/// are: the only writes are [`Patch::spacing`] and its siblings, each of
/// which stores its value and sets its own bit, and the reads are
/// [`Scalars::spacing`] and its siblings, which answer `None` for an
/// unset value. `tests/patch_setters.rs` holds every setter to its own
/// field and its own bit.
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct Scalars {
    /// In bit order: spacing, radius, font size, font weight, shadow,
    /// pressed dim, hover dim, line height.
    v: [f32; 8],
    /// Which of the eight are present, one bit each.
    set: u8,
    /// **The layout bytes M64 sets** — M64/T64.9, in what were `Scalars`'
    /// three bytes of tail padding, because `Patch` had no other byte left
    /// (`docs/results-lss-parity.md` §6, §14): the justify plus one in bits
    /// 0–2, (M64/T64.10) the `align-self` [`Align`] plus one in bits 3–5,
    /// and (M64/T64.11) the [`Overflow`] plus one in bits 6–7, each `0`
    /// unset. Under `rich-style` only, as [`Style::arrange`] is.
    #[cfg(feature = "rich-style")]
    layout: u8,
    /// [`Patch::line_gap`]'s stored [`LineGap`] byte, `0` unset (a
    /// patch cannot set "as `spacing`", which is every node's default).
    #[cfg(feature = "rich-style")]
    line_gap: u8,
    /// [`Patch::text_decoration`]'s [`TextDecoration`] plus one, `0` unset
    /// — M64/T64.12, in `Scalars`' last byte of padding (`Patch` stays
    /// 140 B, `docs/results-lss-parity.md` §17).
    #[cfg(feature = "rich-style")]
    decoration: u8,
}

impl Scalars {
    /// Nothing set: a [`Patch::new`]'s.
    pub const NONE: Scalars = Scalars {
        v: [0.0; 8],
        set: 0,
        #[cfg(feature = "rich-style")]
        layout: 0,
        #[cfg(feature = "rich-style")]
        line_gap: 0,
        #[cfg(feature = "rich-style")]
        decoration: 0,
    };

    #[cfg(feature = "rich-style")]
    const LAYOUT_JUSTIFY: u8 = 0b111;
    #[cfg(feature = "rich-style")]
    const LAYOUT_ALIGN_SELF: u8 = 0b111 << 3;
    #[cfg(feature = "rich-style")]
    const LAYOUT_OVERFLOW: u8 = 0b11 << 6;

    /// [`Patch::box_overflow`]'s value, if the patch sets one; never in a
    /// build without `rich-style`.
    #[inline(always)]
    pub const fn box_overflow(&self) -> Option<Overflow> {
        #[cfg(feature = "rich-style")]
        {
            match (self.layout & Scalars::LAYOUT_OVERFLOW) >> 6 {
                1 => Some(Overflow::Visible),
                2 => Some(Overflow::Clip),
                _ => None,
            }
        }
        #[cfg(not(feature = "rich-style"))]
        {
            None
        }
    }

    /// [`Patch::align_self`]'s value, if the patch sets one; never in a
    /// build without `rich-style`.
    #[inline(always)]
    pub const fn align_self(&self) -> Option<Align> {
        #[cfg(feature = "rich-style")]
        {
            align_of_bits((self.layout & Scalars::LAYOUT_ALIGN_SELF) >> 3)
        }
        #[cfg(not(feature = "rich-style"))]
        {
            None
        }
    }

    /// [`Patch::justify`]'s value, if the patch sets one; never in a build
    /// without `rich-style`.
    #[inline(always)]
    pub const fn justify(&self) -> Option<Justify> {
        #[cfg(feature = "rich-style")]
        {
            match self.layout & Scalars::LAYOUT_JUSTIFY {
                0 => None,
                b => Some(Justify::from_bits(b - 1)),
            }
        }
        #[cfg(not(feature = "rich-style"))]
        {
            None
        }
    }

    /// [`Patch::text_decoration`]'s value, if the patch sets one; never in
    /// a build without `rich-style`.
    #[inline(always)]
    pub const fn text_decoration(&self) -> Option<TextDecoration> {
        #[cfg(feature = "rich-style")]
        {
            match self.decoration {
                1 => Some(TextDecoration::None),
                2 => Some(TextDecoration::Underline),
                3 => Some(TextDecoration::LineThrough),
                _ => None,
            }
        }
        #[cfg(not(feature = "rich-style"))]
        {
            None
        }
    }

    /// [`Patch::line_gap`]'s value, if the patch sets one; never in a build
    /// without `rich-style`.
    #[inline(always)]
    pub const fn line_gap(&self) -> Option<LineGap> {
        #[cfg(feature = "rich-style")]
        {
            match self.line_gap {
                0 => None,
                b => Some(LineGap::from_stored(b)),
            }
        }
        #[cfg(not(feature = "rich-style"))]
        {
            None
        }
    }

    const SPACING: u8 = 1 << 0;
    const RADIUS: u8 = 1 << 1;
    const FONT_SIZE: u8 = 1 << 2;
    const FONT_WEIGHT: u8 = 1 << 3;
    const SHADOW: u8 = 1 << 4;
    const PRESSED_DIM: u8 = 1 << 5;
    const HOVER_DIM: u8 = 1 << 6;
    const LINE_HEIGHT: u8 = 1 << 7;

    /// `self` with `bit`'s value set to `x` — the one write.
    const fn with(mut self, bit: u8, x: f32) -> Scalars {
        self.v[bit.trailing_zeros() as usize] = x;
        self.set |= bit;
        self
    }

    /// `bit`'s value, if set.
    const fn get(&self, bit: u8) -> Option<f32> {
        if self.set & bit != 0 {
            Some(self.v[bit.trailing_zeros() as usize])
        } else {
            None
        }
    }

    /// [`Patch::spacing`]'s value, if the patch sets one.
    pub const fn spacing(&self) -> Option<f32> {
        self.get(Scalars::SPACING)
    }
    /// [`Patch::radius`]'s value.
    pub const fn radius(&self) -> Option<f32> {
        self.get(Scalars::RADIUS)
    }
    /// [`Patch::font_size`]'s value.
    pub const fn font_size(&self) -> Option<f32> {
        self.get(Scalars::FONT_SIZE)
    }
    /// [`Patch::font_weight`]'s value.
    pub const fn font_weight(&self) -> Option<f32> {
        self.get(Scalars::FONT_WEIGHT)
    }
    /// [`Patch::shadow`]'s spread.
    pub const fn shadow(&self) -> Option<f32> {
        self.get(Scalars::SHADOW)
    }
    /// [`Patch::pressed_dim`]'s value.
    pub const fn pressed_dim(&self) -> Option<f32> {
        self.get(Scalars::PRESSED_DIM)
    }
    /// [`Patch::hover_dim`]'s value.
    pub const fn hover_dim(&self) -> Option<f32> {
        self.get(Scalars::HOVER_DIM)
    }
    /// [`Patch::line_height`]'s ratio **as the rule wrote it** (`1.5`), not
    /// [`Style::line_height`]'s byte: the cascade rounds it to sixteenths.
    pub const fn line_height(&self) -> Option<f32> {
        self.get(Scalars::LINE_HEIGHT)
    }
}

/// The space a node's **parent** leaves around it — M63/T63.2
/// (`docs/plan-style-capabilities.md` §2.2, §8.3 item 15).
///
/// **Read by the parent's layout, never by the node's own.** A derived
/// `row`, `column`, `wrap` or `grid` offers a child its share less the
/// child's margin, counts the child's box plus its margin as what the
/// child takes, and places the child inset by its left and top margin; a
/// `stack` insets each child inside the box its children share. So the
/// margin is space in the parent, the child's own box is unchanged, and
/// **a child still lies inside its parent**: hit testing's one assumption
/// holds, and a click in a child's margin reaches the parent
/// (`crates/fulgurite/tests/margin.rs`).
///
/// - **Which containers honour it**: the five derived axes, and nothing
///   else. A hand-written container (`ScrollView`, `Glass`, a `Button`'s
///   label), an enum's active variant, `List`, `Dyn` and a `Repeat` row's
///   root lay their content out as before; a margin on a node *inside* a
///   row template, under a derived container, is honoured as anywhere.
///   Each derived seed declares [`Fields::MARGIN`], meaning "honours its
///   children's margins", and the sheet lint judges a margin rule by the
///   matched node's **parent**, so a margin under any other container is a
///   `W1010` finding ([`lint_sheet_deep`]).
/// - **A hidden child takes no margin**, as it takes no gap
///   ([`crate::ops::takes_space`]).
/// - **Non-negative**: a negative or non-finite margin from Rust becomes 0
///   and is reported as `W1012` ([`Patch::repairs`]); `.lss` refuses one
///   at build time.
///
/// **Honoured only with the core's opt-in `margin` feature**
/// ([`crate::ops::HONOURS_MARGIN`]), which `std` does not imply, because
/// K63.2 fired with it on by default (`docs/plan-style-capabilities.md`
/// T63.2). Without it a margin is stored and not applied, the derived seeds
/// do not declare the bit, and the lint reports a margin rule as doing
/// nothing.
///
/// **Compact, because `Style` is per node** (K63.1, §8.2 item 7): four
/// whole logical px of a byte each, left, right, top, bottom, so 4 B where
/// an [`Edges`] is 16. A value is rounded to whole px and saturates at 255
/// ([`Margin::px`]). [`Margin::is_none`] — asked of every child at every
/// site of every derived layout — is **one four-byte compare**: the sides
/// are packed in a `u32`, because as a `[u8; 4]` the compiler split the
/// test into four byte loads and three ORs it then reused for the sums, and
/// if-converted the work into the hot path, which cost `crossover`'s
/// `1k/static` +13% of its instructions (`docs/plan-style-capabilities.md`
/// T63.2). No mask byte is needed for the compare to be one instruction.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct Margin(u32);

impl Margin {
    /// No margin on any side: every node's default.
    pub const NONE: Margin = Margin(0);

    /// Whether every side is 0: **one four-byte compare**.
    #[inline(always)]
    pub const fn is_none(&self) -> bool {
        self.0 == 0
    }

    /// The left margin in whole px.
    pub const fn left(&self) -> u8 {
        self.0 as u8
    }
    /// The right margin.
    pub const fn right(&self) -> u8 {
        (self.0 >> 8) as u8
    }
    /// The top margin.
    pub const fn top(&self) -> u8 {
        (self.0 >> 16) as u8
    }
    /// The bottom margin.
    pub const fn bottom(&self) -> u8 {
        (self.0 >> 24) as u8
    }

    /// Left plus right, in px.
    #[inline]
    pub fn horizontal(&self) -> f32 {
        (self.left() as u16 + self.right() as u16) as f32
    }

    /// Top plus bottom, in px.
    #[inline]
    pub fn vertical(&self) -> f32 {
        (self.top() as u16 + self.bottom() as u16) as f32
    }

    /// This margin with the sides `bits` names ([`Patch::LEFT`],
    /// [`Patch::RIGHT`], [`Patch::TOP`], [`Patch::BOTTOM`]) taken from `e`,
    /// each through [`Margin::px`].
    pub const fn with(self, bits: u8, e: Edges) -> Margin {
        let mut v = self.0;
        let sides = [(Patch::LEFT, e.left, 0), (Patch::RIGHT, e.right, 8), (Patch::TOP, e.top, 16), (Patch::BOTTOM, e.bottom, 24)];
        let mut k = 0;
        while k < sides.len() {
            let (bit, x, at) = sides[k];
            if bits & bit != 0 {
                v = (v & !(0xff << at)) | ((Margin::px(x) as u32) << at);
            }
            k += 1;
        }
        Margin(v)
    }

    /// A length in px as a margin: whole px, saturating at 255, with a
    /// negative value or a NaN as 0. `as` saturates and maps NaN to 0, which
    /// is exactly the rule, so a repaired margin needs no repair pass.
    pub const fn px(v: f32) -> u8 {
        (v + 0.5) as u8
    }
}

/// Where a node's drop shadow sits under its box — M63/T63.6
/// (`docs/plan-style-capabilities.md`).
///
/// **[`ShadowOffset::DROP`] by default, which is what every shadow did
/// before the field existed**: no horizontal offset and a downward drop of
/// 0.35 × the shadow's spread, computed by the display list from the
/// spread it is handed ([`crate::display::shadow_drop`]), so a tree that
/// sets no offset paints the bytes it painted before, at every scale. Any
/// other value is an offset in whole logical px, `-127` to `127` on each
/// axis, which `.lss` spells as CSS's `box-shadow: <x> <y> <blur>
/// <colour>`.
///
/// **Two bytes, because `Style` and [`crate::NodeState`] are per node**
/// (K63.1): an `i8` per axis, with `y == i8::MIN` reserved as the drop.
/// [`ShadowOffset::px`] rounds to whole px and saturates at ±127, so no
/// value written in Rust reaches the reserved one; the `.lss` lowering
/// refuses a fraction and a value past 127 at build time.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ShadowOffset {
    x: i8,
    y: i8,
}

impl Default for ShadowOffset {
    fn default() -> Self {
        ShadowOffset::DROP
    }
}

impl ShadowOffset {
    /// The drop every shadow had before M63/T63.6: 0.35 × the spread,
    /// downward, resolved by the display list.
    pub const DROP: ShadowOffset = ShadowOffset { x: 0, y: i8::MIN };

    /// An offset of `x`, `y` logical px, each rounded to whole px and
    /// saturating at ±127; a NaN is 0.
    pub const fn px(x: f32, y: f32) -> ShadowOffset {
        const fn one(v: f32) -> i8 {
            // `as` saturates and maps NaN to 0; the clamp keeps `-128`, the
            // drop's reserved `y`, out of reach.
            let r = (if v >= 0.0 { v + 0.5 } else { v - 0.5 }) as i32;
            (if r > 127 { 127 } else if r < -127 { -127 } else { r }) as i8
        }
        ShadowOffset { x: one(x), y: one(y) }
    }

    /// Whether this is [`ShadowOffset::DROP`].
    #[inline]
    pub const fn is_drop(&self) -> bool {
        self.y == i8::MIN
    }

    /// The offset in logical px, or `None` for the drop — what
    /// [`crate::Painter::shadow`] takes.
    #[inline]
    pub fn point(self) -> Option<crate::desc::Point> {
        if self.is_drop() {
            None
        } else {
            Some(crate::desc::Point { x: self.x as f32, y: self.y as f32 })
        }
    }
}

/// Cross-axis alignment of a container's children.
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub enum Align {
    #[default]
    Start,
    Center,
    End,
    /// Stretch to the container's cross size.
    Fill,
}

/// Whether a derived container **clips what it contains to its own box** —
/// M64/T64.11 (`docs/plan-lss-parity.md`), CSS's `overflow: visible | clip`.
///
/// `Clip` makes the container's `paint` push a clip of its rect around its
/// children, so a child laid out past the edge is not drawn there; its
/// `hit` refuses a point outside the box, which a derived container's hit
/// has always done; and [`crate::ops::clips_at`] answers `true` for it
/// from its state, so the audit's `W1003`, the visibility pass, the agent's
/// damage and the accessibility tree all treat it as a clip scope — the
/// four agree (`docs/text-and-scrolling-decisions.md` A1). `Visible`, the
/// default, is what every derived container did before: children past the
/// edge are drawn and not hit there.
///
/// **A rectangle**, whatever the container's radius: there is no rounded
/// clip (`docs/plan-widget-fixes.md`, not built). **Honoured by the derive's
/// five axes only**; a hand-written container keeps its type's answer
/// (`ScrollView` and `Pin` always clip), and a rule setting it there is a
/// `W1010` finding. Stored in [`Arrange`]'s bit 6 under `rich-style` only,
/// so a firmware honours none ([`crate::ops::HONOURS_OVERFLOW`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Overflow {
    /// Children past the box are drawn there, as before M64.
    #[default]
    Visible,
    /// Children are clipped to the box in paint, in hit and for the audit.
    Clip,
}

/// Where a derived `row` or `column` puts the main-axis space its children
/// leave free — M64/T64.9 (`docs/plan-lss-parity.md`), CSS's
/// `justify-content`.
///
/// **Only free space is moved.** A row's `Fill`, `FillPortion` and
/// `Flexible` children take what is left before anything is distributed,
/// so a row that has one has nothing to distribute and this does nothing
/// there; a `Shrink` row is exactly as long as its children, and has none
/// either. `Start`, the default, is what every row did before it existed.
///
/// **Not mirrored for a right-to-left locale**, because a derived row does
/// not reverse its children's order there either (`i18n::mirror_styles`):
/// mirroring one and not the other would put the pack at the end the
/// first child is not at.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Justify {
    /// Packed at the start, as before M64.
    #[default]
    Start,
    /// Packed in the middle.
    Center,
    /// Packed at the end.
    End,
    /// The first child at the start, the last at the end, the rest spread
    /// evenly between; one child sits at the start, as in CSS.
    SpaceBetween,
    /// Equal space around each child, so half of it at either end.
    SpaceAround,
    /// Equal space between each pair and at both ends.
    SpaceEvenly,
}

impl Justify {
    /// Every variant, in declaration order — the byte each is stored as.
    pub const ALL: [Justify; 6] =
        [Justify::Start, Justify::Center, Justify::End, Justify::SpaceBetween, Justify::SpaceAround, Justify::SpaceEvenly];

    #[cfg(feature = "rich-style")]
    const fn from_bits(b: u8) -> Justify {
        match b {
            1 => Justify::Center,
            2 => Justify::End,
            3 => Justify::SpaceBetween,
            4 => Justify::SpaceAround,
            5 => Justify::SpaceEvenly,
            _ => Justify::Start,
        }
    }
}

/// A node's **byte A** — M64 (`docs/plan-lss-parity.md` §2.2): its
/// container's [`Justify`] in bits 0–2 (M64/T64.9), its own `align-self`
/// in bits 3–5 (M64/T64.10: the [`Align`] plus one, `0` "as the parent's
/// `align`"), and its [`Overflow`] in bit 6 (M64/T64.11: set for `Clip`).
/// Bit 7 is spare.
///
/// **Stored under `rich-style` only**, as [`Opacity`] is: one of `Style`'s
/// two spare tail bytes on a host, so `Style` stays 108 B there, and the
/// target's `Style`, which has no byte to spare, keeps nothing and answers
/// the defaults (`tests/cursor.rs`). A firmware therefore honours none of
/// it ([`crate::ops::HONOURS_JUSTIFY`]).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Arrange {
    #[cfg(feature = "rich-style")]
    bits: u8,
}

impl Arrange {
    /// Nothing set: [`Justify::Start`].
    pub const NONE: Arrange = Arrange {
        #[cfg(feature = "rich-style")]
        bits: 0,
    };

    #[cfg(feature = "rich-style")]
    const JUSTIFY: u8 = 0b111;
    #[cfg(feature = "rich-style")]
    const ALIGN_SELF: u8 = 0b111 << 3;
    #[cfg(feature = "rich-style")]
    const CLIP: u8 = 1 << 6;

    /// The container's [`Overflow`] — M64/T64.11; `Visible` where the build
    /// stores none.
    #[inline(always)]
    pub const fn overflow(self) -> Overflow {
        if self.clips() {
            Overflow::Clip
        } else {
            Overflow::Visible
        }
    }

    /// Whether the container clips its children: **one masked test**, which
    /// is what [`crate::ops::stamp_clip`] copies to the node's state.
    /// `false` where the build stores none.
    #[inline(always)]
    pub const fn clips(self) -> bool {
        #[cfg(feature = "rich-style")]
        {
            self.bits & Arrange::CLIP != 0
        }
        #[cfg(not(feature = "rich-style"))]
        {
            false
        }
    }

    /// `self` with its [`Overflow`] set to `o`. Kept nowhere where the build
    /// stores none.
    pub const fn with_overflow(self, o: Overflow) -> Arrange {
        #[cfg(feature = "rich-style")]
        {
            let b = match o {
                Overflow::Visible => 0,
                Overflow::Clip => Arrange::CLIP,
            };
            Arrange { bits: (self.bits & !Arrange::CLIP) | b }
        }
        #[cfg(not(feature = "rich-style"))]
        {
            let _ = o;
            self
        }
    }

    /// The node's own cross alignment, overriding its parent's `align` —
    /// M64/T64.10; `None` (the default, and always where the build stores
    /// none) is the parent's.
    #[inline(always)]
    pub const fn align_self(self) -> Option<Align> {
        #[cfg(feature = "rich-style")]
        {
            align_of_bits((self.bits & Arrange::ALIGN_SELF) >> 3)
        }
        #[cfg(not(feature = "rich-style"))]
        {
            None
        }
    }

    /// Whether the node has an `align-self` of its own: **one masked test**,
    /// which is what a derived container asks of every child at every site
    /// before it decodes anything ([`crate::ops::align_for`], T64.10's
    /// recovery). `false` where the build stores none.
    #[inline(always)]
    pub const fn has_align_self(self) -> bool {
        #[cfg(feature = "rich-style")]
        {
            self.bits & Arrange::ALIGN_SELF != 0
        }
        #[cfg(not(feature = "rich-style"))]
        {
            false
        }
    }

    /// `self` with its `align-self` set to `a`, `None` for the parent's.
    /// Kept nowhere where the build stores none.
    pub const fn with_align_self(self, a: Option<Align>) -> Arrange {
        #[cfg(feature = "rich-style")]
        {
            let b = match a {
                Some(a) => a as u8 + 1,
                None => 0,
            };
            Arrange { bits: (self.bits & !Arrange::ALIGN_SELF) | (b << 3) }
        }
        #[cfg(not(feature = "rich-style"))]
        {
            let _ = a;
            self
        }
    }

    /// The container's [`Justify`]; `Start` where the build stores none.
    #[inline(always)]
    pub const fn justify(self) -> Justify {
        #[cfg(feature = "rich-style")]
        {
            Justify::from_bits(self.bits & Arrange::JUSTIFY)
        }
        #[cfg(not(feature = "rich-style"))]
        {
            Justify::Start
        }
    }

    /// `self` with its justify set to `j`. Kept nowhere where the build
    /// stores none.
    pub const fn with_justify(self, j: Justify) -> Arrange {
        #[cfg(feature = "rich-style")]
        {
            Arrange { bits: (self.bits & !Arrange::JUSTIFY) | j as u8 }
        }
        #[cfg(not(feature = "rich-style"))]
        {
            let _ = j;
            self
        }
    }
}

/// An [`Align`] stored as its declaration index plus one, `0` none — the
/// `align-self` encoding of [`Arrange`] and of [`Patch::align_self`].
#[cfg(feature = "rich-style")]
const fn align_of_bits(b: u8) -> Option<Align> {
    match b {
        1 => Some(Align::Start),
        2 => Some(Align::Center),
        3 => Some(Align::End),
        4 => Some(Align::Fill),
        _ => None,
    }
}

/// A node's **byte B** — M64/T64.9 (`docs/plan-lss-parity.md` §2.2): the
/// gap a derived `wrap` or `grid` leaves **between its lines**, CSS's
/// `row-gap`. [`Style::spacing`] stays the gap along a line.
///
/// **Whole px from 0 to 254, or "as `spacing`"**, which is the default and
/// what every flow did before it existed: stored as the px plus one, with
/// `0` meaning "as `spacing`", so a zeroed byte changes nothing. A value is
/// rounded to whole px and saturates at 254; a negative one or a NaN is 0
/// ([`LineGap::px`]), and `.lss` refuses either at build time.
///
/// Stored under `rich-style` only, [`Arrange`]'s reason; a firmware's flow
/// spaces its lines by `spacing` ([`crate::ops::HONOURS_LINE_GAP`]).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct LineGap {
    #[cfg(feature = "rich-style")]
    stored: u8,
}

impl LineGap {
    /// The gap between lines is `spacing`: every node's default.
    pub const AS_SPACING: LineGap = LineGap::from_stored(0);

    /// `v` whole px: rounded, saturating at 254, a negative value or a NaN
    /// as 0 (`as` saturates and maps NaN to 0).
    pub const fn px(v: f32) -> LineGap {
        let px = (v + 0.5) as u8;
        LineGap::from_stored(if px > 254 { 255 } else { px + 1 })
    }

    /// From the stored byte: `0` as `spacing`, else the px plus one.
    pub const fn from_stored(b: u8) -> LineGap {
        #[cfg(not(feature = "rich-style"))]
        let _ = b;
        LineGap {
            #[cfg(feature = "rich-style")]
            stored: b,
        }
    }

    /// The stored byte; `0` where the build stores none.
    pub const fn stored(self) -> u8 {
        #[cfg(feature = "rich-style")]
        {
            self.stored
        }
        #[cfg(not(feature = "rich-style"))]
        {
            0
        }
    }

    /// The gap between lines, given the container's `spacing`.
    #[inline(always)]
    pub fn or(self, spacing: f32) -> f32 {
        match self.stored() {
            0 => spacing,
            b => (b - 1) as f32,
        }
    }
}

/// What the pointer should look like over a node —
/// `docs/plan-desktop.md` T14.6.
///
/// A *style* property rather than an event or a widget method, because
/// style already cascades and is already per-node: a cursor becomes a
/// rule like any other, and a custom widget gets one without
/// implementing anything.
///
/// The set is the one a desktop application actually uses. A pointer
/// shape nothing here can express is a reason to add a variant, not to
/// make this an open string — the windowing layer has to map it to a
/// platform cursor, and an unmappable name is a silent no-op.
///
/// **`#[non_exhaustive]`** since M92/T92.23 (R-g-trait-8), so a shape
/// added later is not a break for a host outside this workspace. A host
/// therefore maps with a wildcard arm, and the wildcard is the silent
/// no-op above; [`Cursor::ALL`] is what closes it. A host's test walks
/// it and asserts each shape has a row of its own, as the window crate's
/// does (`cursor.rs`), so a ninth shape fails that test until it is
/// mapped, where it used to fail the build.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[cfg_attr(feature = "observe", derive(serde::Serialize, serde::Deserialize))]
#[non_exhaustive]
pub enum Cursor {
    #[default]
    Default,
    /// An I-beam: over editable text.
    Text,
    /// A hand: over something clickable.
    Pointer,
    Grab,
    Grabbing,
    ColResize,
    RowResize,
    /// Over a control that is present but will not respond.
    NotAllowed,
}

impl Cursor {
    /// **Every shape, in declaration order.** The enum is
    /// `#[non_exhaustive]`, so a host cannot hold its own mapping to the
    /// whole set with a `match`; it walks this in a test instead. Held to
    /// the enum by an exhaustive match inside this crate
    /// (`every_cursor_is_in_all`): a variant added without a row here does
    /// not compile there.
    pub const ALL: &'static [Cursor] = &[
        Cursor::Default,
        Cursor::Text,
        Cursor::Pointer,
        Cursor::Grab,
        Cursor::Grabbing,
        Cursor::ColResize,
        Cursor::RowResize,
        Cursor::NotAllowed,
    ];
}

#[cfg(test)]
mod cursor_tests {
    use super::Cursor;

    /// `Cursor::ALL` is the whole enum: the match has no wildcard, so a
    /// new variant must be given an index, and the index must be its
    /// place in `ALL`.
    #[test]
    fn every_cursor_is_in_all() {
        let index = |c: Cursor| match c {
            Cursor::Default => 0,
            Cursor::Text => 1,
            Cursor::Pointer => 2,
            Cursor::Grab => 3,
            Cursor::Grabbing => 4,
            Cursor::ColResize => 5,
            Cursor::RowResize => 6,
            Cursor::NotAllowed => 7,
        };
        // The highest index the match hands out, plus one, is the count.
        let count = index(Cursor::NotAllowed) + 1;
        println!("Cursor::ALL has {} shapes; the enum has {count}", Cursor::ALL.len());
        assert_eq!(Cursor::ALL.len(), count, "a shape is missing from Cursor::ALL");
        for (k, c) in Cursor::ALL.iter().enumerate() {
            assert_eq!(index(*c), k, "{c:?} is out of place in Cursor::ALL");
        }
    }
}

/// What a single-line text does when it does not fit its box —
/// M80/T80.3 (`docs/plan-text-fit.md`). Named so it cannot be confused
/// with `fulgurite-wgpu`'s private `Overflow`.
///
/// **`Clip` and `Ellipsis` are one line, cut in layout, by grapheme**:
/// the widget keeps the longest prefix that fits (with room for `…`
/// under `Ellipsis`) and paints only that, so a run never reaches past
/// its node and its damage stays the node's box. `Clip` is **not** a run
/// clipped mid-glyph: a glyph cut in half says nothing a reader can use.
/// A hard line break ends the visible line and counts as overflow. The
/// cut is logical (byte order); its visual side for right-to-left text is
/// M81's.
///
/// Read by `Label` and `Selectable` (default `Wrap`) and `AppBar`
/// (default `Ellipsis`; a bar is one line, so it reads `Wrap` as
/// `Ellipsis`), whose seeds declare [`Fields::OVERFLOW`]. `.lss` spells it `text-overflow: ellipsis`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(u8)]
pub enum TextOverflow {
    /// Break onto as many lines as the text needs — what every node did
    /// before the field existed.
    #[default]
    Wrap,
    /// One line, cut at the last grapheme boundary that fits, no mark.
    Clip,
    /// One line, cut so the prefix and a `…` fit.
    Ellipsis,
}

/// Where each line of a text run sits across its box — M63/T63.3
/// (`docs/plan-style-capabilities.md`). `.lss` spells it `text-align`.
///
/// **Per line, and applied where the run is placed**, not in layout: a
/// wrapped run's lines differ in width, so centring the block would not
/// centre its lines, and only the placer knows where a line breaks. The
/// byte travels on [`crate::display::Cmd::Text`] and
/// [`crate::Painter::text_run`] to the renderer's
/// [`crate::text::TextPaint::place`], which moves each line by
/// [`TextAlign::shift`] of the room its **ink** leaves (whole pixels, so a
/// glyph keeps the bitmap it had). The measured box does not depend on it,
/// so it is not in the text memo's key, and a restyle re-measures nothing.
///
/// `Start` is the box's left edge and `End` its right, in the box's own
/// coordinates: [`crate::i18n::mirror_styles`] swaps them for a
/// right-to-left locale, as it swaps a horizontal [`Align`]. Nothing here
/// reads a run's own direction (M92's D13 withdrew that claim).
///
/// Stored in [`Style::text_flow`], beside the overflow, and only where the
/// build honours it ([`crate::ops::HONOURS_TEXT_ALIGN`], `rich-style`).
/// Read by `Label` and (M104/T104.3) `Button`, whose seeds then declare
/// [`Fields::TEXT_ALIGN`] (a button's type default is `Center`): an
/// editable or selectable text places its caret and its selection from the
/// line's start, so a rule setting it on any other kind is a `W1010`
/// finding rather than a caret drawn beside its glyph. A `Clip` or
/// `Ellipsis` line, cut to fill its room, is placed at the start.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(u8)]
pub enum TextAlign {
    /// Every line at the box's left — what every run did before the field
    /// existed, byte for byte.
    #[default]
    Start,
    /// Each line's ink centred in the box.
    Center,
    /// Each line's ink ending at the box's right.
    End,
}

impl TextAlign {
    /// The other end, for a right-to-left locale; `Center` is symmetric.
    pub const fn mirrored(self) -> TextAlign {
        match self {
            TextAlign::Start => TextAlign::End,
            TextAlign::End => TextAlign::Start,
            TextAlign::Center => TextAlign::Center,
        }
    }

    /// How far a line whose ink spans `left..right` (offsets from the run's
    /// left) moves right in a box `box_w` wide: **whole pixels**, and never
    /// left of where `Start` puts it, so a line wider than its box keeps its
    /// start in view. `Center` puts the ink's middle at the box's, rounded
    /// half away from zero; `End` puts its right edge at the box's, rounded
    /// down, so the ink never passes it. `0` for an unbounded box.
    #[inline]
    pub fn shift(self, box_w: f32, left: f32, right: f32) -> f32 {
        let slack = match self {
            TextAlign::Start => return 0.0,
            TextAlign::Center => crate::text::round_half_away((box_w - left - right) / 2.0),
            TextAlign::End => crate::num::floor(box_w - right),
        };
        if slack > 0.0 && slack.is_finite() {
            slack
        } else {
            0.0
        }
    }
}

/// A line drawn with a text run — M64/T64.12 (`docs/plan-lss-parity.md`),
/// CSS's `text-decoration`: under each line's ink, or through it.
///
/// **Drawn by the renderer, from the face**: the run's [`TextLook`] carries
/// it on [`crate::display::Cmd::Text`], and the [`crate::text::TextPaint`]
/// that places the run adds one rect per line with ink, at the face's own
/// underline or strikeout position and thickness, spanning that line's ink
/// ([`crate::text::DECORATION`]). A renderer fills it in the run's colour.
/// The measured box does not change, so it is not in the text memo's key
/// ([`crate::text::MeasureKey`]): a restyle re-measures nothing.
///
/// Stored where the alignment is ([`TextFlow`]'s host byte, `rich-style`)
/// and read by `Label` alone, whose seed declares
/// [`Fields::TEXT_DECORATION`]; a firmware stores none.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(u8)]
pub enum TextDecoration {
    /// No line — what every run had before the field existed.
    #[default]
    None,
    /// A line under each line's ink, at the face's underline position.
    Underline,
    /// A line through each line's ink, at the face's strikeout position.
    LineThrough,
}

impl TextDecoration {
    /// Every variant, in declaration order.
    pub const ALL: [TextDecoration; 3] = [TextDecoration::None, TextDecoration::Underline, TextDecoration::LineThrough];
}

/// **A run's alignment, decoration and base direction in one byte** —
/// M64/T64.12: [`TextAlign`] in bits 0–1 and [`TextDecoration`] in bits
/// 2–3; since M100/T100.1 the paragraph's base direction in bits 4–5
/// ([`TextLook::base`]).
///
/// **A raw byte, decoded where it is drawn.** `ops::record_painted` copies it
/// from [`TextFlow`] into [`crate::NodeState::text_look`] byte for byte, a
/// `Label` hands it to [`crate::Painter::text_run`] unread, and
/// [`crate::display::Cmd::Text`] carries it to the renderer, which decodes
/// it once per run. Decoding it in a widget's paint is what cost `grid`
/// +0.9% of its instructions at M63/T63.3, which is why the alignment had a
/// byte of its own and why the decoration shares it rather than taking
/// another.
///
/// **The byte is an enum of its sixty-four patterns** (sixteen until
/// M100/T100.1 took bits 4–5), not a bare `u8`, so it
/// keeps a niche as the [`TextAlign`] it replaced in
/// [`crate::NodeState`] had one: rustc orders one-byte fields by the values
/// they leave unused, and a bare `u8` moved `NodeState`'s layout and grew
/// `ops::record_painted` 16 B on every firmware (`docs/results-lss-parity.md`
/// §17).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct TextLook(LookBits);

/// [`TextLook`]'s byte: bits 0–1 the alignment, 2–3 the decoration, 4–5
/// the paragraph's base direction (M100/T100.1).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(u8)]
#[allow(dead_code)]
#[rustfmt::skip]
enum LookBits {
    #[default]
    B0 = 0, B1, B2, B3, B4, B5, B6, B7, B8, B9, B10, B11, B12, B13, B14, B15, B16, B17, B18, B19, B20, B21, B22, B23, B24, B25, B26, B27, B28, B29, B30, B31, B32, B33, B34, B35, B36, B37, B38, B39, B40, B41, B42, B43, B44, B45, B46, B47, B48, B49, B50, B51, B52, B53, B54, B55, B56, B57, B58, B59, B60, B61, B62, B63,
}

impl LookBits {
    /// `b`'s low six bits.
    #[inline(always)]
    #[rustfmt::skip]
    const fn of(b: u8) -> LookBits {
        match b & 0b11_1111 {
            0 => LookBits::B0,
            1 => LookBits::B1,
            2 => LookBits::B2,
            3 => LookBits::B3,
            4 => LookBits::B4,
            5 => LookBits::B5,
            6 => LookBits::B6,
            7 => LookBits::B7,
            8 => LookBits::B8,
            9 => LookBits::B9,
            10 => LookBits::B10,
            11 => LookBits::B11,
            12 => LookBits::B12,
            13 => LookBits::B13,
            14 => LookBits::B14,
            15 => LookBits::B15,
            16 => LookBits::B16,
            17 => LookBits::B17,
            18 => LookBits::B18,
            19 => LookBits::B19,
            20 => LookBits::B20,
            21 => LookBits::B21,
            22 => LookBits::B22,
            23 => LookBits::B23,
            24 => LookBits::B24,
            25 => LookBits::B25,
            26 => LookBits::B26,
            27 => LookBits::B27,
            28 => LookBits::B28,
            29 => LookBits::B29,
            30 => LookBits::B30,
            31 => LookBits::B31,
            32 => LookBits::B32,
            33 => LookBits::B33,
            34 => LookBits::B34,
            35 => LookBits::B35,
            36 => LookBits::B36,
            37 => LookBits::B37,
            38 => LookBits::B38,
            39 => LookBits::B39,
            40 => LookBits::B40,
            41 => LookBits::B41,
            42 => LookBits::B42,
            43 => LookBits::B43,
            44 => LookBits::B44,
            45 => LookBits::B45,
            46 => LookBits::B46,
            47 => LookBits::B47,
            48 => LookBits::B48,
            49 => LookBits::B49,
            50 => LookBits::B50,
            51 => LookBits::B51,
            52 => LookBits::B52,
            53 => LookBits::B53,
            54 => LookBits::B54,
            55 => LookBits::B55,
            56 => LookBits::B56,
            57 => LookBits::B57,
            58 => LookBits::B58,
            59 => LookBits::B59,
            60 => LookBits::B60,
            61 => LookBits::B61,
            62 => LookBits::B62,
            _ => LookBits::B63,
        }
    }
}

impl TextLook {
    /// Every line at the start, no decoration: [`TextLook::default`].
    pub const START: TextLook = TextLook(LookBits::B0);

    /// `align` and `decoration`, packed.
    pub const fn new(align: TextAlign, decoration: TextDecoration) -> TextLook {
        TextLook(LookBits::of(align as u8 | (decoration as u8) << 2))
    }

    /// `align` with no decoration — what a caller holding only an
    /// alignment hands [`crate::Painter::text_run`].
    pub const fn from_align(align: TextAlign) -> TextLook {
        TextLook(LookBits::of(align as u8))
    }

    /// The stored byte, for a wire format or a hash.
    pub const fn bits(self) -> u8 {
        self.0 as u8
    }

    /// A stored byte, if it is one [`TextLook::new`] and
    /// [`TextLook::with_base`] make: `None` for an alignment of 3, a
    /// decoration of 3, a direction of 3, or anything in bits 6–7.
    pub const fn from_bits(b: u8) -> Option<TextLook> {
        if b & 0b11 == 3 || (b >> 2) & 0b11 == 3 || (b >> 4) & 0b11 == 3 || b >> 6 != 0 {
            None
        } else {
            Some(TextLook(LookBits::of(b)))
        }
    }

    /// The alignment.
    #[inline]
    pub const fn align(self) -> TextAlign {
        match self.bits() & 0b11 {
            1 => TextAlign::Center,
            2 => TextAlign::End,
            _ => TextAlign::Start,
        }
    }

    /// The decoration.
    #[inline]
    pub const fn decoration(self) -> TextDecoration {
        match (self.bits() >> 2) & 0b11 {
            1 => TextDecoration::Underline,
            2 => TextDecoration::LineThrough,
            _ => TextDecoration::None,
        }
    }

    /// `self` with its alignment set to `align`, the decoration kept.
    #[inline]
    pub const fn with_align(self, align: TextAlign) -> TextLook {
        TextLook(LookBits::of((self.bits() & !0b11) | align as u8))
    }

    /// `self` with its decoration set to `decoration`, the alignment kept.
    #[inline]
    pub const fn with_decoration(self, decoration: TextDecoration) -> TextLook {
        TextLook(LookBits::of((self.bits() & !0b1100) | (decoration as u8) << 2))
    }

    /// The paragraph's base direction the run is laid out in — M100/T100.1
    /// (`docs/plan-review-fixes-fc924cb5.md`, R-o-widgets-text-1, Q8 (a)):
    /// `None`, the default, for the run's own first strong character, which
    /// is UAX #9's rule for a run that is a whole paragraph.
    ///
    /// **A run that is one line of a wrapped paragraph needs its
    /// paragraph's**: a renderer shapes the run alone, and a line of an
    /// English paragraph that starts with a Hebrew word would otherwise be
    /// laid out right to left while the carets, which were placed in the
    /// whole paragraph, sit left to right (R9 read 115.4 px between them).
    /// `TextArea` sets it on every line it paints. A renderer that lays
    /// out no bidi text (fontdue's path) has nothing to read it for.
    #[inline]
    pub const fn base(self) -> Option<crate::i18n::Direction> {
        match (self.bits() >> 4) & 0b11 {
            1 => Some(crate::i18n::Direction::LeftToRight),
            2 => Some(crate::i18n::Direction::RightToLeft),
            _ => None,
        }
    }

    /// `self` with its base direction set to `base` (bits 4–5), the
    /// alignment and the decoration kept.
    #[inline]
    pub const fn with_base(self, base: Option<crate::i18n::Direction>) -> TextLook {
        let d = match base {
            None => 0,
            Some(crate::i18n::Direction::LeftToRight) => 1,
            Some(crate::i18n::Direction::RightToLeft) => 2,
        };
        TextLook(LookBits::of((self.bits() & !0b11_0000) | d << 4))
    }
}

/// **A text's overflow and its alignment** — M63/T63.3:
/// [`Style::text_flow`]. Two bytes where the build honours an alignment
/// ([`crate::ops::HONOURS_TEXT_ALIGN`], the core's `rich-style`), and
/// `overflow`'s one byte alone where it does not, behind the same methods.
///
/// **Why the shape depends on the build** (K63.1's fallback,
/// `docs/plan-style-capabilities.md` §0 and T63.3, where every figure here
/// is measured):
///
/// - On a firmware, any change to `Style`'s one-byte fields cost the
///   paint-only firmware its K63.2 margin: `text_align` as a field of its
///   own grew `Style` 104 → 108 B and the firmware +198 B; packed into
///   `overflow`'s byte it moved the layout rustc chose (it orders one-byte
///   fields by the values they leave unused) and still cost +134 B. With the
///   overflow alone the firmware's `Style` is the one it had, and it links
///   +16 B.
/// - On a host, the bytes are free (a control with four unread bytes on
///   `Style` moved `crossover` and `grid` by 0.00% of their instructions,
///   since the derive borrows a node's style, `ops::BORROW_OWN_STYLE`) and
///   the **decode** is not: reading the alignment out of a packed byte for
///   each label painted cost `grid` +0.9% of its instructions. So the
///   alignment is a byte of its own there, copied and read without one.
///
/// So `Style` is 104 B without `rich-style` and 108 B with it (`tests/cursor.rs`
/// and `fixtures/embedded` assert both), which M86 had avoided and §8.2
/// item 8 names as this fallback's cost.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TextFlow {
    overflow: TextOverflow,
    /// The alignment and (M64/T64.12) the decoration, as one raw
    /// [`TextLook`] byte, which `ops::record_painted` copies unread.
    #[cfg(feature = "rich-style")]
    look: TextLook,
}

impl TextFlow {
    /// `Wrap`, every line at the start: what every node had before either
    /// field existed.
    pub const DEFAULT: TextFlow = TextFlow::new(TextOverflow::Wrap, TextAlign::Start);

    /// Without `rich-style` the alignment is not kept.
    pub const fn new(overflow: TextOverflow, align: TextAlign) -> TextFlow {
        TextFlow::of_look(overflow, TextLook::from_align(align))
    }

    /// The overflow and a whole [`TextLook`]; without `rich-style` the look
    /// is not kept.
    const fn of_look(overflow: TextOverflow, look: TextLook) -> TextFlow {
        #[cfg(not(feature = "rich-style"))]
        let _ = look;
        TextFlow {
            overflow,
            #[cfg(feature = "rich-style")]
            look,
        }
    }

    pub const fn overflow(self) -> TextOverflow {
        self.overflow
    }

    /// `Start` where the build keeps no alignment.
    pub const fn align(self) -> TextAlign {
        self.look().align()
    }

    /// `None` where the build keeps no decoration — M64/T64.12.
    pub const fn decoration(self) -> TextDecoration {
        self.look().decoration()
    }

    /// The alignment and the decoration as their raw byte, which is what
    /// `ops::record_painted` copies; [`TextLook::START`] where the build
    /// keeps neither.
    #[inline(always)]
    pub const fn look(self) -> TextLook {
        #[cfg(feature = "rich-style")]
        {
            self.look
        }
        #[cfg(not(feature = "rich-style"))]
        {
            TextLook::START
        }
    }

    pub const fn with_overflow(self, overflow: TextOverflow) -> TextFlow {
        TextFlow::of_look(overflow, self.look())
    }

    /// Keeps nothing where the build keeps no alignment.
    pub const fn with_align(self, align: TextAlign) -> TextFlow {
        TextFlow::of_look(self.overflow, self.look().with_align(align))
    }

    /// Keeps nothing where the build keeps no decoration — M64/T64.12.
    pub const fn with_decoration(self, decoration: TextDecoration) -> TextFlow {
        TextFlow::of_look(self.overflow, self.look().with_decoration(decoration))
    }
}

/// **A node's opacity** — M63/T63.4 ([`Style::opacity`]): what its whole
/// subtree's colours are multiplied by, stored as a **fade**, 255 minus
/// the alpha, so a zeroed one is opaque, as `fill` and `paint_mix` are.
///
/// **Colour-multiply, not a layer** (`docs/plan-style-capabilities.md`
/// §2.1): the node's parent paints it through a
/// [`crate::display::Faded`] ([`crate::ops::paint_child`]), which
/// multiplies the alpha of every command the subtree draws. Overlapping
/// commands inside it therefore blend with each other at the reduced alpha
/// where a layer would blend once; [`crate::display::Faded`] lists what
/// each command kind does, and the two it passes through unchanged (glass
/// and a shader's own output). Hit testing ignores it, as CSS's does, and
/// so does the focus ring.
///
/// **Stored under `rich-style`, applied under the opt-in `opacity`**
/// ([`crate::ops::HONOURS_OPACITY`], which implies `rich-style`): a host
/// build keeps a sheet's opacity in this byte and paints it only with the
/// feature on, which K63.2 decided (`docs/plan-style-capabilities.md`
/// T63.4). On a firmware this is a ZST behind the same methods, so `Style`
/// is the 104 B it was and every fade reads 0, for [`TextFlow`]'s reason —
/// the paint-only firmware had 21 B of K63.2's margin left and the byte
/// alone would have spent it (T63.4's design record). `Style` stays 108 B
/// on a host (106 used at M63, 108 since M64/T64.9; `tests/cursor.rs`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Opacity {
    #[cfg(feature = "rich-style")]
    fade: u8,
}

impl Opacity {
    /// Fully opaque: what every node had before the field existed.
    pub const OPAQUE: Opacity = Opacity::from_fade(0);

    /// `alpha` out of 255. Kept nowhere where the build keeps no opacity.
    pub const fn from_alpha(alpha: u8) -> Opacity {
        Opacity::from_fade(255 - alpha)
    }

    /// From the stored form, 255 minus the alpha ([`Patch::opacity`] keeps
    /// it so).
    pub const fn from_fade(fade: u8) -> Opacity {
        #[cfg(not(feature = "rich-style"))]
        let _ = fade;
        Opacity {
            #[cfg(feature = "rich-style")]
            fade,
        }
    }

    /// `v` from 0.0 (transparent) to 1.0 (opaque), as `.lss` and CSS write
    /// it: `round(v × 255)` of alpha, so `0.5` is alpha 128, fade 127. A
    /// value outside the range saturates, and a NaN is opaque.
    pub const fn new(v: f32) -> Opacity {
        Opacity::from_fade(fade_of_ratio(v))
    }

    /// 255 minus the alpha; `0` where the build keeps no opacity.
    pub const fn fade(self) -> u8 {
        #[cfg(feature = "rich-style")]
        {
            self.fade
        }
        #[cfg(not(feature = "rich-style"))]
        {
            0
        }
    }

    /// The alpha out of 255 the subtree paints at.
    pub const fn alpha(self) -> u8 {
        255 - self.fade()
    }
}

/// An opacity ratio as a fade byte: `255 - round(v × 255)`, saturating,
/// with a NaN as opaque — M63/T63.4. `as u8` saturates and maps NaN to 0.
#[inline]
pub const fn fade_of_ratio(v: f32) -> u8 {
    let alpha = if v.is_nan() { 255 } else { (v * 255.0 + 0.5) as u8 };
    255 - alpha
}

/// One node's computed style.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Style {
    pub width: Length,
    pub height: Length,
    /// Finite and never negative when it came through the cascade
    /// (M55/T55.5): there is no negative-margin model, and hit testing
    /// assumes a child lies inside its parent.
    pub padding: Edges,
    /// Size limits and an aspect ratio — M63/T63.1 ([`Limits`]). Clamp the
    /// node's own box, in [`crate::ops::within_own_size`],
    /// [`crate::ops::resolve_self`] and the derive's stretch alike;
    /// [`Limits::NONE`] by default.
    pub limits: Limits,
    /// The space the parent leaves around this node — M63/T63.2
    /// ([`Margin`]). Read by the **parent's** layout, the derived axes'
    /// only; [`Margin::NONE`] by default.
    pub margin: Margin,
    /// Gap between a container's children.
    pub spacing: f32,
    /// Text colour.
    pub color: crate::display::Color,
    /// Fill behind this node. `TRANSPARENT` paints nothing.
    pub background: crate::display::Color,
    /// Corner radius for the background, in pixels.
    pub radius: f32,
    /// Text size in pixels.
    pub font_size: f32,
    /// Text weight, CSS-style: 400 regular, 700 bold.
    pub font_weight: f32,
    /// Drop shadow spread in pixels — its blur, how far the falloff
    /// reaches past the box; 0 is none.
    pub shadow: f32,
    /// The shadow's colour — M63/T63.6. `Color(0, 0, 0, 80)` by default,
    /// the colour every shadow had before the field existed; a transparent
    /// one draws no shadow. Copied to [`crate::NodeState::shadow_color`]
    /// for paint.
    pub shadow_color: crate::display::Color,
    /// Where the shadow sits — M63/T63.6 ([`ShadowOffset`]):
    /// [`ShadowOffset::DROP`], today's 0.35 × spread downward, by default.
    /// Copied to [`crate::NodeState::shadow_offset`] for paint. With
    /// `shadow_color`, six bytes: `Style` grew 100 → 104 B
    /// (`tests/cursor.rs`).
    pub shadow_offset: ShadowOffset,
    /// How much darker this node's background goes while the pointer is
    /// down on it, 0.0–1.0 (C6). 0 is no feedback.
    ///
    /// A scalar rather than a whole second `Patch` per state: pressed
    /// and hovered affordances are almost always a shade of the resting
    /// colour, and a `Style` is stored per node — doubling its size to
    /// express the rare case would cost every node in every tree. A
    /// control needing more than a shade reads `NodeState::pressed` in
    /// its own `paint`.
    pub pressed_dim: f32,
    /// The same while the pointer is merely over it.
    pub hover_dim: f32,
    pub align: Align,
    /// Width of the ring drawn around this node when it has focus, in
    /// logical px; 0 draws none — `docs/plan-capabilities.md` T15.6.
    ///
    /// **A visible focus indicator is the difference between a keyboard
    /// user being able to use an application and not.** It is a
    /// `Style` property rather than a widget's business for the same
    /// reason the cursor is: it cascades, so a stylesheet sets it once
    /// and every focusable widget gets one, including custom ones that
    /// implement nothing.
    ///
    /// **A `u8` and not an `f32`, and that was measured.** As an `f32`
    /// this took `Style` from 72 to 76 bytes — it does not fit the tail
    /// padding the way `cursor`'s one byte did, and the M15 gating
    /// policy says a per-node field either fits or gets re-budgeted
    /// rather than paid for silently. A ring wider than 255 px is not a
    /// ring, so the byte costs nothing real. Asserted in
    /// `tests/cursor.rs`, which is where this struct's budget lives.
    pub focus_ring: u8,
    /// The pointer shape over this node (M14/T14.6).
    ///
    /// Free: `Style` was 72 B and this fits in the tail padding beside
    /// `align` and `visible`. Asserted in
    /// `crates/fulgurite/tests/cursor.rs`, because it would stop
    /// being free if a future field pushed it over — and `Style` is
    /// resolved per node, so a byte here is a byte times every node of
    /// every tree.
    pub cursor: Cursor,
    /// Border thickness in logical px, drawn **inside** the node's box;
    /// 0 draws none (M27/T27.1).
    ///
    /// **A `u8` for the same reason `focus_ring` is one**: a border wider
    /// than 255 px is not a border, and `Style` had no spare tail padding
    /// left — `align`, `focus_ring`, `cursor` and `visible` fill one
    /// 4-byte slot exactly, so a lone `u8` costs four bytes and an `f32`
    /// costs the same four. The byte is taken for the semantics.
    ///
    /// **A `Style` property and not a widget field**, because the
    /// alternative is the one M25/T25.10 ran and had to undo: colour
    /// fields on widgets, then palette roles bolted on so
    /// `Host::set_palette` could re-resolve them. A border on a widget
    /// cannot be restyled by a sheet, cannot follow a palette, and cannot
    /// be set once for every bordered control.
    pub border_width: u8,
    /// The border's colour. `TRANSPARENT` draws none whatever the width.
    pub border_color: crate::display::Color,
    /// Line height in **sixteenths of the font size** — M80/T80.2
    /// (`docs/plan-text-fit.md`). `0` is the measurer's own spacing,
    /// which is what every node had before the field existed, so a tree
    /// that sets nothing paints the same pixels; 16 is 1.0×, 24 is 1.5×,
    /// 255 is 15.9×.
    ///
    /// **CSS's and iced's semantics, not fontdue's**: a run of *n* lines
    /// is `n × pitch` tall, a single line included, with
    /// `pitch = line_height / 16 × font_size`, and each line's glyphs sit
    /// at half-leading inside its pitch. Below the face's own spacing the
    /// box grows by the deficit so ink never leaves it
    /// ([`crate::cx::pitched_height`]).
    ///
    /// **A ratio, not a length**, because it is scale-invariant: `Scaled`
    /// forwards the byte untouched and the renderer multiplies by the
    /// physical size. Set through [`Patch::line_height`], which takes the
    /// ratio as an `f32` and is rounded to sixteenths by the cascade.
    /// Read by `Label`, `Selectable`, `TextArea` and `RichText` (their
    /// seeds declare [`Fields::LINE_HEIGHT`]); a rule setting it on a kind
    /// whose seed does not is a `W1010` finding. Free: one of the two spare bytes in `Style`'s
    /// tail, so `Style` stayed 80 B at M80 (84 B since M82; the size is
    /// asserted in `tests/cursor.rs`).
    pub line_height: u8,
    /// What a text that does not fit does, and where its lines sit across
    /// its box, in one byte ([`TextFlow`], M63/T63.3).
    ///
    /// - **The overflow** — M80/T80.3: wrap (the default), or one line cut
    ///   with or without an ellipsis ([`TextOverflow`]). Read by `Label` and
    ///   `AppBar`, which make the cut in layout, so paint needs no copy of
    ///   it. It was this byte alone until M63, the last of `Style`'s two
    ///   spare tail bytes at M80.
    /// - **The alignment** — M63/T63.3 ([`TextAlign`]): `Start` by default,
    ///   which is what every run did before it existed. Copied to
    ///   [`crate::NodeState::text_look`] for paint, where the build honours
    ///   it ([`crate::ops::HONOURS_TEXT_ALIGN`]), and not stored where it
    ///   does not: `Style` is 104 B without `rich-style` and 108 B with it
    ///   ([`TextFlow`] says why; `tests/cursor.rs`).
    pub text_flow: TextFlow,
    /// A gradient behind this node, **by index** — M82/T82.3
    /// (`docs/plan-paint-vocabulary.md`). `0` is none, the default, so a
    /// tree that sets nothing paints what it painted before; `n` is entry
    /// `n - 1` of the program's fill table ([`Fill`], handed to the host
    /// by `Program::fills` and to paint through
    /// [`Painter::fills`](crate::Painter::fills)).
    ///
    /// **An index and not the gradient**, because a `Style` is per node and
    /// a gradient is 50-odd bytes; and because a table entry names its
    /// stops by [`Role`], so a palette swap re-resolves one table rather
    /// than every node. The index never reaches retention or the journal:
    /// [`crate::ops::fill`] paints the entry's resolved stops inline.
    ///
    /// Painted **under** the flat `background`, by every kind that draws a
    /// border (their seeds declare [`Fields::BACKGROUND_FILL`]), so a fill
    /// shows where the background is transparent. Hover and press shading
    /// act on `background` only, so a fill under a transparent background
    /// shows no hover; a disabled node's stops fade to 40% alpha as
    /// `background` does. Not mirrored under RTL.
    ///
    /// **This byte grew `Style` 80 → 84** (`tests/cursor.rs`): M80 had
    /// taken both spare tail bytes, and `docs/plan-iced-roadmap.md` §2.1
    /// budgets the re-budget. 81 of the 84 bytes were used (82 since
    /// M86/T86.1's `transition`).
    pub background_fill: u8,
    /// How long the hover and press shade, and the focus ring, take to
    /// move — M86/T86.1 (`docs/plan-transitions.md`), in **tens of ms**:
    /// `12` is 120 ms, `255` the longest, 2,550 ms. `0`, the default, is
    /// instant, which is what every tree that sets nothing draws.
    ///
    /// **Stored and read by nothing today.** M86 planned the host to read
    /// it: when a pointer or focus bit flipped on a node whose `transition`
    /// is not 0, the host would run the change over this long and write
    /// the level reached into [`crate::NodeState::paint_mix`], which
    /// [`crate::ops::shaded`] blends from (behind the core `transitions`
    /// feature). That half stopped at T86.1 on K86b, confirmed on
    /// instruction counts by M64/T64.13 (`docs/results-lss-parity.md`
    /// §18), so the shade changes at once whatever this says. Set through
    /// [`Patch::transition_ms`], which takes milliseconds and rounds them;
    /// `.lss` spells it `transition-duration: 150ms`. Declared by every
    /// seed that declares a hover or press shade ([`Fields::TRANSITION`]).
    ///
    /// It took a byte of `Style`'s tail padding when M86 added it, so
    /// `Style` did not grow; M64/T64.9 then spent the last two
    /// (`docs/results-lss-parity.md` §14, held by `tests/cursor.rs`).
    pub transition: u8,
    /// How opaque this node and everything under it is — M63/T63.4
    /// ([`Opacity`]): [`Opacity::OPAQUE`] by default. Copied to
    /// [`crate::NodeState::paint_mix`]'s fade bits by
    /// [`crate::ops::record_painted`], and applied by the node's parent's
    /// [`crate::ops::paint_child`], where the build applies one (the
    /// opt-in `opacity` feature, [`crate::ops::HONOURS_OPACITY`]). One byte
    /// under `rich-style`, none without it: `Style` stays 108 B on a host
    /// and 104 B on the target (`tests/cursor.rs`).
    pub opacity: Opacity,
    /// **Byte A** — M64 (`docs/plan-lss-parity.md` §2.2, [`Arrange`]): how a
    /// derived row or column spreads its free main-axis space
    /// ([`Justify`], M64/T64.9), a child's own `align-self` (M64/T64.10)
    /// and whether a derived container clips its children ([`Overflow`],
    /// M64/T64.11). One of the two spare tail bytes under
    /// `rich-style`, none without it: `Style` stays 108 B on a host and
    /// 104 B on the target (`tests/cursor.rs`).
    pub arrange: Arrange,
    /// **Byte B** — M64/T64.9 ([`LineGap`]): the gap a derived wrap or grid
    /// leaves between its lines, "as `spacing`" by default. The other spare
    /// tail byte under `rich-style`; none without it.
    pub line_gap: LineGap,
    /// Whether this node and everything under it participates in the
    /// frame.
    ///
    /// `false` means: the subtree resolves to zero size, takes no gap,
    /// Fill or Flexible share, line slot or grid column in a derived row,
    /// column or flow, is not cross-stretched by its parent, records no
    /// drawing commands, and fails every hit test. All five are enforced
    /// — `crates/fulgurite/tests/visible.rs` asserts each clause of this
    /// sentence for a hidden container, a hidden leaf and a hidden derived
    /// enum. The gap and the share were taken until M91 (R-macros-3), and
    /// a derived enum hid only its own slot (R-macros-1).
    ///
    /// Until 2026-09-02 none of them were. No leaf read this field at
    /// all, and the derive zeroed only the container's own slot, so
    /// descendants kept the previous frame's geometry and were painted
    /// at it. `Option`'s separate `hide()` path did the right thing, so
    /// two mechanisms disagreed. `docs/plan-review-fixes.md` F1.6.
    ///
    /// **Not by an `Either`'s own node**, measured 2026-09-15: it forwards
    /// layout to the branch it shows and resolves no style of its own, so
    /// `visible: false` on it changes nothing. Hide the branch instead.
    /// The sheet lint reports such a rule (M25/T25.2,
    /// `docs/results-appearance.md`).
    pub visible: bool,
    /// Whether this node and everything under it **refuses input** —
    /// M57/A16 (`docs/plan-widget-fixes.md`).
    ///
    /// A disabled node is not hit, not focused and not activated, and
    /// neither is anything inside it; it paints at a reduced alpha so it
    /// reads as unavailable, and the agent publishes it as disabled. No
    /// widget had any way to say this (`docs/widget-audit.md` X12). Free:
    /// it takes a byte of the padding `border_width`'s slot already had,
    /// and `Style` stayed 80 bytes at M57 (84 since M82; `tests/focus.rs`
    /// and `tests/cursor.rs` assert the current size).
    pub disabled: bool,
}

impl Default for Style {
    fn default() -> Self {
        Style {
            width: Length::Shrink,
            height: Length::Shrink,
            padding: Edges::ZERO,
            limits: Limits::NONE,
            margin: Margin::NONE,
            spacing: 0.0,
            color: crate::display::Color::BLACK,
            background: crate::display::Color::TRANSPARENT,
            radius: 0.0,
            font_size: 16.0,
            font_weight: 400.0,
            shadow: 0.0,
            shadow_color: crate::display::SHADOW_COLOR,
            shadow_offset: ShadowOffset::DROP,
            pressed_dim: 0.0,
            hover_dim: 0.0,
            align: Align::Start,
            focus_ring: 2,
            border_width: 0,
            border_color: crate::display::Color::TRANSPARENT,
            line_height: 0,
            text_flow: TextFlow::DEFAULT,
            background_fill: 0,
            transition: 0,
            opacity: Opacity::OPAQUE,
            arrange: Arrange::NONE,
            line_gap: LineGap::AS_SPACING,
            cursor: Cursor::Default,
            visible: true,
            disabled: false,
        }
    }
}

/// A widget kind's own defaults, before any rule applies. Emitted by the
/// derive from `#[widget(...)]` and returned by leaves.
pub type Defaults = Style;

/// Everything the cascade needs about a node that **cannot vary per
/// instance**: its kind name and its own defaults.
///
/// # Why this is not read off the live tree
///
/// It was, until M24/T24.0, through `Node::kind_name` and
/// `Node::defaults` — whose rustdoc has said since F3.2 that the answer
/// *"must depend only on the type, never on `self`'s current state"*.
/// A fact that cannot vary per instance, reachable only through an
/// instance, is stored in the wrong place, and the cost of that was
/// exact: **a hidden subtree has no live node to ask.**
/// `Option::<W>::node` returns the `Option` when `None`, and the enum
/// switch returns the enum itself for an inactive variant's indices —
/// deliberately, so the agent can walk them. So those nodes cascaded
/// from the *container's* kind and defaults. A `CheckBox`'s
/// `Fixed(24.0)` became `Shrink`, which on screen is a control with no
/// size of its own: a widget that looks like a label
/// (`docs/plan-select.md` §1).
///
/// `Selector::Id` never had the problem, because `wid` lives in the
/// const [`crate::desc::NodeDesc`]. This puts the other two inputs
/// where that one always was.
///
/// # `fn() -> Style`, not `Style`
///
/// Forced, not chosen: every `defaults()` body in the tree ends
/// `..Style::default()`, and `Default::default` is not a `const fn`. A
/// thunk costs one pointer per node of `.rodata` and leaves the bodies
/// reading exactly as they did.
#[derive(Clone, Copy)]
pub struct Seed {
    /// The kind name a [`Selector::Kind`] rule matches.
    pub kind: &'static str,
    /// This kind's defaults, before any rule applies.
    pub defaults: fn() -> Style,
    /// The [`Style`] fields this kind's layout and paint actually read —
    /// M25/T25.2.
    ///
    /// What the sheet lint ([`lint_sheet_deep`]) compares a rule against:
    /// a rule setting a field that no node it matches reads is a rule
    /// that compiles and changes nothing. [`Seed::new`] requires the mask
    /// (M26/T26.15); [`Fields::ALL`] comes only from [`Seed::unlinted`],
    /// which never produces a finding and is the lint's off switch,
    /// spelled. `crates/fulgurite-widgets/tests/style_reads.rs` measures
    /// every declared mask against what the kind's output actually does.
    pub reads: Fields,
    /// Which of this kind's colours are **palette roles** rather than
    /// the literal values `defaults` returns — M57/A8
    /// (`docs/plan-widget-fixes.md`).
    ///
    /// Applied by the cascade after `defaults` and before any rule, against
    /// the host's palette, so a widget's own colours follow
    /// `Host::set_palette` with no stylesheet rule at all. Until this, the
    /// palette reached a node only through a rule's `color_role`, and the
    /// widgets' `const fn` defaults were light-palette literals: every
    /// application had to restyle every kind for dark mode, and the
    /// showcase did it for four, so a label read 1.30:1 and a card stayed
    /// white on a dark page (`docs/widget-audit.md` X6). A rule still
    /// overrides a role, literal or role, because rules apply after.
    pub roles: SeedRoles,
    /// Whether this kind's `align` is **vertical** — M91, R-l-5.
    ///
    /// `Style::align` is cross-axis alignment, and a row's cross axis is
    /// vertical (a stack's is both). A right-to-left locale mirrors what
    /// is horizontal, so [`crate::i18n::mirror_styles`] leaves such a
    /// kind's `align` alone; it swapped every one, and a top-aligned
    /// toolbar came out bottom-aligned. Set by the derive for `row` and
    /// `stack` ([`Seed::align_vertical`]); `false` otherwise. Fits in the
    /// padding after `roles`, so a seed is no larger.
    pub align_vertical: bool,
}

/// The colours of a [`Seed`] that are palette roles — M57/A8.
///
/// Three bytes, not a [`Patch`]: a seed is a static per widget kind, and
/// these are the only three colour fields `Style` has.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SeedRoles {
    pub color: Option<Role>,
    pub background: Option<Role>,
    pub border: Option<Role>,
}

impl SeedRoles {
    pub const NONE: SeedRoles = SeedRoles { color: None, background: None, border: None };

    pub const fn color(mut self, r: Role) -> Self {
        self.color = Some(r);
        self
    }

    pub const fn background(mut self, r: Role) -> Self {
        self.background = Some(r);
        self
    }

    pub const fn border(mut self, r: Role) -> Self {
        self.border = Some(r);
        self
    }

    /// Resolve these roles into `s` against `palette`.
    pub fn apply(&self, s: &mut Style, palette: &Palette) {
        if let Some(r) = self.color {
            s.color = palette.get(r);
        }
        if let Some(r) = self.background {
            s.background = palette.get(r);
        }
        if let Some(r) = self.border {
            s.border_color = palette.get(r);
        }
    }
}

impl Seed {
    /// **The mask is required** (M26/T26.15).
    ///
    /// ```
    /// # use fulgurite::style::{Fields, Seed, Style};
    /// fn defaults() -> Style { Style::default() }
    /// const S: Seed = Seed::new("mine", defaults, Fields::of(&[Fields::WIDTH]));
    /// ```
    ///
    /// A widget that declares no mask does not compile — which is the
    /// whole point, because the mask it used to get by default was the
    /// lint's off switch:
    ///
    /// ```compile_fail
    /// # use fulgurite::style::{Seed, Style};
    /// fn defaults() -> Style { Style::default() }
    /// const S: Seed = Seed::new("mine", defaults);
    /// ```
    ///
    /// It used to default to [`Fields::ALL`], and this constructor's own
    /// rustdoc called that deliberate: a kind that has not declared its
    /// reads "is not linted rather than wrongly linted". That reasoning
    /// is reversed here. `ALL` is the `W1010` lint's **off switch**, and
    /// it was what a *new* widget got by doing nothing — so the one
    /// widget most likely to have a mistargeted rule was the one the
    /// lint could not speak about. An opt-out should be spelled, which
    /// is what [`Seed::unlinted`] is for.
    ///
    /// Source-breaking for out-of-tree widgets, and taken deliberately:
    /// the seeds array is a required associated const, so a third-party
    /// impl cannot avoid this constructor. Every widget in this
    /// repository already declared a mask — 53 of the 57 call sites —
    /// and the four that did not are `Seed::WIDGET` and three test
    /// fixtures.
    ///
    /// **`reads` gains [`Fields::OPACITY`]** where the build honours an
    /// opacity (M63/T63.4): the node's parent applies it, so every kind
    /// that stamps its state through [`crate::ops::record_painted`] reads it
    /// without saying so. [`Seed::unfaded`] takes it off.
    pub const fn new(kind: &'static str, defaults: fn() -> Style, reads: Fields) -> Seed {
        Seed { kind, defaults, reads: reads.union(Fields::OPACITY_HONOURED), roles: SeedRoles::NONE, align_vertical: false }
    }

    /// This seed **without** [`Fields::OPACITY`] — M63/T63.4: for a kind
    /// whose own node paints nothing (a spacer) or resolves no paint state
    /// (an `Either`'s own node forwards to its branch), so an opacity rule
    /// on it does nothing and the sheet lint says so.
    pub const fn unfaded(mut self) -> Seed {
        self.reads = self.reads.minus(Fields::OPACITY);
        self
    }

    /// This seed with a vertical `align` — M91, R-l-5. See
    /// [`Seed::align_vertical`](field@Seed::align_vertical).
    pub const fn align_vertical(mut self) -> Seed {
        self.align_vertical = true;
        self
    }

    /// This seed with `roles` for its colours — M57/A8. See
    /// [`Seed::roles`](field@Seed::roles).
    pub const fn with_roles(mut self, roles: SeedRoles) -> Seed {
        self.roles = roles;
        self
    }

    /// This kind's style before any rule: its defaults with its roles
    /// resolved against `palette`. Every place that seeds a style from a
    /// seed goes through this, so none can forget the roles.
    pub fn style(&self, palette: &Palette) -> Style {
        let mut s = (self.defaults)();
        self.roles.apply(&mut s, palette);
        s
    }

    /// A seed that opts **out** of the `W1010` lint, spelled.
    ///
    /// For the cases where "reads everything" is the honest answer
    /// rather than an omission: [`Seed::WIDGET`], the padding slots a
    /// wrapper's table carries, and a test fixture that is not about
    /// styling.
    pub const fn unlinted(kind: &'static str, defaults: fn() -> Style) -> Seed {
        Seed { kind, defaults, reads: Fields::ALL, roles: SeedRoles::NONE, align_vertical: false }
    }


    /// The seed of a node that declares nothing — [`crate::widget::Node`]'s
    /// own defaults, spelled as a type-level fact.
    pub const WIDGET: Seed = Seed::unlinted("widget", plain_style);
}

/// `Style::default` as a plain `fn` item, so [`Seed`] can hold it.
pub fn plain_style() -> Style {
    Style::default()
}

// ---- which fields a kind reads — M25/T25.2 ---------------------------

/// A set of [`Style`] fields, one bit each, in [`Patch`]'s order.
///
/// Two uses: what a [`Patch`] sets ([`Patch::fields`]) and what a kind
/// reads ([`Seed::reads`]). The difference between the two is a rule
/// that does nothing, which is the failure the sheet lint exists for —
/// `Kind("checkbox")` with a `font_weight` compiled and changed nothing
/// before it, and so did every rule naming a kind the tree does not
/// have.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Fields(u32);

impl Fields {
    pub const NONE: Fields = Fields(0);
    pub const WIDTH: Fields = Fields(1 << 0);
    pub const HEIGHT: Fields = Fields(1 << 1);
    pub const PADDING: Fields = Fields(1 << 2);
    pub const SPACING: Fields = Fields(1 << 3);
    pub const ALIGN: Fields = Fields(1 << 4);
    pub const CURSOR: Fields = Fields(1 << 5);
    pub const FOCUS_RING: Fields = Fields(1 << 6);
    pub const VISIBLE: Fields = Fields(1 << 7);
    pub const COLOR: Fields = Fields(1 << 8);
    pub const BACKGROUND: Fields = Fields(1 << 9);
    pub const RADIUS: Fields = Fields(1 << 10);
    pub const FONT_SIZE: Fields = Fields(1 << 11);
    pub const FONT_WEIGHT: Fields = Fields(1 << 12);
    pub const SHADOW: Fields = Fields(1 << 13);
    pub const PRESSED_DIM: Fields = Fields(1 << 14);
    pub const HOVER_DIM: Fields = Fields(1 << 15);
    /// `border_width` and `border_color`, as one bit.
    ///
    /// **One bit for two fields, because they are one property**: a
    /// width with no colour draws nothing and a colour with no width is
    /// invisible, so a node that reads either reads both and a rule that
    /// sets either sets a border. They arrived in T27.1 and this did
    /// not, so a rule that set *only* a border reported the empty set
    /// and the lint's claim — no rule in this sheet is a no-op — was
    /// silently false for every border rule (M27/T27.11).
    ///
    /// The seventeenth bit is why `Fields` is a `u32`: the first sixteen
    /// were all taken.
    pub const BORDER: Fields = Fields(1 << 16);
    /// What a row's look carries (M64/T64.15): its background, its text
    /// colour and its border colour, the only fields a rule on a row
    /// template's root reaches a row with. Not a bit of its own.
    pub const ROW_LOOK: Fields = Fields(Fields::COLOR.0 | Fields::BACKGROUND.0 | Fields::BORDER.0);
    /// [`Style::line_height`] — M80/T80.2. The next free bit when it
    /// landed: `Label`, `TextArea` and `RichText` declare it, so the
    /// lint reports a rule that sets it on anything else rather than let
    /// it be a silent no-op.
    pub const LINE_HEIGHT: Fields = Fields(1 << 17);
    /// [`Style::text_flow`]'s overflow — M80/T80.3, the next free bit when it landed.
    /// `Label` and `AppBar` declare it.
    pub const OVERFLOW: Fields = Fields(1 << 18);
    /// [`Style::background_fill`] — M82/T82.3, the next free bit when it
    /// landed. Declared by every kind whose `paint` calls
    /// [`crate::ops::fill`] (the derive's containers, `Repeat`, and the
    /// widgets that draw a border); a rule setting it on any other kind is
    /// a `W1010` finding.
    pub const BACKGROUND_FILL: Fields = Fields(1 << 19);
    /// [`Style::transition`] — M86/T86.1, the next free bit when it
    /// landed. Declared by every seed that declares
    /// [`Fields::HOVER_DIM`] or [`Fields::PRESSED_DIM`]: a transition moves
    /// the shade those fields give, so a kind with no shade has nothing to
    /// move and a rule setting it there is a `W1010` finding.
    pub const TRANSITION: Fields = Fields(1 << 20);
    /// [`Style::margin`] — M63/T63.2, the next free bit when it landed, and
    /// **the one bit with another meaning on a seed**. A [`Patch`] sets it
    /// when it sets a margin; a [`Seed`] declares it when its kind *honours
    /// its children's margins*, because a margin is read by the layout
    /// around a node, not by the node. So [`lint_sheet_deep`] judges a
    /// margin rule by the matched node's parent, and the derived axes
    /// declare it ([`Fields::MARGIN_HONOURED`]).
    pub const MARGIN: Fields = Fields(1 << 21);
    /// [`Fields::MARGIN`] in a build that honours margins
    /// ([`crate::ops::HONOURS_MARGIN`]), and nothing in one that does not —
    /// what the derive's seeds declare, so the firmware's lint reports a
    /// margin that its layout ignores.
    pub const MARGIN_HONOURED: Fields =
        if crate::ops::HONOURS_MARGIN { Fields::MARGIN } else { Fields::NONE };
    /// [`Style::text_flow`]'s alignment — M63/T63.3, the next free bit when it landed.
    /// `Label` alone declares it: a kind that places a caret or a selection
    /// from the line's start would draw it beside its glyphs.
    pub const TEXT_ALIGN: Fields = Fields(1 << 22);
    /// [`Style::opacity`] — M63/T63.4, the next free bit when it landed.
    /// **Declared for every kind by [`Seed::new`]**, because a node's
    /// parent applies it ([`crate::ops::paint_child`]) and every layout that
    /// resolves through [`crate::ops::record_painted`] stamps it: a kind
    /// whose own node draws nothing or resolves no paint state (a spacer,
    /// an `Either`'s own node) says so with [`Seed::unfaded`]. Added only
    /// where the build applies an opacity ([`Fields::OPACITY_HONOURED`], the
    /// opt-in `opacity` feature), so a rule setting it in any other build is
    /// a `W1010` finding.
    pub const OPACITY: Fields = Fields(1 << 23);
    /// [`Fields::OPACITY`] where the build honours an opacity
    /// ([`crate::ops::HONOURS_OPACITY`]), and nothing where it does not.
    pub const OPACITY_HONOURED: Fields =
        if crate::ops::HONOURS_OPACITY { Fields::OPACITY } else { Fields::NONE };
    /// [`Style::arrange`]'s justify — M64/T64.9. Declared by a derived row
    /// and column, where the build honours it ([`Fields::JUSTIFY_HONOURED`]).
    pub const JUSTIFY: Fields = Fields(1 << 24);
    /// [`Fields::JUSTIFY`] where the build honours a justify
    /// ([`crate::ops::HONOURS_JUSTIFY`], `rich-style`), nothing elsewhere.
    pub const JUSTIFY_HONOURED: Fields =
        if crate::ops::HONOURS_JUSTIFY { Fields::JUSTIFY } else { Fields::NONE };
    /// [`Style::line_gap`] — M64/T64.9. Declared by a derived wrap and
    /// grid, where the build honours it ([`Fields::LINE_GAP_HONOURED`]).
    pub const LINE_GAP: Fields = Fields(1 << 25);
    /// [`Fields::LINE_GAP`] where the build honours a line gap
    /// ([`crate::ops::HONOURS_LINE_GAP`], `rich-style`), nothing elsewhere.
    pub const LINE_GAP_HONOURED: Fields =
        if crate::ops::HONOURS_LINE_GAP { Fields::LINE_GAP } else { Fields::NONE };
    /// [`Arrange::align_self`] — M64/T64.10. **Read by the parent's layout,
    /// as [`Fields::MARGIN`] is**: on a seed the bit means "honours its
    /// children's `align-self`", which a derived row, column and stack do
    /// where the build honours one ([`Fields::ALIGN_SELF_HONOURED`]), and the
    /// lint judges a rule setting it by the matched node's parent.
    pub const ALIGN_SELF: Fields = Fields(1 << 26);
    /// [`Fields::ALIGN_SELF`] where the build honours an `align-self`
    /// ([`crate::ops::HONOURS_ALIGN_SELF`]), nothing elsewhere.
    pub const ALIGN_SELF_HONOURED: Fields =
        if crate::ops::HONOURS_ALIGN_SELF { Fields::ALIGN_SELF } else { Fields::NONE };
    /// [`Arrange::overflow`] — M64/T64.11, `.lss`'s `overflow`. Declared by
    /// every derived container, where the build honours it
    /// ([`Fields::BOX_OVERFLOW_HONOURED`]); not by a hand-written one, which
    /// keeps its type's answer.
    pub const BOX_OVERFLOW: Fields = Fields(1 << 27);
    /// [`Fields::BOX_OVERFLOW`] where the build honours an [`Overflow`]
    /// ([`crate::ops::HONOURS_OVERFLOW`], `rich-style`), nothing elsewhere.
    pub const BOX_OVERFLOW_HONOURED: Fields =
        if crate::ops::HONOURS_OVERFLOW { Fields::BOX_OVERFLOW } else { Fields::NONE };
    /// [`TextFlow::decoration`] — M64/T64.12. Declared by `Label` where the
    /// build honours it ([`Fields::TEXT_DECORATION_HONOURED`]).
    pub const TEXT_DECORATION: Fields = Fields(1 << 28);
    /// [`Fields::TEXT_DECORATION`] where the build honours a decoration
    /// ([`crate::ops::HONOURS_TEXT_DECORATION`], `rich-style`), nothing
    /// elsewhere.
    pub const TEXT_DECORATION_HONOURED: Fields =
        if crate::ops::HONOURS_TEXT_DECORATION { Fields::TEXT_DECORATION } else { Fields::NONE };
    pub const ALL: Fields = Fields(u32::MAX);

    /// Every field with its name, for reports and for the tests that
    /// measure a mask field by field.
    pub const EACH: [(Fields, &'static str); 29] = [
        (Fields::WIDTH, "width"),
        (Fields::HEIGHT, "height"),
        (Fields::PADDING, "padding"),
        (Fields::SPACING, "spacing"),
        (Fields::ALIGN, "align"),
        (Fields::CURSOR, "cursor"),
        (Fields::FOCUS_RING, "focus_ring"),
        (Fields::VISIBLE, "visible"),
        (Fields::COLOR, "color"),
        (Fields::BACKGROUND, "background"),
        (Fields::RADIUS, "radius"),
        (Fields::FONT_SIZE, "font_size"),
        (Fields::FONT_WEIGHT, "font_weight"),
        (Fields::SHADOW, "shadow"),
        (Fields::PRESSED_DIM, "pressed_dim"),
        (Fields::HOVER_DIM, "hover_dim"),
        (Fields::BORDER, "border"),
        (Fields::LINE_HEIGHT, "line_height"),
        (Fields::OVERFLOW, "overflow"),
        (Fields::BACKGROUND_FILL, "background_fill"),
        (Fields::TRANSITION, "transition"),
        (Fields::MARGIN, "margin"),
        (Fields::TEXT_ALIGN, "text_align"),
        (Fields::OPACITY, "opacity"),
        (Fields::JUSTIFY, "justify"),
        (Fields::LINE_GAP, "line_gap"),
        (Fields::ALIGN_SELF, "align_self"),
        (Fields::BOX_OVERFLOW, "box_overflow"),
        (Fields::TEXT_DECORATION, "text_decoration"),
    ];

    /// The union of a list — how a widget spells its mask at the
    /// [`Seed`] it declares.
    pub const fn of(list: &[Fields]) -> Fields {
        let mut bits = 0u32;
        let mut k = 0;
        while k < list.len() {
            bits |= list[k].0;
            k += 1;
        }
        Fields(bits)
    }

    pub const fn union(self, other: Fields) -> Fields {
        Fields(self.0 | other.0)
    }

    pub const fn minus(self, other: Fields) -> Fields {
        Fields(self.0 & !other.0)
    }

    /// The fields in both sets.
    pub const fn intersection(self, other: Fields) -> Fields {
        Fields(self.0 & other.0)
    }

    pub const fn contains(self, other: Fields) -> bool {
        self.0 & other.0 == other.0
    }

    pub const fn is_empty(self) -> bool {
        self.0 == 0
    }

    /// The names of the fields in this set.
    pub fn names(self) -> impl Iterator<Item = &'static str> {
        Self::EACH.into_iter().filter(move |(f, _)| self.contains(*f)).map(|(_, n)| n)
    }
}

// ---- status and palette — M25/T25.3 ----------------------------------

/// The colours a theme is made of — data, swapped at runtime — M25/T25.3.
///
/// iced's shape (`docs/plan-appearance.md` §1): a palette is data, and
/// what is drawn is a function of it. Held by the host, and reached two
/// ways: a stylesheet rule names a [`Role`] instead of a colour
/// ([`Patch::color_role`], M25/T25.11) and the cascade resolves it here;
/// and every `layout` sees it through [`crate::LayoutCx::palette`], for a
/// widget that wants a colour no rule sets.
///
/// Named by role, not by hue, so a dark palette is the same names with
/// different values and a sheet written against one reads correctly
/// against the other.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Palette {
    /// The window behind everything.
    pub page: crate::display::Color,
    /// A raised body: a button, a card, a text field.
    pub surface: crate::display::Color,
    /// A control's resting body where it sits straight on the page: an
    /// unchecked box, an unselected radio, a switch's track — M25/T25.5.
    ///
    /// **Not `surface`**, and the difference was paid for once already:
    /// a toggle's resting body in `surface`'s grey is about sixteen levels
    /// from a light page, which is to say invisible (M23). A control has
    /// to be seen before it is checked.
    pub control: crate::display::Color,
    /// Text on `page` or `surface`.
    pub text: crate::display::Color,
    /// Secondary text and hairlines.
    pub muted: crate::display::Color,
    /// The one colour that says "on" or "primary".
    pub accent: crate::display::Color,
    /// Text and marks on `accent`.
    pub on_accent: crate::display::Color,
    /// The keyboard focus ring.
    pub focus: crate::display::Color,
    /// A panel raised off the page: a card, a popup, a dialog, a menu —
    /// M57/A8. White on a light page; a step *lighter* than the page on a
    /// dark one, which is how a dark theme shows elevation.
    pub raised: crate::display::Color,
    /// An edge that has to be seen — a field's border, an outline button,
    /// a divider between panes — at ≥ 3:1 against `page` (WCAG 1.4.11).
    pub border: crate::display::Color,
    /// The unfilled part of a track — a slider's, a progress bar's. A
    /// quiet colour: the *filled* part carries the value, in `accent`.
    /// Also a chip's body, which sits on a surface and needs a ground
    /// that differs from it (M57/B2).
    pub track: crate::display::Color,
    /// A placeholder block — a skeleton — subdued against `raised`.
    pub placeholder: crate::display::Color,
    /// The veil behind a modal: translucent, so the page shows through.
    pub scrim: crate::display::Color,
    /// An alert: a badge's count, a destructive action.
    pub danger: crate::display::Color,
    /// Text and marks on `danger`.
    pub on_danger: crate::display::Color,
    /// **A text selection's highlight** — M64/T64.12: translucent, drawn
    /// under the selected glyphs by `Selectable`, `TextArea` and
    /// `TextInput` when their own `selection_color` is unset. A palette
    /// carries it, not a node: `.lss` sets it in `@theme` as `selection`,
    /// and `selection-color` as a property is refused with that hint.
    /// Each palette's is its `accent` at alpha 64, so the text over it
    /// reads at the palette's own ratio (`palette_contrast.rs`).
    pub selection: crate::display::Color,
}

impl Palette {
    /// The light palette, and the default. Its values are the ones the
    /// widgets' own defaults already use, so a tree that never sets a
    /// palette looks exactly as it did before one existed.
    ///
    /// **Its `accent` and `muted` pass WCAG AA as painted** since
    /// M54/T54.6: measured on the showcase's display list under this
    /// palette, not as a table of role pairs; the values and their ratios
    /// are stated once, in `docs/results-a11y-platform.md`.
    pub const LIGHT: Palette = Palette {
        page: crate::display::Color(255, 255, 255, 255),
        surface: crate::display::Color(226, 232, 240, 255),
        // 3.06:1 on `page` (WCAG 1.4.11) — M57/A8. It was 0xbfc4cc at
        // 1.75:1, which is how an unchecked box, an off switch and an
        // unselected radio came to be the faintest thing on the screen.
        control: crate::display::Color(0x8a, 0x94, 0xa6, 255),
        text: crate::display::Color(15, 23, 42, 255),
        // M54/T54.6: (100, 116, 139) painted secondary text at 3.86:1 on
        // `surface`, 54 runs of the showcase's catalogue; this is the
        // first step down its hue that passes AA there and on `page`.
        muted: crate::display::Color(90, 104, 125, 255),
        // M54/T54.6: (53, 99, 239) was 4.07:1 on `surface`; this is the
        // first step down its own hue that passes AA on every ground the
        // contrast harness reports (`docs/results-a11y-platform.md`).
        accent: crate::display::Color(0x31, 0x5c, 0xde, 255),
        on_accent: crate::display::Color(255, 255, 255, 255),
        focus: crate::display::Color(53, 99, 239, 255),
        raised: crate::display::Color(255, 255, 255, 255),
        border: crate::display::Color(0x83, 0x8d, 0x9f, 255),
        track: crate::display::Color(0xd5, 0xdb, 0xe4, 255),
        placeholder: crate::display::Color(0xe4, 0xe9, 0xf0, 255),
        scrim: crate::display::Color(15, 23, 42, 110),
        danger: crate::display::Color(0xdc, 0x26, 0x26, 255),
        on_danger: crate::display::Color(255, 255, 255, 255),
        selection: crate::display::Color(0x31, 0x5c, 0xde, 64),
    };

    /// The dark palette: the same roles, for a dark page.
    pub const DARK: Palette = Palette {
        page: crate::display::Color(15, 18, 26, 255),
        surface: crate::display::Color(38, 44, 58, 255),
        // 4.0:1 on `page` — M57/A8; it was (74, 82, 99) at 2.4:1.
        control: crate::display::Color(0x6b, 0x75, 0x89, 255),
        text: crate::display::Color(230, 234, 242, 255),
        muted: crate::display::Color(148, 160, 180, 255),
        accent: crate::display::Color(99, 140, 255, 255),
        on_accent: crate::display::Color(10, 14, 24, 255),
        focus: crate::display::Color(130, 170, 255, 255),
        raised: crate::display::Color(0x1f, 0x25, 0x33, 255),
        // 3:1 on `raised` as well as on `page`: a divider sits on a
        // panel as often as on the page (M57/A8, `palette_defaults.rs`).
        border: crate::display::Color(0x6b, 0x75, 0x89, 255),
        track: crate::display::Color(0x39, 0x41, 0x52, 255),
        placeholder: crate::display::Color(0x2c, 0x33, 0x42, 255),
        scrim: crate::display::Color(0, 0, 0, 150),
        danger: crate::display::Color(0xf8, 0x71, 0x71, 255),
        on_danger: crate::display::Color(0x1a, 0x0a, 0x0a, 255),
        selection: crate::display::Color(99, 140, 255, 64),
    };

    /// **The high-contrast palette** — M62/T62.3: black on white, every
    /// pair a user reads at **7:1 or more** (WCAG 1.4.6, AAA), where
    /// [`Palette::LIGHT`] and [`Palette::DARK`] hold 4.5:1. Which pairs are
    /// read, and their ratios, are a gate:
    /// `crates/fulgurite-shell/tests/palette_contrast.rs` names each pair
    /// and measures it with the shell's contrast helper. `track`,
    /// `placeholder` and the translucent `scrim` are no text's ground and
    /// are not held to it.
    pub const HIGH_CONTRAST: Palette = Palette {
        page: crate::display::Color(0xff, 0xff, 0xff, 255),
        surface: crate::display::Color(0xf2, 0xf2, 0xf2, 255),
        control: crate::display::Color(0x3b, 0x3b, 0x3b, 255),
        text: crate::display::Color(0x00, 0x00, 0x00, 255),
        muted: crate::display::Color(0x33, 0x33, 0x33, 255),
        accent: crate::display::Color(0x00, 0x40, 0xb0, 255),
        on_accent: crate::display::Color(0xff, 0xff, 0xff, 255),
        focus: crate::display::Color(0x00, 0x00, 0x00, 255),
        raised: crate::display::Color(0xff, 0xff, 0xff, 255),
        border: crate::display::Color(0x00, 0x00, 0x00, 255),
        track: crate::display::Color(0xbd, 0xbd, 0xbd, 255),
        placeholder: crate::display::Color(0xd9, 0xd9, 0xd9, 255),
        scrim: crate::display::Color(0, 0, 0, 170),
        danger: crate::display::Color(0xa1, 0x00, 0x00, 255),
        on_danger: crate::display::Color(0xff, 0xff, 0xff, 255),
        selection: crate::display::Color(0x00, 0x40, 0xb0, 64),
    };

    /// **The core's palettes by name** — M62/T62.3: what a host publishes
    /// for the agent's `app.setPalette` when its program names none of
    /// its own (`Program::palettes`), and the base each `.lss` `@theme`
    /// block of the same name starts from.
    pub const NAMED: &'static [(&'static str, Palette)] =
        &[("light", Palette::LIGHT), ("dark", Palette::DARK), ("high-contrast", Palette::HIGH_CONTRAST)];

    /// This palette with `role` set to `c` — M62/T62.3, what a `.lss`
    /// `@theme` block lowers to, one call per role it names.
    pub const fn with(mut self, role: Role, c: crate::display::Color) -> Palette {
        match role {
            Role::Page => self.page = c,
            Role::Surface => self.surface = c,
            Role::Control => self.control = c,
            Role::Text => self.text = c,
            Role::Muted => self.muted = c,
            Role::Accent => self.accent = c,
            Role::OnAccent => self.on_accent = c,
            Role::Focus => self.focus = c,
            Role::Raised => self.raised = c,
            Role::Border => self.border = c,
            Role::Track => self.track = c,
            Role::Placeholder => self.placeholder = c,
            Role::Scrim => self.scrim = c,
            Role::Danger => self.danger = c,
            Role::OnDanger => self.on_danger = c,
            Role::Selection => self.selection = c,
        }
        self
    }

    /// The colour this palette gives `role`.
    pub const fn get(&self, role: Role) -> crate::display::Color {
        match role {
            Role::Page => self.page,
            Role::Surface => self.surface,
            Role::Control => self.control,
            Role::Text => self.text,
            Role::Muted => self.muted,
            Role::Accent => self.accent,
            Role::OnAccent => self.on_accent,
            Role::Focus => self.focus,
            Role::Raised => self.raised,
            Role::Border => self.border,
            Role::Track => self.track,
            Role::Placeholder => self.placeholder,
            Role::Scrim => self.scrim,
            Role::Danger => self.danger,
            Role::OnDanger => self.on_danger,
            Role::Selection => self.selection,
        }
    }
}

/// One of a [`Palette`]'s colours, by name — what a stylesheet rule sets
/// when it themes rather than paints (M25/T25.11).
///
/// A rule that says `color_role(Role::Text)` resolves to whatever the
/// host's palette calls text, and resolves again when the palette is
/// swapped; a rule that says `color(INK)` keeps `INK` under every
/// palette. One byte, so a sheet of them costs what a sheet of colours
/// did.
///
/// `#[non_exhaustive]` (M92/T92.23, R-g-trait-8): M57/A8 added seven
/// roles at once, and a crate outside this workspace that matched them
/// all would not have compiled afterwards.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Role {
    Page,
    Surface,
    Control,
    Text,
    Muted,
    Accent,
    OnAccent,
    Focus,
    Raised,
    Border,
    Track,
    Placeholder,
    Scrim,
    Danger,
    OnDanger,
    /// A text selection's highlight — M64/T64.12 ([`Palette::selection`]).
    Selection,
}

/// One entry of a program's fill table — M82/T82.3
/// (`docs/plan-paint-vocabulary.md`, "A gradient in `Style` is an index").
///
/// A node selects it with [`Style::background_fill`]: `n` is entry
/// `n - 1`. `stops` holds the colours as written; a stop whose `roles`
/// slot is `Some` takes that [`Role`]'s colour from the host's palette
/// instead, by [`Fill::resolve`], which `Host::set_fills` and
/// `Host::set_palette` run — so a fill themes the way a role-named
/// `background` does (M25/T25.11). `shape` is resolution-free
/// ([`GradShape`](crate::display::GradShape)), so a `const` entry needs
/// no node size.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Fill {
    pub stops: crate::display::Stops,
    pub roles: [Option<Role>; crate::display::MAX_STOPS],
    pub shape: crate::display::GradShape,
}

impl Fill {
    /// A fill of literal stops, no role.
    pub const fn new(stops: crate::display::Stops, shape: crate::display::GradShape) -> Fill {
        Fill { stops, roles: [None; crate::display::MAX_STOPS], shape }
    }

    /// The same fill with stop `k`'s colour taken from `role`.
    pub const fn role(mut self, k: usize, role: Role) -> Fill {
        self.roles[k] = Some(role);
        self
    }

    /// The fill as painted under `palette`: every role-named stop's colour
    /// replaced by the palette's, the rest untouched.
    pub fn resolve(&self, palette: &Palette) -> Fill {
        let mut out = *self;
        for (k, r) in self.roles.iter().enumerate() {
            if let Some(role) = r {
                out.stops.color[k] = palette.get(*role);
            }
        }
        out
    }
}

impl Default for Palette {
    fn default() -> Self {
        Palette::LIGHT
    }
}

// ---- selectors and rules ----------------------------------------------

/// What a rule matches on: id, class and kind, the three axes Lumen's
/// `.lss` cascade uses too, all static per node, so matching is a table
/// scan with no allocation; and, in a compound, a state
/// ([`Simple::State`], M62/T62.7a), read from the [`Interaction`] the
/// cascade is handed.
///
/// The four simple variants are one part each. [`Selector::Complex`] is a
/// compound of several (`#card.wide`, `button.primary`), held by
/// reference so that `Selector` stays the size of a simple one and a sheet
/// without a compound links the same bytes (M62/T62.5,
/// `docs/lss-selectors-decision.md` §1.3).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Selector {
    /// `#save` — an author id.
    Id(&'static str),
    /// `.row` — a class.
    Class(&'static str),
    /// `label` — a widget kind name.
    /// A widget kind, as [`Node::kind_name`](crate::widget::Node::kind_name)
    /// reports it — **and the two are not spelled alike**. Built-in
    /// leaves are lowercase (`label`, `button`, `fixed`, `spacer`);
    /// derived containers use the struct's own ident (`Ui`, `Controls`).
    /// So `Selector::Kind("label")` and `Selector::Kind("Ui")` are both
    /// correct. Documented nowhere until 2026-09-02
    /// (`docs/plan-review-fixes.md` F7.5).
    Kind(&'static str),
    /// Everything.
    Any,
    /// Several parts on one node, every one of which must hold
    /// (M62/T62.5). Build one with [`Complex::new`], whose `const`
    /// constructor computes the specificity once:
    /// `Selector::Complex(&Complex::new(&[Simple::Id("card"), Simple::Class("wide")], &[]))`;
    /// with steps to its left, a selector with combinators (M62/T62.6).
    Complex(&'static Complex),
}

/// One part of a [`Complex`] selector: [`Selector`]'s four simple
/// variants, and a [`StateSet`] (M62/T62.7a).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Simple {
    Id(&'static str),
    Class(&'static str),
    Kind(&'static str),
    Any,
    /// `:hovered`, `:pressed`, `:focused`, `:focus-visible`, the widget
    /// states `:checked`, `:unchecked`, `:expanded`, `:collapsed`
    /// (M62/T62.7b) and `:readonly`, and `:disabled` (M64/T64.6, which the
    /// cascade resolves itself, [`StateSet::DISABLED`]): every state in the
    /// set holds on the node, as the cascade's [`Interaction`] says. Counts as a class in the specificity, as in CSS. **Main-table
    /// nodes only**: an arena's template is styled once for every row, so
    /// the arena cascade treats every state as unmet
    /// (`docs/lss-selectors-decision.md` §3). **Except `:hovered` and
    /// `:selected` on a template's root** (M64/T64.15, §7 there), which the
    /// walks that resolve the template's row looks hold
    /// (`arena::RowLooks`, with `alloc`): they give the rows a look and
    /// never a style.
    State(StateSet),
}

/// **The states a `:state` part names** — M62/T62.7a
/// (`docs/lss-selectors-decision.md` §3.3). A bitset, so one part can name
/// several and a sheet can say, once, which it uses at all
/// ([`Stylesheet::states`]).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct StateSet(u16);

impl StateSet {
    /// No state.
    pub const NONE: StateSet = StateSet(0);
    /// `:hovered` — the pointer is over the node **or over a descendant
    /// of it**, as CSS's `:hover` (the owner, 2026-11-23): the hit node
    /// and every ancestor of it.
    pub const HOVERED: StateSet = StateSet(1);
    /// `:pressed` — the node holds the press latch
    /// ([`InputState::pressed`](crate::event::InputState::pressed), the
    /// index of [`NodeState::pressed`](crate::desc::NodeState::pressed)'s
    /// bit). The node only, not its ancestors, and not `capture`: a button
    /// latches the press and takes no capture. A slider dragged off its
    /// track keeps both until the release (M62/T62.7b checked it:
    /// `fulgurite-shell/tests/state_rules.rs`).
    pub const PRESSED: StateSet = StateSet(2);
    /// `:focused` — the node holds keyboard focus. The node only, as
    /// CSS's `:focus`; the ancestor form (`:focus-within`) is not built.
    pub const FOCUSED: StateSet = StateSet(4);
    /// `:focus-visible` — focused, and the focus came from the keyboard
    /// ([`InputState::focus_visible`](crate::event::InputState::focus_visible)).
    pub const FOCUS_VISIBLE: StateSet = StateSet(8);
    /// The input states, which the host re-cascades on
    /// ([`restyle_states`]).
    pub const INPUT: StateSet = StateSet(1 | 2 | 4 | 8);
    /// `:checked` — a checkbox, switch, radio or chip that is on
    /// (M62/T62.7b). From the widget, through
    /// [`Node::style_state`](crate::widget::Node::style_state).
    pub const CHECKED: StateSet = StateSet(16);
    /// `:unchecked` — the same controls, off. A node that is not a
    /// two-state control is neither.
    pub const UNCHECKED: StateSet = StateSet(32);
    /// `:expanded` — a disclosure or a picker whose list is open.
    pub const EXPANDED: StateSet = StateSet(64);
    /// `:collapsed` — the same, shut.
    pub const COLLAPSED: StateSet = StateSet(128);
    /// `:readonly` — a text field that shows and focuses but edits
    /// nothing (M64/T64.6, `docs/plan-lss-parity.md`): a widget state, from
    /// [`Node::style_state`](crate::widget::Node::style_state), which a
    /// `TextInput` answers from `read_only` and publishes as the agent's
    /// `readOnly` from the same answer.
    pub const READONLY: StateSet = StateSet(256);
    /// The widget states: what a widget answers for itself
    /// ([`Node::style_state`](crate::widget::Node::style_state)), and what
    /// the host keeps a snapshot of ([`Watched`]) — M62/T62.7b; `:readonly`
    /// since M64/T64.6.
    pub const WIDGET: StateSet = StateSet(16 | 32 | 64 | 128 | 256);
    /// `:disabled` — the node's own [`Style::disabled`], **as the rules
    /// that name no `:disabled` resolved it** (M64/T64.6, Q7's two-phase
    /// reading, `docs/plan-lss-parity.md`). Neither an input state nor a
    /// widget state: the cascade resolves `disabled` first and then applies
    /// the `:disabled` rules to the nodes it resolved disabled, in the
    /// same cascade of the node, so it needs no snapshot and no trigger of
    /// its own — whatever re-cascades a node re-decides it. A `:disabled`
    /// rule may not set `disabled` (the cascade would match on its own
    /// output): [`Stylesheet::new`] panics on one, and the `.lss` lowering
    /// refuses it. **The subject only**: in an ancestor step it is unmet,
    /// and the lowering refuses it there. Main-table nodes only, as every
    /// state; and only with `alloc`, as a widget state.
    pub const DISABLED: StateSet = StateSet(512);
    /// `:selected` — **a row's state, never a main-table node's**
    /// (M64/T64.15, `docs/lss-selectors-decision.md` §7): the chosen row of
    /// a `Repeat` (its `current`). Held only on an arena's template root,
    /// in the walks that resolve the arena's row looks
    /// (`arena::RowLooks`, with `alloc`), so a rule naming it styles no
    /// main-table node and no row's style; it gives the row its look. The
    /// main table's matcher refuses it as outside [`StateSet::MAIN`]
    /// (M94/T94.4: it used to count it met).
    pub const SELECTED: StateSet = StateSet(1024);
    /// The row states, `:hovered` and `:selected`: what a rule on a row
    /// template's root may name (M64/T64.15).
    pub const ROW: StateSet = StateSet(1 | 1024);
    /// **The states a main-table node can carry** (M94/T94.4): the input
    /// states, and with `alloc` the widget states and `:disabled`. Not
    /// `:selected`, which only a row-look walk holds on a template's root;
    /// a set naming a state outside this holds on no main-table node.
    pub const MAIN: StateSet = if cfg!(feature = "alloc") {
        StateSet(StateSet::INPUT.0 | StateSet::WIDGET.0 | StateSet::DISABLED.0)
    } else {
        StateSet::INPUT
    };
    /// **The dynamic classes** — M64/T64.8 (`docs/plan-lss-parity.md`):
    /// bit `12 + k` is the `k`-th class a node declares dynamic
    /// (`#[widget_class("value", dynamic("pos", "neg"))]`), on while the
    /// widget's [`Classes`] says so. Never named by a `:state` part: a
    /// `.class` part matches one, through the widget-state snapshot the host
    /// keeps ([`Watched`]), which is what a widget's
    /// [`Node::style_state`](crate::widget::Node::style_state) answers them
    /// in. At most [`Classes::MAX`] a node.
    pub const DYNAMIC: StateSet = StateSet(0xF000);

    /// The dynamic class in slot `k` (below [`Classes::MAX`], which
    /// [`NodeDesc::with_classes`](crate::desc::NodeDesc::with_classes)
    /// holds a node to).
    pub const fn dynamic(k: usize) -> StateSet {
        StateSet(1 << (12 + k))
    }

    /// The raw bits.
    pub const fn bits(self) -> u16 {
        self.0
    }
    pub const fn union(self, other: StateSet) -> StateSet {
        StateSet(self.0 | other.0)
    }
    /// The states in both.
    pub const fn and(self, other: StateSet) -> StateSet {
        StateSet(self.0 & other.0)
    }
    /// The states in `self` and not in `other`.
    pub const fn minus(self, other: StateSet) -> StateSet {
        StateSet(self.0 & !other.0)
    }
    /// [`StateSet::CHECKED`] or [`StateSet::UNCHECKED`], as `on` says.
    pub const fn checked(on: bool) -> StateSet {
        if on {
            StateSet::CHECKED
        } else {
            StateSet::UNCHECKED
        }
    }
    /// [`StateSet::EXPANDED`] or [`StateSet::COLLAPSED`], as `open` says.
    pub const fn expanded(open: bool) -> StateSet {
        if open {
            StateSet::EXPANDED
        } else {
            StateSet::COLLAPSED
        }
    }
    pub const fn intersects(self, other: StateSet) -> bool {
        self.0 & other.0 != 0
    }
    pub const fn contains(self, other: StateSet) -> bool {
        self.0 & other.0 == other.0
    }
    pub const fn is_empty(self) -> bool {
        self.0 == 0
    }
    /// How many states: what the set adds to a selector's specificity.
    pub const fn len(self) -> u16 {
        self.0.count_ones() as u16
    }
}

/// **Which of a node's dynamic classes are on** — M64/T64.8
/// (`docs/plan-lss-parity.md`, Q13 (a)).
///
/// A field declares its dynamic classes in order —
/// `#[widget_class("value", dynamic("pos", "neg"))]` — and bit `k` here is
/// the `k`-th: `Classes::NONE.with(0, n > 0).with(1, n < 0)`. A widget that
/// can carry dynamic classes holds one as a public field (`classes`) and
/// answers it from [`Node::style_state`](crate::widget::Node::style_state)
/// ([`Classes::state`]); the application writes it with `#[bind]`'s value
/// form, `#[bind(ui.value.classes, classes())]`, which compares before it
/// writes. The host keeps what each named node answered beside its widget
/// states (`WidgetStates`, with `alloc`), re-asks it every pump, and re-cascades and
/// marks the subtree of a node whose answer changed in a class some rule
/// names, and nothing else. A dynamic class matches as a class does, with a
/// class's specificity.
///
/// **A derived container keeps its own** (M104/T104.6, GitHub #8):
/// `#[widget(classes = bits)]` names a `Classes` field, which answers its
/// `style_state` and lets the struct declare `#[widget_class(dynamic(..))]`
/// on its own node, at most four, as `NodeDesc::with_classes` allows any
/// node. As a **row template's root** they are the one per-row style a
/// repeater has: the arena cascade resolves the template once per
/// combination of them some rule names (`arena::Arena::style_for`), and
/// `Repeat` lays each row out with the style row its bits pick, so
/// `.selected > label` styles the selected row and no other. Nowhere else
/// in a template: an inner node's classes are every row's.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Classes(u8);

impl Classes {
    /// None on.
    pub const NONE: Classes = Classes(0);
    /// The most dynamic classes one node may declare: four bits of
    /// [`StateSet::DYNAMIC`].
    pub const MAX: usize = 4;

    /// Slot `k` on or off (`k` below [`Classes::MAX`]; past it, nothing).
    pub const fn with(self, k: usize, on: bool) -> Classes {
        if k >= Classes::MAX {
            return self;
        }
        if on {
            Classes(self.0 | 1 << k)
        } else {
            Classes(self.0 & !(1 << k))
        }
    }

    /// Whether slot `k` is on.
    pub const fn has(self, k: usize) -> bool {
        k < Classes::MAX && self.0 & (1 << k) != 0
    }

    /// The bits as [`StateSet::DYNAMIC`]'s: what a widget's `style_state`
    /// answers.
    pub const fn state(self) -> StateSet {
        StateSet((self.0 as u16 & 0xF) << 12)
    }
}

/// **A widget that can carry dynamic classes** — M64/T64.8: it holds a
/// [`Classes`] the application binds and answers it from `style_state`.
/// `#[widget_class(.., dynamic(..))]` on a field asserts its type is one,
/// so a declaration on a widget with nowhere to keep the bits is a build
/// error. `fulgurite-widgets`' `Label` and `Button` are, with `std`.
#[diagnostic::on_unimplemented(
    message = "`{Self}` cannot carry dynamic classes",
    label = "`#[widget_class(.., dynamic(..))]` is declared on a field of this type",
    note = "a widget carries them by holding a `fulgurite::style::Classes` it answers from `style_state` and \
            implementing `HasClasses`; `Label` and `Button` do, with the `std` feature (M64/T64.8)"
)]
pub trait HasClasses {
    /// Named by the derive's assertion; no value.
    const CARRIES_CLASSES: () = ();
}

/// The byte a dynamic class's name starts with in
/// [`NodeDesc::classes`](crate::desc::NodeDesc::classes) — M64/T64.8: the
/// derive stores `dynamic("pos")` as `"\u{1f}pos"`, so a static match,
/// which compares whole names, never meets it, and the `k`-th such entry
/// is slot `k` of [`Classes`]. [`NodeDesc::DYN_CLASSES`](crate::desc::NodeDesc::DYN_CLASSES)
/// says a node has one, so the cascade looks no further on a node without.
pub const DYN_PREFIX: u8 = 0x1f;

/// **Whether this build meets dynamic classes at all** — M64/T64.8: a host
/// build (`alloc` and `rich-style`, which `std` implies). The alloc-tier
/// firmware has a snapshot but no widget that carries the bits
/// (`fulgurite-widgets` gives `Label` and `Button` their `classes` with
/// `std`), so every branch below is compiled out there and its `.text` is
/// what it was.
pub const DYNAMIC_CLASSES: bool = cfg!(all(feature = "alloc", feature = "rich-style"));

/// **How many dynamic classes the root of `table` declares** — M104/T104.6:
/// what sizes a row template's class variants (`arena::Arena::style_for`),
/// `2^count - 1` of them. `0` for an empty table.
pub const fn dyn_class_count(table: &[NodeDesc]) -> usize {
    if table.is_empty() || table[0].flags & NodeDesc::DYN_CLASSES == 0 {
        return 0;
    }
    let (classes, mut k, mut n) = (table[0].classes, 0, 0);
    while k < classes.len() {
        let b = classes[k].as_bytes();
        if !b.is_empty() && b[0] == DYN_PREFIX {
            n += 1;
        }
        k += 1;
    }
    if n > Classes::MAX {
        Classes::MAX
    } else {
        n
    }
}

/// **The dynamic-class bits of a state, as a number** — M104/T104.6: bit
/// `k` for slot `k` of [`Classes`], what picks a row's style row
/// (`arena::Arena::style_for`).
pub const fn dynamic_bits(state: StateSet) -> u8 {
    ((state.0 & StateSet::DYNAMIC.0) >> 12) as u8
}

/// Whether `entry` is the dynamic form of `name`.
pub(crate) const fn is_dyn_of(entry: &str, name: &str) -> bool {
    let (e, n) = (entry.as_bytes(), name.as_bytes());
    if e.len() != n.len() + 1 || e[0] != DYN_PREFIX || n.is_empty() {
        return false;
    }
    let mut i = 0;
    while i < n.len() {
        if e[i + 1] != n[i] {
            return false;
        }
        i += 1;
    }
    true
}

/// The slot of `name` among node `d`'s dynamic classes, if it declares it.
///
/// **Never past [`Classes::MAX`]** (M96/T96.18, R-j-style-5):
/// [`NodeDesc::with_classes`] refuses a fifth, and a node written as a
/// struct literal past it gets no slot rather than a shift past bit 15.
fn dyn_slot(d: &NodeDesc, name: &str) -> Option<usize> {
    if d.flags & NodeDesc::DYN_CLASSES == 0 {
        return None;
    }
    d.classes
        .iter()
        .filter(|c| c.as_bytes().first() == Some(&DYN_PREFIX))
        .position(|c| is_dyn_of(c, name))
        .filter(|&k| k < Classes::MAX)
}

/// **Where the pointer, the press and the focus are**, as the cascade
/// reads them for a `:state` part — M62/T62.7a
/// (`docs/lss-selectors-decision.md` §3.3). Main-table indices, from
/// [`InputState`](crate::event::InputState) ([`Interaction::of`]).
///
/// A host cascades under the interaction in force, so a sheet set or a
/// palette changed while the pointer is over a `:hovered` node keeps that
/// node's hovered style; the driver re-cascades what a change of it
/// reaches ([`restyle_states`]). [`Interaction::NONE`] is a tree nothing
/// has touched: every state unmet, which is what a cascade with no input
/// (a firmware's first frame, a test) means.
///
/// **And the widget states the styles were cascaded under** (M62/T62.7b):
/// a borrowed snapshot, sorted by node, of every main-table node a
/// widget-state compound names (`WidgetStates`, which the host keeps on the `alloc` tier).
/// The matcher reads the snapshot and never the tree, so a cascade entry
/// takes no tree for it, and a sheet with no widget state never meets it.
/// [`Interaction::of`] has none; `Interaction::with_widgets` (`alloc`) lends one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Interaction<'a> {
    // `u32::MAX` for none: three `u32` where three `Option<u32>` were 28 B,
    // and the firmware links this as a constant (`docs/results-lss.md`,
    // "M62/T62.7a").
    hovered: u32,
    pressed: u32,
    focus: u32,
    focus_visible: bool,
    /// Every state holds on every node: the sheet lint's question, "can
    /// this rule match anything", which no single interaction answers.
    all: bool,
    /// The widget states, sorted by node (M62/T62.7b).
    widgets: &'a [Watched],
    /// **The row states held on an arena's template root** (M64/T64.15,
    /// `docs/lss-selectors-decision.md` §7): what the walks that resolve
    /// an arena's row looks lend the matcher, and empty everywhere else,
    /// so an arena cascade still meets every state as unmet. Read only for
    /// an arena's node 0, and only with `alloc`, where arenas exist.
    #[cfg(feature = "alloc")]
    row: StateSet,
}

/// **One node a widget-state rule names, and its state** — M62/T62.7b:
/// an entry of the snapshot [`Interaction`] lends the matcher.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Watched {
    /// The main-table index.
    pub node: u32,
    /// What [`Node::style_state`](crate::widget::Node::style_state)
    /// answered, within [`StateSet::WIDGET`] and [`StateSet::DYNAMIC`].
    pub state: StateSet,
    /// The bits of `state` some rule can see (M64/T64.8): a change of any
    /// other re-cascades nothing.
    mask: StateSet,
    /// Changed since the styles were cascaded: [`restyle_widget_states`]'s
    /// own note between its two passes, false outside it.
    changed: bool,
}

impl Watched {
    /// Node `node`, in state `state`.
    pub const fn new(node: u32, state: StateSet) -> Watched {
        Watched { node, state, mask: StateSet::WIDGET.union(StateSet::DYNAMIC), changed: false }
    }
}

/// [`Interaction`]'s "no node".
const NO_NODE: u32 = u32::MAX;

const fn node_or_none(n: Option<u32>) -> u32 {
    match n {
        Some(n) => n,
        None => NO_NODE,
    }
}

const fn some_node(n: u32) -> Option<u32> {
    if n == NO_NODE {
        None
    } else {
        Some(n)
    }
}

impl Default for Interaction<'_> {
    fn default() -> Self {
        Interaction::NONE
    }
}

impl Interaction<'static> {
    /// Nothing hovered, pressed or focused, and no widget state.
    pub const NONE: Interaction<'static> = Interaction::new(None, None, None, false);
    /// Every state holds — the lint's (`lint_sheet_deep`).
    const ALL: Interaction<'static> = Interaction { all: true, ..Interaction::NONE };

    /// The hit node, the press latch's node, the focused node, and whether
    /// focus is the keyboard's; no widget state.
    pub const fn new(hovered: Option<u32>, pressed: Option<u32>, focus: Option<u32>, focus_visible: bool) -> Interaction<'static> {
        Interaction {
            hovered: node_or_none(hovered),
            pressed: node_or_none(pressed),
            focus: node_or_none(focus),
            focus_visible,
            all: false,
            widgets: &[],
            #[cfg(feature = "alloc")]
            row: StateSet::NONE,
        }
    }

    /// No main-table state, and `row` held on an arena's template root
    /// (M64/T64.15): a row-look walk's, and the lint's for a row.
    #[cfg(feature = "alloc")]
    pub(crate) const fn rows(row: StateSet) -> Interaction<'static> {
        Interaction { row, ..Interaction::NONE }
    }

    /// The interaction `input` holds; no widget state.
    pub fn of(input: &crate::event::InputState) -> Interaction<'static> {
        Interaction::new(input.hovered, input.pressed, input.focus, input.focus_visible)
    }
}

impl<'a> Interaction<'a> {
    /// This interaction with `widgets` as its widget states (M62/T62.7b):
    /// the snapshot the host keeps beside its styles, sorted by node. Only
    /// with `alloc`, where the host keeps one (`WidgetStates`); below it a
    /// widget state is unmet, and [`Stylesheet::new`] refuses a sheet that
    /// names one.
    #[cfg(feature = "alloc")]
    pub const fn with_widgets<'b>(&self, widgets: &'b [Watched]) -> Interaction<'b> {
        Interaction {
            hovered: self.hovered,
            pressed: self.pressed,
            focus: self.focus,
            focus_visible: self.focus_visible,
            all: self.all,
            widgets,
            row: self.row,
        }
    }

    /// The input part alone: what a driver keeps between pumps, whose
    /// widget states live in a snapshot of their own.
    pub const fn input(&self) -> Interaction<'static> {
        Interaction { widgets: &[], ..Interaction::NONE }.with_input(self)
    }

    const fn with_input(self, from: &Interaction<'_>) -> Interaction<'a> {
        Interaction {
            hovered: from.hovered,
            pressed: from.pressed,
            focus: from.focus,
            focus_visible: from.focus_visible,
            all: from.all,
            widgets: self.widgets,
            #[cfg(feature = "alloc")]
            row: self.row,
        }
    }

    /// Whether the input parts agree: the hit node, the press, the focus
    /// and its flag. The widget states are not compared.
    pub const fn same_input(&self, other: &Interaction<'_>) -> bool {
        self.hovered == other.hovered
            && self.pressed == other.pressed
            && self.focus == other.focus
            && self.focus_visible == other.focus_visible
            && self.all == other.all
    }

    /// The widget states lent with this interaction.
    pub const fn widgets(&self) -> &'a [Watched] {
        self.widgets
    }

    /// Whether node `i`'s dynamic class `name` is on (M64/T64.8): declared
    /// on `d`, and its bit set in the snapshot's entry for `i` — or any
    /// declared one, for the lint, for which every state may hold.
    fn dyn_class(&self, d: &NodeDesc, i: usize, name: &str) -> bool {
        let Some(k) = dyn_slot(d, name) else { return false };
        if self.all {
            return true;
        }
        match self.widgets.binary_search_by_key(&(i as u32), |w| w.node) {
            Ok(j) => self.widgets[j].state.intersects(StateSet::dynamic(k)),
            Err(_) => false,
        }
    }

    pub const fn hovered(&self) -> Option<u32> {
        some_node(self.hovered)
    }
    pub const fn pressed(&self) -> Option<u32> {
        some_node(self.pressed)
    }
    pub const fn focus(&self) -> Option<u32> {
        some_node(self.focus)
    }
    pub const fn focus_visible(&self) -> bool {
        self.focus_visible
    }

    /// Whether every state of `set` holds on node `i` of `table`, the
    /// main table. `:hovered` walks up from the hit node: `i` is hovered
    /// when it is the hit node or an ancestor of it. A table is in
    /// pre-order, so a parent's index is below its child's, and the walk
    /// stops once it passes under `i`.
    ///
    /// **A state a main-table node cannot carry never holds** (M94/T94.4,
    /// R-h-style-1): `:selected`, a row's state alone, and below `alloc`
    /// every widget state and `:disabled` (no snapshot and no second
    /// phase). Checked before the lint's every-state-holds, so `W1010`
    /// reports a `label:selected` that only main-table labels could meet.
    /// Every bit used to be met unless a test below refused it, so
    /// `label:selected` styled every main-table label.
    fn holds(&self, set: StateSet, table: &[NodeDesc], i: usize) -> bool {
        if !set.minus(StateSet::MAIN).is_empty() {
            return false;
        }
        if self.all {
            return true;
        }
        // `i` is an index into a table, so it is never `NO_NODE`.
        let at = i as u32;
        if set.intersects(StateSet::PRESSED) && self.pressed != at {
            return false;
        }
        if set.intersects(StateSet::FOCUSED.union(StateSet::FOCUS_VISIBLE)) && self.focus != at {
            return false;
        }
        if set.intersects(StateSet::FOCUS_VISIBLE) && !self.focus_visible {
            return false;
        }
        // The widget states, from the snapshot (M62/T62.7b): a node it does
        // not list meets none of them.
        let widget = set.and(StateSet::WIDGET);
        #[cfg(feature = "alloc")]
        if !widget.is_empty() {
            match self.widgets.binary_search_by_key(&at, |w| w.node) {
                Ok(k) if self.widgets[k].state.contains(widget) => {}
                _ => return false,
            }
        }
        // Without `alloc` no snapshot can be lent (`Interaction::with_widgets`
        // is `alloc`-only), so the search is not linked into a firmware (M62,
        // `scripts/check_text.sh`): `StateSet::MAIN` holds no widget state
        // there, so a set naming one was refused above.
        #[cfg(not(feature = "alloc"))]
        let _ = widget;
        if set.intersects(StateSet::HOVERED) {
            let mut k = self.hovered as usize;
            if k >= table.len() {
                return false;
            }
            while k > i {
                let p = table[k].parent;
                if p == crate::desc::NO_PARENT {
                    return false;
                }
                k = p as usize;
            }
            return k == i;
        }
        true
    }
}

/// How a [`Step`] reaches its node from the one after it: the parent
/// (`a > b`) or any ancestor (`a b`) — M62/T62.6.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Combinator {
    /// `>`: the parent.
    Child,
    /// Whitespace: any ancestor.
    Descendant,
}

/// One compound to the left of a selector's subject, and how it is
/// reached — M62/T62.6. A [`Complex`] holds its steps **nearest ancestor
/// first**: `.x > .y .z` is the subject `.z`, then a descendant step `.y`,
/// then a child step `.x`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Step {
    combinator: Combinator,
    parts: &'static [Simple],
}

impl Step {
    /// `parts > …`: the compound on the parent.
    pub const fn child(parts: &'static [Simple]) -> Step {
        Step { combinator: Combinator::Child, parts }
    }

    /// `parts …`: the compound on some ancestor.
    pub const fn descendant(parts: &'static [Simple]) -> Step {
        Step { combinator: Combinator::Descendant, parts }
    }

    pub const fn combinator(&self) -> Combinator {
        self.combinator
    }

    pub const fn parts(&self) -> &'static [Simple] {
        self.parts
    }
}

/// The most steps a [`Complex`] may have. The matcher recurses once per
/// step, so this bounds its stack on every target; `Complex::new` panics
/// past it and the `.lss` lowering refuses it at `file:line:col`.
pub const MAX_STEPS: usize = 8;

/// A compound selector and the steps to its left (M62/T62.5, T62.6): the
/// subject's parts must all hold on the node, and each step's on the
/// ancestor its combinator reaches. Its fields are private, so the
/// specificity key and the skip flags cannot disagree with the parts:
/// [`Complex::new`] computes them.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Complex {
    subject: &'static [Simple],
    ancestors: &'static [Step],
    key: u16,
    needs: u8,
    /// Every state any part names, the subject's and the steps' — what
    /// [`Stylesheet::states`] unions (M62/T62.7a).
    states: StateSet,
}

/// The key bits of one id, class and kind part: five bits each,
/// (ids, classes, kinds) from the top, so the integer order is the
/// tuple's order and the simple selectors keep id > class > kind > any.
const KEY_ID: u16 = 1 << 10;
const KEY_CLASS: u16 = 1 << 5;
const KEY_KIND: u16 = 1;
/// A part count past this saturates its field. The `.lss` lowering
/// refuses such a selector, so only a hand-written one can reach it.
const KEY_FIELD_MAX: u16 = 31;
/// **The important tier** (M64/T64.5, `docs/plan-lss-parity.md`): the
/// key's top bit, which the three five-bit fields never reach (31 of each
/// is `0x7fff`), so an important rule sorts above every unimportant one,
/// and important rules order among themselves by the fields below it, as
/// unimportant ones do. Set only by [`Complex::important`].
const KEY_IMPORTANT: u16 = 1 << 15;

/// `n`, saturated at [`KEY_FIELD_MAX`].
const fn sat(n: u16) -> u16 {
    if n > KEY_FIELD_MAX {
        KEY_FIELD_MAX
    } else {
        n
    }
}

/// A rule that matches only a node carrying an id ([`Selector::needs`]).
const NEEDS_ID: u8 = 1;
/// A rule that matches only a node carrying a class.
const NEEDS_CLASS: u8 = 2;

impl Complex {
    /// `subject`'s parts, all on one node, below `ancestors` — nearest
    /// first, at most [`MAX_STEPS`] (a `const` panic past it). A compound
    /// with no combinator has no steps: `Complex::new(&[..], &[])`.
    ///
    /// The specificity is the count of id, class and kind parts over the
    /// whole selector, steps included, as in CSS — a state counts as a
    /// class, one per state (M62/T62.7a) — five bits each and
    /// **saturating at 31** — the `.lss` lowering refuses a selector with
    /// more than 31 parts of one class, so only a hand-written selector can
    /// saturate. What a node must carry to match ([`Selector`]'s skip) is
    /// read from the subject alone: `#card .row` needs a class, not an id.
    pub const fn new(subject: &'static [Simple], ancestors: &'static [Step]) -> Complex {
        if ancestors.len() > MAX_STEPS {
            panic!("a selector has at most 8 steps (`style::MAX_STEPS`): the matcher recurses once per step");
        }
        let mut counts = [0u16; 3];
        let mut states = count_parts(subject, &mut counts);
        let mut k = 0;
        while k < ancestors.len() {
            states = states.union(count_parts(ancestors[k].parts, &mut counts));
            k += 1;
        }
        let mut needs = 0u8;
        let mut i = 0;
        while i < subject.len() {
            match subject[i] {
                Simple::Id(s) => {
                    if !s.is_empty() {
                        needs |= NEEDS_ID;
                    }
                }
                Simple::Class(_) => needs |= NEEDS_CLASS,
                Simple::Kind(_) | Simple::Any | Simple::State(_) => {}
            }
            i += 1;
        }
        let key = sat(counts[0]) * KEY_ID + sat(counts[1]) * KEY_CLASS + sat(counts[2]) * KEY_KIND;
        Complex { subject, ancestors, key, needs, states }
    }

    /// **This selector in the important tier** — M64/T64.5, `.lss`'s
    /// `!important` (`docs/plan-lss-parity.md`): its specificity sorts above
    /// every rule not in the tier, and among the tier's rules the parts'
    /// counts and declaration order decide, as they do below it. What it
    /// matches does not change. A sheet is sorted when it is built, so the
    /// tier is a sort key and costs the cascade nothing: a rule's place in
    /// the sheet is its precedence ([`Stylesheet`]). The `.lss` lowering
    /// splits an important declaration off its rule into a rule of its own
    /// with this selector; a simple selector becomes a one-part `Complex`
    /// for it, which matches what the simple one matches.
    ///
    /// ```
    /// use fulgurite::style::{Complex, Selector, Simple};
    /// const PLAIN: Complex = Complex::new(&[Simple::Class("a")], &[]);
    /// const LOUD: Complex = PLAIN.important();
    /// assert!(Selector::Complex(&LOUD).specificity() > Selector::Id("a").specificity());
    /// assert!(LOUD.is_important() && !PLAIN.is_important());
    /// ```
    pub const fn important(self) -> Complex {
        Complex { key: self.key | KEY_IMPORTANT, ..self }
    }

    /// Whether [`Complex::important`] made this selector.
    pub const fn is_important(&self) -> bool {
        self.key & KEY_IMPORTANT != 0
    }

    /// The subject's parts, in the order written.
    pub const fn subject(&self) -> &'static [Simple] {
        self.subject
    }

    /// The steps to the subject's left, nearest ancestor first.
    pub const fn ancestors(&self) -> &'static [Step] {
        self.ancestors
    }

    /// Every state a part names, in the subject or in a step.
    pub const fn states(&self) -> StateSet {
        self.states
    }
}

/// Add `parts`' id, class and kind counts to `counts` — a state counts as
/// a class, one per state, as in CSS — and answer the states they name.
const fn count_parts(parts: &[Simple], counts: &mut [u16; 3]) -> StateSet {
    let mut states = StateSet::NONE;
    let mut i = 0;
    while i < parts.len() {
        match parts[i] {
            Simple::Id(_) => counts[0] += 1,
            Simple::Class(_) => counts[1] += 1,
            Simple::Kind(_) => counts[2] += 1,
            Simple::Any => {}
            Simple::State(s) => {
                counts[1] += s.len();
                states = states.union(s);
            }
        }
        i += 1;
    }
    states
}

impl Selector {
    /// **Specificity, highest wins**: (ids, classes, kinds), compared as a
    /// tuple, packed five bits each into one integer so it compares as
    /// one (M62/T62.5). `Id` is `1 << 10`, `Class` `1 << 5`, `Kind` 1 and
    /// `Any` 0, so the simple selectors keep id > class > kind > any; a
    /// compound adds its parts' bits (see [`Complex::new`]). The top bit is
    /// the important tier ([`Complex::important`], M64/T64.5), above them
    /// all.
    #[inline]
    pub const fn specificity(&self) -> u16 {
        match self {
            Selector::Id(_) => KEY_ID,
            Selector::Class(_) => KEY_CLASS,
            Selector::Kind(_) => KEY_KIND,
            Selector::Any => 0,
            Selector::Complex(c) => c.key,
        }
    }

    /// Every state the selector names (M62/T62.7a): a compound's, and
    /// none for a simple selector.
    #[inline]
    pub const fn states(&self) -> StateSet {
        match self {
            Selector::Complex(c) => c.states(),
            _ => StateSet::NONE,
        }
    }

    /// What a node must carry for this selector to match it: an id, a
    /// class, both or neither — so the cascade can pass over a rule
    /// without testing it. `Id("")` needs no id: it matches every
    /// unnamed node.
    #[inline]
    const fn needs(&self) -> u8 {
        match self {
            Selector::Id(s) => {
                if s.is_empty() {
                    0
                } else {
                    NEEDS_ID
                }
            }
            Selector::Class(_) => NEEDS_CLASS,
            Selector::Kind(_) | Selector::Any => 0,
            Selector::Complex(c) => c.needs,
        }
    }
}

/// What a rule changes. `None` fields — and a mask's unset bits, for the
/// fields stored as a value and a mask ([`Patch::padding_sides`],
/// [`Patch::limits_set`], [`Patch::margin_sides`], [`Patch::shadow_set`]
/// and [`Scalars`]) — leave the cascaded value alone, so rules compose
/// rather than overwrite.
///
/// **A length that cannot be laid out is repaired, and reported** — a
/// non-finite value becomes its field's type default, and a
/// non-finite or negative padding edge or spacing becomes 0 ([`Patch::needs_repair`], M55/T55.5). The agent
/// reports each such field as `W1012`.
///
/// `PartialEq` since M61/T61.2: the `.lss` parity gates compare a sheet
/// `include_lss!` emitted with one read at run time, and with one written
/// by hand (`docs/plan-lss.md`). A derive, so it costs nothing a caller
/// does not call.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Patch {
    pub width: Option<Length>,
    pub height: Option<Length>,
    /// The padding edges this patch sets — **only the sides named in
    /// [`Patch::padding_sides`]**; the others are 0.0 and not applied.
    /// M62/T62.1: an `Edges` and a side mask rather than an
    /// `Option<Edges>`, so a longhand (`padding-left`) composes with the
    /// shorthand in declaration order, as in CSS, and the field is no
    /// larger than before (`docs/plan-lss-selectors.md` T62.1). Set it
    /// through the setters, which keep the two in step.
    pub padding: Edges,
    /// Which of [`Patch::padding`]'s sides this patch sets:
    /// [`Patch::LEFT`], [`Patch::RIGHT`], [`Patch::TOP`], [`Patch::BOTTOM`].
    pub padding_sides: u8,
    /// The size limits and ratio this patch sets — **only those named in
    /// [`Patch::limits_set`]** — M63/T63.1, in the stored encoding
    /// ([`Limits`]), so a rule carries 10 B and a mask rather than five
    /// `Option`s. Set it through the setters, which keep the two in step.
    pub limits: Limits,
    /// Which of [`Patch::limits`] this patch sets: [`Patch::MIN_WIDTH`],
    /// [`Patch::MAX_WIDTH`], [`Patch::MIN_HEIGHT`], [`Patch::MAX_HEIGHT`],
    /// [`Patch::ASPECT_RATIO`].
    pub limits_set: u8,
    /// The margin edges this patch sets — **only the sides named in
    /// [`Patch::margin_sides`]** — M63/T63.2, in [`Patch::padding`]'s shape
    /// (an `Edges` and a side mask, the same [`Patch::LEFT`]… bits), so a
    /// longhand (`margin-left`) composes with the shorthand in declaration
    /// order. As written: the cascade stores each side as whole px
    /// ([`Margin::px`]), and [`Patch::repairs`] reports a negative one.
    pub margin: Edges,
    /// Which of [`Patch::margin`]'s sides this patch sets.
    pub margin_sides: u8,
    /// `spacing`, `radius`, `font_size`, `font_weight`, `shadow`,
    /// `pressed_dim`, `hover_dim` and `line_height` — M64/T64.1, eight bare
    /// `f32`s under one presence byte ([`Scalars`]) rather than eight
    /// `Option<f32>`s, which gave `Patch` its bytes back
    /// (`docs/results-lss-parity.md` §6). Set through the setters
    /// ([`Patch::spacing`] and its siblings); read through
    /// [`Scalars::spacing`] and its siblings.
    pub scalars: Scalars,
    pub align: Option<Align>,
    pub cursor: Option<Cursor>,
    pub focus_ring: Option<u8>,
    pub visible: Option<bool>,
    pub color: Option<crate::display::Color>,
    pub background: Option<crate::display::Color>,
    /// `color`, as a palette role resolved at cascade time (M25/T25.11).
    /// **Wins over `color`** when both are set; the setters clear the
    /// other, so only a struct literal can set both.
    pub color_role: Option<Role>,
    /// `background`, the same way.
    pub background_role: Option<Role>,
    /// [`Style::shadow_color`] — M63/T63.6, applied only when
    /// [`Patch::shadow_set`] has [`Patch::SHADOW_COLOR`]. A colour and a
    /// bit, not an `Option<Color>`, and the offset beside it the same way,
    /// so the two cost `Patch` seven bytes against M63's 168 B bound
    /// (`tests/padding_longhands.rs`, which holds M64/T64.1's 140 B since).
    /// Set it through the setters, which
    /// keep the two in step.
    pub shadow_color: crate::display::Color,
    /// [`Style::shadow_offset`], applied only under
    /// [`Patch::SHADOW_OFFSET`]; already whole px ([`ShadowOffset::px`]).
    pub shadow_offset: ShadowOffset,
    /// Which of [`Patch::shadow_color`] and [`Patch::shadow_offset`] this
    /// patch sets.
    pub shadow_set: u8,
    pub border_width: Option<u8>,
    pub border_color: Option<crate::display::Color>,
    pub border_color_role: Option<Role>,
    /// [`Style::disabled`] — M57/A16.
    pub disabled: Option<bool>,
    /// [`Style::text_flow`]'s overflow — M80/T80.3.
    pub overflow: Option<TextOverflow>,
    /// [`Style::text_flow`]'s alignment — M63/T63.3. One byte with its `None` in the
    /// enum's niche, in tail padding `Patch` already had: it stayed 168 B
    /// on a 64-bit host then (`tests/padding_longhands.rs`).
    pub text_align: Option<TextAlign>,
    /// [`Style::background_fill`] — M82/T82.3: the fill table index, `0`
    /// for none.
    pub background_fill: Option<u8>,
    /// [`Style::transition`] — M86/T86.1: already in tens of ms, as
    /// [`Patch::transition_ms`] rounded it.
    pub transition: Option<u8>,
    /// [`Style::opacity`] — M63/T63.4, as the **fade** [`Patch::opacity`]
    /// computed (255 minus the alpha). **The same byte in every build**, so
    /// a sheet lowers alike on a host and a firmware; stored under
    /// `rich-style` and applied only where the build applies an opacity
    /// ([`crate::ops::HONOURS_OPACITY`]). In the
    /// last two bytes of `Patch`'s tail padding: it stayed 168 B on a 64-bit
    /// host, with nothing left. M64/T64.1's [`Patch::scalars`] gave 28 B
    /// back: 140 B, again with no tail byte free (one more byte makes 144;
    /// `tests/cursor.rs`' K64.1 row, `docs/results-lss-parity.md` §6).
    pub opacity: Option<u8>,
}

impl Patch {
    pub const fn new() -> Patch {
        Patch {
            width: None,
            height: None,
            padding: Edges::ZERO,
            padding_sides: 0,
            limits: Limits::NONE,
            limits_set: 0,
            margin: Edges::ZERO,
            margin_sides: 0,
            scalars: Scalars::NONE,
            align: None,
            cursor: None,
            focus_ring: None,
            visible: None,
            color: None,
            background: None,
            color_role: None,
            background_role: None,
            shadow_color: crate::display::SHADOW_COLOR,
            shadow_offset: ShadowOffset::DROP,
            shadow_set: 0,
            border_width: None,
            border_color: None,
            border_color_role: None,
            disabled: None,
            overflow: None,
            text_align: None,
            background_fill: None,
            transition: None,
            opacity: None,
        }
    }

    /// Refuse input, and look it — M57/A16 ([`Style::disabled`]).
    pub const fn disabled(mut self, d: bool) -> Self {
        self.disabled = Some(d);
        self
    }

    pub const fn width(mut self, l: Length) -> Self {
        self.width = Some(l);
        self
    }
    pub const fn height(mut self, l: Length) -> Self {
        self.height = Some(l);
        self
    }
    /// [`Patch::padding_sides`]' bit for the left edge — M62/T62.1.
    pub const LEFT: u8 = 1 << 0;
    /// The right edge's bit.
    pub const RIGHT: u8 = 1 << 1;
    /// The top edge's bit.
    pub const TOP: u8 = 1 << 2;
    /// The bottom edge's bit.
    pub const BOTTOM: u8 = 1 << 3;

    /// All four padding edges: overrides any longhand set before it, and
    /// is overridden by one set after (`padding-left` after `padding`).
    pub const fn padding(mut self, e: Edges) -> Self {
        self.padding = e;
        self.padding_sides = Patch::LEFT | Patch::RIGHT | Patch::TOP | Patch::BOTTOM;
        self
    }

    /// The top edge alone — `.lss` `padding-top` (M62/T62.1).
    pub const fn padding_top(mut self, v: f32) -> Self {
        self.padding.top = v;
        self.padding_sides |= Patch::TOP;
        self
    }

    /// The right edge alone — `.lss` `padding-right`.
    pub const fn padding_right(mut self, v: f32) -> Self {
        self.padding.right = v;
        self.padding_sides |= Patch::RIGHT;
        self
    }

    /// The bottom edge alone — `.lss` `padding-bottom`.
    pub const fn padding_bottom(mut self, v: f32) -> Self {
        self.padding.bottom = v;
        self.padding_sides |= Patch::BOTTOM;
        self
    }

    /// The left edge alone — `.lss` `padding-left`.
    pub const fn padding_left(mut self, v: f32) -> Self {
        self.padding.left = v;
        self.padding_sides |= Patch::LEFT;
        self
    }

    /// [`Patch::limits_set`]' bit for `min_w` — M63/T63.1.
    pub const MIN_WIDTH: u8 = 1 << 0;
    /// The bit for `max_w`.
    pub const MAX_WIDTH: u8 = 1 << 1;
    /// The bit for `min_h`.
    pub const MIN_HEIGHT: u8 = 1 << 2;
    /// The bit for `max_h`.
    pub const MAX_HEIGHT: u8 = 1 << 3;
    /// The bit for the ratio.
    pub const ASPECT_RATIO: u8 = 1 << 4;

    /// The smallest width the node's box may have, in logical px — `.lss`
    /// `min-width` (M63/T63.1, [`Limits`]). Rounded to whole px; `0`, a
    /// negative value or a NaN is no minimum.
    pub const fn min_width(mut self, px: f32) -> Self {
        self.limits = self.limits.with(Patch::MIN_WIDTH, Limits::px(px));
        self.limits_set |= Patch::MIN_WIDTH;
        self
    }

    /// The largest width — `.lss` `max-width`. Rounded to whole px; `0`, a
    /// negative value or a NaN is **no maximum**, not a zero one.
    pub const fn max_width(mut self, px: f32) -> Self {
        self.limits = self.limits.with(Patch::MAX_WIDTH, Limits::px(px));
        self.limits_set |= Patch::MAX_WIDTH;
        self
    }

    /// The smallest height — `.lss` `min-height`.
    pub const fn min_height(mut self, px: f32) -> Self {
        self.limits = self.limits.with(Patch::MIN_HEIGHT, Limits::px(px));
        self.limits_set |= Patch::MIN_HEIGHT;
        self
    }

    /// The largest height — `.lss` `max-height`; `0` is no maximum.
    pub const fn max_height(mut self, px: f32) -> Self {
        self.limits = self.limits.with(Patch::MAX_HEIGHT, Limits::px(px));
        self.limits_set |= Patch::MAX_HEIGHT;
        self
    }

    /// The box's `width / height` — `.lss` `aspect-ratio: 16 / 9` or
    /// `1.5` (M63/T63.1). Stored as the nearest fraction of two whole
    /// numbers up to 255 ([`Limits::ratio_of`]); `0.0` or a NaN is no ratio.
    pub const fn aspect_ratio(mut self, ratio: f32) -> Self {
        self.limits = self.limits.with_ratio(Limits::ratio_of(ratio));
        self.limits_set |= Patch::ASPECT_RATIO;
        self
    }

    /// All four margin edges — `.lss` `margin` (M63/T63.2, [`Margin`]):
    /// space the **parent** leaves around the node. Overrides any longhand
    /// set before it, as [`Patch::padding`] does. Stored as whole px up to
    /// 255; a negative or non-finite side becomes 0 and is reported
    /// (`W1012`).
    pub const fn margin(mut self, e: Edges) -> Self {
        self.margin = e;
        self.margin_sides = Patch::LEFT | Patch::RIGHT | Patch::TOP | Patch::BOTTOM;
        self
    }

    /// The top margin alone — `.lss` `margin-top` (M63/T63.2).
    pub const fn margin_top(mut self, v: f32) -> Self {
        self.margin.top = v;
        self.margin_sides |= Patch::TOP;
        self
    }

    /// The right margin alone — `.lss` `margin-right`.
    pub const fn margin_right(mut self, v: f32) -> Self {
        self.margin.right = v;
        self.margin_sides |= Patch::RIGHT;
        self
    }

    /// The bottom margin alone — `.lss` `margin-bottom`.
    pub const fn margin_bottom(mut self, v: f32) -> Self {
        self.margin.bottom = v;
        self.margin_sides |= Patch::BOTTOM;
        self
    }

    /// The left margin alone — `.lss` `margin-left`.
    pub const fn margin_left(mut self, v: f32) -> Self {
        self.margin.left = v;
        self.margin_sides |= Patch::LEFT;
        self
    }

    /// The padding edges this patch sets, as `(bit, value)` in
    /// left, right, top, bottom order — what the repair checks read.
    const fn padding_set(&self) -> [(bool, f32); 4] {
        Patch::sides_set(self.padding_sides, self.padding)
    }

    /// The same for the margin (M63/T63.2).
    const fn margin_set(&self) -> [(bool, f32); 4] {
        Patch::sides_set(self.margin_sides, self.margin)
    }

    const fn sides_set(m: u8, e: Edges) -> [(bool, f32); 4] {
        [
            (m & Patch::LEFT != 0, e.left),
            (m & Patch::RIGHT != 0, e.right),
            (m & Patch::TOP != 0, e.top),
            (m & Patch::BOTTOM != 0, e.bottom),
        ]
    }
    pub const fn spacing(mut self, v: f32) -> Self {
        self.scalars = self.scalars.with(Scalars::SPACING, v);
        self
    }
    pub const fn align(mut self, a: Align) -> Self {
        self.align = Some(a);
        self
    }
    pub const fn visible(mut self, v: bool) -> Self {
        self.visible = Some(v);
        self
    }

    /// The pointer shape over the nodes this rule matches (T14.6).
    pub const fn cursor(mut self, c: Cursor) -> Self {
        self.cursor = Some(c);
        self
    }

    /// Width of the focus ring, in logical px; 0 for none (T15.6).
    pub const fn focus_ring(mut self, w: u8) -> Self {
        self.focus_ring = Some(w);
        self
    }

    pub const fn color(mut self, c: crate::display::Color) -> Self {
        self.color = Some(c);
        self.color_role = None;
        self
    }

    pub const fn background(mut self, c: crate::display::Color) -> Self {
        self.background = Some(c);
        self.background_role = None;
        self
    }

    /// The text or mark colour, as whatever the host's palette calls
    /// `role` — re-resolved when the palette changes (M25/T25.11).
    pub const fn color_role(mut self, role: Role) -> Self {
        self.color_role = Some(role);
        self.color = None;
        self
    }

    /// The background, as a palette role (M25/T25.11).
    pub const fn background_role(mut self, role: Role) -> Self {
        self.background_role = Some(role);
        self.background = None;
        self
    }

    pub const fn border_width(mut self, w: u8) -> Self {
        self.border_width = Some(w);
        self
    }

    pub const fn border_color(mut self, c: crate::display::Color) -> Self {
        self.border_color = Some(c);
        self.border_color_role = None;
        self
    }

    /// A border that follows the palette, re-resolved by
    /// `Host::set_palette` like any other role (M25/T25.11).
    pub const fn border_color_role(mut self, role: Role) -> Self {
        self.border_color_role = Some(role);
        self.border_color = None;
        self
    }

    pub const fn radius(mut self, r: f32) -> Self {
        self.scalars = self.scalars.with(Scalars::RADIUS, r);
        self
    }

    pub const fn font_size(mut self, px: f32) -> Self {
        self.scalars = self.scalars.with(Scalars::FONT_SIZE, px);
        self
    }

    pub const fn font_weight(mut self, w: f32) -> Self {
        self.scalars = self.scalars.with(Scalars::FONT_WEIGHT, w);
        self
    }

    /// The drop shadow's spread — how far its falloff reaches past the
    /// box, which CSS calls the blur — **and only that field**: every
    /// `Patch` setter writes one. A later rule's `shadow` keeps an earlier
    /// rule's offset and colour. The whole `.lss` `box-shadow` property,
    /// which replaces all three (M100/T100.32, Q5 (a)), is
    /// [`Patch::box_shadow`].
    pub const fn shadow(mut self, spread: f32) -> Self {
        self.scalars = self.scalars.with(Scalars::SHADOW, spread);
        self
    }

    /// **The whole shadow, as `.lss` `box-shadow` writes it** — M100/T100.32
    /// (R-o-core-style-lss-1, Q5 (a)): the spread ([`Patch::shadow`]), the
    /// offset ([`Patch::shadow_offset`], or the drop for `None`) and the
    /// colour ([`Patch::shadow_color`]),
    /// so a later rule replaces an earlier one whole, as CSS's one property
    /// does. `box-shadow: 12px` is `box_shadow(12.0, None, SHADOW_COLOR)`
    /// and lowers to exactly that; `none` is `box_shadow(0.0, None,
    /// SHADOW_COLOR)`. `None` is the drop, 0.35 × the spread below the box
    /// ([`ShadowOffset::DROP`]), written with [`Patch::SHADOW_OFFSET`] so it
    /// replaces an earlier rule's offset.
    pub const fn box_shadow(self, spread: f32, offset: Option<(f32, f32)>, c: crate::display::Color) -> Self {
        let p = self.shadow(spread).shadow_color(c);
        match offset {
            Some((x, y)) => p.shadow_offset(x, y),
            None => {
                let mut p = p;
                p.shadow_offset = ShadowOffset::DROP;
                p.shadow_set |= Patch::SHADOW_OFFSET;
                p
            }
        }
    }

    /// [`Patch::shadow_set`]'s bit for the colour — M63/T63.6.
    pub const SHADOW_COLOR: u8 = 1 << 0;
    /// Its bit for the offset.
    pub const SHADOW_OFFSET: u8 = 1 << 1;

    /// The shadow's colour — M63/T63.6 ([`Style::shadow_color`]). Records
    /// [`Fields::SHADOW`]. `.lss` spells it as the last term of
    /// `box-shadow: <x> <y> <blur> <colour>`.
    pub const fn shadow_color(mut self, c: crate::display::Color) -> Self {
        self.shadow_color = c;
        self.shadow_set |= Patch::SHADOW_COLOR;
        self
    }

    /// The shadow's offset in logical px, rounded to whole px and saturating
    /// at ±127 ([`ShadowOffset::px`]) — M63/T63.6, replacing the drop of
    /// 0.35 × its spread. Records [`Fields::SHADOW`]. `.lss` spells it as
    /// the first two terms of `box-shadow: <x> <y> <blur> <colour>`, and
    /// refuses a fraction or a value past 127 rather than round it.
    pub const fn shadow_offset(mut self, x: f32, y: f32) -> Self {
        self.shadow_offset = ShadowOffset::px(x, y);
        self.shadow_set |= Patch::SHADOW_OFFSET;
        self
    }

    /// Line height as a multiple of the font size — M80/T80.2. `1.5` is
    /// 1.5×; `0.0` (or anything that rounds to it, a NaN included) is the
    /// measurer's own spacing.
    ///
    /// **Stored as written and rounded by the cascade** to the nearest
    /// sixteenth ([`Style::line_height`]), saturating at 255/16: iced's
    /// default 1.3 becomes 21/16 = 1.3125. A ratio rather than a length,
    /// so it means the same at every display scale.
    pub const fn line_height(mut self, ratio: f32) -> Self {
        self.scalars = self.scalars.with(Scalars::LINE_HEIGHT, ratio);
        self
    }

    /// What a text that does not fit does — M80/T80.3: wrap, or one line
    /// cut with ([`TextOverflow::Ellipsis`]) or without
    /// ([`TextOverflow::Clip`]) a `…`. Read by `Label` and `AppBar`.
    pub const fn overflow(mut self, v: TextOverflow) -> Self {
        self.overflow = Some(v);
        self
    }

    /// Where each line of a text sits across its box — M63/T63.3
    /// ([`TextAlign`]). Read by `Label` only; `.lss` spells it
    /// `text-align: start | center | end`.
    pub const fn text_align(mut self, v: TextAlign) -> Self {
        self.text_align = Some(v);
        self
    }

    /// A line under or through each line of a text — M64/T64.12
    /// ([`TextDecoration`]). Read by `Label` only; `.lss` spells it
    /// `text-decoration: none | underline | line-through`. Records
    /// [`Fields::TEXT_DECORATION`]. Kept and applied under `rich-style`
    /// ([`crate::ops::HONOURS_TEXT_DECORATION`]); a no-op without it.
    #[cfg_attr(not(feature = "rich-style"), allow(unused_mut))]
    pub const fn text_decoration(mut self, v: TextDecoration) -> Self {
        #[cfg(feature = "rich-style")]
        {
            self.scalars.decoration = v as u8 + 1;
        }
        #[cfg(not(feature = "rich-style"))]
        let _ = v;
        self
    }

    /// How opaque the node and its subtree are, from 0.0 to 1.0 — M63/T63.4
    /// ([`Style::opacity`]). Stored as the fade [`fade_of_ratio`] gives:
    /// `round(v × 255)` of alpha, saturating, a NaN opaque. Records
    /// [`Fields::OPACITY`]. `.lss` spells it `opacity: 0.5` or `50%`, and
    /// refuses a value outside the range rather than clamp it.
    pub const fn opacity(mut self, v: f32) -> Self {
        self.opacity = Some(fade_of_ratio(v));
        self
    }

    /// Where a derived row or column puts its free main-axis space —
    /// M64/T64.9 ([`Justify`], [`Style::arrange`]). Records
    /// [`Fields::JUSTIFY`]. `.lss` spells it `justify-content: center`.
    /// Stored and applied under `rich-style` only, a no-op without it.
    #[cfg_attr(not(feature = "rich-style"), allow(unused_mut))]
    pub const fn justify(mut self, j: Justify) -> Self {
        #[cfg(feature = "rich-style")]
        {
            self.scalars.layout = (self.scalars.layout & !Scalars::LAYOUT_JUSTIFY) | (j as u8 + 1);
        }
        #[cfg(not(feature = "rich-style"))]
        let _ = j;
        self
    }

    /// The node's own cross alignment inside a derived row, column or stack,
    /// overriding its parent's `align` — M64/T64.10 ([`Arrange::align_self`]).
    /// Records [`Fields::ALIGN_SELF`], which the sheet lint judges by the
    /// matched node's **parent**. `.lss` spells it `align-self: end`. Kept in
    /// the patch under `rich-style`, and applied and honoured only with the
    /// core's opt-in `margin` feature ([`crate::ops::HONOURS_ALIGN_SELF`]).
    #[cfg_attr(not(feature = "rich-style"), allow(unused_mut))]
    pub const fn align_self(mut self, a: Align) -> Self {
        #[cfg(feature = "rich-style")]
        {
            self.scalars.layout = (self.scalars.layout & !Scalars::LAYOUT_ALIGN_SELF) | ((a as u8 + 1) << 3);
        }
        #[cfg(not(feature = "rich-style"))]
        let _ = a;
        self
    }

    /// Whether a derived container clips its children to its box —
    /// M64/T64.11 ([`Overflow`], [`Arrange::overflow`]). Records
    /// [`Fields::BOX_OVERFLOW`], which only the derive's containers declare.
    /// `.lss` spells it `overflow: clip`. Kept and applied under
    /// `rich-style` ([`crate::ops::HONOURS_OVERFLOW`]); a no-op without it.
    #[cfg_attr(not(feature = "rich-style"), allow(unused_mut))]
    pub const fn box_overflow(mut self, o: Overflow) -> Self {
        #[cfg(feature = "rich-style")]
        {
            self.scalars.layout = (self.scalars.layout & !Scalars::LAYOUT_OVERFLOW) | ((o as u8 + 1) << 6);
        }
        #[cfg(not(feature = "rich-style"))]
        let _ = o;
        self
    }

    /// The gap a derived wrap or grid leaves between its lines, in px —
    /// M64/T64.9 ([`LineGap`], [`Style::line_gap`]): rounded to whole px,
    /// saturating at 254, a negative value or a NaN as 0. Records
    /// [`Fields::LINE_GAP`]. `.lss` spells it `row-gap: 12px`. Stored and
    /// applied under `rich-style` only, a no-op without it.
    #[cfg_attr(not(feature = "rich-style"), allow(unused_mut))]
    pub const fn line_gap(mut self, px: f32) -> Self {
        #[cfg(feature = "rich-style")]
        {
            self.scalars.line_gap = LineGap::px(px).stored();
        }
        #[cfg(not(feature = "rich-style"))]
        let _ = px;
        self
    }

    /// A gradient behind the node: entry `index - 1` of the program's
    /// fill table, `0` for none — M82/T82.3 ([`Style::background_fill`]).
    /// Records [`Fields::BACKGROUND_FILL`]. `.lss` spells it
    /// `background-fill: 1`.
    pub const fn background_fill(mut self, index: u8) -> Self {
        self.background_fill = Some(index);
        self
    }

    /// How long the hover and press shade and the focus ring would take to
    /// move, in ms — M86/T86.1 ([`Style::transition`], which nothing reads
    /// yet). **Rounded to the
    /// nearest 10 ms and saturating at 2,550**, because the field is a
    /// byte of tens of ms; `0` is instant. Records [`Fields::TRANSITION`].
    /// `.lss` spells it `transition-duration: 150ms`, and refuses a value
    /// that is not a multiple of 10 or is above 2,550 rather than round it.
    pub const fn transition_ms(mut self, ms: u16) -> Self {
        let tens = (ms as u32 + 5) / 10;
        self.transition = Some(if tens > 255 { 255 } else { tens as u8 });
        self
    }

    /// How much darker the background goes while pressed (0.0–1.0).
    pub const fn pressed_dim(mut self, v: f32) -> Self {
        self.scalars = self.scalars.with(Scalars::PRESSED_DIM, v);
        self
    }

    /// The same while hovered.
    pub const fn hover_dim(mut self, v: f32) -> Self {
        self.scalars = self.scalars.with(Scalars::HOVER_DIM, v);
        self
    }

    /// Apply the fields this patch sets, as written, its roles resolved
    /// against `palette`. The cascade repairs the result when the sheet
    /// carries a length that cannot be laid out ([`Patch::needs_repair`],
    /// M55/T55.5); this does not. Public since M62/T62.5, for a test that
    /// cascades by another loop and compares (`tests/support/tiers.rs`).
    /// Not `#[inline]`: at about 1.5 KB, every codegen unit that called it
    /// kept a copy of its own (M101/T101.2b).
    pub fn apply_to(&self, s: &mut Style, palette: &Palette) {
        if let Some(v) = self.width {
            s.width = v;
        }
        if let Some(v) = self.height {
            s.height = v;
        }
        if self.padding_sides != 0 {
            let (m, e) = (self.padding_sides, self.padding);
            if m & Patch::LEFT != 0 {
                s.padding.left = e.left;
            }
            if m & Patch::RIGHT != 0 {
                s.padding.right = e.right;
            }
            if m & Patch::TOP != 0 {
                s.padding.top = e.top;
            }
            if m & Patch::BOTTOM != 0 {
                s.padding.bottom = e.bottom;
            }
        }
        // Behind `rich-style` (`ops::HONOURS_LIMITS`), as the layout that
        // reads them is: the firmware applies no limit it cannot honour.
        if crate::ops::HONOURS_LIMITS && self.limits_set != 0 {
            let (m, l) = (self.limits_set, self.limits);
            if m & Patch::MIN_WIDTH != 0 {
                s.limits = s.limits.with(Patch::MIN_WIDTH, l.min_w);
            }
            if m & Patch::MAX_WIDTH != 0 {
                s.limits = s.limits.with(Patch::MAX_WIDTH, l.max_w);
            }
            if m & Patch::MIN_HEIGHT != 0 {
                s.limits = s.limits.with(Patch::MIN_HEIGHT, l.min_h);
            }
            if m & Patch::MAX_HEIGHT != 0 {
                s.limits = s.limits.with(Patch::MAX_HEIGHT, l.max_h);
            }
            if m & Patch::ASPECT_RATIO != 0 {
                s.limits = s.limits.with_ratio(l.ratio);
            }
        }
        // Behind the `margin` feature (`ops::HONOURS_MARGIN`), as the layout
        // that reads it is (M63/T63.2).
        if crate::ops::HONOURS_MARGIN && self.margin_sides != 0 {
            s.margin = s.margin.with(self.margin_sides, self.margin);
        }
        // M64/T64.1: one presence byte for the eight ([`Scalars`]).
        let sc = &self.scalars;
        if let Some(v) = sc.spacing() {
            s.spacing = v;
        }
        if let Some(v) = self.align {
            s.align = v;
        }
        if let Some(v) = self.visible {
            s.visible = v;
        }
        if let Some(v) = self.cursor {
            s.cursor = v;
        }
        if let Some(v) = self.focus_ring {
            s.focus_ring = v;
        }
        if let Some(v) = self.border_width {
            s.border_width = v;
        }
        if let Some(v) = self.disabled {
            s.disabled = v;
        }
        if let Some(r) = self.border_color_role {
            s.border_color = palette.get(r);
        } else if let Some(v) = self.border_color {
            s.border_color = v;
        }
        if let Some(r) = self.color_role {
            s.color = palette.get(r);
        } else if let Some(v) = self.color {
            s.color = v;
        }
        if let Some(r) = self.background_role {
            s.background = palette.get(r);
        } else if let Some(v) = self.background {
            s.background = v;
        }
        if let Some(v) = sc.radius() {
            s.radius = v;
        }
        if let Some(v) = sc.font_size() {
            s.font_size = v;
        }
        if let Some(v) = sc.font_weight() {
            s.font_weight = v;
        }
        if let Some(v) = sc.pressed_dim() {
            s.pressed_dim = v;
        }
        if let Some(v) = sc.hover_dim() {
            s.hover_dim = v;
        }
        if let Some(v) = sc.shadow() {
            s.shadow = v;
        }
        // Behind `rich-style` (`ops::HONOURS_SHADOW_LOOK`), as the paint
        // that reads them is (M63/T63.6).
        if crate::ops::HONOURS_SHADOW_LOOK && self.shadow_set != 0 {
            if self.shadow_set & Patch::SHADOW_COLOR != 0 {
                s.shadow_color = self.shadow_color;
            }
            if self.shadow_set & Patch::SHADOW_OFFSET != 0 {
                s.shadow_offset = self.shadow_offset;
            }
        }
        if let Some(v) = sc.line_height() {
            s.line_height = sixteenths(v);
        }
        if let Some(v) = self.overflow {
            s.text_flow = s.text_flow.with_overflow(v);
        }
        if let Some(v) = self.text_align {
            s.text_flow = s.text_flow.with_align(v);
        }
        // M64/T64.12: beside the alignment, in the same host byte.
        if let Some(v) = self.scalars.text_decoration() {
            s.text_flow = s.text_flow.with_decoration(v);
        }
        if let Some(v) = self.background_fill {
            s.background_fill = v;
        }
        // M64/T64.9: `None` in a build without `rich-style`, so these fold.
        if let Some(v) = sc.justify() {
            s.arrange = s.arrange.with_justify(v);
        }
        if let Some(v) = sc.line_gap() {
            s.line_gap = v;
        }
        // M64/T64.11: the container's clip bit, where the build stores it.
        if let Some(v) = sc.box_overflow() {
            s.arrange = s.arrange.with_overflow(v);
        }
        // Behind the `margin` feature (`ops::HONOURS_ALIGN_SELF`), as the
        // layout that reads it is (M64/T64.10).
        if crate::ops::HONOURS_ALIGN_SELF {
            if let Some(v) = sc.align_self() {
                s.arrange = s.arrange.with_align_self(Some(v));
            }
        }
        if let Some(v) = self.transition {
            s.transition = v;
        }
        // **Stored wherever `Opacity` has a byte** (`rich-style`), applied
        // only under the opt-in `opacity` (`ops::HONOURS_OPACITY`, M63/T63.4):
        // a host keeps a sheet's opacity, which the agent reports, and a
        // firmware has no arm.
        if cfg!(feature = "rich-style") {
            if let Some(v) = self.opacity {
                s.opacity = Opacity::from_fade(v);
            }
        }
    }
}

/// A line-height ratio as [`Style::line_height`]'s byte: the nearest
/// sixteenth, saturating at 255, with a negative ratio or a NaN as 0
/// (the measurer's own spacing) — M80/T80.2. `as u8` saturates and maps
/// NaN to 0, which is exactly the rule, so this needs no branch.
#[inline]
pub fn sixteenths(ratio: f32) -> u8 {
    (ratio * 16.0 + 0.5) as u8
}

/// A length that can be laid out (M55/T55.5).
#[inline]
const fn ok(v: f32) -> bool {
    v.is_finite()
}

/// A padding edge that can be laid out: finite and not negative. There
/// is no negative-margin model, and hit testing assumes a child lies
/// inside its parent.
#[inline]
const fn ok_edge(v: f32) -> bool {
    v.is_finite() && v >= 0.0
}

/// A margin side that is stored as written, near enough: finite, not
/// negative, and at most 255 px, which is what [`Margin`]'s byte holds
/// (M63/T63.2). A fraction is rounded, not reported.
#[inline]
const fn ok_margin(v: f32) -> bool {
    ok_edge(v) && v < 255.5
}

/// One value a patch carries that the cascade will not apply as written
/// — M55/T55.5. Reported by the sheet lint as [`SheetIssue::Repaired`],
/// and by the agent as `W1012`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Repair {
    /// The `Patch` field, by name (`"padding"`, `"spacing"`, ...).
    pub field: &'static str,
    /// The value as written, as bits so the type can be `Eq`.
    bits: u32,
}

impl Repair {
    /// The value as written: non-finite, or a negative padding edge or
    /// spacing.
    pub fn value(&self) -> f32 {
        f32::from_bits(self.bits)
    }
}

impl Patch {
    /// Whether this patch carries a length that cannot be laid out — the
    /// cascade's per-sheet question (M55/T55.5, R16-F5, R16-F6).
    ///
    /// When any rule of a sheet answers yes, the cascade repairs each
    /// node's style after its rules apply: a non-finite length becomes
    /// its field's type default (`Style::default()`'s), and a non-finite
    /// or negative padding edge or spacing becomes 0. The cascade is the one place
    /// author lengths enter, so it is the choke point, and a clean sheet
    /// pays one scan of its rules per cascade and nothing per node.
    /// Nothing is repaired silently: [`Patch::repairs`] is the same test,
    /// reported by the sheet lint as [`SheetIssue::Repaired`] and by the
    /// agent as `W1012`.
    ///
    /// Before, one NaN spacing made most of a tree's `NodeState`
    /// non-finite — every `contains` against a NaN rect is false, so the
    /// window was blank and unclickable with no diagnostic — and a
    /// negative padding widened the content box, so `place` put children
    /// outside their parent, painted and never hit
    /// (`crates/fulgurite-shell/tests/non_finite_style.rs`). Written apart from [`Patch::repairs`] because
    /// it is linked into every build that cascades, firmware included,
    /// and the field names `repairs` reports are the lint's, not the
    /// frame's (`scripts/check_text.sh` bounds what a stylesheet costs).
    ///
    /// A `const fn` since M62/T62.7a: a [`Stylesheet`] asks it once per
    /// rule when it is built, so a `const` sheet answers at compile time
    /// and the cascade never asks per call.
    pub const fn needs_repair(&self) -> bool {
        const fn len(l: Option<Length>) -> bool {
            matches!(l, Some(Length::Fixed(x)) if !ok(x))
        }
        const fn val(v: Option<f32>) -> bool {
            matches!(v, Some(x) if !ok(x))
        }
        // Only the sides the patch sets (M62/T62.1): an unset side is 0.0
        // and never applied.
        // The margin too (M63/T63.2), which its encoding repairs by itself
        // (`Margin::px`); asked here so this stays the same test as
        // `repairs`.
        let (sides, margin) = (self.padding_set(), self.margin_set());
        let mut bad_side = false;
        let mut k = 0;
        while k < sides.len() {
            bad_side |= sides[k].0 && !ok_edge(sides[k].1);
            bad_side |= margin[k].0 && !ok_margin(margin[k].1);
            k += 1;
        }
        len(self.width)
            || len(self.height)
            || bad_side
            // Negative too, as a padding edge (M91, R-core-style-3): a
            // gap below zero places each child back over the one before
            // it, and the last outside its parent.
            || matches!(self.scalars.spacing(), Some(x) if !ok_edge(x))
            || val(self.scalars.radius())
            // Negative too (M95/T95.6, R-i-style-1): no measurer can lay a
            // negative size out; the shell's answered about 1.8e19 px.
            || matches!(self.scalars.font_size(), Some(x) if !ok_edge(x))
            || val(self.scalars.font_weight())
            || val(self.scalars.pressed_dim())
            || val(self.scalars.hover_dim())
            || val(self.scalars.shadow())
    }

    /// Every field this patch sets to a value the cascade repairs — the
    /// same test [`Patch::needs_repair`] applies, one [`Repair`] per field
    /// (a padding reports its first bad edge). M55/T55.5.
    pub fn repairs(&self, report: &mut dyn FnMut(Repair)) {
        let mut bad = |field: &'static str, v: f32| report(Repair { field, bits: v.to_bits() });
        for (field, len) in [("width", self.width), ("height", self.height)] {
            if let Some(Length::Fixed(x)) = len {
                if !ok(x) {
                    bad(field, x);
                }
            }
        }
        if let Some(&(_, v)) = self.padding_set().iter().find(|&&(set, v)| set && !ok_edge(v)) {
            bad("padding", v);
        }
        if let Some(&(_, v)) = self.margin_set().iter().find(|&&(set, v)| set && !ok_margin(v)) {
            bad("margin", v);
        }
        if let Some(v) = self.scalars.spacing().filter(|v| !ok_edge(*v)) {
            bad("spacing", v);
        }
        if let Some(v) = self.scalars.font_size().filter(|v| !ok_edge(*v)) {
            bad("font_size", v);
        }
        for (field, v) in [
            ("radius", self.scalars.radius()),
            ("font_weight", self.scalars.font_weight()),
            ("pressed_dim", self.scalars.pressed_dim()),
            ("hover_dim", self.scalars.hover_dim()),
            ("shadow", self.scalars.shadow()),
        ] {
            if let Some(v) = v {
                if !ok(v) {
                    bad(field, v);
                }
            }
        }
    }
}

impl Patch {
    /// The fields this patch sets — what the sheet lint compares against
    /// the fields a matched kind reads (M25/T25.2).
    pub const fn fields(&self) -> Fields {
        let mut f = 0u32;
        if self.width.is_some() {
            f |= Fields::WIDTH.0;
        }
        if self.height.is_some() {
            f |= Fields::HEIGHT.0;
        }
        // **A limit is judged as the axis it limits** (M63/T63.1): every
        // kind that resolves its box through the kit honours both, so a
        // kind that reads its width reads a width limit, and the ratio
        // moves both axes. `style_reads.rs` holds every kind declaring
        // `WIDTH` or `HEIGHT` to honouring the limits, so the bits need no
        // field of their own.
        if self.limits_set & (Patch::MIN_WIDTH | Patch::MAX_WIDTH | Patch::ASPECT_RATIO) != 0 {
            f |= Fields::WIDTH.0;
        }
        if self.limits_set & (Patch::MIN_HEIGHT | Patch::MAX_HEIGHT | Patch::ASPECT_RATIO) != 0 {
            f |= Fields::HEIGHT.0;
        }
        if self.padding_sides != 0 {
            f |= Fields::PADDING.0;
        }
        // Judged by the matched node's *parent* (M63/T63.2,
        // `lint_sheet_deep`): a margin is read by the layout around it.
        if self.margin_sides != 0 {
            f |= Fields::MARGIN.0;
        }
        if self.scalars.set & Scalars::SPACING != 0 {
            f |= Fields::SPACING.0;
        }
        if self.align.is_some() {
            f |= Fields::ALIGN.0;
        }
        if self.cursor.is_some() {
            f |= Fields::CURSOR.0;
        }
        if self.focus_ring.is_some() {
            f |= Fields::FOCUS_RING.0;
        }
        if self.visible.is_some() {
            f |= Fields::VISIBLE.0;
        }
        // A role sets the field it resolves into, so the lint judges it
        // by that field (M25/T25.11).
        if self.color.is_some() || self.color_role.is_some() {
            f |= Fields::COLOR.0;
        }
        if self.background.is_some() || self.background_role.is_some() {
            f |= Fields::BACKGROUND.0;
        }
        if self.scalars.set & Scalars::RADIUS != 0 {
            f |= Fields::RADIUS.0;
        }
        if self.scalars.set & Scalars::FONT_SIZE != 0 {
            f |= Fields::FONT_SIZE.0;
        }
        if self.scalars.set & Scalars::FONT_WEIGHT != 0 {
            f |= Fields::FONT_WEIGHT.0;
        }
        // The colour and offset are the shadow's too (M63/T63.6): a kind
        // that paints no shadow reads none of the three.
        if self.scalars.set & Scalars::SHADOW != 0 || self.shadow_set != 0 {
            f |= Fields::SHADOW.0;
        }
        if self.scalars.set & Scalars::PRESSED_DIM != 0 {
            f |= Fields::PRESSED_DIM.0;
        }
        if self.scalars.set & Scalars::HOVER_DIM != 0 {
            f |= Fields::HOVER_DIM.0;
        }
        // One bit for the pair: see `Fields::BORDER`.
        if self.border_width.is_some()
            || self.border_color.is_some()
            || self.border_color_role.is_some()
        {
            f |= Fields::BORDER.0;
        }
        if self.scalars.set & Scalars::LINE_HEIGHT != 0 {
            f |= Fields::LINE_HEIGHT.0;
        }
        if self.overflow.is_some() {
            f |= Fields::OVERFLOW.0;
        }
        if self.text_align.is_some() {
            f |= Fields::TEXT_ALIGN.0;
        }
        if self.background_fill.is_some() {
            f |= Fields::BACKGROUND_FILL.0;
        }
        if self.transition.is_some() {
            f |= Fields::TRANSITION.0;
        }
        if self.opacity.is_some() {
            f |= Fields::OPACITY.0;
        }
        if self.scalars.justify().is_some() {
            f |= Fields::JUSTIFY.0;
        }
        if self.scalars.line_gap().is_some() {
            f |= Fields::LINE_GAP.0;
        }
        // Judged by the matched node's *parent*, as a margin is
        // (M64/T64.10, `lint_sheet_deep`).
        if self.scalars.align_self().is_some() {
            f |= Fields::ALIGN_SELF.0;
        }
        if self.scalars.box_overflow().is_some() {
            f |= Fields::BOX_OVERFLOW.0;
        }
        if self.scalars.text_decoration().is_some() {
            f |= Fields::TEXT_DECORATION.0;
        }
        Fields(f)
    }
}

/// One selector and what it changes. `PartialEq` since M61/T61.2, as
/// [`Patch`] is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rule {
    pub selector: Selector,
    pub patch: Patch,
}

impl Rule {
    pub const fn new(selector: Selector, patch: Patch) -> Rule {
        Rule { selector, patch }
    }
}

/// **A stylesheet: rules in ascending specificity** (M62/T62.5,
/// `docs/lss-selectors-decision.md` §1.3).
///
/// The cascade walks a node's rules once, in sheet order, and the last
/// rule to set a field wins. So the order *is* the cascade's precedence:
/// a sheet is sorted by [`Selector::specificity`], and rules of equal
/// specificity keep their declaration order. For a sheet of simple
/// selectors that is the order the cascade always applied, one pass per
/// specificity level, so putting one in order changes no style.
///
/// - **A hand-written sheet is checked when it is built.**
///   [`Stylesheet::new`] is a `const fn` that panics on a sheet out of
///   order, naming the two rules, so a sheet in a `const` fails to
///   compile at the line that builds it:
///   `const SHEET: Stylesheet = Stylesheet::new(&[..]);`.
/// - **A sheet built at run time is sorted**, by [`Stylesheet::sort`]
///   (a stable sort, in place, no allocation). `Host::set_stylesheet`
///   and the program's sheets sort what they are given.
/// - `include_lss!` emits its rules already sorted, and asserts that with
///   [`Stylesheet::new`] at build time.
///
/// `Deref`s to the rules. Copy: it is a reference.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stylesheet<'a> {
    rules: &'a [Rule],
    /// Every state a rule names (M62/T62.7a), found by the walk that checks
    /// the order: what tells a host whether an interaction can restyle
    /// anything at all, without asking the rules.
    states: StateSet,
    /// Whether any rule carries a length the cascade repairs
    /// ([`Patch::needs_repair`]), found by the same walk (M62/T62.7a): the
    /// cascade asked every rule this on every call, which a re-cascade of
    /// one node paid in full.
    repair: bool,
    /// Whether any rule sets `disabled: true` — M97/T97.6: the cascade
    /// then carries the flag down to every descendant
    /// ([`cascade_nodes`]), found by the same walk, so a sheet that
    /// disables nothing pays nothing.
    disables: bool,
}

impl Stylesheet<'static> {
    /// No rules.
    pub const EMPTY: Stylesheet<'static> = Stylesheet { rules: &[], states: StateSet::NONE, repair: false, disables: false };
}

impl<'a> Stylesheet<'a> {
    /// `rules`, which must be in ascending specificity. **Panics** naming
    /// the first two rules out of order — at build time when evaluated in
    /// a `const`. A sheet whose order is not known: [`Stylesheet::sort`].
    pub const fn new(rules: &'a [Rule]) -> Stylesheet<'a> {
        let (disorder, states, repair, disables) = scan(rules);
        if let Some(k) = disorder {
            disorder_panic(rules, k);
        }
        // A widget state is read from the host's snapshot (M62/T62.7b),
        // which a build without `alloc` does not keep: refused here, at
        // build time for a `const` sheet, rather than never matching.
        if !cfg!(feature = "alloc") && states.intersects(StateSet::WIDGET) {
            panic!(
                "a widget state (`:checked`, `:unchecked`, `:expanded`, `:collapsed`, `:readonly`) needs the \
                 `alloc` feature: the host keeps the snapshot the cascade reads it from (`style::WidgetStates`)"
            );
        }
        // M64/T64.6: the cascade's second phase, which a firmware does not
        // link; and a `:disabled` rule that would decide its own match.
        if states.intersects(StateSet::DISABLED) {
            if !cfg!(feature = "alloc") {
                panic!("`:disabled` needs the `alloc` feature: the cascade's second phase is not linked below it");
            }
            let mut k = 0;
            while k < rules.len() {
                if let Selector::Complex(c) = rules[k].selector {
                    if c.states.intersects(StateSet::DISABLED) && rules[k].patch.disabled.is_some() {
                        panic!(
                            "a `:disabled` rule sets `disabled`: the cascade would match on its own output -- \
                             `disabled` is resolved by the rules that name no `:disabled` (M64/T64.6)"
                        );
                    }
                }
                k += 1;
            }
        }
        Stylesheet { rules, states, repair, disables }
    }

    /// `rules` when they are in order, or the index of the first rule
    /// that is less specific than the one before it.
    pub const fn checked(rules: &'a [Rule]) -> Result<Stylesheet<'a>, usize> {
        match scan(rules) {
            (Some(k), _, _, _) => Err(k),
            (None, states, repair, disables) => Ok(Stylesheet { rules, states, repair, disables }),
        }
    }

    /// Put `rules` in ascending specificity, keeping declaration order
    /// among equals, and take them as a sheet. An insertion sort: a sheet
    /// is short, sorted once when it is set, and `core` has no stable sort
    /// that does not allocate.
    pub fn sort(rules: &'a mut [Rule]) -> Stylesheet<'a> {
        for i in 1..rules.len() {
            let mut j = i;
            while j > 0 && rules[j - 1].selector.specificity() > rules[j].selector.specificity() {
                rules.swap(j - 1, j);
                j -= 1;
            }
        }
        let (_, states, repair, disables) = scan(rules);
        Stylesheet { rules, states, repair, disables }
    }

    /// The rules, in cascade order.
    pub const fn rules(&self) -> &'a [Rule] {
        self.rules
    }

    /// **Every state any rule names** — M62/T62.7a. Empty for a sheet
    /// with no `:state` part, which is what lets a host skip the state
    /// re-cascade outright ([`restyle_states`]).
    pub const fn states(&self) -> StateSet {
        self.states
    }
}

impl core::ops::Deref for Stylesheet<'_> {
    type Target = [Rule];
    fn deref(&self) -> &[Rule] {
        self.rules
    }
}

/// **A stylesheet a host owns**: the rules, sorted when they are taken,
/// and what [`Stylesheet`] learns of them — M62/T62.7a.
///
/// [`Stylesheet::new`] checks the order and asks every rule what it names
/// and whether it needs repair, which for a `const` sheet happens at
/// compile time and for a run-time one on every call. A host asked for its
/// sheet on every pointer move (the driver's state re-cascade,
/// [`restyle_states`]) paid that walk each time — 0.8 µs on the
/// showcase's 132 rules (`docs/results-lss.md`, "M62/T62.7a"). This keeps
/// the answers beside the rules, so [`SheetBuf::sheet`] is a copy, and
/// the only way to change the rules ([`SheetBuf::set`]) walks them again.
#[cfg(feature = "alloc")]
#[derive(Clone, Debug, PartialEq)]
pub struct SheetBuf {
    rules: Vec<Rule>,
    states: StateSet,
    repair: bool,
    disables: bool,
}

#[cfg(feature = "alloc")]
impl Default for SheetBuf {
    fn default() -> Self {
        SheetBuf { rules: Vec::new(), states: StateSet::NONE, repair: false, disables: false }
    }
}

#[cfg(feature = "alloc")]
impl SheetBuf {
    /// No rules.
    pub fn new() -> SheetBuf {
        SheetBuf::default()
    }

    /// Take `rules`, in any order: copied, and put in ascending
    /// specificity by [`Stylesheet::sort`].
    pub fn set(&mut self, rules: &[Rule]) {
        self.rules.clear();
        self.rules.extend_from_slice(rules);
        let s = Stylesheet::sort(&mut self.rules);
        (self.states, self.repair, self.disables) = (s.states, s.repair, s.disables);
    }

    /// The sheet, in cascade order, without walking it.
    pub fn sheet(&self) -> Stylesheet<'_> {
        Stylesheet { rules: &self.rules, states: self.states, repair: self.repair, disables: self.disables }
    }

    /// The rules, in cascade order.
    pub fn rules(&self) -> &[Rule] {
        &self.rules
    }
}

#[cfg(feature = "alloc")]
impl SheetBuf {
    /// Take the rules of every slice in `parts`, in that order, and put
    /// them in ascending specificity — M64/T64.7: a host's sheet and the
    /// `@media` blocks that match its viewport, composed into one sheet.
    /// Equal specificity keeps the order given, so a media block's rule
    /// wins a tie with a top-level one written before it. **No allocation
    /// once the buffer has held as many rules**: the rules are copied into
    /// the vector this buffer keeps.
    pub fn compose<'r>(&mut self, parts: impl IntoIterator<Item = &'r [Rule]>) {
        self.rules.clear();
        for p in parts {
            self.rules.extend_from_slice(p);
        }
        let s = Stylesheet::sort(&mut self.rules);
        (self.states, self.repair, self.disables) = (s.states, s.repair, s.disables);
    }
}

/// **The window an `@media` query asks about** — M64/T64.7
/// (`docs/plan-lss-parity.md`): its width and height in logical pixels,
/// its scale (physical pixels per logical pixel, CSS's `resolution` in
/// `dppx`), and the desktop's colour scheme as the last
/// `Event::Theme` reported it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Viewport {
    pub width: f32,
    pub height: f32,
    pub scale: f32,
    pub dark: bool,
}

/// `prefers-color-scheme`, or neither.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Scheme {
    Any,
    Light,
    Dark,
}

/// **One `@media` query**: a conjunction, each bound inclusive —
/// M64/T64.7. `(min-width: 600px) and (prefers-color-scheme: dark)` is
/// [`MediaQuery::ALL`]`.min_width(600.0).scheme(Scheme::Dark)`. An unset
/// bound is `0` below and infinity above, so it holds for every viewport.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MediaQuery {
    pub min_width: f32,
    pub max_width: f32,
    pub min_height: f32,
    pub max_height: f32,
    pub min_scale: f32,
    pub max_scale: f32,
    pub scheme: Scheme,
}

impl MediaQuery {
    /// Every viewport.
    pub const ALL: MediaQuery = MediaQuery {
        min_width: 0.0,
        max_width: f32::INFINITY,
        min_height: 0.0,
        max_height: f32::INFINITY,
        min_scale: 0.0,
        max_scale: f32::INFINITY,
        scheme: Scheme::Any,
    };

    pub const fn min_width(mut self, px: f32) -> MediaQuery {
        self.min_width = px;
        self
    }
    pub const fn max_width(mut self, px: f32) -> MediaQuery {
        self.max_width = px;
        self
    }
    pub const fn min_height(mut self, px: f32) -> MediaQuery {
        self.min_height = px;
        self
    }
    pub const fn max_height(mut self, px: f32) -> MediaQuery {
        self.max_height = px;
        self
    }
    pub const fn min_scale(mut self, dppx: f32) -> MediaQuery {
        self.min_scale = dppx;
        self
    }
    pub const fn max_scale(mut self, dppx: f32) -> MediaQuery {
        self.max_scale = dppx;
        self
    }
    pub const fn scheme(mut self, s: Scheme) -> MediaQuery {
        self.scheme = s;
        self
    }

    /// Whether `v` meets every bound.
    pub fn matches(&self, v: &Viewport) -> bool {
        let scheme = match self.scheme {
            Scheme::Any => true,
            Scheme::Light => !v.dark,
            Scheme::Dark => v.dark,
        };
        scheme
            && (self.min_width..=self.max_width).contains(&v.width)
            && (self.min_height..=self.max_height).contains(&v.height)
            && (self.min_scale..=self.max_scale).contains(&v.scale)
    }
}

/// **An `@media` block**: its queries, any of which may match (CSS's
/// comma), and the rules it adds when one does — M64/T64.7.
/// `include_lss_media!` emits these as `const`s; a host composes the
/// rules of every block that matches its [`Viewport`] with its sheet
/// (`SheetBuf::compose`, with `alloc`) when the set that matches changes, and never
/// otherwise. The rules need not be sorted: composing sorts.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Media {
    pub any: &'static [MediaQuery],
    pub rules: &'static [Rule],
}

impl Media {
    pub const fn new(any: &'static [MediaQuery], rules: &'static [Rule]) -> Media {
        Media { any, rules }
    }

    /// Whether any of the block's queries matches `v`.
    pub fn matches(&self, v: &Viewport) -> bool {
        self.any.iter().any(|q| q.matches(v))
    }
}

/// The first `k` with `rules[k]` less specific than `rules[k - 1]`, every
/// state the rules name, and whether any needs the cascade's repair: one
/// walk.
const fn scan(rules: &[Rule]) -> (Option<usize>, StateSet, bool, bool) {
    let mut disorder = None;
    let mut states = StateSet::NONE;
    let mut repair = false;
    let mut disables = false;
    let mut k = 0;
    while k < rules.len() {
        if disorder.is_none() && k > 0 && rules[k].selector.specificity() < rules[k - 1].selector.specificity() {
            disorder = Some(k);
        }
        if let Selector::Complex(c) = rules[k].selector {
            states = states.union(c.states);
        }
        repair |= rules[k].patch.needs_repair();
        disables |= matches!(rules[k].patch.disabled, Some(true));
        k += 1;
    }
    (disorder, states, repair, disables)
}

/// The panic for a sheet out of order, naming both rules. Built into a
/// buffer, because a `const` panic formats only a `&str`.
#[cold]
#[track_caller]
const fn disorder_panic(rules: &[Rule], k: usize) -> ! {
    let mut m = Msg { buf: [0; 240], len: 0 };
    m = m.push("stylesheet out of specificity order: rule ");
    m = m.num(k);
    m = m.push(" (`");
    m = m.sel(&rules[k].selector);
    m = m.push("`) is less specific than rule ");
    m = m.num(k - 1);
    m = m.push(" (`");
    m = m.sel(&rules[k - 1].selector);
    m = m.push("`) before it -- a sheet is in ascending specificity (id > class > kind > any; a compound counts \
                each part), or is built with `Stylesheet::sort`");
    let (bytes, _) = m.buf.split_at(m.len);
    match core::str::from_utf8(bytes) {
        Ok(s) => panic!("{}", s),
        Err(_) => panic!("stylesheet out of specificity order"),
    }
}

/// A fixed buffer a `const fn` can write a message into; truncates.
struct Msg {
    buf: [u8; 240],
    len: usize,
}

impl Msg {
    const fn push(mut self, s: &str) -> Msg {
        let b = s.as_bytes();
        let mut i = 0;
        while i < b.len() && self.len < self.buf.len() {
            self.buf[self.len] = b[i];
            self.len += 1;
            i += 1;
        }
        self
    }

    const fn num(mut self, mut n: usize) -> Msg {
        let mut digits = [0u8; 20];
        let mut d = 0;
        loop {
            digits[d] = b'0' + (n % 10) as u8;
            d += 1;
            n /= 10;
            if n == 0 {
                break;
            }
        }
        while d > 0 && self.len < self.buf.len() {
            d -= 1;
            self.buf[self.len] = digits[d];
            self.len += 1;
        }
        self
    }

    const fn simple(self, p: &Simple) -> Msg {
        match *p {
            Simple::Id(s) => self.push("#").push(s),
            Simple::Class(s) => self.push(".").push(s),
            Simple::Kind(s) => self.push(s),
            Simple::Any => self.push("*"),
            Simple::State(set) => {
                let mut m = self;
                let names = [":hovered", ":pressed", ":focused", ":focus-visible", ":checked", ":unchecked", ":expanded", ":collapsed"];
                let mut b = 0;
                while b < names.len() {
                    if set.bits() & (1 << b) != 0 {
                        m = m.push(names[b]);
                    }
                    b += 1;
                }
                m
            }
        }
    }

    const fn parts(self, parts: &[Simple]) -> Msg {
        let mut m = self;
        let mut i = 0;
        while i < parts.len() {
            m = m.simple(&parts[i]);
            i += 1;
        }
        m
    }

    const fn sel(self, s: &Selector) -> Msg {
        match *s {
            Selector::Id(x) => self.simple(&Simple::Id(x)),
            Selector::Class(x) => self.simple(&Simple::Class(x)),
            Selector::Kind(x) => self.simple(&Simple::Kind(x)),
            Selector::Any => self.simple(&Simple::Any),
            Selector::Complex(c) => {
                let mut m = self;
                let mut k = c.ancestors.len();
                while k > 0 {
                    k -= 1;
                    m = m.parts(c.ancestors[k].parts);
                    m = match c.ancestors[k].combinator {
                        Combinator::Child => m.push(" > "),
                        Combinator::Descendant => m.push(" "),
                    };
                }
                m = m.parts(c.subject);
                // M64/T64.5: the tier, which the parts alone do not show.
                if c.is_important() {
                    m = m.push(" !important");
                }
                m
            }
        }
    }
}

/// Where a node is, for a selector that reads its ancestors: its table,
/// that table's seeds, its index, and — for a node in an arena's
/// template — the arena's owner on the table above (M62/T62.6).
#[derive(Clone, Copy)]
pub(crate) struct Pos<'a> {
    table: &'a [NodeDesc],
    seeds: &'a [Seed],
    i: usize,
    /// The arena's owner, for a template's node. Only an arena cascade or
    /// the lint's arena walk builds one, and both need `alloc`, so below it
    /// this is always `None` and [`Pos::parent`] does not read it: the
    /// owner hop is not linked into a firmware (`scripts/check_text.sh`'s
    /// cascade delta, M62).
    #[cfg_attr(not(feature = "alloc"), allow(dead_code))]
    outer: Option<&'a Outer<'a>>,
    /// What a `:state` part reads (M62/T62.7a): the host's interaction on
    /// the main table, [`Interaction::NONE`] in an arena, where every state
    /// is unmet, and [`Interaction::ALL`] for the lint.
    live: &'a Interaction<'a>,
    /// Whether `:disabled` holds on this node (M64/T64.6): the cascade's
    /// second phase sets it for a node its first phase resolved disabled;
    /// false everywhere else, an ancestor step included. Only with
    /// `alloc`, where [`Stylesheet::new`] admits the state.
    #[cfg(feature = "alloc")]
    disabled: bool,
}

/// The table an arena hangs from, and the node that owns it: where a
/// chain continues when it walks off a template's root (M62/T62.6,
/// `docs/lss-selectors-decision.md` §2.3). One level only: an arena nested
/// inside a template is not cascaded at all (`cascade_arenas`), so an
/// outer position's own outer is none.
#[derive(Clone, Copy)]
#[cfg_attr(not(feature = "alloc"), allow(dead_code))]
pub(crate) struct Outer<'a> {
    pub(crate) table: &'a [NodeDesc],
    pub(crate) seeds: &'a [Seed],
    pub(crate) owner: usize,
}

impl<'a> Pos<'a> {
    /// The parent, in the same table, or the arena's owner when this is a
    /// template's root.
    #[inline]
    fn parent(&self) -> Option<Pos<'a>> {
        let p = self.table[self.i].parent;
        if p != crate::desc::NO_PARENT {
            // An ancestor meets no `:disabled` (M64/T64.6): only the
            // subject's own is resolved when it is matched.
            #[cfg(feature = "alloc")]
            return Some(Pos { i: p as usize, disabled: false, ..*self });
            #[cfg(not(feature = "alloc"))]
            return Some(Pos { i: p as usize, ..*self });
        }
        // Onto the owner with the arena's interaction, which is none: an
        // arena's chain meets no state, its owner's included (§3.3). Only
        // with `alloc`, where arenas exist (see `outer`).
        #[cfg(feature = "alloc")]
        return self.outer.map(|o| Pos { table: o.table, seeds: o.seeds, i: o.owner, outer: None, live: self.live, disabled: false });
        #[cfg(not(feature = "alloc"))]
        None
    }

    /// Every part on this node.
    #[inline]
    fn holds(&self, parts: &[Simple]) -> bool {
        compound_matches(parts, self)
    }

    /// **Whether this node's dynamic class `name` is on** — M64/T64.8 on the
    /// main table (the host's snapshot), and M104/T104.6 on a row
    /// template's root, where the arena cascade holds one combination of
    /// them per class variant (`Interaction::rows`), as a row-look walk
    /// holds a row state. Nowhere else in an arena: a template's inner
    /// node's classes are every row's.
    #[inline]
    fn dyn_class(&self, d: &NodeDesc, name: &str) -> bool {
        #[cfg(feature = "alloc")]
        if self.outer.is_some() {
            return self.i == 0
                && dyn_slot(d, name).is_some_and(|k| self.live.all || self.live.row.intersects(StateSet::dynamic(k)));
        }
        self.live.dyn_class(d, self.i, name)
    }

    /// Whether `set`'s `:disabled`, if it names one, holds here
    /// (M64/T64.6): on a node the cascade's second phase is matching, and
    /// for the lint, for which every state may hold.
    #[cfg(feature = "alloc")]
    #[inline]
    fn meets_disabled(&self, set: StateSet) -> bool {
        !set.intersects(StateSet::DISABLED) || self.disabled || self.live.all
    }

    /// Below `alloc` no sheet names `:disabled` ([`Stylesheet::new`]).
    #[cfg(not(feature = "alloc"))]
    #[inline(always)]
    fn meets_disabled(&self, _set: StateSet) -> bool {
        true
    }

    /// Whether every state of `set` holds here. **In an arena** only the
    /// row states a row-look walk holds on the template's root
    /// ([`Interaction`]'s `row`, M64/T64.15), and every state for the
    /// lint; anywhere else, as the main table's interaction says.
    #[inline]
    fn state_holds(&self, set: StateSet) -> bool {
        #[cfg(feature = "alloc")]
        if self.outer.is_some() {
            return self.live.all || (crate::ops::HONOURS_ROW_LOOKS && self.i == 0 && self.live.row.contains(set));
        }
        self.live.holds(set, self.table, self.i) && self.meets_disabled(set)
    }
}

#[inline]
fn matches(sel: &Selector, d: &NodeDesc, kind: &str, at: &Pos<'_>) -> bool {
    match sel {
        Selector::Any => true,
        Selector::Kind(k) => kind == *k,
        Selector::Id(id) => d.wid == *id,
        Selector::Class(c) => d.classes.contains(c),
        Selector::Complex(c) => {
            compound_matches(c.subject, at) && (c.ancestors.is_empty() || steps_from(c.ancestors, at))
        }
    }
}

/// [`matches`], and a simple `.class` selector met by a dynamic class of
/// the node (M64/T64.8): what the cascade asks on a node that declares one
/// ([`dyn_walk`]) and what the lint asks everywhere. A compound already
/// meets a dynamic class in [`compound_matches`].
fn matches_dyn(sel: &Selector, d: &NodeDesc, kind: &str, at: &Pos<'_>) -> bool {
    matches(sel, d, kind, at)
        || (DYNAMIC_CLASSES
            && matches!(sel, Selector::Class(c) if d.flags & NodeDesc::DYN_CLASSES != 0 && at.dyn_class(d, c)))
}

/// The walk up, out of line, and only for a subject that holds: most
/// nodes fail the subject. A sheet with no combinator never calls it.
#[inline(never)]
fn steps_from(steps: &[Step], at: &Pos<'_>) -> bool {
    steps_match(steps, *at) == Chain::Matched
}

/// Every part of a compound on one node. Out of line, so the four simple
/// arms of `matches` stay small where they are inlined; a sheet with no
/// compound never calls it. One out-of-line call doing both the subject
/// and the walk read K62.2 at ×1.98 against this shape's ×1.7
/// (`docs/results-lss.md`, "M62/T62.6").
fn compound_matches(parts: &[Simple], at: &Pos<'_>) -> bool {
    #[cfg(all(test, feature = "std"))]
    match_count::CALLS.with(|c| c.set(c.get() + 1));
    let (d, kind) = (&at.table[at.i], at.seeds[at.i].kind);
    parts.iter().all(|p| match p {
        Simple::Any => true,
        Simple::Kind(k) => kind == *k,
        Simple::Id(id) => d.wid == *id,
        // M64/T64.8: a node with dynamic classes, after the static names;
        // with `alloc`, where a host keeps the snapshot that says which are
        // on (below it none is, and a firmware links none of this).
        Simple::Class(c) => {
            d.classes.contains(c)
                || (DYNAMIC_CLASSES
                    && d.flags & NodeDesc::DYN_CLASSES != 0
                    && at.dyn_class(d, c))
        }
        Simple::State(set) => at.state_holds(*set),
    })
}

/// Every part of a compound but its states on one node — whether a state
/// change on the node could change what the compound says
/// ([`restyle_states`]).
fn holds_but_states(parts: &[Simple], d: &NodeDesc, kind: &str) -> bool {
    parts.iter().all(|p| match p {
        Simple::Any | Simple::State(_) => true,
        Simple::Kind(k) => kind == *k,
        Simple::Id(id) => d.wid == *id,
        // A dynamic class may be on (M64/T64.8), with `alloc`.
        Simple::Class(c) => d.classes.contains(c) || (DYNAMIC_CLASSES && dyn_slot(d, c).is_some()),
    })
}

/// What placing a selector's steps from one node answered — M97/T97.26
/// (R-k-core-style-lss-4), the three outcomes a CSS engine's matcher
/// keeps.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Chain {
    Matched,
    /// Not from here: a descendant step further out may try a farther
    /// ancestor (a child step's parent did not hold).
    Restart,
    /// Not from here **nor from anything farther out**: a step walked to
    /// the root without the rest matching, and a farther placement of any
    /// step before it leaves the rest fewer ancestors, never more.
    Never,
}

/// `steps`, nearest first, from the node at `at`: **right to left, with
/// backtracking** (`docs/lss-selectors-decision.md` §2.3). A child step
/// tests the parent alone; a descendant step tries each ancestor whose
/// compound holds and recurses on the rest from there, because the
/// nearest such ancestor need not be the one the rest matches from —
/// `.x > .y .z` where only a farther `.y` has an `.x` parent. Recursion is
/// one level per step, at most [`MAX_STEPS`].
///
/// **A descendant step stops at [`Chain::Never`]** (M97/T97.26): without
/// it every holding ancestor was retried whatever the rest had answered,
/// so a selector whose farthest compound no node carries explored on the
/// order of C(depth, steps) placements a node — 431,909
/// `compound_matches` calls for one cascade of a depth-20 chain, where the
/// walk to the root is linear (`docs/results-costs-m97d.md`).
fn steps_match(steps: &[Step], at: Pos<'_>) -> Chain {
    let Some((step, rest)) = steps.split_first() else { return Chain::Matched };
    let mut up = at.parent();
    match step.combinator {
        Combinator::Child => match up {
            Some(p) if p.holds(step.parts) => steps_match(rest, p),
            Some(_) => Chain::Restart,
            None => Chain::Never,
        },
        Combinator::Descendant => {
            while let Some(p) = up {
                if p.holds(step.parts) {
                    match steps_match(rest, p) {
                        Chain::Restart => {}
                        done => return done,
                    }
                }
                up = p.parent();
            }
            Chain::Never
        }
    }
}

/// Resolve every node's style: kind defaults first, then the sheet's
/// rules in its order, which is ascending specificity and declaration
/// order within a specificity ([`Stylesheet`]).
///
/// One flat pass over the table — the cascade is the only place that
/// still walks the table linearly, and it re-runs only when the sheet or
/// the tree changes, not every frame.
/// **When to call this.** Not per frame. The result depends only on the
/// stylesheet, the table, each kind's `defaults()` and, for a sheet with a
/// `:state` part, the [`Interaction`] — and
/// [`Node::defaults`](crate::widget::Node::defaults) is required to
/// depend on the type alone, never on instance state. So the computed
/// styles change only when the sheet is replaced, the palette its roles
/// name is (M25/T25.11), the tree's shape is (a hot reload), or the
/// pointer, press or focus moves under a state rule, which the driver
/// re-cascades in part ([`restyle_states`]); the first three are exactly
/// when
/// [`Host::set_stylesheet`](../../fulgurite_shell/struct.Host.html),
/// `Host::set_palette` and `Host::new` run it.
///
/// A `pass::frame` helper used to cascade and lay out together, on the
/// theory that the two belong in one step. It had zero callers — every
/// host and test open-coded the pair — and once `defaults()` became
/// state-independent it was not merely unused but misleading, since it
/// implied the cascade had to be re-run for a frame to be correct. It
/// was deleted rather than wired up. `docs/plan-review-fixes.md` F3.3.
///
/// A rule's palette roles resolve against [`Palette::LIGHT`]; a host with
/// a palette of its own calls [`cascade_with`].
pub fn cascade(table: &[NodeDesc], seeds: &[Seed], sheet: Stylesheet, out: &mut [Style]) {
    cascade_with(table, seeds, sheet, &Palette::LIGHT, &Interaction::NONE, out);
}

/// [`cascade`], resolving the sheet's palette roles against `palette`
/// (M25/T25.11), and its `:state` parts against `live` (M62/T62.7a): a
/// host passes the interaction in force ([`Interaction::of`]), so a node
/// the pointer is over keeps its `:hovered` style through a full cascade.
pub fn cascade_with(
    table: &[NodeDesc],
    seeds: &[Seed],
    sheet: Stylesheet,
    palette: &Palette,
    live: &Interaction,
    out: &mut [Style],
) {
    cascade_range(table, seeds, sheet, palette, out, 0..table.len(), None, live);
}

/// How many rules that need no id [`cascade_range`] lists **after the
/// sheet's first rule that needs one**, so a node without an id need not
/// step over the rules that do (M92/T92.63): 64 B of stack. The rules
/// before that one are walked as a slice and need no list
/// ([`Prepared::head`], M96/T96.13). Past this, a node without an id walks
/// the rest of the sheet passing over each id rule by one byte test, so
/// one rule more costs one rule more, not every id rule again.
const LOW_RULES: usize = 32;

/// [`cascade_with`], restricted to a range of the table.
#[allow(clippy::too_many_arguments)]
fn cascade_range(
    table: &[NodeDesc],
    seeds: &[Seed],
    sheet: Stylesheet,
    palette: &Palette,
    out: &mut [Style],
    range: core::ops::Range<usize>,
    outer: Option<&Outer<'_>>,
    live: &Interaction,
) {
    let prep = Prepared::of(sheet, |_, _| {});
    cascade_nodes(table, seeds, sheet, &prep, palette, out, range, outer, live);
}

/// What [`cascade_nodes`] needs of a sheet before it meets a node, found
/// once per call rather than once per node. `each` sees every rule on the
/// same walk, which [`restyle_states`] lists its state rules from
/// (M62/T62.7a); the cascade's is empty.
struct Prepared {
    /// **How many rules lead the sheet before the first that needs an id**
    /// — M96/T96.13 (R-j-style-3). A node without an id walks these as a
    /// slice. The list below began at rule 0, so a sheet with more than
    /// [`LOW_RULES`] rules needing no id listed nothing: the showcase's
    /// (130 rules, 76 of them) walked all 54 of its id rules for every node,
    /// and one `Kind` rule added past the 32nd cost every id rule again
    /// (`docs/results-frame-cost.md`, "The showcase's real sheet").
    head: usize,
    /// The rules after [`Prepared::head`] that need no id, in sheet order.
    low: [u16; LOW_RULES],
    n_low: usize,
    any_class: u8,
}

impl Prepared {
    #[inline(always)]
    fn of(sheet: Stylesheet, mut each: impl FnMut(usize, &Rule)) -> Self {
        // **A node with no id meets no rule that needs one** — M92/T92.63
        // (R-g-frame-9). Most nodes carry no id and most of a real sheet is
        // `Id` rules: a sheet of 97 cost Ten10 about five times its three
        // `Kind` rules when every node tested every one
        // (`docs/results-frame-cost.md`, "The cascade"). So the rules that
        // need no id are listed once, in sheet order, and a node without an
        // id walks that list alone. Up to [`LOW_RULES`]; a sheet with more
        // walks the whole sheet for every node. `Id("")` needs no id — it
        // matches every unnamed node — so it is on the list. A rule that
        // needs a class is passed over for a node without classes, by one
        // byte test. A rule *needs* what its subject carries; an ancestor's
        // parts do not count.
        let mut p = Prepared { head: 0, low: [0u16; LOW_RULES], n_low: 0, any_class: 0 };
        let mut led = true;
        for (k, r) in sheet.iter().enumerate() {
            // Whether any rule needs a class: a sheet with none never tests
            // for one, as a sheet with no `Class` rule skipped that level
            // before.
            p.any_class |= r.selector.needs() & NEEDS_CLASS;
            if r.selector.needs() & NEEDS_ID == 0 {
                if led {
                    p.head = k + 1;
                } else {
                    if p.n_low < LOW_RULES && k <= u16::MAX as usize {
                        p.low[p.n_low] = k as u16;
                    }
                    p.n_low += 1;
                }
            } else {
                led = false;
            }
            each(k, r);
        }
        p
    }
}

/// The cascade over `range`, with the sheet [`Prepared`].
#[inline(always)]
#[allow(clippy::too_many_arguments)]
fn cascade_nodes(
    table: &[NodeDesc],
    seeds: &[Seed],
    sheet: Stylesheet,
    prep: &Prepared,
    palette: &Palette,
    out: &mut [Style],
    range: core::ops::Range<usize>,
    outer: Option<&Outer<'_>>,
    live: &Interaction,
) {
    debug_assert_eq!(table.len(), out.len());
    debug_assert_eq!(table.len(), seeds.len());
    // **One walk per node, in sheet order** (M62/T62.5,
    // `docs/lss-selectors-decision.md` §1.3). A [`Stylesheet`] is in
    // ascending specificity, so the rule that lands last is the most
    // specific, and among equals the last declared — the order the
    // cascade applied before, when it ran one pass per specificity level
    // (M26/T26.6). A compound selector has more levels than four, and
    // `#card.wide` is an id rule and a class rule at once, so the order
    // became the sheet's property instead of the loop's.
    let any_class = prep.any_class;
    // **`:disabled` is two-phase** (M64/T64.6, Q7): the walk below
    // resolves `disabled` with every `:disabled` part unmet, and a node it
    // resolved disabled is walked once more from its seed with the part
    // met. A `:disabled` rule cannot set `disabled` (`Stylesheet::new`), so
    // the second walk resolves the same `disabled` and differs from the
    // first only by the `:disabled` rules, each at its place in the sheet's
    // order. Only a sheet that names the state, only on the main table
    // (an arena meets no state), and only for the nodes it disables.
    #[cfg(feature = "alloc")]
    let two_phase = outer.is_none() && sheet.states.intersects(StateSet::DISABLED);
    for (i, d) in table.iter().enumerate().skip(range.start).take(range.len()) {
        let mut s = seeds[i].style(palette);
        let kind = seeds[i].kind;
        // A node without classes passes over a rule that needs one, by
        // one byte test; a node with classes skips the test, which is
        // most of a real tree's named nodes and measured at a sixth of
        // `k62.2`'s row when it was paid for every rule
        // (`docs/results-lss.md`, "T62.5").
        let lacks = if d.classes.is_empty() { any_class } else { 0 };
        let at = Pos {
            table,
            seeds,
            i,
            outer,
            live,
            #[cfg(feature = "alloc")]
            disabled: false,
        };
        if d.wid.is_empty() {
            apply_unnamed(sheet, prep, lacks, d, kind, &at, &mut s, palette);
        } else {
            apply_matching(sheet.iter(), lacks, d, kind, &at, &mut s, palette);
        }
        #[cfg(feature = "alloc")]
        if two_phase && s.disabled {
            s = disabled_phase(sheet, prep, palette, &seeds[i], lacks, &at);
        }
        // M64/T64.8: a node that declares a dynamic class is walked again
        // with the matcher that meets one, out of line; the flag is one
        // byte test a node, and a tree that declares none pays only that.
        #[cfg(feature = "alloc")]
        //
        // In an arena only a template's root declares one (M104/T104.6),
        // and the class variant being cascaded says which are on
        // (`Pos::dyn_class`); the template's own row has none on.
        if DYNAMIC_CLASSES && d.flags & NodeDesc::DYN_CLASSES != 0 && (outer.is_none() || i == 0) {
            s = dyn_walk(sheet, palette, &seeds[i], &at, two_phase);
        }
        out[i] = s;
    }
    // M55/T55.5: whether any rule carries a length that cannot be laid
    // out. Per sheet, so a clean sheet applies its patches as written and
    // pays nothing per node for the repair; and found when the sheet was
    // built (M62/T62.7a), because asking each rule here, per call, was
    // most of what re-cascading one node cost (`docs/results-lss.md`,
    // "M62/T62.7a"). Its own pass rather than a branch in the loop above,
    // so a clean sheet runs exactly the loop it ran before M55 (the branch
    // measured outside `cascade_deep`'s spread — `docs/results-derive-dx.md`).
    if sheet.repair {
        for i in range.clone() {
            repair_style(&mut out[i]);
        }
    }
    if sheet.disables {
        inherit_disabled(table, out, range);
    }
}

/// **A disabled node disables what it holds** — M97/T97.6
/// (R-k-core-style-lss-1, the paint half; Q5). Input, focus, activation
/// and the announcement already walked the ancestors
/// (`pass::disabled_at`); paint read the node's own flag
/// (`ops::record_painted`), so a button inside `#form { disabled: true }`
/// refused every press and was drawn live. The resolved flag is carried
/// down here instead, after every rule has applied, so each node's
/// `record_painted` fades it and every consumer reads one answer. Parents
/// precede children in a table, and a partial cascade is a subtree whose
/// parent's row is already resolved, so one forward walk is enough.
///
/// **After the walk, not in it**: `:disabled`'s second phase has already
/// asked each node's own flag, so a `button:disabled` rule still does not
/// match through an ancestor (M64/T64.6's limit, kept by Q5). An arena's
/// rows are not on the main table's parent chain: their owner fades them
/// at layout (`hatch::List`, `hatch::Dyn`, `repeat::Repeat`). Cold and out
/// of line, and only for a sheet that disables something.
#[cold]
#[inline(never)]
fn inherit_disabled(table: &[NodeDesc], out: &mut [Style], range: core::ops::Range<usize>) {
    for i in range {
        let p = table[i].parent;
        if p != crate::desc::NO_PARENT && out[p as usize].disabled {
            out[i].disabled = true;
        }
    }
}

/// **The cascade's walk of a node that declares a dynamic class** —
/// M64/T64.8: from the seed, every rule in the sheet's order, with a
/// simple `.class` selector met by an on dynamic class too
/// ([`matches_dyn`]), and `:disabled`'s second phase over the same matcher.
/// Cold and out of line, as [`disabled_phase`] is and for its reason: the
/// first walk's loop must stay the one a tree without dynamic classes
/// runs. Main table only; an arena meets no widget state.
#[cfg(feature = "alloc")]
#[cold]
#[inline(never)]
fn dyn_walk(sheet: Stylesheet, palette: &Palette, seed: &Seed, at: &Pos<'_>, two_phase: bool) -> Style {
    let d = &at.table[at.i];
    let walk = |at: &Pos<'_>| {
        let mut s = seed.style(palette);
        for r in sheet.iter() {
            if matches_dyn(&r.selector, d, seed.kind, at) {
                r.patch.apply_to(&mut s, palette);
            }
        }
        s
    };
    let s = walk(at);
    if two_phase && s.disabled {
        return walk(&Pos { disabled: true, ..*at });
    }
    s
}

/// **The cascade's second walk of a node its first resolved disabled** —
/// M64/T64.6: from the seed again, every rule in the sheet's order, with
/// `:disabled` met. Out of line and cold: inlined, a second copy of the
/// walk in [`cascade_nodes`]'s loop stopped `matches` being inlined into
/// the first, which cost `cascade` `k62.2` +4.21% of its instructions on
/// a sheet that names no `:disabled` (`docs/results-lss-parity.md` §11).
#[cfg(feature = "alloc")]
#[cold]
#[inline(never)]
fn disabled_phase(sheet: Stylesheet, prep: &Prepared, palette: &Palette, seed: &Seed, lacks: u8, at: &Pos<'_>) -> Style {
    let mut s = seed.style(palette);
    let at = Pos { disabled: true, ..*at };
    let d = &at.table[at.i];
    if d.wid.is_empty() {
        apply_unnamed(sheet, prep, lacks, d, seed.kind, &at, &mut s, palette);
    } else {
        apply_matching(sheet.iter(), lacks, d, seed.kind, &at, &mut s, palette);
    }
    // What the first walk resolved: a hand-built sheet sorted at run time
    // (`Stylesheet::sort`) is not checked for a `:disabled` rule that sets
    // it.
    s.disabled = true;
    s
}

/// The walk of a node without an id — M92/T92.63, M96/T96.13: the sheet's
/// leading rules that need no id as a slice, then the listed ones after
/// them, or, past [`LOW_RULES`], the rest of the sheet with each id rule
/// passed over by one byte test. Every rule it skips needs an id, so it
/// applies what a walk of the whole sheet would, in the same order.
///
/// **It returns after the slice when nothing follows it.** Without that a
/// sheet whose no-id rules all lead it (the showcase's) paid the empty
/// list's walk on every node, +8.6% on its 76 rules; and the first shape
/// tried, the list kept from rule 0 beside a slice walk out of line, slowed
/// the 2-rule sheet by a fifth (`docs/results-frame-cost.md`, "The
/// showcase's real sheet").
#[inline(always)]
#[allow(clippy::too_many_arguments)]
fn apply_unnamed(
    sheet: Stylesheet,
    prep: &Prepared,
    lacks: u8,
    d: &NodeDesc,
    kind: &str,
    at: &Pos<'_>,
    s: &mut Style,
    palette: &Palette,
) {
    apply_matching(sheet[..prep.head].iter(), lacks, d, kind, at, s, palette);
    if prep.n_low == 0 {
        return;
    }
    if prep.n_low <= LOW_RULES {
        apply_matching(prep.low[..prep.n_low].iter().map(|&k| &sheet[k as usize]), lacks, d, kind, at, s, palette);
    } else {
        apply_matching(sheet[prep.head..].iter(), lacks | NEEDS_ID, d, kind, at, s, palette);
    }
}

/// Apply each of `rules` that matches the node, in order — the cascade's
/// inner walk. `lacks` is [`NEEDS_CLASS`] for a node without classes, so
/// a rule needing one is passed over without being tested, and 0
/// otherwise, when the test is skipped entirely.
#[inline(always)]
fn apply_matching<'r>(
    rules: impl Iterator<Item = &'r Rule>,
    lacks: u8,
    d: &NodeDesc,
    kind: &str,
    at: &Pos<'_>,
    s: &mut Style,
    palette: &Palette,
) {
    if lacks == 0 {
        for r in rules {
            if matches(&r.selector, d, kind, at) {
                r.patch.apply_to(s, palette);
            }
        }
    } else {
        for r in rules {
            if r.selector.needs() & lacks == 0 && matches(&r.selector, d, kind, at) {
                r.patch.apply_to(s, palette);
            }
        }
    }
}

/// The cascade's repair of one node's style, after its rules applied —
/// M55/T55.5. A non-finite length takes its field's type default
/// (`Style::default()`'s), a non-finite or negative padding edge or
/// spacing becomes 0 (spacing since M91, R-core-style-3), and a negative
/// font size takes the default too (M95/T95.6, R-i-style-1). Runs only for a sheet with a rule that
/// [`Patch::needs_repair`]. Cold and out of line: it is a development
/// error's path, and the firmware pays for its code, not for its calls
/// (`docs/results-embedded.md`, M55/T55.5).
#[cold]
#[inline(never)]
fn repair_style(s: &mut Style) {
    let d = Style::default();
    if matches!(s.width, Length::Fixed(x) if !ok(x)) {
        s.width = d.width;
    }
    if matches!(s.height, Length::Fixed(x) if !ok(x)) {
        s.height = d.height;
    }
    let p = &mut s.padding;
    for e in [&mut p.left, &mut p.right, &mut p.top, &mut p.bottom] {
        if !ok_edge(*e) {
            *e = 0.0;
        }
    }
    if !ok_edge(s.spacing) {
        s.spacing = 0.0;
    }
    // A negative font size takes the default, as a non-finite one does
    // (M95/T95.6, R-i-style-1).
    if !ok_edge(s.font_size) {
        s.font_size = d.font_size;
    }
    for (v, d) in [
        (&mut s.radius, d.radius),
        (&mut s.font_weight, d.font_weight),
        (&mut s.pressed_dim, d.pressed_dim),
        (&mut s.hover_dim, d.hover_dim),
        (&mut s.shadow, d.shadow),
    ] {
        if !ok(*v) {
            *v = d;
        }
    }
}


/// What the sheet lint found wrong with one rule — M25/T25.2.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SheetIssue {
    /// The selector matches no node: a kind, id or class spelled
    /// differently from the tree's. `Kind("Label")` against a tree of
    /// `label`s is the documented case (`book/src/styling.md`).
    Unmatched,
    /// It matches, and these fields it sets are read by **none** of the
    /// nodes it matches — a checkbox given a `font_weight`.
    Unread(Fields),
    /// It matches, and sets a length the cascade repairs rather than
    /// applies: a non-finite value, or a negative padding edge, spacing
    /// (M91) or font size (M95/T95.6) — M55/T55.5.
    /// One per field; `W1012` in the agent.
    Repaired(Repair),
}

/// One rule the lint found doing nothing, by its index in the sheet.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SheetFinding {
    pub rule: usize,
    pub issue: SheetIssue,
}

/// Report every rule in `sheet` that cannot change `tree`'s frame —
/// M25/T25.2.
///
/// A rule is reported when its selector matches no node, or when some
/// field it sets is read by no node it matches ([`Seed::reads`]). The
/// walk reaches arena templates the way [`cascade_deep`] does, because a
/// rule matching only a repeater's row is a rule that works. A `Dyn`
/// island is linted like any other arena, from the seeds it carries
/// (M26/T26.10): a field its content never reads is `Unread` there too
/// (`tests/island_seeds.rs`). It was once counted as reading every field,
/// for want of seeds; M95/T95.19 (R-i-style-3) removed that claim from
/// here, where it had outlived the code.
///
/// **Arenas nested inside an arena's template are not reached**, the
/// same limit `cascade_arenas` records: a rule matching only there is
/// reported as unmatched. Conservative in the wrong direction for that
/// one shape, and stated rather than hidden.
///
/// **A `:state` part may hold on any main-table node**, since whether it
/// does depends on where the pointer will be, and **holds on no arena
/// node**, as in the arena cascade (M62/T62.7a): a state rule that matches
/// only inside a row template styles nothing, and is reported unmatched.
/// **Except a state no main-table node can carry** (`StateSet::MAIN`,
/// M94/T94.4): `:selected` holds on no main-table node here either, so a
/// `label:selected` with no row to meet it is reported unmatched.
///
/// O(rules × nodes), with no allocation. Not per frame: a host runs it
/// when a sheet is set.
#[cfg_attr(not(feature = "alloc"), allow(unused_variables))]
pub fn lint_sheet_deep<W: crate::widget::Widget + ?Sized>(
    tree: &mut W,
    sheet: Stylesheet,
    report: &mut dyn FnMut(SheetFinding),
) {
    // **Ask once whether this tree has any arena at all** — M26/T26.17
    // finding 10.
    //
    // The arena walk below sits inside the rule loop, so a 27-rule sheet
    // asked all 901 nodes of the benchmark tree 27 times whether they
    // owned an arena: 24 327 virtual calls at 5.2 ns, which measured as
    // **three quarters of the whole lint** (166 124 -> 40 486 ns with the
    // walk removed outright — `docs/results-frame-and-types.md` T26.17
    // batch three). `lint_sheet_deep` runs on every `Host::set_stylesheet`.
    //
    // One walk, before the loop, with an early exit at the first arena
    // found. A tree with no arenas now pays 901 asks instead of 901 per
    // rule; a tree with arenas exits on the first one and then behaves
    // exactly as before, so there is no case this makes slower.
    //
    // This is deliberately *not* the plan's half (b), which hoisted the
    // walk by accumulating `matched`/`read` per rule — that needs an
    // array as long as the sheet, and the sheet's length is not known
    // here. Finding 9's const arena-index list is the fix that removes
    // the remaining walk; it needs a per-type const forwarded through
    // 54 `Widget` impls, and a wrapper that forwards it wrongly silently
    // stops styling the arena under it.
    #[cfg(feature = "alloc")]
    let any_arena = {
        let mut found = false;
        for i in 0..W::SUB_TABLE.len() {
            if tree.node_mut(i).arena_count() > 0 {
                found = true;
                break;
            }
        }
        found
    };

    for (r, rule) in sheet.iter().enumerate() {
        let mut matched = false;
        let mut read = Fields::NONE;
        // A row rule's match on a template's root (M64/T64.15), kept apart
        // from `visit`'s and joined after the walk.
        #[cfg(feature = "alloc")]
        let (mut row_hit, mut row_read) = (false, Fields::NONE);
        let mut visit = |at: Pos<'_>| {
            let (d, seed) = (&at.table[at.i], &at.seeds[at.i]);
            if matches_dyn(&rule.selector, d, seed.kind, &at) {
                matched = true;
                // **A margin is the parent's to read** (M63/T63.2): the
                // node's own `MARGIN` bit says it honours its *children's*,
                // so it is dropped here and the parent's is asked instead.
                // A root has no parent in its table, and neither the host
                // nor an arena's owner honours one, so a margin there is
                // unread too.
                // `align-self` the same way (M64/T64.10).
                let by_parent = Fields::MARGIN.union(Fields::ALIGN_SELF);
                read = read.union(seed.reads.minus(by_parent));
                let p = d.parent;
                if p != crate::desc::NO_PARENT {
                    read = read.union(at.seeds[p as usize].reads.intersection(by_parent));
                }
            }
        };
        // On the main table every state may hold (M62/T62.7a): whether a
        // `:hovered` rule matches depends on where the pointer will be, so
        // the lint asks whether it can match at all.
        for i in 0..W::SUB_TABLE.len() {
            visit(Pos {
                table: W::SUB_TABLE,
                seeds: W::SEEDS,
                i,
                outer: None,
                live: &Interaction::ALL,
                #[cfg(feature = "alloc")]
                disabled: true,
            });
        }
        #[cfg(feature = "alloc")]
        for i in 0..W::SUB_TABLE.len() {
            if !any_arena {
                break;
            }
            let node = tree.node_mut(i);
            for a in 0..node.arena_count() {
                let Some(arena) = node.arena_mut(a) else { continue };
                // **No `None` arm since M26/T26.10.** It used
                // `Fields::ALL` for a `Dyn` island's nodes, because an
                // island had no seeds to consult — so `Unread` could
                // not fire for anything inside one. Every arena carries
                // its seeds now.
                // Below its owner, as the arena cascade sees it
                // (M62/T62.6): a chain crossing into the template matches
                // here as it does there, and is not reported unmatched.
                let outer = Outer { table: W::SUB_TABLE, seeds: W::SEEDS, owner: i };
                // In an arena every state is unmet, as the arena cascade
                // has it (M62/T62.7a): a state rule matching only a row
                // template styles nothing, so it is not counted a match,
                // and `W1010` reports it.
                for k in 0..arena.table.len() {
                    visit(Pos {
                        table: arena.table,
                        seeds: arena.seeds,
                        i: k,
                        outer: Some(&outer),
                        live: &Interaction::NONE,
                        disabled: false,
                    });
                }
                // **Except a row rule on the root of a template whose rows
                // are hovered and selected** (M64/T64.15): it gives the rows
                // their look, so it is a match, and it reads only the colours
                // the root itself reads, since nothing else of it reaches a
                // row (`docs/lss-selectors-decision.md` §7, decision 9).
                if crate::ops::HONOURS_ROW_LOOKS
                    && arena.looks.is_some()
                    && !arena.table.is_empty()
                    && rule.selector.states().intersects(StateSet::ROW)
                {
                    let at = Pos {
                        table: arena.table,
                        seeds: arena.seeds,
                        i: 0,
                        outer: Some(&outer),
                        live: &Interaction::rows(StateSet::ROW),
                        disabled: false,
                    };
                    let seed = &arena.seeds[0];
                    if matches(&rule.selector, &arena.table[0], seed.kind, &at) {
                        row_hit = true;
                        row_read = row_read.union(seed.reads.intersection(Fields::ROW_LOOK));
                    }
                }
            }
        }
        #[cfg(feature = "alloc")]
        {
            matched |= row_hit;
            read = read.union(row_read);
        }
        if !matched {
            report(SheetFinding { rule: r, issue: SheetIssue::Unmatched });
            continue;
        }
        let unread = rule.patch.fields().minus(read);
        if !unread.is_empty() {
            report(SheetFinding { rule: r, issue: SheetIssue::Unread(unread) });
        }
        // M55/T55.5: a length the cascade repaired. Per rule and field,
        // not per node — the value is the rule's, and a rule matching a
        // thousand rows is one thing to fix, as `Unread` is.
        rule.patch.repairs(&mut |x| report(SheetFinding { rule: r, issue: SheetIssue::Repaired(x) }));
    }
}

/// The half-open index range of the subtree rooted at `root`.
///
/// The table is DFS pre-order, so a subtree is *contiguous* — the
/// property that makes a scoped cascade a slice rather than a walk. The
/// end is the root's next sibling, or, when it has none, the next
/// sibling of the nearest ancestor that has one.
pub fn subtree_range(table: &[NodeDesc], root: usize) -> core::ops::Range<usize> {
    let mut i = root;
    loop {
        let d = &table[i];
        if d.next_sibling != 0 {
            return root..d.next_sibling as usize;
        }
        if d.parent == crate::desc::NO_PARENT {
            return root..table.len();
        }
        i = d.parent as usize;
    }
}

/// The main-table index of the node carrying `#[widget_id(wid)]`.
///
/// A table scan — 901 pointer comparisons on the largest fixture, next
/// to the ~36 µs a full cascade costs there
/// (`docs/results-cascade-cost.md`) — so an app may address a subtree by
/// the name it already wrote rather than by an index arithmetic it would
/// have to keep in step with the struct.
pub const fn index_of_wid(table: &[NodeDesc], wid: &str) -> Option<usize> {
    // A node without `#[widget_id]` carries `""`, so an empty argument
    // would match the first unnamed node — which is usually the root,
    // and would restyle the whole tree. Nothing is named `""`.
    if wid.is_empty() {
        return None;
    }
    // **`const`, so a caller can resolve an id at compile time**
    // (M26/T26.14). A typo'd or renamed `#[widget_id]` marks *nothing*:
    // this returns `None` — it cannot return a wrong index — and the
    // frame quietly fails to redraw. A `const` lookup turns that into a
    // compile error for any caller willing to take one, which
    // `wid_index!` below is the spelling of.
    //
    // Written as an index loop because `Iterator::position` and `==` on
    // `str` are not `const`; `bytes_eq` is the same comparison spelled
    // for a const context.
    let mut i = 0;
    while i < table.len() {
        if bytes_eq(table[i].wid, wid) {
            return Some(i);
        }
        i += 1;
    }
    None
}

/// How many nodes of `table` carry `wid`.
///
/// **For the addressing path, not for styling** (M26/T26.16). A
/// duplicated `#[widget_id]` is accepted, and an operation that wants
/// *one index* for it would have to pick one of the set. Until
/// M46/T46.2 the host's did — `Host::invalidate` marked one of two,
/// forever. Now `Host::invalidate` and `Host::restyle_subtree` act on
/// every match ([`WidMatches`], [`cascade_wid_with`]), which is how
/// styling already reads an id; only [`crate::wid_index`], which returns
/// a single index, still refuses a duplicate. Styling must keep
/// matching them all: `examples/glasswall` styles four intentional
/// duplicates by selector and addresses none of them, which is why the
/// rejection cannot live in the derive. The derive cannot tell an
/// addressing use from a styling one; [`crate::wid_index`] can, because being
/// asked for an index *is* the addressing use.
pub const fn count_wid(table: &[NodeDesc], wid: &str) -> usize {
    if wid.is_empty() {
        return 0;
    }
    let (mut i, mut n) = (0, 0);
    while i < table.len() {
        if bytes_eq(table[i].wid, wid) {
            n += 1;
        }
        i += 1;
    }
    n
}

/// How many nodes of `table` carry the style class `class` —
/// `#[widget_class]`.
///
/// `const`, as [`count_wid`] is. Written for `include_lss!` (M61/T61.4)
/// and superseded there by [`classes_of`], which collects the classes in
/// one pass instead of walking the table once per class. An empty
/// `class` matches nothing.
pub const fn count_class(table: &[NodeDesc], class: &str) -> usize {
    if class.is_empty() {
        return 0;
    }
    let (mut i, mut n) = (0, 0);
    while i < table.len() {
        let classes = table[i].classes;
        let mut j = 0;
        while j < classes.len() {
            if bytes_eq(classes[j], class) {
                n += 1;
                break;
            }
            j += 1;
        }
        i += 1;
    }
    n
}

/// How many nodes of `table` carry an author id — the length of
/// [`wids_of`]'s array.
///
/// **For `include_lss!`'s tree checks** (M61, `docs/plan-lss.md` §2.3).
/// Asserting each `#id` with [`count_wid`] walks the whole table once per
/// id, and in `const` evaluation that is what a check costs: 42 of them
/// over the showcase's table were 88 ms of a warm build, most of kill rule
/// K2's 100 ms (`docs/results-lss.md`). Collecting the ids once and
/// asserting against the short list walks the table once.
pub const fn wid_count(table: &[NodeDesc]) -> usize {
    let (mut i, mut n) = (0, 0);
    while i < table.len() {
        if !table[i].wid.is_empty() {
            n += 1;
        }
        i += 1;
    }
    n
}

/// Every author id in `table`, in table order (`K` is [`wid_count`]).
pub const fn wids_of<const K: usize>(table: &[NodeDesc]) -> [&'static str; K] {
    let mut out = [""; K];
    let (mut i, mut k) = (0, 0);
    while i < table.len() && k < K {
        if !table[i].wid.is_empty() {
            out[k] = table[i].wid;
            k += 1;
        }
        i += 1;
    }
    out
}

/// How many style classes `table` carries, counting a class once per
/// node that has it — the length of [`classes_of`]'s array.
pub const fn class_count(table: &[NodeDesc]) -> usize {
    let (mut i, mut n) = (0, 0);
    while i < table.len() {
        n += table[i].classes.len();
        i += 1;
    }
    n
}

/// Every style class in `table`, flattened (`K` is [`class_count`]).
pub const fn classes_of<const K: usize>(table: &[NodeDesc]) -> [&'static str; K] {
    let mut out = [""; K];
    let (mut i, mut k) = (0, 0);
    while i < table.len() {
        let classes = table[i].classes;
        let mut j = 0;
        while j < classes.len() && k < K {
            out[k] = classes[j];
            k += 1;
            j += 1;
        }
        i += 1;
    }
    out
}

/// Whether `list` holds `name` — the assertion `include_lss!` makes
/// against [`wids_of`] and [`classes_of`]. An empty `name` is never held.
pub const fn names_contain(list: &[&str], name: &str) -> bool {
    if name.is_empty() {
        return false;
    }
    let mut i = 0;
    while i < list.len() {
        if bytes_eq(list[i], name) {
            return true;
        }
        i += 1;
    }
    // A dynamic class (M64/T64.8) is stored with its prefix, and is a class
    // the tree declares all the same. A second pass, so a name found on the
    // first costs the build what it did before (K2, `docs/results-lss.md`).
    let mut i = 0;
    while i < list.len() {
        if is_dyn_of(list[i], name) {
            return true;
        }
        i += 1;
    }
    false
}

/// `a == b` for `&str`, in a `const` context.
#[doc(hidden)]
pub const fn str_eq(a: &str, b: &str) -> bool {
    bytes_eq(a, b)
}

/// `a == b` for `&str`, in a `const` context.
const fn bytes_eq(a: &str, b: &str) -> bool {
    let (a, b) = (a.as_bytes(), b.as_bytes());
    if a.len() != b.len() {
        return false;
    }
    let mut i = 0;
    while i < a.len() {
        if a[i] != b[i] {
            return false;
        }
        i += 1;
    }
    true
}

/// The table index of `$wid` in `$tree`, **checked at compile time**.
///
/// ```
/// # use fulgurite::{wid_index, StaticTree, Widget};
/// # use fulgurite_widgets::ops::Label;
/// #[derive(StaticTree, Default)]
/// #[widget(column, spacing = 0.0)]
/// struct Ui {
///     #[widget_id("title")]
///     title: Label,
/// }
/// const TITLE: usize = wid_index!(Ui, "title");
/// assert_eq!(TITLE, 1);
/// ```
///
/// A misspelled id fails the build rather than marking nothing:
///
/// ```compile_fail
/// # use fulgurite::{wid_index, StaticTree, Widget};
/// # use fulgurite_widgets::ops::Label;
/// # #[derive(StaticTree, Default)]
/// # #[widget(column, spacing = 0.0)]
/// # struct Ui {
/// #     #[widget_id("title")]
/// #     title: Label,
/// # }
/// const OOPS: usize = wid_index!(Ui, "titel");
/// ```
///
/// So does a duplicated one — addressing it would act on the first of
/// them, silently (M26/T26.16):
///
/// ```compile_fail
/// # use fulgurite::{wid_index, StaticTree, Widget};
/// # use fulgurite_widgets::ops::Label;
/// #[derive(StaticTree, Default)]
/// #[widget(column, spacing = 0.0)]
/// struct Two {
///     #[widget_id("row")]
///     a: Label,
///     #[widget_id("row")]
///     b: Label,
/// }
/// const AMBIGUOUS: usize = wid_index!(Two, "row");
/// ```
#[macro_export]
macro_rules! wid_index {
    ($tree:ty, $wid:literal) => {{
        const IDX: usize = {
            let table = <$tree as $crate::widget::Widget>::SUB_TABLE;
            // **Duplicates are refused here, and only here** — see
            // `count_wid`. Addressing one of two identically named
            // nodes silently acts on the first; styling both is
            // deliberate and must keep working.
            match $crate::style::count_wid(table, $wid) {
                1 => {}
                0 => panic!(concat!("no `#[widget_id(\"", $wid, "\")]` in this tree")),
                _ => panic!(concat!(
                    "`#[widget_id(\"", $wid, "\")]` is on more than one node: \
                     addressing it would act on the first. Styling duplicates \
                     by selector is fine; addressing them is not.",
                )),
            }
            match $crate::style::index_of_wid(table, $wid) {
                Some(i) => i,
                None => panic!("unreachable: counted one"),
            }
        };
        IDX
    }};
}

/// Re-cascade one subtree: the node at `root` and its descendants.
///
/// **Sound because every [`Selector`] reads only static facts and the
/// interaction it is handed.** `Id`, `Class`, `Kind`, `Any` and a compound
/// of them (M62/T62.5) read the node's own descriptor and kind; a
/// combinator (T62.6) reads its ancestors' too, and those are as static as
/// the node's; a `:state` part (T62.7a) reads the [`Interaction`] the call
/// is given, which is the one the rest of `out` must have been cascaded
/// under. None reads a sibling or a position. So a node's resolved style is
/// a function of that node, its ancestors, the sheet and the interaction,
/// and re-resolving a contiguous range cannot disagree with re-resolving
/// the table — the matcher walks the whole table above the range, not the
/// range. A change of interaction is [`restyle_states`]'s.
/// **There is no sibling combinator, and this argument needs there to be
/// none**: one would make a node's style read a node outside its
/// ancestry, which a re-cascaded range does not hold
/// (`tests/scoped_cascade.rs`).
///
/// **The caller's contract:** `sheet` must differ from the one last
/// cascaded only in rules that match *inside* the subtree. It is the one
/// thing this cannot check cheaply, so in debug builds it checks it
/// expensively — a full cascade is run and every style outside the
/// range is compared. A release build skips that; a test does not, which
/// is where the mistake will be caught.
///
/// Roles resolve against [`Palette::LIGHT`]; see [`cascade_subtree_with`].
pub fn cascade_subtree<W: crate::widget::Widget + ?Sized>(
    tree: &mut W,
    sheet: Stylesheet,
    out: &mut [Style],
    root: usize,
) {
    cascade_subtree_with(tree, sheet, &Palette::LIGHT, &Interaction::NONE, out, root);
}

/// [`cascade_subtree`], resolving roles against `palette` (M25/T25.11)
/// and states against `live` (M62/T62.7a). Both must be the ones the rest
/// of `out` was cascaded against, for the same reason the sheet must: the
/// debug check compares with a full cascade under them.
pub fn cascade_subtree_with<W: crate::widget::Widget + ?Sized>(
    tree: &mut W,
    sheet: Stylesheet,
    palette: &Palette,
    live: &Interaction,
    out: &mut [Style],
    root: usize,
) {
    cascade_roots(tree, sheet, palette, live, out, core::iter::once(root));
}

/// [`cascade_subtree_with`] for **every** node carrying `#[widget_id(wid)]`
/// — what `Host::restyle_subtree` runs (M46/T46.2). Returns how many
/// subtrees were re-cascaded; 0 means the id matched nothing.
///
/// An id is a set wherever styling reads it: a rule on `Selector::Id`
/// matches every node carrying it, so re-cascading only the first of two
/// left the second on the old sheet. Every root is cascaded **before**
/// the debug witness runs, and the witness checks the union of the
/// ranges: checking after each root would compare the first root's
/// result against a full cascade that has already restyled the second,
/// and fire on a correct call.
pub fn cascade_wid_with<W: crate::widget::Widget + ?Sized>(
    tree: &mut W,
    sheet: Stylesheet,
    palette: &Palette,
    live: &Interaction,
    out: &mut [Style],
    wid: &str,
) -> usize {
    let table = W::SUB_TABLE;
    let roots = WidMatches { table, wid, at: 0 };
    let n = roots.clone().count();
    if n > 0 {
        cascade_roots(tree, sheet, palette, live, out, roots);
    }
    n
}

/// **Whether `out` is what a full cascade of `W`'s main table under these
/// would write** — M94/T94.6 (R-h-shell-4): the check a caller that
/// cascades a part of the tree runs against the sheet it says is in
/// force, every node compared, the part included. `by` names the caller
/// in the panic. Only in a debug build of this crate, with `alloc`;
/// nothing otherwise. Here rather than in the caller because the shell is
/// built with its debug assertions off in this workspace's dev profile
/// (`Cargo.toml`), where a check of its own would never run.
///
/// [`cascade_wid_with`]'s own witness cannot be that check: it cascades
/// and compares under the one sheet it is handed, outside the subtrees,
/// so a caller that hands it a sheet other than the one in force is
/// invisible to it.
#[cfg_attr(not(all(debug_assertions, feature = "alloc")), allow(unused_variables))]
pub fn witness_cascade<W: crate::widget::Widget + ?Sized>(
    sheet: Stylesheet,
    palette: &Palette,
    live: &Interaction,
    out: &[Style],
    by: &str,
) {
    #[cfg(all(debug_assertions, feature = "alloc"))]
    {
        let mut full = out.to_vec();
        cascade_with(W::SUB_TABLE, W::SEEDS, sheet, palette, live, &mut full);
        if let Some(i) = (0..full.len()).find(|&i| full[i] != out[i]) {
            panic!(
                "{by} left node {i} disagreeing with a full cascade under the sheet in force\n  scoped: {:?}\n  \
                 full:   {:?}",
                out[i], full[i]
            );
        }
    }
}

/// Every main-table index carrying `wid`, in table order — the set
/// [`count_wid`] counts. An empty `wid` matches nothing, as there.
#[derive(Clone)]
pub struct WidMatches<'a> {
    table: &'a [NodeDesc],
    wid: &'a str,
    at: usize,
}

impl<'a> WidMatches<'a> {
    pub fn new(table: &'a [NodeDesc], wid: &'a str) -> Self {
        WidMatches { table, wid, at: 0 }
    }
}

impl Iterator for WidMatches<'_> {
    type Item = usize;
    fn next(&mut self) -> Option<usize> {
        if self.wid.is_empty() {
            return None;
        }
        while self.at < self.table.len() {
            let i = self.at;
            self.at += 1;
            if bytes_eq(self.table[i].wid, self.wid) {
                return Some(i);
            }
        }
        None
    }
}

/// What [`restyle_states`] re-cascaded: how many subtrees, and how many
/// nodes in them.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Restyled {
    pub roots: u32,
    pub nodes: u32,
}

/// The most state rules [`restyle_states`] lists before it asks a node
/// whether one names it; a sheet with more asks every rule (64 B of stack).
const STATE_RULES: usize = 32;

/// Whether `r` is one of the state rules [`restyle_states`] lists.
#[inline(always)]
fn is_state_rule(r: &Rule) -> bool {
    matches!(r.selector, Selector::Complex(c) if !c.states.is_empty())
}

/// **What the cascade's fixed-size lists hold for `sheet`, against what
/// they can** — M96/T96.13 (R-j-style-3). `[(no-id rules listed after the
/// first id rule, LOW_RULES), (state rules, STATE_RULES)]`, counted by the
/// same walk the cascade makes ([`Prepared::of`]). A sheet past a list's
/// capacity still styles correctly and pays more per node;
/// `fulgurite-shell`'s `tests/sheet_lists.rs` holds every sheet in the
/// repository inside both. Not API.
#[doc(hidden)]
pub fn cascade_lists(sheet: Stylesheet) -> [(usize, usize); 2] {
    let mut states = 0;
    let prep = Prepared::of(sheet, |_, r| states += usize::from(is_state_rule(r)));
    [(prep.n_low, LOW_RULES), (states, STATE_RULES)]
}

/// **Re-cascade what a change of interaction can restyle, and mark it** —
/// M62/T62.7a (`docs/lss-selectors-decision.md` §3.3).
///
/// A state on node *i* can change only *i*'s style and its descendants':
/// a selector reads a node's ancestors and never its siblings. So the
/// subtrees re-cascaded are those of the nodes whose state changed **and**
/// which some rule's compound naming that state could match — its other
/// parts hold on the node — in its subject or in a step:
///
/// - **`:hovered`** is the hit node and every ancestor (CSS's `:hover`).
///   A move changes it on the nodes between the old and the new hit node
///   and their common ancestor, and on no other; of each side the topmost
///   named node is re-cascaded, whose subtree holds the rest of that side.
///   So a move between two children of `#card` re-cascades nothing at or
///   above `#card`, and a pointer entering the window re-cascades nothing
///   at the root unless a `:hovered` compound names the root.
/// - **`:pressed`**, **`:focused`** and **`:focus-visible`** are the node
///   only, so the old node and the new one.
///
/// A sheet with no `:state` part ([`Stylesheet::states`] empty), or an
/// interaction that did not change, does nothing. The arenas are not
/// touched: their cascade meets no state. `mark` is handed each
/// re-cascaded range, for the host's invalidation.
///
/// `out` must have been cascaded under `was`, against this sheet and
/// palette; debug `alloc` builds check the result against a full cascade
/// under `now`, as [`cascade_subtree`] does, at one full cascade per call.
#[cfg_attr(not(all(debug_assertions, feature = "alloc")), allow(unused_variables))]
pub fn restyle_states<W: crate::widget::Widget + ?Sized>(
    sheet: Stylesheet,
    palette: &Palette,
    out: &mut [Style],
    was: &Interaction,
    now: &Interaction,
    mark: &mut dyn FnMut(core::ops::Range<usize>),
) -> Restyled {
    let used = sheet.states();
    if !used.intersects(StateSet::INPUT) || was.same_input(now) {
        return Restyled::default();
    }
    let (table, seeds) = (W::SUB_TABLE, W::SEEDS);
    // The sheet's facts for the cascade below and the state rules, in one
    // walk: a node is asked against the state rules alone.
    let mut listed = [0u16; STATE_RULES];
    let mut n_listed = 0usize;
    let prep = Prepared::of(sheet, |k, r| {
        if is_state_rule(r) {
            if n_listed < STATE_RULES && k <= u16::MAX as usize {
                listed[n_listed] = k as u16;
            }
            n_listed += 1;
        }
    });
    let names = |i: usize, set: StateSet| -> bool {
        let (d, kind) = (&table[i], seeds[i].kind);
        if n_listed <= STATE_RULES {
            listed[..n_listed].iter().any(|&k| rule_names(&sheet[k as usize], d, kind, set))
        } else {
            sheet.iter().any(|r| rule_names(r, d, kind, set))
        }
    };
    let valid = |x: u32| Some(x as usize).filter(|&v| v < table.len());
    let mut roots = [0usize; 6];
    let mut n = 0usize;
    let mut push = |r: usize| {
        if n < roots.len() {
            roots[n] = r;
            n += 1;
        }
    };
    if used.intersects(StateSet::HOVERED) && was.hovered != now.hovered {
        let (a, b) = (valid(was.hovered), valid(now.hovered));
        let stop = match (a, b) {
            (Some(a), Some(b)) => common_ancestor(table, a, b),
            _ => None,
        };
        for from in [a, b].into_iter().flatten() {
            // Up from the hit node to the common ancestor, which stays
            // hovered: the topmost named node's subtree holds the rest.
            let (mut k, mut top) = (Some(from), None);
            while let Some(x) = k.filter(|&x| Some(x) != stop) {
                if names(x, StateSet::HOVERED) {
                    top = Some(x);
                }
                k = parent_of(table, x);
            }
            if let Some(t) = top {
                push(t);
            }
        }
    }
    if used.intersects(StateSet::PRESSED) && was.pressed != now.pressed {
        for x in [valid(was.pressed), valid(now.pressed)].into_iter().flatten() {
            if names(x, StateSet::PRESSED) {
                push(x);
            }
        }
    }
    let focus = StateSet::FOCUSED.union(StateSet::FOCUS_VISIBLE);
    if used.intersects(focus) && (was.focus != now.focus || was.focus_visible != now.focus_visible) {
        for x in [valid(was.focus), valid(now.focus)].into_iter().flatten() {
            if names(x, focus) {
                push(x);
            }
        }
    }
    let roots = &roots[..n];

    #[cfg(all(debug_assertions, feature = "alloc"))]
    let witness: Vec<Style> = {
        let mut full = out.to_vec();
        cascade_with(table, seeds, sheet, palette, now, &mut full);
        full
    };

    let mut done = Restyled::default();
    for (k, &r) in roots.iter().enumerate() {
        // A root inside another's subtree, or a second copy of one, is
        // re-cascaded with it.
        let covered = roots.iter().enumerate().any(|(j, &q)| {
            (q != r && subtree_range(table, q).contains(&r)) || (q == r && j < k)
        });
        if covered {
            continue;
        }
        let range = subtree_range(table, r);
        cascade_nodes(table, seeds, sheet, &prep, palette, out, range.clone(), None, now);
        done.roots += 1;
        done.nodes += range.len() as u32;
        mark(range);
    }

    #[cfg(all(debug_assertions, feature = "alloc"))]
    for (i, w) in witness.iter().enumerate() {
        if out[i] != *w {
            panic!(
                "restyle_states left node {i} disagreeing with a full cascade under the new interaction \
                 ({now:?}, re-cascaded roots {roots:?}): either the state change reached a node outside \
                 the subtrees it re-cascaded, or `out` was not cascaded under the interaction it was \
                 handed as `was`\n  scoped: {:?}\n  full:   {w:?}",
                out[i]
            );
        }
    }
    done
}

/// Whether `r` has a compound that names a state of `set` and whose other
/// parts hold on node `d` of kind `kind`, in its subject or in a step: a
/// change of that state on the node can change what `r` says about the
/// node or a descendant of it.
fn rule_names(r: &Rule, d: &NodeDesc, kind: &str, set: StateSet) -> bool {
    let names_in = |parts: &[Simple]| {
        parts.iter().any(|p| matches!(p, Simple::State(s) if s.intersects(set))) && holds_but_states(parts, d, kind)
    };
    match r.selector {
        Selector::Complex(c) if c.states.intersects(set) => {
            names_in(c.subject) || c.ancestors.iter().any(|s| names_in(s.parts))
        }
        _ => false,
    }
}

/// What node `i` of `tree` answers for its widget states.
#[cfg(feature = "alloc")]
fn ask<W: crate::widget::Widget + ?Sized>(tree: &W, i: usize) -> StateSet {
    tree.node(i).style_state().and(StateSet::WIDGET.union(StateSet::DYNAMIC))
}

/// The bits of node `d`'s state that some rule of `sheet` can see
/// (M64/T64.8): the widget states when a widget-state compound names the
/// node, and each dynamic class some `.class` part names. A change outside
/// them restyles nothing, so the snapshot does not re-cascade for it.
#[cfg(feature = "alloc")]
fn named_bits(sheet: Stylesheet, d: &NodeDesc, kind: &str) -> StateSet {
    let mut mask = StateSet::NONE;
    if sheet.states().intersects(StateSet::WIDGET) && sheet.iter().any(|r| rule_names(r, d, kind, StateSet::WIDGET)) {
        mask = StateSet::WIDGET;
    }
    if DYNAMIC_CLASSES && d.flags & NodeDesc::DYN_CLASSES != 0 {
        for r in sheet.iter() {
            let mut name = |c: &str| {
                if let Some(k) = dyn_slot(d, c) {
                    mask = mask.union(StateSet::dynamic(k));
                }
            };
            match r.selector {
                Selector::Class(c) => name(c),
                Selector::Complex(c) => {
                    for p in c.subject.iter().chain(c.ancestors.iter().flat_map(|s| s.parts.iter())) {
                        if let Simple::Class(c) = p {
                            name(c);
                        }
                    }
                }
                _ => {}
            }
        }
    }
    mask
}

/// **The widget states the styles were cascaded under** — M62/T62.7b
/// (`docs/lss-selectors-decision.md` §3.3, "Built"): one entry per
/// main-table node that some widget-state compound of the sheet names (its
/// other parts hold on the node, in the subject or in a step), with what
/// the node answered ([`Node::style_state`](crate::widget::Node::style_state)).
///
/// The cascade reads this, lent through [`Interaction::with_widgets`], and
/// never the tree: a cascade entry takes no tree for a widget state, and a
/// node no rule names is never asked. A host keeps one beside its styles
/// (the driver's, [`crate::driver::Driver::widgets`]), re-lists it with
/// [`WidgetStates::watch`] whenever its sheet changes, and the driver
/// compares it with the tree every pump ([`restyle_widget_states`]).
///
/// Only with `alloc`: a firmware without one keeps no snapshot, and
/// [`Stylesheet::new`] refuses a widget state there.
#[cfg(feature = "alloc")]
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct WidgetStates {
    at: Vec<Watched>,
}

#[cfg(feature = "alloc")]
impl WidgetStates {
    /// Watching nothing.
    pub fn new() -> WidgetStates {
        WidgetStates::default()
    }

    /// The snapshot, sorted by node: what [`Interaction::with_widgets`]
    /// takes.
    pub fn as_slice(&self) -> &[Watched] {
        &self.at
    }

    /// **List the nodes `sheet`'s widget-state compounds name, and ask
    /// each its state** — what a host runs when it takes a sheet, before
    /// it cascades. O(nodes × rules), once per sheet; a sheet that names
    /// no widget state lists nothing and asks nothing.
    pub fn watch<W: crate::widget::Widget + ?Sized>(&mut self, tree: &W, sheet: Stylesheet) {
        self.at.clear();
        // M64/T64.8: a node that declares a dynamic class is watched for it,
        // whatever states the sheet names.
        let dynamic = DYNAMIC_CLASSES && W::SUB_TABLE.iter().any(|d| d.flags & NodeDesc::DYN_CLASSES != 0);
        if !(sheet.states().intersects(StateSet::WIDGET) || dynamic) {
            return;
        }
        let seeds = W::SEEDS;
        for (i, d) in W::SUB_TABLE.iter().enumerate() {
            let mask = named_bits(sheet, d, seeds[i].kind);
            if !mask.is_empty() {
                self.at.push(Watched { node: i as u32, state: ask(tree, i), mask, changed: false });
            }
        }
    }
}

/// **Re-cascade the nodes whose widget state changed, and mark them** —
/// M62/T62.7b (`docs/lss-selectors-decision.md` §3.3, "Built").
///
/// Every node `widgets` watches is asked its state
/// ([`Node::style_state`](crate::widget::Node::style_state), by table index,
/// so a wrapper is never the receiver); each one whose answer differs from
/// the snapshot has its subtree re-cascaded and handed to `mark`, and the
/// snapshot takes the new answer. A state on a node reaches only the node
/// and its descendants, as an input state does ([`restyle_states`]), so a
/// toggle flipping under `#form:checked .hint` re-cascades `#form`'s
/// subtree and nothing else, and a node no widget-state compound names is
/// never asked.
///
/// **Every watched node, not the marked ones**: a widget may change its own
/// state in its own layout (a chooser closes on a choice there), which no
/// mark records. The driver runs this before layout, for
/// what input and the bindings changed, and again after the frame, for
/// what layout did, which then lands on the next frame.
///
/// `out` must have been cascaded under `input` and `widgets`; debug builds
/// check the result against a full cascade under the new snapshot. A sheet
/// with no widget state does nothing and asks nothing. No allocation.
#[cfg(feature = "alloc")]
#[allow(clippy::too_many_arguments)]
pub fn restyle_widget_states<W: crate::widget::Widget + ?Sized>(
    tree: &W,
    sheet: Stylesheet,
    palette: &Palette,
    input: &Interaction<'_>,
    widgets: &mut WidgetStates,
    out: &mut [Style],
    mark: &mut dyn FnMut(core::ops::Range<usize>),
) -> Restyled {
    // Empty unless the sheet names a widget state or a dynamic class
    // (`WidgetStates::watch`).
    if widgets.at.is_empty() {
        return Restyled::default();
    }
    let mut any = false;
    for w in widgets.at.iter_mut() {
        let now = ask(tree, w.node as usize);
        if now != w.state {
            // Only a change some rule can see re-cascades (M64/T64.8); the
            // snapshot takes the new answer either way.
            w.changed = now.and(w.mask) != w.state.and(w.mask);
            any |= w.changed;
            w.state = now;
        }
    }
    if !any {
        return Restyled::default();
    }
    let (table, seeds) = (W::SUB_TABLE, W::SEEDS);
    let live = input.with_widgets(&widgets.at);

    #[cfg(debug_assertions)]
    let witness: Vec<Style> = {
        let mut full = out.to_vec();
        cascade_with(table, seeds, sheet, palette, &live, &mut full);
        full
    };

    let prep = Prepared::of(sheet, |_, _| {});
    let mut done = Restyled::default();
    // The snapshot is in table order, so a changed node inside the last
    // re-cascaded subtree is covered by it.
    let mut end = 0usize;
    for w in widgets.at.iter().filter(|w| w.changed) {
        let r = w.node as usize;
        if r < end {
            continue;
        }
        let range = subtree_range(table, r);
        end = range.end;
        cascade_nodes(table, seeds, sheet, &prep, palette, out, range.clone(), None, &live);
        done.roots += 1;
        done.nodes += range.len() as u32;
        mark(range);
    }

    #[cfg(debug_assertions)]
    for (i, w) in witness.iter().enumerate() {
        if out[i] != *w {
            panic!(
                "restyle_widget_states left node {i} disagreeing with a full cascade under the new widget \
                 states ({:?}): the state change reached a node outside the subtrees it re-cascaded, or \
                 `out` was not cascaded under the snapshot it was handed\n  scoped: {:?}\n  full:   {w:?}",
                live.widgets, out[i]
            );
        }
    }
    widgets.at.iter_mut().for_each(|w| w.changed = false);
    done
}

/// The parent of `i` on `table`, if it has one.
fn parent_of(table: &[NodeDesc], i: usize) -> Option<usize> {
    let p = table[i].parent;
    (p != crate::desc::NO_PARENT).then_some(p as usize)
}

/// The nearest node that is `a` or an ancestor of it and `b` or an
/// ancestor of it. In pre-order a parent's index is below its child's, so
/// the larger index steps up until the two meet.
fn common_ancestor(table: &[NodeDesc], mut a: usize, mut b: usize) -> Option<usize> {
    while a != b {
        if a > b {
            a = parent_of(table, a)?;
        } else {
            b = parent_of(table, b)?;
        }
    }
    Some(a)
}

/// The scoped cascade over one or more roots, then the debug witness
/// over the union of their ranges.
#[cfg_attr(not(feature = "alloc"), allow(unused_variables))]
fn cascade_roots<W: crate::widget::Widget + ?Sized>(
    tree: &mut W,
    sheet: Stylesheet,
    palette: &Palette,
    live: &Interaction,
    out: &mut [Style],
    roots: impl Iterator<Item = usize> + Clone,
) {
    let table = W::SUB_TABLE;

    // Gated on `alloc` as well as the profile (M13/T13.3): this check
    // allocates a whole second style array, and it is gated on
    // `debug_assertions`, which is a *profile*, not a feature — so
    // without the `alloc` clause an embedded debug build would allocate
    // inside the cascade, on the one target where that is least
    // affordable. The check survives wherever a `Vec` is nameable,
    // which is every build that has a stylesheet to get wrong.
    #[cfg(all(debug_assertions, feature = "alloc"))]
    let witness: Vec<Style> = {
        let mut full = out.to_vec();
        cascade_with(table, W::SEEDS, sheet, palette, live, &mut full);
        full
    };

    for root in roots.clone() {
        let range = subtree_range(table, root);
        cascade_range(table, W::SEEDS, sheet, palette, out, range.clone(), None, live);
        // Only where arenas exist (M52/T52.4): see `cascade_deep_with`.
        #[cfg(feature = "alloc")]
        for i in range {
            cascade_arenas(tree.node_mut(i), sheet, palette, Outer { table, seeds: W::SEEDS, owner: i });
        }
    }

    #[cfg(all(debug_assertions, feature = "alloc"))]
    for (i, w) in witness.iter().enumerate() {
        if roots.clone().any(|r| subtree_range(table, r).contains(&i)) {
            continue;
        }
        if out[i] == *w {
            continue;
        }
        // Before blaming the sheet, ask whether the root's id is on
        // another node: then the rule that "matches outside the subtree"
        // matches a second copy of the same id, which is a caller that
        // addressed one of a set (M46/T46.2).
        let root = roots.clone().next().unwrap_or(0);
        let wid = table[root].wid;
        let copies = count_wid(table, wid);
        if copies > 1 {
            panic!(
                "cascade_subtree({root}) left node {i} disagreeing with a full cascade: \
                 `#[widget_id(\"{wid}\")]` is on {copies} nodes, and a scoped cascade of \
                 one of them restyles only that one -- re-cascade every match \
                 (`cascade_wid_with`, which `Host::restyle_subtree` uses)"
            );
        }
        panic!(
            "cascade_subtree({root}) left node {i} disagreeing with a full cascade: the \
             sheet changed a rule that matches outside the subtree\n  scoped: {:?}\n  full:   {w:?}",
            out[i]
        );
    }
}

/// Cascade a tree *and every off-table arena under it*.
///
/// [`cascade`] walks one table, which is every host's entry point — and
/// every construct that keeps children off the table was therefore
/// unreachable by a stylesheet. A rule could not set the padding of a
/// repeater's row, and an `#[widget_id]` inside a template was dead for
/// styling as well as for agent selectors. Only the repeater's case was
/// documented as a known limit; `Either`, `List`, `Dyn` and the enum
/// derive inherited it silently, which is the difference between a
/// decision and an accident (`docs/plan-review-fixes.md` F4.5).
///
/// Recursion is by *template*: an arena's instances share one style row,
/// so a rule matching inside a template applies to every instance of it.
/// A selector with combinators reaches into a template from the main table
/// (`#list > Row`, M62/T62.6): the chain walks off the template's root onto
/// the arena's owner, which is one node for every instance.
/// Per-instance styling would need per-instance rows and a selector
/// vocabulary that can name a row; neither exists, and this does not
/// pretend otherwise.
///
/// Roles resolve against [`Palette::LIGHT`]; a host holding a palette
/// calls [`cascade_deep_with`].
pub fn cascade_deep<W: crate::widget::Widget + ?Sized>(
    tree: &mut W,
    sheet: Stylesheet,
    out: &mut [Style],
) {
    cascade_deep_with(tree, sheet, &Palette::LIGHT, &Interaction::NONE, out);
}

/// [`cascade_deep`], resolving the sheet's palette roles against
/// `palette` — what `Host::set_stylesheet` and `Host::set_palette` run
/// (M25/T25.11).
///
/// **Without `alloc` this is `cascade_with` and nothing else** (M52/T52.4):
/// there are no arenas, so the arena loop is compiled out with them. It
/// used to stay in with an empty body, and its `&mut dyn Node` coercion
/// linked every widget's `on_event` and `hit` into a leaf firmware that
/// takes no input. **An `alloc` build still pays that** — the loop asks
/// every node, through the vtable, whether it owns an arena — until a
/// derive-computed "has arenas" constant lets it skip the types that
/// cannot (M26 Phase D finding 9, promoted and not built);
/// `docs/results-embedded.md` records what it costs.
#[cfg_attr(not(feature = "alloc"), allow(unused_variables))]
pub fn cascade_deep_with<W: crate::widget::Widget + ?Sized>(
    tree: &mut W,
    sheet: Stylesheet,
    palette: &Palette,
    live: &Interaction,
    out: &mut [Style],
) {
    cascade_with(W::SUB_TABLE, W::SEEDS, sheet, palette, live, out);
    #[cfg(feature = "alloc")]
    for i in 0..W::SUB_TABLE.len() {
        cascade_arenas(tree.node_mut(i), sheet, palette, Outer { table: W::SUB_TABLE, seeds: W::SEEDS, owner: i });
    }
}

/// Re-run the cascade over every **arena** in `tree`, and nothing else.
///
/// **Because an arena is not there when the sheet is.** A stylesheet is
/// applied once, before the first frame; a `Repeat`'s row template lives
/// in an arena that does not exist until the repeater has been laid
/// out. So every rule naming a node inside a repeated row has been dead
/// since arenas landed — silently, because the main table carries every
/// *other* node including an enum's inactive variants, and because the
/// sheet lint runs after a pump and therefore sees an arena the cascade
/// never did (M27/T27.11, found while making a `DataGrid`'s rows line up
/// with its own header).
///
/// The main table is not touched: it was cascaded when the sheet was
/// set, and re-running it every time the application changed would be
/// the per-frame cascade M16 removed.
///
/// A no-op without `alloc`, where no arena exists, and compiled to one:
/// the walk is gated with them (M52/T52.4), so it links no vtable.
#[cfg_attr(not(feature = "alloc"), allow(unused_variables))]
pub fn cascade_arenas_deep<W: crate::widget::Widget + ?Sized>(
    tree: &mut W,
    sheet: Stylesheet,
    palette: &Palette,
) {
    cascade_arenas_marked(tree, sheet, palette, crate::invalidate::Changed::ALL);
}

/// [`cascade_arenas_deep`], over only the nodes `changed` marks —
/// M53/T53.2 (`docs/plan-frame-cost.md`, R6-F3). Returns how many arenas
/// it cascaded.
///
/// **An arena needs the cascade only when it is new.** Its style row is
/// per *template* (`Arena::ensure_style`), not per row, so a repeater
/// scrolling to new rows does not need it; a widget value that was
/// *replaced* — a `Repeat` assigned, an `Option` becoming `Some`, an enum
/// switching to a variant that holds one — does, because the new arena
/// has never seen the sheet. A replacement is a write to the tree, and a
/// write the frame knows about is marked, so the marked nodes are the
/// only ones that can hold a new arena. That is the completeness
/// `Boundaries`' layout already stands on (M41).
///
/// So this walks the nodes inside each marked range and asks only them.
/// `Host::pump_with` ran the whole-table walk on every handled click
/// until T53.2 — every node asked, for a click on a box that owns no
/// arena. [`Changed::ALL`](crate::invalidate::Changed::ALL) — everything
/// marked, and every `Everything` frame — walks the whole table, as
/// before.
///
/// **Not a list of owners kept from the last full walk**, which is what
/// the plan proposed (§2.2(b)): an arena that *appears* inside a
/// narrowed range — the `Option` and enum cases — is not on a list built
/// before it existed, and `fulgurite-shell/tests/arena_marks.rs`
/// shows both. Walking the marked nodes finds it, because the write that
/// made it marked it.
///
/// Without `alloc` it walks nothing and answers 0: the loops are gated
/// with the arenas (M52/T52.4), for the reason [`cascade_arenas_deep`]
/// gives.
#[cfg_attr(not(feature = "alloc"), allow(unused_variables))]
pub fn cascade_arenas_marked<W: crate::widget::Widget + ?Sized>(
    tree: &mut W,
    sheet: Stylesheet,
    palette: &Palette,
    changed: crate::invalidate::Changed<'_>,
) -> usize {
    #[cfg_attr(not(feature = "alloc"), allow(unused_mut))]
    let mut done = 0;
    #[cfg(feature = "alloc")]
    {
        let n = W::SUB_TABLE.len();
        match changed.ranges() {
            None => {
                for i in 0..n {
                    done += cascade_arenas(tree.node_mut(i), sheet, palette, Outer { table: W::SUB_TABLE, seeds: W::SEEDS, owner: i });
                }
            }
            Some(ranges) => {
                for r in ranges {
                    for i in r.start..r.end.min(n) {
                        done += cascade_arenas(tree.node_mut(i), sheet, palette, Outer { table: W::SUB_TABLE, seeds: W::SEEDS, owner: i });
                    }
                }
            }
        }
    }
    done
}

/// **A template's row looks** — M64/T64.15 (`docs/lss-selectors-decision.md`
/// §7): three walks of the template's root alone, from its seed and in the
/// sheet's order, each with one row state held on the root (`:hovered`,
/// `:selected`, both). So specificity and order are the cascade's own: a
/// more specific rule that names no state still wins over a row rule. A
/// look is present where some rule naming a state matched, and absent for a
/// root resolved disabled. Only the three colours are kept: a row rule
/// sets nothing else (the `.lss` lowering and the tree check refuse it, and
/// `W1010` reports what a hand-written sheet sets past them). Cold and out
/// of line: it runs per arena cascade, for a sheet with a row state.
#[cfg(feature = "alloc")]
#[cold]
#[inline(never)]
fn row_looks(table: &[NodeDesc], seeds: &[Seed], sheet: Stylesheet, palette: &Palette, outer: &Outer<'_>) -> crate::arena::RowLooks {
    let mut out = crate::arena::RowLooks::NONE;
    let (d, seed) = (&table[0], &seeds[0]);
    for (hovered, selected) in [(true, false), (false, true), (true, true)] {
        let held = match (hovered, selected) {
            (true, false) => StateSet::HOVERED,
            (false, true) => StateSet::SELECTED,
            _ => StateSet::ROW,
        };
        let live = Interaction::rows(held);
        let at = Pos { table, seeds, i: 0, outer: Some(outer), live: &live, disabled: false };
        let mut s = seed.style(palette);
        let mut present = false;
        for r in sheet.iter() {
            if matches(&r.selector, d, seed.kind, &at) {
                r.patch.apply_to(&mut s, palette);
                present |= !r.selector.states().is_empty();
            }
        }
        if present && !s.disabled {
            out.set(hovered, selected, crate::arena::RowLook { present: true, bg: s.background, fg: s.color, border: s.border_color });
        }
    }
    out
}

/// **A row template's class variants** — M104/T104.6
/// (`arena::Arena::style_for`): the template cascaded once per combination
/// `b` of its root's `d` dynamic classes but none, into `classed[(b - 1) *
/// n..b * n]`, each with `b` held on the root (`Interaction::rows`,
/// `Pos::dyn_class`). Sized and walked only when some rule names one of
/// them (`named_bits`), and emptied otherwise. Cold and out of line: per
/// arena cascade, which is per sheet, palette or new arena.
#[cfg(all(feature = "alloc", feature = "rich-style"))]
#[cold]
#[inline(never)]
fn class_variants(
    table: &[NodeDesc],
    seeds: &[Seed],
    sheet: Stylesheet,
    palette: &Palette,
    outer: &Outer<'_>,
    classed: &mut alloc::vec::Vec<Style>,
) {
    let (n, d) = (table.len(), dyn_class_count(table));
    if n == 0 || d == 0 || named_bits(sheet, &table[0], seeds[0].kind).and(StateSet::DYNAMIC).is_empty() {
        classed.clear();
        return;
    }
    let want = ((1usize << d) - 1) * n;
    if classed.len() != want {
        classed.clear();
        // Exactly, as the template's own row is (`Repeat::heap_bound`).
        classed.reserve_exact(want);
        classed.resize(want, Style::default());
    }
    for b in 1..(1usize << d) {
        let live = Interaction::rows(StateSet(((b as u16) & 0xF) << 12));
        cascade_range(table, seeds, sheet, palette, &mut classed[(b - 1) * n..b * n], 0..n, Some(outer), &live);
    }
}

/// Cascade every arena `node` owns, and every arena under those; how
/// many.
///
/// **Compiled only with `alloc`** (M52/T52.4), because Repeat, List and
/// Dyn — every arena — are. Its callers' loops are gated the same way,
/// and that is the part that matters: the loop hands `tree.node_mut(i)`,
/// a `&mut dyn Node`, to this function, and the coercion instantiates
/// every method of every node type in the tree. With the body compiled
/// out and the loop left in, a style-only leaf firmware linked every
/// widget's `on_event` and `hit` for nothing (R12-F4,
/// `docs/results-embedded.md`).
///
/// **Below its owner** (M62/T62.6, `docs/lss-selectors-decision.md` §2):
/// `outer` is the table the node is on and its index there, so a chain
/// that walks off a template's root continues at the owner and up that
/// table — `#list > .row` reaches every row of `#list`'s repeater. Sound
/// per template, because every instance of a template has the same owner,
/// and a template is the grain an arena is styled at.
#[cfg(feature = "alloc")]
fn cascade_arenas(node: &mut dyn crate::widget::Node, sheet: Stylesheet, palette: &Palette, outer: Outer<'_>) -> usize {
    let mut done = 0;
    for a in 0..node.arena_count() {
        let Some(arena) = node.arena_mut(a) else { continue };
        // Every arena carries its seeds (M26/T26.10); the
        // instance-reading fallback this used to have is deleted.
        let n = arena.table.len();
        // Every state unmet (M62/T62.7a): a template's style is every
        // row's, and no interaction is every row's.
        cascade_range(arena.table, arena.seeds, sheet, palette, arena.style, 0..n, Some(&outer), &Interaction::NONE);
        // The row looks beside it (M64/T64.15), for an owner whose rows
        // have a hovered or selected state; walked only for a sheet that
        // names one, and none otherwise, so a sheet that dropped its row
        // rules drops the looks with them.
        if let Some(looks) = arena.looks.filter(|_| crate::ops::HONOURS_ROW_LOOKS) {
            *looks = if n > 0 && sheet.states.intersects(StateSet::ROW) {
                row_looks(arena.table, arena.seeds, sheet, palette, &outer)
            } else {
                crate::arena::RowLooks::NONE
            };
        }
        // **The class variants** (M104/T104.6, `arena::Arena::style_for`):
        // the whole template again under each combination of its root's
        // dynamic classes but none, for an owner that lends them
        // (`Repeat`) and a sheet that names one of them. A sheet that
        // names none drops them, so every row is styled as the template.
        #[cfg(feature = "rich-style")]
        if let Some(classed) = arena.classed {
            class_variants(arena.table, arena.seeds, sheet, palette, &outer, classed);
        }
        done += 1;
    }
    // Arenas nested inside an arena's template are not reached: the
    // template is borrowed shared while its style row is borrowed
    // exclusively, so descending needs a second pass the borrow checker
    // will not give from here. A `List<Repeat<_, _>>` therefore styles the
    // list's rows but not the repeater's. Recorded rather than papered
    // over; the shape that fixes it is an arena walk that yields owned
    // handles, which is F4.4's territory.
    done
}

/// **A node's dynamic classes stop at [`Classes::MAX`]** — M96/T96.18
/// (R-j-style-5). `StateSet::dynamic(k)` is `1 << (12 + k)` on a `u16`, and
/// the derive caps a field at four, but [`NodeDesc::with_classes`] is public
/// and counted nothing: a hand-written node declaring a fifth dynamic class
/// shifted past bit 15 in `named_bits` (a debug build panics on the
/// overflow; a release build masks it and reads the hovered bit).
#[cfg(all(test, feature = "alloc", feature = "rich-style"))]
mod dynamic_class_cap_tests {
    use super::{named_bits, Classes, Patch, Rule, Selector, StateSet, Stylesheet};
    use crate::desc::NodeDesc;

    const FOUR: &[&str] = &["\u{1f}a", "\u{1f}b", "\u{1f}c", "\u{1f}d"];
    const FIVE: &[&str] = &["\u{1f}a", "\u{1f}b", "\u{1f}c", "\u{1f}d", "\u{1f}e"];

    fn bits(classes: &'static [&'static str], name: &'static str) -> StateSet {
        let d = NodeDesc::EMPTY.with_classes(classes);
        let rules = [Rule::new(Selector::Class(name), Patch::new())];
        named_bits(Stylesheet::new(&rules), &d, "Label")
    }

    /// The accept direction: the fourth is slot 3, bit 15.
    #[test]
    fn four_dynamic_classes_are_slots_zero_to_three() {
        assert_eq!(Classes::MAX, 4);
        let d = bits(FOUR, "d");
        println!("the fourth dynamic class names bits {:#06x} (want {:#06x})", d.bits(), StateSet::dynamic(3).bits());
        assert_eq!(d, StateSet::dynamic(3));
    }

    /// A node built as a struct literal past the cap, which `with_classes`
    /// never saw, gets no slot for the fifth: no bit, not bit `k - 4`.
    #[test]
    fn a_literal_node_past_the_cap_names_no_bit_for_the_fifth() {
        let d = NodeDesc { classes: FIVE, flags: NodeDesc::DYN_CLASSES, ..NodeDesc::EMPTY };
        let rules = [Rule::new(Selector::Class("e"), Patch::new())];
        let e = named_bits(Stylesheet::new(&rules), &d, "Label");
        println!("a literal node's fifth dynamic class names bits {:#06x} (want 0)", e.bits());
        assert_eq!(e, StateSet::NONE);
    }

    /// The refusal: a fifth is refused where the node is declared, by name.
    #[test]
    #[should_panic(expected = "at most Classes::MAX (4) dynamic classes")]
    fn a_fifth_dynamic_class_is_refused_where_the_node_is_declared() {
        let e = bits(FIVE, "e");
        println!("the fifth dynamic class names bits {:#06x}", e.bits());
    }
}

/// **[`compound_matches`] calls, counted** — M97/T97.26's arm
/// (R-k-core-style-lss-4, `docs/results-costs-m97d.md`). Only in this
/// crate's own unit tests (`cfg(test)`), so no build a consumer or a
/// firmware links has it; per thread, so a sibling test running beside one
/// cannot move its count (R-k-close-12).
#[cfg(all(test, feature = "std"))]
mod match_count {
    std::thread_local! {
        pub(super) static CALLS: core::cell::Cell<u64> = const { core::cell::Cell::new(0) };
    }
}

/// **Descendant matching on a deep chain** — M97/T97.26
/// (R-k-core-style-lss-4). A chain of `depth` nested nodes, each carrying
/// `.a`, against one rule `.x .a .a .a .a .a .a .a .a`: the subject `.a`,
/// seven descendant `.a` steps, and a farthest `.x` that no node carries,
/// so the rule matches nothing and every way of placing the steps on the
/// chain fails. The count is [`compound_matches`] calls for one cascade.
#[cfg(all(test, feature = "std"))]
mod descendant_tests {
    use super::{cascade, match_count, Complex, Patch, Rule, Seed, Selector, Simple, Step, Style, Stylesheet};
    use crate::desc::{NodeDesc, NO_PARENT};
    use std::vec::Vec;

    static A: [Simple; 1] = [Simple::Class("a")];
    static X: [Simple; 1] = [Simple::Class("x")];
    /// `.x` farthest, then seven `.a`, nearest first.
    static STEPS: [Step; 8] = [
        Step::descendant(&A),
        Step::descendant(&A),
        Step::descendant(&A),
        Step::descendant(&A),
        Step::descendant(&A),
        Step::descendant(&A),
        Step::descendant(&A),
        Step::descendant(&X),
    ];
    static SEL: Complex = Complex::new(&A, &STEPS);

    /// One cascade over a `depth` chain: (`compound_matches` calls, nodes
    /// the rule matched).
    pub(super) fn cascade_chain(depth: usize) -> (u64, usize) {
        let table: Vec<NodeDesc> = (0..depth)
            .map(|i| {
                let parent = if i == 0 { NO_PARENT } else { (i - 1) as u32 };
                let (child, n) = if i + 1 < depth { ((i + 1) as u32, 1) } else { (0, 0) };
                NodeDesc::new(child, parent, 0, n, NodeDesc::CONTAINER).with_classes(&["a"])
            })
            .collect();
        let seeds: Vec<Seed> = (0..depth).map(|_| Seed::unlinted("k", Style::default)).collect();
        let rules = [Rule::new(Selector::Complex(&SEL), Patch::new().radius(3.0))];
        let mut out = std::vec![Style::default(); depth];
        match_count::CALLS.with(|c| c.set(0));
        cascade(&table, &seeds, Stylesheet::new(&rules), &mut out);
        let calls = match_count::CALLS.with(|c| c.get());
        (calls, out.iter().filter(|s| s.radius == 3.0).count())
    }

    /// The gate: calls per cascade at each depth, at most a bound linear
    /// in depth per node, `nodes × (depth + steps + 1)`, printed beside it.
    #[test]
    fn descendant_matching_on_a_deep_chain_counts_its_calls() {
        for depth in [8usize, 16, 24, 32, 40, 48] {
            let (calls, matched) = cascade_chain(depth);
            let bound = (depth * (depth + STEPS.len() + 1)) as u64;
            std::println!("depth {depth:2}: {calls} compound_matches calls per cascade (bound {bound}), {matched} nodes matched");
            assert_eq!(matched, 0, "setup: the rule names a `.x` no node carries");
            assert!(calls <= bound, "depth {depth}: {calls} compound_matches calls for one cascade, over {bound}: descendant matching backtracks");
        }
    }
}
