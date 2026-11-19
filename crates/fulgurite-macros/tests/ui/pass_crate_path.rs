//! M92/T92.25 (R-g-trait-13): the accepting direction of `crate = path`,
//! in a crate that does call the core `fulgurite`. A re-export under
//! another path is the core too, so each derive is pointed at one and
//! must expand as it does with no path given. (The renamed-dependency
//! case, where the default cannot resolve at all, is
//! `fixtures/renamed-dep`.)
use fulgurite::{App, Reloadable, StaticTree};
use fulgurite_widgets::ops::Label;

mod facade {
    pub use ::fulgurite;
}

#[derive(StaticTree, Default, Reloadable)]
#[widget(row, spacing = 2.0, crate = crate::facade::fulgurite)]
struct Cells {
    #[widget_id("a")]
    a: Label<String>,
    // A field type through the same facade: `facade::fulgurite` has a
    // segment before it, and is not rewritten.
    #[reload(fresh)]
    b: facade::fulgurite::hatch::Either<Label, Label>,
}

#[derive(StaticTree)]
#[widget(crate = crate::facade::fulgurite)]
enum Pane {
    A(Label),
    B(Cells),
}

impl Default for Pane {
    fn default() -> Self {
        Pane::A(Label::default())
    }
}

#[derive(StaticTree, Default)]
#[widget(column)]
#[widget(crate = crate::facade::fulgurite)]
struct Ui {
    cells: Cells,
    pane: Pane,
}

#[derive(Reloadable, Default)]
#[reload(crate = crate::facade::fulgurite)]
struct Kept {
    #[reload(keep)]
    n: u32,
}

fn after(_: &mut Counter) -> bool {
    false
}

#[derive(App)]
#[app(after_update = after, crate = crate::facade::fulgurite)]
struct Counter {
    #[tree]
    ui: Ui,
    #[bind(ui.cells.a, "{}")]
    n: i64,
}

fn main() {
    let _ = Kept::default().n;
    let _ = Counter { ui: Ui::default(), n: 0 }.n;
}
