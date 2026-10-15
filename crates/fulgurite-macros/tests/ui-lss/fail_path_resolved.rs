//! M91/T91.44 (R-lss-7): an error names the sheet by the path it resolved to,
//! not by the `../` path written relative to this file, which resolves nowhere from where the build runs.
use fulgurite::{include_lss, StaticTree};
use fulgurite_widgets::ops::Label;

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct Ui {
    #[widget_id("title")]
    title: Label,
}

const SHEET: &[fulgurite::Rule] = include_lss!(Ui, "../ui-lss/fail_path_resolved.lss");

fn main() {
    let _ = SHEET;
}
