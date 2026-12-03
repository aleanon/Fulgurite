//! **The GPU image atlas under frames that change** — M84/T84.2
//! (`docs/plan-images-in-motion.md`, `docs/results-images.md`).
//!
//! Until T84.2 the atlas cached an image by its [`ImageId`] alone
//! (`image_slot`): the first draw uploaded it, and every later draw of
//! that id sampled the slot without asking the store again, so a store
//! answering new pixels kept drawing the old ones **even when the whole
//! surface was redrawn** (T84.0(b) pinned it: red on the second full
//! draw). The frame is in the command now, and the atlas keys an id's slot
//! on it: a new frame of the same size is written into the same slot in
//! place (`AtlasStats::image_uploads` counts each write), a size change
//! inserts again, and a second frame of one id in one draw takes a side
//! slot so both quads show their own frame.
//!
//! Every draw here is full damage, which isolates the atlas from
//! retention (the software half, `fulgurite-shell/tests/image_frame.rs`,
//! is the damage gate).
//!
//! Skips without an adapter under a plain `cargo test`; `just gpu` sets
//! FULGURITE_REQUIRE_GPU=1, under which a missing adapter fails.

use fulgurite::display::{Color, DisplayList, ImageId, ImageSource, Renderer, Scene};
use fulgurite_shell::software::Canvas;
use fulgurite_wgpu::Gpu;

const PAGE: Color = Color(250, 250, 250, 255);
const RED: [u8; 4] = [220, 30, 30, 255];
const BLUE: [u8; 4] = [30, 60, 220, 255];
const GREEN: [u8; 4] = [30, 160, 60, 255];
const AMBER: [u8; 4] = [230, 170, 20, 255];
const WHITE: Color = Color(255, 255, 255, 255);

fn gpu_required() -> bool {
    std::env::var("FULGURITE_REQUIRE_GPU").is_ok_and(|v| v == "1")
}

fn gpu(w: u32, h: u32) -> Option<Gpu> {
    match Gpu::headless(w, h) {
        Some(g) => {
            eprintln!("gpu: {}", g.adapter());
            Some(g)
        }
        None => {
            assert!(!gpu_required(), "FULGURITE_REQUIRE_GPU=1 but no adapter (FULGURITE_ALLOW_SKIP=1 on the recipe to skip)");
            eprintln!("gpu: no adapter — skipping (this is a supported configuration)");
            None
        }
    }
}

fn fill(side: u32, c: [u8; 4]) -> Vec<u8> {
    c.iter().copied().cycle().take((side * side * 4) as usize).collect()
}

/// One id whose frame `k` is a flat `side`-square of `colours[k % len]`.
struct Seq {
    side: u32,
    frames: Vec<Vec<u8>>,
}

impl Seq {
    fn new(side: u32, colours: &[[u8; 4]]) -> Self {
        Seq { side, frames: colours.iter().map(|&c| fill(side, c)).collect() }
    }
}

impl ImageSource for Seq {
    fn image(&self, id: ImageId, frame: u32) -> Option<(u32, u32, &[u8])> {
        (id == ImageId(7)).then(|| (self.side, self.side, &self.frames[frame as usize % self.frames.len()][..]))
    }
}

fn px(img: &[u8], w: u32, x: u32, y: u32) -> [u8; 4] {
    let i = ((y * w + x) * 4) as usize;
    img[i..i + 4].try_into().unwrap()
}

fn one(rect: [f32; 4], frame: u32) -> DisplayList {
    let mut l = DisplayList::new();
    l.image(rect, ImageId(7), WHITE, frame);
    l
}

/// **T84.0(b), flipped.** Frame 0 then frame 1 of one id, both full
/// damage: the second draw is blue, and the atlas uploaded twice.
#[test]
fn a_new_frame_of_one_id_reaches_the_gpu() {
    const W: u32 = 64;
    const H: u32 = 48;
    let Some(mut g) = gpu(W, H) else { return };
    g.set_images(Box::new(Seq::new(8, &[RED, BLUE])));
    let rect = [16.0, 8.0, 48.0, 40.0];
    let full = [0.0, 0.0, W as f32, H as f32];

    g.draw(&one(rect, 0), None, Some((PAGE, full)));
    let first = px(&g.read_rgba(), W, 32, 24);
    println!("draw 1 (frame 0, full damage): centre {first:?}, atlas {:?}", g.atlas_stats());
    assert_eq!(first, RED, "setup: the first draw does not show frame 0's red at the image's centre");

    g.draw(&one(rect, 1), None, Some((PAGE, full)));
    let second = px(&g.read_rgba(), W, 32, 24);
    let s = g.atlas_stats();
    println!(
        "draw 2 (frame 1, full damage): centre {second:?} (want {BLUE:?}); image_uploads {} (want 2), \
         image_upload_bytes {}, resets {}",
        s.image_uploads, s.image_upload_bytes, s.resets
    );
    assert_eq!(second, BLUE, "frame 1 did not reach the GPU: the atlas served the slot it holds for frame 0");
    assert_eq!(s.image_uploads, 2, "a first sight and one frame change are two uploads");
}

/// **One id at two frames in one list** (P1). Every `write_texture`
/// lands before the frame's one submit, so rewriting one slot in place
/// for the second command would leave both quads sampling it. The GPU
/// must agree with the software canvas, which resolves each command.
#[test]
fn one_id_at_two_frames_in_one_list_draws_both() {
    const W: u32 = 96;
    const H: u32 = 48;
    let Some(mut g) = gpu(W, H) else { return };
    let colours = [GREEN, RED, BLUE, AMBER];
    g.set_images(Box::new(Seq::new(8, &colours)));
    let mut c = Canvas::new(W, H);
    c.images = Some(Box::new(Seq::new(8, &colours)));

    let (a, b) = ([8.0, 8.0, 40.0, 40.0], [56.0, 8.0, 88.0, 40.0]);
    let mut l = DisplayList::new();
    l.image(a, ImageId(7), WHITE, 1);
    l.image(b, ImageId(7), WHITE, 2);
    let frames: Vec<(ImageId, u32)> = l
        .cmds
        .iter()
        .filter_map(|c| match c {
            fulgurite::Cmd::Image { id, frame, .. } => Some((*id, *frame)),
            _ => None,
        })
        .collect();
    assert_eq!(frames, [(ImageId(7), 1), (ImageId(7), 2)], "setup: the list must hold one id at frames 1 and 2");

    let full = [0.0, 0.0, W as f32, H as f32];
    g.draw(&l, None, Some((PAGE, full)));
    let gp = g.read_rgba();
    c.clear(PAGE);
    c.render_scene(Scene::whole(&l, W, H));
    let (ga, gb) = (px(&gp, W, 24, 24), px(&gp, W, 72, 24));
    let (sa, sb) = (px(&c.pixels, W, 24, 24), px(&c.pixels, W, 72, 24));
    let s = g.atlas_stats();
    println!(
        "frame 1 at A, frame 2 at B: gpu {ga:?} {gb:?}, software {sa:?} {sb:?} (want {RED:?} {BLUE:?}); \
         image_uploads {}",
        s.image_uploads
    );
    assert_eq!((sa, sb), (RED, BLUE), "setup: the software canvas did not draw frames 1 and 2");
    assert_eq!(ga, sa, "A (id 7, frame 1): the GPU differs from software -- the second command rewrote its slot");
    assert_eq!(gb, sb, "B (id 7, frame 2): the GPU differs from software");

    // And a second draw of the same list keeps both, with no new upload.
    g.draw(&l, None, Some((PAGE, full)));
    let gp = g.read_rgba();
    let again = g.atlas_stats().image_uploads;
    println!("redraw: gpu {:?} {:?}, image_uploads {again} (want {})", px(&gp, W, 24, 24), px(&gp, W, 72, 24), s.image_uploads);
    assert_eq!((px(&gp, W, 24, 24), px(&gp, W, 72, 24)), (RED, BLUE), "a redraw lost one of the two frames");
    assert_eq!(again, s.image_uploads, "an unchanged list uploaded again");
}

/// **No atlas churn** (K84d). A 300 × 300, four-frame loop over 100 frame
/// changes after a first draw: every change is written in place, so the
/// atlas never resets, each change is one upload of exactly one frame,
/// and the last draw shows the frame it asked for.
#[test]
fn an_animating_image_never_resets_the_atlas() {
    const S: u32 = 300;
    const W: u32 = 320;
    let Some(mut g) = gpu(W, W) else { return };
    let colours = [RED, BLUE, GREEN, AMBER];
    g.set_images(Box::new(Seq::new(S, &colours)));
    let rect = [10.0, 10.0, 310.0, 310.0];
    let full = [0.0, 0.0, W as f32, W as f32];

    g.draw(&one(rect, 0), None, Some((PAGE, full)));
    let first = px(&g.read_rgba(), W, 160, 160);
    let s0 = g.atlas_stats();
    assert_eq!(first, RED, "setup: the first draw does not show frame 0");
    assert_eq!(s0.image_uploads, 1, "setup: the first draw is one upload");

    // Accept direction: 100 draws at the unchanged frame upload nothing.
    for _ in 0..100 {
        g.draw(&one(rect, 0), None, Some((PAGE, full)));
    }
    let idle = g.atlas_stats();
    println!("unchanged frame, 100 draws: image_uploads {} (want 1), resets {}", idle.image_uploads, idle.resets);
    assert_eq!(idle.image_uploads, 1, "draws at an unchanged frame uploaded again");

    let changes = 100u32;
    let mut wrong = 0;
    for f in 1..=changes {
        g.draw(&one(rect, f), None, Some((PAGE, full)));
        if px(&g.read_rgba(), W, 160, 160) != colours[f as usize % colours.len()] {
            wrong += 1;
        }
    }
    let s = g.atlas_stats();
    let per = s.image_upload_bytes / s.image_uploads.max(1);
    println!(
        "{changes} frame changes: resets {} (bound 0), image_uploads {} (bound 1 + changes = {}), \
         image_upload_bytes / image_uploads {per} (bound {}), draws not showing their frame {wrong} (bound 0)",
        s.resets,
        s.image_uploads,
        1 + changes,
        S * S * 4
    );
    assert_eq!(wrong, 0, "{wrong} of {changes} draws did not show the frame they asked for");
    assert_eq!(s.resets, 0, "the atlas reset {} times under animation: frames are not written in place", s.resets);
    assert_eq!(s.image_uploads, 1 + changes as u64, "uploads are not one per frame change");
    assert_eq!(per, (S * S * 4) as u64, "an upload carried other than one frame");
}

/// **A size change inserts again.** A 300 × 300 frame, then a 200 × 200
/// one, then 300 × 300 again: each draws whole at its own size, and the
/// orphaned space costs at most one reset.
#[test]
fn a_frame_of_another_size_draws_at_its_size() {
    const W: u32 = 320;
    /// Frame `k` is `sides[k]` square, its quadrants TL, TR, BL, BR in
    /// four colours, rotated by `k` so each frame differs everywhere.
    struct Sized {
        frames: Vec<(u32, Vec<u8>)>,
    }
    let quad = [RED, BLUE, GREEN, AMBER];
    let sides = [300u32, 200, 300];
    let frames = sides
        .iter()
        .enumerate()
        .map(|(k, &s)| {
            let mut v = Vec::with_capacity((s * s * 4) as usize);
            for y in 0..s {
                for x in 0..s {
                    let q = (y >= s / 2) as usize * 2 + (x >= s / 2) as usize;
                    v.extend_from_slice(&quad[(q + k) % 4]);
                }
            }
            (s, v)
        })
        .collect();
    impl ImageSource for Sized {
        fn image(&self, id: ImageId, frame: u32) -> Option<(u32, u32, &[u8])> {
            let (s, v) = self.frames.get(frame as usize)?;
            (id == ImageId(7)).then_some((*s, *s, &v[..]))
        }
    }
    let Some(mut g) = gpu(W, W) else { return };
    g.set_images(Box::new(Sized { frames }));
    let rect = [10.0, 10.0, 310.0, 310.0];
    let full = [0.0, 0.0, W as f32, W as f32];
    // Quadrant centres of the drawn rect.
    let at = [(85, 85), (235, 85), (85, 235), (235, 235)];
    for (k, side) in sides.iter().enumerate() {
        g.draw(&one(rect, k as u32), None, Some((PAGE, full)));
        let img = g.read_rgba();
        let got: Vec<[u8; 4]> = at.iter().map(|&(x, y)| px(&img, W, x, y)).collect();
        let want: Vec<[u8; 4]> = (0..4).map(|q| quad[(q + k) % 4]).collect();
        let s = g.atlas_stats();
        println!(
            "frame {k} ({side}x{side}): quadrants {got:?} (want {want:?}); resets {} (bound <= 1), image_uploads {}",
            s.resets, s.image_uploads
        );
        assert_eq!(got, want, "frame {k} ({side}x{side}) did not draw whole at its own size");
        assert!(s.resets <= 1, "a size change reset the atlas {} times", s.resets);
    }
}

/// Two 600 × 600 images: the first fits the 1024² image atlas (which grows
/// only for one image larger than it, M91/T91.66) and the
/// second cannot fit beside or below it, so any frame drawing both gives
/// up on the image atlas (M91/T91.61, R-wgpu-2 and R-wgpu-9).
struct TwoLarge {
    a: Vec<u8>,
    b: Vec<u8>,
}

impl TwoLarge {
    fn new() -> Self {
        TwoLarge { a: fill(600, GREEN), b: fill(600, AMBER) }
    }
}

impl ImageSource for TwoLarge {
    fn image(&self, id: ImageId, _frame: u32) -> Option<(u32, u32, &[u8])> {
        match id.0 {
            1 => Some((600, 600, &self.a[..])),
            2 => Some((600, 600, &self.b[..])),
            _ => None,
        }
    }
}

/// Both images in the first region, and a rect in the second.
fn two_large(rect: Color) -> DisplayList {
    let mut l = DisplayList::new();
    l.image([0.0, 0.0, 25.0, 50.0], ImageId(1), WHITE, 0);
    l.image([25.0, 0.0, 50.0, 50.0], ImageId(2), WHITE, 0);
    l.rect([90.0, 90.0, 160.0, 160.0], rect);
    l
}

/// **A give-up draws every region, not only those before the overflow**
/// (M91/T91.61, R-wgpu-2). The frame is built once per damage region;
/// until T91.61 the build stopped at the first region that overflowed an
/// atlas, and the give-up submitted what had been built, so a later
/// region was neither cleared nor drawn while its damage was consumed.
/// No test had drawn a frame that gives up across more than one region:
/// the glyph give-up gates in `parity.rs` all draw full damage.
#[test]
fn a_frame_that_gives_up_still_draws_its_later_regions() {
    const W: u32 = 200;
    let Some(mut g) = gpu(W, W) else { return };
    g.set_images(Box::new(TwoLarge::new()));
    let full = [0.0, 0.0, W as f32, W as f32];
    let blue = Color(BLUE[0], BLUE[1], BLUE[2], 255);
    let red = Color(RED[0], RED[1], RED[2], 255);
    g.draw(&two_large(blue), None, Some((PAGE, full)));
    let before = px(&g.read_rgba(), W, 120, 120);
    assert_eq!(before, BLUE, "setup: the first frame does not show the blue rect");
    let s0 = g.atlas_stats();
    assert!(s0.give_ups >= 1, "setup: the two images fit, so nothing gives up: {s0:?}");

    // The rect turns red; the images' region comes first.
    g.draw_regions(&two_large(red), &[[0.0, 0.0, 50.0, 50.0], [90.0, 90.0, 160.0, 160.0]], Some(PAGE));
    let after = px(&g.read_rgba(), W, 120, 120);
    let s1 = g.atlas_stats();
    println!(
        "give-up frame, regions [images, rect]: rect centre {after:?} (want {RED:?}); give_ups {} -> {}",
        s0.give_ups, s1.give_ups
    );
    assert!(s1.give_ups > s0.give_ups, "setup: the regions frame did not give up: {s1:?}");
    assert_eq!(after, RED, "the region after the one that overflowed was neither cleared nor drawn");
}

/// **An image set that cannot fit gives up without resetting every
/// frame** (M91/T91.61, R-wgpu-9). `AtlasStats` says an idle frame adds no
/// uploads. Until T91.61 a set that never fits reset the image atlas and
/// re-uploaded every image on every frame, only to overflow again: the
/// same frame drawn twice added a reset and two uploads (2.88 MB) the
/// second time. No test drew a give-up frame twice.
#[test]
fn an_image_set_that_cannot_fit_is_steady_over_a_second_frame() {
    const W: u32 = 200;
    let Some(mut g) = gpu(W, W) else { return };
    g.set_images(Box::new(TwoLarge::new()));
    let full = [0.0, 0.0, W as f32, W as f32];
    let red = Color(RED[0], RED[1], RED[2], 255);
    let l = two_large(red);
    g.draw(&l, None, Some((PAGE, full)));
    let s1 = g.atlas_stats();
    let first = g.read_rgba();
    assert!(s1.give_ups >= 1, "setup: the two images fit, so nothing gives up: {s1:?}");
    assert_eq!(px(&first, W, 12, 25), GREEN, "setup: the first image, which fits, is not drawn");
    g.draw(&l, None, Some((PAGE, full)));
    let s2 = g.atlas_stats();
    let second = g.read_rgba();
    let (resets, uploads, bytes) =
        (s2.resets - s1.resets, s2.image_uploads - s1.image_uploads, s2.image_upload_bytes - s1.image_upload_bytes);
    println!(
        "the same give-up frame again: resets +{resets} (bound 0), image_uploads +{uploads} (bound 0), \
         {bytes} B uploaded, give_ups {} -> {}",
        s1.give_ups, s2.give_ups
    );
    assert!(s2.give_ups > s1.give_ups, "setup: the second frame did not give up: {s2:?}");
    assert_eq!(second, first, "the second frame drew something other than the first");
    assert_eq!(resets, 0, "a set that cannot fit reset the image atlas again on an unchanged frame");
    assert_eq!(uploads, 0, "a set that cannot fit re-uploaded {uploads} images ({bytes} B) on an unchanged frame");

    // The other direction: a *changed* set that a reset would fit still
    // gets its reset. The second image alone fits an empty atlas, and not
    // beside the first, which the atlas holds and this frame does not use.
    let mut only = DisplayList::new();
    only.image([25.0, 0.0, 50.0, 50.0], ImageId(2), WHITE, 0);
    g.draw(&only, None, Some((PAGE, full)));
    let s3 = g.atlas_stats();
    let third = px(&g.read_rgba(), W, 37, 25);
    println!(
        "a changed set that fits after a reset: image 2 at {third:?} (want {AMBER:?}); resets +{}, give_ups +{}",
        s3.resets - s2.resets,
        s3.give_ups - s2.give_ups
    );
    assert_eq!(third, AMBER, "a changed set that fits an empty atlas was not drawn: the give-up skipped a reset that helps");
    assert_eq!((s3.resets - s2.resets, s3.give_ups - s2.give_ups), (1, 0), "a changed set should reset once and not give up");
}

/// One flat image per id, of the given size and colour.
struct Flat(Vec<(u32, u32, u32, Vec<u8>)>);

impl Flat {
    fn new(images: &[(u32, u32, u32, [u8; 4])]) -> Self {
        Flat(images.iter().map(|&(id, w, h, c)| (id, w, h, c.iter().copied().cycle().take((w * h * 4) as usize).collect())).collect())
    }
}

impl ImageSource for Flat {
    fn image(&self, id: ImageId, _frame: u32) -> Option<(u32, u32, &[u8])> {
        self.0.iter().find(|e| e.0 == id.0).map(|e| (e.1, e.2, &e.3[..]))
    }
}

/// **An image larger than the image atlas is drawn on both backends**
/// (M91/T91.66, R-wgpu-7). The image atlas starts at 1024² and, until
/// T91.66, never grew, so `image_slot` refused any image with a side over
/// 1,024 px: the GPU drew the page where the software canvas drew the
/// photo. No test held an image larger than 600 px. Here a 1100 × 60
/// strip, then a 300 × 2100 one beside a small image the atlas already
/// holds, each drawn 1:1 and compared with the canvas, with the atlas's
/// edge printed.
#[test]
fn an_image_larger_than_the_atlas_is_drawn_on_both_backends() {
    const W: u32 = 1200;
    const H: u32 = 400;
    let Some(mut g) = gpu(W, H) else { return };
    let navy = [0, 0, 200, 255];
    let src = || Flat::new(&[(1, 1100, 60, navy), (2, 300, 2100, GREEN), (3, 40, 40, RED)]);
    g.set_images(Box::new(src()));
    let full = [0.0, 0.0, W as f32, H as f32];
    let mut bad = Vec::new();
    for (name, list, probes) in [
        ("1100 x 60", vec![(1u32, [10.0, 10.0, 1110.0, 70.0])], vec![(500u32, 40u32), (1100, 40)]),
        (
            "300 x 2100 beside a 40 x 40",
            vec![(3, [10.0, 100.0, 50.0, 140.0]), (2, [100.0, 100.0, 400.0, 2200.0])],
            vec![(30, 120), (250, 300), (399, 399)],
        ),
    ] {
        let mut l = DisplayList::new();
        for (id, r) in &list {
            l.image(*r, ImageId(*id), WHITE, 0);
        }
        let mut c = Canvas::new(W, H);
        c.images = Some(Box::new(src()));
        c.clear(PAGE);
        Renderer::render_scene(&mut c, Scene::whole(&l, W, H));
        g.draw(&l, None, Some((PAGE, full)));
        let img = g.read_rgba();
        let s = g.atlas_stats();
        for &(x, y) in &probes {
            let (sw, gp) = (px(&c.pixels, W, x, y), px(&img, W, x, y));
            println!("{name}: ({x}, {y}) canvas {sw:?}, gpu {gp:?}; image atlas {}², give_ups {}", s.image_size, s.give_ups);
            assert_ne!(sw[..3], [PAGE.0, PAGE.1, PAGE.2], "setup: the canvas did not draw {name} at ({x}, {y})");
            if sw != gp {
                bad.push((name, x, y, sw, gp));
            }
        }
    }
    assert!(bad.is_empty(), "an image larger than the image atlas is not drawn on the GPU: {bad:?}");
    let s = g.atlas_stats();
    // The first image sizes the atlas when it is made (2048², no growth);
    // the 2100 px one grows it once.
    println!("growths {} (want 1: 2048 -> 4096), image atlas {}² (want 4096²)", s.growths, s.image_size);
    assert_eq!((s.growths, s.image_size), (1, 4096), "the image atlas did not grow as drawn: {s:?}");

    // **Past the device's limit the GPU refuses, and says nothing worse**:
    // a strip one texel longer than the largest texture this device makes
    // is drawn by the canvas (asserted) and is the page on the GPU, with
    // no panic, no growth and no give-up.
    let side = g.max_texture_side() + 1;
    g.set_images(Box::new(Flat::new(&[(4, side, 1, navy)])));
    let mut l = DisplayList::new();
    l.image([10.0, 200.0, 1110.0, 201.0], ImageId(4), WHITE, 0);
    let mut c = Canvas::new(W, H);
    c.images = Some(Box::new(Flat::new(&[(4, side, 1, navy)])));
    c.clear(PAGE);
    Renderer::render_scene(&mut c, Scene::whole(&l, W, H));
    assert_eq!(px(&c.pixels, W, 500, 200), navy, "setup: the canvas did not draw the long strip");
    g.draw(&l, None, Some((PAGE, full)));
    let after = g.atlas_stats();
    let gp = px(&g.read_rgba(), W, 500, 200);
    println!(
        "a {side} x 1 image (device limit {}): gpu {gp:?} (the page); growths {} -> {}, give_ups {} -> {}",
        side - 1,
        s.growths,
        after.growths,
        s.give_ups,
        after.give_ups
    );
    assert_eq!(gp[..3], [PAGE.0, PAGE.1, PAGE.2], "an image past the device's limit was drawn on the GPU");
    assert_eq!((after.growths, after.give_ups), (s.growths, s.give_ups), "an image past the device's limit grew or gave up");
}

/// The review's three images: a 1000² red, a 1500 × 10 blue strip wider
/// than the 1024² image atlas, and a 1000² green that fits an atlas only
/// once it has grown.
fn wide_strip() -> Flat {
    Flat::new(&[(1, 1000, 1000, RED), (2, 1500, 10, BLUE), (3, 1000, 1000, GREEN)])
}

/// **The image atlas grows for an image wider than it, whatever the
/// paint order** — M94/T94.10 (R-h-gpu-1, `docs/results-review-282f4ac4.md`;
/// ported from `target/review-probes/gpu/probe`). Inside `collect` a later
/// image overflow replaced an earlier one unless the earlier was a glyph
/// overflow, so an `Image` overflow (a set that does not fit) erased an
/// earlier `ImageSide` (one image wider than the atlas, which growing
/// answers): the atlas was reset at its old edge, the set overflowed
/// again, and the frame gave up — and every frame after it, through the
/// `futile` branch. Order [2, 1, 3] grew and drew all three. Three frames
/// each, at full damage; both orders must draw every image and give up
/// none.
#[test]
fn an_image_wider_than_the_atlas_grows_it_in_any_paint_order() {
    const W: u32 = 400;
    const H: u32 = 300;
    let full = [0.0, 0.0, W as f32, H as f32];
    let mut wrong = Vec::new();
    for order in [[1u32, 2, 3], [2, 1, 3]] {
        let Some(mut g) = gpu(W, H) else { return };
        g.set_images(Box::new(wide_strip()));
        let mut l = DisplayList::new();
        for id in order {
            let rect = match id {
                1 => [0.0, 0.0, 100.0, 100.0],
                2 => [0.0, 150.0, 300.0, 160.0],
                _ => [200.0, 0.0, 300.0, 100.0],
            };
            l.image(rect, ImageId(id), WHITE, 0);
        }
        for frame in 0..3 {
            g.draw(&l, None, Some((PAGE, full)));
            let img = g.read_rgba();
            let s = g.atlas_stats();
            let got = [px(&img, W, 50, 50), px(&img, W, 150, 155), px(&img, W, 250, 50)];
            println!(
                "order {order:?} frame {frame}: id1 {:?} id2 {:?} id3 {:?} (want {RED:?} {BLUE:?} {GREEN:?}); \
                 image atlas {}² (want 2048²), growths {}, give_ups {} (want 0)",
                got[0], got[1], got[2], s.image_size, s.growths, s.give_ups
            );
            if got != [RED, BLUE, GREEN] || s.give_ups != 0 || s.image_size != 2048 {
                wrong.push((order, frame, got, s.give_ups, s.image_size));
            }
        }
    }
    println!("wrong frames {} / 6 (bound 0)", wrong.len());
    assert!(wrong.is_empty(), "an image wider than the atlas was not grown for in every order: {wrong:?}");
}

/// **A path-atlas overflow is not erased by a later image overflow** —
/// M94/T94.10, R-h-gpu-1's path variant. A filled path over 25 path tiles
/// overflows an empty 1024² path atlas (16 tiles), which growing answers;
/// two 600² images after it in paint order overflow the image atlas
/// together, which nothing answers. Until T94.10 the image overflow
/// replaced the path one inside `collect`, so the path atlas was neither
/// reset nor grown and the path's last tiles were never drawn, on every
/// frame. The images still give up (that set cannot fit), and the path
/// must be whole.
#[test]
fn a_path_overflow_followed_by_an_image_one_still_grows_the_path_atlas() {
    use fulgurite::display::{PathEl, PathPaint, AFFINE_IDENTITY};
    use fulgurite::Point;
    const W: u32 = 1200;
    let Some(mut g) = gpu(W, W) else { return };
    g.set_images(Box::new(TwoLarge::new()));
    let p = |x: f32, y: f32| Point { x, y };
    let navy = Color(0, 0, 200, 255);
    let mut l = DisplayList::new();
    let els = [PathEl::Move(p(0.0, 0.0)), PathEl::Line(p(1200.0, 0.0)), PathEl::Line(p(1200.0, 1200.0)), PathEl::Line(p(0.0, 1200.0)), PathEl::Close];
    l.path(&els, AFFINE_IDENTITY, PathPaint { fill: navy, stroke: Color(0, 0, 0, 0), width: 0.0 });
    l.image([0.0, 0.0, 25.0, 50.0], ImageId(1), WHITE, 0);
    l.image([25.0, 0.0, 50.0, 50.0], ImageId(2), WHITE, 0);
    let full = [0.0, 0.0, W as f32, W as f32];
    let mut missing = 0;
    for frame in 0..2 {
        g.draw(&l, None, Some((PAGE, full)));
        let img = g.read_rgba();
        let s = g.atlas_stats();
        // One probe at the centre of every 256-px tile past the images.
        let mut page = 0;
        for ty in 0..5u32 {
            for tx in 0..5u32 {
                let (x, y) = ((tx * 256 + 128).min(W - 1), (ty * 256 + 128).min(W - 1));
                page += (px(&img, W, x, y) != [0, 0, 200, 255]) as usize;
            }
        }
        println!(
            "frame {frame}: path tiles not drawn {page} / 25 (want 0); path atlas {}² (want 2048²), \
             path_resets {}, growths {}, give_ups {} (want >= 1: the images cannot fit)",
            s.path_size, s.path_resets, s.growths, s.give_ups
        );
        assert!(s.give_ups >= 1, "setup: the two images fit, so the frame did not overflow the image atlas: {s:?}");
        missing += page;
    }
    assert_eq!(missing, 0, "a path atlas overflow erased by a later image overflow left {missing} tile probes undrawn");
}

/// **A transient large image does not keep the image atlas at its peak**
/// — M95/T95.27 (`docs/results-costs-m95d.md`). The atlas grows to hold
/// one image (M91/T91.66) and, until T95.27, never shrank within a
/// renderer's life: one 300 × 2100 image drawn once left a 4096² RGBA
/// texture, 64 MiB, behind every frame after it. Here it is drawn once at
/// full damage, then 200 frames draw only a 40 × 40 image; the atlas's
/// edge is read after them.
#[test]
fn a_transient_large_image_does_not_keep_the_atlas_at_its_peak() {
    const W: u32 = 400;
    const H: u32 = 300;
    let Some(mut g) = gpu(W, H) else { return };
    g.set_images(Box::new(Flat::new(&[(2, 300, 2100, GREEN), (3, 40, 40, RED)])));
    let full = [0.0, 0.0, W as f32, H as f32];
    let mut big = DisplayList::new();
    big.image([0.0, 0.0, 300.0, 2100.0], ImageId(2), WHITE, 0);
    g.draw(&big, None, Some((PAGE, full)));
    let peak = g.atlas_stats().image_size;
    assert_eq!(peak, 4096, "setup: the 2100 px image did not grow the atlas to 4096² ({:?})", g.atlas_stats());
    let mut small = DisplayList::new();
    small.image([10.0, 10.0, 50.0, 50.0], ImageId(3), WHITE, 0);
    for _ in 0..200 {
        g.draw(&small, None, Some((PAGE, full)));
    }
    let shown = px(&g.read_rgba(), W, 30, 30);
    let s = g.atlas_stats();
    let mib = |edge: u32| edge as f64 * edge as f64 * 4.0 / (1 << 20) as f64;
    println!(
        "image atlas {peak}² ({:.0} MiB) after the large image; {}² ({:.0} MiB) after 200 frames of a 40 px one \
         (bound 1024², {:.0} MiB); the small image drawn {shown:?} (want {RED:?}); {s:?}",
        mib(peak),
        s.image_size,
        mib(s.image_size),
        mib(1024)
    );
    assert_eq!(shown, RED, "setup: the small image was not drawn");
    assert!(s.image_size <= 1024, "the image atlas kept its peak: {}² after 200 frames that need 1024²", s.image_size);
}

/// **K95.27a: no churn while the large image stays** (M95/T95.27,
/// `docs/results-costs-m95d.md`). The atlas gives back its edge only after
/// draws that do not need it; a large image drawn on every frame needs it
/// every time, so 300 frames upload it once and never shrink the atlas.
#[test]
fn a_large_image_drawn_every_frame_keeps_its_atlas() {
    const W: u32 = 400;
    const H: u32 = 300;
    let Some(mut g) = gpu(W, H) else { return };
    g.set_images(Box::new(Flat::new(&[(2, 300, 2100, GREEN)])));
    let full = [0.0, 0.0, W as f32, H as f32];
    let mut big = DisplayList::new();
    big.image([0.0, 0.0, 300.0, 2100.0], ImageId(2), WHITE, 0);
    for _ in 0..300 {
        g.draw(&big, None, Some((PAGE, full)));
    }
    let s = g.atlas_stats();
    println!(
        "300 frames of a 2100 px image: image atlas {}² (want 4096²), image_uploads {} (want 1), image_shrinks {} (want 0)",
        s.image_size, s.image_uploads, s.image_shrinks
    );
    assert_eq!(px(&g.read_rgba(), W, 150, 150), GREEN, "setup: the large image was not drawn");
    assert_eq!((s.image_size, s.image_uploads, s.image_shrinks), (4096, 1, 0), "the atlas churned under an image it needs: {s:?}");
}

/// **K95.27b: a shrunk atlas grows again and draws right** (M95/T95.27).
/// The large image, the quiet draws that shrink the atlas, then the large
/// image again: drawn as the software canvas draws it, with one more
/// growth.
#[test]
fn a_shrunk_image_atlas_grows_again_and_draws_right() {
    const W: u32 = 400;
    const H: u32 = 300;
    let Some(mut g) = gpu(W, H) else { return };
    let src = || Flat::new(&[(2, 300, 2100, GREEN), (3, 40, 40, RED)]);
    g.set_images(Box::new(src()));
    let full = [0.0, 0.0, W as f32, H as f32];
    let mut big = DisplayList::new();
    big.image([0.0, 0.0, 300.0, 2100.0], ImageId(2), WHITE, 0);
    big.image([320.0, 10.0, 360.0, 50.0], ImageId(3), WHITE, 0);
    let mut small = DisplayList::new();
    small.image([320.0, 10.0, 360.0, 50.0], ImageId(3), WHITE, 0);
    g.draw(&big, None, Some((PAGE, full)));
    for _ in 0..200 {
        g.draw(&small, None, Some((PAGE, full)));
    }
    let shrunk = g.atlas_stats();
    assert_eq!((shrunk.image_size, shrunk.image_shrinks), (1024, 1), "setup: the atlas did not shrink: {shrunk:?}");
    g.draw(&big, None, Some((PAGE, full)));
    let img = g.read_rgba();
    let s = g.atlas_stats();
    let mut c = Canvas::new(W, H);
    c.images = Some(Box::new(src()));
    c.clear(PAGE);
    Renderer::render_scene(&mut c, Scene::whole(&big, W, H));
    let probes = [(150u32, 150u32), (5, 295), (295, 5), (340, 30)];
    let bad: Vec<_> = probes
        .iter()
        .map(|&(x, y)| (x, y, px(&c.pixels, W, x, y), px(&img, W, x, y)))
        .filter(|(_, _, a, b)| a != b)
        .collect();
    println!(
        "after the shrink, the large image again: image atlas {}² (want 4096²), growths {} -> {} (want +1), \
         give_ups {}; probes differing from the canvas {bad:?}",
        s.image_size, shrunk.growths, s.growths, s.give_ups
    );
    assert!(bad.is_empty(), "the re-grown atlas drew otherwise than the canvas: {bad:?}");
    assert_eq!((s.image_size, s.growths - shrunk.growths, s.give_ups), (4096, 1, 0), "{s:?}");
}
