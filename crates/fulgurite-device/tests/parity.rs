//! **The device canvas against the desktop canvas** — M92/T92.41's gate
//! (`docs/seams-decision.md` §6).
//!
//! One set of paint calls goes two ways: into a display list that the
//! shell's `Canvas` renders, and straight into a `Band` of `Rgba8`, a few
//! rows at a time. The two rasterisers share their arithmetic
//! (`fulgurite::raster`) and differ in one function: the desktop takes
//! the standard library's square root and the device the core's own. So:
//!
//! - commands with no square root in them (rects, clips, text, an image)
//!   agree **to the byte**, by construction;
//! - commands with one (a rounded corner, a border's curve, a shadow, a
//!   line) could differ by a level of 255 at an antialiased edge, where
//!   the two roots round a coverage to different bytes. **Measured, they
//!   do not**: 0 px on these scenes, and 0 of the 93,664 corner pixels the
//!   core's own test tries (`raster::tests`). So the bound here is 0 too,
//!   and the measurement is printed beside it. A scene that ever finds
//!   the root's level is the place to argue a bound of 1; anything more
//!   is the kernels no longer being one function. *Random commands are
//!   that place* (M94d, R-h-close-51): `random_single_commands_are_the_desktops_bytes`
//!   finds it on 7 of 30,000 lists, and holds them to one level.
//!
//! And a band is a band: the same paint into bands of 1, 7 and every row
//! must be the same pixels, to the byte, or a frame would depend on how
//! much RAM the firmware lent.

use std::sync::Arc;

use embedded::face::FACE;
use fulgurite::display::{Color, DisplayList, Painter, Renderer, Scene};
use fulgurite::retain::Damage;
use fulgurite_device::{Band, NoText, Pixel, Rgb565, Rgba8};
use fulgurite_shell::software::Canvas;
use text_paint::{BakedPaint, Faces};

const W: u32 = 160;
const H: u32 = 120;
const PAGE: Color = Color(240, 238, 230, 255);
const INK: Color = Color(20, 24, 34, 255);
const RED: Color = Color(200, 40, 30, 255);
const GLAZE: Color = Color(30, 90, 200, 120);

fn faces() -> Arc<Faces> {
    Faces::new(vec![FACE])
}

/// Commands with no square root in them: every pixel is decided by
/// `floor`, `ceil` and the integer blend.
fn exact(p: &mut dyn Painter) {
    p.rect([8.0, 6.0, 90.0, 40.0], RED);
    p.rect([20.5, 12.25, 70.75, 30.5], GLAZE);
    p.push_clip([30.0, 20.0, 120.0, 100.0]);
    p.rect([0.0, 50.0, 160.0, 64.0], INK);
    p.push_clip([40.0, 0.0, 60.0, 120.0]);
    p.rect([0.0, 70.0, 160.0, 80.0], GLAZE);
    p.pop_clip();
    p.pop_clip();
    p.text([10.0, 84.0, 150.0, 100.0], "Speed 42", FACE.px, INK);
    // A run clipped by its own box, and one cut by a scope.
    p.text([100.0, 8.0, 124.0, 24.0], "clipped", FACE.px, RED);
    p.push_clip([0.0, 104.0, 44.0, 120.0]);
    p.text([10.0, 102.0, 150.0, 118.0], "Volume", FACE.px, INK);
    p.pop_clip();
    // Radii at or under half a pixel are plain rects.
    p.rounded_rect([130.0, 60.0, 150.0, 80.0], RED, 0.5);
}

/// Commands whose edge is a distance: a corner, a ring.
fn curved(p: &mut dyn Painter) {
    p.rounded_rect([6.0, 6.0, 80.0, 50.0], RED, 9.0);
    p.rounded_rect([70.3, 30.7, 150.2, 70.9], GLAZE, 14.4);
    p.rounded_rect([10.0, 60.0, 31.0, 81.0], INK, 10.5);
    p.stroked_rect([40.0, 72.0, 110.0, 112.0], INK, 8.0, 2.0);
    p.stroked_rect([116.25, 76.6, 154.1, 110.35], GLAZE, 12.3, 5.2);
    p.push_clip([0.0, 0.0, 44.0, 28.0]);
    p.rounded_rect([20.0, 10.0, 60.0, 40.0], INK, 12.0);
    p.pop_clip();
}

/// The capability features' commands.
fn extras(p: &mut dyn Painter) {
    p.shadow([20.0, 16.0, 100.0, 60.0], 8.0, 10.0, None, fulgurite::display::SHADOW_COLOR);
    p.rounded_rect([20.0, 16.0, 100.0, 60.0], Color(255, 255, 255, 255), 8.0);
    p.line(fulgurite::desc::Point { x: 10.0, y: 80.0 }, fulgurite::desc::Point { x: 150.0, y: 110.0 }, 3.0, INK);
    p.line(fulgurite::desc::Point { x: 120.0, y: 10.0 }, fulgurite::desc::Point { x: 120.0, y: 70.0 }, 1.0, RED);
    p.image([110.0, 80.0, 150.0, 112.0], fulgurite::display::ImageId(1), Color(255, 255, 255, 255), 0);
}

/// A 4 × 4 checker with one translucent corner.
struct Checker([u8; 64]);

impl Checker {
    fn new() -> Self {
        let mut px = [0u8; 64];
        for (i, p) in px.chunks_exact_mut(4).enumerate() {
            let on = (i % 4 + i / 4) % 2 == 0;
            p.copy_from_slice(if on { &[250, 200, 20, 255] } else { &[10, 60, 90, 255] });
        }
        px[3] = 96;
        Checker(px)
    }
}

impl fulgurite::display::ImageSource for Checker {
    fn image(&self, _id: fulgurite::display::ImageId, _frame: u32) -> Option<(u32, u32, &[u8])> {
        Some((4, 4, &self.0))
    }
}

/// The desktop's frame: the calls recorded into a list, rendered whole
/// over the page.
fn desktop(paint: fn(&mut dyn Painter), damage: Damage) -> Vec<u8> {
    let mut list = DisplayList::new();
    paint(&mut list);
    assert!(!list.cmds.is_empty(), "setup: the scene recorded no command");
    let mut c = Canvas::with_painter(W, H, Box::new(BakedPaint::new(faces())));
    c.images = Some(Box::new(Checker::new()));
    c.clear(Color(1, 2, 3, 255));
    c.render_scene(Scene { damage, page: Some(PAGE), ..Scene::whole(&list, W, H) });
    c.pixels
}

/// The device's frame: the same calls painted straight into bands of
/// `rows` rows, each cleared to the page first. And how many commands
/// the bands did not carry, over the whole frame.
fn device(paint: fn(&mut dyn Painter), rows: u32, damage: Option<[f32; 4]>) -> (Vec<u8>, u32) {
    let mut frame = vec![Rgba8([1, 2, 3, 255]); (W * H) as usize];
    let mut text = BakedPaint::new(faces());
    #[cfg(feature = "image")]
    let images = Checker::new();
    let (mut uncarried, mut walks) = (0, 0);
    for (i, px) in frame.chunks_mut((W * rows) as usize).enumerate() {
        let mut band = Band::new(px, W, i as u32 * rows, &mut text);
        if let Some(d) = damage {
            band = band.within(d);
        }
        #[cfg(feature = "image")]
        let mut band = band.with_images(&images);
        if band.is_empty() {
            continue;
        }
        band.clear(PAGE);
        paint(&mut band);
        uncarried = uncarried.max(band.uncarried());
        walks += 1;
    }
    assert!(walks > 0, "setup: no band was painted");
    (frame.iter().flat_map(|p| p.0).collect(), uncarried)
}

/// How two frames differ: pixels that differ at all, and the largest
/// difference in any channel.
fn differ(a: &[u8], b: &[u8]) -> (usize, u8) {
    assert_eq!(a.len(), b.len(), "setup: two frames of one size");
    let px = a.chunks_exact(4).zip(b.chunks_exact(4)).filter(|(x, y)| x != y).count();
    let worst = a.iter().zip(b).map(|(x, y)| x.abs_diff(*y)).max().unwrap_or(0);
    (px, worst)
}

fn inked(frame: &[u8]) -> usize {
    frame.chunks_exact(4).filter(|p| p[..3] != [PAGE.0, PAGE.1, PAGE.2]).count()
}

/// **Rects, clips and text: the same bytes.**
///
/// *Injection:* `Band::span_of` takes `cover`'s far edge as a truncation
/// (`hi as i64`, the glyph blit's old defect): the fractional rect loses
/// its last row and column and 69 px differ.
#[test]
fn rects_clips_and_text_are_the_desktops_bytes() {
    let want = desktop(exact, Damage::All);
    let (got, uncarried) = device(exact, 7, None);
    let (px, worst) = differ(&got, &want);
    println!(
        "exact commands, {W} x {H} in 7-row bands: {px} px differ from the desktop canvas (bound 0), worst channel difference {worst}; {} px inked; {uncarried} uncarried",
        inked(&want)
    );
    assert!(inked(&want) > 4000, "setup: the scene drew {} px", inked(&want));
    assert_eq!(uncarried, 0, "a command of the always-carried set was not drawn");
    assert_eq!((px, worst), (0, 0), "the device canvas drew other pixels than the desktop's");
}

/// **A rounded corner and a border: the same bytes, through two square
/// roots** (the module docs say why the bound is 0 and not 1).
///
/// *Injection:* `fill_rounded` computes its corner as
/// `rad - distance` (no half-pixel ramp): 312 px differ, by up to 110.
#[test]
fn curves_are_the_desktops_bytes() {
    let want = desktop(curved, Damage::All);
    let (got, uncarried) = device(curved, 7, None);
    let (px, worst) = differ(&got, &want);
    println!(
        "curved commands, {W} x {H} in 7-row bands: {px} px differ from the desktop canvas (bound 0), by at most {worst} level(s) of 255 in a channel; {} px inked; {uncarried} uncarried",
        inked(&want)
    );
    assert!(inked(&want) > 6000, "setup: the scene drew {} px", inked(&want));
    assert_eq!(uncarried, 0);
    assert_eq!((px, worst), (0, 0), "the device canvas's curves are not the desktop's");
}

/// **However many rows are lent, the same frame.** Bands of one row,
/// seven and all of them.
///
/// *Injection:* `Band::new` puts every band but the first a row low:
/// 19,040 px of the one-row frame differ.
#[test]
fn a_frame_does_not_depend_on_the_band() {
    for scene in [exact as fn(&mut dyn Painter), curved, extras] {
        let whole = device(scene, H, None).0;
        for rows in [1, 7] {
            let (px, worst) = differ(&device(scene, rows, None).0, &whole);
            println!("bands of {rows} row(s) against one band of {H}: {px} px differ (bound 0), worst {worst}");
            assert_eq!(px, 0, "a frame painted in {rows}-row bands is not the frame painted in one");
        }
    }
}

/// **A damaged region is redrawn as the desktop redraws it**, and nothing
/// outside it is written.
///
/// *Injection:* `Band::within` keeps the band's whole rows: the clear
/// covers them, no pixel is left untouched and 14,780 px differ.
#[test]
fn a_damaged_region_is_the_desktops() {
    let region = [33.4, 21.7, 97.2, 88.6];
    let want = desktop(exact, Damage::rect(region));
    let (got, _) = device(exact, 5, Some(region));
    let (px, worst) = differ(&got, &want);
    let untouched = got.chunks_exact(4).filter(|p| p[..3] == [1, 2, 3]).count();
    println!(
        "a {:.1} x {:.1} region in 5-row bands: {px} px differ from the desktop's partial redraw (bound 0), worst {worst}; {untouched} px of {} left untouched",
        region[2] - region[0],
        region[3] - region[1],
        W * H
    );
    // 33..98 by 21..89: the region snapped outward.
    assert_eq!(untouched as u32, W * H - 65 * 68, "setup: the redrawn area is not the region snapped outward");
    assert_eq!((px, worst), (0, 0));
}

/// **A band draws a list as it draws the calls** (feature `alloc`): the
/// `Renderer` a device with a list uses, region by region.
///
/// *Injection:* `render_scene` skips `Cmd::PopClip`: every scope stays
/// open and 1,019 px differ.
#[cfg(feature = "alloc")]
#[test]
fn a_band_renders_a_list_as_it_paints_the_calls() {
    for (name, scene) in [("exact", exact as fn(&mut dyn Painter)), ("curved", curved)] {
        let mut list = DisplayList::new();
        scene(&mut list);
        let want = device(scene, 7, None).0;
        let mut frame = vec![Rgba8([1, 2, 3, 255]); (W * H) as usize];
        let mut text = BakedPaint::new(faces());
        for (i, px) in frame.chunks_mut((W * 7) as usize).enumerate() {
            let mut band = Band::new(px, W, i as u32 * 7, &mut text);
            band.render_scene(Scene { page: Some(PAGE), ..Scene::whole(&list, W, H) });
            assert_eq!(band.uncarried(), 0);
        }
        let got: Vec<u8> = frame.iter().flat_map(|p| p.0).collect();
        let (px, worst) = differ(&got, &want);
        println!("{name}: a list through `Renderer` against the calls painted directly: {px} px differ (bound 0), worst {worst}");
        assert_eq!(px, 0, "{name}: a band drew a list otherwise than it paints the calls");
    }
}

/// **The capability features draw what the desktop draws**: a shadow,
/// two lines and an image.
///
/// *Injection:* `Band::shadow` draws around the rect it is given and not
/// the dropped one: the shadow sits 3.5 px high and 2,200 px differ, by
/// up to 68.
#[cfg(all(feature = "shadow", feature = "line", feature = "image"))]
#[test]
fn the_capability_features_are_the_desktops_bytes() {
    let want = desktop(extras, Damage::All);
    let (got, uncarried) = device(extras, 7, None);
    let (px, worst) = differ(&got, &want);
    println!(
        "shadow, lines and an image, {W} x {H}: {px} px differ from the desktop canvas (bound 0), by at most {worst} level(s); {} px inked; {uncarried} uncarried",
        inked(&want)
    );
    assert!(inked(&want) > 6000, "setup: the scene drew {} px", inked(&want));
    assert_eq!(uncarried, 0);
    assert_eq!((px, worst), (0, 0), "a capability feature's pixels are not the desktop's");
}

/// **A command this build does not carry draws nothing and is counted.**
/// Without the features, the shadow, the two lines and the image are
/// four; a gradient, a path and a glass panel are counted in every build.
///
/// *Injection:* `Band::glass` falls through to the trait's provided body
/// (a tinted rounded rect): the count is 2 where 3 are wanted, and 238
/// more pixels are drawn.
#[test]
fn what_is_not_carried_is_counted_and_draws_nothing() {
    use fulgurite::display::{GradShape, Material, PathEl, PathPaint, Stops};
    let mut px = vec![Rgb565(0); (W * H) as usize];
    let mut text = NoText;
    let mut band = Band::new(&mut px, W, 0, &mut text);
    band.clear(PAGE);
    band.gradient([10.0, 10.0, 50.0, 50.0], Stops::two(RED, INK), GradShape::Linear { angle: 0.0 }, 0.0);
    band.glass([60.0, 10.0, 100.0, 50.0], 6.0, Material::FROSTED);
    band.path(
        &[PathEl::Move(fulgurite::desc::Point { x: 0.0, y: 0.0 }), PathEl::Line(fulgurite::desc::Point { x: 9.0, y: 9.0 })],
        fulgurite::display::AFFINE_IDENTITY,
        PathPaint { fill: RED, stroke: INK, width: 1.0 },
    );
    let always = band.uncarried();
    extras(&mut band);
    let n = band.uncarried();
    let page = Rgb565::from_rgb(PAGE.0, PAGE.1, PAGE.2);
    let drawn = px.iter().filter(|p| **p != page).count();
    let carried = [cfg!(feature = "shadow"), cfg!(feature = "line"), cfg!(feature = "image")];
    // `extras` is a shadow, a rounded rect, two lines and an image.
    let want = u32::from(!carried[0]) + 2 * u32::from(!carried[1]) + u32::from(!carried[2]);
    println!(
        "a gradient, a glass panel and a path: {always} uncarried (want 3); then a shadow, two lines and an image with features {carried:?}: {} more (want {want}); {drawn} px drawn",
        n - always
    );
    assert_eq!(always, 3, "a gradient, glass and a path are never carried");
    assert_eq!(n - always, want);
    if carried == [false; 3] {
        // Only the rounded rect between them drew: 80 x 44 with its corners.
        assert!(drawn > 3000 && drawn <= 80 * 44, "an uncarried command drew: {drawn} px");
    }
}

/// **RGB565 keeps full scale and blends in eight bits.**
#[test]
fn rgb565_packs_and_blends() {
    assert_eq!(Rgb565::from_rgb(255, 255, 255), Rgb565(0xFFFF));
    assert_eq!(Rgb565(0xFFFF).rgb(), (255, 255, 255));
    assert_eq!(Rgb565::from_rgb(255, 0, 0), Rgb565(0xF800));
    assert_eq!(Rgb565::from_rgb(0, 255, 0), Rgb565(0x07E0));
    assert_eq!(Rgb565::from_rgb(0, 0, 255), Rgb565(0x001F));
    let mut p = Rgb565::from_rgb(0, 0, 0);
    p.blend(Color(255, 255, 255, 255), 128);
    let (r, g, b) = p.rgb();
    // Half white over black, to the format's own precision.
    assert!((120..=136).contains(&r) && (124..=132).contains(&g) && (120..=136).contains(&b), "{r} {g} {b}");
    let before = p;
    p.blend(Color(9, 9, 9, 0), 255);
    p.blend(Color(9, 9, 9, 255), 0);
    assert_eq!(p, before, "a product of zero leaves the pixel");
}

/// A source that says 65,536 × 65,536 and holds one pixel.
#[cfg(feature = "image")]
struct Liar;

#[cfg(feature = "image")]
impl fulgurite::display::ImageSource for Liar {
    fn image(&self, _id: fulgurite::display::ImageId, _frame: u32) -> Option<(u32, u32, &[u8])> {
        Some((65_536, 65_536, &[200, 40, 30, 255]))
    }
}

/// **A sample past what a source holds draws nothing, at an offset that
/// wraps too** — M92/T92.48 (R-g-robust-7). The band computed a sample's
/// offset `(v × iw + u) × 4` in `u32`. Row 16,384 of a 65,536-wide image
/// starts at byte 2³², which is 0 in `u32`: the first pixel the source
/// holds, drawn where a pixel four gigabytes further on belongs. The
/// image is drawn 1:1 with that row on the band's first.
///
/// *Injection:* `blit_image` computes the offset in `u32` again. Debug:
/// "attempt to multiply with overflow". Release: 1 px drawn (bound 0).
#[cfg(feature = "image")]
#[test]
fn a_sample_past_the_source_draws_nothing_where_its_offset_wraps() {
    let page = Rgba8([240, 238, 230, 255]);
    let mut px = vec![page; 8 * 8];
    let mut text = NoText;
    let mut band = Band::new(&mut px, 8, 0, &mut text).with_images(&Liar);
    band.image([0.0, -16_384.0, 65_536.0, 49_152.0], fulgurite::display::ImageId(1), Color(255, 255, 255, 255), 0);
    let drawn = px.iter().filter(|p| p.0 != page.0).count();
    println!("a 65536 x 65536 source of one pixel, row 16384 on the band: {drawn} px drawn (bound 0)");
    assert_eq!(drawn, 0, "a pixel was drawn from an offset that wrapped to the source's first");
    // And what the source does hold is drawn: its one pixel, at 8 px a
    // texel, covers the band.
    let mut px = vec![page; 8 * 8];
    let mut band = Band::new(&mut px, 8, 0, &mut text).with_images(&Liar);
    band.image([0.0, 0.0, 524_288.0, 524_288.0], fulgurite::display::ImageId(1), Color(255, 255, 255, 255), 0);
    let drawn = px.iter().filter(|p| p.0 == [200, 40, 30, 255]).count();
    assert_eq!(drawn, 64, "setup: the source's one pixel, at 8 px a texel, was to cover the 8 x 8 band");
}

#[path = "../../fulgurite-shell/tests/fonts/pinned.rs"]
mod pinned;

/// Text at the baked size, above it, below it and wrapped, at a pitch,
/// translucent, and cut by a clip. The wrapped run is longer than one
/// [`fulgurite_device::RUN_CHUNK`].
fn words(p: &mut dyn Painter) {
    p.text([4.0, 2.0, 156.0, 22.0], "Volume 42%", FACE.px, INK);
    p.text([4.0, 22.0, 156.0, 46.0], "Embedded", 18.0, RED);
    p.text([4.0, 48.0, 84.0, 118.0], "wrapped over several lines, here", 12.0, INK);
    p.text_run([88.0, 48.0, 156.0, 118.0], "one\ntwo", FACE.px, 400.0, 28, fulgurite::style::TextLook::from_align(fulgurite::style::TextAlign::Start), GLAZE);
    p.push_clip([100.0, 0.0, 130.0, 12.0]);
    p.text([96.0, 0.0, 160.0, 20.0], "clipped", FACE.px, INK);
    p.pop_clip();
}

/// **A baked face is drawn as the desktop draws it** — M92/T92.42
/// (R-g-emb-10, R-g-text-11). Three painters of one face:
///
/// - the shell's canvas, through a `TextPaint` over the face (placements
///   collected, coverage lent or built);
/// - a band over that same `TextPaint` (placements copied sixteen at a
///   time);
/// - `Band::baked`: no painter object, no copy, each glyph blended from
///   the face's coverage as the face's placer reaches it.
///
/// One placer and one scaling rule, both the core's, so the three are
/// one frame: 0 px apart, at 8 bits a pixel and at 4.
///
/// *Injection:* `Band::run_baked` samples with `face.sample` and the
/// baked size (`sample(g, x, y)` for `sample_scaled(g, p.w, p.h, x, y)`):
/// 1,413 px differ from the desktop at 8 bpp (largest 220 levels), and
/// as many from the band over a `TextPaint`.
#[test]
fn a_baked_face_is_drawn_as_the_desktop_draws_it() {
    let packed = bake_font::bake(pinned::bytes(), FACE.px, &bake_font::ascii(), 4).expect("the pinned face bakes").leak();
    for (name, face) in [("8 bpp", FACE), ("4 bpp", packed)] {
        let faces = || Faces::new(vec![face]);
        let mut list = DisplayList::new();
        words(&mut list);
        let mut c = Canvas::with_painter(W, H, Box::new(BakedPaint::new(faces())));
        c.clear(Color(1, 2, 3, 255));
        c.render_scene(Scene { page: Some(PAGE), ..Scene::whole(&list, W, H) });

        let mut baked = vec![Rgba8([1, 2, 3, 255]); (W * H) as usize];
        for (i, px) in baked.chunks_mut((W * 8) as usize).enumerate() {
            let mut band = Band::baked(px, W, i as u32 * 8, face);
            band.clear(PAGE);
            words(&mut band);
            assert_eq!(band.uncarried(), 0);
        }
        let mut chunked = vec![Rgba8([1, 2, 3, 255]); (W * H) as usize];
        let mut text = BakedPaint::new(faces());
        for (i, px) in chunked.chunks_mut((W * 8) as usize).enumerate() {
            let mut band = Band::new(px, W, i as u32 * 8, &mut text);
            band.clear(PAGE);
            words(&mut band);
        }
        let bytes = |f: &[Rgba8]| f.iter().flat_map(|p| p.0).collect::<Vec<u8>>();
        let (baked, chunked) = (bytes(&baked), bytes(&chunked));
        let ink = inked(&c.pixels);
        let (d_desk, lv) = differ(&baked, &c.pixels);
        let (d_chunk, _) = differ(&baked, &chunked);
        println!(
            "a baked face, {name}: {ink} px of text; the band's own blit differs from the desktop canvas by {d_desk} px (bound 0, largest {lv} levels) and from a band over a TextPaint by {d_chunk} px (bound 0)"
        );
        assert!(ink > 1500, "setup: only {ink} px of text were drawn at {name}");
        assert_eq!(d_desk, 0, "the device's baked text is not the desktop's at {name}");
        assert_eq!(d_chunk, 0, "a band's two text paths draw different frames at {name}");
    }
}

/// **An aligned run is drawn as the desktop draws it** — M63/T63.3. A
/// baked face holds no buffer, so `BakedFace::place` finds each line's ink
/// by shaping the run again before it hands the line out
/// (`fulgurite::ops::HONOURS_TEXT_ALIGN`, on here with `std`); the three
/// painters of [`a_baked_face_is_drawn_as_the_desktop_draws_it`] must still
/// agree to the pixel, and each line must have moved: `End` puts every
/// line's ink within a pixel of the box's right, `Center` its middle within
/// half a pixel of the box's.
///
/// *Injections:* `BakedFace::place` ignoring `align`: every line stays at
/// the left, "End line 0 ends at 39, the box at 150"; `Band::run_baked`
/// handing the face `Start`: the band differs from the desktop by 2,184 px;
/// `Band::run_chunked` handing its `TextPaint` `Start`: the two band paths
/// differ by 2,184 px.
#[test]
fn an_aligned_run_is_drawn_as_the_desktop_draws_it() {
    use fulgurite::style::TextAlign;
    let rects = [(TextAlign::End, [10.0f32, 4.0, 150.0, 56.0]), (TextAlign::Center, [10.0, 60.0, 150.0, 112.0])];
    let words = |p: &mut dyn Painter| {
        for (a, r) in rects {
            p.text_run(r, "one\ntwo three", FACE.px, 400.0, 0, fulgurite::style::TextLook::from_align(a), INK);
        }
    };
    let faces = || Faces::new(vec![FACE]);
    let mut list = DisplayList::new();
    words(&mut list);
    let mut c = Canvas::with_painter(W, H, Box::new(BakedPaint::new(faces())));
    c.clear(Color(1, 2, 3, 255));
    c.render_scene(Scene { page: Some(PAGE), ..Scene::whole(&list, W, H) });
    let mut baked = vec![Rgba8([1, 2, 3, 255]); (W * H) as usize];
    for (i, px) in baked.chunks_mut((W * 8) as usize).enumerate() {
        let mut band = Band::baked(px, W, i as u32 * 8, FACE);
        band.clear(PAGE);
        words(&mut band);
    }
    let mut chunked = vec![Rgba8([1, 2, 3, 255]); (W * H) as usize];
    let mut text = BakedPaint::new(faces());
    for (i, px) in chunked.chunks_mut((W * 8) as usize).enumerate() {
        let mut band = Band::new(px, W, i as u32 * 8, &mut text);
        band.clear(PAGE);
        words(&mut band);
    }
    let bytes = |f: &[Rgba8]| f.iter().flat_map(|p| p.0).collect::<Vec<u8>>();
    let (baked, chunked) = (bytes(&baked), bytes(&chunked));
    // Each line's ink columns, from the desktop canvas: bands of inked rows
    // inside each rect.
    let ink = |x: u32, y: u32| {
        let i = ((y * W + x) * 4) as usize;
        c.pixels[i..i + 3] != [PAGE.0, PAGE.1, PAGE.2]
    };
    for (a, r) in rects {
        let mut lines: Vec<(u32, u32)> = Vec::new();
        let mut open = false;
        for y in r[1] as u32..r[3] as u32 {
            let row: Vec<u32> = (r[0] as u32..r[2] as u32).filter(|&x| ink(x, y)).collect();
            match (row.first(), row.last()) {
                (Some(&l), Some(&rr)) if open => {
                    let last = lines.last_mut().unwrap();
                    *last = (last.0.min(l), last.1.max(rr + 1));
                }
                (Some(&l), Some(&rr)) => {
                    lines.push((l, rr + 1));
                    open = true;
                }
                _ => open = false,
            }
        }
        println!("{a:?} in {:?}: line ink {lines:?}", [r[0], r[2]]);
        assert_eq!(lines.len(), 2, "setup: {a:?} painted {} line(s), not 2", lines.len());
        for (k, (l, rr)) in lines.iter().enumerate() {
            let (l, rr) = (*l as f32, *rr as f32);
            match a {
                TextAlign::End => assert!((0.0..=1.0).contains(&(r[2] - rr)), "End line {k} ends at {rr}, the box at {}", r[2]),
                _ => assert!(((l + rr) / 2.0 - (r[0] + r[2]) / 2.0).abs() <= 0.5, "Center line {k}'s ink centre is {}, the box's {}", (l + rr) / 2.0, (r[0] + r[2]) / 2.0),
            }
        }
    }
    let (d_desk, lv) = differ(&baked, &c.pixels);
    let (d_chunk, _) = differ(&baked, &chunked);
    println!("aligned runs: the band's own blit differs from the desktop canvas by {d_desk} px (bound 0, largest {lv} levels) and from a band over a TextPaint by {d_chunk} px (bound 0)");
    assert_eq!(d_desk, 0, "the device's aligned baked text is not the desktop's");
    assert_eq!(d_chunk, 0, "a band's two text paths align differently");
}

/// **Random single commands, the two canvases** (M94d, R-h-close-51): the
/// scenes above are chosen, and the bound 0 held only for them. A
/// shadow's alpha had a hard step where its distance reaches -1 (inside
/// the shape: full alpha, then nothing), and the distance came through
/// each canvas's own square root, so at an exact tie one canvas drew a
/// whole shadow row and the other none: seed 28,006, a half-pixel edge
/// with a radius that puts pixel centres exactly one unit in, 37 px by
/// 124 levels on row 25. A shadow takes the root IEEE rounds on every
/// canvas now (`raster::Math::sqrt_rounded`); with the device's put back
/// to `num::sqrt`, seed 28,006 is the one list past a level again.
///
/// The review's random-list probe, ported: a fixed xorshift seed per list, the
/// same draw, 64 x 48, page white, `Damage::All`, through the desktop
/// canvas and a whole-frame `Band<Rgba8>` as a `Renderer`. Every list in
/// `1..=LISTS`, the review's two seeds among them. The bound is the module's:
/// **one level**, the two roots rounding a coverage to neighbouring bytes
/// at an antialiased edge (7 of the 30,000 lists, measured 2026-12-02: rounded rects, rings and
/// a line; no shadow);
/// the lists past it are printed beside their bound, 0.
#[cfg(all(feature = "shadow", feature = "line", feature = "image"))]
#[test]
fn random_single_commands_are_the_desktops_bytes() {
    use fulgurite::desc::Point;
    use fulgurite::display::{Cmd, ImageId};
    use fulgurite_shell::image::ImageStore;

    // Past the review's shadow tie (seed 28,006) and its sub-pixel line
    // (28,676, R-h-close-52's), which this range holds.
    const LISTS: u64 = 30_000;

    struct Rng(u64);
    impl Rng {
        fn next(&mut self) -> u64 {
            self.0 ^= self.0 << 13;
            self.0 ^= self.0 >> 7;
            self.0 ^= self.0 << 17;
            self.0
        }
        fn f(&mut self, lo: f32, hi: f32) -> f32 {
            lo + (self.next() % 100_000) as f32 / 100_000.0 * (hi - lo)
        }
        fn q(&mut self, lo: f32, hi: f32) -> f32 {
            (self.f(lo, hi) * 4.0).round() / 4.0 + if self.next().is_multiple_of(3) { 0.3 } else { 0.0 }
        }
        fn c(&mut self) -> Color {
            let a = [64u8, 128, 200, 255][(self.next() % 4) as usize];
            Color((self.next() % 256) as u8, (self.next() % 256) as u8, (self.next() % 256) as u8, a)
        }
        fn rect(&mut self, w: f32, h: f32) -> [f32; 4] {
            let (x0, y0) = (self.q(-10.0, w), self.q(-10.0, h));
            [x0, y0, x0 + self.q(0.5, w), y0 + self.q(0.5, h)]
        }
    }

    let (w, h) = (64u32, 48u32);
    let (wf, hf) = (w as f32, h as f32);
    let mut store = ImageStore::new();
    let px: Vec<u8> = (0..7 * 5 * 4).map(|i| (i * 37 % 256) as u8).collect();
    assert_eq!(store.insert(ImageId(1), 7, 5, vec![px]), Some(0), "setup: a first insert answers frame 0");
    let page = Color(255, 255, 255, 255);
    let names = ["rect", "rounded", "stroked", "shadow", "line", "image", "rect"];
    let (mut differing, mut past, mut worst, mut first) = ([0usize; 7], 0usize, 0u8, None);
    for seed in 1..=LISTS {
        let mut r = Rng(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
        let mut list = DisplayList::default();
        let kind = (r.next() % 7) as usize;
        let c = r.c();
        let cmd = match kind {
            0 => Cmd::Rect { rect: r.rect(wf, hf), color: c },
            1 => Cmd::RoundedRect { rect: r.rect(wf, hf), color: c, radius: r.f(0.0, 30.0) },
            2 => Cmd::StrokedRect { rect: r.rect(wf, hf), color: c, radius: r.f(0.0, 30.0), width: r.f(0.1, 10.0) },
            3 => Cmd::Shadow { rect: r.rect(wf, hf), color: c, radius: r.f(0.0, 20.0), spread: r.f(0.5, 20.0), offset: Point { x: r.f(-8.0, 8.0), y: r.f(-8.0, 8.0) } },
            4 => Cmd::Line {
                a: Point { x: r.q(-10.0, 70.0), y: r.q(-10.0, 50.0) },
                b: Point { x: r.q(-10.0, 70.0), y: r.q(-10.0, 50.0) },
                width: r.f(0.1, 8.0),
                color: c,
            },
            5 => Cmd::Image { rect: r.rect(wf, hf), id: ImageId(1), tint: c, frame: 0 },
            _ => Cmd::Rect { rect: r.rect(wf, hf), color: c },
        };
        if r.next().is_multiple_of(2) {
            list.cmds.push(Cmd::PushClip { rect: r.rect(wf, hf) });
        }
        list.cmds.push(cmd);
        let mut cv = Canvas::new(w, h);
        cv.images = Some(Box::new(store.clone()));
        cv.clear(page);
        cv.render_within(&list, [0.0, 0.0, wf, hf]);
        let mut rows = vec![Rgba8([0; 4]); (w * h) as usize];
        let mut nt = NoText;
        {
            let mut band = Band::new(&mut rows, w, 0, &mut nt).with_images(&store);
            band.render_scene(Scene { damage: Damage::All, page: Some(page), ..Scene::whole(&list, w, h) });
        }
        let (mut n, mut level) = (0, 0u8);
        for (i, p) in rows.iter().enumerate() {
            let d = (0..3).map(|k| cv.pixels[i * 4 + k].abs_diff(p.0[k])).max().unwrap_or(0);
            if d > 0 {
                n += 1;
                level = level.max(d);
            }
        }
        if n > 0 {
            differing[kind] += 1;
            worst = worst.max(level);
        }
        if level > 1 {
            past += 1;
            let case = format!("seed {seed}: {n} px by {level} levels: {:?}", list.cmds);
            println!("  {case}");
            first.get_or_insert(case);
        }
    }
    let total: usize = differing.iter().sum();
    let per: Vec<String> = names.iter().zip(differing).map(|(k, n)| format!("{k} {n}")).collect();
    println!(
        "{LISTS} lists: {past} differ from the desktop canvas by more than one level (bound 0); \
         {total} differ at all, worst {worst} level(s); per kind: {}",
        per.join(", ")
    );
    assert_eq!(past, 0, "the device band is past a level from the desktop's bytes: first {}", first.unwrap_or_default());
}

#[cfg(feature = "alloc")]
#[path = "../../fulgurite-shell/tests/support/nonfinite.rs"]
mod nonfinite;

/// A list through `Band`'s `Renderer`, bands of 7 rows: the pixels inked
/// over the page.
#[cfg(feature = "alloc")]
fn band_inks(list: &DisplayList) -> usize {
    inked(&band_frame(list))
}

/// A list through `Band`'s `Renderer`, bands of 7 rows, over the page.
#[cfg(feature = "alloc")]
fn band_frame(list: &DisplayList) -> Vec<u8> {
    let mut frame = vec![Rgba8([PAGE.0, PAGE.1, PAGE.2, 255]); (W * H) as usize];
    let mut text = BakedPaint::new(faces());
    #[cfg(feature = "image")]
    let images = Checker::new();
    for (i, px) in frame.chunks_mut((W * 7) as usize).enumerate() {
        let band = Band::new(px, W, i as u32 * 7, &mut text);
        #[cfg(feature = "image")]
        let band = band.with_images(&images);
        let mut band = band;
        band.render_scene(Scene { page: Some(PAGE), ..Scene::whole(list, W, H) });
    }
    frame.iter().flat_map(|p| p.0).collect()
}

/// **Finite but odd values: a band draws the desktop's bytes** —
/// R-m-close-7, from M98/T98.33's sweep. The kinds a band carries, every
/// float field at -40 and 1e9, through `render_scene` and through the
/// desktop canvas: the same bytes, or one level at an antialiased edge (the
/// two square roots, as `random_single_commands_are_the_desktops_bytes`
/// allows). A border reaching x 1e9 measured its coverage from an edge
/// whose `f32` step there is 64 px, on both rasters.
#[cfg(feature = "alloc")]
#[test]
fn finite_odd_values_are_the_desktops_bytes_on_a_band() {
    let mut kinds = vec!["Rect", "RoundedRect", "StrokedRect", "Text", "PushClip"];
    if cfg!(feature = "shadow") {
        kinds.push("Shadow");
    }
    if cfg!(feature = "line") {
        kinds.push("Line");
    }
    if cfg!(feature = "image") {
        kinds.push("Image");
    }
    let bases = nonfinite::bases(fulgurite::display::ImageId(1), &kinds);
    // Not a text size of 1e9: a glyph rasterised whole, a cost question.
    let cases: Vec<_> = nonfinite::cases(&bases, &nonfinite::ODD).into_iter().filter(|(n, _)| n != "Text.size = 1e9").collect();
    let mut wrong = Vec::new();
    for (name, l) in &cases {
        let mut c = Canvas::with_painter(W, H, Box::new(BakedPaint::new(faces())));
        #[cfg(feature = "image")]
        {
            c.images = Some(Box::new(Checker::new()));
        }
        c.clear(PAGE);
        c.render_scene(Scene { page: Some(PAGE), ..Scene::whole(l, W, H) });
        let (px, worst) = differ(&band_frame(l), &c.pixels);
        if worst > 1 {
            wrong.push(format!("{name}: {px} px differ, by up to {worst}"));
        }
    }
    println!("band against desktop: {} kinds, {} odd cases, {} differ by more than one level (bound 0)", bases.len(), cases.len(), wrong.len());
    for w in &wrong {
        println!("  {w}");
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// **A non-finite value draws nothing on a band, clips included** —
/// M98/T98.33 (R-m-shell-3, Q11). `Band` is the firmware's raster, the
/// third beside the canvas and the GPU, and pushed a clip as it came, so a
/// NaN edge admitted what `f32::max` and `min` guessed. The kinds a band
/// carries in this build, each float field set in turn to NaN, inf and
/// -inf (`fulgurite-shell/tests/support/nonfinite.rs`), through
/// `render_scene`: 0 px each. The setup asserts each finite base inks.
#[cfg(feature = "alloc")]
#[test]
fn a_non_finite_value_draws_nothing_on_a_band() {
    let mut kinds = vec!["Rect", "RoundedRect", "StrokedRect", "Text", "PushClip"];
    if cfg!(feature = "shadow") {
        kinds.push("Shadow");
    }
    if cfg!(feature = "line") {
        kinds.push("Line");
    }
    if cfg!(feature = "image") {
        kinds.push("Image");
    }
    let bases = nonfinite::bases(fulgurite::display::ImageId(1), &kinds);
    for b in &bases {
        let n = band_inks(&b.list);
        println!("setup: {:>12} finite inks {n} px", b.name);
        assert!(n > 0, "setup: the finite {} inks nothing on a band", b.name);
    }
    let cases = nonfinite::cases(&bases, &nonfinite::NON_FINITE);
    let wrong: Vec<String> =
        cases.iter().filter_map(|(name, l)| Some(band_inks(l)).filter(|n| *n > 0).map(|n| format!("{name}: inked {n} px"))).collect();
    println!(
        "band: {} kinds ({}), {} cases, {} inked (bound 0)",
        bases.len(),
        bases.iter().map(|b| b.name).collect::<Vec<_>>().join(", "),
        cases.len(),
        wrong.len()
    );
    for w in &wrong {
        println!("  {w}");
    }
    assert!(wrong.is_empty(), "{} non-finite cases drew on a band: {wrong:#?}", wrong.len());
}

/// **An edge at 1e9 draws what an edge at 4,000 draws, on a band** —
/// R-m-close-7. The desktop comparison above cannot see it: the band and
/// the canvas share their arithmetic, so both measured a border's and a
/// shadow's coverage from an edge whose `f32` step at 1e9 is 64 px, and
/// agreed. Here the band is held to itself with the edge just past the
/// surface (`support/nonfinite.rs`'s `far_cases`).
#[cfg(feature = "alloc")]
#[test]
fn an_edge_far_past_the_surface_draws_as_one_just_past_it_on_a_band() {
    let mut kinds = vec!["Rect", "RoundedRect", "StrokedRect", "PushClip"];
    if cfg!(feature = "shadow") {
        kinds.push("Shadow");
    }
    let cases = nonfinite::far_cases(&nonfinite::bases(fulgurite::display::ImageId(1), &kinds));
    let wrong: Vec<String> = cases
        .iter()
        .filter_map(|(name, near, far)| {
            let (px, worst) = differ(&band_frame(near), &band_frame(far));
            (px > 0).then(|| format!("{name}: {px} px differ from the edge at 4,000, by up to {worst}"))
        })
        .collect();
    println!("band: {} far-edge cases, {} differ (bound 0)", cases.len(), wrong.len());
    for w in &wrong {
        println!("  {w}");
    }
    assert!(cases.len() >= 16, "setup: only {} cases", cases.len());
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// A painter over the pinned face whose every glyph's coverage is cut:
/// its real `(w, h)` with `keep(w, h, len)` bytes of its slice.
struct Cut {
    inner: BakedPaint,
    keep: fn(u32, u32, usize) -> usize,
}

impl fulgurite::text::TextPaint for Cut {
    fn place(&mut self, text: &str, px: f32, weight: f32, line_height: u8, look: fulgurite::style::TextLook, max_w: f32) -> (&[fulgurite::text::Placement], fulgurite::Size) {
        self.inner.place(text, px, weight, line_height, look, max_w)
    }
    fn coverage(&self, key: fulgurite::text::GlyphKey, f: &mut dyn FnMut(u32, u32, &[u8])) {
        let keep = self.keep;
        self.inner.coverage(key, &mut |w, h, cov| f(w, h, &cov[..keep(w, h, cov.len()).min(cov.len())]));
    }
    fn generation(&self) -> u32 {
        self.inner.generation()
    }
}

/// **A short coverage slice draws what it covers, on the band as on the
/// canvas** — M100/T100.24 (R-o-gpu-3), `fulgurite-wgpu`'s
/// `tests/hostile_seams.rs`'s `Band` leg, here because it needs no
/// adapter. Every glyph of [`words`] answers its real size with its slice
/// one byte short, or with half its rows and one column of the next; the
/// band and the desktop canvas must be the same bytes, and the half cut
/// must ink strictly between the whole text and none of it (so the rows a
/// slice holds are drawn). At the base the canvas panicked in
/// `blit_glyph` on the first short glyph; the band did not, and drew the
/// covered rows (`cov.get(..).copied().unwrap_or(0)`). Injection: the
/// band's read made to drop the whole glyph on a short slice, red by name
/// on the band.
#[test]
fn a_short_coverage_slice_draws_what_it_covers_on_the_band() {
    let draw_desktop = |keep: fn(u32, u32, usize) -> usize| {
        let mut list = DisplayList::new();
        words(&mut list);
        let mut c = Canvas::with_painter(W, H, Box::new(Cut { inner: BakedPaint::new(faces()), keep }));
        c.clear(Color(1, 2, 3, 255));
        c.render_scene(Scene { page: Some(PAGE), ..Scene::whole(&list, W, H) });
        c.pixels
    };
    let draw_band = |keep: fn(u32, u32, usize) -> usize| {
        let mut frame = vec![Rgba8([1, 2, 3, 255]); (W * H) as usize];
        let mut text = Cut { inner: BakedPaint::new(faces()), keep };
        for (i, px) in frame.chunks_mut((W * 7) as usize).enumerate() {
            let mut band = Band::new(px, W, i as u32 * 7, &mut text);
            band.clear(PAGE);
            words(&mut band);
        }
        frame.iter().flat_map(|p| p.0).collect::<Vec<u8>>()
    };
    let whole = inked(&draw_desktop(|_, _, n| n));
    let none = inked(&draw_desktop(|_, _, _| 0));
    for (name, keep) in [
        ("one byte short", (|_, _, n| n.saturating_sub(1)) as fn(u32, u32, usize) -> usize),
        ("half the rows", |w, h, _| ((h / 2) * w + 1) as usize),
    ] {
        let (desk, band) = (draw_desktop(keep), draw_band(keep));
        let (d, lv) = differ(&band, &desk);
        let (ink_desk, ink_band) = (inked(&desk), inked(&band));
        println!(
            "{name}: canvas inks {ink_desk} px, band {ink_band} px (whole text {whole}, none {none}); {d} px differ (bound 0, largest {lv} levels)"
        );
        assert!(whole > 1500 && none < whole, "setup: {whole} px of whole text, {none} with every slice empty");
        if name == "half the rows" {
            assert!(none < ink_desk && ink_desk < whole, "the half-covered text inked {ink_desk} px on the canvas, not between {none} and {whole}");
        }
        assert_eq!(d, 0, "{name}: the band's short-slice text is not the canvas's ({ink_band} px against {ink_desk})");
    }
}
