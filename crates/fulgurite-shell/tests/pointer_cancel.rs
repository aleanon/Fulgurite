//! **A cancelled gesture leaves nothing behind** — M96/T96.4
//! (`docs/plan-review-fixes-c2108d4e.md`, R-j-critic-2).
//!
//! `Event::PointerCancel` ends a gesture and activates nothing
//! (M44/T44.4): the pass clears the press and tells the capture holder,
//! which may keep drag state of its own. M44/T44.4's sweep reached the
//! press machinery and `ScrollView`'s bar; R5 found `PullToRefresh` held
//! 100 px down and armed through a cancel, so the next plain tap fired a
//! refresh the user had cancelled. The family is enumerated by
//! `tools/source-index/tests/pointer_cancel.rs` (M98/T98.13, in `just
//! scans`: every function handed an event that names a release names a
//! cancel or says why not); each widget that names one has its case here,
//! marked `// cancel: <Type>`, so the scan can hold the case to the code --
//! except `ScrollView` and `DataGrid`, whose markers are on the event
//! matrix's `cancel` sweep since it presses their thumbs (M98/T98.17); the
//! cases below for those two are kept as direct ones.
//!
//! Each case presses, drags where the gesture has a drag, cancels, and
//! asserts what the gesture held is gone — and then, because a stale
//! state shows only when something later reads it, does the ordinary
//! next thing (a tap, a press and a move) and asserts it did not act on
//! the cancelled gesture. Each first asserts its press landed: taken, and
//! the capture on the node meant.

use fulgurite::display::Cmd;
use fulgurite::{App as DeriveApp, Event, EventCtx, PointerButton, StaticTree, TouchPhase, Widget};
use fulgurite_shell::Host;
use fulgurite_widgets::ops::{Button, Fixed, Label};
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
    scroll: ScrollView<Tall>,
    #[widget_id("grid")]
    grid: DataGrid<Label<String>, (), 2>,
    #[widget_id("video")]
    video: Video<App>,
    #[widget_id("floor")]
    floor: Fixed,
}

/// A scroller's content: a tall block and a button below the fold.
#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct Tall {
    top: Fixed,
    #[widget_id("below")]
    below: Button<App>,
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
    app.ui.scroll = ScrollView::new(Tall::default());
    app.ui.scroll.content.top = Fixed { w: 100.0, h: 2000.0 };
    app.ui.scroll.content.below.label = "Below";
    app.ui.scroll.content.below.on_click = Some(|_, _| {});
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

/// R-j-critic-2 itself, the probe's three shapes. A pointer pull, a touch
/// pull, and the tap after a cancelled touch pull.
// cancel: PullToRefresh
#[test]
fn a_cancelled_pull_springs_back_and_never_refreshes() {
    let mut h = host();
    let r = rect(&h, "pull");
    let (x, y) = (r[0] + 40.0, r[1] + 20.0);
    pressed(&mut h, "pull", x, y);
    mv(&mut h, x, y + 200.0);
    assert!(h.app.ui.pull.is_armed(), "setup: a 200 px drag did not arm the pull");
    cancel(&mut h, x, y + 200.0);
    let after_cancel = h.app.ui.pull.pull();
    // An unrelated tap elsewhere, then a plain tap on the content.
    let f = rect(&h, "floor");
    down(&mut h, f[0] + 10.0, f[1] + 10.0);
    up(&mut h, f[0] + 10.0, f[1] + 10.0);
    down(&mut h, x, y);
    up(&mut h, x, y);
    let fired = h.app.ui.pull.take_triggered();
    println!("pointer pull: pull {after_cancel} after the cancel (bound 0); a later plain tap refreshed {fired} (bound false)");
    assert_eq!(after_cancel, 0.0, "a cancelled pull stayed pulled");
    assert!(!fired, "the tap after a cancelled pull refreshed");

    // The touch path: Begin, Move, Cancel, and a plain tap after.
    let mut h = host();
    h.post(Event::Touch { id: 1, x, y, phase: TouchPhase::Begin });
    h.pump();
    h.post(Event::Touch { id: 1, x, y: y + 200.0, phase: TouchPhase::Move });
    h.pump();
    assert!(h.app.ui.pull.is_armed(), "setup: a touch drag did not arm the pull");
    h.post(Event::Touch { id: 1, x, y: y + 200.0, phase: TouchPhase::Cancel });
    h.pump();
    let after_cancel = h.app.ui.pull.pull();
    h.post(Event::Touch { id: 2, x, y, phase: TouchPhase::Begin });
    h.post(Event::Touch { id: 2, x, y, phase: TouchPhase::End });
    h.pump();
    let fired = h.app.ui.pull.take_triggered();
    println!("touch pull: pull {after_cancel} after the cancel (bound 0); the next tap refreshed {fired} (bound false)");
    assert_eq!(after_cancel, 0.0, "a cancelled touch pull stayed pulled");
    assert!(!fired, "the tap after a cancelled touch pull refreshed");

    // Accept: the same pull released, not cancelled, refreshes.
    let mut h = host();
    pressed(&mut h, "pull", x, y);
    mv(&mut h, x, y + 200.0);
    up(&mut h, x, y + 200.0);
    assert!(h.app.ui.pull.take_triggered(), "accept: a released pull did not refresh");
}

/// The bar's grab (M44/T44.4 built the arm; nothing tested it). A grab
/// in progress is the user's and wins over a reveal request
/// (`docs/reveal-decision.md`), so a grab a cancel left behind showed as a
/// scroller that never again brought a focused control into view: a press
/// on the bar, a drag, a cancel, and then Tab to a button below the fold
/// must still scroll to it.
#[test]
fn a_cancelled_bar_drag_lets_go_of_the_bar() {
    let mut h = host();
    let r = rect(&h, "scroll");
    // The bar is at the right edge; its thumb at the top.
    let (bx, by) = (r[2] - 3.0, r[1] + 10.0);
    pressed(&mut h, "scroll", bx, by);
    mv(&mut h, bx, by + 40.0);
    let dragged = h.app.ui.scroll.scroll;
    assert!(dragged > 0.0, "setup: dragging the bar did not scroll");
    cancel(&mut h, bx, by + 40.0);
    h.app.ui.scroll.scroll = 0.0;
    h.invalidate_all();
    h.pump();
    // Tab until the button below the fold has focus: focus moving by the
    // keyboard owes a reveal (M95/T95.8).
    let b = at("below") as u32;
    let mut tabs = 0;
    while h.input.focus != Some(b) && tabs < 12 {
        h.post(Event::Key { key: fulgurite::event::Key::Tab, down: true });
        h.pump();
        h.post(Event::Key { key: fulgurite::event::Key::Tab, down: false });
        h.pump();
        tabs += 1;
    }
    let took = h.input.focus == Some(b);
    let after = h.app.ui.scroll.scroll;
    println!("bar dragged to {dragged}; after a cancel, Tab ({tabs} presses) to a button below the fold: focused {took}, scroll 0 -> {after} (bound > 0)");
    assert!(took, "setup: Tab never reached the button below the fold");
    assert!(after > 0.0, "the bar stayed grabbed through a cancel: the scroller refused to reveal the focused button");
}

/// The grid's thumb (R5's likely sibling, `grid.rs`): a drag on the thumb,
/// cancelled, then a press and a move on a cell — which gives the grid
/// the pointer again — must not scroll the rows by the thumb's mapping.
/// `data_grid_b51.rs`'s release case, with a cancel for the release.
#[test]
fn a_cancelled_thumb_drag_lets_go_of_the_thumb() {
    let mut h = host();
    let g = rect(&h, "grid");
    let bars: Vec<[f32; 4]> = h
        .list
        .cmds
        .iter()
        .filter_map(|c| match c {
            Cmd::RoundedRect { rect, .. } if (rect[2] - rect[0] - 6.0).abs() < 0.01 && rect[0] >= g[0] && rect[2] <= g[2] => Some(*rect),
            _ => None,
        })
        .collect();
    assert_eq!(bars.len(), 2, "setup: the grid drew no scrollbar");
    let t = if bars[0][3] - bars[0][1] < bars[1][3] - bars[1][1] { bars[0] } else { bars[1] };
    let (x, y) = ((t[0] + t[2]) / 2.0, (t[1] + t[3]) / 2.0);
    pressed(&mut h, "grid", x, y);
    mv(&mut h, x, y + 40.0);
    let dragged = h.app.ui.grid.rows.scroll;
    assert!(dragged > 0.0, "setup: the thumb drag did not scroll");
    cancel(&mut h, x, y + 40.0);
    // A press on a cell in the second column (it changes the active cell,
    // so the grid takes it and holds the pointer), and a move.
    let each = h.app.ui.grid.column_width(g[2] - g[0]);
    let (cx, cy) = (g[0] + each * 1.5, g[1] + 60.0);
    down(&mut h, cx, cy);
    let held = h.input.capture;
    mv(&mut h, cx + 10.0, cy + 60.0);
    up(&mut h, cx + 10.0, cy + 60.0);
    let after = h.app.ui.grid.rows.scroll;
    println!("thumb dragged to {dragged}; a press and a move on a cell after the cancel leave {after} (bound {dragged}); capture after the press {held:?}");
    assert!(held.is_some(), "setup: the press on a cell did not give the grid the pointer, so no move could reach it");
    assert_eq!(after, dragged, "a press and a move on a cell after a cancelled thumb drag still dragged the rows");
}

/// The video's seek track (R5's likely sibling, `video.rs`): a drag
/// previews the knob where the pointer is, and a cancel must let the knob
/// go back to the video's position rather than stay at the preview.
// cancel: SeekTrack
#[test]
fn a_cancelled_scrub_drops_its_preview() {
    let mut h = host();
    let table = <Ui as Widget>::SUB_TABLE;
    let v = at("video");
    let ti = (v..v + 4).find(|&i| table[i].wid == "video-track").expect("the track");
    let s = h.states[ti];
    let (w, y) = (s.size.w, s.pos.y + s.size.h / 2.0);
    let px = |f: f32| s.pos.x + w * f;
    pressed(&mut h, "video", px(0.1), y);
    mv(&mut h, px(0.8), y);
    cancel(&mut h, px(0.8), y);
    // The knob is the track's last rounded rect: centred where it is drawn.
    h.invalidate_all();
    h.pump();
    let knob = h
        .list
        .cmds
        .iter()
        .filter_map(|c| match c {
            Cmd::RoundedRect { rect, .. } if rect[1] >= s.pos.y - 8.0 && rect[3] <= s.pos.y + s.size.h + 8.0 && (rect[2] - rect[0] - 14.0_f32.min(s.size.h)).abs() < 0.01 => Some((rect[0] + rect[2]) / 2.0),
            _ => None,
        })
        .next_back()
        .expect("setup: no knob drawn");
    let f = (knob - s.pos.x) / w;
    println!("knob at {f:.3} of the track after a drag to 0.8 and a cancel (bound: the video's position, 0.0 +- 0.05); seeks {:?}", h.app.seeks);
    assert!(f < 0.05, "the knob stayed at the cancelled drag's preview ({f:.3})");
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
