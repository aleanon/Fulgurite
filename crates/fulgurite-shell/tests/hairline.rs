//! **A line thinner than a pixel is culled and damaged by the box it
//! inks** -- M94d, R-h-close-52.
//!
//! `stroke_line` raises a half-width under 0.5 to 0.5 and feathers one
//! more half-pixel past it (`raster::segment_cov`), so a hairline's ink
//! reaches `max(w/2, 0.5) + 0.5` from its segment. Two places took the
//! box at `w/2`:
//!
//! - `Surface::render`'s cull: a partial redraw whose region starts in a
//!   feather pixel dropped the line, while a full render inked the pixel.
//! - `Recording::line`'s ink, which is the line's damage on every
//!   backend: a moving hairline left its old feather row outside the
//!   damage, stale.
//!
//! Both compare a partial redraw with a full render on the real software
//! canvas and print the differing pixels beside the bound 0.

use fulgurite::desc::Point;
use fulgurite::display::{Cmd, DisplayList, Painter, Renderer, Scene};
use fulgurite::retain::{Incremental, Recording, Retention};
use fulgurite::Color;
use fulgurite_shell::software::Canvas;

const W: u32 = 64;
const H: u32 = 48;
const PAGE: Color = Color(255, 255, 255, 255);

fn differing(a: &Canvas, b: &Canvas) -> Vec<(u32, u32)> {
    let mut out = Vec::new();
    for y in 0..a.height {
        for x in 0..a.width {
            let i = ((y * a.width + x) * 4) as usize;
            if a.pixels[i..i + 4] != b.pixels[i..i + 4] {
                out.push((x, y));
            }
        }
    }
    out
}

/// A full render of `list`, and a partial one over `d` onto a canvas
/// that held something else: the pixels that differ.
fn partial_against_full(list: &DisplayList, d: [f32; 4]) -> Vec<(u32, u32)> {
    let mut full = Canvas::new(W, H);
    full.clear(PAGE);
    full.render_within(list, [0.0, 0.0, W as f32, H as f32]);
    let mut part = Canvas::new(W, H);
    part.clear(PAGE);
    part.render_within(list, [0.0, 0.0, W as f32, H as f32]);
    part.clear_within(d, PAGE);
    part.render_within(list, d);
    differing(&full, &part)
}

/// The review's two lines (`line1.rs`), each with a region that starts in
/// a pixel only its feather reaches.
#[test]
fn a_partial_redraw_keeps_a_hairlines_feather_pixel() {
    let cases = [
        (Point { x: 51.55, y: 42.5 }, Point { x: 33.25, y: 3.25 }, 0.29264, [52.25f32, 18.5, 83.5, 43.8]),
        (Point { x: 13.05, y: -1.7 }, Point { x: 51.55, y: 35.55 }, 0.00064, [52.75, 25.05, 82.25, 49.8]),
    ];
    let mut bad = Vec::new();
    for (a, b, width, d) in cases {
        let mut l = DisplayList::new();
        l.cmds.push(Cmd::Line { a, b, width, color: Color(133, 74, 50, 200) });
        // Setup: the full render inks the region at all, or the comparison
        // is of two blank regions.
        let mut full = Canvas::new(W, H);
        full.clear(PAGE);
        full.render_within(&l, [0.0, 0.0, W as f32, H as f32]);
        let (x0, y0, x1, y1) = (d[0].floor() as u32, d[1].floor() as u32, (d[2].ceil() as u32).min(W), (d[3].ceil() as u32).min(H));
        let inked = (y0..y1).flat_map(|y| (x0..x1).map(move |x| (x, y))).filter(|&(x, y)| full.pixels[((y * W + x) * 4) as usize..][..3] != [255, 255, 255]).count();
        let px = partial_against_full(&l, d);
        println!("width {width}, region {d:?}: {inked} inked px in the region; {} px differ (bound 0): {px:?}", px.len());
        assert!(inked > 0, "setup: the line inks nothing in {d:?}");
        if !px.is_empty() {
            bad.push((width, px));
        }
    }
    assert!(bad.is_empty(), "a partial redraw dropped a hairline's feather: {bad:?}");
}

/// A hairline at y = 10.3 of width 0.2 inks row 9 (its feather) and row
/// 10; its `w/2` box is row 10 alone. Moved away, the old row 9 must be
/// in the damage, or it stays on screen.
#[test]
fn a_moved_hairline_damages_its_old_feather_row() {
    let draw = |p: &mut dyn Painter, y: f32| {
        p.line(Point { x: 5.0, y }, Point { x: 40.0, y }, 0.2, Color(20, 20, 20, 255));
    };
    let mut ret = Incremental::default();
    let mut c = Canvas::new(W, H);
    let mut last = DisplayList::new();
    for (age, y) in [(0u8, 10.3f32), (1, 30.3)] {
        let mut l = DisplayList::new();
        {
            let mut p = Recording::new(&mut l, &mut ret);
            draw(&mut p, y);
        }
        let _ = ret.finish();
        let d = ret.take_damage_for_age(age);
        c.render_scene(Scene { damage: d, page: Some(PAGE), ..Scene::whole(&l, W, H) });
        last = l;
    }
    let mut full = Canvas::new(W, H);
    full.clear(PAGE);
    full.render_scene(Scene::whole(&last, W, H));
    let row9 = (5..40).filter(|&x| c.pixels[((9 * W + x) * 4) as usize] != 255).count();
    let px = differing(&full, &c);
    println!("row 9 still inked in {row9} px after the move; {} px differ from a full render (bound 0)", px.len());
    assert!(px.is_empty(), "a moved hairline left its feather behind: {} px, first {:?}", px.len(), px.first());
}
