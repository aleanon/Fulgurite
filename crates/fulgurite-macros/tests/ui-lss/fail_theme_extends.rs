//! 2026-11-23 (`docs/plan-lss-selectors.md`, T62.3's addendum): a theme of
//! the program's own name must say what it starts from. `@theme ocean` has
//! no `extends`, so the sheet is refused at the block, with the fix.
use fulgurite::{include_lss_theme, style::Palette};

const DARK: Palette = include_lss_theme!("fail_theme_extends.lss", "dark");

fn main() {
    let _ = DARK;
}
