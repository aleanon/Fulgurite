//! **The shadow seam** (M102/T102.9, M51 §6 in
//! `docs/plan-gpu-fidelity.md`): nothing between a card's edge and its
//! shadow may show the page.
//!
//! A shadow is drawn around the *dropped* rect, and its rasteriser skips
//! every pixel deeper than one unit inside that rect on the ground that
//! whatever cast it paints over them next. The caster is not dropped, so
//! the rows between the card's bottom edge and one unit above the dropped
//! rect's bottom edge were painted by nothing: a page-coloured seam under
//! every card, on both backends. The skip now asks the caster: a pixel is
//! left alone only where it lies deep inside both.
//!
//! The probe reads the pixel just under the card's bottom edge, at the
//! card's centre column, and prints it beside the page and the colour a
//! full-strength shadow gives there. The GPU's half of the same claim is
//! `fulgurite-wgpu/tests/parity.rs`, `the_shadow_has_no_seam_under_its_card`.

use fulgurite::display::{Color, DisplayList, Renderer, Scene, SHADOW_COLOR};
use fulgurite::Point;
use fulgurite_shell::software::Canvas;

const W: u32 = 120;
const H: u32 = 100;
const PAGE: Color = Color(250, 250, 250, 255);
const CARD: Color = Color(255, 255, 255, 255);
/// The card: whole-pixel edges, so the probe rows are not an edge's ramp.
const RECT: [f32; 4] = [20.0, 20.0, 100.0, 60.0];

fn render(offset: Option<Point>, spread: f32) -> Canvas {
    let mut list = DisplayList::new();
    list.shadow(RECT, 8.0, spread, offset, SHADOW_COLOR);
    list.rounded_rect(RECT, CARD, 8.0);
    let mut c = Canvas::new(W, H);
    c.clear(PAGE);
    c.render_scene(Scene::whole(&list, W, H));
    c
}

fn px(c: &Canvas, x: u32, y: u32) -> [u8; 4] {
    let i = ((y * W + x) * 4) as usize;
    [c.pixels[i], c.pixels[i + 1], c.pixels[i + 2], c.pixels[i + 3]]
}

/// The page under a shadow at full strength: what the shadow's interior
/// is, one level of rounding either way.
fn full() -> u8 {
    let a = SHADOW_COLOR.3 as u32;
    ((PAGE.0 as u32 * (255 - a) + 127) / 255) as u8
}

/// Every row from the card's bottom edge down to the dropped rect's
/// bottom edge, at the centre column, is shadow and not page.
fn no_seam(offset: Option<Point>, spread: f32, label: &str) {
    let c = render(offset, spread);
    let drop = fulgurite::display::shadow_drop(RECT, spread, offset);
    let x = ((RECT[0] + RECT[2]) / 2.0) as u32;
    let (y0, y1) = (RECT[3] as u32, drop[3].floor() as u32);
    assert!(y1 > y0 + 1, "{label}: the drop leaves rows to probe ({y0}..{y1})");
    for y in y0..y1 {
        let p = px(&c, x, y);
        println!(
            "{label}: ({x}, {y}) reads {:?}; page {:?}, full shadow about {}",
            p,
            [PAGE.0, PAGE.1, PAGE.2],
            full()
        );
        assert!(
            p[0] < PAGE.0 - 20,
            "{label}: the pixel under the card's edge at ({x}, {y}) reads {:?}, the page's colour {:?}: a seam",
            p,
            [PAGE.0, PAGE.1, PAGE.2]
        );
        assert!(
            (p[0] as i32 - full() as i32).abs() <= 2,
            "{label}: ({x}, {y}) reads {} where a full shadow is {}",
            p[0],
            full()
        );
    }
}

#[test]
fn the_default_drop_leaves_no_seam_under_a_card() {
    // spread 8: dropped 2.8 px, the cards' default (`style.rs`).
    no_seam(None, 8.0, "default drop, spread 8");
    // A larger spread drops further: 7 px.
    no_seam(None, 20.0, "default drop, spread 20");
}

#[test]
fn an_offset_shadow_leaves_no_seam_under_a_card() {
    // M63/T63.6's offset: down and to the right, a band on two sides.
    no_seam(Some(Point { x: 0.0, y: 6.0 }), 8.0, "offset (0, 6)");
    let c = render(Some(Point { x: 6.0, y: 0.0 }), 8.0);
    let y = ((RECT[1] + RECT[3]) / 2.0) as u32;
    for x in RECT[2] as u32..RECT[2] as u32 + 5 {
        let p = px(&c, x, y);
        println!("offset (6, 0): ({x}, {y}) reads {p:?}; full shadow about {}", full());
        assert!((p[0] as i32 - full() as i32).abs() <= 2, "offset (6, 0): a seam at ({x}, {y}): {p:?}");
    }
}

/// The other direction (AGENT.md: a gate that refuses must also accept):
/// deep inside the card the shadow still draws nothing — a translucent
/// card over it shows the page, not a shadow — and well outside the reach
/// the page is untouched.
#[test]
fn the_shadow_still_skips_what_its_card_covers() {
    let mut list = DisplayList::new();
    list.shadow(RECT, 8.0, 8.0, None, SHADOW_COLOR);
    let mut c = Canvas::new(W, H);
    c.clear(PAGE);
    c.render_scene(Scene::whole(&list, W, H));
    let (x, y) = (((RECT[0] + RECT[2]) / 2.0) as u32, ((RECT[1] + RECT[3]) / 2.0) as u32);
    let p = px(&c, x, y);
    println!("shadow alone, centre ({x}, {y}) reads {p:?}; page {PAGE:?}");
    assert_eq!(p[..3], [PAGE.0, PAGE.1, PAGE.2], "the shadow drew under its own caster");
    let q = px(&c, 2, 2);
    assert_eq!(q[..3], [PAGE.0, PAGE.1, PAGE.2], "the shadow reached the corner");
}
