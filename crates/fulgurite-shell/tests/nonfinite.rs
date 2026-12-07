//! **A non-finite value draws nothing on the canvas, clips included** —
//! M98/T98.33 (R-m-shell-3, Q11).
//!
//! `fulgurite-wgpu/tests/parity.rs` holds the canvas and the GPU to the
//! same rule and to each other, but skips without an adapter; this holds
//! the canvas alone, everywhere. Every command kind, every float field it
//! carries set in turn to NaN, inf and -inf (`support/nonfinite.rs`'s
//! exhaustive `each_float`), alone on a page, must ink 0 px. A clip whose
//! edge is NaN pushed around a full-surface rect admitted a guessed region
//! (R-m-shell-3: 25% of a 200 x 150 canvas).
//!
//! The setup asserts each finite base inks, so the zeros are the guard and
//! not an empty frame, and prints the domain it covered.

#[path = "support/nonfinite.rs"]
mod nonfinite;

use fulgurite::display::{Color, DisplayList, ImageId, ImageSource, Renderer, Scene};
use fulgurite_shell::software::Canvas;

const W: u32 = 240;
const H: u32 = 180;
const PAGE: Color = Color(250, 250, 250, 255);

struct Card(Vec<u8>);

impl ImageSource for Card {
    fn image(&self, id: ImageId, _frame: u32) -> Option<(u32, u32, &[u8])> {
        (id == ImageId(1)).then_some((8, 8, &self.0[..]))
    }
}

fn render(l: &DisplayList) -> Vec<u8> {
    // The block stand-in for text: the guard is before any face.
    let mut c = Canvas::new(W, H);
    c.images = Some(Box::new(Card([200, 40, 40, 255].repeat(64))));
    c.clear(PAGE);
    c.render_scene(Scene::whole(l, W, H));
    c.pixels
}

fn inked(l: &DisplayList) -> Result<usize, String> {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| render(l).chunks_exact(4).filter(|p| p[..3] != [PAGE.0, PAGE.1, PAGE.2]).count()))
        .map_err(|_| "PANICKED".to_string())
}

/// **An edge at 1e9 draws what an edge at 4,000 draws** — R-m-close-7,
/// found by T98.33's odd-value sweep. Both are past the surface; a raster
/// measuring coverage from the edge in `f32` loses it at 1e9, where the
/// step is 64 px. Every edge of a rect, a rounded rect, a border, a shadow
/// and a clip, outward; the bytes must be equal. Prints each difference.
#[test]
fn an_edge_far_past_the_surface_draws_as_one_just_past_it() {
    let cases = nonfinite::far_cases(&nonfinite::bases(ImageId(1), &[]));
    let mut wrong = Vec::new();
    for (name, near, far) in &cases {
        let (a, b) = (render(near), render(far));
        let px = a.chunks_exact(4).zip(b.chunks_exact(4)).filter(|(x, y)| x != y).count();
        if px > 0 {
            wrong.push(format!("{name}: {px} px differ from the edge at 4,000"));
        }
    }
    println!("canvas: {} far-edge cases, {} differ (bound 0)", cases.len(), wrong.len());
    for w in &wrong {
        println!("  {w}");
    }
    assert!(cases.len() >= 20, "setup: only {} cases", cases.len());
    assert!(wrong.is_empty(), "{wrong:#?}");
}

#[test]
fn a_non_finite_value_in_any_command_draws_nothing_on_the_canvas() {
    let bases = nonfinite::bases(ImageId(1), &[]);
    for b in &bases {
        let n = inked(&b.list);
        println!("setup: {:>12} finite inks {n:?}", b.name);
        assert!(matches!(n, Ok(k) if k > 0), "setup: the finite {} inks nothing, so a zero below proves nothing", b.name);
    }
    let cases = nonfinite::cases(&bases, &nonfinite::NON_FINITE);
    let mut wrong = Vec::new();
    for (name, l) in &cases {
        match inked(l) {
            Ok(0) => {}
            Ok(n) => wrong.push(format!("{name}: inked {n} px")),
            Err(e) => wrong.push(format!("{name}: {e}")),
        }
    }
    println!(
        "canvas: {} kinds ({}), {} cases (every float field x NaN, inf, -inf); {} inked or panicked (bound 0)",
        bases.len(),
        bases.iter().map(|b| b.name).collect::<Vec<_>>().join(", "),
        cases.len(),
        wrong.len()
    );
    for w in &wrong {
        println!("  {w}");
    }
    assert!(wrong.is_empty(), "{} non-finite cases drew on the canvas: {wrong:#?}", wrong.len());
}

/// **The builder turns a non-finite clip empty** (Q11): `push_clip` keeps
/// the push and pop balanced and records a clip that admits nothing, so
/// every backend sees an empty one whether or not it guards; and
/// `rounded_rect` refuses a non-finite radius as it refuses an empty area.
#[test]
fn the_builder_records_a_non_finite_clip_empty_and_refuses_a_non_finite_radius() {
    use fulgurite::display::Cmd;
    let mut l = DisplayList::new();
    l.push_clip([f32::NAN, 0.0, 50.0, 50.0]);
    l.pop_clip();
    l.rounded_rect([0.0, 0.0, 50.0, 50.0], Color(1, 2, 3, 255), f32::NEG_INFINITY);
    l.rounded_rect([0.0, 0.0, 50.0, 50.0], Color(1, 2, 3, 255), f32::NAN);
    println!("recorded {:?}", l.cmds);
    match l.cmds.first() {
        Some(Cmd::PushClip { rect }) => {
            assert!(rect.iter().all(|v| v.is_finite()) && (rect[2] <= rect[0] || rect[3] <= rect[1]), "a NaN clip was recorded as {rect:?}, not an empty one")
        }
        other => panic!("setup: the push was not recorded: {other:?}"),
    }
    assert_eq!(l.cmds.len(), 2, "a non-finite radius was recorded: {:?}", &l.cmds[2..]);
}
