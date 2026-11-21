//! **Rows a finger can hit** — M92/T92.56 (R-g-widgets-7).
//!
//! A tree's rows (26 px), an option list's (30), a date picker's cells
//! (26 tall, 30 wide) and its month arrows (28), and a data grid's header
//! (28) were private constants under the 44 px a finger needs, and no
//! style reached them. The host sets a density now (`Host::set_density`);
//! each widget resolves its rows at layout and keeps them for its hit
//! test, which runs in `on_event`, where there is no context.
//!
//! Three things are held here, each printed beside its bound:
//!
//! 1. at [`TOUCH_DENSITY`] every row and cell is at least 44 px, and a
//!    press at the centre of row 3, at the touch pitch, lands on row 3
//!    (the hit test follows what was laid out, not the constant);
//! 2. at density 1.0 the same rows are the desktop metrics, so a desktop
//!    frame is unchanged (the goldens hold the pixels);
//! 3. the review's own showing: a tree at font size 28 has rows whose text
//!    does not overlap (26 px rows under a 33.6 px line did).

use fulgurite::cx::TOUCH_DENSITY;
use fulgurite::display::Cmd;
use fulgurite::style::{Patch, Rule, Selector};
use fulgurite::{App as DeriveApp, Event, StaticTree, Widget};
use fulgurite_shell::Host;
use fulgurite_widgets::ops::Label;
use fulgurite_widgets::{Branch, DatePicker};

type Tree = fulgurite_widgets::Tree<8>;
type OptionList = fulgurite_widgets::OptionList<4>;
type DataGrid = fulgurite_widgets::DataGrid<Label<String>, (), 2>;

/// A finger's target, in logical px (WCAG 2.5.5; Apple's 44 pt).
const TARGET: f32 = 44.0;

#[derive(StaticTree, Default)]
#[widget(column, spacing = 8.0)]
struct Ui {
    #[widget_id("tree")]
    tree: Tree,
    #[widget_id("list")]
    list: OptionList,
    #[widget_id("grid")]
    grid: DataGrid,
    #[widget_id("date")]
    date: DatePicker,
}

#[derive(DeriveApp, Default)]
struct App {
    #[tree]
    ui: Ui,
}

fn bind(l: &mut Label<String>, i: usize, _: &()) {
    l.set(format!("row {i}"));
}

const ROWS: [&str; 5] = ["src", "lib.rs", "main.rs", "tests", "README"];

/// `open`: the date picker's popup open, so its cells are laid out. An
/// open popup takes the next press elsewhere as a dismissal, so the taps
/// are made on a host with it closed.
fn host(density: f32, sheet: &[Rule], open: bool) -> Host<App> {
    let mut app = App::default();
    app.ui.tree = Tree::new(ROWS.iter().enumerate().map(|(k, r)| Branch::new(*r, (k % 3 != 0) as u8)));
    app.ui.list = OptionList::new(["Apple", "Banana", "Cherry", "Damson"]);
    app.ui.grid = DataGrid::new(["Name", "Size"], 4, 24.0, bind);
    if open {
        app.ui.date.open();
    }
    let mut h: Host<App> = Host::new(app, 420, 1400);
    h.set_density(density);
    if !sheet.is_empty() {
        h.set_stylesheet(sheet);
    }
    h.pump();
    h.pump();
    h
}

fn node(h: &Host<App>, wid: &str) -> fulgurite::NodeState {
    h.states[fulgurite::style::index_of_wid(<Ui as Widget>::SUB_TABLE, wid).unwrap()]
}

/// Each widget's row or cell extent as laid out: the tree's and the
/// list's from their own height over their rows; the grid's header from
/// where its body starts; the picker's cell from its pad.
fn extents(h: &Host<App>) -> Vec<(&'static str, f32)> {
    let t = node(h, "tree");
    let l = node(h, "list");
    let g = node(h, "grid");
    let body = h.states[fulgurite::style::index_of_wid(<Ui as Widget>::SUB_TABLE, "grid").unwrap() + 1];
    let pad = &h.app.ui.date.pad.content;
    vec![
        ("tree row", (t.size.h - t.pad.1 - t.pad.3) / ROWS.len() as f32),
        ("option row", (l.size.h - l.pad.1 - l.pad.3) / 4.0),
        ("grid header", body.pos.y - g.pos.y),
        ("date cell height", pad.cell_h()),
        ("date cell width", pad.cell_w()),
    ]
}

/// Press and release at `(x, y)`.
fn tap(h: &mut Host<App>, x: f32, y: f32) {
    h.post(Event::PointerDown { x, y, button: fulgurite::PointerButton::Left, clicks: 1 });
    h.pump();
    h.post(Event::PointerUp { x, y, button: fulgurite::PointerButton::Left });
    h.pump();
}

#[test]
fn at_touch_density_every_row_is_a_finger_wide_and_is_hit_where_it_is_drawn() {
    let h = host(TOUCH_DENSITY, &[], true);
    assert_eq!(h.density(), TOUCH_DENSITY, "setup: the density was not set");
    let mut short = Vec::new();
    for (what, px) in extents(&h) {
        println!("density {TOUCH_DENSITY}: {what} {px:.1} px (bound >= {TARGET})");
        if px < TARGET {
            short.push((what, px));
        }
    }
    assert!(short.is_empty(), "rows under a finger's {TARGET} px at the touch density: {short:?}");

    // A press at the centre of the tree's row 3, at the pitch it was laid
    // out at: the hit test must agree with the layout.
    let mut h = host(TOUCH_DENSITY, &[], false);
    let t = node(&h, "tree");
    let pitch = (t.size.h - t.pad.1 - t.pad.3) / ROWS.len() as f32;
    let (x, y) = (t.pos.x + 60.0, t.pos.y + t.pad.1 + pitch * 3.5);
    tap(&mut h, x, y);
    let chosen = h.app.ui.tree.take_chosen();
    println!("a press at the centre of tree row 3 (y {y:.1}, pitch {pitch:.1}): chosen {chosen:?} (want Some(3))");
    assert_eq!(chosen, Some(3), "a press at row 3's centre chose another row: the hit test is not the layout's");

    let l = node(&h, "list");
    let lp = (l.size.h - l.pad.1 - l.pad.3) / 4.0;
    let (x, y) = (l.pos.x + 60.0, l.pos.y + l.pad.1 + lp * 2.5);
    tap(&mut h, x, y);
    let picked = h.app.ui.list.take_picked();
    println!("a release at the centre of option row 2 (y {y:.1}, pitch {lp:.1}): picked {picked:?} (want Some(2))");
    assert_eq!(picked, Some(2), "a release at option row 2's centre picked another row");
}

/// The accept direction: at density 1.0 every extent is the desktop
/// metric it was before T92.56.
#[test]
fn at_density_one_every_row_is_the_desktop_metric() {
    let h = host(1.0, &[], true);
    let want = [26.0, 30.0, 28.0, 26.0, 30.0];
    for ((what, px), want) in extents(&h).into_iter().zip(want) {
        println!("density 1.0: {what} {px:.1} px (want {want})");
        assert_eq!(px, want, "{what} at density 1.0 is {px} px, not the desktop's {want}");
    }
}

/// **R-g-widgets-7's own showing**: a tree at font size 28 has rows whose
/// text does not overlap. Each row's text is placed from its row's centre
/// to its bottom, so 26 px rows under a 33.6 px line overlapped by 7.6 px.
#[test]
fn a_tree_at_font_size_28_has_rows_that_do_not_overlap() {
    let sheet = [Rule::new(Selector::Id("tree"), Patch::new().font_size(28.0))];
    let h = host(1.0, &sheet, false);
    let t = node(&h, "tree");
    assert_eq!(h.styles[fulgurite::style::index_of_wid(<Ui as Widget>::SUB_TABLE, "tree").unwrap()].font_size, 28.0, "setup: the sheet did not reach the tree");
    let r = [t.pos.x, t.pos.y, t.pos.x + t.size.w, t.pos.y + t.size.h];
    let mut tops: Vec<(f32, f32)> = Vec::new();
    for c in &h.list.cmds {
        if let Cmd::Text { rect, .. } = c {
            if rect[1] >= r[1] && rect[3] <= r[3] + 0.5 && rect[0] >= r[0] {
                tops.push((rect[1], rect[3]));
            }
        }
    }
    tops.sort_by(|a, b| a.0.total_cmp(&b.0));
    assert_eq!(tops.len(), ROWS.len(), "setup: the tree's {} text runs were not found: {tops:?}", ROWS.len());
    let worst = tops.windows(2).map(|w| w[0].1 - w[1].0).fold(f32::MIN, f32::max);
    println!("tree at font size 28: text rows {tops:?}; the worst overlap {worst:.1} px (bound <= 0)");
    assert!(worst <= 0.0, "a tree at font size 28 overlaps its rows' text by {worst:.1} px");
}
