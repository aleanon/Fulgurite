//! `FontStack::system` finds a face on this machine (M43/T43.11).
//!
//! The test that is ABOUT system discovery. Every test that merely needs
//! *a* face shapes the committed one (`tests/fonts/`); this one and ten
//! others need the system's (about its fallback faces, or a bold face or
//! Noto's metrics the committed face lacks), and `scripts/fonts_masked.sh`
//! names all eleven (M91/T91.1). Without a system face it skips -- a
//! plain `cargo test` is a developer's run, not a gate -- unless
//! FULGURITE_REQUIRE_FONTS=1, which `just fonts` (and so `just dev-shape`)
//! sets: there, a missing face fails by name instead of passing silently.
#![cfg(feature = "truetype")]

use fulgurite::TextMeasure;
use fulgurite_shell::text::{FontMetrics, FontStack};

#[test]
fn a_system_face_is_found_and_measures() {
    let Some(stack) = FontStack::system() else {
        assert!(
            std::env::var("FULGURITE_REQUIRE_FONTS").as_deref() != Ok("1"),
            "FULGURITE_REQUIRE_FONTS=1 but no system face: FontStack::system() found none of its \
             candidates (set FULGURITE_ALLOW_SKIP=1 on the recipe to skip deliberately)"
        );
        println!("fonts: no system face -- discovery skipped (not a gate run)");
        return;
    };
    let w = FontMetrics::new(stack).measure("Hamburgefonstiv", 16.0, f32::INFINITY).w;
    println!("fonts: system face found, 'Hamburgefonstiv' at 16 px is {w:.1} px wide");
    assert!(w > 0.0, "the system face measured nothing");
}
