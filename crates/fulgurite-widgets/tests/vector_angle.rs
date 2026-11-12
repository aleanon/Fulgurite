//! **`sin_cos_deg` is continuous through zero** — M91, R-l-41
//! (`docs/results-review-26ff183.md`).
//!
//! The function reduces its angle to one turn as `d - floor(d / 360) *
//! 360`. For a negative angle within about 1.5e-5 of zero that sum rounds
//! to exactly `360.0` in `f32`, which then read as quadrant 0 with a
//! remainder clamped to 90: a quarter turn. A `VectorText` whose angle
//! settled a hair under zero was drawn on its side, and its box swapped
//! width and height. `fulgurite::num::fract_euclid` guards the same
//! rounding; this now does too.

use fulgurite_widgets::vector::sin_cos_deg;

#[test]
fn a_tiny_negative_angle_is_not_a_quarter_turn() {
    let mut worst = 0.0f32;
    for deg in [-1e-6f32, -1e-5, -1.4e-5, -1e-7, -f32::MIN_POSITIVE, -0.0, 0.0, 1e-6] {
        let (s, c) = sin_cos_deg(deg);
        let err = s.abs().max((c - 1.0).abs());
        worst = worst.max(err);
        println!("sin_cos_deg({deg:e}) = ({s}, {c}), error {err:e} (bound 1e-4)");
        assert!(err < 1e-4, "sin_cos_deg({deg:e}) = ({s}, {c}), a turn of {} degrees", s.atan2(c).to_degrees());
    }
    println!("worst error near zero: {worst:e}");
}

/// The other direction: the guard moved nothing else. Quarter turns are
/// still exact, on both sides of zero and a turn away, and an ordinary
/// angle agrees with `std`'s.
#[test]
fn quarter_turns_stay_exact_and_other_angles_agree_with_std() {
    for (deg, want) in [
        (0.0f32, (0.0f32, 1.0f32)),
        (90.0, (1.0, 0.0)),
        (180.0, (0.0, -1.0)),
        (270.0, (-1.0, 0.0)),
        (360.0, (0.0, 1.0)),
        (-90.0, (-1.0, 0.0)),
        (-360.0, (0.0, 1.0)),
        (450.0, (1.0, 0.0)),
    ] {
        let (s, c) = sin_cos_deg(deg);
        assert!(s == want.0 && c == want.1, "sin_cos_deg({deg}) = ({s}, {c}), want {want:?} exactly");
    }
    let mut worst = 0.0f32;
    for i in -7200..=7200 {
        let deg = i as f32 * 0.1 + 0.03;
        let (s, c) = sin_cos_deg(deg);
        let (ws, wc) = (deg as f64).to_radians().sin_cos();
        worst = worst.max((s as f64 - ws).abs().max((c as f64 - wc).abs()) as f32);
    }
    println!("worst disagreement with std over [-720, 720]: {worst:e} (bound 1e-4)");
    assert!(worst < 1e-4, "{worst:e}");
}
