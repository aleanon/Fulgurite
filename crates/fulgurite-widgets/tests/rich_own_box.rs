//! **A rich paragraph wraps at its own box** — M100/T100.2
//! (R-o-widgets-text-2, `docs/results-review-fc924cb5.md`).
//!
//! A `RichText` and a `Markdown`, each at `Fixed(100)` in a 400 px
//! window. Their wrap width was the offer (`limits.max_w`), not the node's
//! resolved width, so both laid the sentence out on one 400 px line and
//! their box cut it at 100: R9 read "and" placed at x 125, "20" at 155.
//! Every placed span must end inside the node's content width, and the
//! sentence must take more than one line. The catalogue-wide half (every
//! leaf that emits a text run) is `crates/fulgurite-shell/tests/
//! wrapper_contract.rs`'s one-node branch.

use fulgurite::prelude::*;
use fulgurite::style::{Length, Patch, Rule, Selector};
use fulgurite_shell::Host;
use fulgurite_widgets::{Markdown, RichText};

#[derive(StaticTree, Default)]
#[widget(column)]
struct Ui {
    #[widget_id("rt")]
    rt: RichText,
    #[widget_id("md")]
    md: Markdown,
}

#[derive(fulgurite::App, Default)]
struct App {
    #[tree]
    ui: Ui,
}

const SENTENCE: &str = "Distance: 100\u{A0}km and 20\u{202F}% more than before";

fn laid(sheet: &'static [Rule]) -> Host<App> {
    let mut app = App::default();
    app.ui.rt = RichText::new(SENTENCE);
    app.ui.md = Markdown::new(SENTENCE);
    let mut h: Host<App> = Host::new(app, 400, 300);
    h.set_stylesheet(sheet);
    h.pump();
    h
}

/// One widget's name, node width, line count and the spans placed past its
/// content width.
type Reading = (&'static str, f32, usize, Vec<(String, f32)>);

fn over(h: &Host<App>) -> Vec<Reading> {
    let table = <Ui as Widget>::SUB_TABLE;
    let mut out = Vec::new();
    for (name, wid, r) in [("RichText", "rt", &h.app.ui.rt), ("Markdown", "md", h.app.ui.md.rich())] {
        let i = fulgurite::style::index_of_wid(table, wid).expect("the id");
        let w = h.states[i].size.w;
        let past: Vec<(String, f32)> = (0..r.spans().len())
            .filter(|&k| r.placed()[k].0 + r.placed()[k].2 > w + 0.5)
            .map(|k| (r.span_str(k).to_string(), r.placed()[k].0 + r.placed()[k].2))
            .collect();
        out.push((name, w, r.lines(), past));
    }
    out
}

#[test]
fn a_fixed_rich_paragraph_wraps_inside_its_own_width() {
    static SHEET: [Rule; 2] = [
        Rule::new(Selector::Id("rt"), Patch::new().width(Length::Fixed(100.0))),
        Rule::new(Selector::Id("md"), Patch::new().width(Length::Fixed(100.0))),
    ];
    let h = laid(&SHEET);
    let mut bad = Vec::new();
    for (name, w, lines, past) in over(&h) {
        println!("{name}: {w:.1} wide, {lines} line(s), spans ending past it: {past:?} (bound [])");
        assert_eq!(w, 100.0, "setup: {name} is not Fixed(100)");
        if lines < 2 || !past.is_empty() {
            bad.push(format!("{name}: {lines} line(s), past the box: {past:?}"));
        }
    }
    assert!(bad.is_empty(), "laid out at the offer, not the own width:\n  {}", bad.join("\n  "));
}

/// The other bound a box has (M63/T63.1): a `max-width` narrows the wrap
/// as a `Fixed` width does.
#[test]
fn a_max_width_narrows_the_wrap_too() {
    static SHEET: [Rule; 2] = [
        Rule::new(Selector::Id("rt"), Patch::new().max_width(120.0)),
        Rule::new(Selector::Id("md"), Patch::new().max_width(120.0)),
    ];
    let h = laid(&SHEET);
    for (name, w, lines, past) in over(&h) {
        println!("{name} max-width 120: {w:.1} wide, {lines} line(s), past it: {past:?}");
        assert!(w <= 120.0 + 0.5, "{name}: max-width 120 laid out {w} wide");
        assert!(lines >= 2 && past.is_empty(), "{name}: {lines} line(s), past the box: {past:?}");
    }
}

/// The accepting direction: offered the whole window and no width of its
/// own, the paragraph is as wide as the window and keeps its words on as
/// few lines as fit.
#[test]
fn an_unfixed_paragraph_still_fills_its_offer() {
    let h = laid(&[]);
    for (name, w, lines, past) in over(&h) {
        println!("{name} unfixed: {w:.1} wide, {lines} line(s)");
        assert_eq!(w, 400.0, "{name} did not fill its offer");
        assert!(past.is_empty(), "{name}: past its box: {past:?}");
    }
}
