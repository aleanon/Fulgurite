//! **Where a cut label's `…` is painted** — the mark follows the text.
//!
//! A run's box is its glyphs' advances each ceiled (`FontStack::extent`,
//! M99/T99.14), and its glyphs are painted on the unrounded pen, so the
//! box outruns the ink by up to a pixel a glyph. `fit::cut` returned the
//! box's width, `Label` and `AppBar` painted the `…` there, and a cut
//! label showed a hole before its mark that grew with the prefix: 12 to
//! 16 px after the 19 to 28 characters cut here, in DejaVu Sans. `cut`
//! now returns the pen's end, read from the same `shape` call.
//!
//! The claim is relative, so it holds in any face: the blank columns
//! between the prefix's last ink and the mark's first are no more than
//! the same text followed by `…` shows laid out uncut, plus a pixel for
//! the rounding of each glyph's placement. Where the cut falls is not
//! this test's business and did not move.
#![cfg(feature = "fonts")]

use fulgurite::display::Color;
use fulgurite::style::{Length, Patch, Rule, Selector, TextOverflow};
use fulgurite::{App as DeriveApp, StaticTree};
use fulgurite_shell::software::Canvas;
use fulgurite_shell::text::{FontMetrics, FontStack};
use fulgurite_shell::Host;
use fulgurite_widgets::fit;
use fulgurite_widgets::ops::Label;

#[derive(StaticTree, Default)]
#[widget(column)]
struct Ui {
    #[widget_id("label")]
    label: Label<String>,
}

#[derive(DeriveApp, Default)]
struct App {
    #[tree]
    ui: Ui,
}

const TEXT: &str = "Temperature functions accept NaN and silently propagate it";
const ROOM: u32 = 200;
const H: u32 = 40;

fn face() -> FontStack {
    let regular = std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fonts/DejaVuSans.ttf")).unwrap();
    FontStack::from_bytes(&regular, None).expect("the test face parses")
}

/// Which columns of a `width`-wide frame hold ink, for `text` in a label
/// of that width at `px` under `overflow`.
fn ink(face: &FontStack, text: &str, px: f32, overflow: TextOverflow, width: u32) -> Vec<bool> {
    let mut app = App::default();
    app.ui.label.set(text.to_string());
    let mut host: Host<App> = Host::new(app, width, H);
    host.set_stylesheet(&[Rule::new(
        Selector::Id("label"),
        Patch::new().overflow(overflow).font_size(px).width(Length::Fixed(width as f32)),
    )]);
    let mut m = FontMetrics::new(face.clone());
    host.pump_with(&mut m);
    let mut canvas = Canvas::with_font(width, H, face);
    canvas.clear(Color(0, 0, 0, 255));
    host.render(&mut canvas);
    let ppm = canvas.to_ppm();
    let header = ppm.iter().enumerate().filter(|(_, b)| **b == b'\n').nth(2).map(|(i, _)| i + 1).unwrap();
    let lit = |x: u32, y: u32| {
        let i = header + 3 * (y * width + x) as usize;
        ppm[i] as u32 + ppm[i + 1] as u32 + ppm[i + 2] as u32 > 60
    };
    (0..width).map(|x| (0..H).any(|y| lit(x, y))).collect()
}

/// The blank columns after column `from`, up to the next ink.
fn gap_after(cols: &[bool], from: usize) -> usize {
    cols.iter().skip(from + 1).take_while(|c| !**c).count()
}

fn last_ink(cols: &[bool]) -> usize {
    cols.iter().rposition(|c| *c).expect("the prefix inked something")
}

#[test]
fn a_cut_labels_mark_follows_its_text() {
    let face = face();
    let mut over = Vec::new();
    for px in [11.0f32, 13.0, 16.0] {
        let (end, _) = fit::cut(&mut FontMetrics::new(face.clone()), TEXT, px, 400.0, ROOM as f32, true)
            .expect("setup: the text is cut at this room");
        let prefix = &TEXT[..end];
        // Where the prefix's ink ends, painted alone and uncut.
        let prefix_end = last_ink(&ink(&face, prefix, px, TextOverflow::Wrap, ROOM));
        // The prefix and its mark as one uncut run: the spacing a reader
        // expects before `…`.
        let joined = format!("{prefix}{}", fit::ELLIPSIS);
        let natural = gap_after(&ink(&face, &joined, px, TextOverflow::Wrap, ROOM * 2), prefix_end);
        let cut = ink(&face, TEXT, px, TextOverflow::Ellipsis, ROOM);
        let gap = gap_after(&cut, prefix_end);
        assert!(cut.iter().skip(prefix_end + 1 + gap).any(|c| *c), "setup: no mark was painted at {px} px");
        println!("{px} px, cut after {} chars: {gap} blank columns before the mark, {natural} uncut", prefix.chars().count());
        if gap > natural + 1 {
            over.push(format!("{px} px: {gap} blank columns before the mark, {natural} in the uncut run"));
        }
    }
    assert!(over.is_empty(), "the mark is painted past the text:\n{}", over.join("\n"));
}
