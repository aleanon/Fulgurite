//! **The renderer seam, held by its second implementation** — M92/T92.46
//! (R-g-trait-12; rule 4 of `docs/plan-goal-fixes-d06e7bec.md` §1).
//!
//! `renderer_seam::Flat` is a renderer outside the crates that define
//! `Renderer` and `Raster`. What these hold:
//!
//! - a scene reaches a renderer whole through a forwarding wrapper: its
//!   damage, its page, its image store and its text painter;
//! - a partial redraw through the seam leaves the frame a full one draws;
//! - the shell's canvas, driven through the same trait, draws what its own
//!   partial-redraw methods draw, and what the toy draws where both can.
//!
//! No test here reads a system font: the painter is a toy too.

use fulgurite::display::{lend_text, Cmd, Color, DisplayList, ImageId, ImageSource, Renderer, Scene};
use fulgurite::retain::Damage;
use fulgurite::text::{GlyphKey, Placement, TextPaint};
use fulgurite::Size;
use fulgurite_shell::backend::Raster;
use fulgurite_shell::software::Canvas;
use renderer_seam::{Flat, Seen, PAGE};

const W: u32 = 120;
const H: u32 = 80;
const RED: Color = Color(200, 30, 30, 255);
const BLUE: Color = Color(30, 30, 200, 255);

/// A renderer that wraps another and forwards to it: the shape a
/// consumer's instrumented or filtering renderer has.
struct Wrapping<R>(R);

impl<R: Renderer> Renderer for Wrapping<R> {
    fn render_scene(&mut self, scene: Scene<'_>) {
        self.0.render_scene(scene)
    }
}

/// One 6 × 8 cell a character, 7 px apart, with one row of ink whose
/// height in the cell is the character's: a painter of no face, under
/// which two different characters still draw different pixels.
struct Boxes(Vec<Placement>);

impl TextPaint for Boxes {
    /// One line, so it is aligned whole (M63/T63.3, `text::align_line`).
    fn place(&mut self, text: &str, px: f32, _weight: f32, _line_height: u8, look: fulgurite::style::TextLook, max_w: f32) -> (&[Placement], Size) {
        self.0.clear();
        for (i, c) in text.chars().enumerate() {
            let key = GlyphKey { px_bits: px.to_bits(), index: c as u16, face: 0, phase: 0 };
            self.0.push(Placement { key, x: i as f32 * 7.0, y: 0.0, w: 6, h: 8 });
        }
        fulgurite::text::align_line(&mut self.0, look.align(), max_w);
        (&self.0, Size { w: self.0.len() as f32 * 7.0, h: 8.0 })
    }
    fn coverage(&self, key: GlyphKey, f: &mut dyn FnMut(u32, u32, &[u8])) {
        let mut cell = [0u8; 48];
        let row = (key.index % 8) as usize;
        cell[row * 6..row * 6 + 6].fill(255);
        f(6, 8, &cell);
    }
    fn generation(&self) -> u32 {
        7
    }
}

/// One 1 × 1 image, whatever the id.
struct OnePixel([u8; 4]);

impl ImageSource for OnePixel {
    fn image(&self, _id: ImageId, _frame: u32) -> Option<(u32, u32, &[u8])> {
        Some((1, 1, &self.0))
    }
}

/// A rect, a clipped rect, a run of text and an image.
fn list() -> DisplayList {
    let mut l = DisplayList::new();
    l.rect([10.0, 10.0, 60.0, 40.0], RED);
    l.push_clip([20.0, 20.0, 100.0, 70.0]);
    l.rect([0.0, 30.0, 120.0, 50.0], BLUE);
    l.pop_clip();
    l.text([12.0, 54.0, 110.0, 66.0], "seam", 8.0, Color::BLACK);
    l.image([90.0, 4.0, 110.0, 16.0], ImageId(3), Color::TRANSPARENT, 0);
    l
}

fn differing(a: &[u8], b: &[u8]) -> usize {
    assert_eq!(a.len(), b.len(), "setup: two frames of one size");
    a.chunks_exact(4).zip(b.chunks_exact(4)).filter(|(x, y)| x != y).count()
}

/// **A wrapper forwards the scene it is handed, whole** — rule 4's
/// injection target. A region, a page, a store and a painter go in
/// through a wrapper; the renderer under it must see each of them, and
/// draw what a bare one draws.
///
/// *Injection:* `Wrapping::render_scene` calls
/// `self.0.render_scene(Scene::whole(scene.list, scene.width, scene.height))`,
/// which is what a wrapper that rebuilt the frame instead of forwarding
/// it would do. The renderer under it is then asked for the whole target
/// and lent nothing, and every assertion below names what was lost.
/// Until T92.47 the trait kept a provided `render(list, w, h)` that did
/// exactly this in one call (R-g-close-39); it is gone, so the mistake
/// now has to be written out.
#[test]
fn a_wrapper_forwards_the_scene_whole() {
    let l = list();
    let region = [8.0, 8.0, 70.0, 70.0];
    let store = OnePixel([10, 200, 10, 255]);
    let draw = |r: &mut dyn Renderer, paint: &mut Boxes| {
        r.render_scene(Scene {
            damage: Damage::rect(region),
            page: Some(PAGE),
            images: Some(&store),
            text: lend_text(Some(paint)),
            ..Scene::whole(&l, W, H)
        })
    };
    let mut bare = Flat::new(W, H);
    draw(&mut bare, &mut Boxes(Vec::new()));
    let mut wrapped = Wrapping(Flat::new(W, H));
    draw(&mut wrapped, &mut Boxes(Vec::new()));

    let want = Seen { regions: 1, damaged_px: 62 * 62, page: Some(PAGE), images: true, text: true, glyphs: 4 };
    let got = wrapped.0.last;
    let d = differing(&wrapped.0.pixels, &bare.pixels);
    println!(
        "through a wrapper: {} region(s), {} px asked (the region is {} px, the target {}), page {:?}, images {}, text {}, {} glyphs; {d} px differ from a bare renderer (bound 0)",
        got.regions,
        got.damaged_px,
        62 * 62,
        W * H,
        got.page,
        got.images,
        got.text,
        got.glyphs
    );
    assert_eq!(bare.last, want, "setup: the bare renderer did not see the scene as built");
    let ink = bare.pixels.chunks_exact(4).filter(|p| p[..] == [0, 0, 0, 255]).count();
    assert_eq!(ink, 4 * 6, "setup: four glyphs of six pixels each were to be drawn");
    assert_eq!(got.damaged_px, want.damaged_px, "the wrapper did not forward the damage: the renderer was asked for {} px", got.damaged_px);
    assert_eq!(got.page, want.page, "the wrapper did not forward the page");
    assert!(got.images, "the wrapper did not forward the frame's image store");
    assert!(got.text, "the wrapper did not forward the text painter");
    assert_eq!(d, 0, "the wrapped renderer drew another frame");
    // Outside the region nothing is written: the target was zeroed.
    let written_outside = wrapped.0.pixels.chunks_exact(4).enumerate().filter(|(i, p)| {
        let (x, y) = (*i as u32 % W, *i as u32 / W);
        (!(8..70).contains(&x) || !(8..70).contains(&y)) && p[3] != 0
    });
    assert_eq!(written_outside.count(), 0, "pixels outside the damage were written");
}

/// **A partial redraw through the seam is the frame a full one draws.**
/// The program's own host, clicked: the damage it reports is drawn onto
/// the renderer that holds the frame before, and compared with a fresh
/// renderer drawing the frame after, whole.
///
/// *Injection:* `Flat::render_scene` skips the page clear. The old
/// count's ink stays beside the new one's and 6 px differ. (The painter
/// gives each character its own row for this: under solid boxes "4" and
/// "5" were the same pixels, and the injection left the test green.)
#[test]
fn a_partial_redraw_through_the_seam_equals_a_full_one() {
    let mut host = renderer_seam::program(4).host::<fulgurite::retain::Incremental, fulgurite::Everything>();
    let (w, h) = renderer_seam::SIZE;
    let frame = |flat: &mut Flat, list: &DisplayList, damage: Damage| {
        flat.render_scene(Scene {
            damage,
            page: Some(PAGE),
            text: lend_text(Some(&mut Boxes(Vec::new()))),
            ..Scene::whole(list, w, h)
        })
    };
    host.pump();
    host.pump();
    let mut kept = Flat::new(w, h);
    let first = host.take_damage_for_age(0);
    assert_eq!(first, Damage::All, "setup: a buffer of age 0 is drawn whole");
    frame(&mut kept, &host.list, first);
    let before = kept.pixels.clone();

    // The button is the tree's last node.
    let b = host.states[host.states.len() - 1];
    host.click(b.pos.x + b.size.w / 2.0, b.pos.y + b.size.h / 2.0);
    host.pump();
    assert_eq!(host.app.count, 5, "setup: the click did not land on the button");
    let damage = host.take_damage_for_age(1);
    frame(&mut kept, &host.list, damage);
    let partial = kept.last;

    let mut fresh = Flat::new(w, h);
    frame(&mut fresh, &host.list, Damage::All);
    let d = differing(&kept.pixels, &fresh.pixels);
    let moved = differing(&before, &kept.pixels);
    println!(
        "a click: {} region(s), {} px redrawn of {} ({:.1}%); the kept frame differs from a full one by {d} px (bound 0), and from the frame before by {moved} px",
        partial.regions,
        partial.damaged_px,
        w * h,
        partial.damaged_px as f64 * 100.0 / (w * h) as f64
    );
    assert!(matches!(damage, Damage::Regions(_)), "setup: the click damaged {damage:?}, not a region");
    assert!(partial.damaged_px < (w * h / 2) as u64, "setup: the damage is most of the window");
    assert!(moved > 0, "setup: the click changed no pixel");
    assert_eq!(d, 0, "the partial redraw left another frame than a full one");
}

/// **The canvas through the trait is the canvas** — and one renderer
/// among two. Driven as `&mut dyn Raster`, a damaged scene draws what
/// `clear_within` and `render_within` draw, and on a list of opaque
/// whole-pixel rects the toy and the canvas agree to the byte.
///
/// *Injection:* `Canvas::render_scene` ignores the scene's page. The
/// region keeps the frame before where no rect covers it, and 30 px
/// differ from the canvas's own methods. The same injection in the toy
/// is 30 px against the canvas.
#[test]
fn the_canvas_through_the_trait_draws_what_its_own_methods_draw() {
    let mut l = DisplayList::new();
    l.rect([10.0, 10.0, 60.0, 40.0], RED);
    l.push_clip([20.0, 20.0, 100.0, 70.0]);
    l.rect([0.0, 30.0, 120.0, 50.0], BLUE);
    l.pop_clip();
    assert!(l.cmds.iter().all(|c| matches!(c, Cmd::Rect { .. } | Cmd::PushClip { .. } | Cmd::PopClip)));
    let region = [15.0, 15.0, 46.0, 46.0];
    // Each starts on a frame that is not the page, so a clear shows.
    let start = |c: &mut Canvas| c.clear(Color(1, 2, 3, 255));

    let mut own = Canvas::new(W, H);
    start(&mut own);
    own.clear_within(region, PAGE);
    own.render_within(&l, region);

    let mut by_trait = Canvas::new(W, H);
    start(&mut by_trait);
    let r: &mut dyn Raster = &mut by_trait;
    r.render_scene(Scene { damage: Damage::rect(region), page: Some(PAGE), ..Scene::whole(&l, W, H) });
    let (rw, rh, px) = r.rgba();
    assert_eq!((rw, rh), (W, H));
    let d_own = differing(px, &own.pixels);

    let mut toy = Flat::new(W, H);
    toy.pixels.chunks_exact_mut(4).for_each(|p| p.copy_from_slice(&[1, 2, 3, 255]));
    toy.render_scene(Scene { damage: Damage::rect(region), page: Some(PAGE), ..Scene::whole(&l, W, H) });
    let d_toy = differing(&toy.pixels, &own.pixels);
    let inked = own.pixels.chunks_exact(4).filter(|p| p[..3] != [1, 2, 3]).count();
    println!(
        "a 31 x 31 region of {W} x {H}: the canvas through `Raster` differs from its own methods by {d_own} px (bound 0); the toy differs from the canvas by {d_toy} px (bound 0); {inked} px were redrawn"
    );
    assert_eq!(inked, 31 * 31, "setup: the region is not what was redrawn");
    assert_eq!(d_own, 0, "the canvas drew another frame through the trait");
    assert_eq!(d_toy, 0, "the toy and the canvas disagree on opaque rects");
}
