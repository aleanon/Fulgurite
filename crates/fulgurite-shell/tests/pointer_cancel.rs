//! **A cancelled gesture leaves nothing behind** — M96/T96.4
//! (`docs/plan-review-fixes-c2108d4e.md`, R-j-critic-2).
//!
//! `Event::PointerCancel` ends a gesture and activates nothing
//! (M44/T44.4): the pass clears the press and tells the capture holder,
//! which may keep drag state of its own. M44/T44.4's sweep reached the
//! press machinery and `ScrollView`'s bar; R5 found `PullToRefresh` held
//! 100 px down and armed through a cancel, so the next plain tap fired a
//! refresh the user had cancelled. The family is enumerated by
//! `scripts/check_pointer_cancel.sh` (every function that handles a
//! release handles a cancel or says why not); each widget that handles one
//! has its case here, marked `// cancel: <Type>`, so the check can hold
//! the case to the code.
//!
//! Each case presses, drags where the gesture has a drag, cancels, and
//! asserts what the gesture held is gone — and then, because a stale
//! state shows only when something later reads it, does the ordinary
//! next thing (a tap, a press and a move) and asserts it did not act on
//! the cancelled gesture. Each first asserts its press landed: taken, and
//! the capture on the node meant.

use fulgurite::{App as DeriveApp, Event, EventCtx, PointerButton, StaticTree, Widget};
use fulgurite_shell::Host;
use fulgurite_widgets::ops::{Fixed, Label};
use fulgurite_widgets::{DataGrid, PullToRefresh, ScrollView, SearchField, Toast, Video};

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct Ui {
    #[widget_id("pull")]
    pull: PullToRefresh<Label>,
    #[widget_id("toast")]
    toast: Toast,
    #[widget_id("search")]
    search: SearchField,
    #[widget_id("scroll")]
    scroll: ScrollView<Fixed>,
    #[widget_id("grid")]
    grid: DataGrid<Label<String>, (), 2>,
    #[widget_id("video")]
    video: Video<App>,
    #[widget_id("floor")]
    floor: Fixed,
}

#[derive(DeriveApp, Default)]
struct App {
    #[tree]
    ui: Ui,
    #[allow(dead_code)]
    seeks: Vec<f32>,
}

fn bind(l: &mut Label<String>, i: usize, _: &()) {
    l.set(format!("row {i}"));
}

fn seek(s: &mut App, cx: &EventCtx) {
    if let Some(f) = fulgurite_widgets::seek_fraction(cx) {
        s.seeks.push(f);
    }
}

fn host() -> Host<App> {
    use fulgurite::style::{Length, Patch, Rule, Selector};
    let mut app = App::default();
    app.ui.pull = PullToRefresh::new(Label::new("pull me down"));
    app.ui.toast = Toast::new("Saved");
    app.ui.toast.closable = true;
    app.ui.search = SearchField::new("query");
    app.ui.scroll = ScrollView::new(Fixed { w: 100.0, h: 2000.0 });
    app.ui.grid = DataGrid::new(["Name", "Size"], 100, 24.0, bind);
    app.ui.video = Video::new(fulgurite::display::ImageId(5), fulgurite::Size { w: 96.0, h: 96.0 });
    app.ui.video.on_seek = Some(seek);
    app.ui.video.duration_ms = 400;
    app.ui.floor = Fixed { w: 300.0, h: 200.0 };
    let mut h: Host<App> = Host::new(app, 400, 1400);
    static SHEET: [Rule; 4] = [
        Rule::new(Selector::Id("pull"), Patch::new().width(Length::Fixed(240.0)).height(Length::Fixed(160.0))),
        Rule::new(Selector::Id("toast"), Patch::new().width(Length::Fixed(240.0))),
        Rule::new(Selector::Id("scroll"), Patch::new().width(Length::Fixed(240.0)).height(Length::Fixed(160.0))),
        Rule::new(Selector::Id("grid"), Patch::new().width(Length::Fixed(380.0)).height(Length::Fixed(240.0))),
    ];
    h.set_stylesheet(&SHEET);
    h.pump();
    h
}

fn at(id: &str) -> usize {
    fulgurite::style::index_of_wid(<Ui as Widget>::SUB_TABLE, id).unwrap_or_else(|| panic!("no #{id}"))
}

fn rect(h: &Host<App>, id: &str) -> [f32; 4] {
    let s = h.states[at(id)];
    [s.pos.x, s.pos.y, s.pos.x + s.size.w, s.pos.y + s.size.h]
}

fn down(h: &mut Host<App>, x: f32, y: f32) -> bool {
    h.post(Event::PointerDown { x, y, button: PointerButton::Left, clicks: 1 });
    h.pump()
}

fn up(h: &mut Host<App>, x: f32, y: f32) -> bool {
    h.post(Event::PointerUp { x, y, button: PointerButton::Left });
    h.pump()
}

#[allow(dead_code)] // the drag cases are R-j-critic-2's commit
fn mv(h: &mut Host<App>, x: f32, y: f32) {
    h.post(Event::PointerMove { x, y });
    h.pump();
}

fn cancel(h: &mut Host<App>, x: f32, y: f32) {
    h.post(Event::PointerCancel { x, y });
    h.pump();
}

/// Setup: the press at (x, y) was taken and `id`'s node (or a part of it)
/// holds the pointer.
fn pressed(h: &mut Host<App>, id: &str, x: f32, y: f32) {
    let took = down(h, x, y);
    let mut inside = fulgurite::style::subtree_range(<Ui as Widget>::SUB_TABLE, at(id));
    let cap = h.input.capture.map(|c| c as usize);
    assert!(took, "setup: the press on #{id} was not taken");
    assert!(cap.is_some_and(|c| inside.any(|k| k == c)), "setup: #{id} does not hold the pointer ({cap:?})");
}

/// A closable toast's ×: a press on it, a cancel, and then a release over
/// it from a press that began elsewhere must not close it. Accept: a
/// press and release on the × closes it.
// cancel: Toast
#[test]
fn a_cancelled_press_on_a_toasts_close_closes_nothing() {
    let mut h = host();
    let r = rect(&h, "toast");
    let (x, y) = (r[2] - 10.0, (r[1] + r[3]) / 2.0);
    pressed(&mut h, "toast", x, y);
    cancel(&mut h, x, y);
    // A press on nothing (the floor), released over the ×.
    let f = rect(&h, "floor");
    down(&mut h, f[0] + 10.0, f[1] + 10.0);
    up(&mut h, x, y);
    let shown = h.app.ui.toast.is_shown();
    println!("after a cancelled press on the × and a release over it from elsewhere: shown {shown} (bound true)");
    assert!(shown, "a release over the × closed the toast after a cancelled press on it");
    down(&mut h, x, y);
    up(&mut h, x, y);
    assert!(!h.app.ui.toast.is_shown(), "accept: a press and release on the × did not close it");
}

/// A search field's clear button, the same shape.
// cancel: SearchField
#[test]
fn a_cancelled_press_on_a_search_fields_clear_clears_nothing() {
    let mut h = host();
    let r = rect(&h, "search");
    let (x, y) = (r[2] - 10.0, (r[1] + r[3]) / 2.0);
    pressed(&mut h, "search", x, y);
    cancel(&mut h, x, y);
    let f = rect(&h, "floor");
    down(&mut h, f[0] + 10.0, f[1] + 10.0);
    up(&mut h, x, y);
    let text = h.app.ui.search.field.as_str().to_string();
    println!("after a cancelled press on the × and a release over it from elsewhere: text {text:?} (bound \"query\")");
    assert_eq!(text, "query", "a release over the × cleared the field after a cancelled press on it");
    down(&mut h, x, y);
    up(&mut h, x, y);
    assert_eq!(h.app.ui.search.field.as_str(), "", "accept: a press and release on the × did not clear it");
}
