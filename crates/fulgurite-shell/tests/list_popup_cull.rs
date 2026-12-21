//! **A popup in a `List` row the surface does not show** — M104/T104.12
//! (#14).
//!
//! `List::paint` culls a row whose box starts at or below the surface's
//! bottom, and a popup joins the overlay list only when its own `paint`
//! runs and defers it. So an open `Anchor::At` popup in such a row was
//! laid out at its anchor, on screen, and never deferred, drawn or hit: a
//! press on it read as an outside press. The issue's own tree (a column
//! with a full-height `ScrollView` and then the popup) does not show it;
//! a `List` row does, and that is what this pins.
//!
//! Through a `Session`, whose painter declares the surface, so the cull
//! is live. Rows are 30 px in a 200 px window, and the popup sits at
//! (50, 50) whichever row holds it. Both directions: a row that floats
//! nothing past the surface is still culled. Injections, in the commit:
//! `paint` ignoring the rows `place` recorded; `place` recording nothing.

use fulgurite::display::Cmd;
use fulgurite::event::EventCtx;
use fulgurite::hatch::List;
use fulgurite::prelude::*;
use fulgurite::style::{Patch, Rule, Selector};
use fulgurite::{Color, Event};
use fulgurite_shell::session::{Crashing, Local, Session};
use fulgurite_shell::Host;
use fulgurite_widgets::prelude::*;
use fulgurite_widgets::{Anchor, Popup, ScrollView};

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct RowW {
    lab: Label<String>,
    pop: Popup<Button<App>>,
}

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct Ui {
    /// A list longer than the window scrolls: its rows below the window
    /// are laid out at their full height, where they are.
    #[widget_id("sv")]
    sv: ScrollView<List<RowW>>,
}

#[derive(DeriveApp, Default)]
struct App {
    #[tree]
    ui: Ui,
    clicks: u32,
}

const W: u32 = 300;
const H: u32 = 200;
const ROW: f32 = 30.0;

fn row(k: usize, open: bool) -> RowW {
    let mut r = RowW { lab: Label::new(format!("row {k}")), ..RowW::default() };
    r.pop.open = open;
    r.pop.anchor = Anchor::At { x: 50, y: 50 };
    r.pop.content.label = "go";
    r.pop.content.on_click = Some(|a: &mut App, _: &EventCtx| a.clicks += 1);
    r
}

/// `rows` rows, the last one holding the open popup.
fn session(rows: usize) -> Local<App, Crashing> {
    session_gap(rows, 0.0)
}

fn session_gap(rows: usize, gap: f32) -> Local<App, Crashing> {
    let mut a = App::default();
    a.ui.sv = ScrollView::new(List::new((0..rows).map(|k| row(k, k + 1 == rows)).collect()));
    a.ui.sv.content.spacing = gap;
    let mut h: Host<App> = Host::new(a, W, H);
    h.set_stylesheet(&[
        Rule::new(Selector::Kind("label"), Patch::new().height(Length::Fixed(ROW))),
        Rule::new(Selector::Kind("button"), Patch::new().width(Length::Fixed(80.0)).height(Length::Fixed(40.0))),
    ]);
    let mut s = Local::from_host(h, "list-popup", Color(255, 255, 255, 255), Crashing);
    s.frame(0.0, W, H);
    s.frame(0.0, W, H);
    s
}

fn texts(s: &Local<App, Crashing>) -> Vec<String> {
    let l = &s.host.list;
    l.cmds
        .iter()
        .filter_map(|c| match c {
            Cmd::Text { text, .. } => Some(l.str_of(*text).to_string()),
            _ => None,
        })
        .collect()
}

/// Where the popup's row starts, as laid out.
fn popup_row_y(s: &Local<App, Crashing>) -> f32 {
    let l = &s.host.app.ui.sv.content;
    l.item_state(l.len() - 1, 0).pos.y
}

fn press(s: &mut Local<App, Crashing>) -> u32 {
    let (x, y) = (70.0, 60.0);
    s.post(Event::PointerMove { x, y });
    s.post(Event::PointerDown { x, y, button: fulgurite::PointerButton::Left, clicks: 1 });
    s.post(Event::PointerUp { x, y, button: fulgurite::PointerButton::Left });
    s.frame(0.0, W, H);
    s.host.app.clicks
}

#[test]
fn a_popup_in_a_row_below_the_surface_is_drawn_and_hit() {
    // A row on screen (y=60), one that reaches onto it (y=180, ending at
    // 210), and two that start below it (y=210, y=270).
    for (rows, want) in [(3, 60.0), (7, 180.0), (8, 210.0), (10, 270.0)] {
        let mut s = session(rows);
        let start = popup_row_y(&s);
        assert_eq!(start, want, "setup: the popup's row is not where the case needs it");
        let drawn = texts(&s).iter().any(|t| t == "go");
        let clicks = press(&mut s);
        println!("popup row starting at y={start} in a {H} px window: drawn {drawn}, clicks {clicks} (want true, 1)");
        assert!(drawn, "the popup in a row starting at y={start} was not drawn");
        assert_eq!(clicks, 1, "a press on the popup in a row starting at y={start} did not land");
    }
}

/// **A negative gap**: the rows overlap, so the walk is not halved and
/// visits every row, and the cull's own test is what must let the popup's
/// row through. Its row starts at y=261.
#[test]
fn a_popup_row_below_the_surface_in_an_overlapping_list_is_hit() {
    let mut s = session_gap(10, -1.0);
    let start = popup_row_y(&s);
    assert_eq!(start, 261.0, "setup: the popup's row is not below the surface");
    let drawn = texts(&s).iter().any(|t| t == "go");
    let clicks = press(&mut s);
    println!("gap -1, popup row starting at y={start}: drawn {drawn}, clicks {clicks} (want true, 1)");
    assert!(drawn && clicks == 1, "the popup in an overlapping list's row below the surface was lost");
}

/// **The cull still culls.** `List::paint` straight into a list that
/// declares the 300 x 200 surface, the way a session's painter does (the
/// session's own frame drops what falls outside the surface, so it cannot
/// show what the list emitted). With the popup's row at y=270, the rows
/// between the surface's bottom and it float nothing and emit nothing; the
/// popup's row is walked.
#[test]
fn rows_below_the_surface_that_float_nothing_are_still_culled() {
    culled(0.0);
    // Overlapping rows: the walk visits every row, so the cull's own test
    // is all that keeps rows 7 and 8 out.
    culled(-1.0);
}

fn culled(gap: f32) {
    use fulgurite::display::DisplayList;
    use fulgurite::widget::Node;
    let s = session_gap(10, gap);
    let i = fulgurite::style::index_of_wid(<Ui as Widget>::SUB_TABLE, "sv").unwrap() + 1;
    let mut l = DisplayList::new();
    l.set_bounds(Some([0.0, 0.0, W as f32, H as f32]));
    s.host.app.ui.sv.content.paint(&s.host.states, i, &mut l);
    let t: Vec<String> = l
        .cmds
        .iter()
        .filter_map(|c| match c {
            Cmd::Text { text, .. } => Some(l.str_of(*text).to_string()),
            _ => None,
        })
        .collect();
    println!("gap {gap}: List::paint with the popup's row at y={} emits {t:?}", popup_row_y(&s));
    for k in 0..7 {
        assert!(t.contains(&format!("row {k}")), "setup: row {k}, on screen, was not painted");
    }
    // The popup's row was walked: its popup, refused a deferral by a bare
    // list, painted inline. (Its own label is past the surface's bottom,
    // and a label culls itself there.)
    assert!(t.contains(&"go".to_string()), "the row holding the popup was culled");
    for k in [7, 8] {
        assert!(!t.contains(&format!("row {k}")), "row {k}, below the surface and floating nothing, was painted");
    }
}

