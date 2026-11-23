//! **`Palette::HIGH_CONTRAST` reads at 7:1** — M62/T62.3
//! (`docs/plan-lss-selectors.md`, §7.3 item 12).
//!
//! WCAG 1.4.6 (AAA) asks 7:1 of text, where `Palette::LIGHT` and `DARK`
//! hold 1.4.3's 4.5:1 (`fulgurite-widgets/tests/palette_defaults.rs`). A
//! palette has fifteen roles and not every pair of them is read, so the
//! pairs held here are **named**: each text role on each ground it is set
//! on, each mark on its fill, and the edges and marks that must be seen
//! on the page. `track` and `placeholder` are no text's ground, and
//! `scrim` is translucent; none is held to 7:1. Measured with the shell's
//! contrast helper, the one the showcase's AA gate uses.

use fulgurite::style::{Palette, Role};
use fulgurite_shell::contrast::ratio;

/// `(a, b, why)`: the pairs a user reads, at 7:1.
const PAIRS: &[(Role, Role, &str)] = &[
    (Role::Text, Role::Page, "text on the page"),
    (Role::Text, Role::Surface, "text on a button or a field"),
    (Role::Text, Role::Raised, "text on a card, a popup or a menu"),
    (Role::Muted, Role::Page, "secondary text on the page"),
    (Role::Muted, Role::Surface, "secondary text on a field"),
    (Role::Muted, Role::Raised, "secondary text on a card"),
    (Role::OnAccent, Role::Accent, "a primary button's label"),
    (Role::OnDanger, Role::Danger, "a destructive button's label"),
    (Role::Accent, Role::Page, "a link, a checked box"),
    (Role::Accent, Role::Surface, "the accent on a field"),
    (Role::Danger, Role::Page, "an alert's count"),
    (Role::Border, Role::Page, "a field's edge"),
    (Role::Border, Role::Raised, "a divider on a card"),
    (Role::Focus, Role::Page, "the focus ring"),
    (Role::Control, Role::Page, "an unchecked box, an off switch"),
];

const AAA: f32 = 7.0;

#[test]
fn every_named_pair_of_the_high_contrast_palette_is_at_least_7_to_1() {
    let p = Palette::HIGH_CONTRAST;
    let mut low = Vec::new();
    let mut worst = f32::MAX;
    for &(a, b, why) in PAIRS {
        let r = ratio(p.get(a), p.get(b));
        worst = worst.min(r);
        println!("{a:?} on {b:?} ({why}): {r:.2}:1 (bound {AAA})");
        if r < AAA {
            low.push(format!("{a:?} on {b:?} ({why}) is {r:.2}:1"));
        }
    }
    println!("{} pairs, the lowest {worst:.2}:1", PAIRS.len());
    assert!(PAIRS.len() >= 15, "setup: only {} pairs named", PAIRS.len());
    assert!(low.is_empty(), "under 7:1:\n{}", low.join("\n"));
    // The gate can fail: the light palette does not reach 7:1 on its own
    // muted text, which is why a high-contrast palette exists.
    let light = ratio(Palette::LIGHT.get(Role::Muted), Palette::LIGHT.get(Role::Surface));
    println!("control: light's muted on surface {light:.2}:1");
    assert!(light < AAA, "setup: the control pair passes 7:1 too, so the bound proves nothing here");
}
