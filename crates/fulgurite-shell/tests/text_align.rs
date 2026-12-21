//! **`text-align`, placed per line and painted** — M63/T63.3
//! (`docs/plan-style-capabilities.md`).
//!
//! A `Label`'s alignment (`Style::text_flow`) reaches the renderer on `Cmd::Text`,
//! and the placer (`FontStack::place_run_into`, through
//! `fulgurite::text::LineAligner`) moves each line by the room its ink
//! leaves. These drive a real `Label` in a `Host`, with the pinned face,
//! and read the software canvas back. Each gate prints its quantity beside
//! its bound, and measures the ink itself: `scripts/ui_check.py centring`
//! is ±2 px, too loose to see an alignment one pixel off.
//!
//! - **Per line, centred within ±0.5 px**: three lines of different widths
//!   in a 160 px box, each line's ink centre against the content box's, at
//!   scales 1 and 2, on fontdue's path and the shaper's; `End` puts each
//!   line's right ink edge within a pixel of the box's right.
//! - **The kept runs key on it**: a canvas that drew the `Start` frame and
//!   then the restyled `Center` one paints what a fresh canvas paints, and
//!   the restyle re-measures nothing (the memo's key holds no alignment,
//!   because the box does not depend on it).
#![cfg(feature = "fonts")]

use fulgurite::display::Color;
use fulgurite::style::{Edges, Length, Patch, Rule, Selector, TextAlign};
use fulgurite::{App as DeriveApp, StaticTree, TextMeasure};
use fulgurite_shell::software::Canvas;
use fulgurite_shell::text::{FontMetrics, FontStack};
use fulgurite_shell::Host;
use fulgurite_widgets::ops::Label;

#[path = "fonts/pinned.rs"]
mod pinned;

/// Three lines whose widths differ by more than the ±0.5 px the gate
/// allows many times over, so a block centred as one would put its short
/// lines visibly off their own centre.
const LINES: &str = "Hi\nHello there\nOK go";
const BOX_W: f32 = 160.0;
const PAD: f32 = 4.0;
const INK: Color = Color(0, 0, 0, 255);

fn stack() -> FontStack {
    FontStack::from_bytes(pinned::bytes(), None).expect("the pinned face parses")
}

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct Ui {
    #[widget_id("t")]
    t: Label<String>,
}

#[derive(DeriveApp, Default)]
struct App {
    #[tree]
    ui: Ui,
}

fn t_index() -> usize {
    fulgurite::style::index_of_wid(<Ui as fulgurite::Widget>::SUB_TABLE, "t").expect("#t")
}

fn sheet(align: TextAlign) -> [Rule; 1] {
    [Rule::new(
        Selector::Id("t"),
        Patch::new().width(Length::Fixed(BOX_W)).padding(Edges::all(PAD)).color(INK).text_align(align),
    )]
}

fn host(font: &FontStack, align: TextAlign, scale: f32) -> (Host<App>, FontMetrics, (u32, u32)) {
    host_of(font, LINES, align, scale)
}

fn host_of(font: &FontStack, text: &str, align: TextAlign, scale: f32) -> (Host<App>, FontMetrics, (u32, u32)) {
    let (w, h) = ((200.0 * scale).round() as u32, (120.0 * scale).round() as u32);
    let mut a = App::default();
    a.ui.t.set(text.to_owned());
    let mut host: Host<App> = Host::new(a, w, h);
    host.set_scale(scale);
    host.set_stylesheet(&sheet(align));
    let mut m = FontMetrics::with_scale(font.clone(), scale);
    host.pump_with(&mut m);
    (host, m, (w, h))
}

fn paint(host: &Host<App>, canvas: &mut Canvas) {
    canvas.clear(Color(255, 255, 255, 255));
    host.render(canvas);
}

/// Each band of inked rows inside the label, top to bottom: its rows and
/// the columns its ink spans, `[x0, x1)`, in physical px.
fn bands(c: &Canvas, x0: u32, x1: u32) -> Vec<((u32, u32), (u32, u32))> {
    let inked = |x: u32, y: u32| {
        let i = ((y * c.width + x) * 4) as usize;
        c.pixels[i..i + 3].iter().any(|&v| v != 255)
    };
    let mut out = Vec::new();
    let mut open: Option<(u32, u32, u32)> = None;
    for y in 0..c.height {
        let row: Vec<u32> = (x0..x1.min(c.width)).filter(|&x| inked(x, y)).collect();
        match (row.first(), row.last(), open) {
            (Some(&l), Some(&r), None) => open = Some((y, l, r + 1)),
            (Some(&l), Some(&r), Some((y0, a, b))) => open = Some((y0, a.min(l), b.max(r + 1))),
            (None, _, Some((y0, a, b))) => {
                out.push(((y0, y), (a, b)));
                open = None;
            }
            _ => {}
        }
    }
    if let Some((y0, a, b)) = open {
        out.push(((y0, c.height), (a, b)));
    }
    out
}

/// The label's content box, `[left, right)`, in physical px.
fn content_x(host: &Host<App>, scale: f32) -> (f32, f32) {
    let st = host.states[t_index()];
    ((st.pos.x + st.pad.0) * scale, (st.pos.x + st.size.w - st.pad.2) * scale)
}

/// **Each line is aligned by its own ink, within ±0.5 px** — the gate the
/// plan wrote for T63.3, measured here and not by `ui_check.py`.
///
/// *Injections:* the placer aligning the run as one block (each line moved
/// by the widest line's shift): "line 0 of Center @ 1: ink centre 98.0
/// against the box's 80.0"; the `Label` handing `Start` to `text_spaced`:
/// the same, every line; the canvas dropping the byte before the placer:
/// the same.
#[test]
fn each_line_is_aligned_by_its_own_ink() {
    each_line_aligned(&stack(), LINES);
}

/// **The same under `Complex`** — the shaped path places a run through
/// `fulgurite-text`'s shaper and aligns it by the same rule. `LINES` with
/// a zero-width joiner on its first line, so the run needs the shaper
/// (`needs_shaping`; plain Latin takes fontdue's path under `Complex`); the
/// joiner inks nothing and takes no width.
///
/// *Injection:* the shaped branch without its `LineAligner`: "line 0 of
/// Center @ 1: ink centre 12 against the box's 80".
#[cfg(feature = "shaping")]
#[test]
fn a_shaped_run_is_aligned_by_the_same_rule() {
    use fulgurite_shell::fonts::Shaping;
    use fulgurite_shell::text::text_counters;
    let font = FontStack::from_static(pinned::bytes(), None).expect("parses").with_shaping(Shaping::Complex);
    let before = text_counters().complex;
    each_line_aligned(&font, "Hi\u{200d}\nHello there\nOK go");
    let shaped = text_counters().complex - before;
    println!("setup: {shaped} run(s) took the shaper (must be > 0)");
    assert!(shaped > 0, "setup: no run took the shaped path, so this tested fontdue's again");
}

fn each_line_aligned(font: &FontStack, text: &str) {
    for scale in [1.0f32, 2.0] {
        let mut widths = Vec::new();
        for align in [TextAlign::Start, TextAlign::Center, TextAlign::End] {
            let (host, _, (w, h)) = host_of(font, text, align, scale);
            let mut canvas = Canvas::with_font(w, h, font);
            paint(&host, &mut canvas);
            let (l, r) = content_x(&host, scale);
            let bs = bands(&canvas, l.floor() as u32, r.ceil() as u32);
            println!("{align:?} @ {scale}: content box x {l}..{r}; ink bands {bs:?}");
            assert_eq!(bs.len(), 3, "setup: {align:?} @ {scale} painted {} line(s) of ink, not 3", bs.len());
            for (k, (_, (a, b))) in bs.iter().enumerate() {
                let (a, b) = (*a as f32, *b as f32);
                match align {
                    TextAlign::Start => widths.push(b - a),
                    TextAlign::Center => {
                        let (ink, want) = ((a + b) / 2.0, (l + r) / 2.0);
                        println!("  line {k}: ink centre {ink} against the box's {want}, off {:+} (bound ±0.5)", ink - want);
                        assert!(
                            (ink - want).abs() <= 0.5,
                            "line {k} of Center @ {scale}: ink centre {ink} against the box's {want}"
                        );
                    }
                    TextAlign::End => {
                        // Within a pixel: the shift is whole and rounds down,
                        // and a shaped glyph's ink sits at a third of a pixel
                        // inside its wider bitmap (`text::pen_of`).
                        println!("  line {k}: ink ends at {b}, the box at {r}, {} px short (bound 0..=1)", r - b);
                        assert!((0.0..=1.0).contains(&(r - b)), "line {k} of End @ {scale}: ink ends at {b}, the box at {r}");
                    }
                }
                assert!(a >= l.floor() && b <= r.ceil(), "line {k} of {align:?} @ {scale} left its box: {a}..{b} in {l}..{r}");
            }
        }
        // Setup: the lines differ, so aligning the block is not aligning
        // each line.
        let (lo, hi) = widths.iter().fold((f32::MAX, 0.0f32), |(lo, hi), w| (lo.min(*w), hi.max(*w)));
        println!("@ {scale}: line ink widths {widths:?} (setup: they differ by more than 4 px)");
        assert!(hi - lo > 4.0 * scale, "setup: the lines are {lo}..{hi} px wide, too alike to tell a block from its lines");
    }
}

/// **A restyled alignment repaints where a fresh canvas does, and
/// re-measures nothing.** The software canvas keeps every run's placements
/// across frames (M92/T92.15), keyed on what the placer was given; the
/// alignment moves the lines of a run whose text, size and width did not
/// change, so a key without it serves the `Start` frame's placements.
///
/// *Injection:* `RunStore::run` comparing and hashing without the
/// alignment: "the kept canvas differs from a fresh one in 1658 px" (scale
/// 1), every pixel the restyle moved. Without the hash's half only, the
/// lookup lands on another chain and the gate stays green, which is the
/// compare's redundancy and not a gap.
#[test]
fn a_restyled_alignment_repaints_where_a_fresh_canvas_does() {
    let font = stack();
    for scale in [1.0f32, 2.0] {
        let (mut host, mut m, (w, h)) = host(&font, TextAlign::Start, scale);
        let mut kept = Canvas::with_font(w, h, &font);
        paint(&host, &mut kept);
        let before = kept.pixels.clone();
        let i = t_index();
        let size = host.states[i].size;

        host.set_stylesheet(&sheet(TextAlign::Center));
        let warm = host.app.ui.t.measure_is_warm(host.states[i].constraints, &host.styles[i], scale, m.generation());
        host.pump_with(&mut m);
        paint(&host, &mut kept);
        let mut fresh = Canvas::with_font(w, h, &font);
        paint(&host, &mut fresh);

        // From the first frame to the fresh canvas's, so the setup holds
        // whatever the kept canvas did.
        let moved = before.chunks(4).zip(fresh.pixels.chunks(4)).filter(|(a, b)| a != b).count();
        let differ = kept.pixels.chunks(4).zip(fresh.pixels.chunks(4)).filter(|(a, b)| a != b).count();
        println!(
            "@ {scale}: Start -> Center moved {moved} px (setup: > 0); kept against fresh canvas: {differ} px differ (bound 0); \
             memo warm across the restyle: {warm}; box {:?} -> {:?}",
            size, host.states[i].size
        );
        assert!(moved > 0, "setup: the restyle moved no pixel, so the kept runs were never asked");
        assert_eq!(differ, 0, "the kept canvas differs from a fresh one in {differ} px");
        assert!(warm, "an alignment restyle left the text memo cold: the box does not depend on it");
        assert_eq!(size, host.states[i].size, "an alignment restyle moved the label's box");
    }
}

// ---------------------------------------------------------------------
// `Button` — M104/T104.3 (#1)
// ---------------------------------------------------------------------

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct ButtonUi {
    #[widget_id("b")]
    b: fulgurite_widgets::ops::Button<ButtonApp>,
}

#[derive(DeriveApp, Default)]
struct ButtonApp {
    #[tree]
    ui: ButtonUi,
}

const BUTTON_W: f32 = 180.0;

/// A button `BUTTON_W` wide with the label "Go", its type's padding, and
/// `align` from a sheet rule (`None`: no rule, the type's default).
fn button_host(font: &FontStack, align: Option<TextAlign>, scale: f32) -> (Host<ButtonApp>, (u32, u32)) {
    let (w, h) = ((200.0 * scale).round() as u32, (80.0 * scale).round() as u32);
    let mut a = ButtonApp::default();
    a.ui.b.label = "Go";
    a.ui.b.on_click = Some(|_, _| {});
    let mut host: Host<ButtonApp> = Host::new(a, w, h);
    host.set_scale(scale);
    let mut p = Patch::new().width(Length::Fixed(BUTTON_W)).color(INK).background(Color(255, 255, 255, 255));
    if let Some(align) = align {
        p = p.text_align(align);
    }
    host.set_stylesheet(&[Rule::new(Selector::Id("b"), p)]);
    let mut m = FontMetrics::with_scale(font.clone(), scale);
    host.pump_with(&mut m);
    (host, (w, h))
}

/// **A button places its label by `text-align`, as a label does** —
/// M104/T104.3, issue #1. `Start` puts the ink at the content box's left
/// (the box's left plus its padding), `End` its right edge at the content
/// box's right, and no rule leaves the label centred in the box, where it
/// has always been (`Button::type_defaults` says `Center`).
///
/// Red at the base, where every alignment centred: "Start @ 1: ink starts
/// at 78, the content box at 14".
///
/// *Injections:* `Button::paint` ignoring `text_look` (the base's one
/// centring path): the same message; `type_defaults` leaving the flow at
/// `Style`'s `Start`, so an unstyled button moved: "None @ 1: ink centre
/// 24.5 against the box's 90".
#[test]
fn a_button_places_its_label_by_text_align() {
    let font = stack();
    let b_index = fulgurite::style::index_of_wid(<ButtonUi as fulgurite::Widget>::SUB_TABLE, "b").expect("#b");
    for scale in [1.0f32, 2.0] {
        for align in [None, Some(TextAlign::Start), Some(TextAlign::Center), Some(TextAlign::End)] {
            let (host, (w, h)) = button_host(&font, align, scale);
            let st = host.states[b_index];
            assert_eq!(st.size.w, BUTTON_W, "setup: the button is {} px wide, not {BUTTON_W}", st.size.w);
            assert!(st.pad.0 > 0.0, "setup: the button has no left padding, so Start could not be told from the box's edge");
            let (bl, br) = (st.pos.x * scale, (st.pos.x + st.size.w) * scale);
            let (l, r) = ((st.pos.x + st.pad.0) * scale, (st.pos.x + st.size.w - st.pad.2) * scale);
            let mut canvas = Canvas::with_font(w, h, &font);
            canvas.clear(Color(255, 255, 255, 255));
            host.render(&mut canvas);
            let bs = bands(&canvas, bl.floor() as u32, br.ceil() as u32);
            assert_eq!(bs.len(), 1, "setup: {align:?} @ {scale} painted {} line(s) of ink, not 1", bs.len());
            let (_, (a, b)) = bs[0];
            let (a, b) = (a as f32, b as f32);
            println!("{align:?} @ {scale}: box {bl}..{br}, content box {l}..{r}; ink {a}..{b}");
            match align {
                Some(TextAlign::Start) => {
                    println!("  ink starts {} px right of the content box (bound 0..={})", a - l, 2.0 * scale);
                    assert!((0.0..=2.0 * scale).contains(&(a - l)), "Start @ {scale}: ink starts at {a}, the content box at {l}");
                }
                Some(TextAlign::End) => {
                    println!("  ink ends {} px short of the content box (bound 0..={})", r - b, 2.0 * scale);
                    assert!((0.0..=2.0 * scale).contains(&(r - b)), "End @ {scale}: ink ends at {b}, the content box at {r}");
                }
                None | Some(TextAlign::Center) => {
                    let (ink, want) = ((a + b) / 2.0, (bl + br) / 2.0);
                    println!("  ink centre {ink} against the box's {want}, off {:+} (bound ±{})", ink - want, 2.0 * scale);
                    assert!((ink - want).abs() <= 2.0 * scale, "{align:?} @ {scale}: ink centre {ink} against the box's {want}");
                }
            }
        }
    }
}
