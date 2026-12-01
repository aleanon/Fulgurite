//! **`text-decoration` and the selection role, painted** — M64/T64.12
//! (`docs/plan-lss-parity.md`).
//!
//! A `Label`'s decoration rides in its look byte (`style::TextLook`) to
//! `Cmd::Text`, and the placer (`FontStack::place_run_into`) adds one
//! `text::DECORATION` placement per inked line, at the face's own underline
//! or strikeout position, which the software canvas fills. These drive a
//! real `Label` in a `Host`, with the pinned face, and read the canvas
//! back; the face's figures are read here with ttf-parser, independently of
//! the stack, and each gate prints its quantity beside its bound.
//!
//! - **On its row and across its ink**: per line, the decoration's top row
//!   within a pixel of the baseline plus the face's offset, its thickness
//!   within a pixel of the face's, and it spans the line's ink within a
//!   pixel at either end; on two lines of different widths, centred, at
//!   scales 1 and 2, on fontdue's path and the shaper's.
//! - **A decoration change damages the run**: removing an underline and
//!   adding a strikeout leave a partially redrawn canvas equal to a full
//!   one, and the restyle re-measures nothing.
//! - **The selection follows the theme**: a `TextArea`'s and a
//!   `Selectable`'s highlight is the palette's `selection` role, and moves
//!   with `Host::set_palette`; a widget's own `selection_color` still wins.
#![cfg(feature = "fonts")]

use fulgurite::display::{Cmd, Color};
use fulgurite::retain::{Damage, Incremental};
use fulgurite::style::{Edges, Length, Palette, Patch, Rule, Selector, TextAlign, TextDecoration};
use fulgurite::{App as DeriveApp, StaticTree, TextMeasure};
use fulgurite_shell::software::Canvas;
use fulgurite_shell::text::{FontMetrics, FontStack};
use fulgurite_shell::Host;
use fulgurite_widgets::ops::Label;

#[path = "fonts/pinned.rs"]
mod pinned;

/// Two lines of capitals with no descender, of different widths: each
/// line's ink ends on its baseline, and a centred box puts them apart.
const LINES: &str = "HEH\nHE HEHE";
const PX: f32 = 32.0;
const BOX_W: f32 = 260.0;
const INK: Color = Color(0, 0, 0, 255);
const WHITE: Color = Color(255, 255, 255, 255);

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

fn sheet(d: TextDecoration) -> [Rule; 1] {
    [Rule::new(
        Selector::Id("t"),
        Patch::new()
            .width(Length::Fixed(BOX_W))
            .padding(Edges::all(4.0))
            .color(INK)
            .font_size(PX)
            .text_align(TextAlign::Center)
            .text_decoration(d),
    )]
}

fn host(font: &FontStack, text: &str, d: TextDecoration, scale: f32) -> (Host<App, Incremental>, FontMetrics, (u32, u32)) {
    let (w, h) = ((300.0 * scale).round() as u32, (120.0 * scale).round() as u32);
    let mut a = App::default();
    a.ui.t.set(text.to_owned());
    let mut host: Host<App, Incremental> = Host::new(a, w, h);
    host.set_scale(scale);
    host.set_stylesheet(&sheet(d));
    let mut m = FontMetrics::with_scale(font.clone(), scale);
    host.pump_with(&mut m);
    (host, m, (w, h))
}

fn painted(host: &Host<App, Incremental>, font: &FontStack, (w, h): (u32, u32)) -> Canvas {
    let mut c = Canvas::with_font(w, h, font);
    c.clear(WHITE);
    host.render(&mut c);
    c
}

fn inked(c: &Canvas, x: u32, y: u32) -> bool {
    let i = ((y * c.width + x) * 4) as usize;
    c.pixels[i..i + 3].iter().any(|&v| v != 255)
}

/// Each band of inked rows, top to bottom: its rows and the columns its ink
/// spans, `[x0, x1)`.
fn bands(c: &Canvas) -> Vec<((u32, u32), (u32, u32))> {
    let mut out = Vec::new();
    let mut open: Option<(u32, u32, u32)> = None;
    for y in 0..c.height {
        let row: Vec<u32> = (0..c.width).filter(|&x| inked(c, x, y)).collect();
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

/// The face's figures for `d`, in ems, y down: the stroke's top below the
/// baseline and its thickness — read here, not from the stack.
fn face_figures(d: TextDecoration) -> (f32, f32) {
    let face = ttf_parser::Face::parse(pinned::bytes(), 0).expect("the pinned face parses");
    let em = face.units_per_em() as f32;
    let m = match d {
        TextDecoration::Underline => face.underline_metrics(),
        TextDecoration::LineThrough => face.strikeout_metrics(),
        TextDecoration::None => None,
    }
    .expect("the pinned face states both");
    (-(m.position as f32) / em, m.thickness as f32 / em)
}

/// **Each line's decoration is on the face's row and across its ink.**
///
/// The plain run's bands give each line's ink, whose bottom is its
/// baseline (capitals, no descender); the decorated run's rows that are
/// inked across the whole of that span, and were not in the plain run, are
/// the decoration.
fn decorations_lie_on_their_rows(font: &FontStack, text: &str) {
    for scale in [1.0f32, 2.0] {
        let (plain_host, _, size) = host(font, text, TextDecoration::None, scale);
        let plain = painted(&plain_host, font, size);
        let lines = bands(&plain);
        assert_eq!(lines.len(), 2, "setup: the plain run painted {} line(s) of ink, not 2: {lines:?}", lines.len());
        assert!(
            (lines[0].1 .1 - lines[0].1 .0).abs_diff(lines[1].1 .1 - lines[1].1 .0) > 20,
            "setup: the lines are too alike in width to tell a run's decoration from a line's: {lines:?}"
        );
        for d in [TextDecoration::Underline, TextDecoration::LineThrough] {
            let (off, thick) = face_figures(d);
            let (h, _, _) = host(font, text, d, scale);
            let c = painted(&h, font, size);
            let px = PX * scale;
            for (k, ((y0, y1), (x0, x1))) in lines.iter().copied().enumerate() {
                // Rows inked across the line's whole ink span, in the
                // decorated run and not in the plain one.
                let full = |c: &Canvas, y: u32| (x0..x1).all(|x| inked(c, x, y));
                let rows: Vec<u32> = (y0.saturating_sub(4)..(y1 + 8).min(c.height)).filter(|&y| full(&c, y) && !full(&plain, y)).collect();
                assert!(!rows.is_empty(), "{d:?} @ {scale}, line {k}: no row is inked across the line's ink {x0}..{x1}");
                let (top, bottom) = (rows[0] as f32, *rows.last().unwrap() as f32 + 1.0);
                let want_top = y1 as f32 + off * px;
                let want_h = (thick * px).round().max(1.0);
                // Within a pixel past the ink at either end, and no further.
                let row = rows[0];
                let reach = |x: u32| inked(&c, x, row) && !inked(&plain, x, row);
                let left = (0..x0).rev().take_while(|&x| reach(x)).count();
                let right = (x1..c.width).take_while(|&x| reach(x)).count();
                println!(
                    "{d:?} @ {scale}, line {k}: ink rows {y0}..{y1}, cols {x0}..{x1}; decoration rows {top}..{bottom} \
                     (top bound {want_top:.2} ±1, thickness {} against the face's {want_h} ±1), past the ink {left} px left, {right} px right (bound 1)",
                    bottom - top
                );
                assert!((top - want_top).abs() <= 1.0, "{d:?} @ {scale}, line {k}: the decoration's top row {top} is not the face's {want_top:.2}");
                assert!(((bottom - top) - want_h).abs() <= 1.0, "{d:?} @ {scale}, line {k}: {} rows thick, the face's {want_h}", bottom - top);
                assert!(left <= 1 && right <= 1, "{d:?} @ {scale}, line {k}: the decoration runs {left} px left and {right} px right of the ink");
            }
        }
    }
}

/// On fontdue's path.
///
/// *Injections:* named in the plan's T64.12 entry.
#[test]
fn each_lines_decoration_lies_on_the_faces_row_and_spans_its_ink() {
    decorations_lie_on_their_rows(&FontStack::from_bytes(pinned::bytes(), None).expect("parses"), LINES);
}

/// On the shaper's: `LINES` with a zero-width joiner, which needs the
/// shaper and inks nothing.
#[cfg(feature = "shaping")]
#[test]
fn a_shaped_runs_decoration_lies_on_the_same_rows() {
    use fulgurite_shell::fonts::Shaping;
    use fulgurite_shell::text::text_counters;
    let font = FontStack::from_static(pinned::bytes(), None).expect("parses").with_shaping(Shaping::Complex);
    let before = text_counters().complex;
    decorations_lie_on_their_rows(&font, "HEH\u{200d}\nHE HEHE");
    let shaped = text_counters().complex - before;
    println!("setup: {shaped} run(s) took the shaper (must be > 0)");
    assert!(shaped > 0, "setup: no run took the shaped path");
}

/// **A decoration change damages the run, and re-measures nothing.** An
/// underline taken off, then a strikeout put on: each frame is redrawn
/// only where the host damaged, into a canvas that kept the frame before,
/// and must equal a canvas painted whole.
#[test]
fn a_decoration_change_damages_the_run_and_leaves_nothing_stale() {
    let font = FontStack::from_bytes(pinned::bytes(), None).expect("parses");
    let (mut host, mut m, size) = host(&font, LINES, TextDecoration::Underline, 1.0);
    let mut inc = painted(&host, &font, size);
    let _ = host.take_damage_for_age(1);
    let i = t_index();
    for d in [TextDecoration::None, TextDecoration::LineThrough] {
        let before = inc.pixels.clone();
        let box_before = host.states[i].size;
        host.set_stylesheet(&sheet(d));
        let warm = host.app.ui.t.measure_is_warm(host.states[i].constraints, &host.styles[i], 1.0, m.generation());
        host.pump_with(&mut m);
        let fresh = painted(&host, &font, size);
        let mut regions = 0;
        match host.take_damage_for_age(1) {
            Damage::None => {}
            Damage::All => {
                regions = 1;
                inc.clear(WHITE);
                host.render(&mut inc);
            }
            dmg @ Damage::Regions(_) => {
                for r in dmg.regions([0.0, 0.0, size.0 as f32, size.1 as f32]) {
                    regions += 1;
                    inc.clear_within(r, WHITE);
                    inc.render_within(&host.list, r);
                }
            }
        }
        let moved = before.chunks(4).zip(fresh.pixels.chunks(4)).filter(|(a, b)| a != b).count();
        let stale = inc.pixels.chunks(4).zip(fresh.pixels.chunks(4)).filter(|(a, b)| a != b).count();
        println!(
            "-> {d:?}: the frame moved {moved} px (setup: > 0); {regions} damaged region(s); stale against a full repaint {stale} px (bound 0); \
             memo warm across the restyle: {warm}; box {box_before:?} -> {:?}",
            host.states[i].size
        );
        assert!(moved > 0, "setup: -> {d:?} changed no pixel");
        assert_eq!(stale, 0, "-> {d:?}: {stale} px of the old decoration left on screen");
        assert!(warm, "a decoration restyle left the text memo cold: the box does not depend on it");
        assert_eq!(box_before, host.states[i].size, "a decoration restyle moved the label's box");
    }
}

#[derive(StaticTree, Default)]
#[widget(column, spacing = 4.0)]
struct Texts {
    #[widget_id("area")]
    area: fulgurite_widgets::TextArea<String>,
    #[widget_id("sel")]
    sel: fulgurite_widgets::Selectable<String>,
    #[widget_id("field")]
    field: fulgurite_widgets::TextInput<String>,
}

#[derive(DeriveApp, Default)]
struct TextsApp {
    #[tree]
    ui: Texts,
}

/// The colours of the rects painted under each widget's text.
fn highlights(h: &Host<TextsApp>, wid: &str) -> Vec<Color> {
    let i = fulgurite::style::index_of_wid(<Texts as fulgurite::Widget>::SUB_TABLE, wid).unwrap();
    let s = h.states[i];
    let r = [s.pos.x, s.pos.y, s.pos.x + s.size.w, s.pos.y + s.size.h];
    h.list
        .cmds
        .iter()
        .filter_map(|c| match c {
            Cmd::Rect { rect, color } if rect[0] >= r[0] && rect[2] <= r[2] && rect[1] >= r[1] && rect[3] <= r[3] => Some(*color),
            _ => None,
        })
        .collect()
}

/// **The selection is the palette's, and follows a theme change.** With
/// everything selected, each widget (a `TextArea`, a `Selectable` and a
/// `TextInput`) paints its highlight in the palette's
/// `selection`; after `set_palette` to one whose `selection` differs, in
/// that; and a widget's own `selection_color` is kept over either.
#[test]
fn the_selection_follows_the_theme() {
    let mut app = TextsApp::default();
    app.ui.area.set_str("selected text");
    app.ui.sel = fulgurite_widgets::Selectable::new("selected too".to_owned());
    app.ui.field.set_str("and this");
    let mut h: Host<TextsApp> = Host::new(app, 300, 160);
    // A real face, so each widget has the clusters its highlight is cut
    // from.
    let mut m = FontMetrics::with_scale(FontStack::from_bytes(pinned::bytes(), None).expect("parses"), 1.0);
    h.pump_with(&mut m);
    assert!(
        h.app.ui.area.select_all() && h.app.ui.sel.select_all() && h.app.ui.field.select_all(),
        "setup: nothing to select"
    );
    h.repaint_all();
    h.pump_with(&mut m);
    let ocean = Palette::LIGHT.with(fulgurite::style::Role::Selection, Color(0, 160, 120, 90));
    for (name, p) in [("light", Palette::LIGHT), ("ocean", ocean), ("dark", Palette::DARK)] {
        h.set_palette(p);
        h.pump_with(&mut m);
        for wid in ["area", "sel", "field"] {
            let got = highlights(&h, wid);
            println!("{name}: #{wid} highlights {got:?}, the palette's selection {:?}", p.selection);
            assert!(got.contains(&p.selection), "#{wid} under {name}: no highlight in the palette's selection {:?}: {got:?}", p.selection);
        }
    }
    let own = Color(200, 0, 0, 80);
    h.app.ui.area.selection_color = Some(own);
    h.set_palette(ocean);
    h.repaint_all();
    h.pump_with(&mut m);
    let got = highlights(&h, "area");
    println!("own colour: #area highlights {got:?}");
    assert!(got.contains(&own) && !got.contains(&ocean.selection), "a widget's own selection_color lost to the palette: {got:?}");
}
