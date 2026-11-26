//! **A 1 px line is one pixel** — M57/A15 (`docs/plan-widget-fixes.md`).
//!
//! Nothing snapped geometry to the pixel grid, and centring lands on
//! halves: the showcase's divider sat at y 428.5–429.5 and the software
//! renderer, rounding an axis-aligned edge outward, drew it as two full
//! rows (`docs/widget-audit.md` X10). Edges are now snapped where logical
//! becomes physical (`Scaled`), at any scale.
//!
//! **Since M91/T91.30 the rule is ties to even, for every snapped path**
//! (the arms at the end of this file). M57/A15 rounded the divider half-up,
//! which kept a hairline on halves to one row wherever it sat; a plain
//! rect rounded ties to even, and the two rules left a gap row where
//! they met. Half-up everywhere was refused on cost (K91d,
//! `docs/results-gpu.md` §2a), so a plain or rounded rect 1 px thick whose
//! edges sit on halves inks one row or two by the parity of the pixel
//! below it, as a plain rect has since M40/T40.3. It never smears: every
//! row it inks is whole.
//!
//! **A `Divider` is the exception, since 2026-11-12** (the owner's
//! decision on that price): it snaps its thin axis itself, as origin and
//! extent, so it inks `max(1, nearest(thickness * scale))` rows wherever
//! layout puts it. The first three arms hold that at scales 1, 1.25, 1.5
//! and 2; the shared-edge arms after them hold that `Scaled`'s own rule
//! did not move.

use fulgurite::style::{Length, Patch, Rule, Selector};
use fulgurite::{App as DeriveApp, Color, StaticTree};
use fulgurite_shell::software::Canvas;
use fulgurite_shell::Host;
use fulgurite_widgets::ops::Fixed;
use fulgurite_widgets::Divider;

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct Ui {
    /// A fractional height, so the divider under it starts off the grid.
    gap: Fixed,
    #[widget_id("rule")]
    rule: Divider,
}

#[derive(DeriveApp, Default)]
struct App {
    #[tree]
    ui: Ui,
}

/// The same, turned: a vertical rule to the right of a fractional gap.
#[derive(StaticTree, Default)]
#[widget(row, spacing = 0.0)]
struct UiV {
    gap: Fixed,
    #[widget_id("rule")]
    rule: Divider,
}

#[derive(DeriveApp, Default)]
struct AppV {
    #[tree]
    ui: UiV,
}

const PAGE: Color = Color(255, 255, 255, 255);
const INK: Color = Color(0, 0, 0, 255);

/// The rows of `c` that column `x` inked. Every one must be whole: a soft
/// row would be the smear X10 was.
fn column_rows(c: &Canvas, w: u32, h: u32, x: u32, what: &str) -> Vec<u32> {
    let at = |y: u32| c.pixels[((y * w + x) * 4) as usize];
    let soft = (0..h).filter(|&y| (1..250).contains(&at(y))).count();
    assert_eq!(soft, 0, "{what}: the divider inked {soft} partial row(s)");
    (0..h).filter(|&y| at(y) < 250).collect()
}

/// A host at `scale` whose divider is `thick` logical px and sits under a
/// gap `gap` px tall.
fn host_with(scale: f32, gap: f32, thick: f32) -> (Host<App>, u32, u32) {
    let mut app = App::default();
    app.ui.gap = Fixed { w: 10.0, h: gap };
    let (w, h) = ((60.0 * scale) as u32, (40.0 * scale) as u32);
    let mut host: Host<App> = Host::new(app, w, h);
    host.set_scale(scale);
    host.set_stylesheet(&[Rule::new(
        Selector::Id("rule"),
        Patch::new().width(Length::Fixed(40.0)).height(Length::Fixed(thick)).background(INK),
    )]);
    (host, w, h)
}

/// Device rows at logical column 20 that the divider inked, and its
/// logical y.
fn inked_rows(scale: f32, gap: f32, thick: f32) -> (Vec<u32>, f32) {
    let (mut host, w, h) = host_with(scale, gap, thick);
    host.pump();
    let i = fulgurite::style::index_of_wid(<Ui as fulgurite::Widget>::SUB_TABLE, "rule").unwrap();
    let y = host.states[i].pos.y;
    let mut c = Canvas::new(w, h);
    c.clear(PAGE);
    host.render(&mut c);
    (column_rows(&c, w, h, (20.0 * scale) as u32, &format!("scale {scale}, gap {gap}")), y)
}

/// **A divider inks its own thickness wherever layout puts it** — the
/// owner's decision of 2026-11-12 on M91/T91.30's fallback. `rows` is
/// `max(1, nearest(thickness * scale))` at every position, and the first
/// row is the one the shared-edge rule gives its top (nearest, ties to
/// even), so it never newly overlaps the sibling above.
#[test]
fn a_divider_inks_its_own_thickness_at_any_position() {
    for scale in [1.0_f32, 1.25, 1.5, 2.0] {
        for thick in [1.0_f32, 2.0] {
            let want = (thick * scale).round_ties_even().max(1.0) as usize;
            for gap in [10.5_f32, 11.5, 10.25, 10.4, 10.75] {
                let (rows, y) = inked_rows(scale, gap, thick);
                let top = (y * scale).round_ties_even() as u32;
                println!(
                    "scale {scale}, {thick} px divider at logical y {y} (device {}): inked {} row(s) {rows:?}, want {want} from row {top}",
                    y * scale,
                    rows.len()
                );
                assert!(y.fract() != 0.0, "setup: the divider is not off the grid (y {y})");
                assert_eq!(
                    rows.len(),
                    want,
                    "scale {scale}: a {thick} px divider at y {y} inked {} rows {rows:?}, its thickness is {want}",
                    rows.len()
                );
                assert_eq!(rows[0], top, "scale {scale}: a {thick} px divider at y {y} starts on row {}, its top edge snaps to {top}", rows[0]);
            }
        }
    }
}

/// The thin axis is whichever was styled thin: a vertical rule inks its
/// own thickness in columns.
#[test]
fn a_vertical_divider_inks_its_own_thickness_in_columns() {
    for scale in [1.0_f32, 1.25, 1.5, 2.0] {
        let want = scale.round_ties_even().max(1.0) as usize;
        for gap in [10.5_f32, 11.5, 10.25] {
            let mut app = AppV::default();
            app.ui.gap = Fixed { w: gap, h: 10.0 };
            let (w, h) = ((60.0 * scale) as u32, (40.0 * scale) as u32);
            let mut host: Host<AppV> = Host::new(app, w, h);
            host.set_scale(scale);
            host.set_stylesheet(&[Rule::new(
                Selector::Id("rule"),
                Patch::new().width(Length::Fixed(1.0)).height(Length::Fixed(20.0)).background(INK),
            )]);
            host.pump();
            let i = fulgurite::style::index_of_wid(<UiV as fulgurite::Widget>::SUB_TABLE, "rule").unwrap();
            let (x, size) = (host.states[i].pos.x, host.states[i].size);
            let mut c = Canvas::new(w, h);
            c.clear(PAGE);
            host.render(&mut c);
            // Read along the device row at logical y 10, through the rule.
            let row = (10.0 * scale) as u32;
            let px = |x: u32| c.pixels[((row * w + x) * 4) as usize];
            let cols: Vec<u32> = (0..w).filter(|&x| px(x) < 250).collect();
            let soft = (0..w).filter(|&x| (1..250).contains(&px(x))).count();
            println!("scale {scale}: vertical rule {}x{} at logical x {x}: inked {} column(s) {cols:?}, want {want}", size.w, size.h, cols.len());
            assert!(x.fract() != 0.0 && size.w == 1.0 && size.h == 20.0, "setup: a 1x20 rule off the grid (x {x}, {size:?})");
            assert_eq!(soft, 0, "scale {scale}, x {x}: {soft} partial column(s)");
            assert_eq!(cols.len(), want, "scale {scale}: a 1 px vertical divider at x {x} inked {} columns {cols:?}", cols.len());
            assert_eq!(cols[0], (x * scale).round_ties_even() as u32, "scale {scale}: its left edge");
        }
    }
}

/// The divider learns the scale at layout, so a scale that *changes* must
/// reach it: one row at 1.0, then two at 2.0 on the same host.
#[test]
fn a_divider_follows_a_scale_change() {
    let (mut host, _, _) = host_with(1.0, 11.5, 1.0);
    host.pump();
    let render = |host: &mut Host<App>, scale: f32| {
        let (w, h) = ((60.0 * scale) as u32, (40.0 * scale) as u32);
        let mut c = Canvas::new(w, h);
        c.clear(PAGE);
        host.render(&mut c);
        column_rows(&c, w, h, (20.0 * scale) as u32, &format!("scale {scale}"))
    };
    let before = render(&mut host, 1.0);
    host.resize(120, 80);
    host.set_scale(2.0);
    host.pump();
    let after = render(&mut host, 2.0);
    println!("11.5 at 1.0 inks {before:?}; the same host at 2.0 inks {after:?} (want [23, 24])");
    assert_eq!(before, vec![12], "setup: one row at scale 1.0");
    assert_eq!(after, vec![23, 24], "a divider laid out at 1.0 and repainted at 2.0 inks {after:?}");
}

// ---------------------------------------------------------------------
// **One rounding rule for every snapped path** -- M91/T91.30
// (R-core-style-1, R-core-style-2; `docs/plan-review-fixes-26ff183.md`).
//
// `Scaled::rect` rounded a `.5` edge ties-to-even while `rounded_rect`,
// `stroked_rect` and a text run's origin rounded it half-up, and a
// gradient was not snapped at all. The arms above drive only `Divider`,
// so nothing held the paths to one rule: a plain rect
// and a rounded rect with the same geometry inked different rows, and
// two that shared a `.5` edge left a gap row between them. These arms
// paint through `Scaled` at 1.0 with the painter itself, so the rule is
// what is under test and no layout stands between it and the pixels.

use fulgurite::display::{DisplayList, GradShape, Painter, Renderer, Stops, Scene};
use fulgurite::Scaled;

const W: u32 = 60;
const H: u32 = 40;

/// Paint at scale 1.0 through `Scaled` into a page-coloured canvas.
fn paint(f: impl Fn(&mut dyn Painter)) -> Canvas {
    let mut list = DisplayList::new();
    {
        let mut s = Scaled::new(&mut list, 1.0);
        f(&mut s);
    }
    let mut c = Canvas::new(W, H);
    c.clear(PAGE);
    c.render_scene(Scene::whole(&list, W, H));
    c
}

/// The rows column 20 inked (any channel off the page).
fn rows(c: &Canvas) -> Vec<u32> {
    (0..H).filter(|&y| c.pixels[((y * W + 20) * 4) as usize..][..3] != [255, 255, 255]).collect()
}

#[test]
fn a_rect_and_a_rounded_rect_ink_the_same_rows_at_half_pixel_edges() {
    // Even and odd half-pixel tops: under ties-to-even the two parities
    // round in opposite directions, under half-up the same one, so a
    // second rule anywhere shows at exactly one of them.
    for y0 in [10.5_f32, 11.5] {
        let r = [0.0, y0, 40.0, y0 + 1.0];
        let plain = rows(&paint(|p| p.rect(r, INK)));
        let rounded = rows(&paint(|p| p.rounded_rect(r, INK, 0.0)));
        let stroked = rows(&paint(|p| p.stroked_rect(r, INK, 0.0, 1.0)));
        println!(
            "y {y0}..{}: rect inks {} row(s) {plain:?}, rounded_rect {} {rounded:?}, stroked_rect {} {stroked:?}",
            y0 + 1.0,
            plain.len(),
            rounded.len(),
            stroked.len()
        );
        assert!(!plain.is_empty(), "setup: the rect inked nothing at y {y0}");
        assert_eq!(rounded, plain, "y {y0}: a rounded rect and a plain rect of one geometry ink different rows");
        assert_eq!(stroked, plain, "y {y0}: a stroked rect and a plain rect of one geometry ink different rows");
    }
}

#[test]
fn a_rect_and_a_rounded_rect_sharing_a_half_pixel_edge_still_share_it() {
    let (a, b) = (Color(200, 0, 0, 128), Color(0, 0, 200, 128));
    for edge in [10.5_f32, 11.5] {
        let c = paint(|p| {
            p.rect([0.0, edge - 6.0, 40.0, edge], a);
            p.rounded_rect([0.0, edge, 40.0, edge + 6.0], b, 0.0);
        });
        let px = |y: u32| {
            let i = ((y * W + 20) * 4) as usize;
            [c.pixels[i], c.pixels[i + 1], c.pixels[i + 2]]
        };
        let (only_a, only_b) = (px(edge as u32 - 3), px(edge as u32 + 3));
        assert_ne!(only_a, only_b, "setup: the two rects must be told apart");
        let (mut gap, mut overlap) = (Vec::new(), Vec::new());
        for y in (edge as u32 - 4)..(edge as u32 + 4) {
            let p = px(y);
            if p == [255, 255, 255] {
                gap.push(y);
            } else if p != only_a && p != only_b {
                overlap.push(y);
            }
        }
        println!("edge {edge}: gap rows {gap:?}, overlap rows {overlap:?} (both must be empty)");
        assert!(gap.is_empty() && overlap.is_empty(), "edge {edge}: a rect and a rounded rect sharing it leave gap {gap:?}, overlap {overlap:?}");
    }
}

#[test]
fn a_square_gradient_inks_the_rows_its_rect_does() {
    // R-core-style-2: a gradient background is drawn beside a snapped
    // border, so it must be snapped by the same rule or a column of it
    // shows outside the border at a `.5` edge.
    let stops = Stops::two(Color(0, 0, 0, 255), Color(0, 0, 80, 255));
    for y0 in [10.5_f32, 11.5] {
        let r = [0.0, y0, 40.0, y0 + 10.0];
        let plain = rows(&paint(|p| p.rect(r, INK)));
        let grad = rows(&paint(|p| p.gradient(r, stops, GradShape::Linear { angle: 0.0 }, 0.0)));
        println!("y {y0}..{}: rect inks {} row(s), gradient {} ({:?}..={:?})", y0 + 10.0, plain.len(), grad.len(), grad.first(), grad.last());
        assert!(!grad.is_empty(), "setup: the gradient inked nothing at y {y0}");
        assert_eq!(grad, plain, "y {y0}: a square gradient inks rows its rect does not");
    }
}

#[test]
fn a_text_run_origin_takes_the_rows_a_rect_edge_does() {
    // A run's origin is snapped by the same rule (its size is kept), so
    // moving it from a whole pixel to a half moves its ink exactly as far
    // as it moves a rect's top edge. Block glyphs (no face), so the run's
    // own ink is the same shape at every origin.
    let top = |c: &Canvas| (0..H).find(|&y| (0..W).any(|x| c.pixels[((y * W + x) * 4) as usize..][..3] != [255, 255, 255]));
    let text_top = |y: f32| top(&paint(|p| p.text_spaced([4.0, y, 56.0, y + 16.0], "MM", 12.0, 400.0, 0, fulgurite::style::TextAlign::Start, INK)));
    let rect_top = |y: f32| top(&paint(|p| p.rect([4.0, y, 56.0, y + 1.0], INK)));
    for y0 in [10.5_f32, 11.5] {
        let base = y0.floor();
        let (t0, t1) = (text_top(base).expect("setup: the run inked nothing"), text_top(y0).unwrap());
        let (r0, r1) = (rect_top(base).unwrap(), rect_top(y0).unwrap());
        println!("origin {base} -> {y0}: the run's top row moves {} row(s), a rect's top edge {}", t1 - t0, r1 - r0);
        assert_eq!(t1 - t0, r1 - r0, "origin {y0}: a text run's origin and a rect's edge round to different rows");
    }
}
