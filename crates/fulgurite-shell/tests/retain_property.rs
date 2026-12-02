//! **Retention's damage against a full repaint, on the real canvas** --
//! M94d's review round (R-h-close-35, R-h-close-36), its probe ported.
//! R-h-close-35's fix shipped in M95/T95.28, on the owner's word over its
//! kill rule.
//!
//! Each session draws a random scene through `Recording` into a display
//! list, mutates it for twelve frames, and presents each frame onto one
//! of 1 to 4 buffers (round-robin, sometimes another), partially, from
//! `take_damage_for_age` at that buffer's age. Every presented buffer is
//! compared with a full render of its frame; a session differs if any
//! frame does. Fractional coordinates at four quanta. Both strategies,
//! `Incremental` and `Streaming<64>`, see the same sessions.
//!
//! **Deterministic**: a fixed xorshift seed per session and a bounded
//! count, so a red run names the session that went red and reruns it. No
//! clock is read.

use fulgurite::display::{Color, DisplayList, Material, Painter, Rect, Renderer, Scene};
use fulgurite::retain::{Damage, Incremental, Recording, Retention, Streaming};
use fulgurite_shell::software::Canvas;

const W: u32 = 96;
const H: u32 = 64;
const BG: Color = Color(18, 22, 32, 255);

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    fn below(&mut self, n: u64) -> u64 {
        self.next() % n
    }
    fn f(&mut self, lo: f32, hi: f32, q: f32) -> f32 {
        let v = lo + (self.below(10_000) as f32 / 10_000.0) * (hi - lo);
        if q > 0.0 {
            (v / q).round() * q
        } else {
            v
        }
    }
}

#[derive(Clone, Copy, Debug)]
enum Item {
    Rect(Rect, Color),
    Round(Rect, Color, f32),
    Shadow(Rect, f32, f32, Color),
    Glass(Rect, f32, Material),
    Clip(Rect),
    Pop,
}

/// What a session may draw and do.
#[derive(Clone, Copy)]
struct Mix {
    /// Glass panels among the items, a third of them blur-0,
    /// refraction-0 and adaptive (R-h-close-36's material).
    glass: bool,
    /// Wrap a range in a clip, and move a clip (R-h-close-35).
    clips: bool,
}

fn rand_rect(r: &mut Rng, q: f32) -> Rect {
    let x = r.f(-8.0, W as f32, q);
    let y = r.f(-8.0, H as f32, q);
    let w = r.f(1.0, 40.0, q).max(q.max(0.3));
    let h = r.f(1.0, 30.0, q).max(q.max(0.3));
    [x, y, x + w, y + h]
}

fn rand_color(r: &mut Rng) -> Color {
    let a = if r.below(3) == 0 { 255 } else { 60 + r.below(190) as u8 };
    Color(r.below(256) as u8, r.below(256) as u8, r.below(256) as u8, a)
}

fn rand_item(r: &mut Rng, q: f32, mix: Mix) -> Item {
    match r.below(if mix.glass { 5 } else { 4 }) {
        0 | 1 => Item::Rect(rand_rect(r, q), rand_color(r)),
        2 => Item::Round(rand_rect(r, q), rand_color(r), r.f(0.0, 8.0, 0.0)),
        3 => Item::Shadow(rand_rect(r, q), r.f(0.0, 6.0, 0.0), r.f(0.0, 8.0, 0.0), rand_color(r)),
        _ => {
            let mut m = if r.below(2) == 0 { Material::FROSTED } else { Material::LIQUID };
            if r.below(3) == 0 {
                m.blur = 0.0;
                m.refraction = 0.0;
                m.adapt = 200;
            }
            Item::Glass(rand_rect(r, q), r.f(0.0, 6.0, 0.0), m)
        }
    }
}

fn paint(items: &[Item], p: &mut dyn Painter) {
    for it in items {
        match *it {
            Item::Rect(rc, c) => p.rect(rc, c),
            Item::Round(rc, c, rad) => p.rounded_rect(rc, c, rad),
            Item::Shadow(rc, rad, sp, c) => p.shadow(rc, rad, sp, None, c),
            Item::Glass(rc, rad, m) => p.glass(rc, rad, m),
            Item::Clip(rc) => p.push_clip(rc),
            Item::Pop => p.pop_clip(),
        }
    }
}

fn mutate(r: &mut Rng, items: &mut Vec<Item>, q: f32, mix: Mix) {
    for _ in 0..1 + r.below(3) {
        match r.below(6) {
            0 if !items.is_empty() => {
                let k = r.below(items.len() as u64) as usize;
                if !matches!(items[k], Item::Clip(_) | Item::Pop) {
                    items[k] = rand_item(r, q, mix);
                }
            }
            1 => {
                let k = r.below(items.len() as u64 + 1) as usize;
                items.insert(k, rand_item(r, q, mix));
            }
            2 if !items.is_empty() => {
                let k = r.below(items.len() as u64) as usize;
                if !matches!(items[k], Item::Clip(_) | Item::Pop) {
                    items.remove(k);
                }
            }
            3 if mix.clips && items.len() >= 2 => {
                // Wrap a balanced range in a clip.
                let a = r.below(items.len() as u64) as usize;
                let b = a + r.below((items.len() - a) as u64) as usize + 1;
                let mut depth = 0i32;
                let mut ok = true;
                for it in &items[a..b] {
                    match it {
                        Item::Clip(_) => depth += 1,
                        Item::Pop => {
                            depth -= 1;
                            ok &= depth >= 0;
                        }
                        _ => {}
                    }
                }
                if ok && depth == 0 {
                    items.insert(b, Item::Pop);
                    items.insert(a, Item::Clip(rand_rect(r, q)));
                }
            }
            4 if mix.clips => {
                let ks: Vec<usize> = items.iter().enumerate().filter(|(_, i)| matches!(i, Item::Clip(_))).map(|(k, _)| k).collect();
                if !ks.is_empty() {
                    let k = ks[r.below(ks.len() as u64) as usize];
                    items[k] = Item::Clip(rand_rect(r, q));
                }
            }
            _ => {}
        }
    }
}

fn differing(a: &Canvas, b: &Canvas) -> usize {
    a.pixels.chunks_exact(4).zip(b.pixels.chunks_exact(4)).filter(|(x, y)| x != y).count()
}

/// One session; `Some` names the first frame whose partial render
/// differs from a full one.
fn session<R: Retention>(seed: u64, nbuf: usize, q: f32, mix: Mix) -> Option<String> {
    let mut r = Rng(seed | 1);
    let mut ret = R::default();
    let mut items: Vec<Item> = (0..(3 + r.below(8))).map(|_| rand_item(&mut r, q, mix)).collect();
    let mut bufs: Vec<(Canvas, Option<usize>)> = (0..nbuf).map(|_| (Canvas::new(W, H), None)).collect();
    for frame in 0..12usize {
        if frame > 0 {
            mutate(&mut r, &mut items, q, mix);
        }
        let mut l = DisplayList::new();
        {
            let mut p = Recording::new(&mut l, &mut ret);
            paint(&items, &mut p);
        }
        let _ = ret.finish();
        let bi = if r.below(4) == 0 { r.below(nbuf as u64) as usize } else { frame % nbuf };
        let age = match bufs[bi].1 {
            None => 0,
            Some(at) => (frame - at).min(255) as u8,
        };
        let d = ret.take_damage_for_age(age);
        let (canvas, last) = &mut bufs[bi];
        canvas.render_scene(Scene { damage: d, page: Some(BG), ..Scene::whole(&l, W, H) });
        *last = Some(frame);
        let mut full = Canvas::new(W, H);
        full.clear(BG);
        full.render_scene(Scene::whole(&l, W, H));
        let n = differing(&full, canvas);
        if n > 0 {
            return Some(format!("seed {seed:#x}, {nbuf} buffer(s), quantum {q}, frame {frame} at age {age}: {n} px; damage {d:?}"));
        }
    }
    None
}

/// `SESSIONS` sessions of `mix` under both strategies: the count of
/// sessions that differ, and the first of each.
fn sweep(mix: Mix, sessions: u64) -> [(usize, Option<String>); 2] {
    let mut out = [(0, None), (0, None)];
    for s in 1..=sessions {
        let seed = s.wrapping_mul(0x9E37_79B9_7F4A_7C15);
        let nbuf = 1 + (s % 4) as usize;
        let q = [1.0, 0.5, 0.25, 0.0][(s / 4 % 4) as usize];
        if let Some(m) = session::<Incremental>(seed, nbuf, q, mix) {
            out[0].0 += 1;
            out[0].1.get_or_insert(m);
        }
        if let Some(m) = session::<Streaming<64>>(seed, nbuf, q, mix) {
            out[1].0 += 1;
            out[1].1.get_or_insert(m);
        }
    }
    out
}

/// Two frames through `R` onto one canvas, the second partial at age 1:
/// the pixels that differ from a full render of the second.
fn two_frames<R: Retention>(f0: &dyn Fn(&mut dyn Painter), f1: &dyn Fn(&mut dyn Painter)) -> (usize, Vec<Rect>) {
    let mut ret = R::default();
    let mut c = Canvas::new(W, H);
    let mut last = DisplayList::new();
    for (age, f) in [(0u8, f0), (1, f1)] {
        let mut l = DisplayList::new();
        {
            let mut p = Recording::new(&mut l, &mut ret);
            f(&mut p);
        }
        let _ = ret.finish();
        let d = ret.take_damage_for_age(age);
        c.render_scene(Scene { damage: d, page: Some(BG), ..Scene::whole(&l, W, H) });
        if age == 1 {
            let regions: Vec<Rect> = match d {
                Damage::None => Vec::new(),
                d => d.regions([0.0, 0.0, W as f32, H as f32]).collect(),
            };
            last = l;
            let mut full = Canvas::new(W, H);
            full.clear(BG);
            full.render_scene(Scene::whole(&last, W, H));
            return (differing(&full, &c), regions);
        }
        last = l;
    }
    let _ = last;
    unreachable!()
}

const SESSIONS: u64 = 2_000;

/// **A clip that appears at another slot clips an unchanged command**
/// (R-h-close-35). Frame 0 is three rects; frame 1 puts a clip where the
/// first was and its pop where the last was, around the unchanged middle
/// rect X. Every slot but the two holding the clip compares equal by its
/// own hash, so X was not damaged, and its pixels outside the new clip
/// stayed on screen. Equal lengths, so `Incremental` compares slot by
/// slot; `Streaming` always does. The second pair changes the length
/// (`Streaming` positions realign; `Incremental` aligns, which was
/// already right and is the control).
#[test]
fn a_clip_inserted_at_another_slot_damages_what_it_clips() {
    let x: Rect = [10.0, 10.0, 60.0, 40.0];
    let green = Color(40, 200, 90, 255);
    let f0 = |p: &mut dyn Painter| {
        p.rect([0.0, 0.0, 4.0, 4.0], Color(200, 0, 0, 255));
        p.rect(x, green);
        p.rect([0.0, 60.0, 4.0, 64.0], Color(0, 0, 200, 255));
    };
    let f1 = |p: &mut dyn Painter| {
        p.push_clip([10.0, 10.0, 20.0, 20.0]);
        p.rect(x, green);
        p.pop_clip();
    };
    let g0 = |p: &mut dyn Painter| {
        p.rect([0.0, 0.0, 4.0, 4.0], Color(200, 0, 0, 255));
        p.rect([0.0, 60.0, 4.0, 64.0], Color(0, 0, 200, 255));
        p.rect(x, green);
    };
    let g1 = |p: &mut dyn Painter| {
        p.push_clip([10.0, 10.0, 20.0, 20.0]);
        p.rect([0.0, 60.0, 4.0, 64.0], Color(0, 0, 200, 255));
        p.rect(x, green);
        p.pop_clip();
    };
    let cases: [(&str, (usize, Vec<Rect>)); 4] = [
        ("Incremental, equal lengths", two_frames::<Incremental>(&f0, &f1)),
        ("Streaming<16>, equal lengths", two_frames::<Streaming<16>>(&f0, &f1)),
        ("Streaming<16>, length 3 -> 4", two_frames::<Streaming<16>>(&g0, &g1)),
        ("Incremental, length 3 -> 4 (aligned; the control)", two_frames::<Incremental>(&g0, &g1)),
    ];
    let mut bad = Vec::new();
    for (what, (n, regions)) in &cases {
        println!("clip/{what}: damage {regions:?}; {n} px differ from a full render (bound 0)");
        if *n > 0 {
            bad.push((what, n));
        }
    }
    assert!(bad.is_empty(), "a clip at another slot left an unchanged command's pixels: {bad:?}");
}

/// The property, clips on and glass off: `SESSIONS` random sessions.
#[test]
fn random_sessions_with_clips_repaint_like_a_full_frame() {
    let [(inc, inc_first), (st, st_first)] = sweep(Mix { glass: false, clips: true }, SESSIONS);
    println!("clips: {SESSIONS} sessions; Incremental {inc} differ, Streaming<64> {st} differ (bound 0)");
    for f in [&inc_first, &st_first].into_iter().flatten() {
        println!("  first: {f}");
    }
    assert_eq!((inc, st), (0, 0), "a partial render differs from a full one: {inc_first:?} / {st_first:?}");
}

/// Both at once: glass read through a clip that moves. Neither sweep
/// alone puts a panel under a clip that appeared at another slot.
#[test]
fn random_sessions_with_glass_and_clips_repaint_like_a_full_frame() {
    let [(inc, inc_first), (st, st_first)] = sweep(Mix { glass: true, clips: true }, SESSIONS);
    println!("glass and clips: {SESSIONS} sessions; Incremental {inc} differ, Streaming<64> {st} differ (bound 0)");
    for f in [&inc_first, &st_first].into_iter().flatten() {
        println!("  first: {f}");
    }
    assert_eq!((inc, st), (0, 0), "a partial render differs from a full one: {inc_first:?} / {st_first:?}");
}

/// The control: no clips and no glass, which nothing found wrong. A
/// sweep that differs here is measuring something other than glass or
/// clips.
#[test]
fn random_sessions_without_clips_or_glass_repaint_like_a_full_frame() {
    let [(inc, inc_first), (st, st_first)] = sweep(Mix { glass: false, clips: false }, SESSIONS);
    println!("control: {SESSIONS} sessions; Incremental {inc} differ, Streaming<64> {st} differ (bound 0)");
    assert_eq!((inc, st), (0, 0), "the control differs: {inc_first:?} / {st_first:?}");
}

/// Scenes for the blur-0 adaptive panel: stripes, a strip above the
/// panel ending at y = 22.3, a block under it, and the panel at
/// y = 22.75. The strip and the panel are disjoint as floats and share
/// pixel row 22 once a region is snapped to whole pixels.
fn adaptive_scene(p: &mut dyn Painter, block_at: Rect, strip: Color, block: Color) {
    let m = Material { blur: 0.0, refraction: 0.0, adapt: 200, ..Material::LIQUID };
    for k in 0..10 {
        let xx = k as f32 * 10.0;
        p.rect([xx, 0.0, xx + 5.0, H as f32], Color(40 + 20 * k as u8, 60, 120, 255));
    }
    p.rect(block_at, block);
    p.rect([42.0, 0.0, 90.0, 22.3], strip);
    p.glass([45.5, 22.75, 70.5, 40.0], 4.0, m);
}

/// **A region that shares a pixel with an adaptive panel's source holds
/// the whole source** (R-h-close-36). A blur-0, refraction-0 panel reads
/// its own rect, with no margin past it. A changed block holding the
/// panel and a changed strip above it gave two regions disjoint as
/// floats; snapped, both covered row 22, so the second replayed the panel
/// over pixels the first had finished, and the adaptive tint's mean read
/// them. At age 1, the shipped path, and at age 2 across the ring.
#[test]
fn an_adaptive_panel_is_redrawn_once_by_regions_that_share_its_pixels() {
    let (dark, light) = ((Color(30, 30, 30, 255), Color(10, 10, 10, 255)), (Color(240, 240, 40, 255), Color(250, 250, 250, 255)));
    // Age 1: the block holds the whole panel, so its region comes first.
    let held = [44.0, 22.5, 72.0, 41.0];
    let (n1, r1) = two_frames::<Incremental>(&|p| adaptive_scene(p, held, dark.0, dark.1), &|p| adaptive_scene(p, held, light.0, light.1));
    println!("age 1: damage {r1:?}; {n1} px differ from a full render (bound 0)");
    // Age 2: the strip changes on frame 1 and the block (under the
    // panel's edge) on frame 2; the buffer drawn at frame 0 is redrawn.
    let edge = [40.0, 25.0, 48.0, 30.0];
    let mut ret = Incremental::default();
    let mut lists = Vec::new();
    let mut last = Damage::None;
    for (i, (strip, block)) in [dark, (light.0, dark.1), light].into_iter().enumerate() {
        let mut l = DisplayList::new();
        {
            let mut p = Recording::new(&mut l, &mut ret);
            adaptive_scene(&mut p, edge, strip, block);
        }
        let _ = ret.finish();
        last = ret.take_damage_for_age(if i == 2 { 2 } else { 1 });
        lists.push(l);
    }
    let mut back = Canvas::new(W, H);
    back.clear(BG);
    back.render_scene(Scene::whole(&lists[0], W, H));
    back.render_scene(Scene { damage: last, page: Some(BG), ..Scene::whole(&lists[2], W, H) });
    let mut full = Canvas::new(W, H);
    full.clear(BG);
    full.render_scene(Scene::whole(&lists[2], W, H));
    let r2: Vec<Rect> = last.regions([0.0, 0.0, W as f32, H as f32]).collect();
    let n2 = differing(&full, &back);
    println!("age 2: damage {r2:?}; {n2} px differ from a full render (bound 0)");
    assert!(!r1.is_empty() && !r2.is_empty(), "setup: a frame damaged nothing");
    assert_eq!((n1, n2), (0, 0), "an adaptive panel was replayed over finished pixels");
}

/// The property, glass on and clips off: `SESSIONS` random sessions, a
/// third of whose panels are blur-0, refraction-0 and adaptive.
#[test]
fn random_sessions_with_glass_repaint_like_a_full_frame() {
    let [(inc, inc_first), (st, st_first)] = sweep(Mix { glass: true, clips: false }, SESSIONS);
    println!("glass: {SESSIONS} sessions; Incremental {inc} differ, Streaming<64> {st} differ (bound 0)");
    for f in [&inc_first, &st_first].into_iter().flatten() {
        println!("  first: {f}");
    }
    assert_eq!((inc, st), (0, 0), "a partial render differs from a full one: {inc_first:?} / {st_first:?}");
}
