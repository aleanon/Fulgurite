//! **Under the block stand-in a press lands where it lands, and a
//! selection is tinted** — M96/T96.15 (R-j-text-3,
//! `docs/plan-review-fixes-c2108d4e.md`).
//!
//! `BlockMetrics` reports no clusters, and the block canvas draws each of
//! a run's characters at half the font size apart from the run's left
//! edge. M95/T95.19 (R-i-close-9, -10) made the caret's x follow its
//! column there; the inverse map was left: `TextInput::offset_at` and
//! `TextArea::offset_at` answered the text's end for every press, and
//! `Selectable::offset_at` answered 0. `TextArea::selection_runs` walked an
//! empty cluster list, so a selection and a composition painted nothing.
//!
//! **The family is enumerated** (M96 §1 item 1):
//! `every_offset_at_has_a_stand_in_case` reads every `fn offset_at` in the
//! widgets crate and requires a case below for its file.
//!
//! Every case runs on a headless `Host` with no face, which is what a
//! window without fonts and every headless test is.

use fulgurite::display::{Cmd, Color, DisplayList};
use fulgurite::widget::Node;
use fulgurite::{App as DeriveApp, Event, PointerButton, StaticTree};
use fulgurite_shell::Host;
use fulgurite_widgets::prelude::*;

const TINT: Color = Color(1, 2, 3, 255);

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct Ui {
    #[widget_id("field")]
    field: TextInput<String>,
    #[widget_id("area")]
    area: TextArea<String>,
    #[widget_id("sel")]
    sel: Selectable<String>,
}

#[derive(DeriveApp, Default)]
struct App {
    #[tree]
    ui: Ui,
}

const FIELD: usize = 1;
const AREA: usize = 2;
const SEL: usize = 3;

fn host() -> Host<App> {
    let mut app = App::default();
    app.ui.field = TextInput::new("abcdefgh");
    app.ui.area = TextArea::new("abcdefgh\nijkl");
    app.ui.sel = Selectable::new("abcdefgh".to_string());
    app.ui.field.selection_color = Some(TINT);
    app.ui.area.selection_color = Some(TINT);
    app.ui.sel.selection_color = Some(TINT);
    let mut h: Host<App> = Host::new(app, 400, 400);
    h.pump();
    h
}

/// The stand-in's advance: half the font size, a character.
fn adv(h: &Host<App>, i: usize) -> f32 {
    h.states[i].font_size * 0.5
}

/// Content origin of node `i`: inside its padding.
fn origin(h: &Host<App>, i: usize) -> (f32, f32) {
    let s = h.states[i];
    (s.pos.x + s.pad.0, s.pos.y + s.pad.1)
}

fn press(h: &mut Host<App>, x: f32, y: f32) {
    h.post(Event::PointerDown { x, y, button: PointerButton::Left, clicks: 1 });
    h.post(Event::PointerUp { x, y, button: PointerButton::Left });
    h.pump();
}

fn drag(h: &mut Host<App>, from: (f32, f32), to: (f32, f32)) {
    h.post(Event::PointerDown { x: from.0, y: from.1, button: PointerButton::Left, clicks: 1 });
    h.pump();
    h.post(Event::PointerMove { x: to.0, y: to.1 });
    h.pump();
    h.post(Event::PointerUp { x: to.0, y: to.1, button: PointerButton::Left });
    h.pump();
}

fn tint(h: &Host<App>, n: &dyn Node, i: usize) -> Vec<[f32; 4]> {
    let mut dl = DisplayList::new();
    n.paint(&h.states, i, &mut dl);
    dl.cmds
        .iter()
        .filter_map(|c| match c {
            Cmd::Rect { rect, color } if *color == TINT => Some(*rect),
            _ => None,
        })
        .collect()
}

fn covered(r: &[[f32; 4]]) -> f32 {
    r.iter().map(|r| r[2] - r[0]).sum()
}

// ---- TextInput ---------------------------------------------------------

#[test]
fn a_press_in_a_field_lands_on_its_column() {
    let mut h = host();
    let (x, y) = origin(&h, FIELD);
    let a = adv(&h, FIELD);
    let mid = y + h.states[FIELD].size.h / 4.0;
    press(&mut h, x + 1.0, mid);
    assert_eq!(h.input.focus, Some(FIELD as u32), "setup: the press did not reach the field");
    let start = h.app.ui.field.caret();
    press(&mut h, x + 3.0 * a + 1.0, mid);
    let third = h.app.ui.field.caret();
    println!("field: press at its start -> caret {start} (want 0); at column 3 -> {third} (want 3); len 8");
    assert_eq!(start, 0, "a press at the field's start put the caret elsewhere");
    assert_eq!(third, 3, "a press at the field's column 3 put the caret elsewhere");
}

// ---- TextArea ----------------------------------------------------------

#[test]
fn a_press_in_an_area_lands_on_its_line_and_column() {
    let mut h = host();
    let (x, y) = origin(&h, AREA);
    let a = adv(&h, AREA);
    let lh = h.app.ui.area.caret_rect(&h.states, AREA).map_or(0.0, |r| r[3] - r[1]);
    press(&mut h, x + 1.0, y + 2.0);
    assert_eq!(h.input.focus, Some(AREA as u32), "setup: the press did not reach the area");
    let start = h.app.ui.area.caret();
    let lh = if lh > 0.0 { lh } else { h.app.ui.area.caret_rect(&h.states, AREA).map_or(0.0, |r| r[3] - r[1]) };
    assert!(lh > 0.0, "setup: no line height");
    press(&mut h, x + 2.0 * a + 1.0, y + lh * 1.5);
    let second = h.app.ui.area.caret();
    println!("area: press at its start -> caret {start} (want 0); line 1 column 2 -> {second} (want 11); len 13, line {lh} px");
    assert_eq!(start, 0, "a press at the area's start put the caret elsewhere");
    assert_eq!(second, 11, "a press on the area's second line, column 2, put the caret elsewhere");
}

#[test]
fn an_area_tints_its_selection_and_underlines_its_composition() {
    let mut h = host();
    let a = adv(&h, AREA);
    assert!(h.app.ui.area.select_all(), "setup: nothing to select");
    h.pump();
    let t = tint(&h, &h.app.ui.area, AREA);
    println!("area select-all tint {t:?} covers {} px (want {}: 8 + 4 columns)", covered(&t), 12.0 * a);
    assert_eq!(covered(&t), 12.0 * a, "an area under the stand-in does not tint its selection");
    // A composition at the text's end: the second line, columns 4 to 8.
    h.app.ui.area.clear_selection();
    assert_eq!(h.app.ui.area.caret(), 13, "setup: the caret is not at the end");
    assert!(h.app.ui.area.compose(fulgurite::event::Composition::Preedit("wxyz", None)), "setup: the preedit was refused");
    h.pump();
    let fg = h.states[AREA].fg;
    let mut dl = DisplayList::new();
    h.app.ui.area.paint(&h.states, AREA, &mut dl);
    let under: Vec<[f32; 4]> = dl
        .cmds
        .iter()
        .filter_map(|c| match c {
            Cmd::Rect { rect, color } if *color == fg && rect[3] - rect[1] <= 1.0 => Some(*rect),
            _ => None,
        })
        .collect();
    let x = origin(&h, AREA).0;
    println!("area preedit {:?}: underline {under:?} covers {} px (want {} from x {})", h.app.ui.area.preedit(), covered(&under), 4.0 * a, x + 4.0 * a);
    assert_eq!(covered(&under), 4.0 * a, "an area under the stand-in does not underline its composition");
    assert_eq!(under[0][0], x + 4.0 * a, "the underline does not start at the composition's column");
}

// ---- Selectable --------------------------------------------------------

#[test]
fn a_drag_over_a_selectable_selects_its_columns() {
    let mut h = host();
    let (x, y) = origin(&h, SEL);
    let a = adv(&h, SEL);
    let mid = y + 4.0;
    drag(&mut h, (x + 2.0 * a + 1.0, mid), (x + 5.0 * a + 1.0, mid));
    let got = h.app.ui.sel.selection();
    println!("selectable: drag column 2 -> 5 selected {got:?} (want Some(2..5))");
    assert_eq!(got, Some(2..5), "a drag over a selectable under the stand-in selected other columns");
}

/// R-j-close-5, found by this file's sweep: with the press fixed, the
/// selection it makes must show.
#[test]
fn a_selectable_tints_its_selection_under_the_stand_in() {
    let mut h = host();
    let (x, y) = origin(&h, SEL);
    let a = adv(&h, SEL);
    drag(&mut h, (x + 2.0 * a + 1.0, y + 4.0), (x + 5.0 * a + 1.0, y + 4.0));
    assert_eq!(h.app.ui.sel.selection(), Some(2..5), "setup: the drag did not select columns 2 to 5");
    let t = tint(&h, &h.app.ui.sel, SEL);
    let tall = t.first().map_or(0.0, |r| r[3] - r[1]);
    println!("selectable tint {t:?} covers {} px (want {}), {tall} px tall (want {})", covered(&t), 3.0 * a, h.states[SEL].font_size);
    assert_eq!(covered(&t), 3.0 * a, "a selectable under the stand-in does not tint its selection");
    assert_eq!(t[0][0], x + 2.0 * a, "the tint does not start at the selection's column");
    assert_eq!(tall, h.states[SEL].font_size, "the tint is not the stand-in's row tall");
}

// ---- the family --------------------------------------------------------

/// The files whose `offset_at` a case above presses.
const CASES: &[&str] = &["input.rs", "textarea.rs", "selectable.rs"];

#[test]
fn every_offset_at_has_a_stand_in_case() {
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../fulgurite-widgets/src");
    let mut sites = Vec::new();
    for e in std::fs::read_dir(dir).expect("the widgets crate's src") {
        let p = e.unwrap().path();
        if p.extension().is_none_or(|x| x != "rs") {
            continue;
        }
        let s = std::fs::read_to_string(&p).unwrap();
        for (n, line) in s.lines().enumerate() {
            if line.split("//").next().unwrap_or("").contains("fn offset_at(") {
                sites.push((p.file_name().unwrap().to_string_lossy().into_owned(), n + 1));
            }
        }
    }
    println!("offset_at: {sites:?}");
    assert!(sites.len() >= 3, "the scan found {} offset_at; it is broken", sites.len());
    for (file, line) in &sites {
        assert!(CASES.contains(&file.as_str()), "{file}:{line} maps a point to an offset and no stand-in case presses it; add one");
    }
}
