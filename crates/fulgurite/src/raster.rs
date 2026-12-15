//! **The scalar kernels a software rasteriser is made of** — M92/T92.41
//! (`docs/seams-decision.md` §6).
//!
//! Two rasterisers draw this framework's commands into pixels: the
//! shell's `Canvas`, a retained RGBA8 frame on a desktop, and the device
//! canvas (`fulgurite-device`), a painter into a band of rows a firmware
//! lends. They differ in shape and share their arithmetic, which is this
//! module: which pixels a rect covers, how a clip stack cuts it, the
//! distance to a rounded box and its coverage, and the integer blend.
//! Each was a private function of the shell's canvas until the device
//! canvas needed the same answers below `std`.
//!
//! **What is not here** is every loop over a row. A row kernel is written
//! for one pixel format (the desktop's wide RGBA stores, a panel's
//! RGB565) and stays with its rasteriser.
//!
//! **Generic over the three functions that need `std`.** `f32::floor`,
//! `ceil` and `sqrt` are not in `core`, so a kernel that needs one takes
//! a [`Math`]: the shell's is the standard library's, the device's is
//! [`Soft`], this crate's own [`num`](crate::num). `floor` and `ceil` are
//! selections and agree exactly. **`sqrt` need not**: `num::sqrt` is an
//! approximation, so the two rasterisers could round a coverage to
//! different bytes at an antialiased edge, by a level: on 7 of 30,000
//! random commands (`fulgurite-device`'s parity test), and on none of this
//! module's corner pixels. A decision with a hard step takes
//! [`Math::sqrt_rounded`] instead, `f32::sqrt`'s answer to the bit, so it
//! cannot fall on two sides of a tie (M94d, R-h-close-51). The device
//! canvas takes `Soft` on the host too, so a host test sees a device's
//! pixels to the byte whatever the root does.
//!
//! Every function is `#[inline]`: a rasteriser calls them per pixel from
//! another crate, and a call left out of line there is what
//! `docs/results-wide-stores.md` measured at 5.6 times a loop's cost.

use crate::display::{Cmd, Color, Rect};

/// The three functions a kernel needs that `core` does not have.
pub trait Math {
    fn floor(x: f32) -> f32;
    fn ceil(x: f32) -> f32;
    fn sqrt(x: f32) -> f32;
    /// The root rounded as IEEE 754 rounds it: `f32::sqrt`'s answer to
    /// the bit. For a decision with a hard step in it, where [`Math::sqrt`]
    /// being an ulp off puts a tie on the other side
    /// ([`shadow_alpha`], M94d, R-h-close-51). **Required**, as the other
    /// three are: a provided body answering `sqrt` would be wrong for
    /// exactly the implementation that needs this.
    fn sqrt_rounded(x: f32) -> f32;
}

/// [`Math`] from this crate's [`num`](crate::num): what a rasteriser
/// without `std` computes with.
#[derive(Clone, Copy, Debug, Default)]
pub struct Soft;

impl Math for Soft {
    #[inline]
    fn floor(x: f32) -> f32 {
        crate::num::floor(x)
    }
    #[inline]
    fn ceil(x: f32) -> f32 {
        crate::num::ceil(x)
    }
    #[inline]
    fn sqrt(x: f32) -> f32 {
        crate::num::sqrt(x)
    }
    #[inline]
    fn sqrt_rounded(x: f32) -> f32 {
        crate::num::sqrt_rounded(x)
    }
}

/// **Which pixels an extent covers**: `floor(lo)..ceil(hi)`, so a pixel
/// the edge touches at all is the command's. One rule for every command
/// and for a clear, which is what makes a partial redraw equal a full one
/// when a damage region's edge is fractional (the shell's `software`
/// module, "Which pixels a command covers").
#[inline]
pub fn cover<M: Math>(lo: f32, hi: f32) -> (i64, i64) {
    (M::floor(lo) as i64, M::ceil(hi) as i64)
}

/// **Whether a list raster skips `c` under `clip`**: a drawing command
/// whose ink ([`crate::display::cmd_ink`]) misses the clip, or that holds a
/// non-finite value ([`Cmd::refused`], M98/T98.33, Q11). A bracket (a clip,
/// a shader's) is never skipped: it opens or closes a scope.
///
/// **Culled before it is refused** (M101/T101.8,
/// `docs/results-measured-regressions.md`). Refusing every command first
/// checked every float of every command on every frame, 6,000 commands for
/// a 3,000-row list whose damaged frame draws a handful, which was M98's
/// +8% on the frame arm's `+render (damage)`. A command outside the clip
/// draws nothing either way, and [`clipped`] refuses a non-finite rect on
/// entry, so the order changes no pixel: what is drawn is still only what
/// is finite. The ink is each arm's own cull rect, so this skips nothing an
/// arm would draw.
#[inline]
pub fn skips(c: &Cmd, clip: &[Rect]) -> bool {
    match c {
        Cmd::PushClip { .. } | Cmd::PopClip => false,
        #[cfg(feature = "shader")]
        Cmd::Shader { .. } | Cmd::ShaderEnd => false,
        _ => match crate::display::cmd_ink(c) {
            Some(ink) if clipped(ink, clip).is_none() => true,
            _ => c.refused(),
        },
    }
}

/// Intersect a rect with every clip on the stack; `None` if nothing
/// survives, or the rect is empty or not finite.
///
/// Non-finite input is refused on entry: `f32::max` and `min` return the
/// operand that is not NaN, so a NaN coordinate would otherwise be
/// replaced by the clip's bound and fill the whole scope.
#[inline]
pub fn clipped(rect: Rect, stack: &[Rect]) -> Option<Rect> {
    if !rect.iter().all(|v| v.is_finite()) || rect[0] >= rect[2] || rect[1] >= rect[3] {
        return None;
    }
    let mut r = rect;
    for c in stack {
        r = [r[0].max(c[0]), r[1].max(c[1]), r[2].min(c[2]), r[3].min(c[3])];
        if r[0] >= r[2] || r[1] >= r[3] {
            return None;
        }
    }
    Some(r)
}

/// Source-over for one 8-bit channel: `src` at `alpha`/255 over `dst`.
/// Truncating, as the shell's canvas has always blended; an `alpha` of
/// 255 is `src` exactly and 0 is `dst`.
#[inline]
pub fn blend8(src: u8, dst: u8, alpha: u8) -> u8 {
    let a = alpha as u32;
    ((src as u32 * a + dst as u32 * (255 - a)) / 255) as u8
}

/// A colour's alpha under a coverage mask: a glyph's or an edge's.
#[inline]
pub fn alpha_cov(alpha: u8, cov: u8) -> u8 {
    (alpha as u32 * cov as u32 / 255) as u8
}

/// `c` with its alpha under `cov`.
#[inline]
pub fn under(c: Color, cov: u8) -> Color {
    Color(c.0, c.1, c.2, alpha_cov(c.3, cov))
}

/// Signed distance to a rounded box (Quilez): negative inside.
///
/// Transcribed from the GPU renderer's `sd_round_box`, deliberately, so a
/// border's curve comes from one expression on every backend. Correct at
/// a `rad` of 0, which the distance-past-the-corner form
/// ([`corner_cov`]) is not.
#[inline]
pub fn sd_round_box<M: Math>(px: f32, py: f32, r: Rect, rad: f32) -> f32 {
    let (cx, cy) = ((r[0] + r[2]) * 0.5, (r[1] + r[3]) * 0.5);
    let (hx, hy) = ((r[2] - r[0]) * 0.5 - rad, (r[3] - r[1]) * 0.5 - rad);
    let qx = (px - cx).abs() - hx;
    let qy = (py - cy).abs() - hy;
    let out = M::sqrt(qx.max(0.0) * qx.max(0.0) + qy.max(0.0) * qy.max(0.0));
    out + qx.max(qy).min(0.0) - rad
}

/// Coverage of a rounded box at a pixel centre, 0..=1: half a pixel of
/// ramp either side of its edge. One function for the outer and the inner
/// curve of a border, which is what lets the ring be a subtraction.
#[inline]
pub fn rr_cov<M: Math>(px: f32, py: f32, r: Rect, rad: f32) -> f32 {
    (0.5 - sd_round_box::<M>(px, py, r, rad)).clamp(0.0, 1.0)
}

/// Coverage inside a corner square of a filled rounded rect: `dx` and
/// `dy` are how far the pixel centre is past the corner circle's centre
/// on each axis, never negative. Only for a `rad` above half a pixel; a
/// rasteriser fills a smaller one as a plain rect.
#[inline]
pub fn corner_cov<M: Math>(dx: f32, dy: f32, rad: f32) -> f32 {
    (rad + 0.5 - M::sqrt(dx * dx + dy * dy)).clamp(0.0, 1.0)
}

/// A drop shadow's alpha at one pixel: `qx` and `qy` are the pixel
/// centre's distances past the shadow's inset-by-`rad` rect on each axis,
/// `cqx` and `cqy` the same past its **caster's** (the shadow's rect moved
/// back by [`crate::display::Cmd::Shadow`]'s `offset`), `base` the shadow
/// colour's alpha. Full alpha inside the shadow's box and falling off as
/// the square of the distance across `spread` outside it; zero only where
/// the pixel lies more than one unit inside **both** boxes, where the
/// caster covers it and is painted over it next.
///
/// **Both, since M102/T102.9.** The skip asked the shadow's box alone, so
/// the band of a dropped shadow below its caster -- inside the shadow,
/// outside the card -- was painted by nothing: a two-pixel page-coloured
/// seam under every card (`docs/plan-gpu-fidelity.md`, M51 §6). The
/// caster's distance is computed only for a pixel the shadow's own would
/// have skipped, so a shadow's ring costs what it did.
#[inline]
#[allow(clippy::too_many_arguments)]
pub fn shadow_alpha<M: Math>(qx: f32, qy: f32, cqx: f32, cqy: f32, rad: f32, spread: f32, base: u8) -> u8 {
    let d = shadow_dist::<M>(qx, qy, rad);
    if d >= -1.0 || shadow_dist::<M>(cqx, cqy, rad) >= -1.0 {
        let t = 1.0 - (d / spread).clamp(0.0, 1.0);
        (base as f32 * t * t) as u8
    } else {
        0
    }
}

/// The signed distance [`shadow_alpha`] tests, from a pixel's distances
/// past a rounded rect's inset-by-`rad` rect.
#[inline]
pub fn shadow_dist<M: Math>(qx: f32, qy: f32, rad: f32) -> f32 {
    let (ax, ay) = (qx.max(0.0), qy.max(0.0));
    // Signed distance to a rounded rect (Quilez), through the root rounded
    // as IEEE rounds it (M94d, R-h-close-51). Past one unit inside the
    // shape the shadow is nothing, and short of it nearly full alpha, so a
    // pixel centre on that line flips a whole row: through `M::sqrt` the
    // desktop's root (`f32::sqrt`) and a device's (`num::sqrt`, an
    // approximation) put an exact tie on opposite sides, and one canvas
    // drew a shadow row the other did not, 124 levels apart
    // (`fulgurite-device/tests/parity.rs`,
    // `random_single_commands_are_the_desktops_bytes`). On the desktop
    // `sqrt_rounded` is `f32::sqrt`, the code it ran before; every
    // root-free form of the test cost the desktop 3.6% to 5.6% of a
    // shadowed frame's instructions (`benches --bin raster_rows cards`).
    M::sqrt_rounded(ax * ax + ay * ay) + qx.max(qy).min(0.0) - rad
}

/// **The box a stroked segment inks** (M94d, R-h-close-52): its
/// endpoints' box grown by the half-width every rasteriser draws with,
/// `max(width / 2, 0.5)`. [`segment_cov`] feathers half a pixel past that
/// at pixel centres, and a pixel whose centre is within that feather
/// overlaps this box, so a region snapped outward to whole pixels and
/// meeting this box holds every pixel the line inks. A cull and a damage
/// rect at `width / 2` lost a sub-pixel line's feather: a partial redraw
/// dropped it, and a moved hairline left it on screen.
#[inline]
pub fn line_box(a: crate::desc::Point, b: crate::desc::Point, width: f32) -> [f32; 4] {
    let hw = line_half_width(width);
    [a.x.min(b.x) - hw, a.y.min(b.y) - hw, a.x.max(b.x) + hw, a.y.max(b.y) + hw]
}

/// The half-width a stroked segment is drawn with: a line under a pixel
/// wide is drawn a pixel wide, lighter by its coverage ([`line_box`]).
#[inline]
pub fn line_half_width(width: f32) -> f32 {
    (width / 2.0).max(0.5)
}

/// Coverage of a stroked segment `a`–`b` of half-width `hw` at a pixel
/// centre: the distance to the segment (not the infinite line, so a line
/// ends where it ends, with a round cap) under one pixel of feather.
#[inline]
pub fn segment_cov<M: Math>(px: f32, py: f32, a: crate::desc::Point, b: crate::desc::Point, hw: f32) -> f32 {
    let (dx, dy) = (b.x - a.x, b.y - a.y);
    let len2 = dx * dx + dy * dy;
    let t = if len2 > 0.0 { crate::num::clamp(((px - a.x) * dx + (py - a.y) * dy) / len2, 0.0, 1.0) } else { 0.0 };
    let (qx, qy) = (a.x + dx * t, a.y + dy * t);
    let d = M::sqrt((px - qx) * (px - qx) + (py - qy) * (py - qy));
    crate::num::clamp(hw + 0.5 - d, 0.0, 1.0)
}

/// **A clip with a non-finite edge is an empty one** — M98/T98.33
/// (R-m-shell-3, Q11). Every raster pushes its clips through this
/// ([`ClipStack::push`], and the GPU's own stack), and
/// `DisplayList::push_clip` records through it, so a scope is still opened
/// and closed (the list stays balanced) and admits nothing.
#[inline]
pub fn finite_clip(rect: Rect) -> Rect {
    if rect.iter().all(|v| v.is_finite()) {
        rect
    } else {
        [0.0; 4]
    }
}

/// **A shape's edges brought near what it inks** — R-m-close-7
/// (M98/T98.33's odd-value sweep). Every raster measures a pixel's
/// coverage from the shape's edges in `f32`, which is exact only near the
/// pixels it tests: an edge at 1e9 is a step of 64 px there, so a rect or
/// border reaching that far lost its far side on the GPU, and a border on
/// the canvas and a band inked the wrong rows. Each edge is clamped to
/// `bounds` (the shape clipped) plus `reach` (its corner radius and border
/// width) plus [`NEAR`] px; past `reach` and two pixels of antialiasing,
/// moving an edge changes no pixel inside `bounds`. The radius and the
/// border's width are taken from the shape before it is clamped.
///
/// **`NEAR` and not two pixels**, so an ordinary shape is not touched at
/// all: a band's `bounds` are its own rows, and clamping to them moved a
/// corner's arithmetic by an ulp per band, which broke "a frame does not
/// depend on the band" (`fulgurite-device/tests/parity.rs`) by one level on
/// 14 px. A shape reaching more than `NEAR` past what it inks is clamped,
/// and there an ulp is a ten-thousandth of a pixel.
#[inline]
pub fn near(shape: Rect, bounds: Rect, reach: f32) -> Rect {
    let m = reach + NEAR;
    [shape[0].max(bounds[0] - m), shape[1].max(bounds[1] - m), shape[2].min(bounds[2] + m), shape[3].min(bounds[3] + m)]
}

/// How far past what it inks a shape's edge may lie before [`near`]
/// clamps it.
pub const NEAR: f32 = 1024.0;

/// Slots in a rasteriser's clip stack: the damage band, plus eight scopes
/// from the list. One more slot past them holds every deeper scope,
/// intersected ([`ClipStack::push`]).
///
/// Slot 0 is the band and is never one of the eight. A `Repeat` inside a
/// `Popup` inside a `Card` is three; the widget catalogue painted whole
/// nests one (`fulgurite-shell/tests/deep_clip.rs` prints it). Nine
/// scopes from a list are exact on every path; past them a list-driven
/// pass stays exact ([`ClipStack::pop_in`]) and a streaming painter does
/// not (M100/T100.10: `fulgurite_device::STREAMING_CLIPS`).
pub const MAX_CLIPS: usize = 9;

/// The open clip scopes of a raster pass, at a fixed depth.
///
/// **A fixed stack, not a `Vec`**: a rasterised frame allocates nothing.
/// Past [`MAX_CLIPS`] scopes are not refused and not dropped: they are
/// folded into one more slot as their intersection, and counted, so a
/// pop closes a folded scope before a slotted one and the stack stays
/// balanced.
///
/// **A fold is not restored by [`ClipStack::pop`]**: closing one folded
/// scope while another stays open leaves the intersection of all of them,
/// so what is drawn after it, a sibling of the closed scope, is clipped to
/// the closed scope's rect too. That hides ink, a sibling drawing nothing
/// (M100/T100.10, R-o-critic-1: 64 px of 1,088 at ten scopes deep). A
/// pass that holds its display list closes a scope with
/// [`ClipStack::pop_in`], which re-derives the fold from the scopes still
/// open and is exact; a streaming painter has no list and keeps this
/// limit, which `fulgurite_device::fits_streaming` refuses at boot.
#[derive(Clone, Copy, Debug)]
pub struct ClipStack {
    /// Slots `0..n`, then, while `deep > 0`, the intersection of the
    /// deep scopes at index `n` (which is then `MAX_CLIPS`).
    stack: [Rect; MAX_CLIPS + 1],
    /// Slotted scopes. Never below 1: slot 0 is the damage band, which is
    /// not part of the list's own balance.
    n: usize,
    /// Scopes open past the slots, all folded into `stack[MAX_CLIPS]`.
    deep: usize,
    /// The fold before the latest folded push, and the `deep` it was
    /// taken at (M100/T100.10, K100.10): [`ClipStack::pop_in`] restores it
    /// when that scope closes, so a run of closed sibling scopes costs one
    /// step each and not a walk past every earlier sibling.
    below: Rect,
    below_deep: usize,
}

impl ClipStack {
    /// A stack whose slot 0, never popped, is `outer`.
    #[inline]
    pub fn new(outer: Rect) -> ClipStack {
        let mut stack = [[0.0; 4]; MAX_CLIPS + 1];
        stack[0] = outer;
        ClipStack { stack, n: 1, deep: 0, below: [0.0; 4], below_deep: 0 }
    }

    /// Open a scope. **A clip with a non-finite edge admits nothing**
    /// ([`finite_clip`], M98/T98.33, Q11): pushed as it came, `f32::max`
    /// and `min` replace a NaN edge with the enclosing bound, so a NaN clip
    /// admitted a guessed region.
    #[inline]
    pub fn push(&mut self, rect: Rect) {
        let rect = finite_clip(rect);
        if self.n < MAX_CLIPS {
            self.stack[self.n] = rect;
            self.n += 1;
        } else if self.deep == 0 {
            self.stack[MAX_CLIPS] = rect;
            self.deep = 1;
        } else {
            let d = self.stack[MAX_CLIPS];
            self.below = d;
            self.below_deep = self.deep;
            self.stack[MAX_CLIPS] = [d[0].max(rect[0]), d[1].max(rect[1]), d[2].min(rect[2]), d[3].min(rect[3])];
            self.deep += 1;
        }
    }

    /// Closes the innermost scope: a deep one first, then a slotted one,
    /// and never slot 0.
    #[inline]
    pub fn pop(&mut self) {
        if self.deep > 0 {
            self.deep -= 1;
        } else if self.n > 1 {
            self.n -= 1;
        }
    }

    #[inline]
    pub fn as_slice(&self) -> &[Rect] {
        &self.stack[..self.n + usize::from(self.deep > 0)]
    }

    /// **Closes the innermost scope exactly** — M100/T100.10
    /// (R-o-critic-1, Q1 (a)): [`ClipStack::pop`], and when it closed a
    /// folded scope with others still folded, the fold re-derived as the
    /// intersection of the scopes still open past the slots. `cmds` is
    /// the pass's list and `at` the index of the closing command; the
    /// open scopes are found by walking back from it, a closed scope's
    /// commands skipped by their balance, unless the closed scope is the
    /// latest folded push, whose fold before it is kept: so N closed
    /// sibling scopes cost N steps, and only closing two folded levels in
    /// a row walks (K100.10, `docs/results-costs-m100.md`). Allocates
    /// nothing.
    ///
    /// A list-driven pass (the canvas raster and its text pass, a band
    /// rendering a list) calls this; a streaming painter cannot.
    #[inline]
    pub fn pop_in(&mut self, cmds: &[crate::display::Cmd], at: usize) {
        let refold = self.deep > 1;
        self.pop();
        if refold {
            self.stack[MAX_CLIPS] =
                if self.deep == self.below_deep { self.below } else { open_fold(cmds, at, self.deep) };
        }
    }

    /// This stack with `rect` as one more scope, by value: a text run's
    /// own rect. Never refused for depth: the extra slot is the copy's,
    /// so a run nine clips deep is still held to its rect.
    #[inline]
    pub fn with(&self, rect: Rect) -> RunClip {
        let mut stack = [[0.0; 4]; MAX_CLIPS + 2];
        let s = self.as_slice();
        stack[..s.len()].copy_from_slice(s);
        stack[s.len()] = rect;
        RunClip { stack, n: s.len() + 1 }
    }
}

/// The intersection of the innermost `need` scopes open at `cmds[at]`
/// ([`ClipStack::pop_in`]).
fn open_fold(cmds: &[crate::display::Cmd], at: usize, need: usize) -> Rect {
    use crate::display::Cmd;
    let mut fold = [f32::NEG_INFINITY, f32::NEG_INFINITY, f32::INFINITY, f32::INFINITY];
    // The scope `cmds[at]` closes is the first open one met: count it closed.
    let (mut closed, mut left) = (1usize, need);
    for c in cmds[..at.min(cmds.len())].iter().rev() {
        let open = match c {
            Cmd::PushClip { rect } => Some(*rect),
            #[cfg(feature = "shader")]
            Cmd::Shader { rect, .. } => Some(*rect),
            Cmd::PopClip => None,
            #[cfg(feature = "shader")]
            Cmd::ShaderEnd => None,
            _ => continue,
        };
        match open {
            None => closed += 1,
            Some(_) if closed > 0 => closed -= 1,
            Some(r) => {
                let r = finite_clip(r);
                fold = [fold[0].max(r[0]), fold[1].max(r[1]), fold[2].min(r[2]), fold[3].min(r[3])];
                left -= 1;
                if left == 0 {
                    break;
                }
            }
        }
    }
    fold
}

/// [`ClipStack::with`]'s answer: the stack and one run's rect.
#[derive(Clone, Copy, Debug)]
pub struct RunClip {
    stack: [Rect; MAX_CLIPS + 2],
    n: usize,
}

impl RunClip {
    #[inline]
    pub fn as_slice(&self) -> &[Rect] {
        &self.stack[..self.n]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Std;
    impl Math for Std {
        fn floor(x: f32) -> f32 {
            x.floor()
        }
        fn ceil(x: f32) -> f32 {
            x.ceil()
        }
        fn sqrt(x: f32) -> f32 {
            x.sqrt()
        }
        fn sqrt_rounded(x: f32) -> f32 {
            x.sqrt()
        }
    }

    /// **`Soft` covers the pixels the standard library's functions
    /// cover.** Every sixteenth from -40 to 40 and the values either side
    /// of each: `floor` and `ceil` are selections, so the answer is exact.
    /// *Injection:* `Soft::ceil` answers `floor(x) + 1.0`: the 81 whole
    /// values cover one pixel too many.
    #[test]
    fn soft_covers_what_std_covers() {
        let (mut checked, mut wrong) = (0, 0);
        for i in -640..=640 {
            let x = i as f32 / 16.0;
            for x in [x, f32::from_bits(x.to_bits().wrapping_sub(1)), f32::from_bits(x.to_bits() + 1)] {
                if !x.is_finite() {
                    continue;
                }
                checked += 1;
                wrong += usize::from(cover::<Soft>(x, x) != cover::<Std>(x, x));
            }
        }
        std::println!("cover: {checked} values, {wrong} differ between `Soft` and std (bound 0)");
        assert!(checked > 3000, "setup: only {checked} values were tried");
        assert_eq!(wrong, 0, "`Soft` covers other pixels than the standard library's functions");
    }

    /// **`Soft`'s corner is the standard library's**, in levels of 8-bit
    /// coverage, over every pixel of the corner squares of radii 1 to
    /// 64: the quantity the two rasterisers' parity rests on. The core's
    /// square root is an approximation and the two could round a
    /// coverage to different bytes; over these 93,664 pixels they never
    /// do, so the bound is the measurement, 0. *Injection:* `Soft::sqrt`
    /// answers half the root: 21,077 pixels differ, by up to 255 levels.
    #[test]
    fn soft_corners_are_stds() {
        let (mut worst, mut differ, mut n) = (0i32, 0u32, 0u32);
        for rad in 1..=64 {
            let rad = rad as f32;
            for y in 0..rad as i32 + 1 {
                for x in 0..rad as i32 + 1 {
                    let (dx, dy) = (rad - (x as f32 + 0.5), rad - (y as f32 + 0.5));
                    let (dx, dy) = (dx.max(0.0), dy.max(0.0));
                    let a = (corner_cov::<Soft>(dx, dy, rad) * 255.0) as u8 as i32;
                    let b = (corner_cov::<Std>(dx, dy, rad) * 255.0) as u8 as i32;
                    n += 1;
                    differ += u32::from(a != b);
                    worst = worst.max((a - b).abs());
                }
            }
        }
        std::println!("corner coverage: {n} pixels, {differ} differ between `Soft` and std (bound 0), by at most {worst} level(s) of 255");
        assert!(n > 80_000, "setup: only {n} pixels were tried");
        assert_eq!((differ, worst), (0, 0), "the core's square root moves a corner's coverage");
    }

    #[test]
    fn a_blend_at_the_ends_is_exact() {
        for v in [0u8, 1, 127, 254, 255] {
            for d in [0u8, 9, 255] {
                assert_eq!(blend8(v, d, 255), v);
                assert_eq!(blend8(v, d, 0), d);
            }
        }
        assert_eq!(alpha_cov(255, 200), 200);
        assert_eq!(alpha_cov(128, 255), 128);
        assert_eq!(clipped([0.0, 0.0, 10.0, 10.0], &[[2.0, 3.0, 5.0, 20.0]]), Some([2.0, 3.0, 5.0, 10.0]));
        assert_eq!(clipped([f32::NAN, 0.0, 10.0, 10.0], &[[2.0, 3.0, 5.0, 20.0]]), None);
        assert_eq!(clipped([0.0, 0.0, 1.0, 1.0], &[[2.0, 3.0, 5.0, 20.0]]), None);
    }

    /// **`pop_in` is exact on any nest** — M100/T100.10 (R-o-critic-1):
    /// 2,000 seeded sequences of up to 400 pushes and pops, up to 24
    /// deep, each with the list it would be on. After every command the
    /// stack's slice admits what the open scopes' exact intersection
    /// admits, compared on that intersection. Both of `pop_in`'s answers
    /// run: the kept fold (a closed sibling) and the walk (two folded
    /// levels closed in a row), and each is counted and must be reached.
    #[cfg(feature = "alloc")]
    #[test]
    fn pop_in_matches_the_open_scopes_exact_intersection() {
        use crate::display::Cmd;
        let outer = [0.0, 0.0, 1000.0, 1000.0];
        let meet = |a: Rect, b: Rect| [a[0].max(b[0]), a[1].max(b[1]), a[2].min(b[2]), a[3].min(b[3])];
        let mut seed = 0x9e37_79b9_7f4a_7c15u64;
        let mut next = move || {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            seed
        };
        let (mut kept, mut walked, mut checks) = (0usize, 0usize, 0usize);
        for _ in 0..2000 {
            let mut cmds: alloc::vec::Vec<Cmd> = alloc::vec::Vec::new();
            let mut open: alloc::vec::Vec<Rect> = alloc::vec::Vec::new();
            let mut st = ClipStack::new(outer);
            for _ in 0..400 {
                let r = next();
                if open.len() < 24 && (open.is_empty() || r % 100 < 52) {
                    let x = (r >> 8) as f32 % 400.0;
                    let y = (r >> 20) as f32 % 400.0;
                    let rect = [x, y, x + 200.0 + (r >> 32) as f32 % 500.0, y + 200.0 + (r >> 44) as f32 % 500.0];
                    cmds.push(Cmd::PushClip { rect });
                    open.push(rect);
                    st.push(rect);
                } else {
                    cmds.push(Cmd::PopClip);
                    open.pop();
                    let before = (st.deep, st.below_deep);
                    st.pop_in(&cmds, cmds.len() - 1);
                    if before.0 > 1 {
                        if st.deep == before.1 {
                            kept += 1;
                        } else {
                            walked += 1;
                        }
                    }
                }
                let exact = open.iter().fold(outer, |a, &b| meet(a, b));
                let have = st.as_slice().iter().fold([f32::NEG_INFINITY, f32::NEG_INFINITY, f32::INFINITY, f32::INFINITY], |a, &b| meet(a, b));
                let empty = |r: Rect| r[0] >= r[2] || r[1] >= r[3];
                assert!(have == exact || (empty(have) && empty(exact)), "after {:?}: stack admits {have:?}, the open scopes {exact:?}", cmds.last());
                checks += 1;
            }
        }
        std::println!("pop_in: {checks} checks, {kept} folded pops restored from the kept fold, {walked} walked");
        assert!(kept > 100 && walked > 100, "setup: kept {kept}, walked {walked}: a branch was not reached");
    }
}
