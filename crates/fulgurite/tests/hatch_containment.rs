//! The scoped containment invariant on the three off-table containers
//! that share `Repeat`'s shape: children in an arena the owner places,
//! `hit` gated on the owner's rect, and — before this — `paint` emitting
//! no clip. `docs/text-and-scrolling-decisions.md`, A1 fallout.
//!
//! Each is driven to the same state: a `Fixed` height smaller than its
//! content, so `resolve_self` shrinks the node below the item sum. Then
//! `hit` and `paint` are asked where the container ends.

use fulgurite::assemble::Assembled;
use fulgurite::hatch::{Dyn, List};
use fulgurite_widgets::ops::Fixed;
use fulgurite::style::{Length, Patch, Rule, Selector, Stylesheet};
use fulgurite::{pass, Cmd, Constraints, NodeState, StaticTree, Widget};

const VIEW: Constraints = Constraints { min_w: 0.0, max_w: 400.0, min_h: 0.0, max_h: 400.0 };

/// A 20px-tall block.
fn block() -> Fixed {
    Fixed { w: 40.0, h: 20.0 }
}

/// Style node 1 (the container under test) to 50px tall, then lay out.
fn lay<T: Widget>(ui: &mut T, states: &mut [NodeState], id: &'static str) {
    let mut styles = pass::default_styles(ui);
    let sheet = [Rule::new(Selector::Id(id), Patch::new().height(Length::Fixed(50.0)))];
    fulgurite::style::cascade(
        T::SUB_TABLE,
        T::SEEDS,
        Stylesheet::new(&sheet),
        &mut styles,
    );
    pass::layout(ui, &styles, states, VIEW);
}

fn clip_of<T: Widget>(ui: &T, st: &[NodeState]) -> Option<[f32; 4]> {
    let mut out = fulgurite::DisplayList::new();
    pass::paint(ui, st, &mut out);
    out.cmds.iter().find_map(|c| match c {
        Cmd::PushClip { rect } => Some(*rect),
        _ => None,
    })
}

// ---- List -------------------------------------------------------------

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct WithList {
    #[widget_id("list")]
    list: List<Fixed>,
}

#[test]
fn a_list_taller_than_its_box_clips_where_hit_stops() {
    let mut ui = WithList { list: List::new((0..10).map(|_| block()).collect()) };
    let mut st = [NodeState::default(); WithList::NODE_COUNT];
    lay(&mut ui, &mut st, "list");

    assert_eq!(st[1].size.h, 50.0, "resolve_self honoured the Fixed height");
    // Ten 20px items were laid out inside it: 200px of content in 50px.
    assert!(pass::hit_test(&ui, &st, 5.0, 45.0).is_some(), "inside the box");
    assert!(pass::hit_test(&ui, &st, 5.0, 150.0).is_none(), "item 7 exists but is unreachable");
    assert_eq!(clip_of(&ui, &st), Some(fulgurite::ops::rect_of(&st[1])), "paint clips to the same rect");
}

// ---- Dyn --------------------------------------------------------------

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct Tall {
    a: Fixed,
    b: Fixed,
    c: Fixed,
    d: Fixed,
    e: Fixed,
}

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct WithDyn {
    #[widget_id("dyn")]
    island: Dyn<()>,
}

#[test]
fn a_dyn_island_taller_than_its_box_clips_where_hit_stops() {
    let tall = Tall { a: block(), b: block(), c: block(), d: block(), e: block() };
    let mut ui = WithDyn { island: Dyn::new(tall) };
    let mut st = [NodeState::default(); WithDyn::NODE_COUNT];
    lay(&mut ui, &mut st, "dyn");

    assert_eq!(st[1].size.h, 50.0);
    assert!(pass::hit_test(&ui, &st, 5.0, 45.0).is_some());
    assert!(pass::hit_test(&ui, &st, 5.0, 90.0).is_none(), "block e exists but is unreachable");
    assert_eq!(clip_of(&ui, &st), Some(fulgurite::ops::rect_of(&st[1])));
}

// ---- Assembled --------------------------------------------------------

#[test]
fn an_assembled_column_taller_than_its_limits_clips_where_hit_stops() {
    // Ten 20px cards in a 50px-tall viewport.
    let mut a = Assembled::<Fixed>::new(10);
    for c in a.instances.iter_mut() {
        *c = block();
    }
    a.layout(Constraints { min_w: 0.0, max_w: 400.0, min_h: 0.0, max_h: 50.0 });

    assert!(a.hit(5.0, 45.0).is_some());
    assert!(a.hit(5.0, 150.0).is_none());
    let mut out = fulgurite::DisplayList::new();
    a.paint(&mut out);
    let clip = out.cmds.iter().find_map(|c| match c {
        Cmd::PushClip { rect } => Some(*rect),
        _ => None,
    });
    assert!(clip.is_some(), "assembled paint clips its column");
}

// ---- M92/T92.63: a List halves to its rows, and keeps a clean box ------
//
// `List::hit` and `List::paint` find the first row by halving (the rows
// are stacked down the list), and `List::layout` skips a list nothing
// marked under unchanged limits. Each test asserts against what a walk of
// every row gives, so a wrong partition point is a wrong answer here.

/// Rows of varied heights, 4 px apart, so a gap and a row edge both exist.
fn rows(n: usize) -> List<Fixed> {
    let mut l = List::new((0..n).map(|k| Fixed { w: 40.0, h: 10.0 + (k % 7) as f32 }).collect());
    l.spacing = 4.0;
    l
}

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct LongList {
    #[widget_id("list")]
    list: List<Fixed>,
}

const TALL: Constraints = Constraints { min_w: 0.0, max_w: 400.0, min_h: 0.0, max_h: 1.0e6 };

#[test]
fn a_lists_hit_finds_the_row_a_walk_of_every_row_finds() {
    let mut ui = LongList { list: rows(500) };
    let mut st = [NodeState::default(); LongList::NODE_COUNT];
    let styles = pass::default_styles(&ui);
    pass::layout(&mut ui, &styles, &mut st, TALL);
    let (mut rows_hit, mut gaps) = (0, 0);
    let bottom = st[1].pos.y + st[1].size.h;
    let mut y = 0.25f32;
    while y < bottom {
        // The walk: the first row whose box holds the point.
        let want = (0..500).find(|&k| {
            let s = ui.list.item_state(k, 0);
            y >= s.pos.y && y < s.pos.y + s.size.h
        });
        let got = pass::hit_test(&ui, &st, 5.0, y).and_then(|h| h.inner.map(|i| i.row as usize));
        assert_eq!(got, want, "y {y}: the list hit row {got:?}, a walk of every row finds {want:?}");
        if want.is_some() { rows_hit += 1 } else { gaps += 1 }
        y += 0.5;
    }
    println!("{rows_hit} points on a row and {gaps} in a gap, each the walk's answer");
    assert!(rows_hit > 0 && gaps > 0, "setup: the sweep met no row or no gap");
}

/// A painter whose surface is a window of the list: what `paint` culls to.
struct Window(fulgurite::DisplayList, [f32; 4]);

impl fulgurite::Painter for Window {
    fn rect(&mut self, r: [f32; 4], c: fulgurite::Color) {
        self.0.rect(r, c)
    }
    fn text_run(&mut self, r: [f32; 4], s: &str, size: f32, w: f32, lh: u8, a: fulgurite::style::TextLook, c: fulgurite::Color) {
        self.0.text_run(r, s, size, w, lh, a, c)
    }
    fn rounded_rect(&mut self, r: [f32; 4], c: fulgurite::Color, radius: f32) {
        self.0.rounded_rect(r, c, radius)
    }
    fn shadow(&mut self, r: [f32; 4], radius: f32, spread: f32, offset: Option<fulgurite::desc::Point>, color: fulgurite::display::Color) {
        self.0.shadow(r, radius, spread, offset, color)
    }
    fn stroked_rect(&mut self, r: [f32; 4], c: fulgurite::Color, radius: f32, width: f32) {
        self.0.stroked_rect(r, c, radius, width)
    }
    fn push_clip(&mut self, r: [f32; 4]) {
        self.0.push_clip(r)
    }
    fn pop_clip(&mut self) {
        self.0.pop_clip()
    }
    fn fills(&self) -> &[fulgurite::style::Fill] {
        self.0.fills()
    }
    fn path(&mut self, els: &[fulgurite::display::PathEl], xf: fulgurite::display::Affine, p: fulgurite::display::PathPaint) {
        self.0.path(els, xf, p)
    }
    fn clip_bounds(&self) -> Option<[f32; 4]> {
        Some(self.1)
    }
}

#[test]
fn a_lists_paint_culls_to_the_rows_a_walk_of_every_row_keeps() {
    let mut ui = LongList { list: rows(500) };
    let mut st = [NodeState::default(); LongList::NODE_COUNT];
    let mut styles = pass::default_styles(&ui);
    // A filled row, so each painted row is one command.
    fulgurite::style::cascade(
        LongList::SUB_TABLE,
        LongList::SEEDS,
        Stylesheet::new(&[Rule::new(Selector::Kind("fixed"), Patch::new().background(fulgurite::Color(1, 2, 3, 255)))]),
        &mut styles,
    );
    pass::layout(&mut ui, &styles, &mut st, TALL);
    for window in [[0.0, 0.0, 400.0, 300.0], [0.0, 2000.0, 400.0, 2600.0], [0.0, 5500.0, 400.0, 9.0e5], [0.0, 2001.5, 400.0, 2002.5]] {
        let want = (0..500)
            .filter(|&k| {
                let r = fulgurite::ops::rect_of(&ui.list.item_state(k, 0));
                !(r[2] <= window[0] || r[0] >= window[2] || r[3] <= window[1] || r[1] >= window[3])
            })
            .count();
        let mut out = Window(fulgurite::DisplayList::new(), window);
        pass::paint(&ui, &st, &mut out);
        let got = out.0.cmds.iter().filter(|c| matches!(c, Cmd::Rect { .. } | Cmd::RoundedRect { .. })).count();
        println!("window {window:?}: {got} rows painted, the walk keeps {want}");
        assert_eq!(got, want, "window {window:?}: the list painted {got} rows, a walk keeps {want}");
    }
}

#[test]
fn a_clean_list_keeps_its_box_and_a_pushed_row_is_laid_out() {
    use fulgurite::invalidate::{Boundaries, Invalidation};
    let mut ui = LongList { list: rows(20) };
    let mut st = [NodeState::default(); LongList::NODE_COUNT];
    let styles = pass::default_styles(&ui);
    let lay = |ui: &mut LongList, st: &mut [NodeState], mark: Option<usize>| {
        let mut b: Boundaries<16> = Boundaries::default();
        b.clear();
        if let Some(i) = mark {
            b.mark(i..i + 1);
        }
        // The root is always laid out (its own skip is not under test).
        b.mark(0..1);
        let mut m = fulgurite::BlockMetrics;
        let mut cx = fulgurite::LayoutCx::with_changed(&mut m, b.view());
        fulgurite::widget::Node::layout(ui, &mut cx, TALL, &styles, st, 0);
    };
    lay(&mut ui, &mut st, Some(1));
    let h0 = st[1].size.h;
    // A row changed and the list marked: laid out.
    ui.list.items[3].h = 60.0;
    lay(&mut ui, &mut st, Some(1));
    let h1 = st[1].size.h;
    // A row pushed with no mark at all: the list still lays it out.
    ui.list.items.push(Fixed { w: 40.0, h: 30.0 });
    lay(&mut ui, &mut st, None);
    let h2 = st[1].size.h;
    // A row changed with no mark: the boundary keeps the box, as a derived
    // container's does (the application owes the mark).
    ui.list.items[0].h = 90.0;
    lay(&mut ui, &mut st, None);
    let h3 = st[1].size.h;
    println!("list height {h0} -> {h1} (marked) -> {h2} (pushed) -> {h3} (unmarked change, kept)");
    assert!(h1 > h0, "a marked change was not laid out");
    assert_eq!(h2, h1 + 4.0 + 30.0, "a pushed row was not laid out");
    assert_eq!(h3, h2, "a clean list under the same limits was laid out again");
}

// ---- M92/T92.70: a named row is the only one laid out (R-g-frame-7) ----

/// A row that counts its own layouts, so "how many rows did the frame lay
/// out" is a count and not a timing. `h` is its height.
#[derive(Default)]
struct Counted {
    w: f32,
    h: f32,
    layouts: core::cell::Cell<u32>,
}

impl Widget for Counted {
    const ARENA_NAMES: fulgurite::widget::ArenaNames = fulgurite::widget::ArenaNames::NONE;
    const NODE_COUNT: usize = 1;
    const DEPTH: usize = 1;
    const STACK: usize = ::fulgurite::desc::LEAF_STACK_BYTES;
    const IS_RIGID: bool = false;
    const SUB_TABLE: &'static [fulgurite::desc::NodeDesc] =
        &[fulgurite::desc::NodeDesc::new(0, fulgurite::desc::NO_PARENT, 0, 0, 0)];
    const KIND: &'static str = "counted";
    const SEEDS: &'static [fulgurite::style::Seed] =
        &[fulgurite::style::Seed::unlinted("counted", <Counted as Widget>::type_defaults)];

    fn type_defaults() -> fulgurite::style::Style {
        fulgurite::style::Style::default()
    }
}

impl fulgurite::widget::Node for Counted {
    fn layout(
        &mut self,
        _cx: &mut fulgurite::LayoutCx,
        limits: Constraints,
        style: &[fulgurite::style::Style],
        st: &mut [NodeState],
        i: usize,
    ) -> fulgurite::Size {
        self.layouts.set(self.layouts.get() + 1);
        let s = fulgurite::ops::resolve_self(limits, &style[i], fulgurite::Size { w: self.w, h: self.h });
        fulgurite::ops::record_painted(st, i, limits, s, &style[i])
    }

    fn paint(&self, _st: &[NodeState], _i: usize, _out: &mut dyn fulgurite::Painter) {}

    fulgurite::leaf_common!(Counted, 0);
}

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct CountedList {
    #[widget_id("list")]
    list: List<Counted>,
}

/// One row of 10,000 changed, the list marked and the row named: the
/// frame lays out that row and no other, and the list follows it. A
/// marked list with no row named still lays out every row, which is what
/// a list without names must keep doing. **A named row that changes
/// height moves what every row after it is offered** (a list offers each
/// row the height left), so those rows are laid out too: counted here,
/// bounded by the rows below it.
#[test]
fn a_named_row_is_the_only_row_laid_out() {
    use fulgurite::invalidate::{Boundaries, Invalidation};
    const N: usize = 10_000;
    let mut ui = CountedList { list: List::new((0..N).map(|_| Counted { w: 40.0, h: 10.0, ..Default::default() }).collect()) };
    let mut st = [NodeState::default(); CountedList::NODE_COUNT];
    let styles = pass::default_styles(&ui);
    let lay = |ui: &mut CountedList, st: &mut [NodeState]| -> u32 {
        for r in &ui.list.items {
            r.layouts.set(0);
        }
        let mut b: Boundaries<16> = Boundaries::default();
        b.clear();
        b.mark(0..2);
        let mut m = fulgurite::BlockMetrics;
        let mut cx = fulgurite::LayoutCx::with_changed(&mut m, b.view());
        fulgurite::widget::Node::layout(ui, &mut cx, TALL, &styles, st, 0);
        ui.list.items.iter().map(|r| r.layouts.get()).sum()
    };
    lay(&mut ui, &mut st);
    ui.list.items[N / 2].w = 80.0;
    let all = lay(&mut ui, &mut st);
    let w1 = st[1].size.w;
    ui.list.items[N / 2].w = 120.0;
    ui.list.mark_row(N / 2);
    let named = lay(&mut ui, &mut st);
    let w2 = st[1].size.w;
    let h0 = st[1].size.h;
    ui.list.items[N / 2].h = 30.0;
    ui.list.mark_row(N / 2);
    let taller = lay(&mut ui, &mut st);
    let h1 = st[1].size.h;
    println!(
        "{N} rows: marked {all} row layouts (a list with no names), named {named} (bound 1), named and taller {taller} (bound {}); width {w1} -> {w2}, height {h0} -> {h1}",
        N - N / 2
    );
    assert_eq!(all as usize, N, "a marked list with no row named did not lay out every row");
    assert_eq!(named, 1, "a named row's frame laid out {named} rows");
    assert_eq!(w2, 120.0, "the named row's new width did not reach the list");
    assert!(taller as usize <= N - N / 2, "a taller named row laid out {taller} rows, more than it and the rows below it");
    assert_eq!(h1, h0 + 20.0, "the named row's new height did not reach the list");
}
