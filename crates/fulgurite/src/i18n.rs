//! A translation table and style mirroring — `docs/plan-capabilities.md`
//! T15.9.
//!
//! # Parts, not a feature
//!
//! **Nothing in the framework calls this module** (M92/T92.33, D13 of
//! `docs/plan-goal-fixes-d06e7bec.md`). No host, session, `Program` or
//! widget holds a [`Direction`] or a [`Catalogue`]: a window has no
//! locale, no direction and no translation path, and a right-to-left
//! application gets a left-to-right layout. What is here is a table an
//! application looks its own strings up in, and a function it may apply
//! to a style array by hand, with the limits [`mirror_styles`] lists.
//! Wiring them through a host (a direction held by the host and applied
//! inside the cascade, a row placed from its trailing edge, a locale a
//! program can switch) is queued as its own milestone, recorded in that
//! plan's §5. Until then right-to-left *layout* and run-time translation
//! are not things this framework does.
//!
//! Right-to-left **text** is a different matter and works: one run is
//! shaped and drawn in its own direction by the shell's `Shaping::Complex`.
//!
//! # A `const` catalogue, because the target may have no allocator
//!
//! A [`Catalogue`] is a sorted `&'static [(&str, &str)]` — the same
//! shape [`crate::font::BakedFace`] uses for glyphs, and for the same
//! reason: on an embedded target it lives in flash and costs no RAM,
//! and on a desktop it is just as good. There is no loadable catalogue:
//! a table read from a file at run time would sit above this, behind
//! `alloc`, and has not been written.
//!
//! # Mirroring is not bidirectional text
//!
//! **Mirroring** — a right-to-left locale swapping `Align::Start` and
//! `End`, and left and right padding — is a rewrite of resolved styles
//! and needs no shaper. **Bidirectional text** — a Hebrew phrase inside
//! an English sentence — needs one, and is `fulgurite-text`'s.

/// Which way a locale runs.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[cfg_attr(feature = "observe", derive(serde::Serialize, serde::Deserialize))]
pub enum Direction {
    #[default]
    LeftToRight,
    RightToLeft,
}

impl Direction {
    pub fn is_rtl(self) -> bool {
        self == Direction::RightToLeft
    }
}

/// A translation table.
///
/// `entries` **must be sorted by key**, which [`Catalogue::check`]
/// verifies and which the lookup relies on for a binary search. A
/// generator should sort; a hand-written table gets an assertion rather
/// than a silent linear-search fallback.
#[derive(Clone, Copy, Debug)]
pub struct Catalogue {
    pub lang: &'static str,
    pub direction: Direction,
    pub entries: &'static [(&'static str, &'static str)],
}

impl Catalogue {
    /// The empty catalogue: every key resolves to itself.
    ///
    /// The default, and what an untranslated application uses — so
    /// `tr()` is safe to call before anyone has written a translation,
    /// and the keys *are* the English text.
    pub const EMPTY: Catalogue =
        Catalogue { lang: "", direction: Direction::LeftToRight, entries: &[] };

    /// The translation of `key`, or `key` itself.
    ///
    /// **A missing translation returns the key.** It does not panic and
    /// does not return blank: a half-translated application should show
    /// English strings among translated ones, which is legible, and a
    /// visible key is a bug report a user can read. Blank is neither.
    ///
    /// One method, not two. An earlier version had a `'static` form
    /// beside this and the two disagreed about what a miss returns —
    /// the doc said "the key", the code said `""` — which is precisely
    /// the drift `AGENT.md` exists to stop.
    pub fn tr<'a>(&self, key: &'a str) -> &'a str {
        match self.entries.binary_search_by(|(k, _)| (*k).cmp(key)) {
            Ok(i) => self.entries[i].1,
            Err(_) => key,
        }
    }

    /// Whether the table is sorted, so the binary search is valid.
    ///
    /// Meant for a test, not a frame: a catalogue is `const` data and
    /// checking it once at build time is what a generator should do.
    pub fn check(&self) -> bool {
        self.entries.windows(2).all(|w| w[0].0 < w[1].0)
    }

    pub fn is_rtl(&self) -> bool {
        self.direction.is_rtl()
    }
}

impl Default for Catalogue {
    fn default() -> Self {
        Catalogue::EMPTY
    }
}

/// Mirror `align` for a right-to-left locale.
///
/// `Start` and `End` are *logical*, so mirroring is where they become
/// physical. `Center` and `Fill` are symmetric and unchanged, which is
/// the whole reason the model has logical alignment rather than
/// left/right.
pub fn mirror_align(a: crate::style::Align, dir: Direction) -> crate::style::Align {
    use crate::style::Align::*;
    match (a, dir) {
        (Start, Direction::RightToLeft) => End,
        (End, Direction::RightToLeft) => Start,
        (other, _) => other,
    }
}

/// Mirror an edge set for a right-to-left locale.
pub fn mirror_edges(e: crate::style::Edges, dir: Direction) -> crate::style::Edges {
    if dir.is_rtl() {
        crate::style::Edges { left: e.right, right: e.left, ..e }
    } else {
        e
    }
}

/// Mirror a resolved style array for a right-to-left locale.
///
/// **Called once after the cascade, not per frame**, which is why
/// mirroring needs no plumbing through `LayoutCx` and costs a laid-out
/// frame nothing. A locale changes about as often as a stylesheet does,
/// and this is the same shape as re-cascading for one.
///
/// `seeds` is the tree's `Widget::SEEDS`, one per style. **Only a
/// horizontal `align` is mirrored** (M91, R-l-5): a column's, a wrap's
/// line alignment and a leaf's. A row's and a stack's `align` is
/// vertical ([`Seed::align_vertical`](crate::style::Seed::align_vertical))
/// and stays, where it used to flip and move a row's children from top
/// to bottom. Horizontal padding is mirrored everywhere, and so is a
/// text's [`TextAlign`](crate::style::TextAlign) (M63/T63.3), whose
/// `Start` and `End` are the box's left and right.
///
/// **What it does not do:** reverse a row's main-axis order, which is
/// what right to left changes for a row and is layout's to do; mirror a
/// stack's horizontal alignment, which shares one field with its
/// vertical; or survive a re-cascade. No host calls it, and
/// `set_stylesheet`, `set_palette`, `style_by` and `palette_by` each
/// re-cascade from the seeds, so a caller applies it again after each.
/// Two tests hold the first and the last as they stand
/// (`tests/i18n.rs` here, `tests/palette_host.rs` in the shell), so the
/// milestone that wires a direction through a host finds them
/// (M92/T92.33).
pub fn mirror_styles(seeds: &[crate::style::Seed], styles: &mut [crate::style::Style], dir: Direction) {
    if !dir.is_rtl() {
        return;
    }
    debug_assert_eq!(seeds.len(), styles.len(), "one seed per style");
    for (s, seed) in styles.iter_mut().zip(seeds) {
        if !seed.align_vertical {
            s.align = mirror_align(s.align, dir);
        }
        s.padding = mirror_edges(s.padding, dir);
        // A text's lines too (M63/T63.3): `Start` is the box's left and
        // `End` its right, so a mirrored tree swaps them as it swaps a
        // horizontal `align`.
        s.text_flow = s.text_flow.with_align(s.text_flow.align().mirrored());
    }
}
