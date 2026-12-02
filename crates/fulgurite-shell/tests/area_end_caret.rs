//! **A `TextArea`'s caret shows at the end of a full line** — M95/T95.5
//! (R-i-text-5).
//!
//! `TextArea::paint` clipped to its padded box and drew a one-pixel caret
//! at `[x, x + 1]`; a line that fills the wrap width puts the caret's x on
//! the clip's right edge, so it was drawn wholly outside the clip and the
//! keystroke that filled the line showed no caret. `TextInput` fixed the
//! same in M80/T80.5 by letting its clip run `CARET_W` into the right
//! padding; this is that fix's twin.
//!
//! **The reference is the caret's pixels**: the caret is painted in a
//! colour nothing else uses (pure red on black text over white), and each
//! keystroke's render must hold at least 70% of a line of it. Typed one
//! character at a time into a `Fixed(160)` area under the pinned face,
//! with padding 8 and with padding 0, beside a `TextInput` (the fixed
//! twin, the other direction: it shows its caret throughout).
#![cfg(feature = "fonts")]

use fulgurite::style::{Length, Patch, Rule, Selector};
use fulgurite::{App as DeriveApp, Color, Event, StaticTree};
use fulgurite_shell::software::Canvas;
use fulgurite_shell::text::{FontMetrics, FontStack};
use fulgurite_shell::Host;
use fulgurite_widgets::prelude::*;

#[path = "fonts/pinned.rs"]
mod pinned;

#[derive(StaticTree, Default)]
#[widget(column, spacing = 8.0)]
struct Ui {
    #[widget_id("area")]
    area: TextArea<String>,
    #[widget_id("input")]
    input: TextInput<String>,
}

#[derive(DeriveApp, Default)]
struct Page {
    #[tree]
    ui: Ui,
}

const RED: Color = Color(255, 0, 0, 255);

/// Type `text` into the field `wid` names, padded `pad`; for each
/// keystroke, the red pixels in the render and the line height.
fn caret_ink(wid: &str, pad: f32, text: &str) -> Vec<(usize, char, u32, f32)> {
    let font = FontStack::from_bytes(pinned::bytes(), None).expect("the pinned face parses");
    let mut app = Page::default();
    app.ui.area.caret_color = Some(RED);
    app.ui.input.caret_color = Some(RED);
    let (w, h) = (240u32, 200u32);
    let mut host: Host<Page> = Host::new(app, w, h);
    let ink = Patch::new()
        .font_size(16.0)
        .color(Color(0, 0, 0, 255))
        .background(Color(255, 255, 255, 255))
        .width(Length::Fixed(160.0))
        .padding(fulgurite::Edges::all(pad));
    host.set_stylesheet(&[
        Rule::new(Selector::Id("area"), ink.height(Length::Fixed(80.0))),
        Rule::new(Selector::Id("input"), ink),
    ]);
    let mut m = FontMetrics::new(font.clone());
    host.pump_with(&mut m);
    let i = fulgurite::style::index_of_wid(<Ui as fulgurite::Widget>::SUB_TABLE, wid).unwrap();
    host.input.focus = Some(i as u32);
    host.invalidate_all();
    host.pump_with(&mut m);
    assert_eq!(host.input.focus, Some(i as u32), "setup: {wid} is not focused");
    let mut out = Vec::new();
    for (n, ch) in text.chars().enumerate() {
        host.post(Event::Text { ch });
        host.pump_with(&mut m);
        let mut canvas = Canvas::with_font(w, h, &font);
        canvas.clear(Color(255, 255, 255, 255));
        host.render(&mut canvas);
        let red = canvas
            .pixels
            .chunks_exact(4)
            .filter(|p| p[0] > 200 && p[1] < 80 && p[2] < 80)
            .count() as u32;
        let line = host.caret_rect().map_or(0.0, |r| r[3] - r[1]);
        out.push((n + 1, ch, red, line));
    }
    out
}

/// Each keystroke whose render held less than 70% of a line of caret.
fn hidden(wid: &str, pad: f32, text: &str) -> Vec<String> {
    let mut bad = Vec::new();
    for (n, ch, red, line) in caret_ink(wid, pad, text) {
        let floor = (line * 0.7).floor() as u32;
        if red < floor || n % 8 == 0 {
            println!("{wid} padding {pad}: after {n:>2} chars ({ch:?}): caret pixels {red} (floor {floor})");
        }
        if red < floor {
            bad.push(format!("{wid} padding {pad}: after {n} chars ({ch:?}) {red} caret px < {floor}"));
        }
    }
    bad
}

const TYPED: &str = "aaaa bbbb cccc dddd eeee ffff                ";

#[test]
fn a_text_area_shows_its_caret_at_a_full_lines_end() {
    let mut bad = hidden("area", 8.0, TYPED);
    bad.extend(hidden("area", 0.0, TYPED));
    assert!(bad.is_empty(), "the caret was not painted: {bad:?}");
}

/// The fixed twin, held: a `TextInput` filled past its width shows its
/// caret on every keystroke at both paddings.
#[test]
fn a_text_input_shows_its_caret_throughout() {
    let mut bad = hidden("input", 8.0, TYPED);
    bad.extend(hidden("input", 0.0, TYPED));
    assert!(bad.is_empty(), "the caret was not painted: {bad:?}");
}
