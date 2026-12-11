//! Lowering: syntax to rules — T61.2 (`docs/plan-lss.md` §2.1).
//!
//! The property table ([`PROPERTIES`]: a CSS-shaped declaration name →
//! the `Patch` setter it calls, and the values that setter can take),
//! `@tokens` substitution, the palette roles as tokens, `@sheet`
//! blocks, and `@media` blocks (M64/T64.7), each a query and the rules it
//! adds, kept apart from the top-level rules. The output, [`Sheet`], is this crate's own mirror of
//! `fulgurite::Rule` — the core cannot be a dependency here (the
//! crate's manifest says why) — and it has **two** consumers that turn it
//! into real rules independently: `include_lss!` as `const` tokens, and
//! `fulgurite_shell::lss` as values at run time. T61.5's parity gate
//! is what holds the two to each other.
//!
//! **The parsed source index holds the table to the core**
//! (`tools/source-index/tests/lss_setters.rs`, `just scans`, M98/T98.11):
//! every `Patch` setter, in any `impl Patch` block, must be named here, and
//! every name here must be a setter. Every `mirror!` enum ([`Align`],
//! [`TextOverflow`], [`TextAlign`], [`Cursor`], [`Role`], [`Scheme`], ..)
//! is held to the core's variants, in order, the same way.

use std::collections::HashMap;

use crate::ast::{self, Calc, Item, Op, Part, Span, Unit, Value};
use crate::parser::Error;

/// A lowered stylesheet: the top-level rules, and each `@sheet` block.
#[derive(Clone, Debug, PartialEq)]
pub struct Sheet {
    pub base: Vec<Rule>,
    pub blocks: Vec<Block>,
    /// Each `@theme` block, lowered — M62/T62.3.
    pub themes: Vec<Theme>,
    /// The `@fills` table, lowered, in order — M64/T64.4: entry `k` is
    /// what `background-fill` index `k + 1` paints. Empty when the file
    /// has no `@fills`.
    pub fills: Vec<FillEntry>,
    /// The top-level `@media` blocks, in file order — M64/T64.7. Not in
    /// [`Sheet::base`]: a host adds a block's rules while its window
    /// matches the block's query (`include_lss_media!`).
    pub media: Vec<Media>,
}

/// `@media`, lowered — M64/T64.7: `fulgurite::style::Media`'s queries
/// (any may match) and the rules the block adds.
#[derive(Clone, Debug, PartialEq)]
pub struct Media {
    pub any: Vec<Query>,
    pub rules: Vec<Rule>,
    pub span: Span,
}

/// One media query, its conditions merged: `fulgurite::style::MediaQuery`,
/// field for field. Each bound is inclusive; an unset one is `0` below and
/// infinity above.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Query {
    pub min_width: f32,
    pub max_width: f32,
    pub min_height: f32,
    pub max_height: f32,
    pub min_scale: f32,
    pub max_scale: f32,
    pub scheme: Scheme,
}

impl Query {
    /// `fulgurite::style::MediaQuery::ALL`.
    pub const ALL: Query = Query {
        min_width: 0.0,
        max_width: f32::INFINITY,
        min_height: 0.0,
        max_height: f32::INFINITY,
        min_scale: 0.0,
        max_scale: f32::INFINITY,
        scheme: Scheme::Any,
    };
}

/// v1's media features (M64/T64.7), for an unknown one's did-you-mean.
pub const MEDIA_FEATURES: &[&str] = &[
    "width",
    "min-width",
    "max-width",
    "height",
    "min-height",
    "max-height",
    "resolution",
    "min-resolution",
    "max-resolution",
    "prefers-color-scheme",
];

/// `fulgurite::display::MAX_STOPS`, mirrored: the most stops one fill
/// holds, inline. `tests/lss_fills.rs` holds the two equal.
pub const MAX_STOPS: usize = 4;

/// The most entries a fill table may have: `background-fill` is a byte,
/// and `0` is no fill.
pub const MAX_FILLS: usize = 255;

/// One `@fills` entry, lowered — M64/T64.4: `fulgurite::style::Fill`, field
/// for field. `include_lss_fills!` emits it as a `const` and
/// `fulgurite_shell::lss::load_fills` builds the same value at run time.
///
/// **A stop written as a palette role keeps the role** (`roles[k]`), and
/// its `color[k]` is transparent until `Fill::resolve` writes the palette's
/// colour in — so `Host::set_palette` re-resolves it, as it does a
/// hand-written `Fill::role`. Slots past `len` hold offset 0 and the first
/// stop's colour, `Stops::two`'s convention, so a two-stop entry equals the
/// `Stops::two` a person writes.
#[derive(Clone, Debug, PartialEq)]
pub struct FillEntry {
    /// The name `background-fill` selects it by.
    pub name: String,
    /// Each stop's offset, `0..=255` along the axis.
    pub at: [u8; MAX_STOPS],
    /// Each stop's colour as written; transparent for a role.
    pub color: [[u8; 4]; MAX_STOPS],
    /// Each stop's palette role, if it names one.
    pub roles: [Option<Role>; MAX_STOPS],
    /// How many stops there are, 2 to [`MAX_STOPS`].
    pub len: u8,
    pub shape: Shape,
    pub span: Span,
}

/// `fulgurite::display::GradShape`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Shape {
    /// Along the axis at `angle` radians, `0` running left to right and a
    /// positive angle turning clockwise (towards the bottom): CSS's `90deg`
    /// is `0`, its default `180deg` (`to bottom`) is π/2.
    Linear { angle: f32 },
    /// A circle from `center`, a fraction of the rect, to the farthest
    /// corner (`radius` 1.0).
    Radial { center: [f32; 2], radius: f32 },
}

/// `@theme name [extends base] { role: colour; … }`, lowered — M62/T62.3:
/// a core palette ([`Base`], `fulgurite::style::Palette::NAMED`), with
/// [`Theme::roles`] set over it in order. `include_lss_theme!` emits it as
/// `Palette::DARK.with(Role::Accent, Color(..))…`, and
/// `fulgurite_shell::lss::load_theme` builds the same value at run time.
///
/// **A theme of the program's own name** (2026-11-23,
/// `docs/plan-lss-selectors.md` T62.3's addendum) names its base:
/// `@theme ocean extends dark { … }`. The base is a core palette or a theme
/// the file defines **above** it, and a name the file defines is the
/// file's theme, not the core palette of that name — so
/// `@theme ocean extends dark` starts from the file's `@theme dark` when
/// there is one. Only a theme above may be extended, which is what makes
/// a chain unable to loop. A core-named theme takes no `extends`: it
/// starts from its own palette.
#[derive(Clone, Debug, PartialEq)]
pub struct Theme {
    /// The name written after `@theme`, which `include_lss_theme!` and
    /// `load_theme` select by.
    pub name: String,
    /// The core palette the chain starts from: the theme's own for a
    /// core name, its base's otherwise.
    pub base: Base,
    /// The file's theme it extends, if it extends one (`None` for a core
    /// name, and for a theme that extends a core palette directly).
    pub extends: Option<String>,
    /// **Flattened**: the roles of every theme up the chain, the farthest
    /// first, then this block's own, each in the order written. Laid over
    /// [`Theme::base`] in this order, a later setting of a role wins, as
    /// the `with` calls would.
    pub roles: Vec<(Role, [u8; 4])>,
    pub span: Span,
}

/// The core palette a theme starts from: `fulgurite::style::Palette`'s
/// `LIGHT`, `DARK` and `HIGH_CONTRAST`. An enum, so each consumer's match
/// on it is exhaustive and no name reaches one unresolved.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Base {
    Light,
    Dark,
    HighContrast,
}

impl Base {
    pub const ALL: [Base; 3] = [Base::Light, Base::Dark, Base::HighContrast];

    /// The `.lss` name, which is `Palette::NAMED`'s.
    pub fn name(self) -> &'static str {
        match self {
            Base::Light => "light",
            Base::Dark => "dark",
            Base::HighContrast => "high-contrast",
        }
    }

    /// The `fulgurite::style::Palette` constant.
    pub fn constant(self) -> &'static str {
        match self {
            Base::Light => "LIGHT",
            Base::Dark => "DARK",
            Base::HighContrast => "HIGH_CONTRAST",
        }
    }

    pub fn from_name(name: &str) -> Option<Base> {
        Base::ALL.into_iter().find(|b| b.name() == name)
    }
}

/// The core palettes' names, [`Base::name`] of each: what a theme named
/// for one starts from, and what a theme of its own name may extend.
pub const THEMES: &[&str] = &["light", "dark", "high-contrast"];

/// `@sheet name { … }`, lowered.
#[derive(Clone, Debug, PartialEq)]
pub struct Block {
    pub name: String,
    pub rules: Vec<Rule>,
    /// The block's own `@media` blocks (M64/T64.7), after the top-level
    /// ones when the block is chosen ([`Sheet::select_media`]).
    pub media: Vec<Media>,
    pub span: Span,
}

/// One rule: `fulgurite::Rule::new(selector, Patch::new().setter(..)…)`.
/// A comma list lowers to one of these per selector, in order.
#[derive(Clone, Debug, PartialEq)]
pub struct Rule {
    /// The selector: its subject compound and the steps to its left.
    pub selector: Sel,
    /// The setters, in declaration order — which is the order they are
    /// called in, so `color: #fff; color: $text;` ends as the role, as
    /// the two setter calls would.
    pub setters: Vec<Setter>,
    /// Where the selector starts.
    pub span: Span,
}

/// A lowered selector (M62/T62.5, T62.6): the subject compound's parts
/// and the steps to its left, nearest first. A subject of one part and no
/// steps is a simple selector, `fulgurite::Selector::Id` and the rest;
/// anything more is a `fulgurite::Selector::Complex`. A `*` beside other
/// parts of a compound is dropped by the lowering, since it adds nothing,
/// so `*.row` is `.row`.
///
/// **`important`** (M64/T64.5) puts the rule in the important tier,
/// `fulgurite::style::Complex::important`: the lowering splits each
/// `!important` declaration off its rule into a rule of its own with the
/// same parts and this flag. An important selector is always a `Complex`,
/// since the core's simple variants have no tier.
#[derive(Clone, Debug, PartialEq)]
pub struct Sel {
    pub subject: Vec<Part>,
    pub ancestors: Vec<ast::Step>,
    pub important: bool,
}

impl Sel {
    /// One simple part with no steps, the form the core's four simple
    /// variants take.
    pub fn simple(&self) -> Option<&Part> {
        if self.important {
            return None;
        }
        match (self.subject.as_slice(), self.ancestors.is_empty()) {
            // A state alone is a compound: the core has no simple state
            // selector, and `:hovered` is `*:hovered`.
            ([Part::State(_)], true) => None,
            ([p], true) => Some(p),
            _ => None,
        }
    }

    /// Whether any part, in the subject or a step, is a state: a rule the
    /// arena cascade never matches (M62/T62.7a), so its names must be on
    /// the main table.
    pub fn has_state(&self) -> bool {
        self.all_parts().any(|p| matches!(p, Part::State(_)))
    }

    /// **Whether this is a row rule's selector** (M64/T64.15,
    /// `docs/lss-selectors-decision.md` §7): the subject names `:hovered`,
    /// `:selected` or both and no other state, and no step names a state.
    /// Whether its subject is a row template's root is the tree check's to
    /// say, and whether it sets colours only is [`Rule::row_offender`]'s.
    pub fn row_shaped(&self) -> bool {
        let states = || self.subject.iter().filter_map(|p| if let Part::State(n) = p { Some(n.as_str()) } else { None });
        states().next().is_some()
            && states().all(|n| ROW_STATES.contains(&n))
            && !self.ancestors.iter().any(|s| s.parts.iter().any(|p| matches!(p, Part::State(_))))
    }

    /// Whether any part names `:selected`, a row's state only.
    pub fn names_selected(&self) -> bool {
        self.all_parts().any(|p| matches!(p, Part::State(n) if n == "selected"))
    }

    /// Every part, the subject's and every step's: what the tree checks
    /// assert names of.
    pub fn all_parts(&self) -> impl Iterator<Item = &Part> {
        self.subject.iter().chain(self.ancestors.iter().flat_map(|s| s.parts.iter()))
    }
}

impl core::fmt::Display for Sel {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        for s in self.ancestors.iter().rev() {
            f.write_str(&ast::compound(&s.parts))?;
            f.write_str(match s.combinator {
                ast::Combinator::Child => " > ",
                ast::Combinator::Descendant => " ",
            })?;
        }
        f.write_str(&ast::compound(&self.subject))
    }
}

impl Rule {
    /// **The first property this rule sets that a row's look cannot
    /// carry** (M64/T64.15): its `.lss` name, or `None` when every setter
    /// is a colour of [`ROW_PROPERTIES`], by value or by role.
    pub fn row_offender(&self) -> Option<&'static str> {
        self.setters.iter().find_map(|s| {
            let p = PROPERTIES.iter().find(|p| p.setter == s.method || p.role_setter == Some(s.method))?;
            (!ROW_PROPERTIES.contains(&p.name)).then_some(p.name)
        })
    }
}

/// One `Patch` setter call.
#[derive(Clone, Debug, PartialEq)]
pub struct Setter {
    /// The `Patch` method, by name: `"background"`, `"color_role"`, …
    pub method: &'static str,
    pub value: Val,
}

/// A setter's argument, typed as the setter takes it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Val {
    F32(f32),
    U8(u8),
    Bool(bool),
    /// `Color(r, g, b, a)`.
    Color([u8; 4]),
    Role(Role),
    Length(Length),
    Edges(Edges),
    Align(Align),
    Cursor(Cursor),
    /// `text-overflow` — M80/T80.3.
    TextOverflow(TextOverflow),
    /// `text-align` — M63/T63.3.
    TextAlign(TextAlign),
    /// `justify-content` — M64/T64.9.
    Justify(Justify),
    /// `overflow` — M64/T64.11.
    Overflow(Overflow),
    /// `text-decoration` — M64/T64.12.
    TextDecoration(TextDecoration),
    /// `transition-duration` — M86/T86.1: whole milliseconds, a multiple
    /// of 10 from 0 to 2,550, for `Patch::transition_ms`.
    Millis(u16),
    /// Two `f32`s for a two-argument setter — M63/T63.6: a shadow's
    /// `x` and `y` offset in whole px, for `Patch::shadow_offset`.
    Pair(f32, f32),
    /// A `box-shadow` of a blur alone — M100/T100.32: the one-length
    /// form and `none`, which write the drop and the default colour for
    /// what they omit, as `Patch::box_shadow(blur, None, SHADOW_COLOR)`.
    ShadowDrop(f32),
}

/// `fulgurite::style::Length`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Length {
    Fixed(f32),
    Shrink,
    FillPortion(u16),
    /// `flexible`, `flexible(n)` — M85/T85.1.
    Flexible(u16),
}

/// `fulgurite::style::Edges`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Edges {
    pub left: f32,
    pub right: f32,
    pub top: f32,
    pub bottom: f32,
}

/// Declares a mirror of one of the core's fieldless enums, with the
/// `.lss` keyword for each variant and the variant's Rust name.
macro_rules! mirror {
    ($(#[$m:meta])* $name:ident { $($var:ident = $kw:literal),* $(,)? }) => {
        $(#[$m])*
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub enum $name { $($var),* }

        impl $name {
            /// Every variant, in the core's declaration order.
            pub const ALL: &'static [$name] = &[$($name::$var),*];

            /// The variant's name in the core — what a lowering emits.
            pub fn variant(self) -> &'static str {
                match self { $($name::$var => stringify!($var)),* }
            }

            /// The word `.lss` spells it with.
            pub fn keyword(self) -> &'static str {
                match self { $($name::$var => $kw),* }
            }

            fn from_keyword(k: &str) -> Option<$name> {
                Self::ALL.iter().copied().find(|v| v.keyword() == k)
            }
        }
    };
}

mirror!(
    /// `fulgurite::style::Scheme` — M64/T64.7, `prefers-color-scheme`'s
    /// two values and neither.
    Scheme { Any = "any", Light = "light", Dark = "dark" }
);

mirror!(
    /// `fulgurite::style::Align`.
    Align { Start = "start", Center = "center", End = "end", Fill = "fill" }
);

mirror!(
    /// `fulgurite::style::Justify` — M64/T64.9, CSS's `justify-content`
    /// with the keywords whose meaning is the same here: `left`, `right`,
    /// `flex-start`, `stretch` and the rest are refused for their value.
    Justify {
        Start = "start",
        Center = "center",
        End = "end",
        SpaceBetween = "space-between",
        SpaceAround = "space-around",
        SpaceEvenly = "space-evenly",
    }
);

mirror!(
    /// `fulgurite::style::Overflow` — M64/T64.11, CSS's `overflow` with the
    /// two keywords whose meaning is the same here: `hidden`, `scroll` and
    /// `auto` are refused for their value (a scroller is a `ScrollView`).
    Overflow { Visible = "visible", Clip = "clip" }
);

mirror!(
    /// `fulgurite::style::Cursor`.
    Cursor {
        Default = "default",
        Text = "text",
        Pointer = "pointer",
        Grab = "grab",
        Grabbing = "grabbing",
        ColResize = "col-resize",
        RowResize = "row-resize",
        NotAllowed = "not-allowed",
    }
);

mirror!(
    /// `fulgurite::style::TextOverflow` — M80/T80.3, spelled as CSS's
    /// `text-overflow` and `white-space` spell the three behaviours.
    TextOverflow { Wrap = "wrap", Clip = "clip", Ellipsis = "ellipsis" }
);

mirror!(
    /// `fulgurite::style::TextAlign` — M63/T63.3, CSS's `text-align` with
    /// its logical keywords only: `left`, `right` and `justify` are refused
    /// for their value (`start` and `end` are what `i18n::mirror_styles`
    /// swaps, and nothing justifies).
    TextAlign { Start = "start", Center = "center", End = "end" }
);

mirror!(
    /// `fulgurite::style::Role` — spelled `$page`, `$on-accent`, …: a
    /// colour a `.lss` names by role follows `Host::set_palette`, exactly
    /// as `Patch::color_role` does (M25/T25.11).
    Role {
        Page = "page",
        Surface = "surface",
        Control = "control",
        Text = "text",
        Muted = "muted",
        Accent = "accent",
        OnAccent = "on-accent",
        Focus = "focus",
        Raised = "raised",
        Border = "border",
        Track = "track",
        Placeholder = "placeholder",
        Scrim = "scrim",
        Danger = "danger",
        OnDanger = "on-danger",
        Selection = "selection",
    }
);

mirror!(
    /// `fulgurite::style::TextDecoration` — M64/T64.12, CSS's
    /// `text-decoration` line keywords: `overline`, `blink`, a colour, a
    /// style or a thickness are refused for their value.
    TextDecoration { None = "none", Underline = "underline", LineThrough = "line-through" }
);

/// What a declaration's value must be.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Takes {
    /// `Length`: `12px`, `fixed(12px)`, `fill`, `fill(2)`, `flexible`,
    /// `flexible(2)`, `shrink`.
    Length,
    /// `Edges`: one to four px lengths, none negative, in CSS order.
    Edges,
    /// An `f32` in px: `12px`.
    Px,
    /// One padding edge: an `f32` in px, not negative — M62/T62.1. Not
    /// [`Takes::Px`], because the core repairs a negative edge
    /// (`style::ok_edge`), so a longhand refuses one as the shorthand does
    /// (M91/T91.44, R-lss-5). `spacing` and `font-size` take it too since
    /// M95/T95.6 (R-i-style-1), for the same reason; `border-radius` keeps
    /// [`Takes::Px`], since a radius at or below 0 draws square corners,
    /// which is what it says.
    Edge,
    /// One to four margin edges — M63/T63.2: whole px from 0 to 255, in
    /// CSS order. Not [`Takes::Edges`], because the core stores a margin as
    /// a byte of whole px (`fulgurite::style::Margin`), so a fraction or a
    /// side past 255 is refused rather than rounded, as [`Takes::Byte`]
    /// refuses one; a negative side is refused as a padding edge is.
    MarginEdges,
    /// One margin edge, the same way: `margin-left: 8px`.
    MarginEdge,
    /// A bare `f32`: `600`, `0.07`. **No property row takes it since
    /// M97/T97.24** (R-k-core-style-lss-6, decision Q13): each bare number
    /// a property took had a range the core clamps or repairs, so each has
    /// its own kind ([`Takes::Dim`], [`Takes::Weight`],
    /// [`Takes::LineHeight`]) that refuses what is outside it. `@fills`
    /// stops still read a number through it, and judge the range there.
    Number,
    /// `pressed-dim` and `hover-dim`: a number from 0 to 1 — M97/T97.24.
    /// The core clamps a dim to that range (`ops::dim`), so `7` darkened
    /// exactly as `1` did and the sheet did not say what it did.
    Dim,
    /// `font-weight`: a weight from 1 to 1000, CSS's range — M97/T97.24.
    Weight,
    /// `line-height`: a ratio of the font size from 1/16 to 255/16 —
    /// M97/T97.24. The cascade stores it as sixteenths in a byte
    /// (`fulgurite::style::Style::line_height`), where `0` means the face's
    /// own spacing and a larger ratio saturates, so a ratio that rounds
    /// outside 1..=255 sixteenths would not do what it says.
    LineHeight,
    /// An opacity — M63/T63.4: a number from 0 to 1 or a percentage from
    /// 0% to 100%, as CSS writes it, lowered to the `f32` from 0 to 1 for
    /// `Patch::opacity`; `50%` and `0.5` lower to one value. Refused outside
    /// the range rather than clamped, because the setter would saturate and
    /// the sheet would not say what it does.
    Opacity,
    /// A `u8` in px: `2px`.
    Byte,
    /// A bare `u8`, no unit: `1` — M82/T82.3, for a table index
    /// (`background-fill`). Not [`Takes::Byte`], which is a length in px:
    /// `background-fill: 1px` would mean nothing.
    Index,
    /// A `Color` — a hex colour, or a colour function evaluated here
    /// (`colour.rs`, M62/T62.2) — or a palette role (the property's `role`
    /// setter).
    Colour,
    Align,
    Cursor,
    /// `wrap`, `clip` or `ellipsis` — M80/T80.3.
    Overflow,
    /// `start`, `center` or `end` — M63/T63.3.
    TextAlign,
    /// A [`Justify`] keyword — M64/T64.9.
    Justify,
    /// `visible` or `clip` — M64/T64.11, CSS's `overflow`. Not
    /// [`Takes::Overflow`], which is `text-overflow`'s.
    BoxOverflow,
    /// `none`, `underline` or `line-through` — M64/T64.12.
    TextDecoration,
    /// The gap between a flow's lines — M64/T64.9: a whole number of px
    /// from 0 to 254, which is what the core stores
    /// (`fulgurite::style::LineGap`); a fraction, a negative value or one
    /// past 254 is refused rather than rounded, as [`Takes::Byte`] refuses.
    LineGap,
    Bool,
    /// A size limit — M63/T63.1: a whole number of px from 1 to 65,535, or
    /// `none`, for `Patch::min_width` and its siblings. **`0px` is refused**:
    /// the core stores a limit as whole px with `0` meaning none
    /// (`fulgurite::style::Limits`), so `max-width: 0px` would mean no
    /// maximum; `none` says that, and `width: 0px` says the other. A
    /// fraction is refused rather than rounded, as `Takes::Millis` is.
    Limit,
    /// An aspect ratio — M63/T63.1: `16 / 9`, a positive number (`1.5`),
    /// or `auto` for none. Refused when no fraction of two whole numbers up
    /// to 255 is within 0.1% of it, because the core stores the ratio as
    /// that fraction (`fulgurite::style::Limits::ratio_of`).
    Ratio,
    /// A duration in ms, a multiple of 10 from 0 to 2,550: `150ms` —
    /// M86/T86.1. Refused rather than rounded, because the setter would
    /// round it to tens of ms and the sheet would not say what it does.
    Millis,
    /// `box-shadow` — M63/T63.6: one length (`12px`, the blur, with
    /// today's drop of 0.35 × it), `none`, or CSS's `<x> <y> <blur>
    /// [<colour>]`. **Every form replaces the whole shadow** (M100/T100.32,
    /// Q5 (a)), as CSS's one property does: it lowers to three setters
    /// ([`ALSO`]): the full form to `shadow` for the blur, `shadow_offset`
    /// and `shadow_color` (the default, [`SHADOW_COLOR`], when none is
    /// written); the one length and `none` to `box_shadow` ([`Val::ShadowDrop`]),
    /// which writes the blur, the drop and the default colour. So a later
    /// short form keeps nothing of an earlier full one. **CSS's fourth length, the
    /// spread, is refused by name**: the renderer grows no box before
    /// blurring, and its `spread` is CSS's blur. The offsets are whole px
    /// from -127 to 127, which is what the core stores
    /// (`fulgurite::style::ShadowOffset`); the blur is not negative; the
    /// colour is a literal or a colour function, not a palette role.
    BoxShadow,
}

impl Takes {
    fn describe(self) -> &'static str {
        match self {
            Takes::Length => {
                "a length, a px one not negative: `12px`, `fixed(12px)`, `fill`, `fill(2)`, `flexible`, \
                 `flexible(2)` or `shrink`"
            }
            Takes::Edges => {
                "one to four lengths in px, none negative, in CSS order: `4px`, `4px 8px`, `4px 8px 2px 1px`"
            }
            Takes::Px => "a length in px, like `12px`",
            Takes::Edge => "a length in px, not negative, like `4px`",
            Takes::MarginEdges => {
                "one to four whole numbers of px from 0 to 255, in CSS order: `4px`, `4px 8px`, `4px 8px 2px 1px`"
            }
            Takes::MarginEdge => "a whole number of px from 0 to 255, like `8px`",
            Takes::Number => "a bare number, like `600` or `0.5`",
            Takes::Dim => "a number from 0 to 1, like `0.07`",
            Takes::Weight => "a weight from 1 to 1000, like `600`",
            Takes::LineHeight => "a ratio of the font size from 0.0625 to 15.9375, like `1.5`",
            Takes::Opacity => "a number from 0 to 1 or a percentage, like `0.5` or `50%`",
            Takes::Byte => "a whole number of px from 0 to 255, like `2px`",
            Takes::Index => "a whole number from 0 to 255, no unit, like `1`, or the name of an `@fills` entry",
            Takes::Colour => {
                "a colour: `#rrggbb`, `#rrggbbaa`, `rgb(..)`, `rgba(..)`, `oklch(..)`, `color(..)`, or a palette role like `$accent`"
            }
            Takes::Align => "`start`, `center`, `end` or `fill`",
            Takes::Cursor => {
                "`default`, `text`, `pointer`, `grab`, `grabbing`, `col-resize`, `row-resize` or `not-allowed`"
            }
            Takes::Overflow => "`wrap`, `clip` or `ellipsis`",
            Takes::TextAlign => "`start`, `center` or `end`",
            Takes::Justify => "`start`, `center`, `end`, `space-between`, `space-around` or `space-evenly`",
            Takes::BoxOverflow => "`visible` or `clip`",
            Takes::TextDecoration => "`none`, `underline` or `line-through`",
            Takes::LineGap => "a whole number of px from 0 to 254, like `12px`",
            Takes::Bool => "`true` or `false`",
            Takes::Millis => "a duration in ms, a multiple of 10 from 0 to 2550, like `150ms` or `0.15s`",
            Takes::Limit => "a whole number of px from 1 to 65535, like `320px`, or `none`",
            Takes::Ratio => "a ratio: `16 / 9`, a positive number like `1.5`, or `auto`",
            Takes::BoxShadow => {
                "a blur in px, like `12px`, `none`, or `<x> <y> <blur> <colour>`: whole px from -127 to 127 for \
                 the offset, a blur not negative, like `0px 4px 8px rgb(0 0 0 / 30%)`"
            }
        }
    }
}

/// One declaration v1 accepts.
#[derive(Clone, Copy, Debug)]
pub struct Property {
    /// The `.lss` name.
    pub name: &'static str,
    /// The `Patch` setter it calls.
    pub setter: &'static str,
    /// The setter a palette role calls instead, for a colour.
    pub role_setter: Option<&'static str>,
    pub takes: Takes,
}

/// **The property table**: every declaration v1 accepts, and the `Patch`
/// setter it lowers to. CSS-shaped names where CSS has one.
///
/// The parsed source index reads the `setter:` and `role_setter:` strings
/// of this `const` to prove every `Patch` setter has a declaration
/// (`tools/source-index/tests/lss_setters.rs`), whatever the layout.
pub const PROPERTIES: &[Property] = &[
    Property { name: "width", setter: "width", role_setter: None, takes: Takes::Length },
    Property { name: "height", setter: "height", role_setter: None, takes: Takes::Length },
    Property { name: "padding", setter: "padding", role_setter: None, takes: Takes::Edges },
    // M62/T62.1: the longhands, composing with `padding` in declaration
    // order; refused below zero, as the shorthand is (R-lss-5).
    Property { name: "padding-top", setter: "padding_top", role_setter: None, takes: Takes::Edge },
    Property { name: "padding-right", setter: "padding_right", role_setter: None, takes: Takes::Edge },
    Property { name: "padding-bottom", setter: "padding_bottom", role_setter: None, takes: Takes::Edge },
    Property { name: "padding-left", setter: "padding_left", role_setter: None, takes: Takes::Edge },
    // M63/T63.2: the space the parent leaves around a node, in T62.1's
    // shape; whole px from 0 to 255, which is what the core stores.
    Property { name: "margin", setter: "margin", role_setter: None, takes: Takes::MarginEdges },
    Property { name: "margin-top", setter: "margin_top", role_setter: None, takes: Takes::MarginEdge },
    Property { name: "margin-right", setter: "margin_right", role_setter: None, takes: Takes::MarginEdge },
    Property { name: "margin-bottom", setter: "margin_bottom", role_setter: None, takes: Takes::MarginEdge },
    Property { name: "margin-left", setter: "margin_left", role_setter: None, takes: Takes::MarginEdge },
    // M63/T63.1: the size limits and the ratio, clamping the node's own box.
    Property { name: "min-width", setter: "min_width", role_setter: None, takes: Takes::Limit },
    Property { name: "max-width", setter: "max_width", role_setter: None, takes: Takes::Limit },
    Property { name: "min-height", setter: "min_height", role_setter: None, takes: Takes::Limit },
    Property { name: "max-height", setter: "max_height", role_setter: None, takes: Takes::Limit },
    Property { name: "aspect-ratio", setter: "aspect_ratio", role_setter: None, takes: Takes::Ratio },
    // Not negative (M95/T95.6, R-i-style-1): the core repairs a negative
    // gap to 0 (R-core-style-3), so a sheet that wrote one would not do
    // what it says, as a negative padding edge would not (T91.44).
    Property { name: "spacing", setter: "spacing", role_setter: None, takes: Takes::Edge },
    // M64/T64.9: CSS's names. `justify-content` spreads a derived row's or
    // column's free main-axis space; `row-gap` is the gap between a wrap's
    // or grid's lines (`spacing` stays the gap along one, which is why
    // `column-gap` is an alias of it below).
    Property { name: "justify-content", setter: "justify", role_setter: None, takes: Takes::Justify },
    Property { name: "row-gap", setter: "line_gap", role_setter: None, takes: Takes::LineGap },
    // M64/T64.10: CSS's name, a child's own cross alignment in a derived
    // row, column or stack, over the parent's `align`. No `auto`: a rule
    // that wants the parent's alignment sets none.
    Property { name: "align-self", setter: "align_self", role_setter: None, takes: Takes::Align },
    Property { name: "align", setter: "align", role_setter: None, takes: Takes::Align },
    // M64/T64.11: CSS's name, whether a derived container clips its
    // children to its box; a hand-written one keeps its type's answer.
    Property { name: "overflow", setter: "box_overflow", role_setter: None, takes: Takes::BoxOverflow },
    Property { name: "visible", setter: "visible", role_setter: None, takes: Takes::Bool },
    Property { name: "cursor", setter: "cursor", role_setter: None, takes: Takes::Cursor },
    Property { name: "focus-ring", setter: "focus_ring", role_setter: None, takes: Takes::Byte },
    Property { name: "color", setter: "color", role_setter: Some("color_role"), takes: Takes::Colour },
    Property { name: "background", setter: "background", role_setter: Some("background_role"), takes: Takes::Colour },
    Property { name: "border-width", setter: "border_width", role_setter: None, takes: Takes::Byte },
    Property { name: "border-color", setter: "border_color", role_setter: Some("border_color_role"), takes: Takes::Colour },
    Property { name: "border-radius", setter: "radius", role_setter: None, takes: Takes::Px },
    // Not negative either (M95/T95.6, R-i-style-1): no measurer can lay a
    // negative size out, and the core repairs one to the type's default.
    Property { name: "font-size", setter: "font_size", role_setter: None, takes: Takes::Edge },
    Property { name: "font-weight", setter: "font_weight", role_setter: None, takes: Takes::Weight },
    // M63/T63.6: one length (the blur, dropped as before) or CSS's
    // `<x> <y> <blur> <colour>`, which also calls `ALSO`'s setters.
    Property { name: "box-shadow", setter: "shadow", role_setter: None, takes: Takes::BoxShadow },
    Property { name: "pressed-dim", setter: "pressed_dim", role_setter: None, takes: Takes::Dim },
    Property { name: "hover-dim", setter: "hover_dim", role_setter: None, takes: Takes::Dim },
    Property { name: "disabled", setter: "disabled", role_setter: None, takes: Takes::Bool },
    // M80/T80.2: a ratio of the font size, as CSS's unitless
    // `line-height` is; the cascade rounds it to sixteenths.
    Property { name: "line-height", setter: "line_height", role_setter: None, takes: Takes::LineHeight },
    // M82/T82.3: an index into the program's fill table, its own
    // declaration and not an overload of `background` (M24).
    Property { name: "background-fill", setter: "background_fill", role_setter: None, takes: Takes::Index },
    // M80/T80.3: CSS's name. `wrap` has no CSS spelling under this
    // property (CSS wraps by `white-space`), and is the default.
    Property { name: "text-overflow", setter: "overflow", role_setter: None, takes: Takes::Overflow },
    // M63/T63.3: CSS's name, per line inside the text's box; `Label` reads
    // it, and the sheet lint reports it on any other kind.
    Property { name: "text-align", setter: "text_align", role_setter: None, takes: Takes::TextAlign },
    // M64/T64.12: CSS's name and its line keywords; `Label` reads it, and
    // the renderer draws the line at the face's own position.
    Property { name: "text-decoration", setter: "text_decoration", role_setter: None, takes: Takes::TextDecoration },
    // M86/T86.1: CSS's name. One duration for hover, press and the focus
    // ring alike; there is no `transition-property` or timing function.
    Property { name: "transition-duration", setter: "transition_ms", role_setter: None, takes: Takes::Millis },
    // M63/T63.4: CSS's name and value forms. Colour-multiply, not a layer
    // (`fulgurite::display::Faded`); applied by the node's parent.
    Property { name: "opacity", setter: "opacity", role_setter: None, takes: Takes::Opacity },
];

/// A setter a property calls **beside** its own [`Property::setter`] —
/// M63/T63.6.
#[derive(Clone, Copy, Debug)]
pub struct Also {
    /// The `.lss` name, a [`PROPERTIES`] row's.
    pub property: &'static str,
    /// The further `Patch` setter it may call.
    pub also_setter: &'static str,
}

/// **The setters a declaration calls beyond its row's one** — M63/T63.6.
///
/// [`PROPERTIES`] maps a property to one setter, and every other property
/// lowers to exactly that call. `box-shadow` sets three fields in every
/// form (M100/T100.32): the full form's blur goes through the row's
/// `shadow` and its offset and colour through `shadow_offset` and
/// `shadow_color`; the one length and `none` through `box_shadow`, which
/// writes all three. The parsed source index reads the `also_setter:`
/// strings beside the table's (`tools/source-index/tests/lss_setters.rs`), and `tests/lss_parity.rs` requires the every-variant sheet
/// to set each one.
pub const ALSO: &[Also] = &[
    Also { property: "box-shadow", also_setter: "shadow_offset" },
    Also { property: "box-shadow", also_setter: "box_shadow" },
    Also { property: "box-shadow", also_setter: "shadow_color" },
];

/// What an alias tells the author — M62/T62.4.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Alias {
    /// The property `.lss` spells it as: `did you mean `…`?`.
    Use(&'static str),
    /// `.lss` has no such property; the hint says what to do instead.
    Missing(&'static str),
}

/// **Names a CSS (or Lumen) writer reaches for that `.lss` spells
/// differently, or does not have** — a hint the edit distance cannot find.
/// Lumen's CSS alias table (`lumen-style/src/properties.rs`), adopted
/// by M62/T62.4 and turned the right way round where the two disagree:
/// Lumen's property is `shadow` and its alias `box-shadow`, so its row
/// `box-shadow → shadow` would refuse a property this table accepts
/// (`docs/plan-lss-selectors.md` §6 item 3). **An alias is an error with a
/// suggestion, never accepted** — Lumen's reasoning, and it keeps one
/// spelling per property. A misspelt alias is followed too:
/// `background-colour` is near `background-color`, so it suggests
/// `background`.
///
/// Two tests hold the table, ported from Lumen's: every `Use` names a
/// property in [`PROPERTIES`], and no alias is itself a property, which is
/// what catches a row left behind when a property lands (M63's `margin`
/// and `opacity`).
pub const ALIASES: &[(&str, Alias)] = &[
    ("gap", Alias::Use("spacing")),
    // M64/T64.9: the gap along a line is `spacing`, one spelling.
    ("column-gap", Alias::Use("spacing")),
    ("radius", Alias::Use("border-radius")),
    ("background-color", Alias::Use("background")),
    ("shadow", Alias::Use("box-shadow")),
    // Lumen's physical inset longhands (its `inset-left` and so on): no
    // positioning here, so the hint says that, rather than send the
    // author to a Lumen name that is refused too.
    ("left", Alias::Missing("v1 has no positioning: a node is placed by its parent's layout")),
    ("top", Alias::Missing("v1 has no positioning: a node is placed by its parent's layout")),
    ("right", Alias::Missing("v1 has no positioning: a node is placed by its parent's layout")),
    ("bottom", Alias::Missing("v1 has no positioning: a node is placed by its parent's layout")),
    ("inset", Alias::Missing("v1 has no positioning: a node is placed by its parent's layout")),
    // Lumen's `mix-blend-mode → blend-mode`; neither exists here.
    ("mix-blend-mode", Alias::Missing("v1 has no blend mode")),
    ("blend-mode", Alias::Missing("v1 has no blend mode")),
    // M64/T64.12: a palette carries the selection's colour, not a node.
    (
        "selection-color",
        Alias::Missing("a selection's colour is the palette's: set `selection` in an `@theme` block, like `@theme light { selection: #2f6bff40; }`"),
    ),
    // M64/T64.16: what stays Lumen's alone after M64
    // (`docs/plan-lss-parity.md` §7), each refused with its reason, which
    // a bare "unknown property" did not give. The layout axes are Q2 (a).
    ("display", Alias::Missing(AXIS)),
    ("flex-direction", Alias::Missing(AXIS)),
    ("flex-wrap", Alias::Missing(AXIS)),
    ("grid-template-columns", Alias::Missing(AXIS)),
    ("grid-template-rows", Alias::Missing(AXIS)),
    ("grid-row", Alias::Missing(AXIS)),
    ("grid-column", Alias::Missing(AXIS)),
    ("align-items", Alias::Use("align")),
    ("position", Alias::Missing("v1 has no positioning: a node is placed by its parent's layout")),
    ("z-index", Alias::Missing("v1 has no z-index: paint order is tree order")),
    ("flex-grow", Alias::Missing("a share of the free space is a length: `width: fill(2)` or `flexible(2)`")),
    ("flex-shrink", Alias::Missing(SHRINK)),
    ("flex-basis", Alias::Missing("the basis is `width` or `height`")),
    ("transform", Alias::Missing(LAYER)),
    ("transform-origin", Alias::Missing(LAYER)),
    ("filter", Alias::Missing(LAYER)),
    ("backdrop-filter", Alias::Missing("v1 has no offscreen layer to filter: the backdrop filter is the `Glass` widget")),
    ("font-family", Alias::Missing(FONT)),
    ("font-style", Alias::Missing(FONT)),
    ("letter-spacing", Alias::Missing(FONT)),
    ("font-features", Alias::Missing(FONT)),
    ("font-feature-settings", Alias::Missing(FONT)),
    ("font-variation", Alias::Missing(FONT)),
    ("font-variation-settings", Alias::Missing(FONT)),
    ("border-top", Alias::Missing(SIDES)),
    ("border-right", Alias::Missing(SIDES)),
    ("border-bottom", Alias::Missing(SIDES)),
    ("border-left", Alias::Missing(SIDES)),
    ("transition", Alias::Missing(MOTION)),
    ("transition-property", Alias::Missing(MOTION)),
    ("animation", Alias::Missing(MOTION)),
];

/// The reasons [`ALIASES`] gives for what stays Lumen's (M64/T64.16).
const AXIS: &str = "v1 has no layout axis as style: a container's axis is the derive's, \
                    `#[widget(row)]`, `column`, `stack`, `wrap` or `grid`";
const SHRINK: &str = "a derived row lays each child out once, so nothing shrinks: \
                      use `flexible` or a `max-width`";
const LAYER: &str = "v1 has no offscreen layer, which a transform or a filter needs";
const FONT: &str = "v1 has one font family, and weight is its only typographic axis";
const SIDES: &str = "v1 has one border for all four sides: `border-width` and `border-color`";
const MOTION: &str = "v1 has `transition-duration` alone, and nothing animates yet";

impl Alias {
    fn hint(self) -> String {
        match self {
            Alias::Use(p) => format!("did you mean `{p}`?"),
            Alias::Missing(h) => h.to_string(),
        }
    }
}

/// The hint for an unknown property: its alias, else the nearest
/// property, else the nearest alias's hint — M62/T62.4. A property and an
/// alias equally near go to the property.
fn property_hint(name: &str) -> Option<String> {
    if let Some((_, a)) = ALIASES.iter().find(|(n, _)| *n == name) {
        return Some(a.hint());
    }
    let mut names: Vec<&str> = PROPERTIES.iter().map(|p| p.name).collect();
    let n_props = names.len();
    names.extend(ALIASES.iter().map(|(n, _)| *n));
    let near = did_you_mean(name, &names)?;
    let k = names.iter().position(|n| *n == near)?;
    Some(if k < n_props { format!("did you mean `{near}`?") } else { ALIASES[k - n_props].1.hint() })
}

/// Parse and lower `src`: every error, or the sheet.
pub fn compile(src: &str) -> Result<Sheet, Vec<Error>> {
    let (sheet, mut errors) = crate::parser::parse(src);
    match lower(&sheet) {
        Ok(s) if errors.is_empty() => Ok(s),
        Ok(_) => Err(errors),
        Err(mut e) => {
            errors.append(&mut e);
            errors.sort_by_key(|e| (e.span.line, e.span.col));
            Err(errors)
        }
    }
}

/// Lower a parsed stylesheet.
pub fn lower(sheet: &ast::Stylesheet) -> Result<Sheet, Vec<Error>> {
    // M64/T64.4: the fill table's names first, as the tokens are, so a
    // rule may name an entry defined below it.
    let fill_names: Vec<&str> = sheet
        .items
        .iter()
        .filter_map(|i| match i {
            Item::Fills(b) => Some(b.entries.iter().map(|e| e.name.as_str())),
            _ => None,
        })
        .flatten()
        .collect();
    let mut cx = Lower { tokens: HashMap::new(), errors: Vec::new(), fill_names };
    // Tokens first, wherever they are written: a rule may use a token
    // defined below it.
    for item in &sheet.items {
        if let Item::Tokens(bs) = item {
            for b in bs {
                cx.define(b);
            }
        }
    }
    let mut out = Sheet { base: Vec::new(), blocks: Vec::new(), themes: Vec::new(), fills: Vec::new(), media: Vec::new() };
    // Every theme the file defines, for a base named before it is defined;
    // and the ones lowered so far, which are the only ones a theme may
    // extend (`None` for one that failed, whose errors are already said).
    let defined: Vec<(&str, Span)> = sheet
        .items
        .iter()
        .filter_map(|i| match i {
            Item::Theme(t) => Some((t.name.as_str(), t.span)),
            _ => None,
        })
        .collect();
    let mut above: Vec<(&str, Option<Theme>)> = Vec::new();
    for item in &sheet.items {
        match item {
            Item::Rule(r) => cx.rule(r, &mut out.base),
            Item::Sheet(s) => {
                if !is_rust_ident(&s.name) {
                    cx.err(
                        s.span,
                        format!(
                            "`@sheet {}`: a sheet's name must be a Rust identifier, because \
                             `include_lss!` selects it by name",
                            s.name
                        ),
                    );
                }
                let mut rules = Vec::new();
                for r in &s.rules {
                    cx.rule(r, &mut rules);
                }
                let media = s.media.iter().filter_map(|m| cx.media(m)).collect();
                out.blocks.push(Block { name: s.name.clone(), rules, media, span: s.span });
            }
            Item::Theme(t) => {
                let theme = cx.theme(t, &above, &defined);
                if let Some(theme) = &theme {
                    out.themes.push(theme.clone());
                }
                above.push((&t.name, theme));
            }
            Item::Fills(b) => {
                for (k, e) in b.entries.iter().enumerate() {
                    if k == MAX_FILLS {
                        cx.err(
                            e.span,
                            format!(
                                "`@fills` has more than {MAX_FILLS} entries: `background-fill` is a byte, and `0` \
                                 is no fill"
                            ),
                        );
                        break;
                    }
                    if let Some(f) = cx.fill(e) {
                        out.fills.push(f);
                    }
                }
            }
            Item::Media(m) => out.media.extend(cx.media(m)),
            Item::Tokens(_) => {}
        }
    }
    if cx.errors.is_empty() {
        Ok(out)
    } else {
        Err(cx.errors)
    }
}

/// The most parts of one class (ids, classes, kinds) a compound may have:
/// the core packs each count into five bits (`fulgurite::Selector::specificity`).
pub const MAX_PARTS: usize = 31;

/// The most steps a selector may have: the core's matcher recurses once
/// per step (`fulgurite::style::MAX_STEPS`).
pub const MAX_STEPS: usize = 8;

/// The important tier's bit, `fulgurite::style`'s `KEY_IMPORTANT`
/// (M64/T64.5): above the three five-bit fields.
pub const KEY_IMPORTANT: u16 = 1 << 15;

/// A selector's specificity, as the core computes it
/// (`fulgurite::Selector::specificity`): ids, classes and kinds over every
/// compound, five bits each, and [`KEY_IMPORTANT`] above them for an
/// important rule (M64/T64.5). The sort below must agree with the core, or
/// `include_lss!`'s emitted sheet fails the core's order check at build
/// time; the shell's parity test compares the two sheets by value.
pub fn specificity(sel: &Sel) -> u16 {
    let count = |f: fn(&Part) -> bool| sel.all_parts().filter(|p| f(p)).count().min(MAX_PARTS) as u16;
    // A state counts as a class, as in CSS (M62/T62.7a).
    let tier = if sel.important { KEY_IMPORTANT } else { 0 };
    tier + count(|p| matches!(p, Part::Id(_))) * 1024
        + count(|p| matches!(p, Part::Class(_) | Part::State(_))) * 32
        + count(|p| matches!(p, Part::Kind(_)))
}

/// **The states v1 has** (M62/T62.7a and T62.7b,
/// `docs/lss-selectors-decision.md` §3.3), by `.lss` name, with the core's
/// `fulgurite::style::StateSet` constant for each: the four input states,
/// then the four widget states a main-table node answers for itself, then
/// M64/T64.6's `:readonly` (a widget state) and `:disabled` (the cascade's
/// two-phase state, `docs/plan-lss-parity.md` Q7).
pub const STATES: &[(&str, &str)] = &[
    ("hovered", "HOVERED"),
    ("pressed", "PRESSED"),
    ("focused", "FOCUSED"),
    ("focus-visible", "FOCUS_VISIBLE"),
    ("checked", "CHECKED"),
    ("unchecked", "UNCHECKED"),
    ("expanded", "EXPANDED"),
    ("collapsed", "COLLAPSED"),
    // M64/T64.6: a text field that edits nothing, a widget state; and the
    // node's own `disabled` as the rules naming no `:disabled` resolved it,
    // which the cascade's second phase matches (Q7).
    ("readonly", "READONLY"),
    ("disabled", "DISABLED"),
    // M64/T64.15: a row's state, on a row template's root, colours only
    // (`docs/lss-selectors-decision.md` §7).
    ("selected", "SELECTED"),
];

/// **What a rule on a row's state may set** (M64/T64.15,
/// `docs/lss-selectors-decision.md` §7): a row's look is per template and
/// painted per row, and nothing else of a row's style is per instance.
pub const ROW_PROPERTIES: &[&str] = &["background", "color", "border-color"];

/// The row states (M64/T64.15): `:hovered` and `:selected`, which a rule
/// on a row template's root may name.
pub const ROW_STATES: &[&str] = &["hovered", "selected"];

/// States Lumen has that v1 does not, and why — each a named error rather
/// than an unknown word. M64 kept them refused until a widget models them
/// (`docs/plan-lss-parity.md` Q8).
const LATER_STATES: &[(&str, &str)] = &[
    ("mixed", "no widget models a mixed state yet"),
    ("required", "no widget models it yet"),
    ("invalid", "no widget models it yet"),
    ("busy", "no widget models it yet"),
];

/// The `fulgurite::style::StateSet` constant a v1 state lowers to.
pub fn state_const(name: &str) -> Option<&'static str> {
    STATES.iter().find(|(n, _)| *n == name).map(|(_, c)| *c)
}

impl Sheet {
    /// The `@theme` block `name` names, or why there is none.
    pub fn theme(&self, name: &str) -> Result<&Theme, String> {
        self.themes.iter().find(|t| t.name == name).ok_or_else(|| {
            let have: Vec<String> = self.themes.iter().map(|t| format!("`{}`", t.name)).collect();
            if have.is_empty() {
                format!("no `@theme {name}`: the file has no `@theme` blocks")
            } else {
                format!("no `@theme {name}`: the file has {}", have.join(", "))
            }
        })
    }

    /// The rules of the sheet `block` names — the top-level rules and
    /// then the block's — or the top-level rules alone for `None`, **in the
    /// cascade's order**: stably sorted by [`specificity`] (M62/T62.5), the
    /// important tier last (M64/T64.5), so
    /// a `fulgurite::Stylesheet` can take them as they are. Declaration
    /// order breaks ties, and the block's rules come after the top-level
    /// ones, so a block's rule wins a tie of specificity with a top-level
    /// one.
    pub fn select(&self, block: Option<&str>) -> Result<Vec<&Rule>, String> {
        let mut rules: Vec<&Rule> = self.base.iter().collect();
        if let Some(name) = block {
            match self.blocks.iter().find(|b| b.name == name) {
                Some(b) => rules.extend(b.rules.iter()),
                None => {
                    let have: Vec<String> = self.blocks.iter().map(|b| format!("`{}`", b.name)).collect();
                    return Err(if have.is_empty() {
                        format!("no `@sheet {name}`: the file has no `@sheet` blocks")
                    } else {
                        format!("no `@sheet {name}`: the file has {}", have.join(", "))
                    });
                }
            }
        }
        rules.sort_by_key(|r| specificity(&r.selector));
        Ok(rules)
    }

    /// Every rule in the file, whichever block it is in — what
    /// `include_lss!` checks against the tree, so a mistake in a block no
    /// invocation selects is still a build error. A media block's rules
    /// too (M64/T64.7).
    pub fn all_rules(&self) -> impl Iterator<Item = &Rule> {
        self.base
            .iter()
            .chain(self.blocks.iter().flat_map(|b| b.rules.iter()))
            .chain(self.media.iter().flat_map(|m| m.rules.iter()))
            .chain(self.blocks.iter().flat_map(|b| b.media.iter().flat_map(|m| m.rules.iter())))
    }

    /// The `@media` blocks of the sheet `block` names — the top-level
    /// blocks and then the block's own — or the top-level ones alone for
    /// `None`, in file order (M64/T64.7): what `include_lss_media!` emits
    /// beside `include_lss!`'s rules for the same name. A block's rules are
    /// in the cascade's order; the host sorts again when it composes.
    pub fn select_media(&self, block: Option<&str>) -> Result<Vec<&Media>, String> {
        let mut out: Vec<&Media> = self.media.iter().collect();
        if let Some(name) = block {
            // The same refusal `select` gives.
            self.select(Some(name))?;
            if let Some(b) = self.blocks.iter().find(|b| b.name == name) {
                out.extend(b.media.iter());
            }
        }
        Ok(out)
    }
}

struct Lower<'a> {
    tokens: HashMap<&'a str, &'a ast::Binding>,
    errors: Vec<Error>,
    /// The `@fills` entries' names, in table order (M64/T64.4).
    fill_names: Vec<&'a str>,
}

impl<'a> Lower<'a> {
    fn err(&mut self, span: Span, msg: impl Into<String>) {
        self.errors.push(Error::new(span, msg));
    }

    fn define(&mut self, b: &'a ast::Binding) {
        if let Some(role) = Role::from_keyword(&b.name) {
            self.err(
                b.span,
                format!(
                    "`@tokens` name `{}` shadows the palette role `${}`: a colour written through it \
                     would stop following the palette -- rename the token (docs/plan-lss.md §2.1)",
                    b.name,
                    role.keyword()
                ),
            );
            return;
        }
        if contains_var(&b.value) {
            self.err(b.span, format!("token `${}`: a token's value cannot name another token", b.name));
            return;
        }
        // **Across blocks too** (M91/T91.44, R-lss-6): the parser refuses a
        // name defined twice in one `@tokens` block, and a second block
        // used to overwrite the first in silence.
        if let Some(first) = self.tokens.get(b.name.as_str()) {
            let (line, col) = (first.span.line, first.span.col);
            self.err(b.span, format!("token `${}` is defined twice (first at {line}:{col})", b.name));
            return;
        }
        self.tokens.insert(&b.name, b);
    }

    /// `@theme`: its base resolved, each binding a role, each value a
    /// colour — M62/T62.3. `above` is the themes lowered before this one,
    /// `defined` every theme the file has.
    fn theme(
        &mut self,
        t: &'a ast::ThemeBlock,
        above: &[(&str, Option<Theme>)],
        defined: &[(&str, Span)],
    ) -> Option<Theme> {
        let name = t.name.as_str();
        let (base, extends, mut roles) = match (Base::from_name(name), &t.extends) {
            (Some(b), None) => (b, None, Vec::new()),
            (Some(_), Some((e, span))) => {
                self.err(
                    *span,
                    format!(
                        "`@theme {name} extends {e}`: `{name}` is a core palette's name, and a core theme starts \
                         from its own palette -- drop `extends {e}`, or give the theme a name of its own"
                    ),
                );
                return None;
            }
            (None, None) => {
                let hint = did_you_mean(name, THEMES).map(|n| format!("did you mean `{n}`? ")).unwrap_or_default();
                self.err(
                    t.span,
                    format!(
                        "`@theme {name}`: {hint}a theme of its own name says what it starts from -- write \
                         `@theme {name} extends <base>`, where the base is `light`, `dark`, `high-contrast` or a \
                         theme defined above it"
                    ),
                );
                return None;
            }
            (None, Some((e, span))) => {
                let e = e.as_str();
                if let Some((_, prior)) = above.iter().find(|(n, _)| *n == e) {
                    // The file's theme, which wins over a core palette of
                    // the same name.
                    let prior = prior.as_ref()?;
                    (prior.base, Some(e.to_string()), prior.roles.clone())
                } else if e == name {
                    self.err(*span, format!("`@theme {name} extends {name}`: a theme cannot extend itself"));
                    return None;
                } else if let Some((_, at)) = defined.iter().find(|(n, _)| *n == e) {
                    self.err(
                        *span,
                        format!(
                            "`@theme {name} extends {e}`: `@theme {e}` is defined below it (at {}:{}), and a theme \
                             extends only a core palette or a theme defined above it, so a chain cannot loop -- \
                             move `@theme {e}` above `@theme {name}`",
                            at.line, at.col
                        ),
                    );
                    return None;
                } else if let Some(b) = Base::from_name(e) {
                    (b, None, Vec::new())
                } else {
                    let mut names: Vec<&str> = THEMES.to_vec();
                    names.extend(above.iter().map(|(n, _)| *n).filter(|n| !THEMES.contains(n)));
                    let hint = did_you_mean(e, &names).map(|n| format!("did you mean `{n}`? ")).unwrap_or_default();
                    let have: Vec<String> = names.iter().map(|n| format!("`{n}`")).collect();
                    self.err(
                        *span,
                        format!(
                            "`@theme {name} extends {e}`: no theme `{e}` to extend; {hint}a base is a core palette or \
                             a theme defined above it: {}",
                            have.join(", ")
                        ),
                    );
                    return None;
                }
            }
        };
        let mut ok = true;
        for b in &t.roles {
            let Some(role) = Role::from_keyword(&b.name) else {
                let names: Vec<&str> = Role::ALL.iter().map(|r| r.keyword()).collect();
                let msg = match did_you_mean(&b.name, &names) {
                    Some(n) => format!("`{}` is not a palette role; did you mean `{n}`?", b.name),
                    None => format!("`{}` is not a palette role", b.name),
                };
                self.err(b.span, msg);
                ok = false;
                continue;
            };
            // A role is a colour, so a role's value is one: a hex colour,
            // a colour function, or a token holding either. Not another
            // role: the theme is what roles resolve against.
            let prop = Property { name: role.keyword(), setter: "", role_setter: None, takes: Takes::Colour };
            let value = match self.resolve(&b.value, b.span, &prop) {
                Resolved::Value(v) => v,
                Resolved::Role(r) => {
                    self.err(
                        b.span,
                        format!(
                            "`{}: ${}`: a theme's role is a colour, not another role -- the theme is what roles \
                             resolve against",
                            b.name,
                            r.keyword()
                        ),
                    );
                    ok = false;
                    continue;
                }
                Resolved::Failed => {
                    ok = false;
                    continue;
                }
            };
            let colour = match &value {
                Value::Color(c) => Ok(*c),
                Value::Function(name, args) if crate::colour::is_colour_function(name) => {
                    crate::colour::evaluate(name, args).map_err(|m| format!("`{}`: {m}", b.name))
                }
                other => Err(format!("`{}` takes {}, not `{other}`", b.name, Takes::Colour.describe())),
            };
            match colour {
                Ok(c) => roles.push((role, c)),
                Err(m) => {
                    self.err(b.span, m);
                    ok = false;
                }
            }
        }
        ok.then(|| Theme { name: t.name.clone(), base, extends, roles, span: t.span })
    }

    /// `@media`, lowered (M64/T64.7): each query's conditions merged into
    /// one set of bounds, the rules lowered as the top level's are. A
    /// feature v1 lacks, a value its feature cannot take, and a query no
    /// viewport can meet are each refused at their `line:col`.
    fn media(&mut self, m: &ast::MediaBlock) -> Option<Media> {
        let mut any = Vec::new();
        let mut ok = true;
        for q in &m.queries {
            match self.query(q) {
                Some(q) => any.push(q),
                None => ok = false,
            }
        }
        let mut rules = Vec::new();
        for r in &m.rules {
            self.rule(r, &mut rules);
        }
        (ok && !any.is_empty()).then_some(Media { any, rules, span: m.span })
    }

    fn query(&mut self, q: &ast::MediaQuery) -> Option<Query> {
        use ast::MediaValue;
        let mut out = Query::ALL;
        let mut ok = true;
        for c in &q.conds {
            let f = c.feature.as_str();
            let (axis, bound) = match f.split_once('-') {
                Some(("min", a)) => (a, Some(true)),
                Some(("max", a)) => (a, Some(false)),
                _ => (f, None),
            };
            match (axis, &c.value) {
                ("width" | "height" | "resolution", MediaValue::Number(n, unit)) => {
                    let scale = axis == "resolution";
                    let unit_ok = if scale { unit == "dppx" || unit == "x" } else { unit == "px" };
                    let v = f32_of(n).filter(|v| v.is_finite() && *v >= 0.0 && (!scale || *v > 0.0));
                    let v = match (unit_ok, v) {
                        (true, Some(v)) => v,
                        _ => {
                            let takes = if scale { "a positive resolution in `dppx` (or `x`), as in `2dppx`" } else { "a non-negative length in `px`" };
                            self.err(c.value_span, format!("`{f}` takes {takes}, not `{n}{unit}`"));
                            ok = false;
                            continue;
                        }
                    };
                    let (lo, hi) = match axis {
                        "width" => (&mut out.min_width, &mut out.max_width),
                        "height" => (&mut out.min_height, &mut out.max_height),
                        _ => (&mut out.min_scale, &mut out.max_scale),
                    };
                    if bound != Some(false) {
                        *lo = lo.max(v);
                    }
                    if bound != Some(true) {
                        *hi = hi.min(v);
                    }
                }
                ("width" | "height" | "resolution", MediaValue::Word(w)) => {
                    self.err(c.value_span, format!("`{f}` takes a number, not `{w}`"));
                    ok = false;
                }
                ("prefers-color-scheme", v) if bound.is_none() => {
                    let s = match v {
                        MediaValue::Word(w) if w != "any" && Scheme::from_keyword(w).is_some() => {
                            Scheme::from_keyword(w).expect("just found")
                        }
                        MediaValue::Word(w) => {
                            self.err(c.value_span, format!("`prefers-color-scheme` is `light` or `dark`, not `{w}`"));
                            ok = false;
                            continue;
                        }
                        MediaValue::Number(n, u) => {
                            self.err(c.value_span, format!("`prefers-color-scheme` is `light` or `dark`, not `{n}{u}`"));
                            ok = false;
                            continue;
                        }
                    };
                    if out.scheme != Scheme::Any && out.scheme != s {
                        self.err(c.span, "this query asks for both `light` and `dark`, so it can never match");
                        ok = false;
                    }
                    out.scheme = s;
                }
                _ => {
                    let msg = match f {
                        "pointer" | "any-pointer" | "hover" | "any-hover" | "platform" => format!(
                            "`({f}: ..)` is not a v1 media feature: a build knows its platform and its pointer, and \
                             `cfg` is the tool for that (docs/plan-lss-parity.md T64.7)"
                        ),
                        _ => {
                            let hint = did_you_mean(f, MEDIA_FEATURES).map(|d| format!(" -- did you mean `{d}`?")).unwrap_or_default();
                            format!(
                                "unknown media feature `{f}`: v1 has `width`, `height` and `resolution` (each with \
                                 `min-` and `max-`) and `prefers-color-scheme`{hint}"
                            )
                        }
                    };
                    self.err(c.span, msg);
                    ok = false;
                }
            }
        }
        for (name, lo, hi) in [
            ("width", out.min_width, out.max_width),
            ("height", out.min_height, out.max_height),
            ("resolution", out.min_scale, out.max_scale),
        ] {
            if ok && lo > hi {
                self.err(q.span, format!("this query can never match: its least `{name}` ({lo}) is above its greatest ({hi})"));
                ok = false;
            }
        }
        ok.then_some(out)
    }

    /// One rule per selector; and **an `!important` declaration split off
    /// into a rule of its own** (M64/T64.5), right after it, with the same
    /// selector in the important tier ([`Sel::important`]). The unimportant
    /// declarations keep their rule and its place; a rule whose every
    /// declaration is important lowers to the important rule alone, and a
    /// rule with none lowers as before. [`Sheet::select`] sorts the tier
    /// above every unimportant rule.
    fn rule(&mut self, r: &ast::Rule, out: &mut Vec<Rule>) {
        let (mut setters, mut loud) = (Vec::new(), Vec::new());
        for d in &r.declarations {
            let s = self.declaration(d);
            if d.important {
                loud.extend(s);
            } else {
                setters.extend(s);
            }
        }
        let quiet = !r.declarations.iter().all(|d| d.important) || r.declarations.is_empty();
        for sel in &r.selectors {
            if let Some(selector) = self.selector(sel) {
                // M64/T64.15: `:selected` is a row's state, so its rule is a
                // row rule, colours only.
                if selector.names_selected() {
                    if !selector.row_shaped() {
                        self.err(
                            sel.span,
                            format!(
                                "`{sel}`: `:selected` is a row's state, on a row template's root -- it stands in \
                                 the subject, beside no state but `:hovered`, and no step of the selector names \
                                 a state (docs/lss-selectors-decision.md §7)"
                            ),
                        );
                        continue;
                    }
                    if let Some(d) = r.declarations.iter().find(|d| !ROW_PROPERTIES.contains(&d.property.as_str())) {
                        self.err(
                            d.span,
                            format!(
                                "`{sel}` sets `{}`: a rule on a row's state may set only `background`, `color` \
                                 and `border-color` -- a row's look is per template and painted per row, and \
                                 nothing else of a row's style is per instance (docs/lss-selectors-decision.md §7)",
                                d.property
                            ),
                        );
                        continue;
                    }
                }
                // M64/T64.6 (Q7): the cascade resolves `disabled` from the
                // rules that name no `:disabled`, then matches these.
                if selector.subject.iter().any(|p| matches!(p, Part::State(n) if n == "disabled")) {
                    if let Some(d) = r.declarations.iter().find(|d| self.sets_disabled(d)) {
                        self.err(
                            d.span,
                            format!(
                                "`{sel}` sets `disabled`: a `:disabled` rule may not -- the cascade resolves \
                                 `disabled` from the rules that name no `:disabled`, then applies these, and one \
                                 that set it would decide its own match"
                            ),
                        );
                        continue;
                    }
                }
                if quiet {
                    out.push(Rule { selector: selector.clone(), setters: setters.clone(), span: sel.span });
                }
                if r.declarations.iter().any(|d| d.important) {
                    out.push(Rule { selector: Sel { important: true, ..selector }, setters: loud.clone(), span: sel.span });
                }
            }
        }
    }

    /// A selector as the core takes it: `*` dropped beside other parts of
    /// a compound, and refused past [`MAX_PARTS`] of one class (which
    /// would saturate the core's specificity) or past [`MAX_STEPS`] steps.
    fn selector(&mut self, sel: &ast::Selector) -> Option<Sel> {
        fn cleaned(parts: &[Part]) -> Vec<Part> {
            let mut out: Vec<Part> = parts.iter().filter(|p| **p != Part::Any).cloned().collect();
            if out.is_empty() {
                out.push(Part::Any);
            }
            out
        }
        if sel.ancestors.len() > MAX_STEPS {
            self.err(
                sel.span,
                format!(
                    "`{sel}` has {} combinators: a selector takes at most {MAX_STEPS}, which bounds the \
                     matcher's stack",
                    sel.ancestors.len()
                ),
            );
            return None;
        }
        let out = Sel {
            subject: cleaned(&sel.parts),
            ancestors: sel
                .ancestors
                .iter()
                .map(|s| ast::Step { combinator: s.combinator, parts: cleaned(&s.parts) })
                .collect(),
            important: false,
        };
        for p in out.all_parts() {
            let Part::State(name) = p else { continue };
            if state_const(name).is_some() {
                continue;
            }
            let msg = match LATER_STATES.iter().find(|(n, _)| n == name) {
                Some((_, why)) => format!("`:{name}` is not in v1: {why}"),
                None => {
                    let names: Vec<&str> = STATES.iter().map(|(n, _)| *n).collect();
                    let hint = did_you_mean(name, &names).map(|n| format!("did you mean `:{n}`? ")).unwrap_or_default();
                    format!(
                        "`:{name}` is not a state; {hint}v1's states are `:hovered`, `:pressed`, `:focused`, \
                         `:focus-visible`, `:checked`, `:unchecked`, `:expanded`, `:collapsed`, `:readonly`, \
                         `:disabled` and, on a row, `:selected`"
                    )
                }
            };
            self.err(sel.span, msg);
            return None;
        }
        // M64/T64.6: `:disabled` is resolved for the node being cascaded,
        // and only for it.
        if out.ancestors.iter().any(|s| s.parts.iter().any(|p| matches!(p, Part::State(n) if n == "disabled"))) {
            self.err(
                sel.span,
                format!(
                    "`{sel}`: `:disabled` stands in a selector's subject only -- the cascade resolves a node's \
                     `disabled` when it cascades that node, so an ancestor's is not known to it"
                ),
            );
            return None;
        }
        for (what, f) in [
            ("id", (|p: &Part| matches!(p, Part::Id(_))) as fn(&Part) -> bool),
            // States count as classes, in the specificity and here.
            ("class", |p: &Part| matches!(p, Part::Class(_) | Part::State(_))),
            ("kind", |p: &Part| matches!(p, Part::Kind(_))),
        ] {
            let n = out.all_parts().filter(|p| f(p)).count();
            if n > MAX_PARTS {
                self.err(
                    sel.span,
                    format!(
                        "`{sel}` has {n} {what} parts: a selector takes at most {MAX_PARTS} of each kind, the \
                         most its specificity can count"
                    ),
                );
                return None;
            }
        }
        Some(out)
    }

    /// Whether `d` lowers to the `disabled` setter (M64/T64.6).
    fn sets_disabled(&self, d: &ast::Declaration) -> bool {
        PROPERTIES.iter().find(|p| p.name == d.property).is_some_and(|p| p.setter == "disabled")
    }

    fn declaration(&mut self, d: &ast::Declaration) -> Vec<Setter> {
        let Some(prop) = PROPERTIES.iter().find(|p| p.name == d.property) else {
            let msg = match property_hint(&d.property) {
                Some(h) => format!("unknown property `{}`; {h}", d.property),
                None => format!("unknown property `{}`", d.property),
            };
            self.err(d.span, msg);
            return Vec::new();
        };
        // `$name`: a token's value, or a palette role.
        let value = match self.resolve(&d.value, d.value_span, prop) {
            Resolved::Value(v) => v,
            Resolved::Role(role) => {
                return match prop.role_setter {
                    Some(method) => vec![Setter { method, value: Val::Role(role) }],
                    None => {
                        self.err(
                            d.value_span,
                            format!(
                                "`${}` is a palette role, which is a colour; `{}` takes {}",
                                role.keyword(),
                                prop.name,
                                prop.takes.describe()
                            ),
                        );
                        Vec::new()
                    }
                };
            }
            Resolved::Failed => return Vec::new(),
        };
        // M64/T64.4: a fill table index by the entry's name.
        if let (Takes::Index, Value::Keyword(k)) = (prop.takes, &value) {
            return match self.fill_names.iter().position(|n| n == k) {
                Some(i) => vec![Setter { method: prop.setter, value: Val::U8(i as u8 + 1) }],
                None => {
                    let msg = if self.fill_names.is_empty() {
                        format!("`{}: {k}`: `{k}` names no fill -- the file has no `@fills` table", prop.name)
                    } else {
                        let hint = did_you_mean(k, &self.fill_names).map(|n| format!("did you mean `{n}`? ")).unwrap_or_default();
                        let have: Vec<String> = self.fill_names.iter().map(|n| format!("`{n}`")).collect();
                        format!("`{}: {k}`: `{k}` names no fill; {hint}the file's `@fills` has {}", prop.name, have.join(", "))
                    };
                    self.err(d.value_span, msg);
                    Vec::new()
                }
            };
        }
        // M62/T62.2: a colour function, evaluated here, with its own
        // refusals (`colour.rs`).
        if let (Takes::Colour, Value::Function(name, args)) = (prop.takes, &value) {
            if crate::colour::is_colour_function(name) {
                return match crate::colour::evaluate(name, args) {
                    Ok(c) => vec![Setter { method: prop.setter, value: Val::Color(c) }],
                    Err(m) => {
                        self.err(d.value_span, format!("`{}`: {m}", prop.name));
                        Vec::new()
                    }
                };
            }
        }
        // M63/T63.6: the one declaration that may lower to more than one
        // setter (`ALSO`).
        if prop.takes == Takes::BoxShadow {
            return match box_shadow(&value) {
                Ok(setters) => setters,
                Err(m) => {
                    self.err(d.value_span, format!("`{}` {m}, not `{}`", prop.name, d.value));
                    Vec::new()
                }
            };
        }
        match typed(prop.takes, &value) {
            Some(v) => vec![Setter { method: prop.setter, value: v }],
            None => {
                let via = match &d.value {
                    Value::Var(v) => format!(" (`${v}` is `{value}`)"),
                    _ => String::new(),
                };
                self.err(
                    d.value_span,
                    format!("`{}` takes {}, not `{}`{via}", prop.name, prop.takes.describe(), d.value),
                );
                Vec::new()
            }
        }
    }

    /// Substitute every `$token`. A value that is exactly one role is
    /// returned as the role; a role anywhere else is an error.
    fn resolve(&mut self, v: &Value, span: Span, prop: &Property) -> Resolved {
        if let Value::Var(name) = v {
            if let Some(role) = Role::from_keyword(name) {
                return Resolved::Role(role);
            }
        }
        let mut failed = false;
        let out = self.substitute(v, span, prop, &mut failed);
        if failed {
            Resolved::Failed
        } else {
            Resolved::Value(out)
        }
    }

    fn substitute(&mut self, v: &Value, span: Span, prop: &Property, failed: &mut bool) -> Value {
        match v {
            Value::Var(name) => {
                if let Some(b) = self.tokens.get(name.as_str()) {
                    return b.value.clone();
                }
                if Role::from_keyword(name).is_some() {
                    self.err(
                        span,
                        format!(
                            "`${name}` is a palette role, which is a colour; `{}` takes {}",
                            prop.name,
                            prop.takes.describe()
                        ),
                    );
                } else {
                    let mut known: Vec<&str> = self.tokens.keys().copied().collect();
                    known.extend(Role::ALL.iter().map(|r| r.keyword()));
                    let msg = match did_you_mean(name, &known) {
                        Some(h) => format!("unknown token `${name}`; did you mean `${h}`?"),
                        None => format!("unknown token `${name}`"),
                    };
                    self.err(span, msg);
                }
                *failed = true;
                v.clone()
            }
            // M64/T64.3: its tokens substituted, then evaluated to the one
            // number it stands for, which the property then judges as if
            // it had been written.
            Value::Calc(c) => {
                let evaluated = self.calc_tokens(c, span, prop).and_then(|c| calc(&c));
                match evaluated {
                    Ok(v) => v,
                    Err(m) => {
                        if !m.is_empty() {
                            self.err(span, format!("`{}`: `{v}` {m}", prop.name));
                        }
                        *failed = true;
                        v.clone()
                    }
                }
            }
            Value::List(items) => Value::List(items.iter().map(|i| self.substitute(i, span, prop, failed)).collect()),
            Value::Function(n, args) => {
                Value::Function(n.clone(), args.iter().map(|a| self.substitute(a, span, prop, failed)).collect())
            }
            other => other.clone(),
        }
    }
}

impl<'a> Lower<'a> {
    /// One `@fills` entry — M64/T64.4: `linear-gradient([<angle> | to
    /// <side>,] <stop>, <stop>[, …])` or `radial-gradient([circle] [at
    /// <x>% <y>%,] <stop>, …)`, CSS's two functions with what the core can
    /// draw: two to [`MAX_STOPS`] stops, a stop a colour, a palette role or
    /// a token, optionally followed by its position in `%`; a circle and
    /// never an ellipse; a side and never a corner, whose angle depends on
    /// the box. Every refusal names the entry.
    fn fill(&mut self, b: &'a ast::Binding) -> Option<FillEntry> {
        let name = b.name.as_str();
        let (kind, args) = match &b.value {
            Value::Function(f, args) if f == "linear-gradient" || f == "radial-gradient" => (f.as_str(), args),
            other => {
                self.err(
                    b.span,
                    format!("`@fills` entry `{name}` takes `linear-gradient(..)` or `radial-gradient(..)`, not `{other}`"),
                );
                return None;
            }
        };
        let mut args: &[Value] = args;
        let shape = if kind == "linear-gradient" {
            match args.first().map(|a| self.direction(a, b.span, name)) {
                Some(Some(Ok(deg))) => {
                    args = &args[1..];
                    Shape::Linear { angle: ((deg - 90.0) * core::f64::consts::PI / 180.0) as f32 }
                }
                Some(Some(Err(()))) => return None,
                // CSS's default, `to bottom`.
                _ => Shape::Linear { angle: (90.0 * core::f64::consts::PI / 180.0) as f32 },
            }
        } else {
            match args.first().map(radial_shape) {
                Some(Some(Ok(center))) => {
                    args = &args[1..];
                    Shape::Radial { center, radius: 1.0 }
                }
                Some(Some(Err(m))) => {
                    self.err(b.span, format!("`@fills` entry `{name}`: {m}"));
                    return None;
                }
                _ => Shape::Radial { center: [0.5, 0.5], radius: 1.0 },
            }
        };
        if !(2..=MAX_STOPS).contains(&args.len()) {
            self.err(
                b.span,
                format!(
                    "`@fills` entry `{name}` has {} stops: a fill takes 2 to {MAX_STOPS}, which the core stores inline",
                    args.len()
                ),
            );
            return None;
        }
        let mut color = [[0u8; 4]; MAX_STOPS];
        let mut roles = [None; MAX_STOPS];
        let mut pos: Vec<Option<f64>> = Vec::new();
        for (k, a) in args.iter().enumerate() {
            let (c, p) = match a {
                Value::List(items) if items.len() == 2 => (&items[0], Some(&items[1])),
                one => (one, None),
            };
            match self.stop_colour(c, b.span, name) {
                Some(Ok(rgba)) => color[k] = rgba,
                Some(Err(role)) => roles[k] = Some(role),
                None => return None,
            }
            pos.push(match p {
                None => None,
                Some(p) => {
                    let mut failed = false;
                    let prop = Property { name: "@fills", setter: "", role_setter: None, takes: Takes::Number };
                    let p = self.substitute(p, b.span, &prop, &mut failed);
                    if failed {
                        return None;
                    }
                    match &p {
                        Value::Number(n, Unit::Percent) => match n.parse::<f64>() {
                            Ok(x) if (0.0..=100.0).contains(&x) => Some(x),
                            _ => {
                                self.err(b.span, format!("`@fills` entry `{name}`: a stop's position is from 0% to 100%, not `{p}`"));
                                return None;
                            }
                        },
                        other => {
                            self.err(b.span, format!("`@fills` entry `{name}`: a stop is a colour and an optional position in `%`, not `{other}`"));
                            return None;
                        }
                    }
                }
            });
        }
        // CSS's positions: the first at 0% and the last at 100% unless
        // written, and a run of unwritten ones spread evenly between the
        // written ones around it.
        let n = pos.len();
        pos[0] = pos[0].or(Some(0.0));
        pos[n - 1] = pos[n - 1].or(Some(100.0));
        let mut k = 1;
        while k < n {
            if pos[k].is_none() {
                let start = k - 1;
                let end = (k..n).find(|&j| pos[j].is_some()).expect("the last is set");
                let (a, z) = (pos[start].expect("set"), pos[end].expect("set"));
                for (j, p) in pos.iter_mut().enumerate().take(end).skip(k) {
                    *p = Some(a + (z - a) * (j - start) as f64 / (end - start) as f64);
                }
                k = end;
            }
            k += 1;
        }
        let pos: Vec<f64> = pos.into_iter().map(|p| p.expect("every position is set")).collect();
        if pos.windows(2).any(|w| w[1] < w[0]) {
            self.err(b.span, format!("`@fills` entry `{name}`: its stops' positions go backwards, {pos:?} %"));
            return None;
        }
        let mut at = [0u8; MAX_STOPS];
        for (k, p) in pos.iter().enumerate() {
            at[k] = (p / 100.0 * 255.0).round() as u8;
        }
        for k in n..MAX_STOPS {
            color[k] = color[0];
        }
        Some(FillEntry { name: name.to_string(), at, color, roles, len: n as u8, shape, span: b.span })
    }

    /// A linear gradient's first argument, if it is a direction: its CSS
    /// angle in degrees. `None` when it is not one (it is a stop), `Err`
    /// when it is one and is refused (said already).
    fn direction(&mut self, a: &Value, span: Span, name: &str) -> Option<Result<f64, ()>> {
        let side = |w: &str| match w {
            "top" => Some(0.0),
            "right" => Some(90.0),
            "bottom" => Some(180.0),
            "left" => Some(270.0),
            _ => None,
        };
        match a {
            Value::List(items) if matches!(items.first(), Some(Value::Keyword(k)) if k == "to") => {
                let words: Vec<&str> = items[1..].iter().filter_map(|i| keyword(i)).collect();
                Some(match (words.as_slice(), items.len()) {
                    ([w], 2) if side(w).is_some() => Ok(side(w).expect("a side")),
                    _ => {
                        self.err(
                            span,
                            format!(
                                "`@fills` entry `{name}`: `{a}` -- a direction is `to top`, `to right`, `to bottom` or \
                                 `to left`; a corner's angle depends on the box's size, so write an angle"
                            ),
                        );
                        Err(())
                    }
                })
            }
            Value::Number(_, Unit::Deg | Unit::Turn) | Value::Calc(_) => {
                let mut failed = false;
                let prop = Property { name: "@fills", setter: "", role_setter: None, takes: Takes::Number };
                let v = self.substitute(a, span, &prop, &mut failed);
                if failed {
                    return Some(Err(()));
                }
                Some(match &v {
                    Value::Number(n, Unit::Deg) => n.parse::<f64>().map_err(|_| ()),
                    Value::Number(n, Unit::Turn) => n.parse::<f64>().map(|t| t * 360.0).map_err(|_| ()),
                    other => {
                        self.err(span, format!("`@fills` entry `{name}`: an angle is in `deg` or `turn`, not `{other}`"));
                        Err(())
                    }
                })
            }
            _ => None,
        }
    }

    /// A stop's colour: `Ok` a colour, `Err` a palette role; `None` when
    /// refused (said already). A `$token` is its value.
    fn stop_colour(&mut self, c: &Value, span: Span, name: &str) -> Option<Result<[u8; 4], Role>> {
        let prop = Property { name: "@fills", setter: "", role_setter: None, takes: Takes::Colour };
        let value = match self.resolve(c, span, &prop) {
            Resolved::Role(r) => return Some(Err(r)),
            Resolved::Failed => return None,
            Resolved::Value(v) => v,
        };
        let colour = match &value {
            Value::Color(c) => Ok(*c),
            Value::Function(f, args) if crate::colour::is_colour_function(f) => crate::colour::evaluate(f, args),
            other => Err(format!("a stop is a colour, a palette role or a token holding a colour, not `{other}`")),
        };
        match colour {
            Ok(c) => Some(Ok(c)),
            Err(m) => {
                self.err(span, format!("`@fills` entry `{name}`: {m}"));
                None
            }
        }
    }

    /// `c` with every `$token` replaced by its value, which must be a
    /// number or a `calc(..)` itself. An `Err` with an empty message has
    /// been reported already.
    fn calc_tokens(&mut self, c: &Calc, span: Span, prop: &Property) -> Result<Calc, String> {
        match c {
            Calc::Num(..) => Ok(c.clone()),
            Calc::Bin(op, l, r) => {
                let l = self.calc_tokens(l, span, prop);
                let r = self.calc_tokens(r, span, prop);
                Ok(Calc::Bin(*op, Box::new(l?), Box::new(r?)))
            }
            Calc::Var(name) => {
                if Role::from_keyword(name).is_some() {
                    return Err(format!("names the palette role `${name}`, which is a colour, not a number"));
                }
                let Some(b) = self.tokens.get(name.as_str()) else {
                    // Reported as any unknown token is.
                    let mut failed = false;
                    self.substitute(&Value::Var(name.clone()), span, prop, &mut failed);
                    return Err(String::new());
                };
                match &b.value {
                    Value::Number(n, u) => Ok(Calc::Num(n.clone(), *u)),
                    Value::Calc(inner) => Ok((**inner).clone()),
                    other => Err(format!(
                        "names `${name}`, which is `{other}`: `calc(..)` computes with numbers, `px`, `ms`, `s`, \
                         `deg` and `turn`"
                    )),
                }
            }
        }
    }
}

/// A radial gradient's first argument, if it is a shape: the centre as
/// fractions of the rect. `None` when it is a stop.
fn radial_shape(a: &Value) -> Option<Result<[f32; 2], String>> {
    let items: Vec<&Value> = match a {
        Value::List(items) => items.iter().collect(),
        one => vec![one],
    };
    let first = keyword(items[0])?;
    if !matches!(first, "circle" | "at" | "ellipse") {
        return None;
    }
    if items.iter().any(|i| keyword(i) == Some("ellipse")) || first == "ellipse" {
        return Some(Err("`ellipse`: the core draws a circle to the farthest corner, so write `circle` or nothing".into()));
    }
    let rest = if first == "circle" { &items[1..] } else { &items[..] };
    match rest {
        [] => Some(Ok([0.5, 0.5])),
        [at, xy @ ..] if keyword(at) == Some("at") => {
            let pct = |v: &Value| match v {
                Value::Number(n, Unit::Percent) => n.parse::<f32>().ok().filter(|x| (0.0..=100.0).contains(x)).map(|x| x / 100.0),
                _ => None,
            };
            match xy {
                [x, y] if pct(x).is_some() && pct(y).is_some() => Some(Ok([pct(x)?, pct(y)?])),
                _ => Some(Err(format!("`{a}`: a centre is `at <x>% <y>%`, each from 0% to 100%"))),
            }
        }
        _ => Some(Err(format!("`{a}`: a shape is `circle`, `at <x>% <y>%` or `circle at <x>% <y>%`"))),
    }
}

/// What a `calc(..)` operand measures — M64/T64.3. Seconds are
/// milliseconds and turns are degrees, converted where they are read.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Dim {
    Number,
    Px,
    Ms,
    Deg,
}

impl Dim {
    fn name(self) -> &'static str {
        match self {
            Dim::Number => "a number",
            Dim::Px => "a length",
            Dim::Ms => "a duration",
            Dim::Deg => "an angle",
        }
    }
}

/// Evaluate a `calc(..)` whose tokens are substituted: CSS's rules — `+`
/// and `-` join like with like, `*` needs a bare number on one side, `/` a
/// bare non-zero number on its right — and **no `%`**, which is a share of
/// something the sheet does not know when it is lowered (of a length, the
/// parent's laid-out size: `docs/plan-lss-parity.md` §4). The answer is
/// the number as `.lss` would write it, so the property judges it as if
/// it had been. The error is the sentence after the value.
fn calc(c: &Calc) -> Result<Value, String> {
    fn eval(c: &Calc) -> Result<(f64, Dim), String> {
        match c {
            Calc::Num(n, u) => {
                let x: f64 = n.parse().map_err(|_| format!("has `{n}`, which is not a number"))?;
                match u {
                    Unit::None => Ok((x, Dim::Number)),
                    Unit::Px => Ok((x, Dim::Px)),
                    Unit::Ms => Ok((x, Dim::Ms)),
                    Unit::S => Ok((x * 1000.0, Dim::Ms)),
                    Unit::Deg => Ok((x, Dim::Deg)),
                    Unit::Turn => Ok((x * 360.0, Dim::Deg)),
                    Unit::Percent => Err(format!(
                        "has `{n}%`: a percentage inside `calc(..)` is a share of something the sheet does not know \
                         when it is lowered -- of a length, the parent's laid-out size (docs/plan-lss-parity.md §4)"
                    )),
                }
            }
            Calc::Var(v) => Err(format!("has `${v}` unsubstituted")),
            Calc::Bin(op, l, r) => {
                let ((a, da), (b, db)) = (eval(l)?, eval(r)?);
                let shown = || format!("`{l} {} {r}`", op.symbol());
                match op {
                    Op::Add | Op::Sub if da != db => Err(format!(
                        "has {}, which joins {} and {}: `+` and `-` join like with like",
                        shown(),
                        da.name(),
                        db.name()
                    )),
                    Op::Add => Ok((a + b, da)),
                    Op::Sub => Ok((a - b, da)),
                    Op::Mul if da != Dim::Number && db != Dim::Number => Err(format!(
                        "has {}, which multiplies {} by {}: one side of `*` is a bare number",
                        shown(),
                        da.name(),
                        db.name()
                    )),
                    Op::Mul => Ok((a * b, if da == Dim::Number { db } else { da })),
                    Op::Div if db != Dim::Number => {
                        Err(format!("has {}, which divides by {}: `/` divides by a bare number", shown(), db.name()))
                    }
                    Op::Div if b == 0.0 => Err(format!("has {}, which divides by zero", shown())),
                    Op::Div => Ok((a / b, da)),
                }
            }
        }
    }
    let (x, dim) = eval(c)?;
    let x = x as f32;
    if !x.is_finite() {
        return Err("is not a finite number".into());
    }
    let unit = match dim {
        Dim::Number => Unit::None,
        Dim::Px => Unit::Px,
        Dim::Ms => Unit::Ms,
        Dim::Deg => Unit::Deg,
    };
    // `f32`'s `Display` is the shortest text that reads back to the same
    // value, and never an exponent, so the property parses it straight back.
    Ok(Value::Number(format!("{x}"), unit))
}

enum Resolved {
    Value(Value),
    Role(Role),
    Failed,
}

fn contains_var(v: &Value) -> bool {
    fn in_calc(c: &Calc) -> bool {
        match c {
            Calc::Var(_) => true,
            Calc::Num(..) => false,
            Calc::Bin(_, l, r) => in_calc(l) || in_calc(r),
        }
    }
    match v {
        Value::Var(_) => true,
        Value::List(items) | Value::Function(_, items) => items.iter().any(contains_var),
        Value::Calc(c) => in_calc(c),
        _ => false,
    }
}

/// The value as the setter takes it, or `None` when it cannot.
fn typed(takes: Takes, v: &Value) -> Option<Val> {
    match takes {
        Takes::Px => px(v).map(Val::F32),
        Takes::Edge => px(v).filter(|x| *x >= 0.0).map(Val::F32),
        Takes::MarginEdge => px(v).filter(|x| margin_px(*x)).map(Val::F32),
        Takes::Number => match v {
            Value::Number(n, Unit::None) => f32_of(n).map(Val::F32),
            _ => None,
        },
        // M97/T97.24 (Q13): refused outside the range the core keeps.
        Takes::Dim => bare(v).filter(|x| (0.0..=1.0).contains(x)).map(Val::F32),
        Takes::Weight => bare(v).filter(|x| (1.0..=1000.0).contains(x)).map(Val::F32),
        Takes::LineHeight => bare(v).filter(|x| (1.0 / 16.0..=255.0 / 16.0).contains(x)).map(Val::F32),
        Takes::Opacity => {
            let o = match v {
                Value::Number(n, Unit::None) => f32_of(n)?,
                Value::Number(n, Unit::Percent) => f32_of(n)? / 100.0,
                _ => return None,
            };
            (0.0..=1.0).contains(&o).then_some(Val::F32(o))
        }
        Takes::Byte => {
            let p = px(v)?;
            (p.fract() == 0.0 && (0.0..=255.0).contains(&p)).then_some(Val::U8(p as u8))
        }
        Takes::Index => match v {
            Value::Number(n, Unit::None) => {
                let p = f32_of(n)?;
                (p.fract() == 0.0 && (0.0..=255.0).contains(&p)).then_some(Val::U8(p as u8))
            }
            _ => None,
        },
        Takes::Millis => {
            let ms = match v {
                Value::Number(n, Unit::Ms) => n.parse::<u16>().ok()?,
                // M64/T64.3: seconds, moved three places in the text, so
                // `0.15s` is exactly `150ms` with no float between.
                Value::Number(n, Unit::S) => thousandths(n)?.parse::<u16>().ok()?,
                _ => return None,
            };
            (ms % 10 == 0 && ms <= 2550).then_some(Val::Millis(ms))
        }
        Takes::Colour => match v {
            Value::Color(c) => Some(Val::Color(*c)),
            _ => None,
        },
        // `none` is the setter's 0.0, which the core reads as no limit.
        Takes::Limit => match v {
            Value::Keyword(k) if k == "none" => Some(Val::F32(0.0)),
            _ => px(v).filter(|p| p.fract() == 0.0 && (1.0..=65535.0).contains(p)).map(Val::F32),
        },
        Takes::Ratio => {
            let r = match v {
                Value::Keyword(k) if k == "auto" => return Some(Val::F32(0.0)),
                Value::Number(n, Unit::None) => f32_of(n)?,
                Value::List(items) => match items.as_slice() {
                    [Value::Number(w, Unit::None), Value::Keyword(slash), Value::Number(h, Unit::None)]
                        if slash == "/" =>
                    {
                        let (w, h) = (f32_of(w)?, f32_of(h)?);
                        (h > 0.0).then(|| w / h)?
                    }
                    _ => return None,
                },
                _ => return None,
            };
            (r > 0.0 && ratio_fits(r)).then_some(Val::F32(r))
        }
        Takes::Length => length(v).map(Val::Length),
        // **None negative** (M91/T91.44, R-lss-5): the core defines a
        // negative edge as invalid (`style::ok_edge`) and repairs it at run
        // time, so a sheet that wrote one would not do what it says.
        Takes::Edges => edges(v, |x| x >= 0.0),
        Takes::MarginEdges => edges(v, margin_px),
        Takes::Align => keyword(v).and_then(Align::from_keyword).map(Val::Align),
        Takes::Cursor => keyword(v).and_then(Cursor::from_keyword).map(Val::Cursor),
        Takes::Overflow => keyword(v).and_then(TextOverflow::from_keyword).map(Val::TextOverflow),
        Takes::TextAlign => keyword(v).and_then(TextAlign::from_keyword).map(Val::TextAlign),
        Takes::Justify => keyword(v).and_then(Justify::from_keyword).map(Val::Justify),
        Takes::BoxOverflow => keyword(v).and_then(Overflow::from_keyword).map(Val::Overflow),
        Takes::TextDecoration => keyword(v).and_then(TextDecoration::from_keyword).map(Val::TextDecoration),
        Takes::LineGap => {
            let p = px(v)?;
            (p.fract() == 0.0 && (0.0..=254.0).contains(&p)).then_some(Val::F32(p))
        }
        Takes::Bool => match keyword(v)? {
            "true" => Some(Val::Bool(true)),
            "false" => Some(Val::Bool(false)),
            _ => None,
        },
        // Lowered by `box_shadow`, which may answer more than one setter.
        Takes::BoxShadow => None,
    }
}

/// `box-shadow`'s value as its setters — M63/T63.6 ([`Takes::BoxShadow`]).
/// The error is the sentence after the property's name.
fn box_shadow(v: &Value) -> Result<Vec<Setter>, String> {
    let set = |method: &'static str, value: Val| Setter { method, value };
    // **The whole property, every form** (M100/T100.32): what a form omits
    // is written as its default, so a later declaration keeps nothing of an
    // earlier one.
    let dropped = |blur: f32| vec![set("box_shadow", Val::ShadowDrop(blur))];
    let items: Vec<&Value> = match v {
        Value::Keyword(k) if k == "none" => return Ok(dropped(0.0)),
        // Today's form: one length, the blur, any sign as before.
        Value::Number(_, Unit::Px) => return px(v).map(dropped).ok_or_else(takes),
        Value::List(items) => items.iter().collect(),
        _ => return Err(takes()),
    };
    if items.iter().any(|i| matches!(i, Value::Keyword(k) if k == "inset")) {
        return Err("has no `inset` shadow: a shadow is drawn under its box, never inside it".into());
    }
    let lengths = items.iter().take_while(|i| matches!(i, Value::Number(_, Unit::Px))).count();
    let colour = &items[lengths..];
    if lengths == 4 {
        return Err("takes no spread (CSS's fourth length): the renderer grows no box before blurring, and \
                    its spread is CSS's blur, so write `<x> <y> <blur> <colour>`"
            .into());
    }
    if lengths != 3 || colour.len() > 1 {
        return Err(takes());
    }
    let n = |i: usize| px(items[i]).ok_or_else(takes);
    let (x, y, blur) = (n(0)?, n(1)?, n(2)?);
    let whole = |o: f32| o.fract() == 0.0 && (-127.0..=127.0).contains(&o);
    if !whole(x) || !whole(y) {
        return Err("takes an offset of whole px from -127 to 127, which is what the core stores".into());
    }
    if blur < 0.0 {
        return Err("takes a blur that is not negative".into());
    }
    let mut out = vec![set("shadow", Val::F32(blur)), set("shadow_offset", Val::Pair(x, y))];
    match colour.first() {
        None => out.push(set("shadow_color", Val::Color(SHADOW_COLOR))),
        Some(Value::Color(c)) => out.push(set("shadow_color", Val::Color(*c))),
        Some(Value::Function(name, args)) if crate::colour::is_colour_function(name) => {
            out.push(set("shadow_color", Val::Color(crate::colour::evaluate(name, args)?)))
        }
        Some(_) => return Err(takes()),
    }
    Ok(out)
}

fn takes() -> String {
    format!("takes {}", Takes::BoxShadow.describe())
}

/// The core's default shadow colour (`fulgurite::display::SHADOW_COLOR`),
/// which a `box-shadow` form with no colour writes — M100/T100.32. This
/// crate does not depend on the core; `crates/fulgurite-shell/tests/
/// lss_box_shadow.rs` holds the two equal.
pub const SHADOW_COLOR: [u8; 4] = [0, 0, 0, 80];

/// One to four px lengths in CSS order, each passing `ok`, as left, right,
/// top and bottom.
fn edges(v: &Value, ok: fn(f32) -> bool) -> Option<Val> {
    let items: Vec<&Value> = match v {
        Value::List(items) => items.iter().collect(),
        one => vec![one],
    };
    let e: Vec<f32> = items.iter().map(|i| px(i).filter(|x| ok(*x))).collect::<Option<_>>()?;
    let (top, right, bottom, left) = match e.as_slice() {
        [a] => (*a, *a, *a, *a),
        [v, h] => (*v, *h, *v, *h),
        [t, h, b] => (*t, *h, *b, *h),
        [t, r, b, l] => (*t, *r, *b, *l),
        _ => return None,
    };
    Some(Val::Edges(Edges { left, right, top, bottom }))
}

/// A margin side the core stores as written: whole px from 0 to 255
/// (`fulgurite::style::Margin`, M63/T63.2).
fn margin_px(x: f32) -> bool {
    x.fract() == 0.0 && (0.0..=255.0).contains(&x)
}

/// Whether a fraction of two whole numbers up to 255 is within 0.1% of
/// `r` — what the core can store (`fulgurite::style::Limits::ratio_of`,
/// whose search this repeats, since the core is not a dependency here).
fn ratio_fits(r: f32) -> bool {
    (1..=255u32).any(|den| {
        let num = (r * den as f32).round().clamp(1.0, 255.0);
        ((num / den as f32 - r) / r).abs() <= 0.001
    })
}

/// A decimal's text times 1,000, as text — M64/T64.3: `0.15` is `150`, and
/// `0.0155` is `15.5`, which no duration takes. Exact, which a float is not.
fn thousandths(n: &str) -> Option<String> {
    let (int, frac) = n.split_once('.').unwrap_or((n, ""));
    if int.is_empty() && frac.is_empty() {
        return None;
    }
    let (moved, rest) = if frac.len() <= 3 {
        (format!("{frac:0<3}"), "")
    } else {
        (frac[..3].to_string(), frac[3..].trim_end_matches('0'))
    };
    let whole = format!("{int}{moved}");
    let whole = whole.trim_start_matches('0');
    let whole = if whole.is_empty() { "0" } else { whole };
    Some(if rest.is_empty() { whole.to_string() } else { format!("{whole}.{rest}") })
}

fn keyword(v: &Value) -> Option<&str> {
    match v {
        Value::Keyword(k) => Some(k),
        _ => None,
    }
}

/// `12px` as `12.0`.
fn px(v: &Value) -> Option<f32> {
    match v {
        Value::Number(n, Unit::Px) => f32_of(n),
        _ => None,
    }
}

/// The number's text straight to `f32` — see `ast::Value::Number`.
fn f32_of(text: &str) -> Option<f32> {
    text.parse::<f32>().ok().filter(|v| v.is_finite())
}

/// A bare number, no unit, finite.
fn bare(v: &Value) -> Option<f32> {
    match v {
        Value::Number(n, Unit::None) => f32_of(n),
        _ => None,
    }
}

/// A length. **A fixed one is not negative** — M97/T97.24
/// (R-k-core-style-lss-6): layout clamps a negative `Fixed` to the offer's
/// minimum, so `width: -10px` laid out as `0px` and the sheet did not say
/// what it did, as a negative padding edge did not (R-lss-5).
fn length(v: &Value) -> Option<Length> {
    let fixed = |x: f32| (x >= 0.0).then_some(Length::Fixed(x));
    match v {
        Value::Number(_, Unit::Px) => px(v).and_then(fixed),
        Value::Keyword(k) if k == "fill" => Some(Length::FillPortion(1)),
        Value::Keyword(k) if k == "shrink" => Some(Length::Shrink),
        Value::Function(f, args) if f == "fixed" && args.len() == 1 => px(&args[0]).and_then(fixed),
        Value::Function(f, args) if f == "fill" && args.len() == 1 => match &args[0] {
            Value::Number(n, Unit::None) => n.parse::<u16>().ok().filter(|k| *k > 0).map(Length::FillPortion),
            _ => None,
        },
        Value::Keyword(k) if k == "flexible" => Some(Length::Flexible(1)),
        Value::Function(f, args) if f == "flexible" && args.len() == 1 => match &args[0] {
            Value::Number(n, Unit::None) => n.parse::<u16>().ok().filter(|k| *k > 0).map(Length::Flexible),
            _ => None,
        },
        _ => None,
    }
}

fn is_rust_ident(s: &str) -> bool {
    let mut c = s.chars();
    matches!(c.next(), Some(f) if f.is_ascii_alphabetic() || f == '_') && c.all(|c| c.is_ascii_alphanumeric() || c == '_')
}

/// The closest candidate within edit distance 2 — Lumen's did-you-mean.
fn did_you_mean<'a>(word: &str, candidates: &[&'a str]) -> Option<&'a str> {
    candidates
        .iter()
        .map(|c| (*c, levenshtein(word, c)))
        .filter(|&(_, d)| d <= 2)
        .min_by_key(|&(_, d)| d)
        .map(|(c, _)| c)
}

fn levenshtein(a: &str, b: &str) -> usize {
    let a: Vec<char> = a.chars().collect();
    let b: Vec<char> = b.chars().collect();
    let mut prev: Vec<usize> = (0..=b.len()).collect();
    let mut cur = vec![0usize; b.len() + 1];
    for (i, &ca) in a.iter().enumerate() {
        cur[0] = i + 1;
        for (j, &cb) in b.iter().enumerate() {
            let cost = usize::from(ca != cb);
            cur[j + 1] = (prev[j + 1] + 1).min(cur[j] + 1).min(prev[j] + cost);
        }
        std::mem::swap(&mut prev, &mut cur);
    }
    prev[b.len()]
}
