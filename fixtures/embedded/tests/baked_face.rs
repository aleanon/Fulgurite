//! **Gate: the baked face matches a live render** —
//! `docs/plan-embedded.md` T13.7, and M92/T92.42 for the placer, the
//! packed depths and a size the face was not baked at.
//!
//! `fixtures/embedded/src/face.rs` is generated, and generated data
//! rots silently: a regeneration at the wrong size, a hand-patched
//! advance, or a fontdue version bump all produce a face that still
//! *compiles* and draws subtly wrong glyphs. So every byte is checked
//! against a fresh `fontdue` rasterisation of the same TTF at the same
//! size — which is the one comparison a bitmap face can fail invisibly.
//!
//! The source font is the committed test face (M43/T43.11) -- the same
//! file `just bake-font` reads by default from the system -- so this runs
//! on every machine. It used to read the system copy and skip, passing,
//! where it was absent.

use embedded::face::FACE;
use fulgurite::cx::{Cluster, GlyphSink, TextMeasure};
use fulgurite::font::BakedFace;
use fulgurite::text::{pen_of, round_half_away, Placement};

/// The font and size `face.rs` was generated from. If you regenerate at
/// a different size, change this too — a mismatch here is the failure
/// this test exists to catch.
const PX: f32 = 16.0;

#[path = "../../../crates/fulgurite-shell/tests/fonts/pinned.rs"]
mod pinned;

fn font() -> fontdue::Font {
    fontdue::Font::from_bytes(pinned::bytes(), fontdue::FontSettings::default()).expect("the pinned face parses")
}

#[test]
fn every_baked_glyph_matches_a_live_render() {
    let font = font();

    assert_eq!(FACE.px, PX, "the face was baked at a different size than this test assumes");
    assert_eq!(FACE.bpp, 8, "this comparison is byte for byte: the committed face holds the rasteriser's bytes");
    let lm = font.horizontal_line_metrics(PX).expect("line metrics");
    assert_eq!(FACE.line_height, lm.new_line_size, "line height");
    assert_eq!(FACE.ascent, lm.ascent, "ascent");

    let mut bytes = 0usize;
    for g in FACE.glyphs {
        let (m, bitmap) = font.rasterize(g.ch, PX);
        assert_eq!(g.advance, m.advance_width, "advance of {:?}", g.ch);
        assert_eq!((g.w as usize, g.h as usize), (m.width, m.height), "extent of {:?}", g.ch);
        assert_eq!(g.left as i32, m.xmin, "left bearing of {:?}", g.ch);
        assert_eq!(g.top as i32, m.ymin + m.height as i32, "top edge of {:?}", g.ch);
        assert_eq!(FACE.coverage(g), &bitmap[..], "coverage of {:?}", g.ch);
        bytes += bitmap.len();
    }
    assert_eq!(bytes, FACE.cov.len(), "the blob has no bytes no glyph refers to");
    println!("baked_face: {} glyphs, {bytes} bytes, all matching", FACE.glyphs.len());
}

#[test]
fn the_table_is_sorted_so_lookup_can_binary_search() {
    assert!(FACE.glyphs.windows(2).all(|w| w[0].ch < w[1].ch), "GLYPHS must be sorted by ch");
    for g in FACE.glyphs {
        assert_eq!(FACE.glyph(g.ch).map(|f| f.ch), Some(g.ch));
    }
    assert!(FACE.glyph('\u{4e2d}').is_none(), "a glyph the face lacks is None, not a box");
}

/// **The committed face is what the baker writes today** — M92/T92.42.
/// The baker became a library a consumer runs on their own face, so the
/// tool that generated `face.rs` is held to it, record for record: a
/// change to the baker that would regenerate a different face is seen
/// here, and not when someone next regenerates.
///
/// *Injection:* `bake` rounds each coverage byte through `quantise(v, 7)`
/// at 8 bpp: "coverage of '!'" differs at the first antialiased byte.
#[test]
fn the_committed_face_is_the_bakers_output() {
    let baked = bake_font::bake(pinned::bytes(), PX, &bake_font::ascii(), 8).expect("the pinned face bakes");
    assert!(baked.missing.is_empty(), "setup: the pinned face lacks {:?}", baked.missing);
    assert_eq!(baked.glyphs.len(), FACE.glyphs.len(), "glyph count");
    assert_eq!((baked.px, baked.line_height, baked.ascent, baked.bpp), (FACE.px, FACE.line_height, FACE.ascent, FACE.bpp));
    for (b, g) in baked.glyphs.iter().zip(FACE.glyphs) {
        assert_eq!((b.ch, b.advance, b.off, b.w, b.h, b.left, b.top), (g.ch, g.advance, g.off, g.w, g.h, g.left, g.top), "record of {:?}", g.ch);
    }
    assert_eq!(baked.cov, FACE.cov, "the blob");
    println!("baked_face: the baker reproduces face.rs: {} records of {} B, {} B of coverage", FACE.glyphs.len(), core::mem::size_of::<fulgurite::font::Glyph>(), FACE.cov.len());
}

/// **A packed face reads back the rasteriser's coverage, to its depth**
/// — M92/T92.42 (R-g-emb-10, R-g-text-11). At 4, 2 and 1 bits a pixel
/// every sample of every glyph is the live render's byte quantised to
/// that depth and widened again, and the blob is that much smaller. The
/// sizes are the arm for the depth: printed, each beside the 8-bit one.
///
/// *Injection:* `BakedFace::sample` reads a 4-bit pixel's nibbles in the
/// other order (`4 * (x % 2)`): "'!' at (0, 0), 4 bpp" reads its
/// neighbour's coverage.
#[test]
fn a_packed_face_samples_the_live_render_at_its_depth() {
    let font = font();
    let chars = bake_font::ascii();
    let full = bake_font::bake(pinned::bytes(), PX, &chars, 8).unwrap();
    for bpp in [4u8, 2, 1] {
        let baked = bake_font::bake(pinned::bytes(), PX, &chars, bpp).unwrap();
        let face = baked.leak();
        let levels = (1u32 << bpp) - 1;
        let (mut samples, mut inked) = (0u32, 0u32);
        for g in face.glyphs {
            let (m, bitmap) = font.rasterize(g.ch, PX);
            assert_eq!((g.w as usize, g.h as usize), (m.width, m.height), "extent of {:?}", g.ch);
            for y in 0..g.h as u32 {
                for x in 0..g.w as u32 {
                    let live = bitmap[y as usize * m.width + x as usize] as u32;
                    let want = ((live * levels + 127) / 255 * 255 / levels) as u8;
                    assert_eq!(face.sample(g, x, y), want, "{:?} at ({x}, {y}), {bpp} bpp: the live byte is {live}", g.ch);
                    samples += 1;
                    inked += u32::from(want != 0);
                }
            }
            assert_eq!(face.sample(g, g.w as u32, 0), 0, "a sample past a row reads its neighbour");
        }
        assert!(inked > 1000, "setup: only {inked} of {samples} samples had ink at {bpp} bpp");
        println!(
            "baked_face: {bpp} bpp: {} B of coverage against {} B at 8 bpp ({} B less), {samples} samples matching, {inked} with ink",
            baked.cov.len(),
            full.cov.len(),
            full.cov.len() - baked.cov.len()
        );
        assert!(baked.cov.len() * 8 < full.cov.len() * (bpp as usize + 2), "a {bpp}-bit blob of {} B is not near {bpp}/8 of {} B", baked.cov.len(), full.cov.len());
    }
}

/// Collects a shape's clusters.
struct Clusters(Vec<Cluster>);

impl GlyphSink for Clusters {
    fn cluster(&mut self, c: Cluster) {
        self.0.push(c);
    }
}

fn placed(face: &BakedFace, text: &str, px: f32, pitch: u8, max_w: f32) -> (Vec<Placement>, fulgurite::Size) {
    let mut out = Vec::new();
    let size = face.place(text, px, 400.0, pitch, fulgurite::style::TextAlign::Start, max_w, &mut |p: &Placement| out.push(*p));
    (out, size)
}

/// **A run is placed on the lines it was measured on** — M92/T92.42: the
/// placer breaks lines by calling the measurer's own `shape`, so each
/// glyph sits on the line, and at the pen, of the cluster it came from,
/// and the run's box is the measured one. Wrapped at several widths, with
/// a hard break, a word wider than the box, and at a size the face was
/// not baked at.
///
/// *Injection:* `Placer::cluster` places every glyph on line 0 (`c.line`
/// read as 0): "'s' of \"The quick…\" at 60 px wide is on line 1 by the
/// measurer and was placed at y 3".
#[test]
fn placing_breaks_lines_where_measuring_does() {
    let texts = ["The quick brown fox", "one\ntwo  three", "Incomprehensibilities", "a b c d e f g h i j k l m", ""];
    let (mut runs, mut wrapped, mut glyphs) = (0, 0, 0);
    for px in [PX, 18.0] {
        for max_w in [0.0f32, 200.0, 60.0, 25.0] {
            for text in texts {
                let mut face = FACE;
                let mut sink = Clusters(Vec::new());
                let measured = face.shape(text, px, 400.0, max_w, &mut sink);
                let (got, size) = placed(&FACE, text, px, 0, max_w);
                assert_eq!(size, measured, "the placed box of {text:?} at {px} px, {max_w} wide");
                assert_eq!(size, face.measure(text, px, max_w));
                let k = px / FACE.px;
                let lh = face.line_height(px);
                let mut it = got.iter();
                for c in &sink.0 {
                    let Some(ch) = text[c.byte as usize..].chars().next() else { continue };
                    let Some(g) = FACE.glyph(ch).filter(|g| g.w > 0 && g.h > 0) else { continue };
                    let p = it.next().unwrap_or_else(|| panic!("{ch:?} of {text:?} has ink and was not placed"));
                    let want_y = round_half_away(c.line as f32 * lh + (FACE.ascent - g.top as f32) * k);
                    assert_eq!(
                        (p.x, p.y),
                        (c.x + g.left as f32 * k, want_y),
                        "{ch:?} of {text:?} at {max_w} px wide is on line {} by the measurer and was placed at y {}",
                        c.line,
                        p.y
                    );
                    assert_eq!((p.w, p.h), FACE.drawn(g, px), "the drawn box of {ch:?} at {px} px");
                    assert_eq!(FACE.glyphs[p.key.index as usize].ch, ch, "the key names another glyph");
                    glyphs += 1;
                }
                assert!(it.next().is_none(), "{text:?}: a glyph was placed that no cluster reported");
                runs += 1;
                wrapped += u32::from(sink.0.last().is_some_and(|c| c.line > 0));
            }
        }
    }
    println!("baked_face: {runs} runs placed, {wrapped} of them on more than one line, {glyphs} glyphs each on its cluster's line");
    assert!(wrapped >= 20, "setup: only {wrapped} runs wrapped");
    // A pitch moves the lines and the box together.
    let (loose, size) = placed(&FACE, "one\ntwo", PX, 32, 0.0);
    let (tight, _) = placed(&FACE, "one\ntwo", PX, 0, 0.0);
    let nls = FACE.line_height;
    assert_eq!(size.h, 64.0, "two lines at a pitch of 2 x 16 px");
    assert_eq!(loose[0].y - tight[0].y, ((32.0 - nls) / 2.0f32).round(), "line 0 sits at half-leading inside its pitch");
    // The two o's: one glyph, one line apart.
    assert_eq!(loose[5].y - loose[0].y, 32.0, "line 1 is one pitch below line 0");
}

/// **At 18 px the title's ink is inside the box it was laid out in** —
/// M92/T92.42's gate for a size the face was not baked at. The fixture's
/// sheet makes `#title` 18 px and the face is 16: the measurer scales its
/// advances, so the painter scales the bitmap (to the nearest source
/// pixel, `BakedFace::sample_scaled`). Two readings, each beside a bound
/// of 0: how far any placed glyph's box reaches past the laid-out box,
/// and how many pixels the run inks outside it when it is drawn with
/// nothing to clip it.
///
/// **And at 12 px**, measured rather than laid out, because 18 alone
/// cannot fail that way: a painter that does not scale draws a 16 px
/// glyph, which is inside an 18 px box. Under a 12 px box it is not.
///
/// *Injection:* `BakedFace::drawn` answers the baked size whatever the
/// run's (the painter stops scaling while the measurer still does). At
/// 18 px: "the title was drawn at the baked size", 541 px inked where
/// there are 654. With that assertion taken out so the run reaches 12 px:
/// "a glyph's box reaches 1 px past the laid-out box at 12 px", and 25 px
/// inked outside it.
#[test]
fn a_title_at_18_px_is_drawn_inside_its_laid_out_box() {
    use embedded::{Device, DeviceUi, DEVICE_NODES, SHEET, SURFACE, VIEW};
    use fulgurite::display::{Color, Painter};
    use fulgurite::{pass, wid_index, LayoutCx, NodeState, Style};
    use fulgurite_device::{Band, Rgba8};

    let mut dev = Device::new();
    let mut st = [NodeState::default(); DEVICE_NODES];
    let mut sty = [Style::default(); DEVICE_NODES];
    pass::default_styles_into(&dev.ui, &mut sty);
    fulgurite::style::cascade_deep_with(&mut dev.ui, SHEET, &fulgurite::style::Palette::LIGHT, &fulgurite::style::Interaction::NONE, &mut sty);
    let mut face = FACE;
    let mut cx = LayoutCx::new(&mut face);
    pass::layout_with(&mut dev.ui, &mut cx, &sty, &mut st, VIEW);
    const TITLE: usize = wid_index!(DeviceUi, "title");
    let (pos, laid_out, px) = (st[TITLE].pos, st[TITLE].size, sty[TITLE].font_size);
    assert_eq!(px, 18.0, "setup: the sheet was to make the title 18 px");
    assert_ne!(px, FACE.px, "setup: the title was to be at a size the face was not baked at");

    let (at_16, _) = placed(&FACE, "embedded", FACE.px, 0, 0.0);
    let small = { let mut f = FACE; f.measure("embedded", 12.0, 0.0) };
    for (px, size) in [(px, laid_out), (12.0, small)] {
        // The placements, against the box.
        let (glyphs, placed_box) = placed(&FACE, "embedded", px, 0, size.w);
        assert_eq!(glyphs.len(), 8, "setup: eight glyphs of \"embedded\"");
        let mut over = 0.0f32;
        for p in &glyphs {
            let (x, y) = (pen_of(p.x, p).x, p.y);
            over = over.max(-x).max(-y).max(x + p.w as f32 - size.w).max(y + p.h as f32 - size.h);
        }
        // The pixels, drawn where the title is with nothing to clip them:
        // a run rect the size of the panel, wide enough that nothing wraps.
        let page = Rgba8([255, 255, 255, 255]);
        let mut frame = vec![page; (SURFACE.0 * SURFACE.1) as usize];
        let mut band = Band::baked(&mut frame, SURFACE.0, 0, FACE);
        band.text([pos.x, pos.y, SURFACE.0 as f32, SURFACE.1 as f32], "embedded", px, Color(0, 0, 0, 255));
        let (mut inside, mut outside) = (0u32, 0u32);
        for (i, p) in frame.iter().enumerate() {
            if p.0 != page.0 {
                let (x, y) = ((i as u32 % SURFACE.0) as f32, (i as u32 / SURFACE.0) as f32);
                let within = x >= pos.x && x < pos.x + size.w && y >= pos.y && y < pos.y + size.h;
                *(if within { &mut inside } else { &mut outside }) += 1;
            }
        }
        println!(
            "baked_face: the title at {px} px on a {} px face: its box is {} x {} (placed {} x {}), glyph boxes reach {over} px past it (bound 0), {inside} px inked inside, {outside} outside (bound 0)",
            FACE.px, size.w, size.h, placed_box.w, placed_box.h
        );
        assert!(inside > 150, "setup: only {inside} px of the title were inked at {px} px");
        assert_eq!((placed_box.w, placed_box.h), (size.w, size.h), "the placer's box is not the laid-out one");
        // It is text of this size, not of the baked one: the same word at
        // the baked size is larger or smaller on both sides.
        let grew = px > FACE.px;
        assert!(
            (glyphs[7].x > at_16[7].x) == grew && (glyphs[0].h > at_16[0].h) == grew && glyphs[0].h != at_16[0].h,
            "the title was drawn at the baked size"
        );
        assert_eq!(over, 0.0, "a glyph's box reaches {over} px past the laid-out box at {px} px");
        assert_eq!(outside, 0, "{outside} px of the title are inked outside its laid-out box at {px} px");
    }
}
