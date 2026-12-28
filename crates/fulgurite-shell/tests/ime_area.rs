//! **The IME area is the painted caret** — M80/T80.5
//! (`docs/plan-text-fit.md`, "against the painted caret").
//!
//! `Host::caret_rect` is what a window passes to `set_ime_cursor_area`, so
//! an input method opens its candidate window beside the caret. Its
//! reference here is **the caret's pixels**, found in the software
//! canvas a window paints with, never the same `caret_rect` asked twice:
//! for a `TextInput` empty, mid-text and filled past its width (the
//! scrolled case), a `TextArea` with its caret on line 3, and a
//! `NumberInput` (which shares its field's index and must forward), at
//! scale 1.0 and 2.0. The quantity is the distance between the reported
//! rect's centre column and the painted caret column's centre, printed
//! beside its bound of 1 physical px.
//!
//! **The caret column is the column with the longest unbroken dark run.**
//! The caret is a one-logical-pixel rect as tall as the shaped line; no
//! glyph in these strings reaches from the line's top to its bottom (no
//! brackets, bars or descender-and-ascender pairs), a `TextArea`'s
//! stacked lines leave a gap between their letters, and the field's
//! border lies outside the padded box (plus the caret's pixel into the
//! right padding) the search is held to.
//!
//! Setup, asserted per case: the press landed on the field (it holds the
//! focus) and a caret column was found, at least 70% of a line tall.
//!
//! Injections (`docs/results-text.md` M80/T80.5 records them): the
//! `TextInput` leaves its scroll offset out (the scrolled case prints the
//! offset); `Host` returns the logical rect (scale 2.0 prints half).
#![cfg(feature = "fonts")]

use fulgurite::event::Key;
use fulgurite::style::{Patch, Rule, Selector};
use fulgurite::{App as DeriveApp, Color, Event, StaticTree};
use fulgurite_shell::software::Canvas;
use fulgurite_shell::text::{FontMetrics, FontStack};
use fulgurite_shell::Host;
use fulgurite_widgets::prelude::*;

#[path = "fonts/pinned.rs"]
mod pinned;

#[derive(StaticTree, Default)]
#[widget(column, spacing = 12.0)]
struct Ui {
    #[widget_id("input")]
    input: TextInput<String>,
    #[widget_id("area")]
    area: TextArea<String>,
    #[widget_id("number")]
    number: NumberInput,
}

#[derive(DeriveApp, Default)]
struct Page {
    #[tree]
    ui: Ui,
}

/// Logical window; physical is this times the scale.
const LW: f32 = 240.0;
const LH: f32 = 220.0;

/// Where the press goes, as a fraction of the field's box, and what is
/// pressed after it.
struct Case {
    name: &'static str,
    wid: &'static str,
    text: &'static str,
    /// Press at this fraction of the box (x, y).
    at: (f32, f32),
    /// A key after the press (End, for the scrolled case).
    then: Option<Key>,
}

const CASES: [Case; 5] = [
    Case { name: "TextInput empty", wid: "input", text: "", at: (0.5, 0.5), then: None },
    Case { name: "TextInput mid-text", wid: "input", text: "Hello world now", at: (0.25, 0.5), then: None },
    Case {
        name: "TextInput filled past its width (scrolled)",
        wid: "input",
        text: "the man who sat on the wall knew most of the rumours about town",
        at: (0.3, 0.5),
        then: Some(Key::End),
    },
    // The third line's middle: rows are a line apart from the padding.
    Case { name: "TextArea line 3", wid: "area", text: "one\ntwo\nthree more", at: (0.2, 0.0), then: None },
    Case { name: "NumberInput", wid: "number", text: "", at: (0.5, 0.5), then: None },
];

struct Measured {
    reported: [f32; 4],
    painted: f32,
    rows: u32,
    line: f32,
}

fn stack() -> FontStack {
    FontStack::from_bytes(pinned::bytes(), None).expect("the pinned face parses")
}

fn index(wid: &str) -> usize {
    fulgurite::style::index_of_wid(<Ui as fulgurite::Widget>::SUB_TABLE, wid).expect("a field id")
}

fn measure(font: &FontStack, c: &Case, scale: f32) -> Measured {
    let mut app = Page::default();
    app.ui.input = TextInput::new(c.text);
    app.ui.area = TextArea::new(if c.wid == "area" { c.text } else { "x" });
    app.ui.number = NumberInput::new(42.0, 0.0, 100.0, 1.0);
    let (pw, ph) = ((LW * scale) as u32, (LH * scale) as u32);
    let mut h: Host<Page> = Host::new(app, pw, ph);
    h.set_scale(scale);
    // FILL across, so an empty field has room for its caret: its own
    // width is its padding, and the clip would be zero wide.
    let ink = Patch::new()
        .font_size(16.0)
        .color(Color(0, 0, 0, 255))
        .background(Color(255, 255, 255, 255))
        .width(fulgurite::style::Length::FILL);
    h.set_stylesheet(&[
        Rule::new(Selector::Id("input"), ink),
        Rule::new(Selector::Id("area"), ink.height(fulgurite::style::Length::Fixed(80.0))),
        Rule::new(Selector::Id("number"), ink),
    ]);
    let mut m = FontMetrics::with_scale(font.clone(), scale);
    h.pump_with(&mut m);

    let i = index(c.wid);
    let s = h.states[i];
    let (x, mut y) = (s.pos.x + s.size.w * c.at.0, s.pos.y + s.size.h * c.at.1);
    if c.wid == "area" {
        // The middle of line 3, from the box's top padding.
        y = s.pos.y + s.pad.1 + 2.5 * 19.0;
    }
    h.click(x, y);
    h.pump_with(&mut m);
    if let Some(k) = c.then {
        h.post(Event::Key { key: k, down: true });
        h.post(Event::Key { key: k, down: false });
        h.pump_with(&mut m);
    }
    assert_eq!(h.input.focus.map(|f| f as usize), Some(i), "setup: {}: the press did not focus the field", c.name);
    if c.wid == "area" {
        assert_eq!(h.app.ui.area.caret_line(), 2, "setup: {}: the caret is not on line 3", c.name);
    }
    let reported = h.caret_rect().unwrap_or_else(|| panic!("{}: Host::caret_rect is None with the field focused", c.name));

    let mut canvas = Canvas::with_font(pw, ph, font);
    canvas.clear(Color(255, 255, 255, 255));
    h.render(&mut canvas);

    // Held to the padded box across, plus the caret's one pixel into the
    // right padding where a full field's end caret is drawn, and the box
    // down, in physical px.
    let s = h.states[i];
    let k = scale;
    let (x0, x1) = (((s.pos.x + s.pad.0) * k).floor() as u32, ((s.pos.x + s.size.w - s.pad.2 + 1.0) * k).ceil() as u32);
    let (y0, y1) = (((s.pos.y + 1.0) * k).floor() as u32, ((s.pos.y + s.size.h - 1.0) * k).ceil() as u32);
    let dark = |x: u32, y: u32| {
        let p = ((y * pw + x) * 4) as usize;
        let px = &canvas.pixels[p..p + 3];
        (px[0] as u32 + px[1] as u32 + px[2] as u32) < 3 * 128
    };
    // Per column, the longest unbroken run of dark rows: a caret is one
    // run a line tall, where a `TextArea`'s lines stack a letter per line
    // in one column with gaps between them.
    let run = |x: u32| {
        let (mut best, mut cur) = (0u32, 0u32);
        for y in y0..y1.min(ph) {
            cur = if dark(x, y) { cur + 1 } else { 0 };
            best = best.max(cur);
        }
        best
    };
    let counts: Vec<u32> = (x0..x1.min(pw)).map(run).collect();
    let best = counts.iter().copied().max().unwrap_or(0);
    let peak = counts.iter().position(|&n| n == best).unwrap_or(0);
    // The caret's columns: the run of columns around the peak at least
    // 80% as tall (anti-aliasing spreads a fractional x over two), which a
    // glyph's stem beside the caret (about 63% of a line) is not.
    let (mut lo, mut hi) = (peak, peak);
    while lo > 0 && counts[lo - 1] * 5 >= best * 4 {
        lo -= 1;
    }
    while hi + 1 < counts.len() && counts[hi + 1] * 5 >= best * 4 {
        hi += 1;
    }
    let (mut sum, mut w) = (0.0f32, 0.0f32);
    for (j, &n) in counts.iter().enumerate().take(hi + 1).skip(lo) {
        sum += (x0 as f32 + j as f32 + 0.5) * n as f32;
        w += n as f32;
    }
    Measured { reported, painted: sum / w.max(1.0), rows: best, line: reported[3] - reported[1] }
}

#[test]
fn the_ime_area_is_the_painted_caret() {
    let font = stack();
    let mut worst = 0.0f32;
    let mut off = Vec::new();
    for scale in [1.0f32, 2.0] {
        for c in &CASES {
            let m = measure(&font, c, scale);
            let centre = (m.reported[0] + m.reported[2]) / 2.0;
            let d = (centre - m.painted).abs();
            println!(
                "{:<44} scale {scale}: caret_rect x {:.2}..{:.2} (centre {centre:.2}), painted caret column {:.2}, \
                 |d| {d:.2} physical px (bound 1.00); column {} px tall of a {:.1} px line",
                c.name, m.reported[0], m.reported[2], m.painted, m.rows, m.line
            );
            // Setup: a caret was painted and found -- most of a line tall.
            assert!(
                m.rows as f32 >= 0.7 * m.line,
                "setup: {} at {scale}: no caret column found ({} px tall against a {:.1} px line)",
                c.name,
                m.rows,
                m.line
            );
            worst = worst.max(d);
            if d > 1.0 {
                off.push(format!("{} at {scale}: {d:.2} px", c.name));
            }
        }
    }
    println!("worst |d| {worst:.2} physical px over {} cases (bound 1.00)", 2 * CASES.len());
    assert!(off.is_empty(), "the IME area is not the painted caret: {off:?}");
}

// ---- M91/T91.28: the caret sits on the painted glyphs -----------------

/// The Latin line both areas end in.
const LATIN: &str = "the quick brown fox jumps over the lazy dog";
/// A paragraph with a right-to-left word, so the document needs the
/// shaper, then `LATIN` on a line of its own, which does not.
const MIXED_DOC: &str = "\u{5e9}\u{5dc}\u{5d5}\u{5dd} abc\nthe quick brown fox jumps over the lazy dog";

/// Two areas in one window: `LATIN` alone, and `MIXED_DOC`.
#[derive(StaticTree, Default)]
#[widget(column, spacing = 8.0)]
struct AreaUi {
    #[widget_id("latin")]
    latin: TextArea<String>,
    #[widget_id("area")]
    area: TextArea<String>,
}

#[derive(DeriveApp, Default)]
struct AreaPage {
    #[tree]
    ui: AreaUi,
}

/// What one render says about `LATIN` in one area, in physical px.
struct LineInk {
    /// `Host::caret_rect`'s left edge with the caret before `dog`, and at
    /// the text's end.
    before_dog: f32,
    end: f32,
    /// The painted ink in the end caret's row: `dog`'s first column, and
    /// the row's last.
    dog_left: f32,
    ink_right: f32,
    /// The end caret's line.
    line: fulgurite::LineIx,
}

/// Render both areas in a window `aw` wide (logical; the areas fill it,
/// padding included), focus the one `wid` names, put its caret at its
/// end and then before `dog`.
///
/// The window's width and not the area's: until M91/T91.82 a `Fixed`
/// width narrower than the offer was not the width a `TextArea` shaped
/// at (R-close-4, held by `a_fixed_width_area_wraps_at_its_own_width`
/// below), and this test is about the shaping mode, not that.
fn line_ink(font: &FontStack, scale: f32, wid: &str, aw: f32) -> LineInk {
    let mut app = AreaPage::default();
    app.ui.latin = TextArea::new(LATIN);
    app.ui.area = TextArea::new(MIXED_DOC);
    // The carets are painted in the background colour, so the render
    // holds only glyphs; `caret_rect` says where the caret is.
    app.ui.latin.caret_color = Some(Color(255, 255, 255, 255));
    app.ui.area.caret_color = Some(Color(255, 255, 255, 255));
    let (pw, ph) = ((aw * scale) as u32, (220.0 * scale) as u32);
    let mut h: Host<AreaPage> = Host::new(app, pw, ph);
    h.set_scale(scale);
    let ink = Patch::new()
        .font_size(16.0)
        .color(Color(0, 0, 0, 255))
        .background(Color(255, 255, 255, 255))
        .width(fulgurite::style::Length::FILL)
        .height(fulgurite::style::Length::Fixed(90.0));
    h.set_stylesheet(&[Rule::new(Selector::Id("latin"), ink), Rule::new(Selector::Id("area"), ink)]);
    let mut m = FontMetrics::with_scale(font.clone(), scale);
    h.pump_with(&mut m);
    let i = fulgurite::style::index_of_wid(<AreaUi as fulgurite::Widget>::SUB_TABLE, wid).expect("an area's id");
    let s = h.states[i];
    h.click(s.pos.x + s.pad.0 + 4.0, s.pos.y + s.pad.1 + 4.0);
    h.pump_with(&mut m);
    h.post(Event::Key { key: Key::End, down: true });
    h.post(Event::Key { key: Key::End, down: false });
    h.post(Event::Key { key: Key::PageDown, down: true });
    h.pump_with(&mut m);
    // Ctrl+End is not every widget's; the caret goes to the end by Down
    // and End, which a line it starts on can always take.
    for _ in 0..4 {
        h.post(Event::Key { key: Key::Down, down: true });
        h.post(Event::Key { key: Key::Down, down: false });
        h.post(Event::Key { key: Key::End, down: true });
        h.post(Event::Key { key: Key::End, down: false });
        h.pump_with(&mut m);
    }
    assert_eq!(h.input.focus.map(|f| f as usize), Some(i), "setup: the press did not focus {wid}");
    let (len, caret, line) = if wid == "latin" {
        (LATIN.len(), h.app.ui.latin.caret(), h.app.ui.latin.caret_line())
    } else {
        (MIXED_DOC.len(), h.app.ui.area.caret(), h.app.ui.area.caret_line())
    };
    assert_eq!(caret, len, "setup: {wid}: the caret did not reach the text's end");
    let r = h.caret_rect().expect("a caret rect");
    let end = r[0];
    for _ in 0.."dog".len() {
        h.post(Event::Key { key: Key::Left, down: true });
        h.post(Event::Key { key: Key::Left, down: false });
    }
    h.pump_with(&mut m);
    let caret = if wid == "latin" { h.app.ui.latin.caret() } else { h.app.ui.area.caret() };
    assert_eq!(caret, len - 3, "setup: {wid}: the caret is not before `dog`");
    let before_dog = h.caret_rect().expect("a caret rect")[0];

    let mut canvas = Canvas::with_font(pw, ph, font);
    canvas.clear(Color(255, 255, 255, 255));
    h.render(&mut canvas);
    // The end caret's row, inside the padded box: the border and the
    // other area are not this line's ink.
    // Its middle only, from x-height to baseline: the line above's
    // descenders hang into the top of the row.
    let rh = r[3] - r[1];
    let (y0, y1) = ((r[1] + 0.35 * rh) as u32, ((r[1] + 0.75 * rh) as u32).min(ph));
    let s = h.states[i];
    let (bx0, bx1) = (((s.pos.x + s.pad.0) * scale) as u32, ((s.pos.x + s.size.w - s.pad.2) * scale) as u32);
    let dark = |x: u32| {
        (bx0..bx1).contains(&x)
            && (y0..y1).any(|y| {
                let p = ((y * pw + x) * 4) as usize;
                let px = &canvas.pixels[p..p + 3];
                (px[0] as u32 + px[1] as u32 + px[2] as u32) < 3 * 230
            })
    };
    let cols: Vec<bool> = (0..pw).map(dark).collect();
    let ink_right = cols.iter().rposition(|&d| d).expect("the end caret's row painted no ink") as f32 + 1.0;
    // `dog`'s first column: walking left from the last ink, the first
    // blank run at least a space wide (a letter gap is one or two).
    let space = (4.0 * scale) as usize;
    let mut x = ink_right as usize - 1;
    let mut blank = 0;
    while x > 0 && blank < space {
        x -= 1;
        blank = if cols[x] { 0 } else { blank + 1 };
    }
    let dog_left = (x + blank + 1) as f32;
    LineInk { before_dog, end, dog_left, ink_right, line }
}

/// The four cases, each at scales 1 and 2: the Latin area and the mixed
/// one side by side in a wide window; the mixed one at 360 px, where
/// `LATIN` does not fit under either mode, so it is painted on two rows
/// and the end caret must be on the second (its line 2, after the Hebrew
/// line); and at 380 px, where `LATIN`'s pen (365 px) fits and its ceiled
/// advances do not.
///
/// **At 380 px the two modes differ, by M104/T104.14's rule.** Under
/// `Basic` the area's text is one fontdue run with a hard break, a
/// multi-line run, which keeps the ceiled rule: `LATIN` wraps (line 2).
/// Under `Complex` paint lays each line out as a run of its own, and a
/// one-line run fits by its pen: one row (line 1). Before T104.14 the
/// shaper's caret model fitted it there while fontdue painted two rows,
/// which is why this case was chosen; within each mode the caret and the
/// paint now agree.
fn caret_on_glyphs(font: &FontStack, mode: &str) -> Vec<String> {
    let mut off = Vec::new();
    for scale in [1.0f32, 2.0] {
        let fits_by_pen = if mode == "Complex" { 1 } else { 2 };
        for (wid, w, want_line) in [("latin", 480.0, 0 as fulgurite::LineIx), ("area", 480.0, 1), ("area", 360.0, 2), ("area", 380.0, fits_by_pen)] {
            let l = line_ink(font, scale, wid, w);
            let d_dog = l.before_dog - l.dog_left;
            let d_end = l.end - l.ink_right;
            println!(
                "{mode} {wid} {w} px, scale {scale}: end caret on line {} (want {want_line}); caret before `dog` {:.2}, \
                 its ink from {:.2}: d {d_dog:.2}; end caret {:.2}, the row's ink to {:.2}: d {d_end:.2} \
                 (bounds: -{b:.2}..=0 and -{b:.2}..={b:.2} physical px)",
                l.line, l.before_dog, l.dog_left, l.end, l.ink_right, b = 2.0 * scale
            );
            let case = format!("{mode} {wid} {w} px at {scale}");
            if l.line != want_line {
                off.push(format!("{case}: end caret on line {}, want {want_line}", l.line));
            }
            if !(-2.0 * scale..=0.0).contains(&d_dog) {
                off.push(format!("{case}: before `dog` {d_dog:.2} px"));
            }
            if d_end.abs() > 2.0 * scale {
                off.push(format!("{case}: end {d_end:.2} px"));
            }
        }
    }
    off
}

/// **The caret sits on the painted glyphs** — M91/T91.28
/// (R-shell-text-2, R-shell-text-4). `the_ime_area_is_the_painted_caret`
/// holds the reported caret to the painted *caret*, which both come from
/// one cluster, so it could not see a cluster that disagrees with the
/// *glyphs* — and it ran Basic only, on a `from_bytes` stack that never
/// reaches the shaper. Here the reference is the glyphs' ink: before
/// `dog`, the caret is at most a bearing left of the `d`'s first column;
/// at the line's end, within a bearing of the last ink column.
#[test]
fn the_caret_sits_on_the_painted_glyphs_basic() {
    let font = FontStack::from_static(pinned::bytes(), None).expect("the pinned face parses");
    let off = caret_on_glyphs(&font, "Basic");
    assert!(off.is_empty(), "the caret is not on the painted glyphs: {off:?}");
}

/// The same under `Shaping::Complex`: the document needs the shaper (its
/// first line has a Hebrew word), its second line does not, and paint
/// decides per line.
#[cfg(feature = "shaping")]
#[test]
fn the_caret_sits_on_the_painted_glyphs_complex() {
    let font = FontStack::from_static(pinned::bytes(), None)
        .expect("the pinned face parses")
        .with_shaping(fulgurite_shell::fonts::Shaping::Complex);
    let off = caret_on_glyphs(&font, "Complex");
    assert!(off.is_empty(), "the caret is not on the painted glyphs: {off:?}");
}

/// **Every Basic caret is a pen position inside the measured box** —
/// M91/T91.28 (R-shell-text-4). `shape_into` reported a cluster at
/// fontdue's glyph `x`, which is the *ink* origin (the pen plus the left
/// bearing, floored), and the end at that plus the unrounded advance,
/// while the box is the pen rebuilt by `ceil(advance)` (`extent_by`). So
/// a caret could sit a bearing inside a glyph, the first `j`'s caret left
/// of the box, and the end caret past the box's right edge. The caret is
/// the pen: 0 before the first glyph, the box's pen width after the last.
#[test]
fn every_basic_caret_is_a_pen_inside_its_box() {
    use fulgurite::cx::{Cluster, GlyphSink};
    use fulgurite::TextMeasure;
    struct Clusters(Vec<Cluster>);
    impl GlyphSink for Clusters {
        fn cluster(&mut self, c: Cluster) {
            self.0.push(c);
        }
    }
    let font = FontStack::from_static(pinned::bytes(), None).expect("the pinned face parses");
    let corpus = ["Wall", "jjj", "fff", "x y", "AVAVAV", "the quick brown fox jumps over the lazy dog", "quay j\nWall"];
    let mut off = Vec::new();
    let mut cases = 0;
    for scale in [1.0f32, 1.25, 2.0] {
        let mut m = FontMetrics::with_scale(font.clone(), scale);
        for t in corpus {
            let mut c = Clusters(Vec::new());
            let size = m.shape(t, 16.0, 400.0, f32::INFINITY, &mut c);
            assert_eq!(c.0.len(), t.chars().count() + 1, "setup: {t:?} reported {} clusters", c.0.len());
            let lo = c.0.iter().map(|c| c.x).fold(f32::INFINITY, f32::min);
            let hi = c.0.iter().map(|c| c.x).fold(f32::NEG_INFINITY, f32::max);
            let first = c.0[0].x;
            println!(
                "{t:?} at {scale}: carets {lo:.2}..={hi:.2}, first {first:.2}, box w {:.2} (bound: 0 ..= w, first 0)",
                size.w
            );
            cases += 1;
            if lo < 0.0 || hi > size.w || first != 0.0 {
                off.push(format!("{t:?} at {scale}: {lo:.2}..={hi:.2} in w {:.2}, first {first:.2}", size.w));
            }
        }
    }
    println!("{} of {cases} cases off", off.len());
    assert!(off.is_empty(), "a Basic caret is outside its measured box or not at the pen: {off:?}");
}

/// **A `TextArea` shapes at its own width, not its offer** — M91/T91.82
/// (R-close-4). `line_ink` above sizes the *window* rather than the area
/// to stay clear of this: a `Fixed` width narrower than the offer was not
/// the width the area shaped at, so the paragraph was wrapped (or not)
/// at the offer and painted, cut at its own box, at the fixed width.
///
/// `LATIN` in a 400 px window, the area `Fixed(200)`: it fits on one line
/// at the offer and wraps at 200. The quantities are the end caret's
/// right edge against the area's box, and the painted rows of ink against
/// the lines the clusters say the text has, under both strategies.
fn fixed_width_area<I: fulgurite::invalidate::Invalidation>(font: &FontStack) -> (f32, f32, fulgurite::LineIx, usize, f32) {
    let mut app = AreaPage::default();
    app.ui.latin = TextArea::new(LATIN);
    app.ui.latin.caret_color = Some(Color(255, 255, 255, 255));
    let (pw, ph) = (400u32, 220u32);
    let mut h: Host<AreaPage, fulgurite::Incremental, I> = Host::new(app, pw, ph);
    let ink = Patch::new()
        .font_size(16.0)
        .color(Color(0, 0, 0, 255))
        .background(Color(255, 255, 255, 255))
        .width(fulgurite::style::Length::Fixed(200.0))
        .height(fulgurite::style::Length::Fixed(90.0));
    h.set_stylesheet(&[Rule::new(Selector::Id("latin"), ink)]);
    let mut m = FontMetrics::new(font.clone());
    h.pump_with(&mut m);
    let i = fulgurite::style::index_of_wid(<AreaUi as fulgurite::Widget>::SUB_TABLE, "latin").expect("the area's id");
    let s = h.states[i];
    assert_eq!(s.size.w, 200.0, "setup: the area is not 200 px wide");
    h.click(s.pos.x + s.pad.0 + 4.0, s.pos.y + s.pad.1 + 4.0);
    h.pump_with(&mut m);
    assert_eq!(h.input.focus.map(|f| f as usize), Some(i), "setup: the press did not focus the area");
    for _ in 0..4 {
        h.post(Event::Key { key: Key::Down, down: true });
        h.post(Event::Key { key: Key::Down, down: false });
        h.post(Event::Key { key: Key::End, down: true });
        h.post(Event::Key { key: Key::End, down: false });
        h.pump_with(&mut m);
    }
    assert_eq!(h.app.ui.latin.caret(), LATIN.len(), "setup: the caret did not reach the text's end");
    let r = h.caret_rect().expect("a caret rect");
    let line = h.app.ui.latin.caret_line();
    let mut canvas = Canvas::with_font(pw, ph, font);
    canvas.clear(Color(255, 255, 255, 255));
    h.render(&mut canvas);
    // Rows of ink inside the padded box, grouped into lines by the blank
    // rows between them.
    let (bx0, bx1) = ((s.pos.x + s.pad.0) as u32, (s.pos.x + s.size.w - s.pad.2) as u32);
    let (by0, by1) = ((s.pos.y + s.pad.1) as u32, (s.pos.y + s.size.h - s.pad.3) as u32);
    let inked = |y: u32| {
        (bx0..bx1).any(|x| {
            let p = ((y * pw + x) * 4) as usize;
            let px = &canvas.pixels[p..p + 3];
            (px[0] as u32 + px[1] as u32 + px[2] as u32) < 3 * 200
        })
    };
    let mut painted = 0;
    let mut was = false;
    for y in by0..by1 {
        let now = inked(y);
        if now && !was {
            painted += 1;
        }
        was = now;
    }
    (r[2], s.pos.x + s.size.w, line, painted, s.size.w)
}

#[test]
fn a_fixed_width_area_wraps_at_its_own_width() {
    let font = FontStack::from_static(pinned::bytes(), None).expect("the pinned face parses");
    let mut off = Vec::new();
    for (name, (caret_right, box_right, line, painted, w)) in [
        ("Boundaries", fixed_width_area::<fulgurite::invalidate::Boundaries<256>>(&font)),
        ("Everything", fixed_width_area::<fulgurite::invalidate::Everything>(&font)),
    ] {
        println!(
            "{name}: a {w} px area in a 400 px offer: end caret's right edge {caret_right:.1} against the box's {box_right:.1}; \
             the clusters' last line {line}, painted lines {painted} (want {})",
            line + 1
        );
        if caret_right > box_right {
            off.push(format!("{name}: the end caret is at {caret_right:.1}, past the box's right edge {box_right:.1}"));
        }
        if painted != line as usize + 1 {
            off.push(format!("{name}: {painted} painted line(s) against the clusters' {}", line + 1));
        }
        if line == 0 {
            off.push(format!("{name}: `LATIN` did not wrap in a {w} px area"));
        }
    }
    assert!(off.is_empty(), "a Fixed-width TextArea is not shaped at its width: {off:?}");
}
