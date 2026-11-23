//! **A row whose bind wrote new text is laid out again** — M57/A5
//! (`docs/plan-widget-fixes.md`).
//!
//! A `Repeat`'s rows are not in the table: each is laid out at its own
//! local index `0`. The derive's clean-subtree skip asked the frame's
//! dirty set — which is indexed by the *table* — whether that row's
//! range was clean, and so was really asking about the main table's
//! first few nodes. They are nearly always clean, so a row the bind had
//! just rewritten kept last frame's size. The audit met it in a
//! scrolled `DataGrid`: "11 KB" drawn in the 37 px box "1 KB" had been
//! given (`docs/widget-audit.md` X3).
//!
//! **Why three labels in front of the list.** The row's local range is
//! `0..2`; the list itself is marked when it scrolls. If the list sat at
//! index 1, its own mark would intersect `0..2` by coincidence and the
//! row would be laid out for the wrong reason — so the list is pushed
//! past the row's range, which is where a real screen's repeaters are.
// A test target is its own crate root, so the library's Android allow of
// `missing_const_for_thread_local` does not reach it (R-g-close-62;
// the reason is at the library root's attribute, R-g-close-54).
#![cfg_attr(target_os = "android", allow(clippy::missing_const_for_thread_local))]

use fulgurite::invalidate::{Boundaries, Invalidation};
use fulgurite::repeat::Repeat;
use fulgurite::style::{cascade_deep, Length, Patch, Rule, Selector, Stylesheet};
use fulgurite::widget::Node;
use fulgurite::{Constraints, EventCtx, LayoutCx, NodeState, Point, StaticTree, Style, Widget};
use fulgurite_widgets::prelude::*;

const ROW_H: f32 = 24.0;
const ROWS: usize = 40;

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct Row {
    #[widget_id("cell")]
    cell: Label<String>,
}

/// Text whose length depends on the row, so a scroll changes every
/// visible row's width.
fn text_of(i: usize) -> String {
    "x".repeat(1 + i % 7)
}

fn bind(r: &mut Row, i: usize, _: &()) {
    r.cell.set(text_of(i));
}

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct Ui {
    a: Label,
    b: Label,
    c: Label,
    #[widget_id("list")]
    list: Repeat<Row, ()>,
}

const VIEW: Constraints = Constraints { min_w: 0.0, max_w: 300.0, min_h: 0.0, max_h: 600.0 };

fn list_index() -> usize {
    fulgurite::style::index_of_wid(Ui::SUB_TABLE, "list").unwrap()
}

fn frame(ui: &mut Ui, styles: &[Style], st: &mut [NodeState], inval: &Boundaries<16>) {
    let mut m = fulgurite::cx::BlockMetrics;
    let mut cx = LayoutCx::with_changed(&mut m, inval.view());
    Node::layout(ui, &mut cx, VIEW, styles, st, 0);
    Node::place(ui, Point { x: 0.0, y: 0.0 }, styles, st, 0);
}

#[test]
fn a_scrolled_row_is_laid_out_for_its_new_text() {
    let mut ui = Ui { list: Repeat::new(ROWS, ROW_H, bind), ..Default::default() };
    let sheet = [Rule::new(Selector::Id("list"), Patch::new().width(Length::Fixed(300.0)).height(Length::Fixed(240.0)))];
    let mut styles = vec![Style::default(); Ui::NODE_COUNT];
    cascade_deep(&mut ui, Stylesheet::new(&sheet), &mut styles);
    let mut st = vec![NodeState::default(); Ui::NODE_COUNT];
    let li = list_index();
    assert!(li >= Row::NODE_COUNT, "setup: the list at {li} overlaps a row's local range 0..{}", Row::NODE_COUNT);

    // Frame 1: everything laid out.
    let mut inval = Boundaries::<16>::default();
    frame(&mut ui, &styles, &mut st, &inval);

    // Scroll by three rows (a ring rebinds only the slots that changed,
    // so one row would leave one stale row to find), and mark only the list — what the host does
    // for a consumed wheel.
    let ev = fulgurite::Event::Scroll { x: 10.0, y: st[li].pos.y + 10.0, dx: fulgurite::Pan::ZERO, dy: -3.0 * ROW_H };
    assert!(Node::on_event(&mut ui.list, &ev, &EventCtx::for_event(li as u32, ev)), "setup: the wheel was not taken");
    inval.clear();
    inval.mark(li..li + 1);
    frame(&mut ui, &styles, &mut st, &inval);
    assert!(ui.list.first_row() > 0, "setup: the scroll did not move the window");

    let mut wrong = Vec::new();
    for k in 0..ui.list.window_len() {
        let row = ui.list.first_row() + k;
        // `k` is the offset into the visible window, not the row
        // number; template node 1 is the label (0 is the row's column).
        let s = ui.list.instance_state(k, 1);
        // BlockMetrics: 0.5 em per character at the label's size.
        let want = text_of(row).len() as f32 * 0.5 * s.font_size;
        if (s.size.w - want).abs() > 0.5 {
            wrong.push(format!("row {row}: text {:?} is {} wide, laid out {}", text_of(row), want, s.size.w));
        }
    }
    println!("{} visible rows checked; {} with a stale width", ui.list.window_len(), wrong.len());
    assert!(wrong.is_empty(), "rows kept last frame's layout:\n{}", wrong.join("\n"));
}

// ---- A bind is lent the state: M92/T92.90 ----------------------------

/// What a row reads. Not `()`, so only a context that lends one binds.
struct Words {
    words: [&'static str; 3],
}

// Per thread, not a `static`: `cargo test` runs this file's tests on
// parallel threads in one process, and the should-panic tests below bind
// through the same `fn`, so a shared counter counted their binds as this
// test's (4 runs in 200 red under `scripts/test_crates.sh`; nextest runs
// each test in its own process and never saw it).
thread_local! {
    static BINDS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

fn binds() -> usize {
    BINDS.with(std::cell::Cell::get)
}

fn bind_word(r: &mut Row, i: usize, s: &Words) {
    BINDS.with(|b| b.set(b.get() + 1));
    r.cell.set(s.words[i % 3].into());
}

fn lay(list: &mut Repeat<Row, Words>, st: &mut [NodeState], lent: Option<&Words>) {
    let styles = [Style { width: Length::Fixed(200.0), height: Length::Fixed(3.0 * ROW_H), ..Style::default() }];
    let mut m = fulgurite::cx::BlockMetrics;
    // No row is marked, as on a bounded frame that reached the list
    // through a sibling: what lays a row out again is the list's own
    // answer.
    let mut cx = LayoutCx::with_changed(&mut m, fulgurite::invalidate::Changed::NONE);
    if let Some(w) = lent {
        cx = cx.with_state(w);
    }
    Node::layout(list, &mut cx, VIEW, &styles, st, 0);
    Node::place(list, Point { x: 0.0, y: 0.0 }, &styles, st, 0);
}

/// Each shown row's text, and the width its label was laid out at.
fn words(list: &Repeat<Row, Words>) -> Vec<(String, f32)> {
    (0..3).map(|k| (list.instance(k).cell.as_str().to_owned(), list.instance_state(k, 1).size.w)).collect()
}

fn texts(list: &Repeat<Row, Words>) -> Vec<String> {
    words(list).into_iter().map(|w| w.0).collect()
}

/// A hand-built context lends the state with `LayoutCx::with_state`, and
/// **a pass lent none binds nothing**: the rows it finds are the rows the
/// last lent pass bound, so they are kept. That is the case for a caller
/// that lays a node out between frames and has no application to borrow.
#[test]
fn a_pass_lent_no_state_keeps_the_rows_the_last_one_bound() {
    let mut list = Repeat::new(3, ROW_H, bind_word);
    let mut st = [NodeState::default()];
    let a = Words { words: ["ada", "bo", "cy"] };
    BINDS.with(|b| b.set(0));
    lay(&mut list, &mut st, Some(&a));
    let bound = binds();
    assert!(bound >= 3, "setup: the lent pass bound {bound} rows, fewer than the three shown");
    assert_eq!(texts(&list), ["ada", "bo", "cy"], "the lent state did not reach the bind");

    lay(&mut list, &mut st, None);
    println!("binds: {bound} on the lent pass, {} more on the pass lent nothing (bound 0)", binds() - bound);
    assert_eq!(binds(), bound, "a pass lent no state ran the bind");
    assert_eq!(texts(&list), ["ada", "bo", "cy"], "the rows changed on a pass that bound nothing");

    // A moved generation waits for a pass that can bind: it is not
    // consumed by the one that cannot. The rows are containers, so one
    // that is bound and not laid out again keeps the box of its old text
    // (M41/T41.3's shape), and the widths say which happened.
    let b = Words { words: ["a much longer word", "another long one", "and a third"] };
    let before = words(&list);
    list.generation += 1;
    lay(&mut list, &mut st, None);
    lay(&mut list, &mut st, Some(&b));
    let after = words(&list);
    println!("first row: {:?} before, {:?} after (bound: wider)", before[0], after[0]);
    assert_eq!(after[0].0, "a much longer word", "the next lent pass did not bind the new data");
    assert!(after[0].1 > before[0].1 * 3.0, "the row was bound and kept its old box: the moved generation was consumed by the pass that could not bind");
}

/// The other direction: a window the last lent pass did not bind is
/// refused, by name, because its rows would be drawn unfilled.
#[test]
#[should_panic(expected = "this layout was lent no `repeat_rebind::Words`")]
fn a_first_layout_lent_no_state_is_refused() {
    let mut list = Repeat::new(3, ROW_H, bind_word);
    lay(&mut list, &mut [NodeState::default()], None);
    let _ = texts(&list);
}

#[test]
#[should_panic(expected = "a row needs binding")]
fn a_scrolled_window_lent_no_state_is_refused() {
    let mut list = Repeat::new(30, ROW_H, bind_word);
    let mut st = [NodeState::default()];
    lay(&mut list, &mut st, Some(&Words { words: ["ada", "bo", "cy"] }));
    list.scroll = 5.0 * ROW_H;
    lay(&mut list, &mut st, None);
}
