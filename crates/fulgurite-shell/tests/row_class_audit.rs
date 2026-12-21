//! **The agent's per-row audit reads the style a row's class picks** —
//! M104 (GitHub #8, `docs/plan-issues-m104.md`, T104.6's last paragraph).
//!
//! T104.6 gave a `Repeat`'s row root dynamic classes, and the arena
//! cascades the template once per combination of them
//! (`Arena::style_for`). The agent's per-row audit (M102/T102.3) still
//! read the shared style row, so a class rule that hides a row's node did
//! not hide it from the audit: a button the sheet hides on the rows its
//! data marks was reported as unwired there too.
//!
//! Four rows, every button unwired; the odd rows carry `hidden`, and
//! `.hidden > button { visible: false; }` hides their buttons. `ui.lint`'s
//! `W1014` must name rows 0 and 2 and no other. Then the accept direction:
//! with no row hidden, all four are named.

use std::sync::atomic::{AtomicBool, Ordering};

use fulgurite::prelude::*;
use fulgurite::repeat::Repeat;
use fulgurite::style::{Classes, Rule};
use fulgurite::include_lss;
use fulgurite_shell::program::application;
use fulgurite_shell::session::{Crashing, Local, Offscreen, Session};
use fulgurite_widgets::prelude::*;
use serde_json::Value;

/// Whether the bind hides the odd rows. A bind is a `fn` and cannot
/// capture; only this test reads it.
static HIDE_ODD: AtomicBool = AtomicBool::new(true);

#[derive(StaticTree, Default)]
#[widget(row, spacing = 2.0, classes = bits)]
#[widget_class(dynamic("hidden"))]
struct Item {
    bits: Classes,
    name: Label,
    #[widget_id("go")]
    go: Button<App>,
}

fn bind_item(row: &mut Item, i: usize, _: &()) {
    row.name.set("row");
    row.go.on_click = None;
    row.bits = Classes::NONE.with(0, HIDE_ODD.load(Ordering::Relaxed) && i % 2 == 1);
}

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct Ui {
    #[widget_id("rows")]
    rows: Repeat<Item, ()>,
}

#[derive(DeriveApp, Default)]
struct App {
    #[tree]
    ui: Ui,
}

const SHEET: &[Rule] = include_lss!(Ui, "row_class_audit.lss");

/// `ui.lint`'s `W1014` rows on `#rows`, in order.
fn unwired_rows() -> Vec<u64> {
    let program = application(|| {
        let mut a = App::default();
        a.ui.rows = Repeat::new(4, 30.0, bind_item);
        a
    })
    .size(300, 200)
    .style(|_: &App| SHEET.to_vec());
    let mut s = Local::from_program(program, Crashing);
    let mut screen = Offscreen::new(300, 200, None);
    s.frame(0.0, 300, 200);
    s.frame(0.0, 300, 200);
    s.agent_frame_done(Default::default());
    let r: Value = serde_json::from_str(&s.agent(r#"{"jsonrpc":"2.0","id":1,"method":"ui.lint","params":{}}"#, &mut screen))
        .expect("JSON");
    assert!(r["result"]["findings"].is_array(), "setup: ui.lint answered no findings list: {r}");
    assert_eq!(s.host.app.ui.rows.window_len(), 4, "setup: four rows were not materialized");
    let mut rows: Vec<u64> = r["result"]["findings"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|f| f["code"] == "W1014" && f["wid"] == "rows")
        .filter_map(|f| f["row"].as_u64())
        .collect();
    rows.sort_unstable();
    rows
}

#[test]
fn a_row_its_class_hides_is_not_audited() {
    HIDE_ODD.store(true, Ordering::Relaxed);
    let hidden = unwired_rows();
    println!("odd rows hidden by `.hidden > button`: W1014 on rows {hidden:?} (want [0, 2])");
    assert_eq!(hidden, [0, 2], "the audit read the template's style row, not the one the row's class picks");

    HIDE_ODD.store(false, Ordering::Relaxed);
    let all = unwired_rows();
    println!("no row hidden: W1014 on rows {all:?} (want [0, 1, 2, 3])");
    assert_eq!(all, [0, 1, 2, 3], "an unwired row whose class hides nothing went unreported");
}

#[test]
fn include_lss_and_load_agree_on_the_row_class_audit_sheet() {
    let path = format!("{}/tests/row_class_audit.lss", env!("CARGO_MANIFEST_DIR"));
    let read = fulgurite_shell::lss::load(path, None).expect("row_class_audit.lss");
    println!("{} rules", read.len());
    assert_eq!(SHEET, &read[..]);
}
