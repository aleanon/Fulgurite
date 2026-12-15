//! The paint target — plan T5.1, widened by M10a.
//!
//! Paint stops folding a checksum and starts emitting drawing commands.
//! This is the seam a renderer consumes: widgets describe *what* to
//! draw, and the renderer decides *how*, so a renderer can be injected
//! at the shell as `&mut dyn Renderer` without appearing anywhere in a
//! widget signature (the answer recorded in
//! `docs/plan-agent-parity.md`'s appendix).
//!
//! **There are two seams here, not one.** [`Painter`] is where a widget
//! *writes*; `Renderer` (behind `alloc`) is where a frame is *read*. Until M10a a
//! widget wrote into a concrete `DisplayList` (behind `alloc`) and the two were
//! conflated — which meant painting required an allocator whether or not
//! anything wanted a list. Collecting into a `DisplayList` is now one
//! implementation of `Painter` among others.
//!
//! In that collecting implementation, text is stored as a range into one
//! shared buffer rather than a `String` per command, so a frame's worth
//! of text costs one growable allocation reused between frames. A
//! `Painter` that does not collect receives the bytes directly and has
//! no buffer to intern into — which is why the trait takes `&str`.

/// Straight sRGB, 8 bits per channel.
// `alloc`, not the std prelude: this crate is `no_std` when the
// `std` feature is off (M13/T13.1), and absent entirely without the
// `alloc` feature (T13.4).
use crate::desc::Point;
/// Re-exported beside [`Cmd::Text`], which carries it (M63/T63.3).
pub use crate::style::{TextAlign, TextLook};

#[cfg(feature = "alloc")]
use crate::retain::Damage;
#[cfg(feature = "alloc")]
use alloc::string::String;
#[cfg(feature = "alloc")]
use alloc::vec::Vec;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct Color(pub u8, pub u8, pub u8, pub u8);

impl Color {
    pub const BLACK: Color = Color(0, 0, 0, 255);
    pub const TRANSPARENT: Color = Color(0, 0, 0, 0);
}

/// `[x0, y0, x1, y1]`, absolute.
pub type Rect = [f32; 4];

/// One round of the mixing function every checksum here uses — for
/// **scalars** (a rect's bits, a colour, a size, a tag), never for text.
///
/// Written out three times before 2026-09-02 — twice in this file and
/// once in `ops.rs`, where the shared helper sat with no callers
/// (F6.1). The journal's `measure_into` uses the same constant, so a
/// container's folded signature mixes the way a leaf's does.
///
/// **Linear, and that is why text does not go through it** (M46/T46.1).
/// `h·K + v` over ℤ/2⁶⁴ means two inputs of one length collide whenever
/// a small integer combination of their differences vanishes, which a
/// lattice reduction finds in seconds, and a fold from 0 cannot see a
/// leading zero. For a rect or a colour nobody chooses the difference;
/// for displayed text somebody may. Text goes through [`hash_bytes`].
#[inline]
pub(crate) fn fold(h: u64, v: u64) -> u64 {
    h.wrapping_mul(K).wrapping_add(v)
}

/// `fold`'s multiplier, the golden ratio in 64 bits.
const K: u64 = 0x9E37_79B9_7F4A_7C15;

/// A 64-bit hash of a byte string: **the one text identity** in this
/// crate (M46/T46.1). `Recording::text_run` (retention),
/// `DisplayList::hash_from` (the agent journal's signatures, behind `alloc`) and
/// `FoldedText::fold_of` (the `Button`/`Badge`/`Chip` memo key) all call
/// it, so the three cannot disagree about when two strings are the same.
///
/// Seeded with the length, one folded multiply per 8-byte word (the
/// 128-bit product's halves xored, wyhash's step), SplitMix64's
/// finaliser. What that guarantees, and what it does not:
///
/// - **Two strings of different lengths start from different seeds**, so
///   `"x"` and `"\0x"` — equal under a fold from 0 — are separated by
///   construction.
/// - **It is not linear**, so the solved pairs of `fold` (a same-length
///   collision found by lattice reduction) do not carry over, and its
///   step is **not a bijection of the word**, so a second word cannot be
///   *computed* to cancel a first — which the review's rotate-xor-multiply
///   mix allowed with one xor (`docs/plan-hash-identity.md` §6).
/// - **It is unkeyed, and not a security boundary.** Someone who reads
///   this function can search for a collision, and a keyed PRF was
///   measured and refused on cost (`docs/results-retention.md`, "What a
///   text hash guarantees"). What a found collision can do is keep a
///   stale label on screen; it cannot skip anything else.
///
/// The cost against the per-byte fold it replaced is in the same section:
/// cheaper from about a word up, and within its kill rule at 9 B.
#[inline]
pub fn hash_bytes(bytes: &[u8]) -> u64 {
    let mut h = (bytes.len() as u64).wrapping_mul(K);
    let mut words = bytes.chunks_exact(8);
    for w in &mut words {
        let mut b = [0u8; 8];
        b.copy_from_slice(w);
        h = folded_mul(h ^ u64::from_le_bytes(b), P);
    }
    let r = words.remainder();
    if !r.is_empty() {
        h = folded_mul(h ^ tail(r), P);
    }
    finalise(h)
}

/// wyhash's odd multiplier for the per-word step.
const P: u64 = 0xe703_7ed1_a0b4_28db;

/// One step of [`hash_bytes`]'s mix, for a caller folding several hashed
/// texts and words into one key (`text::Fold`, M92/T92.69): the same
/// non-linear step, so a second word cannot be computed to cancel a first.
#[inline]
pub(crate) fn mix(h: u64, v: u64) -> u64 {
    folded_mul(h ^ v, P)
}

/// The low and high halves of the 128-bit product, xored. Unlike a
/// 64-bit multiply this is not invertible, so the step does not map
/// words one-to-one onto states.
#[inline]
fn folded_mul(a: u64, b: u64) -> u64 {
    let p = (a as u128).wrapping_mul(b as u128);
    (p as u64) ^ ((p >> 64) as u64)
}

/// The last 1–7 bytes as one word, without a copy: two overlapping
/// 4-byte loads from four up, three single bytes below. Every byte is
/// read at least once and the length (already in the seed) fixes how
/// they overlap, so for a given length the map is one-to-one.
#[inline]
fn tail(r: &[u8]) -> u64 {
    let n = r.len();
    if n >= 4 {
        let lo = u32::from_le_bytes([r[0], r[1], r[2], r[3]]) as u64;
        let hi = u32::from_le_bytes([r[n - 4], r[n - 3], r[n - 2], r[n - 1]]) as u64;
        lo | (hi << 32)
    } else {
        ((r[0] as u64) << 16) | ((r[n / 2] as u64) << 8) | r[n - 1] as u64
    }
}

/// SplitMix64's finaliser: every input bit reaches every output bit.
#[inline]
fn finalise(mut z: u64) -> u64 {
    z ^= z >> 30;
    z = z.wrapping_mul(0xbf58_476d_1ce4_e5b9);
    z ^= z >> 27;
    z = z.wrapping_mul(0x94d0_49bb_1331_11eb);
    z ^ (z >> 31)
}

/// Whether a rect encloses anything a renderer could paint.
#[inline]
// Only `DisplayList`'s methods drop empty commands, so this follows it
// behind `alloc` (T13.4).
#[cfg(feature = "alloc")]
fn has_area(r: Rect) -> bool {
    r[2] > r[0] && r[3] > r[1]
}

/// **One paint command.** Exhaustive on purpose, where six of the core's
/// other enums took `#[non_exhaustive]` in M92/T92.23 (R-g-trait-8).
///
/// A renderer matches every command, and so does a painter that wraps
/// another. `#[non_exhaustive]` would force a wildcard arm into each of
/// them, and a wildcard arm draws nothing for a command it has never
/// heard of: the build passes and a pixel is missing, which is the
/// `Deferring` defect (a wrapper that inherited four provided methods
/// and dropped every line and image under an overlay). Measured when
/// this was decided: the attribute broke four matches outside this crate
/// before the first dependent crate stopped compiling, in the software
/// rasteriser, the SVG writer and two tests, and each is a place where
/// "not handled" must be a build error. So a new command breaks every
/// renderer, and that is the feature. The shader variants are behind the
/// core's `shader` and `cfg(fulgurite_shader)` outside it (owner decision
/// D3, `docs/plan-gpu-extension.md`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Cmd {
    Rect { rect: Rect, color: Color },
    /// `text` indexes `DisplayList::text` (behind `alloc`).
    ///
    /// `line_height` is the run's line pitch in **sixteenths of `size`**
    /// (16 = 1.0×, 24 = 1.5×), and `0` means the face's own spacing —
    /// what every run painted before M80/T80.1 got, so a tree that sets
    /// nothing paints the same pixels. A ratio, not a length, so
    /// [`Scaled`] forwards it untouched and the renderer multiplies by
    /// the physical size. Where the lines then go is
    /// `FontStack::place_run_into`'s rustdoc (`fulgurite-shell`):
    /// CSS's and iced's half-leading, with a pitch below the face's
    /// spacing keeping its ink inside `rect`.
    ///
    /// **A renderer draws the run clipped to `rect`** (M91, R-close-2,
    /// owner decision D11), on both backends: a label given less height
    /// than its text shows the lines that fit and no more. The ink outside
    /// the rect was never damaged (`Recording` damages the rect), so it
    /// was left on screen when the text changed.
    ///
    /// `align` is where each line sits across `rect` (M63/T63.3,
    /// [`TextAlign`]): the renderer hands it to the placer
    /// ([`crate::text::TextPaint::place`]), which moves each line by the
    /// room its ink leaves. `Start` is every line at the left, what every
    /// run painted before the byte existed. One byte beside `line_height`:
    /// `Cmd` stayed 60 B (the payload 37 → 38 B, `tests/glass_cmd.rs`).
    ///
    /// **`look` is the alignment and, since M64/T64.12, the decoration**
    /// ([`TextLook`], one byte, so `Cmd` is the size it was): the renderer
    /// decodes it once per run, hands the placer the whole byte, and fills
    /// each [`crate::text::DECORATION`] placement the placer adds in
    /// `color`.
    Text { rect: Rect, text: (u32, u32), size: f32, weight: f32, line_height: u8, look: TextLook, color: Color },
    /// A filled rect with rounded corners. `radius` of 0 is a plain
    /// rect; a renderer that cannot round may treat it as one.
    RoundedRect { rect: Rect, color: Color, radius: f32 },
    /// An **inset** stroked rounded rect: a border, drawn inside `rect`.
    ///
    /// Inset rather than expanded, and that is the whole reason this is a
    /// command instead of a second `RoundedRect` underneath. An underlay
    /// paints *outside* the node's box, which is wrong for a border,
    /// because a bordered and an unbordered control in the same row would
    /// no longer line up. The focus ring was that underlay until M57/A6,
    /// and is now this command too, given a rect outside the node
    /// ([`crate::ops::focus_ring`]).
    ///
    /// **Four `Line`s were tried first, elsewhere, and failed visibly.**
    /// `focus_ring`'s first version drew them and the live gate caught it
    /// within a frame: a square outline over a rounded box covers the
    /// antialiased corner. Four lines also cost four ink rects against
    /// [`crate::retain::MAX_REGIONS`]'s four.
    StrokedRect { rect: Rect, color: Color, radius: f32, width: f32 },
    /// A soft shadow under the rounded rect `rect`: `color` at the edge
    /// falling to nothing `spread` px out. Decorative — a renderer that
    /// cannot draw one skips it. One command, not a stack: the first
    /// version emitted 18 translucent rounded rects per shadow and that
    /// was 97% of a frame (`docs/results-frame-cost.md`).
    ///
    /// `rect` is the shadow's own box, already dropped or moved
    /// ([`shadow_drop`]); **`offset` is how far it lies from what cast
    /// it**, so the caster is `rect` moved back by `offset` (M102/T102.9).
    /// A renderer skips a pixel only where it lies more than one unit
    /// inside *both* boxes, since only there is it under the caster and
    /// painted over next. Until T102.9 the skip asked the shadow's box
    /// alone, and the rows between a card's bottom edge and its dropped
    /// box were painted by nothing: a two-pixel page-coloured seam under
    /// every card, on both backends (`docs/plan-gpu-fidelity.md`, M51 §6).
    /// A zero offset is a shadow centred on its caster.
    Shadow { rect: Rect, color: Color, radius: f32, spread: f32, offset: Point },
    /// A straight line from `a` to `b`, `width` px thick — T15.3.
    ///
    /// **Always present, in every profile.** A line needs no buffer and
    /// no allocator, and it is most of what "vector drawing" is asked
    /// for in a user interface: rules, separators, borders, underlines,
    /// focus rings, a chart's axes. Arbitrary paths are the expensive
    /// tenth, and are [`Cmd::Path`] (M82/T82.5), whose elements live in
    /// the list.
    Line { a: Point, b: Point, width: f32, color: Color },
    /// A linear or radial gradient across `rect`, its corners rounded by
    /// `corner` px — T15.3, widened by M82/T82.2.
    ///
    /// Stops are **inline and bounded** ([`MAX_STOPS`]), so this costs no
    /// allocator either. Four is what a button, a card or a backdrop
    /// needs; a gradient with more stops than that is a texture, and
    /// belongs in an image.
    ///
    /// The shape travels as `kind` and `geom` rather than as a
    /// [`GradShape`], which [`GradShape::from_parts`] rebuilds: an enum
    /// holding three floats is 16 B with its tag and alignment, and this
    /// payload -- 16 + 21 + 1 + 12 + 4 = 54, padded to 56 -- is the one
    /// that sets `Cmd`'s 60 B (`tests/glass_cmd.rs`, K82a in
    /// `docs/plan-paint-vocabulary.md`). `geom` is `[angle, 0, 0]` for
    /// `Linear` and `[cx, cy, radius]` for `Radial`, all relative to
    /// `rect`, so only `corner` is a length.
    Gradient { rect: Rect, stops: Stops, kind: GradKind, geom: [f32; 3], corner: f32 },
    /// A host-owned image, drawn into `rect` — T15.2.
    ///
    /// **`id` names a surface the host holds; the core never carries
    /// pixels and never decodes.** That is what keeps images available
    /// in the `no_std` profile: an embedded host resolves an id to a
    /// slice in flash, a desktop host to a decoded buffer, and the
    /// vocabulary is the same. `tint` multiplies the source, so a
    /// monochrome icon can be recoloured without a second asset;
    /// `Color::WHITE` is untinted.
    ///
    /// **`frame` is which version of the surface this command draws**
    /// (M84/T84.2, `docs/results-images.md`). A sequence (a GIF) reads it
    /// as an index, a stream (video) as a counter, and a still paints 0;
    /// the source answers for it ([`ImageSource::image`]). It is in the
    /// command, not in the source, because damage is decided from the
    /// command stream: `Recording::image` and [`Cmd::hash_into`] both fold
    /// it, so a new frame of one id is a changed command and repaints its
    /// rect, where a source that changed pixels behind an unchanged
    /// command was never asked again. 4 B: the payload is 28 B and `Cmd`
    /// stays 60 B (`tests/glass_cmd.rs`).
    Image { rect: Rect, id: ImageId, tint: Color, frame: u32 },
    /// A backdrop filter: the pixels already beneath `rect`, blurred and
    /// tinted — M19/T19.0.
    ///
    /// **The only command that reads what is already there.** Everything
    /// else composes forward, which is why a partial redraw can replay a
    /// command list and get the same pixels; this one is a function of
    /// the frame beneath it, and `docs/plan-glass.md` §5 is the damage
    /// rule that follows.
    ///
    /// `blur` is a Gaussian standard deviation in logical px; 0 is a
    /// plain tint. `tint` multiplies over the blurred backdrop and its
    /// alpha is the strength — **alpha 0 is legitimate**, a pure frosted
    /// panel, which is why the collector does not drop it the way
    /// `rounded_rect` drops a transparent fill.
    ///
    /// `radius` is the panel's own, matching [`Cmd::RoundedRect`]'s
    /// meaning. It is not inherited from a clip: clips are axis-aligned
    /// rects here, so there is nothing to round a panel against.
    ///
    /// Everything else is [`Material`], a struct rather than five more
    /// positional `f32`s — `blur` and `rim` and `refraction` are all
    /// lengths and would transpose silently.
    Glass { rect: Rect, radius: f32, material: Material },
    PushClip { rect: Rect },
    PopClip,
    /// An arbitrary vector path, filled and/or stroked — M82/T82.5
    /// (`docs/plan-paint-vocabulary.md`, Decisions).
    ///
    /// **The elements live in the list, as `Text`'s bytes do**: `els` is
    /// `(offset, len)` into `DisplayList::paths` (behind `alloc`), already through the
    /// path's transform (and [`Scaled`]'s scale), so a renderer reads
    /// device coordinates and never sees an [`Affine`]. `rect` is the ink:
    /// the transformed control-point box grown by `width / 2`, which
    /// contains every flattened curve (a Bézier stays in its hull) and
    /// every round join and cap.
    ///
    /// `fill` is drawn non-zero, then `stroke` over it at `width` with
    /// round joins and caps; either may be transparent. Miter joins,
    /// dashes and even-odd are not built. 16 + 8 + 4 + 4 + 4 = 36 B, well
    /// under the 56 B payload that sets `Cmd`'s size.
    ///
    /// [`Cmd::hash_into`] folds `els.1` and **never the offset** — the
    /// M27/T27.3 rule `Text` follows — and `DisplayList::hash_from`
    /// folds the elements themselves.
    Path { rect: Rect, els: (u32, u32), fill: Color, stroke: Color, width: f32 },
    /// Opens a **custom-shader bracket** over `rect` — M83/T83.3
    /// (`docs/plan-gpu-extension.md`, Decisions), behind the core's
    /// `shader` feature.
    ///
    /// The commands up to the matching [`Cmd::ShaderEnd`] (depth-counted;
    /// brackets nest like clips) are the shader's **fallback**, recorded
    /// at paint time by ordinary [`Painter`] calls. A renderer that runs
    /// shader `id` draws it over `rect` and skips to the matching end; one
    /// that cannot — the software `Canvas`, the SVG writer, a GPU whose
    /// pipeline failed — treats this as [`Cmd::PushClip`] and the end as
    /// [`Cmd::PopClip`], so the fallback draws clipped to `rect`. One list
    /// serves both, so the journal hash, `ui.lastDamage` and retention do
    /// not depend on the backend.
    ///
    /// `uniforms` is `(offset, len)` into [`DisplayList::uniforms`], the
    /// `Text` shape. [`Cmd::hash_into`] folds the **length, never the
    /// offset** — the M27/T27.3 rule (61,056 px² of phantom damage when
    /// `Text` folded its offset; `docs/plan-iced-roadmap.md` S2) — and
    /// [`DisplayList::hash_from`] folds the bytes. `id` is an index into
    /// the program's shader table, fixed for a build (the [`ImageId`]
    /// pattern, not a per-frame store index). 16 + 2 + 8 = 26 B of
    /// payload, inside the 56 B that sets `Cmd`'s 60 B
    /// (`tests/glass_cmd.rs`).
    #[cfg(feature = "shader")]
    Shader { rect: Rect, id: ShaderId, uniforms: (u32, u32) },
    /// Closes the innermost open [`Cmd::Shader`] bracket — M83/T83.3. A
    /// renderer that drew the fallback treats it as [`Cmd::PopClip`].
    #[cfg(feature = "shader")]
    ShaderEnd,
}

/// A custom shader, by its index in the program's shader table —
/// M83/T83.3, behind the core's `shader` feature
/// (`docs/plan-gpu-extension.md`).
///
/// **Not a per-frame store index**: the table is fixed for a build, so an
/// id means the same shader in every frame of it, as an [`ImageId`] does.
/// A swap builds a new host whose first frame repaints everything, so a
/// shader edited under the same id cannot go stale. An id no backend knows
/// draws the bracket's fallback.
#[cfg(feature = "shader")]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct ShaderId(pub u16);

/// The most uniform bytes one [`Cmd::Shader`] carries — M83/T83.3. A
/// bracket's uniforms are one 256-byte-aligned slot of the GPU's
/// per-frame buffer (`docs/plan-gpu-extension.md`, "Pipeline state").
#[cfg(feature = "shader")]
pub const MAX_UNIFORMS: usize = 256;

/// The region a [`Cmd::Glass`] with this blur **reads**, given the rect
/// it writes — M19/T19.2.
///
/// **One expression, called by both the renderer and the damage
/// recorder.** If the capture were wider than the dependency, a partial
/// redraw would read pixels nothing damaged and the panel would be stale
/// in its outermost ring — and the oracle would pass, because both sides
/// would agree about a frame in which that ring never changed. Writing
/// it twice is how they would drift.
///
/// Three box passes of the size SVG's `feGaussianBlur` specifies reach
/// about `3σ`, and a bilinear tap adds one pixel on each side. The `+ 4`
/// is that tap plus the margin T19.3's downsample will need when it
/// lands, so the dependency does not have to widen again then.
pub fn glass_source(rect: Rect, m: &Material) -> Rect {
    let blur = if m.blur.is_finite() && m.blur > 0.0 { m.blur } else { 0.0 };
    let refract = if m.refraction.is_finite() && m.refraction > 0.0 { m.refraction } else { 0.0 };
    if blur == 0.0 && refract == 0.0 {
        // **Grown to whole pixels** (M94d, R-h-close-36). A surface
        // clears and draws each damage region snapped outward
        // (`snap_out` on the canvas and the GPU), so two regions disjoint
        // as floats can share a pixel row. A region ending at y = 22.3
        // and this panel starting at 22.75 did: dilation saw no contact,
        // the second region replayed the panel over pixels the first had
        // finished, and the adaptive tint's mean read them. Snapped, a
        // region sharing a pixel with the panel meets its source and is
        // grown to hold it whole. A blurred or refracting panel's source
        // reaches four pixels or more past its rect, so a region sharing
        // that source's edge pixel never reaches the panel (0 of 2,000
        // random sessions, `fulgurite-shell/tests/retain_property.rs`),
        // and its source is left as it was.
        return [
            crate::num::floor(rect[0]),
            crate::num::floor(rect[1]),
            crate::num::ceil(rect[2]),
            crate::num::ceil(rect[3]),
        ];
    }
    // **`refraction` belongs here too**, and leaving it out was a real
    // hole: a bevel samples the backdrop up to `refraction` px outside
    // the panel, so a source that counted only the blur would read
    // pixels nothing had damaged and the rim would go stale.
    //
    // **And dispersion pushes one channel further still** (M22/T22.2).
    // The symptom of leaving *that* out is not a stale ring but
    // something quieter: the sampler clamps, so the outermost fringe
    // flattens against the capture edge *identically in a full and a
    // partial render*, and every gate in the milestone stays green. The
    // existing `+ 4` would have hidden it up to a dispersion of about
    // 0.36, which is most of the useful range — spending documented
    // slack on a second purpose is the drift the doc-currency rule is
    // about.
    let spread = 1.0 + (m.dispersion as f32 / 255.0) * Material::MAX_DISPERSION;
    let reach = crate::num::ceil(3.0 * blur + refract * spread + 4.0);
    [rect[0] - reach, rect[1] - reach, rect[2] + reach, rect[3] + reach]
}

/// What a glass panel is made of — M21.
///
/// Six numbers, and the last four are what separate **frosted** from
/// **liquid**. Frosted is a blur: the backdrop goes soft and that is the
/// whole effect. Liquid is mostly *see-through* — the glassiness comes
/// from an edge that bends what is behind it and catches the light,
/// which is [`Material::refraction`] and [`Material::specular`] over a
/// bevel of width [`Material::rim`].
///
/// A struct and not five more arguments: `blur`, `rim` and `refraction`
/// are all lengths in logical px, and a transposed pair of them
/// compiles and looks plausible.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Material {
    /// Gaussian standard deviation for the backdrop blur, in logical
    /// px. 0 is a clear lens — which is what a liquid look wants.
    pub blur: f32,
    /// Multiplied over the backdrop; `tint.3` is its strength. Alpha 0
    /// is a real value.
    pub tint: Color,
    /// Width of the bevelled edge, in logical px. The band within `rim`
    /// of the boundary is where the surface curves, and therefore the
    /// only place refraction and specular do anything.
    ///
    /// **Independent of `refraction`, deliberately.** The first design
    /// derived the rim from the displacement, which made a panel with
    /// `refraction = 0` have no specular either — and a see-through
    /// panel with a lit edge is exactly the case worth having.
    pub rim: f32,
    /// How far, in logical px, the bevel displaces what is seen through
    /// it. 0 is flat glass.
    pub refraction: f32,
    /// Strength of the specular highlight, 0..=1.
    ///
    /// Also the **Fresnel** strength, derived rather than given its own
    /// field: reflectance rising at grazing incidence and a highlight on
    /// the rim are the same property of the same edge, and a panel with
    /// no specular should have neither. Costs zero bytes — M22/T22.0.
    pub specular: f32,
    /// Direction the light comes from, radians clockwise from +x in the
    /// **y-down** screen space both backends work in.
    ///
    /// The *azimuth* only. The elevation is a constant in the renderer,
    /// which is why animating this rotates a highlight around a panel
    /// and cannot sweep it across the rim — the motion a tilting device
    /// actually produces. `docs/plan-liquid.md` §13.
    pub light: f32,
    /// Inner-shadow strength, `0` off to `255` full — M22/T22.0.
    ///
    /// The rim facing away from the light, darkened. Lit on one side and
    /// shaded on the other is what reads as *thickness* rather than as a
    /// bright outline.
    ///
    /// **A `u8`, like every strength here, and that was measured.** As
    /// `f32` the four this milestone adds take `Cmd` from 60 bytes to
    /// 64; as `u8` they fit with room to spare
    /// (`docs/results-glass.md` §0). The same trade `Style::focus_ring`
    /// already made.
    pub shadow: u8,
    /// Where a second blob sits, in 1/[`Material::MORPH_UNIT`] px from
    /// the panel's own position — M22/T22.5. `0, 0` means there is no
    /// second blob and the panel is an ordinary rounded rect.
    ///
    /// The two blobs merge through a **smooth minimum** of their signed
    /// distance fields, which is what "liquid" means: a neck forms
    /// between them and pinches off as they separate.
    ///
    /// **Fixed-point, and two values rather than three.** Measured
    /// 2026-09-12: the offset as two `i16` takes `Material` to 36 B and
    /// `Cmd::Glass`'s payload to 56 — exactly the headroom, `Cmd` stays
    /// 60. Adding a uniform scale as a third `i16` takes `Material` to
    /// 40 and `Cmd` to **64**, +7% on every command in every list.
    /// `docs/results-glass.md` §0g. So the second blob is the same size
    /// as the first.
    ///
    /// **It is a length**, which matters at the `Scaled` seam: every
    /// other strength this milestone added is unitless and rides
    /// `..material` correctly, and this one does not.
    pub morph_x: i16,
    /// The second blob's vertical offset — see [`Material::morph_x`].
    pub morph_y: i16,
    /// How strongly the tint follows the backdrop, `0` off to `255`
    /// full — M22/T22.3.
    ///
    /// A fixed tint is legible over the backdrop it was chosen for and
    /// nothing else. At `255` the material runs the whole way from
    /// [`Material::tint`] over dark content to
    /// [`Material::tint_over_light`] over bright content, so what sits
    /// *on* the glass stays readable as content scrolls under it.
    ///
    /// **It is a pure function of the captured backdrop.** There is no
    /// stored value and no damping: the renderer has no path back to
    /// application state, and `render_within` runs once per damaged
    /// region, so anything accumulated here would advance a variable
    /// number of times per frame. The crossing is smoothed in
    /// *luminance* instead — see `docs/plan-liquid.md` §5.
    pub adapt: u8,
    /// The tint used over a bright backdrop, when [`Material::adapt`]
    /// is non-zero — M22/T22.3. Ignored when `adapt` is `0`.
    pub tint_over_light: Color,
    /// Chromatic dispersion, `0` off to `255` full — M22/T22.2.
    ///
    /// Glass splits light by wavelength, and the colour fringe at a
    /// thick edge is most of what separates a lens from a blur with a
    /// highlight. **Blue deviates more than red** — normal dispersion —
    /// and the ordering is the thing an eye reads as "lens" rather than
    /// as colour noise.
    ///
    /// Scaled so 255 displaces the outer channels by a quarter of the
    /// refraction either way, which is well past subtle.
    pub dispersion: u8,
    /// Chroma multiplier, **`128` is neutral** — M22/T22.0.
    ///
    /// A blur that desaturates looks like fog; colours read *through*
    /// real glass because the material does not eat them. Encoded
    /// against 128 rather than 255 so the useful range (roughly 1.0 to
    /// 1.4) has resolution and 1.0 is exactly representable.
    pub saturation: u8,
}

impl Default for Material {
    fn default() -> Self {
        Material::FROSTED
    }
}

impl Material {
    /// A frosted panel: blur, a light tint, no bevel. What M19 shipped.
    pub const FROSTED: Material = Material {
        blur: 12.0,
        tint: Color(255, 255, 255, 40),
        rim: 0.0,
        refraction: 0.0,
        specular: 0.0,
        light: -0.9,
        shadow: 0,
        saturation: Material::NEUTRAL_SATURATION,
        dispersion: 0,
        adapt: 0,
        tint_over_light: Color(0, 0, 0, 0),
        morph_x: 0,
        morph_y: 0,
    };

    /// Fixed-point steps per pixel in [`Material::morph_x`] — 1/16 px,
    /// which puts the offset's range at ±2048 px and its resolution
    /// below what the sub-pixel read of T22.1 can resolve.
    pub const MORPH_UNIT: f32 = 16.0;

    /// How far `dispersion` at 255 pushes the outer channels, as a
    /// fraction of the refraction.
    pub const MAX_DISPERSION: f32 = 0.25;

    /// The `saturation` value that changes nothing.
    ///
    /// Named because a *test* needs it: nothing else asserts that a new
    /// field is inert at its default, and a non-neutral one silently
    /// re-baselines every existing glass test
    /// (`docs/plan-liquid.md` §11).
    pub const NEUTRAL_SATURATION: u8 = 128;

    /// A see-through panel whose edge bends and catches the light.
    ///
    /// Barely any blur — the glassiness is the bevel, not the softness,
    /// which is the whole difference between this and [`FROSTED`].
    ///
    /// [`FROSTED`]: Material::FROSTED
    pub const LIQUID: Material = Material {
        blur: 3.0,
        tint: Color(255, 255, 255, 18),
        rim: 13.0,
        refraction: 11.0,
        specular: 0.9,
        light: -0.9,
        shadow: 85,
        saturation: 148,
        dispersion: 90,
        adapt: 190,
        morph_x: 0,
        morph_y: 0,
        // Dark and barely there: over bright content the panel needs to
        // *subtract* light, and the same 18/255 the light tint uses
        // would be invisible against it.
        tint_over_light: Color(10, 10, 14, 26),
    };
}

/// The alpha a renderer that cannot blur paints a glass panel at.
///
/// Not the tint's own, which is typically around 40 of 255: flat, that
/// is invisible, and a fallback nobody can see is one nobody can test.
/// This is a deliberate lie in the direction of being noticed.
pub const GLASS_FALLBACK_ALPHA: u8 = 140;

/// Where the adaptive tint sits between [`Material::tint`] and
/// [`Material::tint_over_light`], given the backdrop's mean luminance
/// in `0..=1` — M22/T22.3.
///
/// **Smooth, not thresholded.** A step would make the tint flip between
/// two values as content scrolls, and a single pixel of scroll can cross
/// a step; a smooth-step curve spreads the crossing over the whole range,
/// so the movement between two frames is bounded by the change in mean
/// luminance between them. That bound is what T22.3's pre-registered
/// exit is stated against — `docs/results-glass.md` §0e.
///
/// It is strictly increasing on `(0, 1)`, which the sweep test relies
/// on; the derivative vanishes at both ends, so a sweep that runs to
/// pure black or pure white measures a plateau rather than the curve.
///
/// It lives here rather than in the shell because the GPU backend
/// (T22.6) must compute the same number, and a second copy of a curve
/// is a parity failure waiting for someone to edit one of them.
/// The second blob's offset in pixels — M22/T22.5.
pub fn morph_offset(m: &Material) -> (f32, f32) {
    (m.morph_x as f32 / Material::MORPH_UNIT, m.morph_y as f32 / Material::MORPH_UNIT)
}

/// Whether this material has a second blob at all.
///
/// **A branch on the command, not on the pixel.** M19 records that glass
/// keeps `fill_rounded_within`'s hard-span coverage precisely so a panel
/// is pixel-identical to a rounded rect of the same geometry, and that a
/// pure SDF ramp disagrees by up to 254/255 on a fractional edge
/// (`docs/plan-glass.md` §4.1). The SDF coverage path is taken only when
/// this is true, so a lone panel is byte-identical to before M22/T22.5.
pub fn morphing(m: &Material) -> bool {
    m.morph_x != 0 || m.morph_y != 0
}

/// The rect a panel inks: **the union of both blobs** — M22/T22.5.
///
/// The command's rect is the ink, the clip test *and* the source. A
/// second blob outside it would be a stale panel (damage never covers
/// it), a visible hole (a damage region covering only the second blob
/// fails the clip test, over a region already cleared) and a short
/// dependency. So the widget emits the union and the renderer derives
/// the blobs back out of it — one expression, used by both, for the same
/// reason [`glass_source`] is.
pub fn glass_union(shape: Rect, m: &Material) -> Rect {
    let (dx, dy) = morph_offset(m);
    [
        shape[0] + dx.min(0.0),
        shape[1] + dy.min(0.0),
        shape[2] + dx.max(0.0),
        shape[3] + dy.max(0.0),
    ]
}

/// The primary blob, recovered from the union [`glass_union`] produced.
///
/// Exactly the input when there is no second blob: the offsets are zero,
/// `min` and `max` of zero are zero, and nothing is added or subtracted.
pub fn glass_primary(union: Rect, m: &Material) -> Rect {
    let (dx, dy) = morph_offset(m);
    [
        union[0] - dx.min(0.0),
        union[1] - dy.min(0.0),
        union[2] - dx.max(0.0),
        union[3] - dy.max(0.0),
    ]
}

pub fn adapt_mix(luma: f32, adapt: u8) -> f32 {
    let l = luma.clamp(0.0, 1.0);
    l * l * (3.0 - 2.0 * l) * (adapt as f32 / 255.0)
}

/// How many colour stops a [`Cmd::Gradient`] carries.
///
/// Four, because that is what a button, a card or a page backdrop
/// needs, and because the array is inline: raising it costs every
/// gradient command whether or not it uses the room -- 5 B a stop since
/// M82/T82.1 (a 1/255 offset and a colour), so [`Stops`] is 21 B.
pub const MAX_STOPS: usize = 4;

/// The stops of a gradient, inline.
///
/// `at[k]` is stop `k`'s offset along the gradient's axis **in 1/255
/// steps**: 0 is the start, 255 the end, and 51 is 0.2 exactly. Stops
/// past `len` are ignored, so a two-stop gradient costs the same as a
/// four-stop one in bytes and less in work.
///
/// **Why a byte and not an `f32`** (M82/T82.1,
/// `docs/plan-paint-vocabulary.md` Decisions): `Gradient` is the payload
/// that sets `Cmd`'s 60 B, and M82/T82.2 widens it with a kind, a
/// geometry and a corner. Byte offsets take `Stops` from 36 B to 21 B
/// (align 1), which is what pays for that. An offset that is a multiple
/// of 1/255 samples exactly as the `f32` it replaces; any other moves by
/// at most half a step, a channel delta of at most 1
/// (`docs/results-paint-vocabulary.md` T82.1). Every consumer reads an
/// offset as `at[k] as f32 / 255.0`, never the raw byte.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stops {
    pub at: [u8; MAX_STOPS],
    pub color: [Color; MAX_STOPS],
    pub len: u8,
}

impl Stops {
    /// The common case: one colour to another. `const` since M82/T82.3,
    /// so a fill table entry can be written with it.
    pub const fn two(from: Color, to: Color) -> Stops {
        Stops {
            at: [0, 255, 0, 0],
            color: [from, to, from, from],
            len: 2,
        }
    }

    /// Stop `k`'s offset as a fraction of the axis, 0..=1.
    pub fn offset(&self, k: usize) -> f32 {
        self.at[k] as f32 / 255.0
    }

    /// The colour at `t` in 0..=1, linearly interpolated between the
    /// stops that bracket it.
    pub fn sample(&self, t: f32) -> Color {
        let n = (self.len as usize).min(MAX_STOPS);
        if n == 0 {
            return Color(0, 0, 0, 0);
        }
        let t = crate::num::clamp(t, 0.0, 1.0);
        if t <= self.offset(0) {
            return self.color[0];
        }
        for k in 1..n {
            let (lo, hi) = (self.offset(k - 1), self.offset(k));
            if t <= hi {
                let span = hi - lo;
                let f = if span > 0.0 { (t - lo) / span } else { 0.0 };
                let (a, b) = (self.color[k - 1], self.color[k]);
                let l = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * f) as u8;
                return Color(l(a.0, b.0), l(a.1, b.1), l(a.2, b.2), l(a.3, b.3));
            }
        }
        self.color[n - 1]
    }
}

/// Which gradient a [`Cmd::Gradient`] draws — M82/T82.2.
///
/// One byte, so the widened command still fits the 56 B payload that
/// sets `Cmd`'s size (`docs/plan-paint-vocabulary.md`, Decisions). The
/// discriminants are the wire encoding's (`wire.rs`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum GradKind {
    Linear = 0,
    Radial = 1,
}

/// A gradient's shape, **relative to the rect it fills** — M82/T82.2.
///
/// Resolution-free on purpose, for two reasons
/// (`docs/plan-paint-vocabulary.md` Decisions): a `const` table entry
/// cannot know the size of the node it will fill, and [`Scaled`] then
/// forwards the shape unchanged -- only a gradient's `corner` is a
/// length.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum GradShape {
    /// Along the axis at `angle` radians (0 runs left to right), spanning
    /// the whole rect whatever the angle.
    Linear { angle: f32 },
    /// Circular, from `center` -- a fraction of the rect, `[0.5, 0.5]` its
    /// middle -- out to `radius`, a fraction of the distance from the
    /// centre to the rect's **farthest corner**, so 1.0 is CSS's
    /// `farthest-corner`. Ellipses are not built.
    Radial { center: [f32; 2], radius: f32 },
}

impl GradShape {
    /// The command's `kind` byte.
    pub const fn kind(self) -> GradKind {
        match self {
            GradShape::Linear { .. } => GradKind::Linear,
            GradShape::Radial { .. } => GradKind::Radial,
        }
    }

    /// The command's `geom`: `[angle, 0, 0]` or `[cx, cy, radius]`.
    pub const fn geom(self) -> [f32; 3] {
        match self {
            GradShape::Linear { angle } => [angle, 0.0, 0.0],
            GradShape::Radial { center, radius } => [center[0], center[1], radius],
        }
    }

    /// The shape a command's `kind` and `geom` describe: the inverse of
    /// [`kind`](Self::kind) and [`geom`](Self::geom).
    pub const fn from_parts(kind: GradKind, geom: [f32; 3]) -> GradShape {
        match kind {
            GradKind::Linear => GradShape::Linear { angle: geom[0] },
            GradKind::Radial => GradShape::Radial { center: [geom[0], geom[1]], radius: geom[2] },
        }
    }
}

/// Where a pixel sits along a gradient over a concrete rect: the one
/// formula every renderer and the contrast check use — M82/T82.2.
///
/// Resolved once per command, so a per-pixel [`t`](Self::t) is a dot
/// product (linear) or a length (radial) and no trigonometry. The GPU
/// backend uploads exactly these fields ([`GradAxis::uv`]), so the two
/// backends cannot compute the parameter differently.
///
/// Behind `std`: the axis needs `cos`, `sin` and an exact square root,
/// which `core` lacks and [`crate::num`] does not supply, and nothing
/// below the `std` tier interpolates a gradient -- a firmware painter
/// takes [`Painter::gradient`]'s flat default.
#[cfg(feature = "std")]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GradAxis {
    radial: bool,
    /// The point `t` is measured from: the rect's centre for a linear
    /// gradient, the resolved `center` for a radial one.
    c: [f32; 2],
    /// The unit axis (linear); unused for radial.
    u: [f32; 2],
    /// The length over which `t` runs 0..1: the rect's extent along the
    /// axis (linear), or the radius in px (radial). Never 0.
    span: f32,
}

#[cfg(feature = "std")]
impl GradAxis {
    pub fn new(rect: Rect, kind: GradKind, geom: [f32; 3]) -> GradAxis {
        let (w, h) = (rect[2] - rect[0], rect[3] - rect[1]);
        match kind {
            GradKind::Linear => {
                let (ux, uy) = (geom[0].cos(), geom[0].sin());
                // Half-extent of the box along the gradient's axis, so t
                // spans 0..1 across the whole rect whatever the angle.
                let half = (w * ux).abs() / 2.0 + (h * uy).abs() / 2.0;
                let span = if half > 0.0 { half * 2.0 } else { 1.0 };
                GradAxis { radial: false, c: [(rect[0] + rect[2]) / 2.0, (rect[1] + rect[3]) / 2.0], u: [ux, uy], span }
            }
            GradKind::Radial => {
                let (cx, cy) = (rect[0] + geom[0] * w, rect[1] + geom[1] * h);
                // The farthest corner, so `radius` 1.0 reaches it.
                let dx = (cx - rect[0]).abs().max((rect[2] - cx).abs());
                let dy = (cy - rect[1]).abs().max((rect[3] - cy).abs());
                let r = geom[2] * (dx * dx + dy * dy).sqrt();
                GradAxis { radial: true, c: [cx, cy], u: [0.0, 0.0], span: if r > 0.0 { r } else { 1.0 } }
            }
        }
    }

    /// The gradient parameter at `(x, y)`, unclamped ([`Stops::sample`]
    /// clamps): 0 at the start (the centre, for radial), 1 at the end.
    #[inline]
    pub fn t(&self, x: f32, y: f32) -> f32 {
        let (px, py) = (x - self.c[0], y - self.c[1]);
        if self.radial {
            (px * px + py * py).sqrt() / self.span
        } else {
            (px * self.u[0] + py * self.u[1]) / self.span + 0.5
        }
    }

    /// The four floats a GPU needs to compute [`t`](Self::t) itself:
    /// `(ux, uy, span, 0)` for linear (measured from the rect's centre),
    /// `(cx, cy, radius, 1)` for radial.
    pub fn uv(&self) -> [f32; 4] {
        if self.radial {
            [self.c[0], self.c[1], self.span, 1.0]
        } else {
            [self.u[0], self.u[1], self.span, 0.0]
        }
    }
}

/// One element of a path — M82/T82.5 ([`Painter::path`], [`Cmd::Path`]).
///
/// SVG's and every 2D API's vocabulary: a subpath starts at a `Move`,
/// continues through straight `Line`s and quadratic or cubic Béziers
/// (control points first, the end point last), and a `Close` returns it
/// to its start. A fill closes every subpath whether it says `Close` or
/// not; a stroke draws the closing segment only when it does.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum PathEl {
    Move(Point),
    Line(Point),
    Quad(Point, Point),
    Cubic(Point, Point, Point),
    Close,
}

impl PathEl {
    /// This element with every point through `xf`.
    pub fn map(self, xf: &Affine) -> PathEl {
        let m = |p: Point| affine_apply(xf, p);
        match self {
            PathEl::Move(p) => PathEl::Move(m(p)),
            PathEl::Line(p) => PathEl::Line(m(p)),
            PathEl::Quad(a, p) => PathEl::Quad(m(a), m(p)),
            PathEl::Cubic(a, b, p) => PathEl::Cubic(m(a), m(b), m(p)),
            PathEl::Close => PathEl::Close,
        }
    }

    /// The element's points, control points included, in order: zero for
    /// `Close`, up to three for `Cubic`. The count is the first value.
    pub fn points(&self) -> (usize, [Point; 3]) {
        let z = Point::default();
        match *self {
            PathEl::Move(p) | PathEl::Line(p) => (1, [p, z, z]),
            PathEl::Quad(a, p) => (2, [a, p, z]),
            PathEl::Cubic(a, b, p) => (3, [a, b, p]),
            PathEl::Close => (0, [z; 3]),
        }
    }

    /// The element's tag: its wire byte and the first thing its hash
    /// folds (`wire.rs`).
    pub const fn tag(&self) -> u8 {
        match self {
            PathEl::Move(_) => 0,
            PathEl::Line(_) => 1,
            PathEl::Quad(..) => 2,
            PathEl::Cubic(..) => 3,
            PathEl::Close => 4,
        }
    }
}

/// A 2D affine transform, `[a, b, c, d, e, f]` as in SVG's
/// `matrix(a b c d e f)`: a point goes to `(a·x + c·y + e, b·x + d·y + f)`
/// ([`affine_apply`]) — M82/T82.5.
///
/// **A per-path argument, not a transform stack**
/// (`docs/plan-paint-vocabulary.md`, Decisions): only [`Cmd::Path`] can
/// be transformed, so no other command needs a rule for a rotated
/// context, and neither `Deferring`'s phase 2 nor [`Scaled`] has a scope
/// to balance. Hit testing stays axis-aligned on the node's box.
pub type Affine = [f32; 6];

/// The transform that moves nothing.
pub const AFFINE_IDENTITY: Affine = [1.0, 0.0, 0.0, 1.0, 0.0, 0.0];

/// `p` through `xf` (see [`Affine`]).
#[inline]
pub fn affine_apply(xf: &Affine, p: Point) -> Point {
    Point { x: xf[0] * p.x + xf[2] * p.y + xf[4], y: xf[1] * p.x + xf[3] * p.y + xf[5] }
}

/// How a [`Painter::path`] is painted — M82/T82.5.
///
/// `fill` is non-zero winding; `stroke` is drawn over it, `width` px wide
/// with round joins and caps. A transparent colour skips that half, and
/// a path with both transparent (or a stroke of no width and no fill)
/// records nothing.
///
/// **`width` is in the painter's units and is not transformed by the
/// path's [`Affine`]**: a path built in a unit frame and scaled up by its
/// transform keeps the stroke it asked for. [`Scaled`] does scale it,
/// because that is logical px becoming physical.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PathPaint {
    pub fill: Color,
    pub stroke: Color,
    pub width: f32,
}

/// The box of every point of `els` through `xf`, control points
/// included, **not** grown by any stroke: `None` when there is no point,
/// or one is not finite. `DisplayList::path` (behind `alloc`) and `Recording::path` both
/// call it, so the list's ink and retention's cannot disagree about where
/// a path is.
pub fn path_bounds(els: &[PathEl], xf: &Affine) -> Option<Rect> {
    let mut r = [f32::INFINITY, f32::INFINITY, f32::NEG_INFINITY, f32::NEG_INFINITY];
    let mut any = false;
    for e in els {
        let (n, ps) = e.points();
        for p in &ps[..n] {
            let q = affine_apply(xf, *p);
            if !(q.x.is_finite() && q.y.is_finite()) {
                return None;
            }
            r = [r[0].min(q.x), r[1].min(q.y), r[2].max(q.x), r[3].max(q.y)];
            any = true;
        }
    }
    any.then_some(r)
}

/// A content hash of a path's elements — M82/T82.5: each element's tag
/// and every coordinate's bits, seeded with the count. What
/// `DisplayList::hash_from` (behind `alloc`) folds for a [`Cmd::Path`] (whose own
/// [`Cmd::hash_into`] sees only the count) and what `Recording::path`
/// folds, so retention and the journal agree about when two paths are the
/// same.
pub fn hash_path(els: &[PathEl]) -> u64 {
    let mut h = fold(0, els.len() as u64);
    for e in els {
        h = fold(h, e.tag() as u64);
        let (n, ps) = e.points();
        for p in &ps[..n] {
            h = fold(h, ((p.x.to_bits() as u64) << 32) | p.y.to_bits() as u64);
        }
    }
    h
}

/// A host-owned image.
///
/// Opaque on purpose: the core never looks inside one, so a host may
/// number its surfaces however it likes — an index into a `const` array
/// on an embedded target, a slot in a cache on a desktop.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "observe", derive(serde::Serialize, serde::Deserialize))]
pub struct ImageId(pub u32);

/// Where a [`Painter`] resolves an [`ImageId`] to pixels.
///
/// Implemented by the host, not the core. `no_std`-clean: the pixels are
/// a borrowed slice, so an embedded host hands back a `&'static [u8]`
/// in flash and nothing is allocated or copied.
pub trait ImageSource {
    /// RGBA8 pixels and dimensions for `id` at `frame`, or `None` if the
    /// host has no such surface — which a renderer must treat as "draw
    /// nothing", not as an error. A missing asset should not take a frame
    /// down.
    ///
    /// `frame` is [`Cmd::Image`]'s (M84/T84.2): which version of `id` the
    /// command draws. A sequence answers its frame `frame % len`, a stream
    /// its latest pixels whatever the counter says, and a still ignores
    /// it. **The answer for one `(id, frame)` must not change** while a
    /// renderer may hold it: the GPU atlas caches by that pair and asks
    /// again only when the command's frame moves, so pixels that change
    /// under an unchanged frame stay stale there, as they would in
    /// retention.
    fn image(&self, id: ImageId, frame: u32) -> Option<(u32, u32, &[u8])>;
}

impl Cmd {
    /// **Whether every float this command carries is finite** —
    /// M98/T98.33 (R-m-shell-3, R-m-gpu-4, Q11). An exhaustive match that
    /// names every field: a new command or a new float field does not
    /// compile until it is decided here. A path's points and a shader's
    /// uniforms are the list's pools, not the command's, and are not read.
    pub fn is_finite(&self) -> bool {
        #[inline]
        fn all(v: &[f32]) -> bool {
            v.iter().all(|x| x.is_finite())
        }
        match self {
            Cmd::Rect { rect, color: _ } => all(rect),
            Cmd::Text { rect, text: _, size, weight, line_height: _, look: _, color: _ } => all(rect) && all(&[*size, *weight]),
            Cmd::RoundedRect { rect, color: _, radius } => all(rect) && radius.is_finite(),
            Cmd::StrokedRect { rect, color: _, radius, width } => all(rect) && all(&[*radius, *width]),
            Cmd::Shadow { rect, color: _, radius, spread, offset } => {
                all(rect) && all(&[*radius, *spread, offset.x, offset.y])
            }
            Cmd::Line { a, b, width, color: _ } => all(&[a.x, a.y, b.x, b.y, *width]),
            Cmd::Gradient { rect, stops: _, kind: _, geom, corner } => all(rect) && all(geom) && corner.is_finite(),
            Cmd::Image { rect, id: _, tint: _, frame: _ } => all(rect),
            Cmd::Glass { rect, radius, material } => {
                let Material {
                    blur,
                    tint: _,
                    rim,
                    refraction,
                    specular,
                    light,
                    shadow: _,
                    morph_x: _,
                    morph_y: _,
                    adapt: _,
                    tint_over_light: _,
                    dispersion: _,
                    saturation: _,
                } = material;
                all(rect) && all(&[*radius, *blur, *rim, *refraction, *specular, *light])
            }
            Cmd::PushClip { rect } => all(rect),
            Cmd::PopClip => true,
            Cmd::Path { rect, els: _, fill: _, stroke: _, width } => all(rect) && width.is_finite(),
            #[cfg(feature = "shader")]
            Cmd::Shader { rect, id: _, uniforms: _ } => all(rect),
            #[cfg(feature = "shader")]
            Cmd::ShaderEnd => true,
        }
    }

    /// **Whether a raster draws nothing for this command under Q11**: a
    /// drawing command holding a non-finite value. A bracket (a clip, a
    /// shader's) is never refused: it is opened through
    /// [`crate::raster::finite_clip`], empty, so the list stays balanced.
    #[inline]
    pub fn refused(&self) -> bool {
        match self {
            Cmd::PushClip { .. } | Cmd::PopClip => false,
            #[cfg(feature = "shader")]
            Cmd::Shader { .. } | Cmd::ShaderEnd => false,
            _ => !self.is_finite(),
        }
    }

    /// Content hash. Floats are hashed by bit pattern, which is what
    /// makes a command list comparable frame to frame — the change
    /// journal's "did this node's content change" signal.
    pub fn hash_into(&self, h: &mut u64) {
        #[inline]
        fn f(h: &mut u64, v: u64) {
            *h = fold(*h, v);
        }
        match self {
            Cmd::Rect { rect, color } => {
                f(h, 1);
                for v in rect {
                    f(h, v.to_bits() as u64);
                }
                f(h, u32::from_be_bytes([color.0, color.1, color.2, color.3]) as u64);
            }
            Cmd::StrokedRect { rect, color, radius, width } => {
                f(h, 11);
                for v in rect {
                    f(h, v.to_bits() as u64);
                }
                f(h, radius.to_bits() as u64);
                f(h, width.to_bits() as u64);
                f(h, u32::from_be_bytes([color.0, color.1, color.2, color.3]) as u64);
            }
            Cmd::RoundedRect { rect, color, radius } => {
                f(h, 5);
                for v in rect {
                    f(h, v.to_bits() as u64);
                }
                f(h, u32::from_be_bytes([color.0, color.1, color.2, color.3]) as u64);
                f(h, radius.to_bits() as u64);
            }
            Cmd::Shadow { rect, color, radius, spread, offset } => {
                f(h, 6);
                for v in rect {
                    f(h, v.to_bits() as u64);
                }
                f(h, u32::from_be_bytes([color.0, color.1, color.2, color.3]) as u64);
                f(h, radius.to_bits() as u64);
                f(h, spread.to_bits() as u64);
                // Where the caster is decides which pixels the shadow
                // fills (T102.9), so a moved caster is a changed command.
                f(h, offset.x.to_bits() as u64);
                f(h, offset.y.to_bits() as u64);
            }
            Cmd::Text { rect, text, size, weight, line_height, look, color } => {
                f(h, 2);
                for v in rect {
                    f(h, v.to_bits() as u64);
                }
                // **The length, not the range** — M27/T27.3.
                //
                // This folded `(start, end)`, which is an offset into the
                // *shared* text buffer. `journal::measure_into` paints
                // every node into one list, so a node whose text changed
                // length shifted the offset of every node painted after
                // it, and every one of those was reported as a content
                // change it had not made. In the showcase, the readout
                // going from "checked: false" to "checked: true" — one
                // byte shorter — reported the 954 px note at the bottom
                // of the window as repainted, and **61 056 px² of
                // phantom damage** for a click on a 24x24 checkbox.
                //
                // The length still distinguishes runs of different size.
                // The *bytes* are folded by
                // [`DisplayList::hash_from`], which is the only caller
                // that has the buffer to read them from, and is what
                // every production path uses.
                //
                // **`text` is `(offset, len)`, not `(start, end)`** — see
                // [`DisplayList::str_of`], which slices
                // `text[o..o + len]`. The first attempt at this fix wrote
                // `text.1 - text.0`, which is offset-dependent again and
                // fixed nothing; the test above went straight back to
                // red, which is the only reason it was caught.
                f(h, text.1 as u64);
                f(h, size.to_bits() as u64);
                f(h, weight.to_bits() as u64);
                // The pitch moves every line after the first, inside a box
                // that need not change size (M80/T80.1), and so does the
                // alignment (M63/T63.3): one word for both, in which `Start`
                // is 0, so a run that sets none folds what it folded before
                // the byte existed and no pinned list moved (`markdown_m69.rs`).
                // The whole look (M64/T64.12): a decoration is in the same
                // byte, so adding or removing one changes the hash.
                f(h, *line_height as u64 | (look.bits() as u64) << 8);
                f(h, u32::from_be_bytes([color.0, color.1, color.2, color.3]) as u64);
            }
            Cmd::Line { a, b, width, color } => {
                f(h, 8);
                for v in [a.x, a.y, b.x, b.y, *width] {
                    f(h, v.to_bits() as u64);
                }
                f(h, u32::from_be_bytes([color.0, color.1, color.2, color.3]) as u64);
            }
            Cmd::Gradient { rect, stops, kind, geom, corner } => {
                f(h, 9);
                for v in rect {
                    f(h, v.to_bits() as u64);
                }
                // M82/T82.2: the shape and the corner, so a radial whose
                // centre moves inside the same rect is a change.
                f(h, *kind as u64);
                for v in geom {
                    f(h, v.to_bits() as u64);
                }
                f(h, corner.to_bits() as u64);
                f(h, stops.len as u64);
                for k in 0..(stops.len as usize).min(MAX_STOPS) {
                    f(h, stops.at[k] as u64);
                    let c = stops.color[k];
                    f(h, u32::from_be_bytes([c.0, c.1, c.2, c.3]) as u64);
                }
            }
            Cmd::Image { rect, id, tint, frame } => {
                // **7, not 6.** `Shadow` also hashed as 6 until
                // 2026-09-10, so a shadow and an image with the same
                // rect and colour folded to the same value and retention
                // could not tell one becoming the other apart. Nothing
                // pinned a literal hash, so the fix cost nothing;
                // `Recording`'s parallel numbering had it right all
                // along, which is how the two disagreed unnoticed.
                f(h, 7);
                for v in rect {
                    f(h, v.to_bits() as u64);
                }
                f(h, id.0 as u64);
                f(h, u32::from_be_bytes([tint.0, tint.1, tint.2, tint.3]) as u64);
                // M84/T84.2: the version, so the journal's signature moves
                // with a new frame of one id, as `Recording::image`'s does.
                f(h, *frame as u64);
            }
            Cmd::Glass { rect, radius, material: m } => {
                f(h, 10);
                for v in rect {
                    f(h, v.to_bits() as u64);
                }
                f(h, radius.to_bits() as u64);
                // Every field, and `blur` and `refraction` especially:
                // both size the region this command *reads*, so a hash
                // that skipped one would let a widened source through
                // with no damage and leave the outer ring stale.
                for v in [m.blur, m.rim, m.refraction, m.specular, m.light] {
                    f(h, v.to_bits() as u64);
                }
                f(h, u32::from_be_bytes([m.tint.0, m.tint.1, m.tint.2, m.tint.3]) as u64);
                f(h, ((m.shadow as u64) << 24)
                    | ((m.saturation as u64) << 16)
                    | ((m.dispersion as u64) << 8)
                    | m.adapt as u64);
                let t2 = m.tint_over_light;
                f(h, u32::from_be_bytes([t2.0, t2.1, t2.2, t2.3]) as u64);
                f(h, ((m.morph_x as u16 as u64) << 16) | m.morph_y as u16 as u64);
            }
            Cmd::PushClip { rect } => {
                f(h, 3);
                for v in rect {
                    f(h, v.to_bits() as u64);
                }
            }
            Cmd::PopClip => f(h, 4),
            Cmd::Path { rect, els, fill, stroke, width } => {
                f(h, 12);
                for v in rect {
                    f(h, v.to_bits() as u64);
                }
                // **The count, never the offset** (M82/T82.5), for
                // `Text`'s reason above: `els.0` indexes the list's shared
                // element store, so a path painted earlier that gained an
                // element would shift every later path's offset and report
                // it changed. The elements are folded by
                // [`DisplayList::hash_from`].
                f(h, els.1 as u64);
                f(h, u32::from_be_bytes([fill.0, fill.1, fill.2, fill.3]) as u64);
                f(h, u32::from_be_bytes([stroke.0, stroke.1, stroke.2, stroke.3]) as u64);
                f(h, width.to_bits() as u64);
            }
            #[cfg(feature = "shader")]
            Cmd::Shader { rect, id, uniforms } => {
                f(h, 13);
                for v in rect {
                    f(h, v.to_bits() as u64);
                }
                f(h, id.0 as u64);
                // **The length, never the offset** (M83/T83.3), for
                // `Text`'s reason above: `uniforms.0` indexes the list's
                // shared uniform buffer, so a bracket painted earlier whose
                // uniforms grew would shift every later bracket's offset
                // and report it changed. The bytes are folded by
                // [`DisplayList::hash_from`].
                f(h, uniforms.1 as u64);
            }
            #[cfg(feature = "shader")]
            Cmd::ShaderEnd => f(h, 14),
        }
    }
}

/// The colour every shadow had before M63/T63.6, and still has by
/// default ([`crate::style::Style::shadow_color`]): about 30% black.
pub const SHADOW_COLOR: Color = Color(0, 0, 0, 80);

/// The rect a shadow of `spread` under `rect` is drawn around: moved by
/// `offset` when the node's style gave one (M63/T63.6), and otherwise
/// **dropped by a third of its spread**, like light from above — what every
/// shadow did before, computed here from the spread this painter was
/// handed, so a scaled list drops it exactly as it always did.
pub fn shadow_drop(rect: Rect, spread: f32, offset: Option<Point>) -> Rect {
    match offset {
        None => [rect[0], rect[1] + spread * 0.35, rect[2], rect[3] + spread * 0.35],
        Some(o) => [rect[0] + o.x, rect[1] + o.y, rect[2] + o.x, rect[3] + o.y],
    }
}

/// **Everything a shadow of `spread` under `rect` can touch** — M57/A14.
///
/// The drop or the offset above (M63/T63.6), then the spread on every
/// side. Retention's damage for a shadow was the *undropped* rect inflated by the spread, so the lowest
/// third of every shadow was outside it: a popup that shrank left the
/// bottom of its old shadow on screen as a few grey rows
/// (`docs/widget-audit.md`, Combobox). One function, used by both the
/// list that draws the shadow and the recording that damages it, so the
/// two cannot drift apart again.
pub fn shadow_ink(rect: Rect, spread: f32, offset: Option<Point>) -> Rect {
    spread_ink(shadow_drop(rect, spread, offset), spread)
}

/// What a shadow already dropped to `rect` inks: `spread` past it on every
/// side. The one widening [`shadow_ink`] (for a painter's call) and
/// [`cmd_ink`] (for a recorded [`Cmd::Shadow`], whose rect is the dropped
/// one) both answer through, M99/T99.3.
#[inline]
fn spread_ink(rect: Rect, spread: f32) -> Rect {
    [rect[0] - spread, rect[1] - spread, rect[2] + spread, rect[3] + spread]
}

/// How a command nests what follows it — M99/T99.3: a clip's bracket and
/// a shader's both cut what is drawn inside them to their rect (the
/// software rasteriser pushes a shader's rect as a clip, and its fallback
/// draws inside it), and a reader that walks a stream for what it inks
/// must cut by both. Here, under the core's own `shader` cfg, so a reader
/// in another crate does not have to know whether that feature is on.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Bracket {
    /// Opens a region cut to this rect.
    Open(Rect),
    /// Closes the innermost open one.
    Close,
    /// Neither.
    None,
}

/// [`Bracket`] for `c`.
pub fn bracket(c: &Cmd) -> Bracket {
    match c {
        Cmd::PushClip { rect } => Bracket::Open(*rect),
        Cmd::PopClip => Bracket::Close,
        #[cfg(feature = "shader")]
        Cmd::Shader { rect, .. } => Bracket::Open(*rect),
        #[cfg(feature = "shader")]
        Cmd::ShaderEnd => Bracket::Close,
        _ => Bracket::None,
    }
}

/// **Everything one command can touch**, in the list's own pixels —
/// M99/T99.3 (`docs/plan-review-fixes-a78486f0.md`, R-n-agent-3): a
/// shadow's rect (already dropped) widened by its spread, through the
/// same widening [`shadow_ink`] gives retention's recording; a line's box widened by its
/// half-width ([`crate::raster::line_box`], what retention damages); every
/// other drawing command its rect. `None` for a command that draws
/// nothing of its own (a clip's bracket, a shader's end).
///
/// The agent's journal damages a node by the union of its commands' ink,
/// so it reports what a repaint would cover, not the node's box; the two
/// rules a shadow and a line are inked by are retention's own functions,
/// so the journal and the renderer cannot disagree about them.
pub fn cmd_ink(c: &Cmd) -> Option<Rect> {
    Some(match c {
        Cmd::Shadow { rect, spread, .. } => spread_ink(*rect, *spread),
        Cmd::Line { a, b, width, .. } => crate::raster::line_box(*a, *b, *width),
        Cmd::Rect { rect, .. }
        | Cmd::Text { rect, .. }
        | Cmd::RoundedRect { rect, .. }
        | Cmd::StrokedRect { rect, .. }
        | Cmd::Gradient { rect, .. }
        | Cmd::Image { rect, .. }
        | Cmd::Glass { rect, .. }
        | Cmd::Path { rect, .. } => *rect,
        #[cfg(feature = "shader")]
        Cmd::Shader { rect, .. } => *rect,
        // Named, not a wildcard: a new drawing command must say what it
        // inks, or the journal would report none of it.
        Cmd::PushClip { .. } | Cmd::PopClip => return None,
        #[cfg(feature = "shader")]
        Cmd::ShaderEnd => return None,
    })
}

/// **A rect as four floats, for a recorder's push** (M101/T101.9,
/// `docs/results-measured-regressions.md`). A `Cmd` built straight from a
/// `Rect` argument is assembled on the stack and copied into the list as
/// one block that starts at the variant's first padding byte, one byte
/// below the rect; that 16-byte load straddles the rect's own store, so
/// the CPU cannot forward it and waits for the store to commit. M63/T63.3's
/// alignment byte made `Cmd::Text` that shape: one blocked forward per text
/// run, +14% on the frame arm's `+paint`. Taken apart here, the four floats
/// stay in registers and are stored where they belong. Only the recorders
/// call it, and they need `alloc`.
#[cfg(feature = "alloc")]
#[inline(always)]
fn unpacked(r: Rect) -> Rect {
    let [x0, y0, x1, y1] = r;
    [x0, y0, x1, y1]
}

/// Where a widget's `paint` puts what it draws — M10a.
///
/// `Node::paint` writes through this rather than into a concrete
/// `DisplayList` (behind `alloc`), so the **caller owns the storage**. That is the
/// shape this crate has now chosen four times, for the same reason each
/// time: [`crate::TextMeasure`] (T5.2), [`crate::GlyphSink`] (T7.2b),
/// `Renderer`, and this. A desktop host collects into a
/// `DisplayList`; a host with no allocator implements this directly on
/// a rasteriser and builds no list at all.
///
/// The alternative considered was a fixed-capacity
/// `DisplayList<const N: usize>`, whose const would have been viral —
/// through every `paint` signature and the derive's generated one. This
/// is one parameter type across sixteen call sites
/// (`docs/plan-architecture-v2.md` M10a).
///
/// **Text arrives as `&str`, not as a range.** `Cmd::Text` carries a
/// `(offset, len)` into `DisplayList::text`, which only a collector
/// can assign; an immediate-mode implementation has nowhere to intern
/// it. So the trait takes the bytes and `DisplayList`'s impl does the
/// interning it already did.
pub trait Painter {
    fn rect(&mut self, rect: Rect, color: Color);
    /// A text run at a line pitch of `line_height` sixteenths of `size`,
    /// `0` meaning the face's own spacing (M80/T80.1), with each line placed
    /// across `rect` by `look`'s alignment (M63/T63.3) and drawn with its
    /// decoration (M64/T64.12); the semantics are [`Cmd::Text`]'s.
    ///
    /// **Required**, for the reason [`Painter::stroked_rect`] gives: none
    /// of the three bytes has a lossy fallback, and a wrapper that inherited
    /// a body would drop them. Every wrapper (`Scaled`, `Faded`,
    /// `Deferring`, `Recording`) implements this one and **not**
    /// [`Painter::text_weighted`], so no wrapper holds two text bodies that
    /// must agree.
    ///
    /// **It was `text_spaced`, taking a [`TextAlign`], until M64/T64.12**
    /// gave the alignment's byte a decoration. A caller with an alignment
    /// passes [`TextLook::from_align`]. There is no provided `text_spaced`
    /// beside it: a provided method is a body in every painter's vtable, and
    /// that one cost every firmware 24–56 B of `.text` it never called
    /// (`docs/results-lss-parity.md` §17). `DisplayList::text_spaced`
    /// stays, an inherent method, which costs a firmware nothing.
    #[allow(clippy::too_many_arguments)]
    fn text_run(&mut self, rect: Rect, s: &str, size: f32, weight: f32, line_height: u8, look: TextLook, color: Color);
    /// A run at the face's own line spacing, every line at the start.
    /// **Provided**, forwarding to [`Painter::text_run`] with `0` and
    /// [`TextLook::START`], exactly as [`Painter::text`]
    /// forwards here. That is not the provided-method trap the rest of
    /// this trait warns about: the body calls a *required* method on the
    /// same painter, which a wrapper implements by forwarding, so nothing
    /// is dropped whichever of the three a caller uses.
    fn text_weighted(&mut self, rect: Rect, s: &str, size: f32, weight: f32, color: Color) {
        self.text_run(rect, s, size, weight, 0, TextLook::START, color);
    }
    fn rounded_rect(&mut self, rect: Rect, color: Color, radius: f32);
    /// A drop shadow under `rect`: `spread` px of falloff (the blur),
    /// corners of `radius`, in `color`, moved by `offset` — or, for `None`,
    /// dropped by 0.35 × `spread` ([`shadow_drop`]) — M63/T63.6.
    ///
    /// **Required, and the colour and offset are its own parameters**, for
    /// [`Painter::stroked_rect`]'s reason: before M63 this took neither and
    /// the list hard-coded 30% black, so nothing above it could set them. A
    /// wrapper forwards all five; one that scales (`Scaled`) scales the
    /// offset with the rect, and leaves `None` for the list it wraps to
    /// drop from the spread it scaled.
    fn shadow(&mut self, rect: Rect, radius: f32, spread: f32, offset: Option<Point>, color: Color);
    /// A border: an inset stroked rounded rect (M27/T27.1).
    ///
    /// **Required, deliberately, and this is the one design note worth
    /// reading before adding another method here.** Eleven of this
    /// trait's methods are provided, and a provided body acts on the *wrapper*
    /// rather than forwarding — which is how `Deferring` silently dropped
    /// every `Line` and `Image` under an overlay pass for a year. A
    /// border has no lossy fallback that is worth that risk, so this one
    /// is required and every wrapper of `Painter` is a compile error
    /// until it forwards.
    fn stroked_rect(&mut self, rect: Rect, color: Color, radius: f32, width: f32);

    /// A straight line. Provided as a no-op so every existing painter
    /// keeps compiling.
    fn line(&mut self, a: Point, b: Point, width: f32, color: Color) {
        let _ = (a, b, width, color);
    }

    /// A gradient across `rect` in `shape`, its corners rounded by
    /// `corner` px (M82/T82.2; [`Cmd::Gradient`]).
    ///
    /// Provided as a **flat fill of the first stop**, rounded by the
    /// same corner, not a no-op: a renderer that cannot interpolate
    /// should still put something approximately right on the screen, and
    /// a missing background is a worse failure than an un-graded one.
    /// This is `docs/plan-iced-roadmap.md` §2.2's documented exception to
    /// "a new method is required"; the three wrappers ([`Scaled`],
    /// `Deferring`, `Recording`) override it.
    fn gradient(&mut self, rect: Rect, stops: Stops, shape: GradShape, corner: f32) {
        let _ = shape;
        self.rounded_rect(rect, stops.sample(0.0), corner);
    }

    /// Draw frame `frame` of a host-owned image into `rect`, multiplied by
    /// `tint` ([`Cmd::Image`]; `frame` since M84/T84.2, 0 for a still).
    ///
    /// Provided as a no-op, so every existing painter keeps compiling
    /// and a renderer that has no image support draws nothing rather
    /// than failing to build. **Wrappers must override it and forward
    /// `frame`** — [`Scaled`], `Deferring` and `Recording` do, and
    /// `deferring_forwards_every_command` (`tests/overlay.rs`) paints with
    /// a non-zero frame so a wrapper that drops it fails by name.
    fn image(&mut self, rect: Rect, id: ImageId, tint: Color, frame: u32) {
        let _ = (rect, id, tint, frame);
    }
    /// A backdrop filter — M19/T19.0.
    ///
    /// **Provided as a degraded *draw*, not a no-op**, following
    /// `gradient`: a renderer that cannot read its own destination
    /// should still put a panel where the panel is.
    ///
    /// The fallback raises the tint's alpha to [`GLASS_FALLBACK_ALPHA`].
    /// A realistic glass tint is around 16% white, and painting that
    /// flat gives a rectangle you cannot see — which would make every
    /// test of this fallback a test that nothing happened. Ugly and
    /// visible beats faithful and invisible.
    ///
    /// **Wrappers must override this.** A provided body acts on `self`,
    /// so a wrapper that inherits it rewrites the command into a
    /// `rounded_rect` instead of forwarding it. That is not theoretical:
    /// `Deferring` inherited four such bodies and silently dropped every
    /// `Line` and `Image` under an overlay pass until 2026-09-10.
    fn glass(&mut self, rect: Rect, radius: f32, material: Material) {
        let t = material.tint;
        let a = t.3.max(GLASS_FALLBACK_ALPHA);
        self.rounded_rect(rect, Color(t.0, t.1, t.2, a), radius);
    }

    fn push_clip(&mut self, rect: Rect);
    fn pop_clip(&mut self);

    /// The fill table, resolved against the palette — M82/T82.3
    /// (`docs/plan-paint-vocabulary.md`). [`crate::ops::fill`] reads entry
    /// `NodeState::fill - 1` from it and paints it as an ordinary
    /// [`Painter::gradient`], so no command ever carries the index.
    ///
    /// **Required**, for [`Painter::stroked_rect`]'s reason: a wrapper
    /// that inherited an empty default would silently drop every fill
    /// painted through it — `Deferring`'s phase 2 included. A wrapper
    /// forwards its inner painter's answer; a leaf with no table (the
    /// firmware's `Checksum`, a test sink) answers `&[]` and paints the
    /// flat background alone. `DisplayList` answers what the host gave
    /// `DisplayList::set_fills` (behind `alloc`). Accepted firmware growth by owner
    /// decision D6 (`docs/plan-iced-roadmap.md`).
    fn fills(&self) -> &[crate::style::Fill];

    /// An arbitrary path, its points through `xf`, filled and stroked as
    /// `paint` says — M82/T82.5 ([`Cmd::Path`], [`PathEl`], [`Affine`]).
    ///
    /// **Required**, for [`Painter::stroked_rect`]'s reason: a wrapper
    /// that inherited a body would drop every path painted through it,
    /// `Deferring`'s phase 2 included, and there is no lossy fallback a
    /// leaf could draw instead. A wrapper forwards — [`Scaled`] after
    /// pre-multiplying `xf` by its scale and scaling `width` — and
    /// `Recording` hashes `xf`, the elements and the paint and inks the
    /// transformed box. The transform is this argument and nothing else:
    /// there is no transform stack. Accepted firmware growth by owner
    /// decision D3 (`docs/plan-iced-roadmap.md`).
    fn path(&mut self, els: &[PathEl], xf: Affine, paint: PathPaint);

    /// Open a custom-shader bracket over `rect` — M83/T83.3
    /// ([`Cmd::Shader`]), behind the core's `shader` feature. What is
    /// painted until the matching [`Painter::shader_end`] is the shader's
    /// **fallback**; `uniforms` (at most [`MAX_UNIFORMS`] bytes) is handed
    /// to shader `id` as its `@binding(1)` block.
    ///
    /// **Provided, as `push_clip(rect)`, and that is a documented leaf
    /// contract, not a convenience** (`docs/plan-iced-roadmap.md` §2.2's
    /// one exception to "a new method is required"). A leaf that cannot
    /// run shaders should draw the fallback clipped to the rect, which is
    /// exactly what this body makes it do. A *required* method behind a
    /// feature would instead break every leaf painter in any crate that
    /// does not forward the feature — the firmware's `Checksum`, the
    /// retain bench's `Sink` — the moment anything in the graph turned
    /// `fulgurite/shader` on.
    ///
    /// **Wrappers must override this and [`Painter::shader_end`]**, as
    /// [`Painter::glass`] says: an inherited body turns the bracket into a
    /// plain clip on the wrapper and the shader is never seen downstream.
    /// [`Scaled`], `Deferring` and `Recording` override both
    /// (`tests/shader_cmd.rs`, `deferring_forwards_the_bracket`).
    #[cfg(feature = "shader")]
    fn shader(&mut self, rect: Rect, id: ShaderId, uniforms: &[u8]) {
        let _ = (id, uniforms);
        self.push_clip(rect);
    }

    /// Close the innermost open bracket — M83/T83.3. Provided as
    /// `pop_clip()`, the other half of [`Painter::shader`]'s leaf
    /// default; wrappers override it with that method.
    #[cfg(feature = "shader")]
    fn shader_end(&mut self) {
        self.pop_clip();
    }

    /// A run at the default weight. Provided, so an implementation only
    /// has to write the weighted form.
    fn text(&mut self, rect: Rect, s: &str, size: f32, color: Color) {
        self.text_weighted(rect, s, size, 400.0, color);
    }

    /// The bounds nothing outside of can be seen — the surface, in the
    /// painter's own coordinates. `None` means "unbounded, cull
    /// nothing", which is what every painter answered before T16.12 and
    /// what a painter with no surface (the SVG backend, a checksum
    /// sink) answers still.
    ///
    /// **A container may use this to skip children entirely.** That is
    /// the difference between a 10 000-row list emitting 10 000 text
    /// commands for the renderer to discard one at a time, and emitting
    /// the forty a viewport can show. GTK and Qt both cull in their
    /// paint paths; this crate did not, and `docs/results-competitive.md`
    /// §5b is what that cost.
    ///
    /// Deliberately **not** the current clip stack, which would be
    /// tighter and would require a painter to track one. A superset is
    /// sound for culling — it discards less — and it costs nothing to
    /// answer.
    fn clip_bounds(&self) -> Option<Rect> {
        None
    }

    /// Ask for node `i` to be painted in the **overlay phase** instead
    /// of here — `docs/plan-capabilities.md` T15.0.
    ///
    /// Returns whether the request was taken. **A widget that gets
    /// `false` must paint inline**, which is what makes a painter with
    /// no overlay support a working configuration rather than a broken
    /// one: the content still appears, clipped by its ancestors and
    /// under its later siblings, which is exactly what it did before
    /// overlays existed.
    ///
    /// Provided as a refusal, so every existing `Painter` — including
    /// `DisplayList`, `Scaled`, `Recording` and any host's own — keeps
    /// compiling and keeps its current behaviour.
    ///
    /// **`fade` is the opacity in force** where the deferral is made, as
    /// 255 minus an alpha (M63/T63.4, [`Faded`]): a widget passes `0`, a
    /// [`Faded`] above it composes its own in, and the overlay phase
    /// repaints the node through a wrapper of that fade, since it paints
    /// outside every ancestor's call. A wrapper forwards it unchanged.
    fn defer(&mut self, i: u32, fade: u8) -> bool {
        let _ = (i, fade);
        false
    }

    /// **Which arena item is being painted** — `Some((owner, row))`
    /// before an arena owner paints item `row`, `None` after it.
    /// `List`, `Repeat` and `Dyn` call it around each item, with `owner`
    /// their own main-table index and `row` what their `hit` puts in
    /// `Inner::row`.
    ///
    /// It is what lets a [`defer`](Self::defer) from inside an item be
    /// recorded with its arena origin
    /// ([`Deferred`](crate::overlay::Deferred)): a popup defers its own
    /// index, and inside an item that index is the item's. Without it
    /// the overlay pass repainted a main-table node with an item-local
    /// number, and a `Select` in a `List` drew no menu (M85/T85.6).
    ///
    /// Provided as a no-op, which is right for a leaf painter — it
    /// records no deferral, so it has no origin to track. **A wrapper
    /// must forward it** beside `defer`, for the reason `defer` itself
    /// is forwarded: the default acts on the wrapper, and an overlay
    /// sink under it would record item-local indices again.
    fn in_arena(&mut self, at: Option<(u32, u64)>) {
        let _ = at;
    }

    /// **Whether this painter wants a container's own paint only** —
    /// M99/T99.1 (`docs/plan-review-fixes-a78486f0.md`, R-n-agent-1):
    /// [`crate::ops::paint_child`] paints nothing when it answers `true`,
    /// so a container painted into it draws what it draws itself (its
    /// shadow, fill, border, clip, a scroller's track and thumb) and none
    /// of its table children, which the agent's journal signs on their own.
    /// That is how the journal signs a container by its real `paint`
    /// rather than by a list of the fields someone remembered it reads.
    ///
    /// **Only with `observe`**, which is what links the journal, so no
    /// firmware's vtables or `paint_child` change. Provided as `false`,
    /// which is right for every painter but the journal's
    /// (`DisplayList::set_elide_children`); [`Faded`] forwards it. A
    /// wrapper that does not forward it errs towards the journal signing a
    /// child inside its container too: more damage, never less.
    #[cfg(feature = "observe")]
    fn elides_children(&self) -> bool {
        false
    }
}

/// One frame's drawing commands, in paint order.
///
/// **`Clone`, so a copy carries every store** (M82/T82.5, adopting
/// M83/T83.3's design): winit's `hot::Barred` copies a session's list,
/// and a copy built field by field — or with `..Default::default()` —
/// would compile and leave [`DisplayList::paths`] empty while each
/// [`Cmd::Path`] still indexed into it.
#[cfg(feature = "alloc")]
#[derive(Default, Debug, Clone)]
pub struct DisplayList {
    pub cmds: Vec<Cmd>,
    /// Text bytes for this frame; `Cmd::Text` holds ranges into it.
    pub text: String,
    /// The surface this frame is destined for, if the host said
    /// (T16.12). Reported through [`Painter::clip_bounds`] so a
    /// container can cull children that cannot be seen.
    ///
    /// `None` by default, which is what keeps a bare `DisplayList` —
    /// the shape every benchmark arm and every unit test builds —
    /// emitting exactly the commands it emitted before T16.12. A
    /// culled paint number must not be compared with an arm that does
    /// not cull, and this is what makes opting in explicit.
    pub bounds: Option<Rect>,
    /// The fill table this frame resolves `NodeState::fill` against —
    /// M82/T82.3, answered by [`Painter::fills`]. Set by the host
    /// ([`DisplayList::set_fills`]) and, like `bounds`, kept across
    /// [`DisplayList::clear`]: it is a property of the program and its
    /// palette, not of one frame. Empty by default, so a bare list paints
    /// no fill and every existing test's command stream is unchanged.
    pub fills: Vec<crate::style::Fill>,
    /// Path elements for this frame, already through each path's
    /// transform; `Cmd::Path` holds `(offset, len)` ranges into it, as
    /// `Cmd::Text` does into `text` — M82/T82.5. Cleared with the frame,
    /// so its allocation is reused like `text`'s.
    pub paths: Vec<PathEl>,
    /// Uniform bytes for this frame's shader brackets — M83/T83.3, behind
    /// `shader`. `Cmd::Shader` holds `(offset, len)` ranges into it, as
    /// `Cmd::Text` does into `text`; cleared with the frame so its
    /// allocation is reused, and copied by `Clone` with the commands that
    /// index it (winit's `hot::Barred`).
    #[cfg(feature = "shader")]
    pub uniforms: Vec<u8>,
    /// [`Painter::elides_children`]'s answer — M99/T99.1: set by the
    /// agent's journal around a container's own paint, and `false`
    /// otherwise.
    #[cfg(feature = "observe")]
    elide_children: bool,
}

#[cfg(feature = "alloc")]
impl DisplayList {
    pub fn new() -> Self {
        Self::default()
    }

    /// Paint containers' own commands only, from here until it is set
    /// back — [`Painter::elides_children`], M99/T99.1.
    #[cfg(feature = "observe")]
    pub fn set_elide_children(&mut self, on: bool) {
        self.elide_children = on;
    }

    /// Reuse the buffers between frames — the allocations are the point
    /// of holding a list rather than rebuilding one.
    pub fn clear(&mut self) {
        self.cmds.clear();
        self.text.clear();
        self.paths.clear();
        #[cfg(feature = "shader")]
        self.uniforms.clear();
    }

    /// Open a shader bracket (M83/T83.3, [`Cmd::Shader`]): the bytes are
    /// appended to [`DisplayList::uniforms`] and the command holds their
    /// range.
    ///
    /// **Never dropped**, unlike [`DisplayList::rect`]'s empty rect: the
    /// matching [`DisplayList::shader_end`] is recorded unconditionally,
    /// so dropping the open would unbalance it, as a dropped
    /// [`DisplayList::push_clip`] would. Bytes past [`MAX_UNIFORMS`] are
    /// not recorded; a debug build asserts.
    #[cfg(feature = "shader")]
    pub fn shader(&mut self, rect: Rect, id: ShaderId, uniforms: &[u8]) {
        debug_assert!(uniforms.len() <= MAX_UNIFORMS, "{} uniform bytes, past MAX_UNIFORMS", uniforms.len());
        let bytes = &uniforms[..uniforms.len().min(MAX_UNIFORMS)];
        let start = self.uniforms.len() as u32;
        self.uniforms.extend_from_slice(bytes);
        self.cmds.push(Cmd::Shader { rect: unpacked(rect), id, uniforms: (start, bytes.len() as u32) });
    }

    /// Close the innermost shader bracket (M83/T83.3, [`Cmd::ShaderEnd`]).
    #[cfg(feature = "shader")]
    pub fn shader_end(&mut self) {
        self.cmds.push(Cmd::ShaderEnd);
    }

    /// The uniform bytes a `Cmd::Shader` refers to.
    #[cfg(feature = "shader")]
    pub fn uniforms_of(&self, range: (u32, u32)) -> &[u8] {
        &self.uniforms[range.0 as usize..(range.0 + range.1) as usize]
    }

    /// Record a path (M82/T82.5, [`Cmd::Path`]): `xf` is applied as the
    /// elements are copied into [`DisplayList::paths`], and the command's
    /// rect is [`path_bounds`] grown by `width / 2`.
    ///
    /// Dropped when nothing would draw — no element with a point, a
    /// non-finite one, both paints transparent (a stroke of no width
    /// counts as transparent), or an ink box with no area — for
    /// [`DisplayList::rect`]'s reason.
    pub fn path(&mut self, els: &[PathEl], xf: Affine, paint: PathPaint) {
        let stroked = paint.stroke.3 != 0 && paint.width > 0.0;
        if paint.fill.3 == 0 && !stroked {
            return;
        }
        let Some(b) = path_bounds(els, &xf) else { return };
        let w = if paint.width > 0.0 { paint.width / 2.0 } else { 0.0 };
        let rect = [b[0] - w, b[1] - w, b[2] + w, b[3] + w];
        if !has_area(rect) {
            return;
        }
        let start = self.paths.len() as u32;
        self.paths.extend(els.iter().map(|e| e.map(&xf)));
        self.cmds.push(Cmd::Path {
            rect: unpacked(rect),
            els: (start, els.len() as u32),
            fill: paint.fill,
            stroke: paint.stroke,
            width: paint.width,
        });
    }

    /// The elements a `Cmd::Path` refers to.
    pub fn els_of(&self, range: (u32, u32)) -> &[PathEl] {
        &self.paths[range.0 as usize..(range.0 + range.1) as usize]
    }

    /// Record a filled rect. A rect with no area is dropped: it cannot
    /// draw, and recording it would put phantom content in front of the
    /// journal's per-node signature and the audit's "is anything
    /// visible" check. This is also what makes `Style::visible = false`
    /// reach the screen as absence rather than as a zero-sized command
    /// (`docs/plan-review-fixes.md` F1.6).
    pub fn rect(&mut self, rect: Rect, color: Color) {
        if has_area(rect) {
            self.cmds.push(Cmd::Rect { rect: unpacked(rect), color });
        }
    }

    /// Record a text run. Dropped when the box has no area, for the same
    /// reason as [`DisplayList::rect`].
    pub fn text(&mut self, rect: Rect, s: &str, size: f32, color: Color) {
        self.text_weighted(rect, s, size, 400.0, color);
    }

    /// Record a text run at a given weight (400 regular, 700 bold).
    pub fn text_weighted(&mut self, rect: Rect, s: &str, size: f32, weight: f32, color: Color) {
        self.text_spaced(rect, s, size, weight, 0, TextAlign::Start, color);
    }

    /// Record a text run at a line pitch of `line_height` sixteenths of
    /// `size` (`0` = the face's own spacing) — M80/T80.1 — with its lines
    /// placed by `align` (M63/T63.3), `Cmd::Text`.
    #[allow(clippy::too_many_arguments)]
    pub fn text_spaced(&mut self, rect: Rect, s: &str, size: f32, weight: f32, line_height: u8, align: TextAlign, color: Color) {
        self.text_run(rect, s, size, weight, line_height, TextLook::from_align(align), color);
    }

    /// Record a text run with its whole [`TextLook`] — the alignment and
    /// (M64/T64.12) the decoration — `Cmd::Text`.
    #[allow(clippy::too_many_arguments)]
    pub fn text_run(&mut self, rect: Rect, s: &str, size: f32, weight: f32, line_height: u8, look: TextLook, color: Color) {
        if !has_area(rect) {
            return;
        }
        let start = self.text.len() as u32;
        self.text.push_str(s);
        let range = (start, self.text.len() as u32 - start);
        self.cmds.push(Cmd::Text { rect: unpacked(rect), text: range, size, weight, line_height, look, color });
    }

    /// Record a filled rect with rounded corners. A non-finite radius is
    /// refused as an empty area is (M98/T98.33, Q11).
    pub fn rounded_rect(&mut self, rect: Rect, color: Color, radius: f32) {
        if has_area(rect) && color.3 != 0 && radius.is_finite() {
            self.cmds.push(Cmd::RoundedRect { rect: unpacked(rect), color, radius });
        }
    }

    /// A border, inset into `rect` (M27/T27.1).
    ///
    /// Zero width or a transparent colour records nothing: a `Style` with
    /// no border is the common case by a wide margin, and a command that
    /// paints nothing still costs a retention hash and an ink rect
    /// against [`crate::retain::MAX_REGIONS`].
    pub fn stroked_rect(&mut self, rect: Rect, color: Color, radius: f32, width: f32) {
        if width <= 0.0 || color.3 == 0 {
            return;
        }
        self.cmds.push(Cmd::StrokedRect { rect: unpacked(rect), color, radius, width });
    }

    /// A soft drop shadow: `spread` px of translucent rounded rects
    /// stepping outward, darkest nearest the box. Cheap, and reads as a
    /// blur at the sizes a card uses; a renderer with a real blur may
    /// collapse these later.
    ///
    /// Moved by `offset`, or for `None` dropped a little, like light from
    /// above ([`shadow_drop`]); `color` at the edge — [`SHADOW_COLOR`], about
    /// 30% black, unless the style chose one (M63/T63.6). A transparent
    /// colour records nothing, as [`DisplayList::stroked_rect`] does. The
    /// renderer owns the falloff curve.
    pub fn shadow(&mut self, rect: Rect, radius: f32, spread: f32, offset: Option<Point>, color: Color) {
        if !has_area(rect) || spread <= 0.0 || color.3 == 0 {
            return;
        }
        let r = shadow_drop(rect, spread, offset);
        let offset = Point { x: r[0] - rect[0], y: r[1] - rect[1] };
        self.cmds.push(Cmd::Shadow { rect: unpacked(r), color, radius, spread, offset });
    }

    /// A backdrop filter, dropped only when it has **no area**.
    ///
    /// Deliberately *not* `rounded_rect`'s rule, which also drops a
    /// fully transparent colour. `tint.3 == 0` with a non-zero blur is a
    /// pure frosted panel — the plainest thing this command does — and
    /// copying the neighbouring guard would have dropped it.
    pub fn glass(&mut self, rect: Rect, radius: f32, material: Material) {
        if has_area(rect) {
            self.cmds.push(Cmd::Glass { rect: unpacked(rect), radius, material });
        }
    }

    /// A line, dropped when it is zero-length or hairline-thin.
    pub fn line(&mut self, a: Point, b: Point, width: f32, color: Color) {
        if width > 0.0 && (a.x != b.x || a.y != b.y) {
            self.cmds.push(Cmd::Line { a, b, width, color });
        }
    }

    /// A gradient, dropped when it has no area or no stops.
    pub fn gradient(&mut self, rect: Rect, stops: Stops, shape: GradShape, corner: f32) {
        if has_area(rect) && stops.len > 0 {
            self.cmds.push(Cmd::Gradient { rect: unpacked(rect), stops, kind: shape.kind(), geom: shape.geom(), corner });
        }
    }

    /// An image, dropped when it has no area — the same rule the other
    /// commands follow.
    pub fn image(&mut self, rect: Rect, id: ImageId, tint: Color, frame: u32) {
        if has_area(rect) {
            self.cmds.push(Cmd::Image { rect: unpacked(rect), id, tint, frame });
        }
    }

    /// Open a clip. A non-finite edge records an empty clip
    /// ([`crate::raster::finite_clip`], M98/T98.33, Q11): the scope is
    /// still opened, so the list stays balanced, and it admits nothing on
    /// any backend, whether or not that backend guards.
    pub fn push_clip(&mut self, rect: Rect) {
        self.cmds.push(Cmd::PushClip { rect: unpacked(crate::raster::finite_clip(rect)) });
    }

    pub fn pop_clip(&mut self) {
        self.cmds.push(Cmd::PopClip);
    }

    /// Declare the surface, so painting can cull to it (T16.12).
    ///
    /// Survives [`DisplayList::clear`]: it is a property of where the
    /// frame is going, not of the frame.
    pub fn set_bounds(&mut self, bounds: Option<Rect>) {
        self.bounds = bounds;
    }

    /// Install the resolved fill table — M82/T82.3. Copied, and kept
    /// across [`DisplayList::clear`] as `bounds` is; the host calls it on
    /// `set_fills` and `set_palette`, for its frame list and for the
    /// shadow oracle's scratch list.
    pub fn set_fills(&mut self, fills: &[crate::style::Fill]) {
        self.fills.clear();
        self.fills.extend_from_slice(fills);
    }

    // NOTE: the bodies stay here, on the inherent methods, and
    // `impl Painter for DisplayList` (below) forwards to them. That
    // keeps `DisplayList`'s own API unchanged, so `hash_from` and
    // `str_of` still work on a concrete list and the journal keeps
    // signing per-node command ranges exactly as before.

    /// The string a `Cmd::Text` refers to.
    pub fn str_of(&self, range: (u32, u32)) -> &str {
        &self.text[range.0 as usize..(range.0 + range.1) as usize]
    }

    /// Hash of `cmds[from..]` — how the journal takes a node's content
    /// signature without building a list per node. A text run's bytes and
    /// a path's elements (M82/T82.5) are folded here, because only the
    /// list holds them; their commands fold a length, never an offset.
    pub fn hash_from(&self, from: usize) -> u64 {
        self.hash_range(from, self.cmds.len())
    }

    /// Hash of `cmds[from..to]`, as [`DisplayList::hash_from`] takes it:
    /// what the journal signs one row of a repeater with (M64/T64.15).
    pub fn hash_range(&self, from: usize, to: usize) -> u64 {
        let mut h = 0u64;
        let to = to.min(self.cmds.len());
        for c in &self.cmds[from.min(to)..to] {
            c.hash_into(&mut h);
            match c {
                Cmd::Text { text, .. } => h = fold(h, hash_bytes(self.str_of(*text).as_bytes())),
                // The elements, which `hash_into` cannot reach (M82/T82.5).
                Cmd::Path { els, .. } => h = fold(h, hash_path(self.els_of(*els))),
                // The uniform bytes, which `hash_into` cannot reach
                // (M83/T83.3): same offset and length, new bytes, is a
                // change.
                #[cfg(feature = "shader")]
                Cmd::Shader { uniforms, .. } => h = fold(h, hash_bytes(self.uniforms_of(*uniforms))),
                _ => {}
            }
        }
        h
    }

    pub fn len(&self) -> usize {
        self.cmds.len()
    }

    pub fn is_empty(&self) -> bool {
        self.cmds.is_empty()
    }
}

/// **One frame, as a renderer is handed it** — M92/T92.46
/// (R-g-trait-12; `docs/seams-decision.md` §6).
///
/// Everything that changes from one frame to the next arrives here, in
/// one value a wrapper forwards whole: the list, the size of what it is
/// drawn into, what changed, the page to clear to, and the two resources
/// a frame may lend. Until then [`Renderer`] took a list and a size, so a
/// window could not go through it: its canvas and its GPU were driven by
/// their own partial-redraw methods and handed images and fonts through
/// setters, and a third renderer written against the trait could do
/// neither.
///
/// **Not `Copy`**, because the text painter is lent `&mut`: a wrapper
/// that draws a scene twice re-borrows it (`text.as_deref_mut()`).
// Follows `alloc` with the list it names.
#[cfg(feature = "alloc")]
pub struct Scene<'a> {
    /// The frame's commands, in physical pixels.
    pub list: &'a DisplayList,
    /// The size of the target, physical. A renderer that owns a buffer of
    /// its own size (the shell's `Canvas`) keeps it; one that has none
    /// until asked sizes itself from this.
    pub width: u32,
    pub height: u32,
    /// What to redraw. A renderer draws every command that reaches a
    /// region, clipped to it, and writes nothing outside the regions;
    /// [`Damage::All`] is the whole target and [`Damage::None`] nothing.
    /// Drawing more than this is slow and still correct **only under an
    /// opaque `page`**; drawing less leaves stale pixels.
    pub damage: Damage,
    /// Cleared to, inside the damage, before anything is drawn. `None`
    /// draws over what the target holds, which is right for a first frame
    /// onto a target the caller prepared and wrong for a partial redraw.
    pub page: Option<Color>,
    /// The frame's image store, asked before any the renderer holds.
    pub images: Option<&'a dyn ImageSource>,
    /// The painter this frame's text is drawn through, in place of any
    /// the renderer holds. It must be over the face the list was measured
    /// with. A renderer that caches glyphs compares
    /// [`TextPaint::generation`](crate::text::TextPaint::generation), so
    /// two painters lent to one renderer must not answer the same one.
    pub text: Option<&'a mut (dyn crate::text::TextPaint + Send + Sync)>,
}

#[cfg(feature = "alloc")]
impl<'a> Scene<'a> {
    /// The whole of `list`, drawn over what the target holds, with
    /// nothing lent: what a headless test or a shot hands
    /// [`Renderer::render_scene`]. A wrapper never builds one: it
    /// forwards the scene it was handed.
    pub fn whole(list: &'a DisplayList, width: u32, height: u32) -> Self {
        Scene { list, width, height, damage: Damage::All, page: None, images: None, text: None }
    }
}

/// **Shorten a text painter's borrow to a scene's** — for
/// [`Scene::text`]. A painter kept in a `Box` is a `'static` object, and
/// a `&mut` to one does not shorten by itself inside an `Option`
/// (`&mut` is invariant, and only a coercion shortens an object's own
/// lifetime), so `scene.text = own.as_deref_mut()` does not compile
/// where `scene.text = lend_text(own.as_deref_mut())` does.
#[cfg(feature = "alloc")]
pub fn lend_text<'a, 'b: 'a>(
    paint: Option<&'a mut (dyn crate::text::TextPaint + Send + Sync + 'b)>,
) -> Option<&'a mut (dyn crate::text::TextPaint + Send + Sync + 'a)> {
    match paint {
        Some(p) => Some(p),
        None => None,
    }
}

/// What a renderer must do with a frame. Implemented at the shell — the
/// renderer never appears in a widget signature.
///
/// **[`render_scene`](Self::render_scene) is the trait**, and it is
/// required (M92/T92.46): a renderer that inherited a body could ignore
/// the damage and the resources and still compile, and a wrapper would
/// act on itself.
///
/// **There is no second method** (R-g-close-39). Until M92/T92.47 a
/// provided three-argument shorthand drew a whole frame with nothing
/// lent. It was right for a caller and wrong for a wrapper: one that
/// forwarded it instead of the scene dropped the damage, the page, the
/// images and the text painter, and still compiled
/// (`fixtures/renderer-seam/tests/seam.rs` shows the pixels). A whole
/// frame is [`Scene::whole`], said at the call.
///
/// A window presents through it: the software backend and the GPU one
/// both hand their renderer a [`Scene`], and
/// `fulgurite_shell::backend::Raster` is what a third renderer adds to
/// be shown in one.
// Names `DisplayList` in its signature, so it follows `alloc` (T13.4).
// A host with no list implements `Painter` and rasterises as paint
// arrives -- which is what M10a's seam is for.
#[cfg(feature = "alloc")]
pub trait Renderer {
    /// Draw `scene`: its damage, cleared to its page, through its
    /// resources.
    fn render_scene(&mut self, scene: Scene<'_>);
}

/// A [`Painter`] that multiplies everything by a scale factor and
/// forwards — M10b.
///
/// This is how logical pixels reach a HiDPI surface. Layout, hit
/// testing and everything an agent reports stay in **logical** units, so
/// a 44 px control is 44 px on every display and a rule like "a pointer
/// target is at least 24 px" means what WCAG meant. The physical
/// coordinates a rasteriser needs are produced here, at the last
/// possible moment.
///
/// It exists as a wrapper rather than as a scale field on the renderer
/// because [`Painter`] made it possible: scaling is a transformation of
/// what is drawn, not a property of what draws it, and nothing but this
/// type has to know.
///
/// A plain rect's edges land on device pixels ([`Painter::rect`] on
/// this type, M40/T40.3), and so do a rounded or stroked rect's, a
/// gradient's and a text run's origin, **by one rounding rule**: each
/// edge to its nearest device pixel, ties to even (M91/T91.30). Lines,
/// shadows, images and glass keep their exact scaled geometry.
///
/// Text is scaled too — `size` is in logical pixels and reaches the
/// rasteriser in physical ones. Whether the *metrics* were measured at
/// the physical size is the measurer's business (see
/// `fulgurite-shell`'s `FontMetrics::with_scale`), and getting that
/// wrong is what makes scaled text drift from its box.
pub struct Scaled<'a> {
    inner: &'a mut dyn Painter,
    scale: f32,
}

impl<'a> Scaled<'a> {
    /// Wrap `inner`, multiplying by `scale`. At a `scale` of 1.0 every
    /// method forwards its input unchanged **except the snapped ones**
    /// (`rect`, `rounded_rect`, `stroked_rect`, `gradient` and a text
    /// run's origin), which move a fractional edge to a whole pixel at
    /// every scale (M40/T40.3, M57/A15, M91/T91.30) — so this is not a
    /// pure forwarding wrapper at 1.0, and costs one multiply per
    /// coordinate plus, for a snapped shape, one rounding per edge.
    pub fn new(inner: &'a mut dyn Painter, scale: f32) -> Self {
        Scaled { inner, scale: if scale.is_finite() && scale > 0.0 { scale } else { 1.0 } }
    }

    #[inline]
    fn r(&self, r: Rect) -> Rect {
        [r[0] * self.scale, r[1] * self.scale, r[2] * self.scale, r[3] * self.scale]
    }

    /// [`Scaled::r`], with every edge **on the device pixel grid** —
    /// M57/A15 (`docs/plan-widget-fixes.md`), M40/T40.3 for plain rects.
    ///
    /// Layout centres things, and centring lands on halves: a divider at
    /// y 428.5–429.5 was rasterised as two full rows, because the
    /// software renderer rounds an axis-aligned edge outward
    /// (`docs/widget-audit.md` X10) — so a 1 px hairline drew 2 px wide
    /// and a bordered button's edge smeared. Rounding the edges here,
    /// where logical becomes physical, is the one place every fill and
    /// border passes, at any scale.
    ///
    /// **One function for every snapped path** — `rect`, `rounded_rect`,
    /// `stroked_rect` and `gradient` call it, and a text run's origin
    /// rounds by the same [`nearest`] (M91/T91.30). Until then a rounded
    /// rect rounded half-up and, where its edges met, kept its exact
    /// sub-pixel extent, while a plain rect rounded ties to even and kept
    /// one whole pixel: one geometry inked different rows on the two
    /// paths, and a rect and a rounded rect sharing a `.5` edge left a gap
    /// row between them (R-core-style-1). An empty or non-finite rect is
    /// returned unsnapped, so snapping never turns nothing into a pixel.
    #[inline]
    fn snapped(&self, r: Rect) -> Rect {
        let p = self.r(r);
        if !(p[0] < p[2] && p[1] < p[3] && p.iter().all(|v| v.is_finite())) {
            return p;
        }
        let (x0, x1) = snap_axis(p[0], p[2]);
        let (y0, y1) = snap_axis(p[1], p[3]);
        [x0, y0, x1, y1]
    }
}

/// `x` to the nearest integer, **ties to even** — the FPU's own rounding,
/// borrowed by adding and subtracting 1.5 · 2²³: at that magnitude an
/// `f32` has no fractional bits, so the addition itself rounds.
///
/// Not `f32::round`, which is std-only in a `no_std` core, and not a
/// floor-and-compare on `crate::num::floor`: that was built first, branchy
/// and then branch-free, and both cost several times a plain forward on
/// a rect-heavy list, where this costs a few nanoseconds a rect
/// (`docs/results-gpu.md` §2a has the arms). Ties go to even rather than
/// up, which changes which of two equally near pixels a `.5` edge takes
/// and nothing else: the rule is one function of one value, so two rects
/// that share an edge still agree on it.
///
/// **It is the one rule for every snapped path** — `rect`,
/// `rounded_rect`, `stroked_rect`, `gradient` and a text run's origin
/// (M91/T91.30, R-core-style-1/-2). Until then the rounded, stroked and
/// text paths rounded half-up (`crate::num::round`), so a plain rect and
/// a rounded rect sharing a `.5` edge left a gap row between them, and a
/// gradient was not snapped at all. Half-up everywhere was measured
/// first and refused by its kill rule, K91d: the same 2 000-rect arm
/// costs 29.55 → 34.18 µs with a tie fix-up on this function, and 29.54
/// → 29.75 µs with a 2⁻¹⁰ bias, both outside the 29.46 µs figure plus
/// the arm's spread (`docs/results-gpu.md` §2a). **The price, at every
/// scale including 1.0**: a 1 px hairline whose edges sit on halves inks
/// one row or two depending on the parity of the pixel below it (10.5
/// takes rows 10 and 11; 11.5 takes row 12), for a rounded rect as for
/// a plain one — which undoes M57/A15's "one row at 428.5" for even
/// floors. A `Divider` no longer pays it (decided 2026-11-12): it hands
/// this wrapper edges already on the grid, through [`snap_extent`], so it
/// inks its own thickness at any position. A plain or rounded rect drawn
/// by anything else still does.
///
/// For finite `x` only — `Scaled::snapped` checks first (a text
/// origin may pass a non-finite value, which comes back non-finite). Valid for
/// |x| < 2²²; anything larger has no fraction to round and is returned
/// as it is. Rust never reassociates float arithmetic, so the
/// two operations cannot be folded away.
#[inline]
fn nearest(x: f32) -> f32 {
    const MAGIC: f32 = 12_582_912.0; // 1.5 · 2²³
    // Finite by the caller's check; at 2²² and above there is no
    // fraction left to round.
    if x.abs() >= 4_194_304.0 {
        return x;
    }
    (x + MAGIC) - MAGIC
}

/// One axis of a snapped rect: each edge to its nearest device pixel,
/// independently, and at least one pixel between them.
#[inline]
fn snap_axis(a: f32, b: f32) -> (f32, f32) {
    let (p, q) = (nearest(a), nearest(b));
    (p, q.max(p + 1.0))
}

/// One axis as **origin and extent**, on the device grid at `scale`, in
/// logical units: the origin to its nearest device pixel (ties to even,
/// the rule [`Scaled`] snaps every edge by), then
/// `max(1, nearest(extent · scale))` device pixels from there.
///
/// For a shape that must keep its own thickness wherever layout puts it,
/// which is a hairline: `Scaled` snaps the two *edges* of a rect
/// independently so that neighbours sharing an edge still share it, and
/// the price is that a 1 px rule whose edges sit on halves inks one row
/// or two by parity (M91/T91.30). A widget that calls this for its thin
/// axis and paints the answer gets the same first pixel `Scaled` would
/// have given its leading edge, so it never newly overlaps what is before
/// it, and always the same count. Its trailing edge may then differ by
/// one device pixel from a neighbour that starts at the unsnapped one, so
/// **it is wrong for an axis a sibling abuts at the far end**: a long
/// axis keeps its edges.
///
/// The answer is logical because a widget paints in logical units and
/// `Scaled` multiplies afterwards; the product lands within a few ulps
/// of the whole pixel chosen here, never near a tie, so `Scaled`'s own
/// rounding returns exactly it. A painter with no `Scaled` in front of it
/// (the firmware's) is at scale 1.0 and gets whole pixels directly.
///
/// `scale` is the one layout ran at ([`crate::LayoutCx::scale`]); a
/// non-finite or non-positive one is read as 1.0. A non-finite or empty
/// span is returned as it came.
pub fn snap_extent(origin: f32, extent: f32, scale: f32) -> (f32, f32) {
    let k = if scale.is_finite() && scale > 0.0 { scale } else { 1.0 };
    if !(origin.is_finite() && extent.is_finite() && extent > 0.0) {
        return (origin, origin + extent);
    }
    let a = nearest(origin * k);
    let n = nearest(extent * k).max(1.0);
    (a / k, (a + n) / k)
}

impl Painter for Scaled<'_> {
    /// **Snapped to device pixels** — M40/T40.3. Each scaled edge rounds
    /// to the nearest whole pixel, and an axis whose two edges round
    /// together keeps one pixel.
    ///
    /// Without it a 1-logical-px divider at logical y = 22 and scale
    /// 1.25 became `27.5..28.75`, which the software `fill` covers
    /// `floor..ceil` — two whole rows where it now inks one — while the
    /// GPU ramped the same edges, so the backends disagreed on every
    /// hairline at every fractional scale (R9-F5; the ratios, before and
    /// after, are `docs/results-gpu.md` §2a). A whole-pixel edge is one
    /// both backends draw identically.
    ///
    /// **Edges, not origin and size**: two rects that share an edge still
    /// share it after rounding, with no gap row and no overlap row. The
    /// price is that a hairline is one or two pixels depending on where
    /// it sits at 1.5, which is what platform toolkits draw too.
    ///
    /// This is the plain-rect path. Rounded and stroked rects are snapped
    /// too, through `Scaled::snapped` (M57/A15): a bordered button's
    /// edge and a focus ring smeared across two rows at a fractional
    /// layout edge, and the SDF the backends share agrees on a snapped
    /// rect as well as on an exact one. A gradient is snapped the same
    /// way, since it is a background drawn beside a snapped border
    /// (M91/T91.30). A text run's origin goes to the grid and its size
    /// is kept. **All of them round by `nearest`**, so a rect and a
    /// rounded rect sharing a `.5` edge still share it
    /// (`crates/fulgurite-shell/tests/pixel_snap.rs`). Lines, shadows,
    /// images and glass keep their exact geometry. An empty or
    /// non-finite rect is forwarded unsnapped, so snapping can never
    /// turn nothing into a pixel. Applies at 1.0 too, where a fractional
    /// *layout* edge over-inked by the same mechanism
    /// (`crates/fulgurite-shell/tests/fractional_ink.rs`;
    /// the kill rule and its cost are `docs/results-gpu.md` §2a).
    fn rect(&mut self, rect: Rect, color: Color) {
        let r = self.snapped(rect);
        self.inner.rect(r, color);
    }
    /// The one text body: `text` and `text_weighted` arrive here through
    /// their provided forwards (M80/T80.1), so every run is
    /// rounded by it. `line_height` is a ratio and is forwarded unscaled,
    /// and so is the look, whose alignment the placer applies in the scaled
    /// rect (M63/T63.3) and whose decoration it places there (M64/T64.12).
    fn text_run(&mut self, rect: Rect, s: &str, size: f32, weight: f32, line_height: u8, look: TextLook, color: Color) {
        // The run's *origin* on the grid, its size kept: a glyph run
        // starting on a half pixel is rasterised soft (M57/A15).
        let r = self.r(rect);
        let (dx, dy) = (nearest(r[0]) - r[0], nearest(r[1]) - r[1]);
        let r = [r[0] + dx, r[1] + dy, r[2] + dx, r[3] + dy];
        let size = size * self.scale;
        self.inner.text_run(r, s, size, weight, line_height, look, color);
    }
    fn rounded_rect(&mut self, rect: Rect, color: Color, radius: f32) {
        let r = self.snapped(rect);
        let radius = radius * self.scale;
        self.inner.rounded_rect(r, color, radius);
    }
    fn stroked_rect(&mut self, rect: Rect, color: Color, radius: f32, width: f32) {
        let r = self.snapped(rect);
        // The width scales too. A border that kept its logical width on a
        // 2x display would be half as thick as everything around it.
        self.inner.stroked_rect(r, color, radius * self.scale, width * self.scale);
    }
    fn shadow(&mut self, rect: Rect, radius: f32, spread: f32, offset: Option<Point>, color: Color) {
        let r = self.r(rect);
        let (radius, spread) = (radius * self.scale, spread * self.scale);
        // The offset is a length and scales; the drop is left to the list,
        // which drops from the spread scaled here, as it always did.
        let k = self.scale;
        let offset = offset.map(|o| Point { x: o.x * k, y: o.y * k });
        self.inner.shadow(r, radius, spread, offset, color);
    }
    fn line(&mut self, a: Point, b: Point, width: f32, color: Color) {
        let k = self.scale;
        let p = |q: Point| Point { x: q.x * k, y: q.y * k };
        self.inner.line(p(a), p(b), width * k, color);
    }
    fn gradient(&mut self, rect: Rect, stops: Stops, shape: GradShape, corner: f32) {
        // Snapped like the border and background beside it (M91/T91.30,
        // R-core-style-2): a square gradient filled `floor..ceil` at full
        // alpha, one row outside its snapped border at a `.5` edge.
        let r = self.snapped(rect);
        // The shape is not scaled: it is relative to the rect (an angle,
        // or fractions of it). Only the corner is a length (M82/T82.2).
        self.inner.gradient(r, stops, shape, corner * self.scale);
    }
    fn image(&mut self, rect: Rect, id: ImageId, tint: Color, frame: u32) {
        let r = self.r(rect);
        self.inner.image(r, id, tint, frame);
    }
    /// `rect`, `radius` and `blur` are lengths and scale; `tint` is a
    /// colour and does not.
    ///
    /// Getting `blur` wrong here is invisible at scale 1.0 — every test
    /// and every non-HiDPI desktop — and gives a half-strength blur on a
    /// 2x display. That is the shape of bug this whole wrapper exists to
    /// prevent, so it is spelled out field by field.
    fn glass(&mut self, rect: Rect, radius: f32, material: Material) {
        let r = self.r(rect);
        // `blur`, `rim`, `refraction` and the morph offset are lengths
        // and scale; `tint` is a colour, `specular`, `saturation`,
        // `dispersion` and `adapt` are unitless strengths and `light` is
        // an angle, and none of those do.
        //
        // **The rest pattern fails open for a length**, which is why the
        // morph offset is named here and every unitless field M22 added
        // is not: `..material` silently does the right thing for a
        // fraction and the wrong thing for a distance, and the symptom
        // is a second blob that sits at the correct place at 1x and
        // half-way there at 2x.
        let q = |v: i16| {
            let scaled = v as f32 * self.scale;
            // Saturating, because the offset's range is finite and a
            // wrapped one would put the blob on the opposite side.
            scaled.clamp(i16::MIN as f32, i16::MAX as f32) as i16
        };
        let m = Material {
            blur: material.blur * self.scale,
            rim: material.rim * self.scale,
            refraction: material.refraction * self.scale,
            morph_x: q(material.morph_x),
            morph_y: q(material.morph_y),
            ..material
        };
        self.inner.glass(r, radius * self.scale, m);
    }
    fn push_clip(&mut self, rect: Rect) {
        let r = self.r(rect);
        self.inner.push_clip(r);
    }
    fn pop_clip(&mut self) {
        self.inner.pop_clip();
    }
    fn defer(&mut self, i: u32, fade: u8) -> bool {
        self.inner.defer(i, fade)
    }
    fn in_arena(&mut self, at: Option<(u32, u64)>) {
        self.inner.in_arena(at);
    }
    /// Back to **logical** units. Everything above the renderer is
    /// logical, so a container culling against this must be handed the
    /// same coordinate system its `NodeState` is in — dividing here is
    /// the mirror of the multiplication every other method does.
    fn clip_bounds(&self) -> Option<Rect> {
        let k = self.scale;
        self.inner.clip_bounds().map(|r| [r[0] / k, r[1] / k, r[2] / k, r[3] / k])
    }
    /// Forwarded: a table entry is resolution-free, and the gradient it
    /// becomes is scaled by [`Scaled::gradient`] like any other.
    fn fills(&self) -> &[crate::style::Fill] {
        self.inner.fills()
    }
    /// `xf` is **pre-multiplied** by the scale — the scale applied after
    /// the path's own transform — and `width` scales with it (M82/T82.5).
    /// Forwarding `xf` unscaled would draw every path at its logical size
    /// on a 2x display (`fulgurite-shell/tests/path_damage.rs`).
    fn path(&mut self, els: &[PathEl], xf: Affine, paint: PathPaint) {
        let k = self.scale;
        let xf = [xf[0] * k, xf[1] * k, xf[2] * k, xf[3] * k, xf[4] * k, xf[5] * k];
        self.inner.path(els, xf, PathPaint { width: paint.width * k, ..paint });
    }
    /// The rect scales; the uniform bytes are forwarded untouched
    /// (M83/T83.3) — they are the shader's own data, and the shader is
    /// handed the scale in its frame block. Overridden because the
    /// provided body would forward a clip, not the bracket.
    #[cfg(feature = "shader")]
    fn shader(&mut self, rect: Rect, id: ShaderId, uniforms: &[u8]) {
        let r = self.r(rect);
        self.inner.shader(r, id, uniforms);
    }
    #[cfg(feature = "shader")]
    fn shader_end(&mut self) {
        self.inner.shader_end();
    }
}

/// `a × b / 255`, rounded to nearest — two alphas multiplied, in `u8`
/// (M63/T63.4). `255` is the identity and `0` absorbs, so an opaque
/// subtree under [`Faded`] is never changed by rounding.
#[inline]
pub const fn mul_alpha(a: u8, b: u8) -> u8 {
    ((a as u16 * b as u16 + 127) / 255) as u8
}

/// Two **fades** (255 minus an alpha, [`crate::style::Opacity`]'s stored
/// form) composed: the fade of one inside the other, so a child at 0.5
/// inside a parent at 0.5 paints at alpha `mul_alpha(128, 128)` = 64 —
/// M63/T63.4. `0` (opaque) is the identity on either side.
#[inline]
pub const fn compose_fades(outer: u8, inner: u8) -> u8 {
    255 - mul_alpha(255 - outer, 255 - inner)
}

/// **A subtree's opacity**: a [`Painter`] that multiplies the alpha of
/// every colour it is handed by its own and forwards — M63/T63.4
/// (`docs/plan-style-capabilities.md` §2.1 and T63.4's design record).
///
/// Pushed by a node's **parent**, at the call that paints the node, through
/// [`crate::ops::paint_child`], where the build applies an opacity (the
/// core's opt-in `opacity` feature, [`crate::ops::HONOURS_OPACITY`]): a
/// node whose resolved fade is not 0 is painted through one of these, so everything its subtree draws — the
/// node's own background and every colour a widget picks in its own paint,
/// a knob, a tick, a path — arrives faded. A faded node inside a faded
/// node is a wrapper around a wrapper, and the alphas multiply.
///
/// **It is not a layer.** Overlapping commands inside one faded subtree
/// each blend at the reduced alpha, so a label at 0.5 over its card at 0.5
/// shows 0.5 label + 0.25 card + 0.25 backdrop where CSS's layer shows 0.5
/// label + 0.5 backdrop (§2.1's known difference, pinned by
/// `crates/fulgurite/tests/opacity.rs`). A true layer is deferred to a
/// milestone of its own (`docs/plan-lss-parity.md` §4, Q1).
///
/// Per command kind: `rect`, `rounded_rect`, `stroked_rect`, text, `shadow`
/// and `line` multiply their colour's alpha; `path` its fill and its stroke;
/// `gradient` every stop (so a fill table entry, which [`crate::ops::fill`]
/// paints as a gradient, fades with it); `image` its tint's alpha, which
/// both renderers multiply into each texel. **Two pass through unchanged,
/// and that is the documented limit**: [`Painter::glass`], which samples
/// what lies under it, so scaling its tint or its strengths would draw
/// neither the panel nor the backdrop at the alpha asked for; and the
/// `Painter::shader` bracket (behind `shader`), whose program is opaque bytes, so a GPU
/// runs it unfaded — while the fallback painted inside the bracket is
/// ordinary commands and fades. A deferral ([`Painter::defer`]) carries the
/// composed fade to the overlay phase, which repaints the deferred node
/// through a wrapper of its own.
///
/// It sits **above** `Deferring`, [`Scaled`] and `Recording`, so all of
/// them, and every renderer, see the faded colour and nothing keys on
/// opacity: retention signs what it is handed.
///
/// Overrides 18 of the trait's 20 methods; `text` and `text_weighted`
/// reach [`Painter::text_run`] through their provided bodies, which fade. `tests/overlay.rs` (`faded_changes_only_the_alpha_of_every_command`) compares a faded list with an unfaded one
/// command by command — kind and geometry equal, only the alpha changed —
/// so a provided method left inherited fails by kind.
pub struct Faded<'a> {
    inner: &'a mut dyn Painter,
    alpha: u8,
}

impl<'a> Faded<'a> {
    /// Wrap `inner`, painting at `255 - fade` of every colour's alpha.
    pub fn new(inner: &'a mut dyn Painter, fade: u8) -> Self {
        Faded { inner, alpha: 255 - fade }
    }

    #[inline]
    fn c(&self, c: Color) -> Color {
        Color(c.0, c.1, c.2, mul_alpha(c.3, self.alpha))
    }
}

impl Painter for Faded<'_> {
    #[cfg(feature = "observe")]
    fn elides_children(&self) -> bool {
        self.inner.elides_children()
    }
    fn rect(&mut self, rect: Rect, color: Color) {
        let c = self.c(color);
        self.inner.rect(rect, c);
    }
    fn text_run(&mut self, rect: Rect, s: &str, size: f32, weight: f32, line_height: u8, look: TextLook, color: Color) {
        let c = self.c(color);
        self.inner.text_run(rect, s, size, weight, line_height, look, c);
    }
    fn rounded_rect(&mut self, rect: Rect, color: Color, radius: f32) {
        let c = self.c(color);
        self.inner.rounded_rect(rect, c, radius);
    }
    fn shadow(&mut self, rect: Rect, radius: f32, spread: f32, offset: Option<Point>, color: Color) {
        let c = self.c(color);
        self.inner.shadow(rect, radius, spread, offset, c);
    }
    fn stroked_rect(&mut self, rect: Rect, color: Color, radius: f32, width: f32) {
        let c = self.c(color);
        self.inner.stroked_rect(rect, c, radius, width);
    }
    fn line(&mut self, a: Point, b: Point, width: f32, color: Color) {
        let c = self.c(color);
        self.inner.line(a, b, width, c);
    }
    fn gradient(&mut self, rect: Rect, stops: Stops, shape: GradShape, corner: f32) {
        let mut s = stops;
        for c in s.color.iter_mut() {
            *c = self.c(*c);
        }
        self.inner.gradient(rect, s, shape, corner);
    }
    fn image(&mut self, rect: Rect, id: ImageId, tint: Color, frame: u32) {
        let t = self.c(tint);
        self.inner.image(rect, id, t, frame);
    }
    /// **Forwarded unchanged**: a backdrop filter is not a colour (see the
    /// type's rustdoc). Overridden all the same, because the provided body
    /// would turn the panel into a `rounded_rect` on this wrapper.
    fn glass(&mut self, rect: Rect, radius: f32, material: Material) {
        self.inner.glass(rect, radius, material);
    }
    fn push_clip(&mut self, rect: Rect) {
        self.inner.push_clip(rect);
    }
    fn pop_clip(&mut self) {
        self.inner.pop_clip();
    }
    fn fills(&self) -> &[crate::style::Fill] {
        self.inner.fills()
    }
    fn path(&mut self, els: &[PathEl], xf: Affine, paint: PathPaint) {
        let p = PathPaint { fill: self.c(paint.fill), stroke: self.c(paint.stroke), width: paint.width };
        self.inner.path(els, xf, p);
    }
    /// **Forwarded unchanged**: the program's output is not faded on the
    /// GPU (see the type's rustdoc); the fallback inside the bracket is.
    #[cfg(feature = "shader")]
    fn shader(&mut self, rect: Rect, id: ShaderId, uniforms: &[u8]) {
        self.inner.shader(rect, id, uniforms);
    }
    #[cfg(feature = "shader")]
    fn shader_end(&mut self) {
        self.inner.shader_end();
    }
    fn clip_bounds(&self) -> Option<Rect> {
        self.inner.clip_bounds()
    }
    /// The deferral carries **this wrapper's fade composed with the one it
    /// was handed**, so the overlay phase repaints the node as faded as it
    /// would have painted inline.
    fn defer(&mut self, i: u32, fade: u8) -> bool {
        self.inner.defer(i, compose_fades(255 - self.alpha, fade))
    }
    fn in_arena(&mut self, at: Option<(u32, u64)>) {
        self.inner.in_arena(at);
    }
}

/// Collecting into a list is *one* implementation of [`Painter`], not
/// the definition of painting.
#[cfg(feature = "alloc")]
impl Painter for DisplayList {
    fn rect(&mut self, rect: Rect, color: Color) {
        DisplayList::rect(self, rect, color)
    }
    #[cfg(feature = "observe")]
    fn elides_children(&self) -> bool {
        self.elide_children
    }
    fn text_run(&mut self, rect: Rect, s: &str, size: f32, weight: f32, line_height: u8, look: TextLook, color: Color) {
        DisplayList::text_run(self, rect, s, size, weight, line_height, look, color)
    }
    fn rounded_rect(&mut self, rect: Rect, color: Color, radius: f32) {
        DisplayList::rounded_rect(self, rect, color, radius)
    }
    fn stroked_rect(&mut self, rect: Rect, color: Color, radius: f32, width: f32) {
        DisplayList::stroked_rect(self, rect, color, radius, width)
    }
    fn shadow(&mut self, rect: Rect, radius: f32, spread: f32, offset: Option<Point>, color: Color) {
        DisplayList::shadow(self, rect, radius, spread, offset, color)
    }
    fn line(&mut self, a: Point, b: Point, width: f32, color: Color) {
        DisplayList::line(self, a, b, width, color)
    }
    fn gradient(&mut self, rect: Rect, stops: Stops, shape: GradShape, corner: f32) {
        DisplayList::gradient(self, rect, stops, shape, corner)
    }
    fn image(&mut self, rect: Rect, id: ImageId, tint: Color, frame: u32) {
        DisplayList::image(self, rect, id, tint, frame)
    }
    fn glass(&mut self, rect: Rect, radius: f32, material: Material) {
        DisplayList::glass(self, rect, radius, material)
    }
    fn push_clip(&mut self, rect: Rect) {
        DisplayList::push_clip(self, rect)
    }
    fn pop_clip(&mut self) {
        DisplayList::pop_clip(self)
    }
    fn clip_bounds(&self) -> Option<Rect> {
        self.bounds
    }
    fn fills(&self) -> &[crate::style::Fill] {
        &self.fills
    }
    fn path(&mut self, els: &[PathEl], xf: Affine, paint: PathPaint) {
        DisplayList::path(self, els, xf, paint)
    }
    #[cfg(feature = "shader")]
    fn shader(&mut self, rect: Rect, id: ShaderId, uniforms: &[u8]) {
        DisplayList::shader(self, rect, id, uniforms)
    }
    #[cfg(feature = "shader")]
    fn shader_end(&mut self) {
        DisplayList::shader_end(self)
    }
}
