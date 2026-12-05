//! **A `TextArea` paints the selection it shows** — M97/T97.27
//! (R-k-widgets-text-3, `docs/results-costs-m97d.md`).
//!
//! `TextArea::paint` emitted one tint rect for every selected line of the
//! document, on screen or not: 1,000 rects for select-all in 62 KB where
//! 21 lines show, each walked from the first cluster. The gate: with
//! everything selected, the rects a paint emits are at most the lines it
//! paints plus 2, at the end and scrolled to the middle; and the accept
//! direction, every painted line has its tint, at the line's own top.
#![cfg(feature = "fonts")]

use fulgurite::display::{Cmd, DisplayList};
use fulgurite::style::{Length, Patch, Rule, Selector};
use fulgurite::widget::Node;
use fulgurite::{App as DeriveApp, StaticTree};
use fulgurite_shell::text::{FontMetrics, FontStack};
use fulgurite_shell::Host;
use fulgurite_widgets::TextArea;

#[path = "fonts/pinned.rs"]
mod pinned;

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct Ui {
    #[widget_id("ta")]
    ta: TextArea,
}

#[derive(DeriveApp, Default)]
struct App {
    #[tree]
    ui: Ui,
}

/// One paint of the area: (each text run's top and text, the tops of the
/// rects).
fn paint(h: &Host<App>) -> (Vec<(f32, String)>, Vec<f32>) {
    let mut dl = DisplayList::new();
    h.app.ui.ta.paint(&h.states, 1, &mut dl);
    let (mut texts, mut rects) = (Vec::new(), Vec::new());
    for c in &dl.cmds {
        match c {
            Cmd::Text { rect, text, .. } => texts.push((rect[1], dl.str_of(*text).to_string())),
            Cmd::Rect { rect, .. } => rects.push(rect[1]),
            _ => {}
        }
    }
    (texts, rects)
}

#[test]
fn a_selected_text_area_tints_only_the_lines_it_paints() {
    let font = FontStack::from_bytes(pinned::bytes(), None).expect("the pinned face parses");
    let mut m = FontMetrics::new(font);
    // 1,000 lines of 62 bytes, each numbered, so a paint says which it shows.
    let doc: String = (0..1000).map(|k| format!("{k:04} The quick brown fox jumps over the lazy dog, again.\n")).collect();
    let mut app = App::default();
    app.ui.ta = TextArea::new(&doc);
    let mut h: Host<App> = Host::new(app, 600, 400);
    h.set_stylesheet(&[Rule::new(Selector::Id("ta"), Patch::new().height(Length::Fixed(300.0)).font_size(14.0))]);
    h.pump_with(&mut m);
    assert!(h.app.ui.ta.select_all(), "setup: select_all selected nothing");
    h.invalidate_all();
    h.pump_with(&mut m);
    for (where_, scroll) in [("at the end, where select-all puts the caret", false), ("scrolled to the middle", true)] {
        if scroll {
            // About half the document down.
            let (x, y) = (h.states[1].pos.x + 20.0, h.states[1].pos.y + 20.0);
            h.post(fulgurite::Event::Scroll { x, y, dx: fulgurite::Pan::ZERO, dy: 8000.0 });
            let handled = h.pump_with(&mut m);
            assert!(handled, "setup: the scroll was not taken");
        }
        let (texts, rects) = paint(&h);
        let first: u32 = texts.first().and_then(|t| t.1.get(..4)).and_then(|n| n.parse().ok()).unwrap_or(0);
        let bound = texts.len() + 2;
        println!(
            "{} bytes selected, {where_}: {} text runs painted from line {first}, {} tint rects (bound {bound})",
            doc.len(),
            texts.len(),
            rects.len(),
        );
        assert!(texts.len() >= 10, "setup: {where_}, the area painted {} lines", texts.len());
        if scroll {
            assert!((100..900).contains(&first), "setup: scrolled, the first line painted is {first}");
        } else {
            assert!(first > 900, "setup: select-all did not reveal the end; the first line painted is {first}");
        }
        assert!(rects.len() <= bound, "{where_}: {} tint rects for {} painted lines (bound {bound})", rects.len(), texts.len());
        // Accept: each painted line is tinted at its own top.
        for (y, t) in &texts {
            assert!(rects.iter().any(|&r| (r - y).abs() < 0.5), "{where_}: the line `{t}` painted at y {y} has no tint");
        }
    }
}
