//! M97/T97.22's attribute matrix: an empty `#[app()]` names no key and is refused, not ignored.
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
#[app()]
struct Counter {
    #[tree]
    ui: Ui,
    
    n: i64,
}

fn main() {}
