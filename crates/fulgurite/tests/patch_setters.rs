//! Every `Patch` setter, applied alone, changes exactly its own field and
//! reports exactly its own bit — M64/T64.1 (`docs/plan-lss-parity.md`).
//!
//! T64.1 moved eight of `Patch`'s `Option<f32>`s into [`Scalars`]: bare
//! `f32`s under one presence byte, behind private fields. A mask can lie
//! in a way an `Option` cannot — two setters sharing a bit would each
//! apply the other's zero, and the sheet lint would credit a rule with a
//! field it never set — so this holds every setter, the eight and the
//! rest, to three things at once:
//!
//! 1. applied to a [`Style`], it changes the `Style` fields it names and
//!    no other (compared field by field, so the failure names the field),
//!    on two bases: the default, and one whose zero-default scalars are
//!    not zero, which is the only base an unconditional write of an unset
//!    `0.0` can show on ([`bases`]);
//! 2. [`Patch::fields`] reports exactly its [`Fields`] bit — every one of
//!    the 29 a patch can set (`Fields::EACH`) is covered by at least one
//!    row;
//! 3. of the eight [`Scalars`] reads, exactly its own answers `Some`, with
//!    the value it was given (and none, for a setter outside the eight).
//!
//! `crates/fulgurite-shell/tests/lss_parity.rs` holds the `.lss` side: a
//! sheet read at run time equals the one `include_lss!` emitted and the
//! one written by hand, which compares whole `Patch`es.

use fulgurite::display::Color;
use fulgurite::style::{
    Align, Cursor, Edges, Fields, Length, Palette, Patch, Role, Scalars, Style, TextAlign,
    TextOverflow,
};

/// Each `Style` field by name, as its `Debug` text — so a difference
/// names the field.
fn style_fields(s: &Style) -> Vec<(&'static str, String)> {
    vec![
        ("width", format!("{:?}", s.width)),
        ("height", format!("{:?}", s.height)),
        ("padding", format!("{:?}", s.padding)),
        ("limits", format!("{:?}", s.limits)),
        ("margin", format!("{:?}", s.margin)),
        ("spacing", format!("{:?}", s.spacing)),
        ("color", format!("{:?}", s.color)),
        ("background", format!("{:?}", s.background)),
        ("radius", format!("{:?}", s.radius)),
        ("font_size", format!("{:?}", s.font_size)),
        ("font_weight", format!("{:?}", s.font_weight)),
        ("shadow", format!("{:?}", s.shadow)),
        ("shadow_color", format!("{:?}", s.shadow_color)),
        ("shadow_offset", format!("{:?}", s.shadow_offset)),
        ("pressed_dim", format!("{:?}", s.pressed_dim)),
        ("hover_dim", format!("{:?}", s.hover_dim)),
        ("align", format!("{:?}", s.align)),
        ("focus_ring", format!("{:?}", s.focus_ring)),
        ("cursor", format!("{:?}", s.cursor)),
        ("border_width", format!("{:?}", s.border_width)),
        ("border_color", format!("{:?}", s.border_color)),
        ("line_height", format!("{:?}", s.line_height)),
        ("text_flow", format!("{:?}", s.text_flow)),
        ("background_fill", format!("{:?}", s.background_fill)),
        ("transition", format!("{:?}", s.transition)),
        ("opacity", format!("{:?}", s.opacity)),
        ("arrange", format!("{:?}", s.arrange)),
        ("line_gap", format!("{:?}", s.line_gap)),
        ("visible", format!("{:?}", s.visible)),
        ("disabled", format!("{:?}", s.disabled)),
    ]
}

/// The eight [`Scalars`] reads, by name.
fn scalars(p: &Patch) -> [(&'static str, Option<f32>); 8] {
    let s = &p.scalars;
    [
        ("spacing", s.spacing()),
        ("radius", s.radius()),
        ("font_size", s.font_size()),
        ("font_weight", s.font_weight()),
        ("shadow", s.shadow()),
        ("pressed_dim", s.pressed_dim()),
        ("hover_dim", s.hover_dim()),
        ("line_height", s.line_height()),
    ]
}

/// One setter: its name, the patch it alone builds, the `Fields` bit it
/// must report, the `Style` fields it must change, and the scalar it must
/// set (by name and value), if it is one of the eight.
struct Row {
    setter: &'static str,
    patch: Patch,
    bit: Fields,
    changes: &'static [&'static str],
    scalar: Option<(&'static str, f32)>,
}

const fn row(
    setter: &'static str,
    patch: Patch,
    bit: Fields,
    changes: &'static [&'static str],
    scalar: Option<(&'static str, f32)>,
) -> Row {
    Row { setter, patch, bit, changes, scalar }
}

/// What a setter whose field this build stores but does not apply
/// changes: nothing.
const fn honoured(on: bool, f: &'static [&'static str]) -> &'static [&'static str] {
    if on {
        f
    } else {
        &[]
    }
}

fn rows() -> Vec<Row> {
    let p = Patch::new();
    let ink = Color(11, 200, 33, 255);
    let limits = fulgurite::ops::HONOURS_LIMITS;
    let margin = fulgurite::ops::HONOURS_MARGIN;
    let look = fulgurite::ops::HONOURS_SHADOW_LOOK;
    // `Style::opacity` is stored under `rich-style`, as the limits are.
    let opacity = fulgurite::ops::HONOURS_LIMITS;
    vec![
        row("width", p.width(Length::Fixed(173.0)), Fields::WIDTH, &["width"], None),
        row("height", p.height(Length::Fixed(71.0)), Fields::HEIGHT, &["height"], None),
        row("min_width", p.min_width(40.0), Fields::WIDTH, honoured(limits, &["limits"]), None),
        row("max_width", p.max_width(400.0), Fields::WIDTH, honoured(limits, &["limits"]), None),
        row("min_height", p.min_height(40.0), Fields::HEIGHT, honoured(limits, &["limits"]), None),
        row("max_height", p.max_height(400.0), Fields::HEIGHT, honoured(limits, &["limits"]), None),
        row(
            "aspect_ratio",
            p.aspect_ratio(1.5),
            Fields::WIDTH.union(Fields::HEIGHT),
            honoured(limits, &["limits"]),
            None,
        ),
        row("padding", p.padding(Edges::all(9.5)), Fields::PADDING, &["padding"], None),
        row("padding_top", p.padding_top(3.0), Fields::PADDING, &["padding"], None),
        row("padding_right", p.padding_right(3.0), Fields::PADDING, &["padding"], None),
        row("padding_bottom", p.padding_bottom(3.0), Fields::PADDING, &["padding"], None),
        row("padding_left", p.padding_left(3.0), Fields::PADDING, &["padding"], None),
        row("margin", p.margin(Edges::all(4.0)), Fields::MARGIN, honoured(margin, &["margin"]), None),
        row("margin_top", p.margin_top(4.0), Fields::MARGIN, honoured(margin, &["margin"]), None),
        row("margin_right", p.margin_right(4.0), Fields::MARGIN, honoured(margin, &["margin"]), None),
        row("margin_bottom", p.margin_bottom(4.0), Fields::MARGIN, honoured(margin, &["margin"]), None),
        row("margin_left", p.margin_left(4.0), Fields::MARGIN, honoured(margin, &["margin"]), None),
        row("spacing", p.spacing(13.0), Fields::SPACING, &["spacing"], Some(("spacing", 13.0))),
        row("align", p.align(Align::Center), Fields::ALIGN, &["align"], None),
        row("cursor", p.cursor(Cursor::Grab), Fields::CURSOR, &["cursor"], None),
        row("focus_ring", p.focus_ring(5), Fields::FOCUS_RING, &["focus_ring"], None),
        row("visible", p.visible(false), Fields::VISIBLE, &["visible"], None),
        row("color", p.color(ink), Fields::COLOR, &["color"], None),
        row("color_role", p.color_role(Role::Accent), Fields::COLOR, &["color"], None),
        row("background", p.background(ink), Fields::BACKGROUND, &["background"], None),
        row("background_role", p.background_role(Role::Accent), Fields::BACKGROUND, &["background"], None),
        row("radius", p.radius(7.5), Fields::RADIUS, &["radius"], Some(("radius", 7.5))),
        row("font_size", p.font_size(23.0), Fields::FONT_SIZE, &["font_size"], Some(("font_size", 23.0))),
        row("font_weight", p.font_weight(800.0), Fields::FONT_WEIGHT, &["font_weight"], Some(("font_weight", 800.0))),
        row("shadow", p.shadow(7.0), Fields::SHADOW, &["shadow"], Some(("shadow", 7.0))),
        row("shadow_color", p.shadow_color(ink), Fields::SHADOW, honoured(look, &["shadow_color"]), None),
        row("shadow_offset", p.shadow_offset(3.0, -5.0), Fields::SHADOW, honoured(look, &["shadow_offset"]), None),
        row("pressed_dim", p.pressed_dim(0.37), Fields::PRESSED_DIM, &["pressed_dim"], Some(("pressed_dim", 0.37))),
        row("hover_dim", p.hover_dim(0.21), Fields::HOVER_DIM, &["hover_dim"], Some(("hover_dim", 0.21))),
        row("border_width", p.border_width(3), Fields::BORDER, &["border_width"], None),
        row("border_color", p.border_color(ink), Fields::BORDER, &["border_color"], None),
        row("border_color_role", p.border_color_role(Role::Accent), Fields::BORDER, &["border_color"], None),
        row("line_height", p.line_height(1.5), Fields::LINE_HEIGHT, &["line_height"], Some(("line_height", 1.5))),
        row("overflow", p.overflow(TextOverflow::Clip), Fields::OVERFLOW, &["text_flow"], None),
        row("text_align", p.text_align(TextAlign::Center), Fields::TEXT_ALIGN, &["text_flow"], None),
        row("background_fill", p.background_fill(1), Fields::BACKGROUND_FILL, &["background_fill"], None),
        row("transition_ms", p.transition_ms(150), Fields::TRANSITION, &["transition"], None),
        row("opacity", p.opacity(0.5), Fields::OPACITY, honoured(opacity, &["opacity"]), None),
        // M64/T64.9: stored, like the opacity, under `rich-style` alone.
        row("justify", p.justify(fulgurite::style::Justify::End), Fields::JUSTIFY, honoured(opacity, &["arrange"]), None),
        row("line_gap", p.line_gap(15.0), Fields::LINE_GAP, honoured(opacity, &["line_gap"]), None),
        // M64/T64.10: byte A's bits 3-5, beside the justify.
        // Applied only with the `margin` feature, as the margin is.
        row("align_self", p.align_self(Align::End), Fields::ALIGN_SELF, honoured(fulgurite::ops::HONOURS_ALIGN_SELF, &["arrange"]), None),
        // M64/T64.11: byte A's bit 6, stored under `rich-style` alone.
        row("box_overflow", p.box_overflow(fulgurite::style::Overflow::Clip), Fields::BOX_OVERFLOW, honoured(opacity, &["arrange"]), None),
        // M64/T64.12: beside the alignment in `text_flow`'s host byte.
        row("text_decoration", p.text_decoration(fulgurite::style::TextDecoration::Underline), Fields::TEXT_DECORATION, honoured(opacity, &["text_flow"]), None),
        // `disabled` has no `Fields` bit: every kind refuses input the same
        // way, so the sheet lint has nothing to judge (M57/A16).
        row("disabled", p.disabled(true), Fields::NONE, &["disabled"], None),
    ]
}

/// Two bases, because an unset scalar is stored as `0.0`: against
/// `Style::default()`, whose spacing, radius, shadow, dims and line height
/// are all 0, a patch that applied an unset value would write the 0 that
/// is already there and change nothing visible. The second base has every
/// one of those non-zero, so the same fault changes a field.
fn bases() -> [(&'static str, Style); 2] {
    let busy = Style {
        spacing: 1.25,
        radius: 2.25,
        shadow: 3.25,
        pressed_dim: 0.11,
        hover_dim: 0.12,
        line_height: 5,
        ..Style::default()
    };
    [("default", Style::default()), ("busy", busy)]
}

#[test]
fn every_setter_changes_its_own_field_and_sets_its_own_bit() {
    let palette = Palette::default();
    let rows = rows();
    let mut failures = Vec::new();
    let mut covered = Fields::NONE;
    for r in &rows {
        covered = covered.union(r.bit);
        for (name, base) in bases() {
            let before = style_fields(&base);
            let mut s = base;
            r.patch.apply_to(&mut s, &palette);
            let changed: Vec<&str> =
                style_fields(&s).iter().zip(&before).filter(|(a, b)| a.1 != b.1).map(|(a, _)| a.0).collect();
            if changed != r.changes {
                failures.push(format!(
                    "{}: on the {name} base, changed Style fields {changed:?}, expected {:?}",
                    r.setter, r.changes
                ));
            }
        }
        let bits = r.patch.fields();
        if bits != r.bit {
            let (got, want): (Vec<_>, Vec<_>) = (bits.names().collect(), r.bit.names().collect());
            failures.push(format!("{}: fields() {got:?}, expected {want:?}", r.setter));
        }
        let set: Vec<(&str, f32)> =
            scalars(&r.patch).iter().filter_map(|&(n, v)| v.map(|v| (n, v))).collect();
        let want: Vec<(&str, f32)> = r.scalar.into_iter().collect();
        if set != want {
            failures.push(format!("{}: the scalars it sets are {set:?}, expected {want:?}", r.setter));
        }
    }
    // Every bit a patch can set: `Fields`' 29 entries, without `NONE`,
    // `ALL` and the two `*_HONOURED` bits, which only a seed carries.
    let settable = Fields::of(&[
        Fields::WIDTH,
        Fields::HEIGHT,
        Fields::PADDING,
        Fields::SPACING,
        Fields::ALIGN,
        Fields::CURSOR,
        Fields::FOCUS_RING,
        Fields::VISIBLE,
        Fields::COLOR,
        Fields::BACKGROUND,
        Fields::RADIUS,
        Fields::FONT_SIZE,
        Fields::FONT_WEIGHT,
        Fields::SHADOW,
        Fields::PRESSED_DIM,
        Fields::HOVER_DIM,
        Fields::BORDER,
        Fields::LINE_HEIGHT,
        Fields::OVERFLOW,
        Fields::BACKGROUND_FILL,
        Fields::TRANSITION,
        Fields::MARGIN,
        Fields::TEXT_ALIGN,
        Fields::OPACITY,
        Fields::JUSTIFY,
        Fields::LINE_GAP,
        Fields::ALIGN_SELF,
        Fields::BOX_OVERFLOW,
        Fields::TEXT_DECORATION,
    ]);
    println!(
        "{} setters; Fields bits covered {} of {} settable; Scalars {} B; Patch {} B",
        rows.len(),
        covered.names().count(),
        settable.names().count(),
        std::mem::size_of::<Scalars>(),
        std::mem::size_of::<Patch>(),
    );
    assert_eq!(settable.names().count(), 29, "Fields gained or lost a settable entry: add its setter's row");
    // And the list is `Fields::EACH`, so a bit added there is a bit
    // added here (M64/T64.9: the count above was a second hand-kept list).
    let each = Fields::EACH.iter().fold(Fields::NONE, |a, (f, _)| a.union(*f));
    assert_eq!(settable, each, "Fields::EACH and this list disagree: {:?}", each.minus(settable).names().collect::<Vec<_>>());
    assert_eq!(
        covered,
        settable,
        "a Fields bit no setter row covers: {:?}",
        settable.minus(covered).names().collect::<Vec<_>>()
    );
    assert!(failures.is_empty(), "{} setter(s) wrong:\n{}", failures.len(), failures.join("\n"));
}

/// The eight together: a patch setting all of them reads each back, and a
/// later setter overwrites only its own value.
#[test]
fn the_eight_compose_and_overwrite_only_themselves() {
    let p = Patch::new()
        .spacing(1.0)
        .radius(2.0)
        .font_size(3.0)
        .font_weight(4.0)
        .shadow(5.0)
        .pressed_dim(0.6)
        .hover_dim(0.7)
        .line_height(8.0)
        .radius(9.0);
    let got: Vec<Option<f32>> = scalars(&p).iter().map(|&(_, v)| v).collect();
    assert_eq!(
        got,
        [Some(1.0), Some(9.0), Some(3.0), Some(4.0), Some(5.0), Some(0.6), Some(0.7), Some(8.0)]
    );
    assert_eq!(Patch::new().scalars, Scalars::NONE);
    assert_eq!(Patch::new().spacing(0.0).scalars.spacing(), Some(0.0), "a zero that is set is still set");
}
