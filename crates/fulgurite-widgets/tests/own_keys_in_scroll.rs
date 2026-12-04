//! **A focused control's own navigation keys never scroll the page** —
//! M95/T95.4 (R-i-critic-1).
//!
//! A `ScrollView` scrolls by Home, End, PageUp and PageDown arriving
//! from a focused control inside it, bubbling (M44/T44.10). A control
//! answered "handled" only when the key *changed* something, so a key it
//! owns but that moved nothing bubbled: Home with the caret already at
//! the start scrolled the whole page to the top, End at the end to the
//! bottom, PageDown in a `TextArea` (which did not handle it) by most of
//! a viewport, and the focused field was carried out of view. Each case
//! here puts its control at the boundary where the key moves nothing,
//! scrolls the page to 350, and presses the key: the page must not move.
//!
//! Under the pinned face (`fulgurite-shell/tests/fonts/pinned.rs`), so a text area has clusters to
//! move its caret by, as in a window.
//!
//! The other direction, in the same file: a control that does not own
//! these keys (a `Button`) still lets PageDown scroll the page, so the
//! fix is the controls', not the scroller's.
//!
//! **Each control is in view when its key is pressed** — M95/T95.9. A
//! key the focused control takes now reveals it (`docs/reveal-decision.md`),
//! so a control left below the fold brought the page to itself, which is
//! right and is not the defect this file is about. The page starts where
//! the control already shows ([`start_for`]), so a reveal moves nothing
//! and any movement is a key that bubbled.

use fulgurite::event::{Key, Mods};
use fulgurite::{App as DeriveApp, Event, StaticTree, Widget};
use fulgurite_shell::text::{FontMetrics, FontStack};
use fulgurite_shell::Host;
use fulgurite_widgets::ops::Fixed;
use fulgurite_widgets::scroll::ScrollView;
use fulgurite_widgets::{
    Branch, Button, NumberInput, Pagination, RangeSlider, SearchField, Slider, Strip, TextArea, TextInput, Tree, TABS,
};

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct Page {
    top: Fixed,
    #[widget_id("in")]
    input: TextInput,
    #[widget_id("area")]
    area: TextArea,
    #[widget_id("num")]
    num: NumberInput,
    #[widget_id("search")]
    search: SearchField,
    #[widget_id("slider")]
    slider: Slider,
    #[widget_id("range")]
    range: RangeSlider,
    #[widget_id("button")]
    button: Button<App>,
    #[widget_id("pages")]
    pages: Pagination,
    #[widget_id("tabs")]
    tabs: Strip<TABS, 4>,
    #[widget_id("tree")]
    tree: Tree<4>,
    bottom: Fixed,
}

#[derive(DeriveApp, Default)]
struct App {
    #[tree]
    ui: ScrollView<Page>,
}

#[path = "../../fulgurite-shell/tests/fonts/pinned.rs"]
mod pinned;

const START: f32 = 350.0;

/// Where the page starts for a case focusing `focus`: the control shown
/// whole, 10 px below the top, or for one taller than the viewport (the
/// text area) 10 px into it, covering the viewport. Either way a reveal
/// of it moves nothing (M95/T95.9).
fn start_for(t: &T, focus: usize) -> f32 {
    let (s, page) = (t.h.states[focus], t.h.states[0]);
    let top = s.pos.y - page.pos.y + t.h.app.ui.scroll;
    if s.size.h > page.size.h - 20.0 { top + 10.0 } else { top - 10.0 }
}

/// A host and the measurer it pumps with.
struct T {
    h: Host<App>,
    m: FontMetrics,
}

impl T {
    fn pump(&mut self) {
        self.h.pump_with(&mut self.m);
    }
}

fn idx(wid: &str) -> usize {
    fulgurite::style::index_of_wid(<ScrollView<Page> as Widget>::SUB_TABLE, wid).unwrap()
}

fn key(t: &mut T, k: Key) {
    t.h.post(Event::Key { key: k, down: true });
    t.h.post(Event::Key { key: k, down: false });
    t.pump();
}

/// A page scrolled to `START` with node `focus` focused.
fn host(focus: usize) -> T {
    let mut app = App { ui: ScrollView::new(Page::default()) };
    app.ui.content.top = Fixed { w: 100.0, h: 400.0 };
    app.ui.content.bottom = Fixed { w: 100.0, h: 400.0 };
    app.ui.content.input = TextInput::new("hello");
    let lines: Vec<String> = (0..30).map(|k| format!("line {k}")).collect();
    app.ui.content.area = TextArea::new(&lines.join("\n"));
    app.ui.content.num = NumberInput::new(10.0, 0.0, 10.0, 1.0);
    app.ui.content.search = SearchField::new("abc");
    app.ui.content.slider = Slider::new(0.0);
    app.ui.content.range = RangeSlider::new(0.0, 1.0);
    app.ui.content.button.label = "Go";
    app.ui.content.pages = Pagination::new(5);
    app.ui.content.tabs = Strip::new(["One", "Two", "Three", "Four"]);
    app.ui.content.tree = Tree::new([Branch::new("a", 0), Branch::new("b", 0), Branch::new("c", 0), Branch::new("d", 0)]);
    let font = FontStack::from_bytes(pinned::bytes(), None).expect("the pinned face parses");
    let mut t = T { h: Host::new(app, 300, 200), m: FontMetrics::new(font) };
    t.pump();
    t.h.input.focus = Some(focus as u32);
    t.h.app.ui.scroll = START;
    t.h.invalidate_all();
    t.pump();
    assert_eq!(t.h.input.focus, Some(focus as u32), "setup: focus did not stay on node {focus}");
    assert_eq!(t.h.app.ui.scroll, START, "setup: the page is not at {START}");
    t
}

/// Press `k` with `focus` focused after `prep`; the page's scroll after.
///
/// Answers the page's scroll before and after the key.
fn scroll_after(focus: usize, prep: impl FnOnce(&mut T), k: Key) -> (f32, f32) {
    let mut t = host(focus);
    prep(&mut t);
    let start = start_for(&t, focus);
    t.h.app.ui.scroll = start;
    t.h.invalidate_all();
    t.pump();
    assert_eq!(t.h.app.ui.scroll, start, "setup: the page is not at {start}");
    key(&mut t, k);
    (start, t.h.app.ui.scroll)
}

/// A case: its name, the node focused, what puts it at its boundary,
/// and the key.
type Case<'a> = (&'a str, usize, &'a dyn Fn(&mut T), Key);

/// Each case's page scroll after its key; the cases that moved it.
fn moved_page(cases: &[Case<'_>]) -> Vec<String> {
    let mut bad = Vec::new();
    for &(name, focus, prep, k) in cases {
        let (start, s) = scroll_after(focus, prep, k);
        println!("{name}: page scroll {start} -> {s}");
        if s != start {
            bad.push(format!("{name}: {start} -> {s}"));
        }
    }
    bad
}

fn none(_: &mut T) {}

fn home(t: &mut T) {
    key(t, Key::Home)
}

fn end(t: &mut T) {
    key(t, Key::End)
}

/// R-i-critic-1 itself: the two editors, and the two composites whose
/// focused node is a `TextInput` (`NumberInput` forwards Home and End to
/// its field; a `SearchField`'s focus is its field).
#[test]
fn a_text_fields_own_keys_at_their_boundary_leave_the_page() {
    let (input, area, num, search) = (idx("in"), idx("area"), idx("num"), idx("search") + 2);
    let bad = moved_page(&[
        ("TextInput, Home with the caret at the start", input, &home, Key::Home),
        ("TextInput, End with the caret at the end", input, &none, Key::End),
        ("TextInput, PageUp", input, &none, Key::PageUp),
        ("TextInput, PageDown", input, &none, Key::PageDown),
        ("TextArea, PageDown on the last line", area, &none, Key::PageDown),
        ("TextArea, End at the end", area, &none, Key::End),
        ("NumberInput, End with the caret at the end", num, &none, Key::End),
        ("SearchField, End with the caret at the end", search, &none, Key::End),
    ]);
    assert!(bad.is_empty(), "a focused field's own key scrolled the page: {bad:#?}");
}

/// `TextArea` pages its caret: PageDown from the first line moves it
/// down by what its box shows, and PageUp brings it back.
#[test]
fn a_text_area_pages_its_caret() {
    let area = idx("area");
    let mut t = host(area);
    let jump = if cfg!(target_os = "macos") { Mods::META } else { Mods::CTRL };
    t.h.post(Event::Modifiers(jump));
    key(&mut t, Key::Home);
    t.h.post(Event::Modifiers(Mods::NONE));
    t.pump();
    assert_eq!(t.h.app.ui.content.area.caret(), 0, "setup: Ctrl+Home did not reach the start");
    let line0 = t.h.app.ui.content.area.caret_line();
    // Setup: the area moves by line at all here (a measurer with no
    // clusters would leave every line move dead, and this test vacuous).
    key(&mut t, Key::Down);
    let one = t.h.app.ui.content.area.caret_line();
    assert_eq!(one, line0 + 1, "setup: Down did not move the caret one line");
    key(&mut t, Key::Up);
    key(&mut t, Key::PageDown);
    let down = t.h.app.ui.content.area.caret_line();
    println!("PageDown: caret line {line0:?} -> {down:?}, page scroll {}", t.h.app.ui.scroll);
    assert!(down > line0 + 1, "PageDown did not move the caret by more than a line: line {down:?}");
    assert_eq!(t.h.app.ui.scroll, START, "PageDown in a TextArea scrolled the page");
    key(&mut t, Key::PageUp);
    let up = t.h.app.ui.content.area.caret_line();
    println!("PageUp: caret line {down:?} -> {up:?}");
    assert_eq!(up, line0, "PageUp did not bring the caret back to the first line");
}

/// The other direction: a focused control that does not own the paging
/// keys still lets them scroll the page.
#[test]
fn a_button_lets_page_down_scroll_the_page() {
    let (start, s) = scroll_after(idx("button"), |_| {}, Key::PageDown);
    println!("Button, PageDown: page scroll {start} -> {s}");
    assert!(s > start, "PageDown on a focused button no longer scrolls the page: {s}");
}

/// R-i-close-1 (M95/T95.4's sibling sweep): `NumberInput`'s PageUp and
/// PageDown step its value, and at its bound they stepped nothing and
/// bubbled.
#[test]
fn a_number_input_at_its_bound_keeps_its_paging_keys() {
    let num = idx("num");
    let to_min = |t: &mut T| {
        t.h.app.ui.content.num.set_value(0.0);
    };
    let bad = moved_page(&[
        ("NumberInput, PageUp at its maximum", num, &none, Key::PageUp),
        ("NumberInput, PageDown at its minimum", num, &to_min, Key::PageDown),
    ]);
    assert!(bad.is_empty(), "a number input's own key scrolled the page: {bad:#?}");
}

/// R-i-close-2 (M95/T95.4's sibling sweep): a `Slider` at its ends.
#[test]
fn a_slider_at_its_ends_keeps_its_keys() {
    let slider = idx("slider");
    let to_max = |t: &mut T| {
        t.h.app.ui.content.slider.set_value(1.0);
    };
    let bad = moved_page(&[
        ("Slider, Home at its minimum", slider, &none, Key::Home),
        ("Slider, PageDown at its minimum", slider, &none, Key::PageDown),
        ("Slider, End at its maximum", slider, &to_max, Key::End),
        ("Slider, PageUp at its maximum", slider, &to_max, Key::PageUp),
    ]);
    assert!(bad.is_empty(), "a slider's own key scrolled the page: {bad:#?}");
}

/// R-i-close-3 (M95/T95.4's sibling sweep): a `RangeSlider` with its
/// handles at the ends.
#[test]
fn a_range_slider_at_its_ends_keeps_its_keys() {
    let range = idx("range");
    let bad = moved_page(&[
        ("RangeSlider, Home with the low handle at 0", range, &none, Key::Home),
        ("RangeSlider, End with the high handle at 1", range, &none, Key::End),
        ("RangeSlider, PageDown with the low handle at 0", range, &home, Key::PageDown),
        ("RangeSlider, PageUp with the high handle active at 1", range, &end, Key::PageUp),
    ]);
    assert!(bad.is_empty(), "a range slider's own key scrolled the page: {bad:#?}");
}

/// R-j-widgets-2 (M96/T96.3): T95.4's sweep stopped at the text fields and
/// sliders. Home on a `Pagination`'s first page, a strip's first tab or a
/// tree's first row moved nothing and scrolled the page to its top; End at
/// the last the same. `tests/boundary_keys.rs` enumerates the family over
/// the catalogue; these are its three named members inside a real
/// `ScrollView`, judged by the page's scroll.
#[test]
fn pagination_tabs_and_tree_keep_their_ends() {
    let (pages, tabs, tree) = (idx("pages"), idx("tabs"), idx("tree"));
    let tree_first = |t: &mut T| {
        key(t, Key::Down);
        assert_eq!(t.h.app.ui.content.tree.selected, Some(0), "setup: Down did not select the tree's first row");
    };
    let tree_last = |t: &mut T| {
        key(t, Key::End);
        assert_eq!(t.h.app.ui.content.tree.selected, Some(3), "setup: End did not select the tree's last row");
    };
    let pages_last = |t: &mut T| {
        t.h.app.ui.content.pages.go(4);
    };
    let tabs_last = |t: &mut T| {
        t.h.app.ui.content.tabs.select(3);
    };
    let bad = moved_page(&[
        ("Pagination, Home on page 1", pages, &none, Key::Home),
        ("Pagination, End on the last page", pages, &pages_last, Key::End),
        ("Tabs, Home on the first tab", tabs, &none, Key::Home),
        ("Tabs, End on the last tab", tabs, &tabs_last, Key::End),
        ("Tree, Home on the first row", tree, &tree_first, Key::Home),
        ("Tree, End on the last row", tree, &tree_last, Key::End),
    ]);
    assert!(bad.is_empty(), "a control's own end key scrolled the page: {bad:#?}");
}
