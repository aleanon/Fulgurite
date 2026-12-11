//! **A closed deep clip scope restores its parent's clip, on a band** —
//! M100/T100.10 (`docs/plan-review-fixes-fc924cb5.md`, R-o-critic-1, Q1
//! (a)), the device half of `fulgurite-shell`'s
//! `a_closed_deep_clip_scope_restores_its_parents_clip`.
//!
//! R9's nest: `outer` full-window clips, scope A (the window), scope B
//! (`[0,0,8,8]`) holding an 8x8 rect, B closed, then a 32x32 rect inside A:
//! 1,088 px. Its scopes are `outer + 2` deep.
//!
//! - **The list path** (`Band` as a `Renderer`, `alloc`) re-derives the
//!   fold from the list and inks 1,088 at every `outer` from 0 to 16.
//! - **The streaming path** (`Band` as a `Painter`, the firmware's) keeps
//!   fixed memory, and its limit is `STREAMING_CLIPS` scopes: inside it the
//!   nest inks 1,088, and past it `fits_streaming` refuses the paint at
//!   boot, naming its depth. What the band draws past the limit is printed
//!   beside the refusal.

#[cfg(feature = "alloc")]
use fulgurite::display::{DisplayList, Renderer, Scene};
use fulgurite::display::{Color, Painter};
use fulgurite_device::{fits_streaming, Band, NoText, Rgba8, TooDeep, STREAMING_CLIPS};

const W: u32 = 64;
const BG: Rgba8 = Rgba8([255, 255, 255, 255]);

fn nest(p: &mut dyn Painter, outer: usize) {
    for _ in 0..=outer {
        p.push_clip([0.0, 0.0, 64.0, 64.0]);
    }
    p.push_clip([0.0, 0.0, 8.0, 8.0]);
    p.rect([0.0, 0.0, 8.0, 8.0], Color(255, 0, 0, 255));
    p.pop_clip();
    p.rect([16.0, 16.0, 48.0, 48.0], Color(0, 0, 255, 255));
    for _ in 0..=outer {
        p.pop_clip();
    }
}

fn inked(px: &[Rgba8]) -> usize {
    px.iter().filter(|p| **p != BG).count()
}

fn streamed(outer: usize) -> usize {
    let mut px = vec![BG; (W * W) as usize];
    let mut none = NoText;
    let mut band = Band::new(&mut px, W, 0, &mut none);
    nest(&mut band, outer);
    inked(&px)
}

#[cfg(feature = "alloc")]
fn listed(outer: usize) -> usize {
    let mut list = DisplayList::new();
    nest(&mut list, outer);
    let mut px = vec![BG; (W * W) as usize];
    let mut none = NoText;
    let mut band = Band::new(&mut px, W, 0, &mut none);
    band.render_scene(Scene::whole(&list, W, W));
    inked(&px)
}

/// Behind `alloc` (the band's `Renderer`): `just thumb` runs it with every
/// feature, and checks that it ran.
#[cfg(feature = "alloc")]
#[test]
fn a_band_rendering_a_list_restores_a_closed_deep_scope() {
    let row: Vec<String> = (0..=16).map(|o| format!("{o}:{}", listed(o))).collect();
    println!("band, list path (want 1088 at every outer): {}", row.join(" "));
    let bad: Vec<String> = (0..=16).filter(|&o| listed(o) != 1088).map(|o| format!("outer {o}: {} px", listed(o))).collect();
    assert!(bad.is_empty(), "the band's list path hid a sibling of a closed deep scope:\n{}", bad.join("\n"));
}

#[test]
fn a_streaming_band_past_its_limit_is_refused_at_boot() {
    let mut bad = Vec::new();
    let mut row = Vec::new();
    for outer in 0..=16 {
        let depth = outer + 2;
        let verdict = fits_streaming(|p| nest(p, outer));
        let px = streamed(outer);
        row.push(format!("{outer}:{px}{}", if verdict.is_err() { " refused" } else { "" }));
        if depth <= STREAMING_CLIPS {
            if verdict.is_err() || px != 1088 {
                bad.push(format!("outer {outer} (depth {depth}, inside the limit): {verdict:?}, {px} px, want Ok and 1088"));
            }
        } else if verdict != Err(TooDeep { depth, limit: STREAMING_CLIPS }) {
            bad.push(format!("outer {outer} (depth {depth}, past the limit {STREAMING_CLIPS}): {verdict:?}, want refused ({px} px drawn)"));
        }
    }
    println!("band, streaming path (limit {STREAMING_CLIPS} scopes; want 1088 inside it, refused past it): {}", row.join(" "));
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}
