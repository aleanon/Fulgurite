//! M26/T26.13: the raster clip stack is fixed-depth, and what happens
//! at the limit is a decision rather than undefined behaviour.
//!
//! It was a `Vec` allocated once per rasterised frame — one heap call
//! in the path whose stated invariant is zero steady-state allocation,
//! and which no test could see until `alloc_gate.rs` was extended to
//! cover a raster frame.
//!
//! **A ninth `PushClip` is not ignored** (M91/T91.32, R-shell-raster-6).
//! Until then it was, and this file called that the conservative
//! direction; it is the opposite, since the content it would have
//! bounded then drew outside it. Past the eighth list scope the stack
//! keeps one more slot, the intersection of every scope still open
//! beyond it, so content is never drawn outside a scope in force. The
//! price is the conservative direction, for real this time: a sibling
//! drawn after an inner deep scope closes, while an outer deep scope is
//! still open, is clipped by both until the outer one closes too.

use fulgurite::display::{Color, DisplayList, Scene};
use fulgurite_shell::software::Canvas;
use fulgurite::Renderer;

const W: u32 = 64;
const H: u32 = 64;

fn ink(c: &Canvas) -> usize {
    c.pixels.chunks_exact(4).filter(|p| p[0] != 255 || p[1] != 255 || p[2] != 255).count()
}

/// `depth` nested scopes, each one pixel smaller on every side than the
/// last, then a fill of the whole canvas. Returns the inked count and
/// the innermost scope's area.
fn nested(depth: u32) -> (usize, usize) {
    let mut list = DisplayList::new();
    for k in 0..depth {
        let v = k as f32;
        list.push_clip([v, v, 60.0 - v, 60.0 - v]);
    }
    list.rect([0.0, 0.0, 64.0, 64.0], Color(0, 0, 0, 255));
    for _ in 0..depth {
        list.pop_clip();
    }
    let mut c = Canvas::new(W, H);
    c.render_scene(Scene::whole(&list, W, H));
    let side = (60 - 2 * (depth - 1)) as usize;
    (ink(&c), side * side)
}

/// **Every scope in force bounds what is drawn, at any depth** —
/// M91/T91.32 (R-shell-raster-6).
///
/// Until then this test asserted that ten scopes inked what nine did:
/// a ninth list scope was *ignored*, which its comment called the
/// conservative direction. It is the opposite. Ignoring a scope that is
/// smaller than the ones above it draws **outside** it, and drawing
/// outside a clip is the bug a renderer must not have. The test pinned
/// the defect as intended. Now the fill must be exactly the innermost
/// scope, at the eighth list scope (the last the stack holds in a slot)
/// and past it.
#[test]
fn a_fill_nine_and_twelve_scopes_deep_stays_inside_the_innermost() {
    for depth in [8, 9, 12] {
        let (inked, inner) = nested(depth);
        println!("{depth} nested scopes: {inked} px inked, innermost scope {inner} px (bound: equal)");
        assert!(inked > 0, "setup: nothing was drawn at depth {depth}");
        assert_eq!(inked, inner, "{depth} scopes deep the fill inked {inked} px, not the innermost scope's {inner}: a scope in force was dropped");
    }
}

/// **Balance survives depth.** A ninth push and its matching pop must
/// leave the eighth scope in force, not pop it — otherwise the command
/// after the pop paints wider than the list asked. (Until M91/T91.32 the
/// ninth push was refused and its pop declined; now it is folded into the
/// deep slot and its pop closes that slot. The name keeps the history.)
#[test]
fn the_pop_that_matches_a_refused_push_pops_nothing() {
    let mut list = DisplayList::new();
    // Eight list scopes, ending in a 20x20 box.
    for k in 0..7u32 {
        let v = k as f32;
        list.push_clip([v, v, 60.0 - v, 60.0 - v]);
    }
    list.push_clip([10.0, 10.0, 30.0, 30.0]);
    // A ninth, past the slots, and popped again.
    list.push_clip([0.0, 0.0, 64.0, 64.0]);
    list.pop_clip();
    // This must still be bounded by the 20x20 scope.
    list.rect([0.0, 0.0, 64.0, 64.0], Color(0, 0, 0, 255));
    for _ in 0..8 {
        list.pop_clip();
    }
    let mut c = Canvas::new(W, H);
    c.render_scene(Scene::whole(&list, W, H));
    println!("after a refused push and its pop: {} px inked", ink(&c));
    assert_eq!(
        ink(&c),
        20 * 20,
        "the fill covered {} px, not the 400 of the scope that should still \
         be in force — the pop matching a refused push popped a real scope",
        ink(&c)
    );
}
