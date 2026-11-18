//! **`FULGURITE_FONT` names the face the system list tries first** —
//! M92/T92.10 (R-g-text-1): the answer for a machine whose fonts are
//! somewhere `FontStack::system`'s candidate list does not look, with no
//! rebuild.
//!
//! One test, in its own binary: the environment is the process's, and no
//! other test here may read it while this one sets it. Run inside
//! `scripts/fonts_masked.sh`'s pinned leg, where the machine has no
//! candidate face at all, so the face found can only be the one named.
#![cfg(feature = "truetype")]

use fulgurite::TextMeasure;
use fulgurite_shell::fonts::{FontSource, Fonts};
use fulgurite_shell::text::{FontMetrics, FontStack, FONT_BOLD_ENV, FONT_ENV};

const TEXT: &str = "Hamburgefonstiv 0123";

/// *Injection:* `FontStack::system` does not ask the environment first —
/// it answers the machine's own face (another path, another width), or
/// none at all with the fonts hidden, and the first assertion fires.
#[test]
fn the_environment_names_a_face_before_the_candidates() {
    let pinned = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fonts/DejaVuSans.ttf");
    assert!(std::fs::metadata(pinned).is_ok(), "pinned face not found: {pinned}");
    let masked = std::env::var("FULGURITE_FONTS_MASKED").as_deref() == Ok("1");
    let without = FontStack::system().map(|s| s.describe());
    if masked {
        assert_eq!(without, None, "setup: FULGURITE_FONTS_MASKED=1 and a system face was found");
    }

    std::env::set_var(FONT_ENV, pinned);
    std::env::remove_var(FONT_BOLD_ENV);
    let named = FontStack::system().map(|s| s.describe());
    let through_a_source = FontStack::from_source(&FontSource::system()).map(|s| s.describe());
    let want = FontMetrics::new(FontStack::from_files(pinned, None).expect("the pinned face")).measure(TEXT, 20.0, f32::INFINITY);
    let got = FontStack::system().map(|s| FontMetrics::new(s).measure(TEXT, 20.0, f32::INFINITY));
    println!(
        "font-env: fonts masked {masked}; without {FONT_ENV}: {without:?}; with it: {named:?} (want {pinned:?}); \
         {TEXT:?} measures {:?} (the pinned face: {})",
        got.map(|s| s.w),
        want.w
    );
    assert_eq!(named.as_deref(), Some(pinned), "{FONT_ENV} did not name the face `FontStack::system` found");
    assert_eq!(through_a_source.as_deref(), Some(pinned), "a `Primary::System` source did not take {FONT_ENV}'s face");
    assert_eq!(got.map(|s| s.w), Some(want.w), "the face found does not measure as the one named");

    // A path that is no face falls through to the candidates, as if unset.
    std::env::set_var(FONT_ENV, "/nonexistent/fulgurite/no-such-face.ttf");
    let fell_through = FontStack::system().map(|s| s.describe());
    println!("font-env: with a path that is no face: {fell_through:?} (want what the machine has: {without:?})");
    assert_eq!(fell_through, without, "a {FONT_ENV} that names no face changed what the candidates answer");
    std::env::remove_var(FONT_ENV);
}
