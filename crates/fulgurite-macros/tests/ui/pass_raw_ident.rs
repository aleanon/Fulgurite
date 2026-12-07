//! M98/T98.22's sibling, T98.23 (R-m-agent-reload-macros-2): every derive
//! takes a raw-identifier field, and `Reloadable` a raw variant. The
//! `StaticTree` derive rebuilt a field's name from `to_string()` with
//! `syn::Ident::new`, which panics on `"r#type"`; the expansion keeps the
//! field's own identifier now. `scripts/check_derive_attr_cases.py`
//! holds this file to every `proc_macro_derive` the crate declares.
use fulgurite::{App, Reloadable, StaticTree};
use fulgurite_widgets::ops::Label;

#[derive(StaticTree, Reloadable, Default)]
#[widget(column, spacing = 2.0)]
struct Ui {
    #[widget_id("type")]
    #[widget_class("kind")]
    #[reload(fresh)]
    r#type: Label<String>,
    #[reload(fresh)]
    r#loop: Label,
}

#[derive(StaticTree, Reloadable, Default)]
#[widget(row, fuse)]
struct Fused {
    #[reload(fresh)]
    r#match: Label,
}

#[derive(StaticTree, Reloadable)]
#[allow(non_camel_case_types)]
enum Pane {
    r#enum(Label),
    Plain(Fused),
}

impl Default for Pane {
    fn default() -> Self {
        Pane::r#enum(Label::default())
    }
}

#[derive(Default)]
struct Tally {
    n: i64,
}

fn show(t: &mut Label<String>, n: &i64) {
    let _ = (t, n);
}

#[derive(App, Default)]
struct Counter {
    #[tree]
    r#struct: Ui,
    #[state]
    r#state: Tally,
    #[bind(r#struct.r#type, with = show)]
    r#in: i64,
}

/// A kept raw field: its save key is `"r#type"`, the string the derive
/// restores by, so the two agree (the review's control saved
/// `{"r#type":5}` and restored it).
#[derive(Reloadable, Default)]
struct Saved {
    #[reload(keep)]
    r#type: i64,
}

fn main() {
    let c = Counter::default();
    let _ = (c.r#state.n, c.r#in);
    let _ = Pane::default();
    let _ = Saved::default().r#type;
}
