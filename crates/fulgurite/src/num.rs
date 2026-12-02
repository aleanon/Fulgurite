//! `floor` and `ceil` without `std`.
//!
//! Two operations at four call sites (`cx.rs`, `repeat.rs`) are the
//! whole of this core's dependence on std's float math — `.abs()`,
//! `.min()` and `.max()` are already in `core`. Four calls do not
//! justify a `libm` dependency, so M13 supplies them here
//! (`docs/plan-embedded.md` T13.2).
//!
//! **These are bit-exact with `f32::floor`/`f32::ceil` over all 2³²
//! inputs**, which `exhaustive_agreement_with_std` proves rather than
//! samples. That gate is why the implementations below are written
//! domain-complete instead of as the obvious `x as i32 as f32`: the
//! obvious form disagrees with std for every finite input with
//! |x| ≥ 2³¹, for ±inf, for NaN, and for −0.0 — and those inputs are
//! reachable, because `Repeat::scroll` is a public field and
//! `scroll / item_extent` can be ±inf or NaN through the public API.

/// True when `x` can have a fractional part *and* fit an `i32` —
/// i.e. |x| < 2²³.
///
/// Bit math rather than `x.abs() < 8_388_608.0` for two reasons: it is
/// `const`, and NaN and ±inf answer `false` by falling out of the same
/// comparison rather than needing a separate arm, since an all-ones
/// exponent field compares larger than 2²³'s. Every value it rejects is
/// already integral, so both functions below return it unchanged.
const fn has_fraction(x: f32) -> bool {
    (x.to_bits() & 0x7fff_ffff) < 0x4b00_0000
}

/// Zero with `x`'s sign. IEEE 754 says `floor(-0.3)` is `-0.0`, not
/// `+0.0`, and the exhaustive gate compares bit patterns — so this is
/// the difference between passing and failing it for the ~2³⁰ inputs
/// that round to a zero.
const fn zero_like(x: f32) -> f32 {
    f32::from_bits(x.to_bits() & 0x8000_0000)
}

/// The largest integer not greater than `x`. Bit-exact with `f32::floor`.
pub const fn floor(x: f32) -> f32 {
    if !has_fraction(x) {
        return x;
    }
    let t = x as i32 as f32;
    let r = if t > x { t - 1.0 } else { t };
    if r == 0.0 {
        zero_like(x)
    } else {
        r
    }
}

/// `x` modulo 1, always in `[0, 1)` — the fractional part of a phase.
///
/// `f32::rem_euclid` is **std-only**, like every other float method
/// here, and two call sites do not justify a `libm` dependency — the
/// same reasoning [`floor`] and [`sqrt`] are argued from.
///
/// Built on [`floor`] rather than on a truncation, which is what makes
/// it right for negatives: `-0.25` gives `0.75`, where `x - x.trunc()`
/// would give `-0.25` and put a phase behind its own start. An
/// animation that ran backwards for the first frame after a wrap is the
/// symptom that distinction prevents.
///
/// Non-finite input gives `0.0`: a phase has nowhere to be otherwise,
/// and returning `NaN` would propagate into a position.
pub fn fract_euclid(x: f32) -> f32 {
    if !x.is_finite() {
        return 0.0;
    }
    let f = x - floor(x);
    // `floor` is exact, so `f` is already in `[0, 1)` — except that a
    // large `x` can round `x - floor(x)` to exactly 1.0.
    if f >= 1.0 {
        0.0
    } else {
        f
    }
}

/// `x` rounded to the nearest integer, halves up (toward +∞) — M57/A15.
///
/// Built on [`floor`] for the reason every function here is:
/// `f32::round` is not in `core`. Non-finite input is returned
/// unchanged.
///
/// **Not the pixel-grid rule.** M57/A15 wrote it to snap rounded and
/// stroked rects in `Scaled`, where `rect` already rounded ties to even,
/// and two rules at one grid left a gap row between a rect and a rounded
/// rect sharing a `.5` edge (R-core-style-1). Every snapped path in
/// `Scaled` now rounds ties to even (M91/T91.30; half-up everywhere was
/// refused by its cost, `docs/results-gpu.md` §2a). What stays here is
/// widgets rounding *logical* values: a count, a step, a grid line.
pub fn round(x: f32) -> f32 {
    if !x.is_finite() {
        return x;
    }
    floor(x + 0.5)
}

/// The smallest integer not less than `x`. Bit-exact with `f32::ceil`.
pub const fn ceil(x: f32) -> f32 {
    if !has_fraction(x) {
        return x;
    }
    let t = x as i32 as f32;
    let r = if t < x { t + 1.0 } else { t };
    if r == 0.0 {
        zero_like(x)
    } else {
        r
    }
}

/// `x` limited to `[lo, hi]`, without `f32::clamp`'s panic path.
///
/// **This exists for a measured reason.** `f32::clamp` panics when
/// `lo > hi` or either bound is NaN, and its message *formats a float* —
/// which links `core::num::flt2dec` into the binary. On
/// `thumbv7em-none-eabihf` that is **14 KB of a 43 KB firmware, a third
/// of `.text`**, for a branch no frame ever takes
/// (`docs/results-embedded.md`).
///
/// Behaviour matches `f32::clamp` everywhere `f32::clamp` returns:
/// NaN in gives NaN out, and the bounds are inclusive. **So a caller
/// that stores the result guards against NaN itself** -- `SplitPane`'s
/// `set_split` did not, and stored one (M55/T55.7, R16-F11). Where
/// `f32::clamp` *panics* — `lo > hi`, or a NaN bound — this is total
/// instead, which is the better failure for a frame loop: a GUI that
/// stops drawing is worse than one that draws a degenerate rect.
#[inline]
pub fn clamp(x: f32, lo: f32, hi: f32) -> f32 {
    if x < lo {
        lo
    } else if x > hi {
        hi
    } else {
        x
    }
}

/// Square root, without `std`.
///
/// `f32::sqrt` is std-only — it lowers to an intrinsic that needs
/// `libm` on a bare target — and T15.5's pinch recognizer needs a
/// distance. Same reasoning as [`floor`] and [`ceil`]: two call sites do
/// not justify a `libm` dependency.
///
/// **Not bit-exact with `f32::sqrt`, and this one says so.** `floor` and
/// `ceil` are exact because they are selections; a square root is an
/// approximation, and claiming otherwise would be the kind of drift
/// `AGENT.md` exists to stop. The implementation is the classic
/// bit-halving seed plus three Newton steps, and
/// `sqrt_is_accurate_enough_to_measure_with` pins the error it actually
/// achieves rather than the one it aspires to.
///
/// Domain: negatives and NaN give NaN, `+inf` gives `+inf`, and both
/// zeroes give themselves — matching `f32::sqrt` on every one.
///
/// **Subnormals are scaled first** (M94/T94.24, R-h-close-56): the seed
/// halves the bit pattern about the exponent bias, which assumes a normal
/// float, and for the smallest subnormal it was 266x the root (1.0e-20
/// for 3.7e-23). One range check sends every value that is not a
/// positive normal to the cold path, so a normal pays what it did.
pub fn sqrt(x: f32) -> f32 {
    // A positive normal's bits are `0x0080_0000..0x7f80_0000`: one
    // unsigned compare after a wrapping subtract sends everything else --
    // NaN, a negative, a zero, a subnormal, +inf -- to the cold path.
    if x.to_bits().wrapping_sub(0x0080_0000) >= 0x7f00_0000 {
        if x.is_nan() || x < 0.0 {
            return f32::NAN;
        }
        if x == 0.0 || x == f32::INFINITY {
            // Both zeroes keep their sign, as IEEE says, and +inf is its
            // own root.
            return x;
        }
        // A subnormal: scaled by 2^24 into the normal range and its root
        // by 2^-12 back, both exact.
        return sqrt(x * 16_777_216.0) * (1.0 / 4096.0);
    }
    // Halve the exponent by halving the bit pattern about the bias —
    // an initial guess within a factor of about 1.03.
    let mut y = f32::from_bits(0x1fbd_1df5 + (x.to_bits() >> 1));
    // Three Newton steps. Two leaves visible error at the top of the
    // range; four buys nothing a `f32` can represent.
    y = 0.5 * (y + x / y);
    y = 0.5 * (y + x / y);
    y = 0.5 * (y + x / y);
    y
}

/// The square root **rounded as IEEE 754 rounds it**, which is
/// `f32::sqrt`'s answer to the bit (M94d, R-h-close-51).
///
/// [`sqrt`] is within an ulp or a few of it, which moves a coverage by a
/// level at most; this is for a decision with a hard step in it, where a
/// tie on the two roots' opposite sides is a whole row of pixels
/// (`raster::shadow_alpha`). From [`sqrt`]'s answer it steps to the float
/// nearest the true root, testing the midpoint between neighbours in
/// `f64`: a sum of two `f32`s and its square are exact there, and the
/// root of an `f32` is never on a midpoint, so the test cannot tie. A
/// target without an `f64` unit pays for the emulation, and only where
/// this is called.
pub fn sqrt_rounded(x: f32) -> f32 {
    if x > 0.0 && x < f32::MIN_POSITIVE {
        // A subnormal, where `sqrt`'s seed is far off: scaled by 2^24
        // into the normal range and its root by 2^-12 back, both exact.
        return sqrt_rounded(x * 16_777_216.0) * (1.0 / 4096.0);
    }
    let mut y = sqrt(x);
    if !(y > 0.0 && y < f32::INFINITY) {
        // NaN, both zeroes and +inf are `sqrt`'s, which are `f32::sqrt`'s.
        return y;
    }
    let xd = x as f64;
    let mid = |a: f32, b: f32| (a as f64 + b as f64) * 0.5;
    // Bounded: `sqrt` is within 1e-6 relative, about eight ulps.
    for _ in 0..32 {
        let below = f32::from_bits(y.to_bits() - 1);
        let m = mid(y, below);
        if m * m > xd {
            y = below;
        } else {
            break;
        }
    }
    for _ in 0..32 {
        let above = f32::from_bits(y.to_bits() + 1);
        let m = mid(y, above);
        if m * m < xd {
            y = above;
        } else {
            break;
        }
    }
    y
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The values a hand-written table would be built from: the ones
    /// where the implementation branches, and the ones a cast gets
    /// wrong. Cheap enough for the every-commit gate; the exhaustive
    /// test below is the real proof.
    const INTERESTING: &[f32] = &[
        0.0,
        -0.0,
        0.5,
        -0.5,
        1.0,
        -1.0,
        1.5,
        -1.5,
        f32::MIN_POSITIVE,
        -f32::MIN_POSITIVE,
        8_388_607.5,
        -8_388_607.5,
        8_388_608.0, // 2^23: the boundary has_fraction tests
        -8_388_608.0,
        2_147_483_520.0, // largest f32 below 2^31, where the cast breaks
        -2_147_483_648.0,
        4e9, // beyond i32, which `as i32` saturates
        -4e9,
        f32::MAX,
        f32::MIN,
        f32::INFINITY,
        f32::NEG_INFINITY,
        f32::NAN,
    ];

    #[test]
    fn agrees_with_std_at_the_interesting_values() {
        for &x in INTERESTING {
            assert_eq!(floor(x).to_bits(), x.floor().to_bits(), "floor({x})");
            assert_eq!(ceil(x).to_bits(), x.ceil().to_bits(), "ceil({x})");
        }
    }

    #[test]
    fn signed_zero_survives() {
        // The divergence a range-restricted cast leaves behind, and the
        // reason `zero_like` exists: both of these are `+0.0` without it.
        assert!(floor(-0.0).is_sign_negative());
        assert!(ceil(-0.5).is_sign_negative());
        assert!(floor(0.5).is_sign_positive());
    }

    #[test]
    fn clamp_matches_std_where_std_answers() {
        for &(x, lo, hi) in &[
            (0.5f32, 0.0f32, 1.0f32),
            (-1.0, 0.0, 1.0),
            (2.0, 0.0, 1.0),
            (0.0, 0.0, 1.0),
            (1.0, 0.0, 1.0),
            (f32::INFINITY, 0.0, 1.0),
            (f32::NEG_INFINITY, 0.0, 1.0),
            (-3.0, -2.0, 5.0),
        ] {
            assert_eq!(clamp(x, lo, hi), x.clamp(lo, hi), "clamp({x}, {lo}, {hi})");
        }
        // NaN in, NaN out -- the one non-panicking NaN case std has.
        assert!(clamp(f32::NAN, 0.0, 1.0).is_nan());
    }

    #[test]
    fn clamp_is_total_where_std_panics() {
        // `f32::clamp(_, 1.0, 0.0)` panics; this returns a bound. A
        // frame loop that draws a degenerate rect beats one that stops.
        assert_eq!(clamp(0.5, 1.0, 0.0), 1.0);
        assert_eq!(clamp(0.5, f32::NAN, 1.0), 0.5);
    }

    /// The error bound `sqrt` actually achieves, pinned rather than
    /// asserted to be zero — it is an approximation and the doc says so.
    /// `fract_euclid` is **Euclidean**, which is the whole reason it is
    /// not `x - x.trunc()`.
    ///
    /// The negative cases are the test: a truncating version gives
    /// `-0.25` for `-0.25` and puts a phase a quarter-turn behind its
    /// own start, so an animation runs backwards for the first frame
    /// after it wraps. Every assertion below except the first two would
    /// pass against a truncating implementation.
    #[test]
    fn fract_euclid_is_euclidean_not_truncating() {
        // The ordinary range, where both spellings agree.
        assert_eq!(fract_euclid(0.25), 0.25);
        assert_eq!(fract_euclid(2.5), 0.5);

        // The negatives, where they do not.
        assert_eq!(fract_euclid(-0.25), 0.75, "a truncating version gives -0.25");
        assert_eq!(fract_euclid(-1.5), 0.5, "and -0.5 here");
        assert_eq!(fract_euclid(-3.0), 0.0, "an exact negative integer is a zero phase");

        // The range is closed at 0 and open at 1, at both ends and for
        // a magnitude big enough that `x - floor(x)` can round up.
        for x in [0.0, -0.0, 1.0, -1.0, 1e7, -1e7, 8_388_608.0, -8_388_608.0] {
            let f = fract_euclid(x);
            assert!((0.0..1.0).contains(&f), "fract_euclid({x}) = {f} is outside [0, 1)");
        }

        // Non-finite has nowhere to be; NaN must not reach a position.
        for x in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
            assert_eq!(fract_euclid(x), 0.0, "fract_euclid({x}) must not propagate");
        }
    }

    #[test]
    fn sqrt_is_accurate_enough_to_measure_with() {
        let mut worst = 0.0f32;
        // A wide sample: the ordinary range and the top.
        let mut x = f32::MIN_POSITIVE;
        while x < 1e30 {
            let got = sqrt(x);
            let want = x.sqrt();
            let rel = ((got - want) / want).abs();
            worst = worst.max(rel);
            x *= 1.0009;
        }
        // **And the subnormals** (M94/T94.24, R-h-close-56): the sweep
        // above said it covered them and started at `MIN_POSITIVE`, the
        // smallest *normal*. Every 997th bit pattern below it, and the
        // smallest and largest subnormal.
        let mut sub_worst = 0.0f32;
        let mut worst_at = 0.0f32;
        let mut bits = 1u32;
        while bits < 0x0080_0000 {
            let x = f32::from_bits(bits);
            let rel = ((sqrt(x) - x.sqrt()) / x.sqrt()).abs();
            if rel > sub_worst {
                (sub_worst, worst_at) = (rel, x);
            }
            bits = if bits == 0x007f_ffff { 0x0080_0000 } else { (bits + 997).min(0x007f_ffff) };
        }
        std::println!(
            "sqrt: worst relative error {worst:e} over the normals, {sub_worst:e} over the subnormals (at {worst_at:e}: {:e} for {:e}); bound 1e-6",
            sqrt(worst_at),
            worst_at.sqrt()
        );
        assert!(worst < 1e-6, "relative error {worst:e} over the range");
        assert!(sub_worst < 1e-6, "relative error {sub_worst:e} at the subnormal {worst_at:e}");

        for (x, want) in [(0.0f32, 0.0f32), (1.0, 1.0), (4.0, 2.0), (2.25, 1.5)] {
            assert!((sqrt(x) - want).abs() < 1e-6, "sqrt({x})");
        }
    }

    /// **`sqrt_rounded` is `f32::sqrt` to the bit** -- M94d,
    /// R-h-close-51. Every 4,099th bit pattern from the smallest
    /// subnormal to the largest finite, and the special values; the
    /// differing count is printed beside its bound. `sqrt` itself differs
    /// on most of them, which is the setup: the sweep holds roots the
    /// approximation does not round as IEEE does.
    #[test]
    fn sqrt_rounded_is_std_to_the_bit() {
        let (mut n, mut wrong, mut approx_off) = (0u32, 0u32, 0u32);
        let mut bits = 1u32;
        while bits < 0x7f80_0000 {
            let x = f32::from_bits(bits);
            n += 1;
            if sqrt_rounded(x).to_bits() != x.sqrt().to_bits() {
                wrong += 1;
            }
            if sqrt(x).to_bits() != x.sqrt().to_bits() {
                approx_off += 1;
            }
            bits += 4099;
        }
        std::println!("sqrt_rounded: {n} values, {wrong} differ from f32::sqrt (bound 0); `sqrt` differs on {approx_off}");
        assert!(approx_off > 0, "setup: `sqrt` agreed everywhere, so the sweep could not show rounding");
        assert_eq!(wrong, 0);
        for x in [0.0f32, -0.0, 1.0, 4.0, f32::INFINITY, f32::MAX, f32::from_bits(1)] {
            assert_eq!(sqrt_rounded(x).to_bits(), x.sqrt().to_bits(), "sqrt_rounded({x:e})");
        }
        assert!(sqrt_rounded(f32::NAN).is_nan() && sqrt_rounded(-1.0).is_nan());
    }

    #[test]
    fn sqrt_matches_std_on_the_special_values() {
        assert!(sqrt(f32::NAN).is_nan());
        assert!(sqrt(-1.0).is_nan(), "as f32::sqrt does");
        assert_eq!(sqrt(f32::INFINITY), f32::INFINITY);
        assert_eq!(sqrt(0.0).to_bits(), 0.0f32.to_bits());
        assert_eq!(sqrt(-0.0).to_bits(), (-0.0f32).to_bits(), "signed zero survives");
    }

    #[test]
    fn usable_in_const_context() {
        const F: f32 = floor(-1.5);
        const C: f32 = ceil(-1.5);
        assert_eq!((F, C), (-2.0, -1.0));
    }

    /// Every `f32` there is. `#[ignore]` because it is ~4.3 billion
    /// iterations: seconds in release, minutes in the gate's debug
    /// build. `just floats` runs it, and `just check` runs that.
    #[test]
    #[ignore = "exhaustive: run via `just floats` (release), not the debug gate"]
    fn exhaustive_agreement_with_std() {
        for bits in 0..=u32::MAX {
            let x = f32::from_bits(bits);
            assert_eq!(floor(x).to_bits(), x.floor().to_bits(), "floor({x}) bits {bits:#x}");
            assert_eq!(ceil(x).to_bits(), x.ceil().to_bits(), "ceil({x}) bits {bits:#x}");
        }
    }
}
