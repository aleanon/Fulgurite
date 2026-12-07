//! M98/T98.22 (R-m-agent-reload-macros-1): an `App` attribute where the
//! derive does not read it is refused: `#[app(..)]` on a field, and
//! `#[tree]`, `#[state]` and `#[bind(..)]` on the struct. Each compiled
//! and did nothing (a field's `after_update` never ran).
use fulgurite::{App, StaticTree};
use fulgurite_widgets::ops::Label;

#[derive(StaticTree, Default)]
#[widget(column)]
struct Ui {
    a: Label<String>,
}

fn after(_: &mut AppOnAField) -> bool {
    false
}

#[derive(App, Default)]
struct AppOnAField {
    #[tree]
    #[app(after_update = after)]
    ui: Ui,
}

#[derive(App, Default)]
#[tree]
struct TreeOnTheStruct {
    #[tree]
    ui: Ui,
}

#[derive(App, Default)]
#[state]
struct StateOnTheStruct {
    #[tree]
    ui: Ui,
}

#[derive(App, Default)]
#[bind(ui.a)]
struct BindOnTheStruct {
    #[tree]
    ui: Ui,
    n: i64,
}

fn main() {}
