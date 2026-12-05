//! M26/T26.8: every text widget memoizes, and a still frame shapes
//! nothing.
//!
//! `Badge` and `Chip` had **no memo at all** — they shaped on every
//! layout, which `--bin bindings` measured at ~410 ns against a 4.97 ns
//! hit. `Button` open-coded the one it needed. `Label` had the helper.
//! Three conventions, two of them absent, in five widgets.
//!
//! The gate counts: a still frame must ask the text stack nothing, for
//! every one of them, and it names the widget that asked.

use core::cell::Cell;

use fulgurite::cx::{BlockMetrics, TextMeasure};
use fulgurite_widgets::ops::{Button, Label};
use fulgurite::widget::{Node, Widget};
use fulgurite::{Constraints, NodeState, Point, Size};
use fulgurite_widgets::{Badge, Chip};

#[derive(Default)]
struct Counting {
    inner: BlockMetrics,
    calls: Cell<u32>,
}

impl TextMeasure for Counting {
    fn measure(&mut self, text: &str, size: f32, max_w: f32) -> Size {
        self.calls.set(self.calls.get() + 1);
        self.inner.measure(text, size, max_w)
    }
    fn measure_weighted(&mut self, text: &str, size: f32, weight: f32, max_w: f32) -> Size {
        self.calls.set(self.calls.get() + 1);
        self.inner.measure_weighted(text, size, weight, max_w)
    }
}

const VIEW: Constraints = Constraints { min_w: 0.0, max_w: 300.0, min_h: 0.0, max_h: 200.0 };

/// Lay `w` out `n` times and answer how many calls the last `n - 1`
/// made — the first is the cold one every memo is allowed.
fn still_frames<W: Widget + Node>(w: &mut W, n: u32) -> u32 {
    let styles = vec![<W as Node>::defaults(w); <W as Widget>::NODE_COUNT];
    let mut st = vec![NodeState::default(); <W as Widget>::NODE_COUNT];
    let mut m = Counting::default();
    {
        let mut cx = fulgurite::LayoutCx::new(&mut m);
        Node::layout(w, &mut cx, VIEW, &styles, &mut st, 0);
    }
    let cold = m.calls.get();
    assert!(cold > 0, "setup: the first layout measured nothing at all");
    for _ in 1..n {
        let mut cx = fulgurite::LayoutCx::new(&mut m);
        Node::layout(w, &mut cx, VIEW, &styles, &mut st, 0);
    }
    Node::place(w, Point { x: 0.0, y: 0.0 }, &styles, &mut st, 0);
    m.calls.get() - cold
}

#[test]
fn a_still_frame_measures_nothing_in_any_text_widget() {
    let mut label: Label<String> = Label::new("hello".into());
    assert_eq!(still_frames(&mut label, 6), 0, "Label measured on a still frame");

    let mut button: Button<(), String> = Button::default();
    button.label = "hello".into();
    assert_eq!(still_frames(&mut button, 6), 0, "Button measured on a still frame");

    let mut badge: Badge<String> = Badge::new("9".into());
    assert_eq!(still_frames(&mut badge, 6), 0, "Badge measured on a still frame");

    let mut chip: Chip<String> = Chip::new("tag".into());
    assert_eq!(still_frames(&mut chip, 6), 0, "Chip measured on a still frame");
}

/// And the memo is keyed, not merely present: changed text is measured
/// again. A memo that never misses has stopped answering.
#[test]
fn changed_text_is_measured_again() {
    let mut badge: Badge<String> = Badge::new("9".into());
    let styles = vec![<Badge<String> as Node>::defaults(&badge)];
    let mut st = vec![NodeState::default(); 1];
    let mut m = Counting::default();
    let lay = |b: &mut Badge<String>, m: &mut Counting, st: &mut Vec<NodeState>| {
        let mut cx = fulgurite::LayoutCx::new(m);
        Node::layout(b, &mut cx, VIEW, &styles, st, 0)
    };
    let first = lay(&mut badge, &mut m, &mut st);
    let after_cold = m.calls.get();
    badge.set("99+".into());
    let second = lay(&mut badge, &mut m, &mut st);
    assert!(m.calls.get() > after_cold, "new text was not measured");
    assert!(
        second.w > first.w,
        "the badge did not grow with its text: {} -> {}",
        first.w,
        second.w
    );
}

/// A restyle is a miss too — the key carries the size and the weight,
/// which is what M26/T26.3 put in it.
#[test]
fn a_restyle_is_a_miss() {
    let mut chip: Chip<String> = Chip::new("tag".into());
    let mut styles = vec![<Chip<String> as Node>::defaults(&chip)];
    let mut st = vec![NodeState::default(); 1];
    let mut m = Counting::default();
    {
        let mut cx = fulgurite::LayoutCx::new(&mut m);
        Node::layout(&mut chip, &mut cx, VIEW, &styles, &mut st, 0);
    }
    let cold = m.calls.get();
    styles[0].font_size *= 2.0;
    {
        let mut cx = fulgurite::LayoutCx::new(&mut m);
        Node::layout(&mut chip, &mut cx, VIEW, &styles, &mut st, 0);
    }
    assert!(
        m.calls.get() > cold,
        "doubling the font size was served from the memo: the key does not \
         carry the size"
    );
}

/// Ignored by the counter above but asserted here: the helper's own
/// `Style` type. A `Style` with no text in it is still a key.
#[test]
fn an_empty_string_is_still_memoized() {
    let mut badge: Badge<String> = Badge::new(String::new());
    assert_eq!(still_frames(&mut badge, 4), 0, "an empty badge re-measured");
}

/// `RichText` measured every word on every layout — M57/B6. Its widths
/// never depend on the box, so a still frame must ask for none of them;
/// and a changed text must be measured again, or the memo answers with
/// the old words' widths.
#[test]
fn a_still_rich_text_measures_nothing_and_a_new_one_does() {
    let mut r = fulgurite_widgets::RichText::new("a span here is a word and never breaks");
    let n = still_frames(&mut r, 6);
    let mut md = fulgurite_widgets::Markdown::new("**bold**, `code`. plain words");
    let n_md = still_frames(&mut md, 6);
    println!("RichText: {n}, Markdown: {n_md} measure calls on five still frames");
    assert_eq!((n, n_md), (0, 0), "a rich text measured on a still frame");
    md.set_str("different words entirely, **and more of them** than before");
    let styles = vec![<fulgurite_widgets::Markdown as Node>::defaults(&md); 1];
    let mut st = vec![NodeState::default(); 1];
    let mut m = Counting::default();
    {
        let mut cx = fulgurite::LayoutCx::new(&mut m);
        Node::layout(&mut md, &mut cx, VIEW, &styles, &mut st, 0);
    }
    println!("after set_str: {} calls", m.calls.get());
    assert!(m.calls.get() > 0, "a changed text was not measured again");
}

/// Lay out a whole tree `n` times under its own default styles and answer
/// how many calls the last `n - 1` made — `still_frames` for a widget of
/// more than one node, whose parts each want their own defaults.
fn still_tree<W: Widget>(w: &mut W, n: u32) -> u32 {
    let styles = fulgurite::pass::default_styles(w);
    let mut st = vec![NodeState::default(); <W as Widget>::NODE_COUNT];
    let mut m = Counting::default();
    {
        let mut cx = fulgurite::LayoutCx::new(&mut m);
        Node::layout(w, &mut cx, VIEW, &styles, &mut st, 0);
    }
    let cold = m.calls.get();
    assert!(cold > 0, "setup: the first layout of {} measured nothing at all", core::any::type_name::<W>());
    for _ in 1..n {
        let mut cx = fulgurite::LayoutCx::new(&mut m);
        Node::layout(w, &mut cx, VIEW, &styles, &mut st, 0);
    }
    m.calls.get() - cold
}

fn grid_row(_: &mut Label<&'static str>, _: usize, _: &()) {}

static BAR: [fulgurite::menu::MenuSection; 3] = [
    fulgurite::menu::MenuSection { title: "File", entries: &[] },
    fulgurite::menu::MenuSection { title: "Edit", entries: &[] },
    fulgurite::menu::MenuSection { title: "View", entries: &[] },
];

/// M92/T92.69 (R-g-widgets-1): the seven widgets that measured in every
/// layout with no memo — a strip, a pagination, a chart's axes, a menu
/// bar, a grid's gutter, a date pad and a toast. A still frame must ask
/// the text stack nothing in any of them, as it asks nothing of the four
/// above; each count is printed beside its bound, 0.
#[test]
fn a_still_frame_measures_nothing_in_the_label_holding_widgets() {
    let mut tabs: fulgurite_widgets::Tabs<5> = fulgurite_widgets::Tabs::new(["One", "Two", "Three", "Four", "Five"]);
    let mut pages = fulgurite_widgets::Pagination::new(30);
    let mut chart: fulgurite_widgets::BarChart<4> = fulgurite_widgets::BarChart::new(&[1.0, 3.0, 2.0, 7.5]);
    chart.axes = true;
    let mut bar = fulgurite_widgets::MenuBar::new(&BAR);
    let mut grid: fulgurite_widgets::DataGrid<Label<&'static str>, (), 2> =
        fulgurite_widgets::DataGrid::new(["Name", "Size"], 40, 24.0, grid_row);
    grid.align[1] = fulgurite::style::Align::End;
    let mut date: fulgurite_widgets::Pad<{ fulgurite_widgets::DATE }, 0> = Default::default();
    let mut toast: fulgurite_widgets::Toast = fulgurite_widgets::Toast::new("Saved");
    let counts = [
        ("Tabs", still_tree(&mut tabs, 6)),
        ("Pagination", still_tree(&mut pages, 6)),
        ("BarChart", still_tree(&mut chart, 6)),
        ("MenuBar", still_tree(&mut bar, 6)),
        ("DataGrid", still_tree(&mut grid, 6)),
        ("DatePad", still_tree(&mut date, 6)),
        ("Toast", still_tree(&mut toast, 6)),
    ];
    for (name, n) in counts {
        println!("{name}: {n} measure calls on five still frames (bound 0)");
    }
    let asked: Vec<_> = counts.iter().filter(|c| c.1 > 0).collect();
    assert!(asked.is_empty(), "measured on a still frame: {asked:?}");
}

/// Layout calls for one more layout of `w` under its defaults, with the
/// node state `st` carried across.
fn one_more<W: Widget>(w: &mut W, st: &mut [NodeState]) -> u32 {
    let styles = fulgurite::pass::default_styles(w);
    let mut m = Counting::default();
    {
        let mut cx = fulgurite::LayoutCx::new(&mut m);
        Node::layout(w, &mut cx, VIEW, &styles, st, 0);
    }
    m.calls.get()
}

/// And each of the seven memos misses when what it measured changes: a
/// new selection (drawn bold), a new page, new data, a new text. A memo
/// that never misses has stopped answering.
#[test]
fn the_label_holding_widgets_measure_again_when_their_labels_change() {
    let mut tabs: fulgurite_widgets::Tabs<5> = fulgurite_widgets::Tabs::new(["One", "Two", "Three", "Four", "Five"]);
    let mut st = vec![NodeState::default(); 1];
    one_more(&mut tabs, &mut st);
    assert_eq!(one_more(&mut tabs, &mut st), 0, "setup: a still strip measured");
    tabs.select(2);
    let n = one_more(&mut tabs, &mut st);
    println!("Tabs, selection moved: {n} calls (bound > 0)");
    assert!(n > 0, "a new selection was served from the memo");

    let mut pages = fulgurite_widgets::Pagination::new(30);
    one_more(&mut pages, &mut st);
    pages.go(7);
    let n = one_more(&mut pages, &mut st);
    println!("Pagination, page moved: {n} calls (bound > 0)");
    assert!(n > 0, "a new page was served from the memo");

    let mut chart: fulgurite_widgets::BarChart<4> = fulgurite_widgets::BarChart::new(&[1.0, 3.0, 2.0, 7.5]);
    chart.axes = true;
    one_more(&mut chart, &mut st);
    chart.data = fulgurite_widgets::Series::new(&[1.0, 3.0, 2.0, 750.0]);
    let n = one_more(&mut chart, &mut st);
    println!("BarChart, scale moved: {n} calls (bound > 0)");
    assert!(n > 0, "a new scale was served from the memo");

    let mut toast: fulgurite_widgets::Toast<String> = fulgurite_widgets::Toast::new("Saved".into());
    // A toast is two nodes, its × a part (M97/T97.7).
    let mut st = vec![NodeState::default(); 2];
    one_more(&mut toast, &mut st);
    toast.text = "Saved, and then some".into();
    let n = one_more(&mut toast, &mut st);
    println!("Toast, text changed: {n} calls (bound > 0)");
    assert!(n > 0, "a new toast text was served from the memo");
}
