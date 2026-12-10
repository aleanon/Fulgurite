//! **A wrapped bidi line's carets sit on its glyphs** — M100/T100.1
//! (`docs/plan-review-fixes-fc924cb5.md`, R-o-widgets-text-1, Q8 (a)).
//!
//! A `TextArea` under `Shaping::Complex` shapes its whole document once:
//! its clusters (the caret, `caret_rect`, the selection, a click, Up and
//! Down) take each paragraph's base direction from the paragraph's first
//! strong character. Paint hands each visual line to the renderer as its
//! own run, and the renderer shaped that line alone, taking the base
//! direction from **the line's** first strong character. So an English
//! paragraph wrapping onto a line that starts with a Hebrew word painted
//! that line right to left while its carets stayed left to right: R9 read
//! 115.4 px between them.
//!
//! **The oracle is the raster** (PR-S-3): the area is rendered through the
//! shell's `Canvas` with a recording `TextPaint` that places each run as
//! the canvas's own painter does (`FontStack::place_run_into`) and logs
//! the clusters its glyphs were placed from (`ShapeScratch::shaped_run`).
//! Every grapheme start on a shaped line is compared: `caret_rect`'s x
//! against the painted cluster's, and a press a quarter of the way into
//! the painted glyph from its leading edge must land on that grapheme's own
//! byte. Bound 1 px, printed with the largest difference, its string,
//! width and line.
//!
//! The sweep: R9's wrapdir probe's strings at widths 60 to 180, plus the two
//! residual strings Q8 (a) names — a neutral at a line edge and an isolate
//! left open across a break. Those are resolved against the line alone by
//! paint and against the paragraph by the clusters, so they are **held to
//! today's reading** (`RESIDUAL`), not to the bound: the limit
//! `docs/results-text.md`'s bidi section records.
//!
//! **The family** (rule 22, enumerated by the program): every kind in
//! `Ui` paints one paragraph at a narrow width, and the kinds that paint it
//! as more than one run and answer a caret are the members; printed, floor
//! `TextArea`. A `Label` or a `Selectable` paints a paragraph as one run,
//! which is shaped whole by paint and the measurer alike.
//!
//! Two stacks: the pinned face (DejaVu Sans, which has Hebrew), and the
//! system's Noto Sans with Noto Sans Hebrew, skipped unless
//! `FULGURITE_REQUIRE_FONTS=1` says the machine must have it (rule 21).
#![cfg(all(feature = "shaping", feature = "fonts"))]

use std::sync::{Arc, Mutex};

use fulgurite::display::{Color, DisplayList, Renderer, Scene};
use fulgurite::invalidate::Boundaries;
use fulgurite::retain::Incremental;
use fulgurite::style::{Length, Patch, Rule, Selector, TextLook};
use fulgurite::text::{GlyphKey, Placement, TextPaint};
use fulgurite::{App as DeriveApp, Size, StaticTree};
use fulgurite_shell::fonts::Shaping;
use fulgurite_shell::software::Canvas;
use fulgurite_shell::text::{needs_shaping, FontMetrics, FontStack, ShapeScratch};
use fulgurite_shell::Host;
use fulgurite_widgets::prelude::*;
use fulgurite_widgets::Selectable;

#[path = "fonts/pinned.rs"]
mod pinned;

const PX: f32 = 16.0;
const W: u32 = 400;
const H: u32 = 400;
/// The largest caret-to-glyph difference allowed, px.
const BOUND: f32 = 1.0;

/// R9's three strings (`wrapdir.rs`).
/// Then a right-to-left paragraph whose last lines are Latin, which `reline`
/// lays out again alone (so the paragraph's direction is read before it),
/// and two paragraphs of opposite directions.
const SWEEP: [&str; 5] = [
    "hello world \u{5e9}\u{5dc}\u{5d5}\u{5dd} \u{5e2}\u{5d5}\u{5dc}\u{5dd} more text here",
    "\u{5e9}\u{5dc}\u{5d5}\u{5dd} \u{5e2}\u{5d5}\u{5dc}\u{5dd} abc def \u{5e9}\u{5dc}\u{5d5}\u{5dd}",
    "Call me at 555 \u{5e9}\u{5dc}\u{5d5}\u{5dd} world",
    "\u{5e9}\u{5dc}\u{5d5}\u{5dd} abc \u{5e2}\u{5d5}\u{5dc}\u{5dd} def ghi jkl mno",
    "abc \u{5e9}\u{5dc}\u{5d5}\u{5dd} def\n\u{5e2}\u{5d5}\u{5dc}\u{5dd} ghi \u{5e9}\u{5dc}\u{5d5}\u{5dd} jkl",
];
/// Q8 (a)'s residual: a neutral at a line edge (wrapped before `(`), and
/// an isolate (RLI) left open across a break.
const RESIDUAL: [&str; 2] = [
    "abc \u{5e9}\u{5dc}\u{5d5}\u{5dd} (\u{5e2}\u{5d5}\u{5dc}\u{5dd}) abc",
    "abc \u{2067}\u{5e9}\u{5dc}\u{5d5}\u{5dd} def \u{5e2}\u{5d5}\u{5dc}\u{5dd} ghi",
];
const WIDTHS: [f32; 5] = [60.0, 90.0, 120.0, 150.0, 180.0];

#[derive(StaticTree, Default)]
#[widget(column, spacing = 8.0)]
struct Ui {
    #[widget_id("area")]
    area: TextArea<String>,
    #[widget_id("label")]
    label: Label<String>,
    #[widget_id("sel")]
    sel: Selectable<String>,
}

#[derive(DeriveApp, Default)]
struct Page {
    #[tree]
    ui: Ui,
}

type Hst = Host<Page, Incremental, Boundaries<256>>;

fn index(wid: &str) -> usize {
    fulgurite::style::index_of_wid(<Ui as fulgurite::Widget>::SUB_TABLE, wid).expect(wid)
}

/// One run the canvas asked its painter to place.
#[derive(Clone, Debug)]
struct Placed {
    text: String,
    /// The look it was placed with: a cached run is placed once per text
    /// and look, so the two find the one a `Cmd::Text` was painted from.
    look: TextLook,
    /// Whether the shaper placed it (else fontdue did, and its clusters
    /// are not the shaper's).
    shaped: bool,
    /// The clusters its glyphs were placed from: (byte, x, line, rtl).
    clusters: Vec<(u32, f32, u32, bool)>,
}

/// The canvas's own placement, logged.
struct Recorder {
    stack: FontStack,
    scratch: ShapeScratch,
    log: Arc<Mutex<Vec<Placed>>>,
}

impl TextPaint for Recorder {
    fn place(&mut self, text: &str, px: f32, weight: f32, line_height: u8, look: TextLook, max_w: f32) -> (&[Placement], Size) {
        let size = self.stack.place_run_into(&mut self.scratch, text, px, weight, line_height, look, max_w);
        let shaped = needs_shaping(text);
        let clusters = if shaped {
            self.scratch.shaped_run().clusters.iter().map(|c| (c.byte, c.x, fulgurite::cx::line_u32(c.line), c.rtl)).collect()
        } else {
            Vec::new()
        };
        self.log.lock().unwrap().push(Placed { text: text.to_owned(), look, shaped, clusters });
        (self.scratch.placed(), size)
    }
    fn coverage(&self, key: GlyphKey, f: &mut dyn FnMut(u32, u32, &[u8])) {
        if let Some((w, h, cov)) = self.stack.rasterize(key) {
            f(w, h, &cov);
        }
    }
    fn generation(&self) -> u32 {
        0xB1D1
    }
}

fn pinned_stack() -> FontStack {
    FontStack::from_static(pinned::bytes(), None).expect("the pinned face parses").with_shaping(Shaping::Complex)
}

const NOTO: &str = "/usr/share/fonts/truetype/noto/NotoSans-Regular.ttf";
const NOTO_HEBREW: &str = "/usr/share/fonts/truetype/noto/NotoSansHebrew-Regular.ttf";

fn system_stack() -> Option<FontStack> {
    let required = std::env::var("FULGURITE_REQUIRE_FONTS").as_deref() == Ok("1");
    let have = std::path::Path::new(NOTO).exists() && std::path::Path::new(NOTO_HEBREW).exists();
    if !have {
        assert!(!required, "FULGURITE_REQUIRE_FONTS=1 but Noto Sans or Noto Sans Hebrew is missing");
        println!("bidi-wrap-carets: the system's Noto Sans stack is missing; skipped");
        return None;
    }
    Some(FontStack::from_files(NOTO, None).expect("Noto Sans parses").with_fallbacks(&[(NOTO_HEBREW, 0)]).with_shaping(Shaping::Complex))
}

fn host(stack: &FontStack, text: &str, width: f32) -> (Hst, FontMetrics) {
    let mut a = Page::default();
    a.ui.area = TextArea::new(text);
    a.ui.label.set(text.to_owned());
    a.ui.sel.label.set(text.to_owned());
    let mut h: Hst = Host::new(a, W, H);
    let ink = Patch::new()
        .font_size(PX)
        .color(Color(0, 0, 0, 255))
        .background(Color(255, 255, 255, 255))
        .width(Length::Fixed(width));
    h.set_stylesheet(&[
        Rule::new(Selector::Id("area"), ink.height(Length::Fixed(120.0))),
        Rule::new(Selector::Id("label"), ink),
        Rule::new(Selector::Id("sel"), ink),
    ]);
    let mut m = FontMetrics::new(stack.clone());
    h.pump_with(&mut m);
    h.pump_with(&mut m);
    (h, m)
}

/// Render `h`'s frame through a recording canvas; the runs each node's
/// paint handed the renderer, by node, with what the canvas placed.
fn render(h: &Hst, stack: &FontStack) -> (DisplayList, Vec<Placed>) {
    let log = Arc::new(Mutex::new(Vec::new()));
    let rec = Recorder { stack: stack.clone(), scratch: ShapeScratch::new(), log: log.clone() };
    let mut list = DisplayList::new();
    fulgurite::widget::Node::paint(&h.app.ui, &h.states, 0, &mut list);
    let mut canvas = Canvas::with_painter(W, H, Box::new(rec));
    canvas.clear(Color(255, 255, 255, 255));
    canvas.render_scene(Scene::whole(&list, W, H));
    let placed = log.lock().unwrap().clone();
    (list, placed)
}

/// The `Cmd::Text` runs inside node `i`'s box, in paint order.
fn runs_in(list: &DisplayList, h: &Hst, i: usize) -> Vec<([f32; 4], String, TextLook)> {
    let s = h.states[i];
    let (x0, y0, x1, y1) = (s.pos.x, s.pos.y, s.pos.x + s.size.w, s.pos.y + s.size.h);
    list.cmds
        .iter()
        .filter_map(|c| match c {
            fulgurite::display::Cmd::Text { rect, text, look, .. } => Some((*rect, list.str_of(*text).to_owned(), *look)),
            _ => None,
        })
        .filter(|(r, _, _)| r[0] >= x0 - 0.5 && r[1] >= y0 - 0.5 && r[0] < x1 && r[1] < y1)
        .collect()
}

/// Put the area's caret at byte `b`; whether it got there.
fn caret_to(area: &mut TextArea<String>, b: usize) -> bool {
    while area.move_left() {}
    while area.caret() < b && area.move_right() {}
    area.caret() == b
}

/// The largest difference over one string at one width, and the line it
/// was on; `None` when the area painted no shaped line.
struct Reading {
    worst: f32,
    at: String,
    judged: usize,
    hits_wrong: Vec<String>,
}

fn sweep_one(stack: &FontStack, text: &str, width: f32) -> Reading {
    let (mut h, mut m) = host(stack, text, width);
    let ai = index("area");
    let (list, placed) = render(&h, stack);
    let runs = runs_in(&list, &h, ai);
    let s = h.states[ai];
    let left = s.pos.x + s.pad.0;
    let mut r = Reading { worst: 0.0, at: String::new(), judged: 0, hits_wrong: Vec::new() };
    let mut from = 0usize;
    for (rect, line, look) in &runs {
        let at = from + text[from..].find(line.as_str()).expect("a painted line is the area's text");
        from = at + line.len();
        let Some(p) = placed.iter().find(|p| &p.text == line && p.look == *look) else { panic!("setup: the canvas did not place {line:?}") };
        if !p.shaped {
            continue;
        }
        let trimmed = line.trim_end().len();
        let count = |b: u32| p.clusters.iter().filter(|c| c.0 == b).count();
        for (k, ch) in line.char_indices() {
            if k >= trimmed || count(k as u32) != 1 || fulgurite::text::default_ignorable(ch) {
                continue;
            }
            let (_, px_x, _, _) = *p.clusters.iter().find(|c| c.0 == k as u32).unwrap();
            let painted = rect[0] + px_x - left;
            if painted > s.size.w - s.pad.0 - s.pad.2 - 2.0 {
                continue;
            }
            let b = at + k;
            if !caret_to(&mut h.app.ui.area, b) {
                continue;
            }
            let cr = fulgurite::widget::Node::caret_rect(&h.app.ui.area, &h.states, ai).expect("a caret");
            let caret = cr[0] - left;
            r.judged += 1;
            let d = (caret - painted).abs();
            if d > r.worst {
                r.worst = d;
                r.at = format!("byte {b} {:?} on line {line:?}: caret {caret:.1}, painted {painted:.1}", &text[b..]);
            }
            // The press: a quarter of the way into the glyph from its
            // leading edge (the right one when it runs right to left), so
            // the nearest leading edge is its own: the middle is a tie with
            // the next one, which the hit test may take either way.
            let (_, _, cl_line, cl_rtl) = *p.clusters.iter().find(|c| c.0 == k as u32).unwrap();
            let same = p.clusters.iter().filter(|c| c.2 == cl_line).map(|c| c.1);
            let other = if cl_rtl {
                same.filter(|&x| x < px_x - 0.5).fold(f32::NEG_INFINITY, f32::max)
            } else {
                same.filter(|&x| x > px_x + 0.5).fold(f32::INFINITY, f32::min)
            };
            if !other.is_finite() {
                continue;
            }
            let at_x = px_x + (other - px_x) / 4.0;
            let y = (cr[1] + cr[3]) / 2.0;
            h.click(rect[0] + at_x, y);
            h.pump_with(&mut m);
            let got = h.app.ui.area.caret();
            if got != b {
                r.hits_wrong.push(format!("press at {:.1} on {:?} (width {width}) landed at byte {got}, not {b}", rect[0] + at_x, &text[b..]));
            }
        }
    }
    r
}

/// The family: which kinds paint one paragraph as more than one run and
/// answer a caret.
fn family(stack: &FontStack) -> Vec<&'static str> {
    let text = SWEEP[0];
    let (h, _m) = host(stack, text, 90.0);
    let (list, _) = render(&h, stack);
    let mut members = Vec::new();
    for wid in ["area", "label", "sel"] {
        let i = index(wid);
        let n = runs_in(&list, &h, i).len();
        let caret = fulgurite::widget::Node::caret_rect(fulgurite::widget::Node::node(&h.app.ui, i), &h.states, i).is_some();
        println!("bidi-wrap-carets: family: #{wid}: {n} runs for one paragraph at 90 px, caret {caret}");
        if n > 1 && caret {
            members.push(wid);
        }
    }
    members
}

/// Q8 (a)'s residual as read at T100.1, px, per stack: the largest
/// caret-to-glyph difference over `WIDTHS` for each `RESIDUAL` string. A
/// neutral at a line's edge, or an isolate left open across a break, is
/// resolved by paint against the line alone and by the clusters against
/// the paragraph (`docs/results-text.md`, the bidi section). Held to
/// within 0.5 px, so a change either way is seen and re-recorded.
fn residual(name: &str) -> [f32; 2] {
    match name {
        "pinned" => [46.6, 39.2],
        _ => [43.2, 37.8],
    }
}

fn run(stack: &FontStack, name: &str) {
    let members = family(stack);
    println!("bidi-wrap-carets: {name}: members {members:?} (floor: area)");
    assert!(members.contains(&"area"), "setup: the TextArea is not a member");
    let mut worst = (0.0f32, String::new());
    let mut judged = 0;
    let mut wrong = Vec::new();
    for text in SWEEP {
        for w in WIDTHS {
            let r = sweep_one(stack, text, w);
            judged += r.judged;
            wrong.extend(r.hits_wrong);
            if r.worst > worst.0 {
                worst = (r.worst, format!("{w} px: {}", r.at));
            }
        }
    }
    println!("bidi-wrap-carets: {name}: {judged} graphemes judged, largest difference {:.1} px (bound {BOUND}) at {}", worst.0, worst.1);
    println!("bidi-wrap-carets: {name}: {} presses off their glyph", wrong.len());
    for w in wrong.iter().take(5) {
        println!("    {w}");
    }
    assert!(judged > 50, "setup: only {judged} graphemes judged");
    assert!(worst.0 <= BOUND, "{name}: a caret is {:.1} px from its glyph (bound {BOUND}) at {}", worst.0, worst.1);
    assert!(wrong.is_empty(), "{name}: {} presses landed off their glyph: {:?}", wrong.len(), &wrong[..wrong.len().min(3)]);
    for (text, want) in RESIDUAL.into_iter().zip(residual(name)) {
        let mut res = 0.0f32;
        for w in WIDTHS {
            res = res.max(sweep_one(stack, text, w).worst);
        }
        println!("bidi-wrap-carets: {name}: residual {text:?}: largest difference {res:.1} px, recorded {want} (Q8 (a)'s limit)");
        assert!((res - want).abs() <= 0.5, "{name}: the residual {text:?} reads {res:.1} px, recorded {want}: re-record it");
    }
}

#[test]
fn a_wrapped_bidi_lines_carets_sit_on_its_glyphs_pinned() {
    run(&pinned_stack(), "pinned");
}

#[test]
fn a_wrapped_bidi_lines_carets_sit_on_its_glyphs_system() {
    if let Some(s) = system_stack() {
        run(&s, "system");
    }
}
