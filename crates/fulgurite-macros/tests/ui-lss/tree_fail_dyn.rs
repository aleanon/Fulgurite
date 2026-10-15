//! M91/T91.42 (`docs/plan-lss.md` §2.3): **a name only a `Dyn`'s content
//! carries is refused at build time.** `Dyn` erases its content's type, so
//! `Widget::ARENA_NAMES` cannot publish it -- the limit D4 accepted. The
//! content here is built at run time and has the id; the sheet still fails.
use fulgurite::prelude::Dyn;
use fulgurite::{include_lss, StaticTree};
use fulgurite_widgets::ops::Label;

#[derive(StaticTree, Default)]
#[widget(row, spacing = 0.0)]
struct Island {
    #[widget_id("inner")]
    inner: Label,
}

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct Ui {
    #[widget_id("title")]
    title: Label,
    island: Dyn<()>,
}

const SHEET: &[fulgurite::Rule] = include_lss!(Ui, "tree_fail_dyn.lss");

fn main() {
    let _ = (SHEET, Island::default());
}
