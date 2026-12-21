//! **A class on a repeater's row** — M104/T104.6 (GitHub #8,
//! `docs/plan-issues-m104.md`).
//!
//! A derived row keeps its own dynamic-class bits,
//! `#[widget(classes = bits)]` with `#[widget_class(dynamic("selected"))]`,
//! and its bind writes them from the row's data. A rule on the class,
//! `.selected > label` (a built-in kind is lowercase; the issue wrote
//! `Label`, which matches nothing, `lss_kind.lss`), then styles every node of that row and of no
//! other: the arena cascades the template once per combination of the
//! root's dynamic classes (`Arena::style_for`), and `Repeat` lays each row
//! out with the style row its bits pick. No row instance carries a style.
//!
//! Through a `Host`, under both strategies, the painted colour of every
//! row's text is read from the display list, and a selection change is
//! held to two things:
//!
//! - **the one row whose data says selected is green, every other row is
//!   the `.item` colour**, on the frame the change is reported;
//! - **the change damages only the rows whose class moved**: the newly
//!   selected row, and the row that lost the class. Every other row's
//!   rect is outside the frame's damage, and the frame marks one range
//!   (the list) under `Boundaries`.
//!
//! Then the accept direction: a reported pump that moves no class
//! damages nothing.

use std::cell::Cell;

use fulgurite::invalidate::{Boundaries, Everything, Invalidation};
use fulgurite::prelude::*;
use fulgurite::repeat::Repeat;
use fulgurite::retain::{Damage, Incremental};
use fulgurite::style::{Classes, Rule};
use fulgurite::{include_lss, Cmd, Color, DisplayList};
use fulgurite_shell::Host;
use fulgurite_widgets::prelude::*;

// The initializer is `const` already: clippy 1.94's
// `missing_const_for_thread_local` fires on this on aarch64-linux-android
// only (`just mobile-clippy`), through `thread_local!`'s expansion there.
#[allow(clippy::missing_const_for_thread_local)]
mod selected {
    use std::cell::Cell;
    thread_local! {
        /// The selected row, which every bind reads.
        pub static SELECTED: Cell<Option<usize>> = const { Cell::new(None) };
    }
}
use selected::SELECTED;

// ANCHOR: row
/// A row that keeps its own class bits.
#[derive(StaticTree, Default)]
#[widget(row, spacing = 2.0, classes = bits)]
#[widget_class("item", dynamic("selected"))]
struct Item {
    bits: Classes,
    name: Label<String>,
}

fn bind_item(row: &mut Item, i: usize, _: &()) {
    fulgurite::bind::format_into(&mut row.name, format_args!("row {i}"));
    row.bits = Classes::NONE.with(0, SELECTED.with(Cell::get) == Some(i));
}
// ANCHOR_END: row

#[derive(StaticTree, Default)]
#[widget(column, spacing = 4.0)]
struct Ui {
    #[widget_id("head")]
    head: Label<String>,
    #[widget_id("list")]
    list: Repeat<Item, ()>,
}

#[derive(DeriveApp, Default)]
struct Rows {
    #[tree]
    ui: Ui,
}

const SHEET: &[Rule] = include_lss!(Ui, "repeat_classes.lss");

const ITEM: Color = Color(0x11, 0x11, 0x11, 255);
const SELECTED_C: Color = Color(0x22, 0xaa, 0x22, 255);
const ROWS: usize = 8;
const EXTENT: f32 = 20.0;

fn host<I: Invalidation>() -> Host<Rows, Incremental, I> {
    let mut a = Rows::default();
    a.ui.head.set("head".into());
    a.ui.list = Repeat::new(ROWS, EXTENT, bind_item);
    let mut h: Host<Rows, Incremental, I> = Host::new(a, 300, 240);
    h.set_stylesheet(SHEET);
    h.pump();
    h.pump();
    h
}

/// Every row's text colour, by row index, from the display list.
fn colours(list: &DisplayList) -> Vec<Option<Color>> {
    let mut out = vec![None; ROWS];
    for c in &list.cmds {
        if let Cmd::Text { text, color, .. } = c {
            if let Some(k) = list.str_of(*text).strip_prefix("row ").and_then(|k| k.parse::<usize>().ok()) {
                out[k] = Some(*color);
            }
        }
    }
    out
}

/// Row `k`'s rect, inset a pixel from the row's edges.
fn row_rect<I: Invalidation>(h: &Host<Rows, Incremental, I>, k: usize) -> [f32; 4] {
    let i = fulgurite::style::index_of_wid(<Ui as Widget>::SUB_TABLE, "list").expect("list");
    let s = h.states[i];
    let y = s.pos.y + k as f32 * EXTENT;
    [s.pos.x + 1.0, y + 1.0, s.pos.x + s.size.w - 1.0, y + EXTENT - 1.0]
}

/// Select `to`, report it, pump, and hold the frame to its colours and
/// its damage. `moved` is the rows whose class changed.
fn select<I: Invalidation>(h: &mut Host<Rows, Incremental, I>, strategy: &str, to: Option<usize>, moved: &[usize]) {
    SELECTED.with(|s| s.set(to));
    assert!(h.invalidate("list"), "setup: the list id must exist");
    h.pump();
    let got = colours(&h.list);
    let want: Vec<Option<Color>> = (0..ROWS).map(|k| Some(if Some(k) == to { SELECTED_C } else { ITEM })).collect();
    println!("{strategy}: selected {to:?}: colours {got:?}");
    assert_eq!(got, want, "{strategy}: selected {to:?}: a row's text is not the colour its class says");
    let d = h.damage();
    let hit: Vec<usize> = (0..ROWS).filter(|&k| d.intersects(row_rect(h, k))).collect();
    let m = h.last_marks();
    println!("{strategy}: selected {to:?}: damaged rows {hit:?} (bound: exactly {moved:?}); marks {m:?}; damage {d:?}");
    assert!(!matches!(d, Damage::All), "{strategy}: selected {to:?}: the frame damaged everything");
    assert_eq!(hit, moved, "{strategy}: selected {to:?}: the damage is not the rows whose class moved");
    if strategy == "Boundaries" {
        assert!(!m.all && m.ranges == 1, "{strategy}: selected {to:?}: marked other than the list: {m:?}");
    }
}

fn session<I: Invalidation + Default>(strategy: &str) {
    SELECTED.with(|s| s.set(None));
    let mut h: Host<Rows, Incremental, I> = host();
    let first = colours(&h.list);
    println!("{strategy}: settled: colours {first:?}");
    assert_eq!(first, vec![Some(ITEM); ROWS], "{strategy}: setup: no row is selected, so every row is `.item`");
    select(&mut h, strategy, Some(2), &[2]);
    select(&mut h, strategy, Some(5), &[2, 5]);
    select(&mut h, strategy, None, &[5]);
    // The accept direction: reported, and no class moved.
    assert!(h.invalidate("list"), "setup: the list id must exist");
    h.pump();
    let d = h.damage();
    println!("{strategy}: a reported pump with no class moved: damage {d:?} (bound: none)");
    assert!(matches!(d, Damage::None), "{strategy}: a pump that moved no class damaged {d:?}");
}

#[test]
fn a_rows_class_styles_that_row_alone_under_both_strategies() {
    session::<Boundaries<16>>("Boundaries");
    session::<Everything>("Everything");
}

/// **The same container in the main table**: its class is the host's
/// snapshot's to watch (M64/T64.8), which asks the container's
/// `style_state` now that it keeps bits. A rule naming the class restyles
/// its label on the frame the bits move, and re-cascades that subtree
/// alone. As a field, its classes are the field's, which replace the
/// struct's (the derive's rule for every child), so the field declares
/// them; `HasClasses`, which `classes = bits` gives the row, is what lets
/// it declare `dynamic(..)`.
#[derive(StaticTree, Default)]
#[widget(column, spacing = 4.0)]
struct Panel {
    #[widget_id("one")]
    #[widget_class("item", dynamic("selected"))]
    one: Item,
    #[widget_id("two")]
    #[widget_class("item", dynamic("selected"))]
    two: Item,
}

#[derive(DeriveApp, Default)]
struct Panels {
    #[tree]
    ui: Panel,
}

const PANEL_SHEET: &[Rule] = include_lss!(Panel, "repeat_classes.lss");

fn panel_session<I: Invalidation + Default>(strategy: &str) {
    let mut a = Panels::default();
    a.ui.one.name.set("one".into());
    a.ui.two.name.set("two".into());
    let mut h: Host<Panels, Incremental, I> = Host::new(a, 300, 200);
    h.set_stylesheet(PANEL_SHEET);
    h.pump();
    h.pump();
    let label = |wid: &str| fulgurite::style::index_of_wid(<Panel as Widget>::SUB_TABLE, wid).expect(wid) + 1;
    let (one, two) = (label("one"), label("two"));
    for on in [true, false, true] {
        h.app.ui.one.bits = Classes::NONE.with(0, on);
        h.pump();
        let r = h.driver.last_widget_restyled();
        let got = (h.states[one].fg, h.states[two].fg);
        let want = (if on { SELECTED_C } else { ITEM }, ITEM);
        println!("{strategy}: `#one` selected {on}: labels {got:?}; re-cascaded {r:?} (bound: one root, `#one`'s subtree)");
        assert_eq!(got, want, "{strategy}: `#one` selected {on}: a label is not the colour its row's class says");
        assert_eq!(r.roots, 1, "{strategy}: `#one` selected {on}: re-cascaded other than `#one`");
    }
}

#[test]
fn a_derived_containers_class_restyles_its_subtree_in_the_main_table() {
    panel_session::<Boundaries<16>>("Boundaries");
    panel_session::<Everything>("Everything");
}

#[test]
fn include_lss_and_load_agree_on_the_row_class_sheet() {
    let path = format!("{}/tests/repeat_classes.lss", env!("CARGO_MANIFEST_DIR"));
    let read = fulgurite_shell::lss::load(path, None).expect("repeat_classes.lss");
    println!("{} rules", read.len());
    assert_eq!(SHEET, &read[..]);
}
