//! **Every path that dispatches marks what it consumed** — M96/T96.1
//! (`docs/plan-review-fixes-c2108d4e.md`, R-j-frame-1).
//!
//! A node that consumes an event may have changed what its layout
//! resolves, so a bounded host must lay it out again; one whose consumer
//! goes unmarked paints last frame's look under `Boundaries` and is right
//! under `Everything`. M95/T95.10's re-hover, the move a still pointer
//! owes content that scrolled under it, discarded `dispatch_now`'s
//! answer, so a repeater's `:hovered` row look stayed on the row that
//! scrolled away (R-j-frame-1, a regression from T95.10).
//!
//! This file shows each path's consequence, the look by its colour under both strategies
//! and, with `--features shadow-oracle` (`just dev-shape`), through the
//! shadow oracle under `Boundaries`.

use fulgurite::display::{Cmd, Color};
use fulgurite::invalidate::{Boundaries, Everything, Invalidation};
use fulgurite::repeat::Repeat;
use fulgurite::retain::Incremental;
use fulgurite::style::{Complex, Length, Patch, Rule, Selector, Simple, StateSet, Stylesheet};
use fulgurite::widget::Node;
use fulgurite::{App as DeriveApp, Event, StaticTree, Widget};
use fulgurite_shell::Host;
use fulgurite_widgets::ops::Label;

// ---- the re-hover (R-j-frame-1) ---------------------------------------

#[derive(StaticTree, Default)]
#[widget(row, spacing = 0.0)]
#[widget_class("row")]
struct Row {
    cell: Label<String>,
}

fn bind(r: &mut Row, i: usize, _: &()) {
    fulgurite::bind::format_into(&mut r.cell, format_args!("{i}"));
}

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct ListUi {
    #[widget_id("list")]
    list: Repeat<Row, ()>,
}

#[derive(DeriveApp, Default)]
struct ListApp {
    #[tree]
    ui: ListUi,
}

const EXTENT: f32 = 20.0;
const REST: Color = Color(250, 250, 250, 255);
const HOT: Color = Color(200, 30, 30, 255);

fn list_sheet() -> &'static [Rule] {
    const ROW: Selector = Selector::Class("row");
    const ROW_HOVERED: Selector =
        Selector::Complex(&Complex::new(&[Simple::Class("row"), Simple::State(StateSet::HOVERED)], &[]));
    let mut s = vec![
        Rule::new(ROW, Patch::new().background(REST).height(Length::Fixed(EXTENT))),
        Rule::new(ROW_HOVERED, Patch::new().background(HOT)),
    ];
    Stylesheet::sort(&mut s);
    Box::leak(s.into_boxed_slice())
}

fn list_at() -> usize {
    fulgurite::style::index_of_wid(<ListUi as Widget>::SUB_TABLE, "list").unwrap()
}

fn row_box<I: Invalidation>(h: &Host<ListApp, Incremental, I>, r: usize) -> [f32; 4] {
    let l = h.states[list_at()];
    let off = Node::scroll_offset(&h.app.ui.list).unwrap_or(0.0);
    let y = l.pos.y + r as f32 * EXTENT - off;
    [l.pos.x, y, l.pos.x + l.size.w, y + EXTENT]
}

/// The data rows drawn in `c`, matched by geometry.
fn rows_in<I: Invalidation>(h: &Host<ListApp, Incremental, I>, c: Color) -> Vec<Option<usize>> {
    let first = h.app.ui.list.first_row();
    let len = h.app.ui.list.window_len();
    h.list
        .cmds
        .iter()
        .filter_map(|cmd| match cmd {
            Cmd::RoundedRect { rect, color, .. } if *color == c => Some(*rect),
            _ => None,
        })
        .map(|rect| (first..first + len).find(|&r| row_box(h, r).iter().zip(rect).all(|(a, b)| (a - b).abs() < 0.01)))
        .collect()
}

/// Hover data row 2, wheel one row down under the still pointer, pump
/// until settled. Answers the rows drawn hot after the re-hover's pump.
fn rehover<I: Invalidation + Default>(name: &str) -> (Host<ListApp, Incremental, I>, Vec<Option<usize>>) {
    let mut app = ListApp::default();
    app.ui.list = Repeat::new(100, EXTENT, bind);
    let mut h: Host<ListApp, Incremental, I> = Host::new(app, 200, 120);
    h.set_stylesheet(list_sheet());
    h.pump();
    h.pump();
    let b = row_box(&h, 2);
    let (x, y) = (b[2] - 4.0, (b[1] + b[3]) / 2.0);
    h.post(Event::PointerMove { x, y });
    h.pump();
    assert_eq!(h.app.ui.list.hot(), Some(2), "{name}: setup: the move did not light row 2");
    assert_eq!(rows_in(&h, HOT), vec![Some(2)], "{name}: setup: row 2 is not drawn hot");
    h.post(Event::Scroll { x, y, dx: fulgurite::Pan::ZERO, dy: -EXTENT });
    let wheel = h.pump();
    assert!(wheel, "{name}: setup: the wheel was not handled");
    assert!(Node::scroll_offset(&h.app.ui.list).unwrap_or(0.0) > 0.0, "{name}: setup: the wheel did not scroll");
    let again = h.pump();
    let drawn = rows_in(&h, HOT);
    println!(
        "{name}: re-hover pump handled {again}: hot {:?}, drawn hot {drawn:?} (want [Some(3)])",
        h.app.ui.list.hot()
    );
    assert_eq!(h.app.ui.list.hot(), Some(3), "{name}: setup: the re-hover did not move the hot row");
    // `Frame::handled` answers whether input landed; a still pointer's
    // move is not input.
    assert!(!again, "{name}: the re-hover reported input as handled");
    h.pump();
    (h, drawn)
}

#[test]
fn a_rehover_moves_the_drawn_hover_under_boundaries() {
    let (h, drawn) = rehover::<Boundaries<256>>("boundaries");
    assert_eq!(drawn, vec![Some(3)], "boundaries: the row that scrolled away kept its :hovered look (R-j-frame-1)");
    assert_eq!(rows_in(&h, HOT), vec![Some(3)], "boundaries: settled, the hover look is not on row 3");
}

#[test]
fn a_rehover_moves_the_drawn_hover_under_everything() {
    let (h, drawn) = rehover::<Everything>("everything");
    assert_eq!(drawn, vec![Some(3)], "everything: the hover look is not on row 3");
    assert_eq!(rows_in(&h, HOT), vec![Some(3)], "everything: settled, the hover look is not on row 3");
}

// ---- the shadow oracle ---------------------------------------------
//
// Under `Boundaries` only: the oracle re-lays a bounded frame under an
// all-dirty view and compares, so `Everything` is its reference and
// compares nothing (it reported 0 frames there). Both strategies are held
// above, by the look itself.

#[cfg(feature = "shadow-oracle")]
fn quiet(name: &str, r: fulgurite_shell::Shadow) {
    println!("{name}: oracle compared {} frames, first divergence {:?}", r.compared, r.first);
    assert!(r.compared > 0, "{name}: the shadow oracle never ran");
    assert!(r.first.is_none(), "{name}: the shadow oracle found a divergence: {:?}", r.first);
}

#[cfg(feature = "shadow-oracle")]
#[test]
fn the_oracle_is_quiet_on_a_hover_under_scroll() {
    let (h, _) = rehover::<Boundaries<256>>("boundaries");
    quiet("rehover, boundaries", h.shadow_report());
}
