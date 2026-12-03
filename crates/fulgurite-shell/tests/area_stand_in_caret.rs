//! **A `TextArea`'s caret under the block stand-in is on its line** —
//! M95/T95.19 (R-i-close-9).
//!
//! With no face, `BlockMetrics::shape` reports no clusters, and
//! `TextArea::caret_at` answered `(0, 0)` for every caret: the caret was
//! painted at the box's origin on any line, and `caret_rect` (what an
//! input method is told) said the same. The run itself was one row with a
//! block for each newline, so the text did not show its lines either.
//!
//! Driven through a headless `Host` with no face: "a\nb", focused, the
//! caret moved up to the first line and down to the second. The caret's
//! rect must move down by one line, and the second line's ink must be in
//! the second line's row of a render with the block stand-in.

use fulgurite::event::Key;
use fulgurite::widget::Node;
use fulgurite::{App as DeriveApp, Event, Renderer, Scene, StaticTree};
use fulgurite_shell::software::Canvas;
use fulgurite_shell::{Host, CLEAR};
use fulgurite_widgets::prelude::*;

const W: u32 = 300;
const H: u32 = 200;

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct Ui {
    #[widget_id("area")]
    area: TextArea<String>,
}

#[derive(DeriveApp, Default)]
struct App {
    #[tree]
    ui: Ui,
}

fn key(h: &mut Host<App>, k: Key) {
    h.post(Event::Key { key: k, down: true });
    h.post(Event::Key { key: k, down: false });
    h.pump();
}

/// Rows of `px` holding any pixel that is neither the page nor the area's
/// background, between `y0` and `y1`.
fn ink_rows(px: &[u8], x0: u32, x1: u32, y0: u32, y1: u32, bg: [u8; 3]) -> usize {
    (y0..y1.min(H))
        .filter(|&y| {
            (x0..x1.min(W)).any(|x| {
                let i = ((y * W + x) * 4) as usize;
                let p = [px[i], px[i + 1], px[i + 2]];
                p != bg && p != [CLEAR.0, CLEAR.1, CLEAR.2]
            })
        })
        .count()
}

#[test]
fn the_caret_and_the_text_are_on_their_lines_under_the_stand_in() {
    let mut app = App::default();
    app.ui.area = TextArea::new("a\nb");
    let mut h: Host<App> = Host::new(app, W, H);
    h.pump();
    key(&mut h, Key::Tab);
    assert_eq!(h.input.focus, Some(1), "setup: Tab did not focus the area");
    key(&mut h, Key::Up);
    let up = (h.app.ui.area.caret(), h.app.ui.area.caret_rect(&h.states, 1).expect("a caret rect"));
    key(&mut h, Key::Down);
    let down = (h.app.ui.area.caret(), h.app.ui.area.caret_rect(&h.states, 1).expect("a caret rect"));
    let line_h = up.1[3] - up.1[1];
    println!("stand-in: Up -> caret {} rect {:?}; Down -> caret {} rect {:?}; line height {line_h}", up.0, up.1, down.0, down.1);
    assert!(up.0 <= 1 && down.0 >= 2, "setup: Up and Down did not move the caret between the lines ({} -> {})", up.0, down.0);
    let moved = down.1[1] - up.1[1];
    println!("the caret's top moved {moved} px for one line down (want {line_h})");

    // The text: the second line's ink in the second line's row.
    let mut c = Canvas::new(W, H);
    c.clear(CLEAR);
    c.render_scene(Scene::whole(&h.list, W, H));
    let st = h.states[1];
    let bg = st.bg;
    // Inside the padding, where the glyphs are: the box's own border and
    // focus ring are ink too, down its whole height.
    // The first column's glyph: the stand-in's advance is half the font
    // size, its block inset half a pixel; the caret (1 px) is outside it.
    let x0 = (st.pos.x + st.pad.0) as u32 + 1;
    let x1 = x0 + 6;
    let top = (up.1[1]) as u32;
    let first = ink_rows(&c.pixels, x0, x1, top, top + line_h as u32, [bg.0, bg.1, bg.2]);
    let second = ink_rows(&c.pixels, x0, x1, top + line_h as u32, top + 2 * line_h as u32, [bg.0, bg.1, bg.2]);
    println!("ink rows: first line's row {first}, second line's row {second} (want both > 0)");
    assert!(first > 0, "setup: the first line drew nothing");
    assert!((moved - line_h).abs() < 0.5, "the caret stayed on the first line's row: moved {moved} px, a line is {line_h}");
    assert!(second > 0, "the second line's text is not in its row: the run was painted as one line");
}
