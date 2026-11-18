//! M91/T91.42 (R-macros-4 / R-lss-2, `docs/plan-lss.md` §2.3): an `#id` or
//! `.class` that only a row template carries is accepted by
//! `include_lss!`, because the runtime cascade styles a `Repeat`'s and a
//! `List`'s rows from their template (`cascade_arenas`). The template's
//! names reach the check through `Widget::ARENA_NAMES`, which every
//! wrapper forwards -- here a `ScrollView` and a `Popup`. If one wrapper
//! forwarded an empty list, its id here would fail to compile.
use fulgurite::prelude::{List, Repeat};
use fulgurite::{include_lss, StaticTree};
use fulgurite_widgets::ops::Label;
use fulgurite_widgets::{Popup, ScrollView};

#[derive(StaticTree, Default)]
#[widget(row, spacing = 0.0)]
struct Row {
    #[widget_id("cell")]
    #[widget_class("cell-note")]
    cell: Label,
}

#[derive(StaticTree, Default)]
#[widget(row, spacing = 0.0)]
struct Item {
    #[widget_id("item")]
    item: Label,
}

#[derive(StaticTree, Default)]
#[widget(row, spacing = 0.0)]
struct SRow {
    #[widget_id("scell")]
    cell: Label,
}

#[derive(StaticTree, Default)]
#[widget(row, spacing = 0.0)]
struct PRow {
    #[widget_id("pcell")]
    cell: Label,
}

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct Ui {
    #[widget_id("title")]
    title: Label,
    rows: Repeat<Row, ()>,
    items: List<Item>,
    scrolled: ScrollView<Repeat<SRow, ()>>,
    popped: Popup<Repeat<PRow, ()>>,
}

const SHEET: &[fulgurite::Rule] = include_lss!(Ui, "pass_arena_names.lss");

fn main() {
    assert_eq!(SHEET.len(), 6);
}
