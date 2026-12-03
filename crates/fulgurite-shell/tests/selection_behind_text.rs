//! **A `TextArea`'s selection is behind its text** — M95/T95.19
//! (R-i-close-11).
//!
//! `TextArea::paint` drew the selection after the lines, while its own
//! comment said "behind the run — same rule as `TextInput`: a highlight
//! painted after the glyphs would hide them". With the default
//! translucent tint the glyphs showed through, dimmed; with an opaque
//! `selection_color` they were gone. `TextInput` paints its selection
//! before its run (B4), which is the other direction here.
//!
//! The reference is the text's ink: black glyphs on white, the selection
//! an opaque green nothing else uses, every character selected. Under the
//! pinned face, so the selection has clusters to cover.
#![cfg(feature = "fonts")]

use fulgurite::style::{Length, Patch, Rule, Selector};
use fulgurite::{App as DeriveApp, Color, StaticTree};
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

const GREEN: Color = Color(0, 200, 0, 255);

#[test]
fn a_text_areas_selection_does_not_hide_its_text() {
    let font = FontStack::from_bytes(pinned::bytes(), None).expect("the pinned face parses");
    let mut app = Page::default();
    app.ui.area = TextArea::new("abcd efgh");
    app.ui.input = TextInput::new("abcd efgh");
    app.ui.area.selection_color = Some(GREEN);
    app.ui.input.selection_color = Some(GREEN);
    let (w, h) = (240u32, 200u32);
    let mut host: Host<Page> = Host::new(app, w, h);
    let ink = Patch::new()
        .font_size(16.0)
        .color(Color(0, 0, 0, 255))
        .background(Color(255, 255, 255, 255))
        .width(Length::Fixed(200.0));
    host.set_stylesheet(&[
        Rule::new(Selector::Id("area"), ink.height(Length::Fixed(60.0))),
        Rule::new(Selector::Id("input"), ink),
    ]);
    let mut m = FontMetrics::new(font.clone());
    host.pump_with(&mut m);
    assert!(host.app.ui.area.select_all() || host.app.ui.area.selection().is_some(), "setup: the area selected nothing");
    assert!(host.app.ui.input.select_all() || host.app.ui.input.selection().is_some(), "setup: the field selected nothing");
    host.invalidate_all();
    host.pump_with(&mut m);
    let mut canvas = Canvas::with_font(w, h, &font);
    canvas.clear(Color(255, 255, 255, 255));
    host.render(&mut canvas);
    let count = |wid: &str| {
        let i = fulgurite::style::index_of_wid(<Ui as fulgurite::Widget>::SUB_TABLE, wid).unwrap();
        let s = host.states[i];
        let (mut dark, mut green) = (0, 0);
        for y in s.pos.y as u32..(s.pos.y + s.size.h) as u32 {
            for x in s.pos.x as u32..(s.pos.x + s.size.w) as u32 {
                let p = &canvas.pixels[((y * w + x) * 4) as usize..][..3];
                if p[0] < 90 && p[1] < 90 && p[2] < 90 {
                    dark += 1;
                }
                if p == [GREEN.0, GREEN.1, GREEN.2] {
                    green += 1;
                }
            }
        }
        (dark, green)
    };
    let (area_dark, area_green) = count("area");
    let (input_dark, input_green) = count("input");
    println!("TextInput: dark (glyph) px {input_dark}, selection px {input_green}");
    println!("TextArea:  dark (glyph) px {area_dark}, selection px {area_green}");
    assert!(input_green > 0 && area_green > 0, "setup: a selection was not painted");
    assert!(input_dark > 0, "setup: the field's text did not show over its selection");
    assert!(
        area_dark * 2 > input_dark,
        "the area's selection hid its text: {area_dark} glyph px against the field's {input_dark}, the same text"
    );
}
