//! M97/T97.22's attribute matrix: `with = f` given twice in one `#[bind]` is refused.
use fulgurite::{App, StaticTree};
use fulgurite_widgets::ops::Label;

#[derive(StaticTree, Default)]
#[widget(column)]
struct Ui {
    a: Label<String>,
}

fn twice(t: &mut Label<String>, n: &i64) {
    let _ = (t, n);
}

#[derive(App, Default)]

struct Counter {
    #[tree]
    ui: Ui,
    #[bind(ui.a, with = twice, with = twice)]
    n: i64,
}

fn main() {}
