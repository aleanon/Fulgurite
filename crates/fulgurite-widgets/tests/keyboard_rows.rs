//! **Rows a keyboard can choose, in the widgets that own their rows** —
//! M44/T44.10 step 4 (`docs/plan-input-semantics.md`), closing the rest
//! of R3-F6.
//!
//! `Select` is a `Repeat` of the application's buttons and goes through
//! the pass's active row (`crates/fulgurite/tests/select.rs`). The
//! choosers, pickers, `Tree` and `DataGrid` draw and hit their rows
//! themselves, so each answers the keyboard itself. Every case runs
//! through `pass::dispatch_overlaid` with the overlays the frame painted,
//! so focus, bubbling and the overlay rules are the real ones; each prints
//! what it chose beside what it should have.

use fulgurite::event::InputState;
use fulgurite::overlay::Overlays;
use fulgurite::widget::Widget;
use fulgurite::{pass, Constraints, DisplayList, Event, Key, NodeState, StaticTree};
use fulgurite_widgets::{Combobox, Menu, PickList};

const VIEW: Constraints = Constraints { min_w: 0.0, max_w: 500.0, min_h: 0.0, max_h: 500.0 };
const OPTS: [&str; 4] = ["Apple", "Banana", "Cherry", "apricot"];

#[derive(StaticTree, Default)]
#[widget(column, spacing = 8.0)]
struct Ui {
    #[widget_id("pl")]
    pl: PickList<4>,
    #[widget_id("cb")]
    cb: Combobox<4>,
    #[widget_id("mn")]
    mn: Menu<4>,
    #[widget_id("long")]
    long: PickList<16>,
}

#[derive(fulgurite::App, Default)]
struct App {
    #[tree]
    ui: Ui,
}

struct F {
    app: App,
    sty: Vec<fulgurite::Style>,
    st: Vec<NodeState>,
    input: InputState,
    ov: Overlays<8>,
}

fn wid(w: &str) -> u32 {
    fulgurite::style::index_of_wid(<Ui as Widget>::SUB_TABLE, w).expect(w) as u32
}

impl F {
    fn new() -> F {
        let mut app = App::default();
        app.ui.pl = PickList::new(OPTS);
        app.ui.cb = Combobox::new(OPTS);
        app.ui.mn = Menu::new(OPTS);
        app.ui.long = PickList::new(LONG);
        let sty = pass::default_styles(&app.ui);
        let mut f = F { app, sty, st: vec![NodeState::default(); Ui::NODE_COUNT], input: InputState::default(), ov: Overlays::default() };
        f.frame();
        f
    }
    fn frame(&mut self) {
        pass::layout(&mut self.app.ui, &self.sty, &mut self.st, VIEW);
        let mut list = DisplayList::new();
        self.ov = Overlays::default();
        pass::paint_overlaid(&self.app.ui, &self.st, &mut list, &mut self.ov);
    }
    fn send(&mut self, ev: Event) -> bool {
        let h = pass::dispatch_overlaid(&mut self.app, &self.sty, &mut self.st, &mut self.input, &self.ov, &ev);
        self.frame();
        h
    }
    // A whole press, down then up, as a keyboard sends one: since M57/A10
    // a second down with no up between is an auto-repeat, which does not
    // activate.
    fn key(&mut self, k: Key) -> bool {
        let h = self.send(Event::Key { key: k, down: true });
        self.send(Event::Key { key: k, down: false });
        h
    }
    fn click(&mut self, i: u32) {
        let s = self.st[i as usize];
        let (x, y) = (s.pos.x + s.size.w / 2.0, s.pos.y + s.size.h / 2.0);
        self.send(Event::down(x, y));
        self.send(Event::up(x, y));
    }
}

/// A picklist's trigger holds focus; Down and Enter bubble to the list.
#[test]
fn a_picklist_is_chosen_from_the_keyboard() {
    let mut f = F::new();
    let trigger = wid("pl") + 1;
    f.click(trigger);
    assert!(f.app.ui.pl.is_open(), "setup: focusing the trigger did not open the list");
    assert_eq!(f.input.focus, Some(trigger), "setup: the trigger does not hold focus");
    // The list opens with its keyboard row on the choice, Apple (M95/T95.9,
    // R-i-widgets-4: focus opened it with no row, a press on the focused
    // field with the row on the choice), so two Downs reach Cherry.
    assert_eq!(f.app.ui.pl.list.content.highlight(), Some(0), "the list did not open on its choice");
    let handled = [f.key(Key::Down), f.key(Key::Down), f.key(Key::Enter)];
    println!(
        "picklist: Down x2, Enter handled {handled:?}; selected {:?} (expected Some(2), Cherry), trigger {:?}, open {}",
        f.app.ui.pl.selected(),
        f.app.ui.pl.as_str(),
        f.app.ui.pl.is_open()
    );
    assert_eq!(f.app.ui.pl.selected(), Some(2), "the keyboard did not choose the third row");
    assert!(!f.app.ui.pl.is_open(), "choosing did not close the list");
}

/// A filtered combobox walks the rows you can see, not the raw indices.
#[test]
fn a_filtered_combobox_walks_the_visible_rows() {
    let mut f = F::new();
    let trigger = wid("cb") + 1;
    f.click(trigger);
    // Replace the selection with a query: "ap" shows Apple and apricot.
    // Both ways from the caret: a press lands on the column under it
    // (M96/T96.15, R-j-text-3), not at the end.
    for _ in 0..8 {
        f.key(Key::Backspace);
        f.key(Key::Delete);
    }
    for ch in "ap".chars() {
        f.send(Event::Text { ch });
    }
    assert!(f.app.ui.cb.is_query(), "setup: the trigger does not hold a query");
    f.key(Key::Down);
    f.key(Key::Down);
    f.key(Key::Enter);
    println!(
        "combobox 'ap', Down x2, Enter: selected {:?} (expected Some(3), apricot)",
        f.app.ui.cb.selected()
    );
    assert_eq!(f.app.ui.cb.selected(), Some(3), "the second visible row of 'ap' is apricot, index 3");
}

/// Sixteen of them, in a `PickList<16>`: more rows than the panel shows.
const LONG: [&str; 16] = [
    "Opt 00", "Opt 01", "Opt 02", "Opt 03", "Opt 04", "Opt 05", "Opt 06", "Opt 07", "Opt 08", "Opt 09",
    "Opt 10", "Opt 11", "Opt 12", "Opt 13", "Opt 14", "Opt 15",
];

/// **The keyboard's row stays in view** — M91, R-widgets-other-5.
/// `move_highlight` never scrolled, so Down walked the highlight off the
/// bottom of a list taller than its box and the user chose a row they
/// could not see. Read from the painted frame: a row scrolled out of the
/// panel is not drawn at all.
#[test]
fn a_long_list_scrolls_with_its_keyboard_row() {
    let mut f = F::new();
    // A box shorter than its rows, as a `Popup` near the window's edge
    // gives one.
    f.sty[(wid("long") + 3) as usize].height = fulgurite::style::Length::Fixed(150.0);
    let trigger = wid("long") + 1;
    f.click(trigger);
    assert!(f.app.ui.long.is_open(), "setup: the click did not open the long list");
    for _ in 0..16 {
        f.key(Key::Down);
    }
    let lit = f.app.ui.long.list.content.highlight();
    assert_eq!(lit, Some(15), "setup: Down x16 did not light the last option");
    let mut list = DisplayList::new();
    let mut ov = Overlays::<8>::default();
    pass::paint_overlaid(&f.app.ui, &f.st, &mut list, &mut ov);
    let name = LONG[15];
    let drawn = list.cmds.iter().find_map(|c| match c {
        fulgurite::Cmd::Text { rect, text, .. } if list.str_of(*text) == name => Some(*rect),
        _ => None,
    });
    let panel = f.st[(wid("long") + 3) as usize];
    let (top, bottom) = (panel.pos.y, panel.pos.y + panel.size.h);
    println!(
        "long list: panel y {top}..{bottom} ({} px for {} rows); lit {name:?} drawn at {drawn:?} (bound: inside the panel)",
        panel.size.h,
        LONG.len()
    );
    assert!(panel.size.h > 0.0 && panel.size.h < 30.0 * LONG.len() as f32, "setup: the list fits its box, so it cannot scroll");
    let r = drawn.expect("the keyboard's row is not drawn: it left the view");
    assert!(r[1] >= top - 0.5 && r[1] < bottom, "the keyboard's row is drawn outside the panel");
}

/// A menu has no trigger: its list takes focus when it opens, and the
/// keys land on the list itself.
#[test]
fn an_open_menu_takes_focus_and_the_keyboard_chooses() {
    let mut f = F::new();
    f.app.ui.mn.open();
    f.frame();
    // The first event after it appears is when the pass records it and
    // moves focus in (T44.9, T44.10).
    f.send(Event::Modifiers(fulgurite::Mods::NONE));
    let list = wid("mn") + 3;
    println!("open menu: focus {:?} (the list is {list})", f.input.focus);
    assert_eq!(f.input.focus, Some(list), "the open menu did not take focus");
    let handled = [f.key(Key::Down), f.key(Key::Down), f.key(Key::Enter)];
    f.frame();
    // **A menu runs a command** (M57/B23): the choice is taken once as a
    // command, and the menu holds no selection afterwards.
    let ran = f.app.ui.mn.take_chosen();
    println!("menu: Down x2, Enter handled {handled:?}; ran {ran:?} (expected Some(1)); selected {:?}", f.app.ui.mn.selected());
    assert_eq!(ran, Some(1), "the keyboard did not run the second command");
    assert_eq!(f.app.ui.mn.selected(), None, "a menu kept a selection");
}

// ---- pickers, trees and grids ------------------------------------------

use fulgurite::event::EventCtx;
use fulgurite_widgets::ops::Button;
use fulgurite_widgets::{Branch, ColorPicker, DataGrid, DatePicker, FilePicker, Tree};

const TREE: [Branch; 5] = [
    Branch::new("src", 0),
    Branch::new("main.rs", 1),
    Branch::new("lib.rs", 1),
    Branch::new("tests", 0),
    Branch::new("it.rs", 1),
];

fn grid_row(b: &mut Button<Other>, i: usize, _: &()) {
    b.label = "row";
    let _ = i;
    b.on_click = Some(|o: &mut Other, cx: &EventCtx| o.chosen = cx.row);
}

#[derive(StaticTree, Default)]
#[widget(column, spacing = 8.0)]
struct OtherUi {
    #[widget_id("color")]
    color: ColorPicker,
    #[widget_id("date")]
    date: DatePicker,
    #[widget_id("tree")]
    tree: Tree<5>,
    #[widget_id("grid")]
    grid: DataGrid<Button<Other>, (), 1>,
    #[widget_id("files")]
    files: FilePicker<12>,
}

#[derive(fulgurite::App, Default)]
struct Other {
    #[tree]
    ui: OtherUi,
    chosen: Option<u64>,
}

struct G {
    app: Other,
    sty: Vec<fulgurite::Style>,
    st: Vec<NodeState>,
    input: InputState,
    ov: Overlays<8>,
}

fn owid(w: &str) -> u32 {
    fulgurite::style::index_of_wid(<OtherUi as Widget>::SUB_TABLE, w).expect(w) as u32
}

impl G {
    fn new() -> G {
        let mut app = Other::default();
        app.ui.tree = Tree::new(TREE);
        app.ui.grid = DataGrid::new(["Name"], 40, 24.0, grid_row);
        app.ui.files = FilePicker::new().with_files(FILES);
        let sheet = [fulgurite::style::Rule::new(
            fulgurite::style::Selector::Id("grid"),
            fulgurite::style::Patch::new().height(fulgurite::style::Length::Fixed(128.0)),
        )];
        let mut sty = pass::default_styles(&app.ui);
        fulgurite::style::cascade_deep(&mut app.ui, fulgurite::style::Stylesheet::new(&sheet), &mut sty);
        let mut g = G { app, sty, st: vec![NodeState::default(); OtherUi::NODE_COUNT], input: InputState::default(), ov: Overlays::default() };
        g.frame();
        g
    }
    fn frame(&mut self) {
        let big = Constraints { min_w: 0.0, max_w: 600.0, min_h: 0.0, max_h: 1400.0 };
        pass::layout(&mut self.app.ui, &self.sty, &mut self.st, big);
        let mut list = DisplayList::new();
        self.ov = Overlays::default();
        pass::paint_overlaid(&self.app.ui, &self.st, &mut list, &mut self.ov);
    }
    // A whole press, down then up (M57/A10: downs alone are auto-repeat).
    fn key(&mut self, k: Key) -> bool {
        let h = pass::dispatch_overlaid(&mut self.app, &self.sty, &mut self.st, &mut self.input, &self.ov, &Event::Key { key: k, down: true });
        pass::dispatch_overlaid(&mut self.app, &self.sty, &mut self.st, &mut self.input, &self.ov, &Event::Key { key: k, down: false });
        self.frame();
        h
    }
}

/// A colour picker: Enter opens, the first arrow lights the current
/// swatch, the next moves, Enter chooses and closes.
#[test]
fn a_colour_picker_is_chosen_from_the_keyboard() {
    let mut g = G::new();
    g.input.focus = Some(owid("color") + 1);
    g.key(Key::Enter);
    assert!(g.app.ui.color.is_open(), "setup: Enter did not open the picker");
    let handled = [g.key(Key::Right), g.key(Key::Right), g.key(Key::Down), g.key(Key::Enter)];
    let cols = g.app.ui.color.cells().cols();
    println!(
        "colour: Right Right Down Enter handled {handled:?}; colour {} (expected 1 + {cols} cols = {}), open {}",
        g.app.ui.color.cells().color,
        1 + cols,
        g.app.ui.color.is_open()
    );
    assert_eq!(g.app.ui.color.cells().color, 1 + cols, "the keyboard did not choose the swatch it walked to");
    assert!(!g.app.ui.color.is_open(), "choosing did not close the picker");
}

/// A date picker: Down is a week.
#[test]
fn a_date_picker_moves_by_weeks() {
    let mut g = G::new();
    g.input.focus = Some(owid("date") + 1);
    let day0 = g.app.ui.date.cells().day;
    g.key(Key::Down); // closed: Down opens
    assert!(g.app.ui.date.is_open(), "setup: Down did not open the picker");
    g.key(Key::Down); // lights the current day
    g.key(Key::Down); // a week on
    g.key(Key::Enter);
    println!("date: day {day0} -> {} (expected {})", g.app.ui.date.cells().day, day0 + 7);
    assert_eq!(g.app.ui.date.cells().day, day0 + 7, "Down did not move by a week");
}

/// **The keyboard changes the month** — M91, R-widgets-other-4.
/// `shift_month` was reached only by the header's arrows, so PageDown did
/// nothing and an arrow stopped at the grid's edge: a week past the 26th
/// of September lit a blank cell, and Enter on it chose nothing.
/// `a_date_picker_moves_by_weeks` moved inside one month, which could
/// not tell.
#[test]
fn a_date_picker_pages_and_crosses_months_from_the_keyboard() {
    let mut g = G::new();
    g.input.focus = Some(owid("date") + 1);
    let start = { let c = g.app.ui.date.cells(); (c.year, c.month, c.day) };
    assert_eq!(start, (2026, 9, 19), "setup: the picker does not start on 2026-09-19");
    g.key(Key::Down); // closed: Down opens
    assert!(g.app.ui.date.is_open(), "setup: Down did not open the picker");
    g.key(Key::Down); // lights the current day
    let paged = g.key(Key::PageDown);
    let shown = g.app.ui.date.cells().shown_month();
    println!("date: PageDown handled {paged}; shown month {shown:?} (expected (2026, 10))");
    assert_eq!(shown, (2026, 10), "PageDown did not show the next month");
    g.key(Key::PageUp);
    assert_eq!(g.app.ui.date.cells().shown_month(), (2026, 9), "PageUp did not show the month before");
    // From the 19th: two weeks on is the 3rd of October, past the grid's
    // last September day.
    g.key(Key::Down);
    g.key(Key::Down);
    g.key(Key::Enter);
    let got = { let c = g.app.ui.date.cells(); (c.year, c.month, c.day) };
    println!("date: 19 Sep + Down x2, Enter -> {got:?} (expected (2026, 10, 3)), open {}", g.app.ui.date.is_open());
    assert_eq!(got, (2026, 10, 3), "an arrow past the month's last day did not cross into the next");
    // And back: Left from the 1st is the last day of the month before.
    g.key(Key::Down); // reopen
    g.key(Key::Down); // light the 3rd
    g.key(Key::Left);
    g.key(Key::Left);
    g.key(Key::Left);
    g.key(Key::Enter);
    let back = { let c = g.app.ui.date.cells(); (c.year, c.month, c.day) };
    println!("date: 3 Oct + Left x3, Enter -> {back:?} (expected (2026, 9, 30))");
    assert_eq!(back, (2026, 9, 30), "an arrow before the month's first day did not cross into the one before");
}

const FILES: [&str; 12] = [
    "a.rs", "b.rs", "c.rs", "d.rs", "e.rs", "f.rs", "g.rs", "h.rs", "i.rs", "j.rs", "k.rs", "l.rs",
];

/// **The keyboard reaches every file** — M91, R-widgets-other-5. A file
/// list shows eight rows, `first` moved only with the wheel, and Down
/// stopped at the eighth: a twelve-file list's last four could not be
/// chosen without a pointer.
#[test]
fn a_file_picker_walks_past_its_window_from_the_keyboard() {
    let mut g = G::new();
    g.input.focus = Some(owid("files") + 1);
    assert_eq!(g.app.ui.files.cells().file_count(), 12, "setup: the picker does not hold twelve files");
    g.key(Key::Down); // closed: Down opens
    assert!(g.app.ui.files.is_open(), "setup: Down did not open the picker");
    g.key(Key::Down); // lights the current file, a.rs
    for _ in 0..11 {
        g.key(Key::Down);
    }
    g.key(Key::Enter);
    println!("files: Down x11 from a.rs, Enter -> {:?} (expected \"l.rs\")", g.app.ui.files.text());
    assert_eq!(g.app.ui.files.text(), "l.rs", "the keyboard stopped inside the list's first window");
    // And back to the top: Home from the bottom of the list.
    g.key(Key::Down);
    g.key(Key::Down);
    g.key(Key::Home);
    g.key(Key::Enter);
    println!("files: Home from l.rs, Enter -> {:?} (expected \"a.rs\")", g.app.ui.files.text());
    assert_eq!(g.app.ui.files.text(), "a.rs", "Home did not reach the list's first file");
}

/// A tree: Down walks the visible rows, Left folds a parent, and the
/// rows under it drop out of the walk.
#[test]
fn a_tree_is_walked_and_folded_from_the_keyboard() {
    let mut g = G::new();
    g.input.focus = Some(owid("tree"));
    assert!(g.key(Key::Down), "the first Down lit nothing");
    assert_eq!(g.app.ui.tree.hot(), Some(0));
    g.key(Key::Left); // fold "src"
    let folded = !g.app.ui.tree.is_open(0);
    g.key(Key::Down); // the next visible row is now "tests"
    println!(
        "tree: folded src {folded}; visible {} of 5 (expected 3); lit {:?} (expected Some(3), tests)",
        g.app.ui.tree.visible(),
        g.app.ui.tree.hot()
    );
    assert!(folded, "Left did not fold the open parent");
    assert_eq!(g.app.ui.tree.hot(), Some(3), "Down walked into a folded subtree");
    g.key(Key::Right); // unfold "tests"? it is open: step to its child
    assert_eq!(g.app.ui.tree.hot(), Some(4), "Right on an open parent did not step to its child");
    g.key(Key::Left); // on a leaf: to the parent
    assert_eq!(g.app.ui.tree.hot(), Some(3), "Left on a leaf did not step to its parent");
}

/// **The pointer resting on a row does not redirect the keys** — the
/// M56 merge. Pointer hover and the keyboard shared one `hot`, so with
/// the mouse over a leaf, Right tried to open the leaf and did nothing:
/// the live drive's "the keyboard unfolds it again" failed once D1 began
/// hovering the widget before each frame. Since M57/B50 the keyboard's
/// row is the selection, and the walk starts there.
#[test]
fn a_hovered_row_does_not_take_the_keyboard() {
    let mut g = G::new();
    g.input.focus = Some(owid("tree"));
    g.key(Key::Down); // lights and selects "src"
    g.key(Key::Left); // folds it: src, tests, it.rs are visible
    assert!(!g.app.ui.tree.is_open(0), "setup: Left did not fold src");
    // Rest the pointer on "it.rs", a leaf, as a user reaching for the
    // mouse would; found by sampling so the geometry is not restated.
    let t = g.st[owid("tree") as usize];
    let lit = (0..400).map(|k| t.pos.y + k as f32 * 0.5).find(|&y| {
        let ev = Event::PointerMove { x: t.pos.x + 20.0, y };
        pass::dispatch_overlaid(&mut g.app, &g.sty, &mut g.st, &mut g.input, &g.ov, &ev);
        g.app.ui.tree.hot() == Some(4)
    });
    g.frame();
    println!("hover lit it.rs at y {lit:?}; hot {:?}, selected {:?}", g.app.ui.tree.hot(), g.app.ui.tree.selected);
    assert!(lit.is_some(), "setup: no pointer position lit the leaf, so the hover never happened");
    let moved = g.key(Key::Right);
    println!("Right with the pointer on it.rs: handled {moved}, src open {}", g.app.ui.tree.is_open(0));
    assert!(g.app.ui.tree.is_open(0), "Right acted on the hovered leaf, not the selected parent");
}

/// A data grid: the sheet is a Tab stop; Ctrl+End goes to the last row
/// and scrolls it into view; Enter runs that row's handler with its
/// index. (M44/T44.10 made the *rows* the stop, with End; the sheet's
/// active cell supersedes it, and End is the last column there.)
#[test]
fn a_data_grid_row_is_chosen_from_the_keyboard() {
    let mut g = G::new();
    let rows = owid("grid");
    // **Reached by Tab**, not by setting focus: a focus set by hand
    // proves the keys work on a node nothing can reach, which is what the
    // grid's rows were until they became a Tab stop — and the first
    // version of this test set it by hand and stayed green with the flag
    // removed.
    g.input.focus = Some(owid("tree"));
    g.key(Key::Tab);
    println!("grid: Tab from the tree -> focus {:?} (the grid is {rows})", g.input.focus);
    assert_eq!(g.input.focus, Some(rows), "Tab did not reach the grid");
    g.input.mods = fulgurite::Mods::CTRL;
    g.key(Key::End);
    g.input.mods = fulgurite::Mods::NONE;
    let scroll = g.app.ui.grid.rows.scroll;
    g.key(Key::Enter);
    println!(
        "grid: Ctrl+End then Enter -> chosen {:?} (expected Some(39)); scroll {scroll} (the last row in view)",
        g.app.chosen
    );
    assert_eq!(g.app.chosen, Some(39), "Enter did not run the last row's handler");
    assert!(scroll > 0.0, "Ctrl+End did not scroll the last row into view");
}
