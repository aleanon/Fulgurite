//! M8: the scroll region — A1's containment, A5's constraints, A6's
//! clamp, A7's forbidden nesting.

use fulgurite::hatch::Either;
use fulgurite_widgets::ops::{Fixed, Label, Spacer};
use fulgurite::repeat::{noop_bind, Repeat};
use fulgurite_widgets::scroll::ScrollView;
use fulgurite::style::{Length, Patch, Rule, Selector, Stylesheet};
use fulgurite::widget::Node;
use fulgurite::{pass, Cmd, Constraints, DisplayList, NodeState, StaticTree, Widget};

const VIEW: Constraints = Constraints { min_w: 0.0, max_w: 200.0, min_h: 0.0, max_h: 100.0 };

/// Four fixed blocks, 60px each: 240px of content in a 100px viewport.
#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct Tall {
    a: Fixed,
    b: Fixed,
    c: Fixed,
    d: Fixed,
}

/// A column with a `Fill` spacer in it — the A5 NaN repro.
#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct WithFill {
    #[widget_id("gap")]
    gap: Spacer,
    #[widget_id("tail")]
    tail: Label,
}

fn tall() -> ScrollView<Tall> {
    let mut s = ScrollView::new(Tall::default());
    for f in [&mut s.content.a, &mut s.content.b, &mut s.content.c, &mut s.content.d] {
        f.w = 50.0;
        f.h = 60.0;
    }
    s
}

fn laid<W: Widget + Node>(w: &mut W, sheet: &[Rule]) -> Vec<NodeState> {
    let mut st = vec![NodeState::default(); W::NODE_COUNT];
    let mut sty = pass::default_styles(w);
    if !sheet.is_empty() {
        fulgurite::style::cascade_deep(w, Stylesheet::new(sheet), &mut sty);
    }
    pass::layout(w, &sty, &mut st, VIEW);
    st
}

#[test]
fn content_may_exceed_the_viewport_and_the_scroller_still_fits_it() {
    let mut s = tall();
    let st = laid(&mut s, &[]);
    assert_eq!(st[0].size.h, 100.0, "the scroller fills the viewport, not the content");
    assert_eq!(st[1].size.h, 240.0, "the content measures its natural height");
}

#[test]
fn a_fill_child_inside_a_scroller_resolves_against_the_viewport_and_never_nans() {
    // A5's repro: `ScrollView { Column { Spacer /* Fill */, Label } }`.
    // The tempting implementation loosens the main axis to infinity, and
    // then `free = (inf - inf).max(0.0)` is NaN.
    let mut s = ScrollView::new(WithFill::default());
    s.content.tail.set("tail");
    let st = laid(&mut s, &[Rule::new(Selector::Id("gap"), Patch::new().height(Length::FILL))]);

    for (i, n) in st.iter().enumerate() {
        for v in [n.size.w, n.size.h, n.pos.x, n.pos.y] {
            assert!(v.is_finite(), "node {i} has a non-finite number: {n:?}");
        }
    }
    let gap = st[2];
    assert!(gap.size.h <= 100.0, "Fill means the viewport, not the content: {}", gap.size.h);
}

#[test]
fn the_offset_is_clamped_to_the_overflow_after_measuring() {
    // A6: content extent is known only after layout, so `layout` clamps.
    // A wheel handler may write anything.
    let mut s = tall();
    s.scroll = 1e9;
    let st = laid(&mut s, &[]);
    assert_eq!(s.scroll, 140.0, "240 of content in a 100 viewport overflows by 140");
    assert_eq!(s.overflow(&st, 0), 140.0);

    s.scroll = -50.0;
    laid(&mut s, &[]);
    assert_eq!(s.scroll, 0.0, "and cannot go above the top");

    // A non-finite offset is not clamped into a non-finite one.
    s.scroll = f32::NAN;
    laid(&mut s, &[]);
    assert_eq!(s.scroll, 0.0, "NaN is reset, not propagated");
}

/// M91 (R-l-43): `overflow()` is the range `scroll` is clamped to, with
/// padding too. It subtracted the scroller's outer box, padding included,
/// while layout clamps against the viewport inside the padding — so a
/// "scroll to the end" written as `scroll = overflow()` stopped short by
/// the padding on the main axis.
#[test]
fn overflow_is_the_clamp_range_when_the_scroller_has_padding() {
    use fulgurite::style::Edges;
    let sheet = [Rule::new(Selector::Kind("scrollview"), Patch::new().padding(Edges::all(10.0)))];
    let mut s = tall();
    s.scroll = 1e9;
    let st = laid(&mut s, &sheet);
    println!("padded: outer {}, content {}, scroll clamped to {}, overflow() {}", st[0].size.h, st[1].size.h, s.scroll, s.overflow(&st, 0));
    assert_eq!(st[0].size.h, 100.0, "setup: the scroller is still 100 tall");
    assert_eq!(s.scroll, 160.0, "setup: the padding landed -- 240 of content in an 80 px viewport");
    assert_eq!(s.overflow(&st, 0), s.scroll, "overflow() against the offset layout clamped to");
}

#[test]
fn content_that_does_not_overflow_cannot_be_scrolled() {
    let mut s = ScrollView::new(Tall::default());
    s.content.a.h = 10.0;
    s.scroll = 500.0;
    laid(&mut s, &[]);
    assert_eq!(s.scroll, 0.0, "nothing to scroll");
}

#[test]
fn paint_is_clipped_to_the_viewport_and_hit_agrees_with_it() {
    let mut s = tall();
    s.scroll = 0.0;
    let mut st = vec![NodeState::default(); <ScrollView<Tall> as Widget>::NODE_COUNT];
    let sty = pass::default_styles(&s);
    pass::layout(&mut s, &sty, &mut st, VIEW);

    let mut list = DisplayList::new();
    pass::paint(&s, &st, &mut list);
    let clips = list.cmds.iter().filter(|c| matches!(c, Cmd::PushClip { .. })).count();
    assert!(clips >= 1, "the scroller opens a clip scope");
    let Some(Cmd::PushClip { rect }) = list.cmds.iter().find(|c| matches!(c, Cmd::PushClip { .. }))
    else {
        panic!("no clip")
    };
    assert_eq!(rect[3] - rect[1], 100.0, "the scope is the viewport, not the content");

    // The fourth block sits at y=180, well past the viewport: painted
    // (and clipped away), never hit.
    assert!(pass::hit_test(&s, &st, 10.0, 190.0).is_none(), "outside the viewport is not hit");
    assert!(pass::hit_test(&s, &st, 10.0, 50.0).is_some(), "inside it is");
}

#[test]
fn scrolling_moves_the_content_and_the_hit_target_together() {
    let mut s = tall();
    let mut st = vec![NodeState::default(); <ScrollView<Tall> as Widget>::NODE_COUNT];
    let sty = pass::default_styles(&s);
    pass::layout(&mut s, &sty, &mut st, VIEW);
    let before = pass::hit_test(&s, &st, 10.0, 70.0).map(|h| h.node);

    s.scroll = 60.0;
    pass::layout(&mut s, &sty, &mut st, VIEW);
    let after = pass::hit_test(&s, &st, 10.0, 10.0).map(|h| h.node);
    assert_eq!(before, after, "the row that was at y=70 is at y=10 after scrolling 60");
    assert_eq!(st[1].pos.y, -60.0, "the content is placed at the offset");
}

#[test]
fn a_scroller_does_not_claim_rigidity_its_style_can_break() {
    // By default a scroller's size comes from its parent (`Fill` on both
    // axes). A sheet may make an axis `Shrink`, and then it sizes to its
    // content up to its offer (M104/T104.1, GitHub #9), so the type cannot
    // promise a size independent of its content.
    const _: () = assert!(!<ScrollView<Tall> as Widget>::IS_RIGID);
    assert_eq!(<ScrollView<Tall> as Widget>::NODE_COUNT, 1 + Tall::NODE_COUNT);
    assert!(fulgurite::widget::table_is_well_formed(<ScrollView<Tall> as Widget>::SUB_TABLE));
}

#[test]
fn a_repeat_reports_itself_as_a_virtualizer() {
    // What A7's `W1008` lint keys on. Asserted here rather than only in
    // the agent crate so the signal cannot be removed from the core
    // without a core test failing.
    let r = Repeat::<Tall, ()>::new(10, 24.0, noop_bind);
    assert!(r.virtualizes(), "a Repeat windows its content");
    assert!(!Tall::default().virtualizes(), "an ordinary container does not");
    assert!(!tall().virtualizes(), "and neither does a scroller");
}

#[test]
fn a_scroller_inside_an_either_branch_works() {
    // The composition T8.0 was sequenced before this milestone for.
    type Tabs = Either<ScrollView<Tall>, Label>;
    let mut e: Tabs = Either::new(tall(), Label::new("other"));
    let mut st = vec![NodeState::default(); <Tabs as Widget>::NODE_COUNT];
    let sty = pass::default_styles(&e);
    pass::layout(&mut e, &sty, &mut st, VIEW);

    // The scroller is branch A's root, at index 1.
    assert_eq!(st[1].size.h, 100.0, "the scroller fills the viewport inside the branch");
    assert_eq!(st[2].size.h, 240.0, "and its content still overflows");
}

#[test]
fn the_repeaters_f32_scroll_ceiling_has_a_number() {
    // Deferred twice without one (`docs/step3-repeaters.md`). `f32`
    // holds consecutive integers exactly to 2^24; past that, one ulp of
    // `scroll` exceeds a row and rows become unreachable.
    let r = Repeat::<Tall, ()>::new(0, 24.0, noop_bind);
    assert_eq!(r.max_addressable_rows(), 699_050, "24 px rows");

    let fine = Repeat::<Tall, ()>::new(0, 1.0, noop_bind);
    assert_eq!(fine.max_addressable_rows(), 16_777_216, "1 px rows");

    // The ceiling is a property of the extent, and a degenerate extent
    // addresses nothing rather than dividing by it.
    let bad = Repeat::<Tall, ()>::new(0, 0.0, noop_bind);
    assert_eq!(bad.max_addressable_rows(), 0);

    // At the ceiling, the last row is still selectable: one ulp of the
    // offset is no wider than a row.
    let extent = 24.0f32;
    let last = (699_050 - 1) as f32 * extent;
    assert!(
        (last + extent) - last >= extent,
        "an offset one row past {last} must be representable"
    );
}

// ---- C3/C4: the scroller consumes the wheel, and chains -------------

use fulgurite::event::Event;

#[derive(fulgurite::App, Default)]
struct Page {
    #[tree]
    ui: ScrollView<Tall>,
}

fn page() -> Page {
    let mut p = Page::default();
    for f in [&mut p.ui.content.a, &mut p.ui.content.b, &mut p.ui.content.c, &mut p.ui.content.d] {
        f.w = 50.0;
        f.h = 60.0;
    }
    p
}

fn wheel(p: &mut Page, st: &mut [NodeState], dy: f32) -> bool {
    let sty = pass::default_styles(p.ui_ref());
    pass::layout(&mut p.ui, &sty, st, VIEW);
    let mut input = fulgurite::event::InputState::default();
    pass::dispatch(p, &sty, st, &mut input, &Event::Scroll { x: 10.0, y: 10.0, dx: fulgurite::Pan::ZERO, dy })
}

impl Page {
    fn ui_ref(&self) -> &ScrollView<Tall> {
        &self.ui
    }
}

#[test]
fn a_wheel_event_scrolls_the_region_it_lands_in() {
    // C3: before this, `input.scroll` was enqueued, drained and dropped
    // — the event vocabulary existed and nothing consumed it.
    let mut p = page();
    let mut st = vec![NodeState::default(); <ScrollView<Tall> as Widget>::NODE_COUNT];
    assert!(wheel(&mut p, &mut st, -20.0), "the scroller consumed the wheel");
    assert_eq!(p.ui.scroll, 20.0);
    assert!(wheel(&mut p, &mut st, -20.0));
    assert_eq!(p.ui.scroll, 40.0);
}

#[test]
fn a_scroller_at_its_end_declines_so_a_parent_can_chain() {
    // C4. The `bool` from `on_event` is the whole mechanism: at the end
    // of travel the scroller returns false and `dispatch` keeps walking
    // up. Without it, an inner list at its bottom would swallow the rest
    // of the gesture and the page would not move.
    let mut p = page();
    let mut st = vec![NodeState::default(); <ScrollView<Tall> as Widget>::NODE_COUNT];

    assert!(!wheel(&mut p, &mut st, 20.0), "already at the top: declined");
    assert_eq!(p.ui.scroll, 0.0);

    // Drive to the bottom, then past it.
    for _ in 0..10 {
        wheel(&mut p, &mut st, -50.0);
    }
    assert_eq!(p.ui.scroll, 140.0, "clamped to the overflow");
    assert!(!wheel(&mut p, &mut st, -50.0), "at the bottom: declined, so a parent gets it");
}

#[test]
fn a_wheel_over_content_that_fits_is_declined() {
    let mut p = Page::default();
    p.ui.content.a.h = 10.0;
    let mut st = vec![NodeState::default(); <ScrollView<Tall> as Widget>::NODE_COUNT];
    assert!(!wheel(&mut p, &mut st, -50.0), "nothing to scroll, nothing consumed");
}

// ---- M92/T92.93 (R-g-trait-11): the horizontal delta has a consumer ----

/// Four blocks side by side, 80 px each: 320 px in a 200 px viewport.
#[derive(StaticTree, Default)]
#[widget(row, spacing = 0.0)]
struct Wide {
    a: Fixed,
    b: Fixed,
    c: Fixed,
    d: Fixed,
}

/// A horizontal strip inside a vertical page: the nesting a sideways pan
/// has to find its way through.
#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct Stack {
    #[widget_id("strip")]
    strip: ScrollView<Wide>,
    pad: Fixed,
}

#[derive(fulgurite::App, Default)]
struct Nested {
    #[tree]
    ui: ScrollView<Stack>,
}

fn nested() -> Nested {
    let mut n = Nested::default();
    let mut strip = ScrollView::horizontal(Wide::default());
    for f in [&mut strip.content.a, &mut strip.content.b, &mut strip.content.c, &mut strip.content.d] {
        f.w = 80.0;
        f.h = 40.0;
    }
    n.ui.content.strip = strip;
    // 40 px of strip over 200 px of padding: the page overflows by 140.
    n.ui.content.pad.w = 10.0;
    n.ui.content.pad.h = 200.0;
    n
}

/// One wheel event over the strip; answers whether anything consumed it.
fn pan(n: &mut Nested, dx: f32, dy: f32) -> bool {
    // A scroller fills its parent by default, and a vertical page hands
    // its content no height to fill: the strip is given one.
    let sheet = [Rule::new(Selector::Id("strip"), Patch::new().height(Length::Fixed(40.0)))];
    let mut sty = pass::default_styles(&n.ui);
    fulgurite::style::cascade_deep(&mut n.ui, Stylesheet::new(&sheet), &mut sty);
    let mut st = vec![NodeState::default(); <ScrollView<Stack> as Widget>::NODE_COUNT];
    pass::layout(&mut n.ui, &sty, &mut st, VIEW);
    let strip = fulgurite::style::index_of_wid(<ScrollView<Stack> as Widget>::SUB_TABLE, "strip").unwrap();
    let hit = pass::hit_test(&n.ui, &st, 10.0, 10.0).map(|h| h.node as usize);
    assert!(hit.is_some_and(|h| h >= strip), "setup: (10, 10) is over node {hit:?}, not the strip at {strip} or its content");
    let mut input = fulgurite::event::InputState::default();
    let ev = Event::Scroll { x: 10.0, y: 10.0, dx: fulgurite::Pan::from_px(dx), dy };
    pass::dispatch(n, &sty, &mut st, &mut input, &ev)
}

/// **A sideways pan scrolls the horizontal scroller it is over, and the
/// vertical one around it leaves it alone** — M92/T92.93.
///
/// `Event::Scroll` carried `dy` only, so a horizontal `ScrollView` could
/// be scrolled by a vertical wheel and by nothing else: a two-finger pan
/// sideways arrived as `dy: 0` and moved nothing. The plan and the
/// review both say no widget has a horizontal axis;
/// `ScrollView::horizontal` is one, and it is what reads `dx`.
#[test]
fn a_sideways_pan_scrolls_the_horizontal_scroller_under_it() {
    let mut n = nested();
    assert!(pan(&mut n, -30.0, 0.0), "nothing consumed a sideways pan over a horizontal strip");
    println!("pan dx -30: strip {} (want 30), page {} (want 0)", n.ui.content.strip.scroll, n.ui.scroll);
    assert_eq!((n.ui.content.strip.scroll, n.ui.scroll), (30.0, 0.0), "the pan did not scroll the strip alone");
    // A diagonal pan: the strip takes its own axis's half.
    assert!(pan(&mut n, -10.0, -99.0));
    assert_eq!((n.ui.content.strip.scroll, n.ui.scroll), (40.0, 0.0), "a diagonal pan moved the strip by something other than its dx");
    // At the strip's end the pan is declined and reaches the page, which
    // is vertical and has no use for it: nobody consumes it.
    assert!(pan(&mut n, -100.0, 0.0));
    assert_eq!(n.ui.content.strip.scroll, 120.0, "clamped to the strip's overflow");
    assert!(!pan(&mut n, -100.0, 0.0), "a sideways pan past the strip's end was consumed by the vertical page");
    assert_eq!(n.ui.scroll, 0.0, "the vertical page scrolled on a horizontal delta");
}

/// A plain wheel over a strip still scrolls it, as it did when the event
/// had only `dy` — and a vertical wheel with the strip at its end chains
/// to the page.
#[test]
fn a_plain_wheel_still_scrolls_a_horizontal_strip() {
    let mut n = nested();
    assert!(pan(&mut n, 0.0, -25.0));
    assert_eq!((n.ui.content.strip.scroll, n.ui.scroll), (25.0, 0.0));
    assert!(pan(&mut n, 0.0, -100.0));
    assert_eq!((n.ui.content.strip.scroll, n.ui.scroll), (120.0, 0.0), "clamped to the strip's overflow");
    assert!(pan(&mut n, 0.0, -30.0), "with the strip at its end the wheel should chain to the page");
    assert_eq!((n.ui.content.strip.scroll, n.ui.scroll), (120.0, 30.0));
}

// ---- R3-F10: the ceiling, enforced (M44/T44.7) -------------------------
//
// `Repeat::MAX_ADDRESSABLE_EXTENT`'s rustdoc said that above the ceiling
// `layout` debug-asserts and a release build "scrolls with gaps". No
// assertion existed, and the failure was not gaps: `place` computes each
// row's offset as `(first + k) * extent - scroll` in `f32`, and at a
// billion pixels one ulp is 64 px, so rows land on top of each other and
// a click at the centre of a painted row reaches a different row.

/// 50 million 20 px rows: a billion pixels, sixty times the ceiling.
const HUGE: usize = 50_000_000;
const ROW: f32 = 20.0;

fn size_row(f: &mut Fixed, _: usize, _: &()) {
    f.w = 50.0;
    f.h = ROW;
}

fn repeat_at_max_scroll(count: usize) -> (Repeat<Fixed, ()>, Vec<NodeState>) {
    let mut r = Repeat::<Fixed, ()>::new(count, ROW, size_row);
    // Clamped at use to `max_scroll`, so this is "scrolled to the end".
    r.scroll = f32::MAX;
    let styles = pass::default_styles(&r);
    let mut st = vec![NodeState::default(); <Repeat<Fixed, ()> as Widget>::NODE_COUNT];
    let mut m = fulgurite::cx::BlockMetrics;
    let mut cx = fulgurite::LayoutCx::new(&mut m);
    // 380 px: a window of twenty rows, the review's shape.
    let tall = Constraints { min_w: 0.0, max_w: 200.0, min_h: 0.0, max_h: 380.0 };
    Node::layout(&mut r, &mut cx, tall, &styles, &mut st, 0);
    Node::place(&mut r, fulgurite::Point { x: 0.0, y: 0.0 }, &styles, &mut st, 0);
    (r, st)
}

/// For every materialised row whose painted centre is inside the
/// viewport: does a hit there reach that row? And how far is each row
/// from one extent below the row before it — the spacing a list of
/// uniform rows must have, whatever its scroll? Returns
/// `(checked, disagreements, worst spacing error in px)`.
fn probe_versus_paint(r: &Repeat<Fixed, ()>, st: &[NodeState]) -> (usize, usize, f32) {
    let vh = st[0].size.h;
    let (mut checked, mut bad, mut worst) = (0, 0, 0.0f32);
    for k in 0..r.window_len() {
        let row = r.first_row() + k;
        let rs = r.row_state(k);
        if k > 0 {
            let gap = rs.pos.y - r.row_state(k - 1).pos.y;
            worst = worst.max((gap - ROW).abs());
        }
        let (cx, cy) = (rs.pos.x + rs.size.w / 2.0, rs.pos.y + rs.size.h / 2.0);
        if cy < 0.0 || cy >= vh {
            continue;
        }
        checked += 1;
        let hit_row = r.hit(st, 0, cx, cy).and_then(|h| h.inner).map(|x| x.row as usize);
        if hit_row != Some(row) {
            bad += 1;
        }
    }
    (checked, bad, worst)
}

/// **A repeater past the ceiling clamps, so every materialised row is
/// where it is painted** — in every build.
///
/// T44.0 wrote this as two tests: a debug `should_panic` naming the
/// ceiling, and this one for release only. T44.7 decided against the
/// panic (the count is data; `Repeat::MAX_ADDRESSABLE_EXTENT` says why),
/// so the clamp is what every build does and this runs in both.
#[test]
fn a_repeater_past_the_ceiling_disagrees_nowhere() {
    let (r, st) = repeat_at_max_scroll(HUGE);
    let (checked, bad, worst) = probe_versus_paint(&r, &st);
    println!(
        "count {HUGE}, extent {ROW}: {bad} of {checked} rows disagree (bound 0); worst spacing error {worst:.1} px (bound 0.5); window {}; reachable {} of {HUGE}",
        r.window_len(),
        r.reachable_rows()
    );
    assert!(checked > 0, "setup: no materialised row was inside the viewport");
    assert_eq!(bad, 0, "a hit at a painted row's centre reached another row");
    assert!(worst <= 0.5, "rows are {worst} px off one extent apart, so they overlap");
    assert_eq!(r.reachable_rows(), r.max_addressable_rows(), "the count was not clamped to the ceiling");
    assert!(r.first_row() + r.window_len() <= r.max_addressable_rows(), "a row past the ceiling was materialised");
}

/// The accept direction, in both build modes: an ordinary list neither
/// panics nor disagrees.
#[test]
fn a_repeater_below_the_ceiling_agrees_everywhere() {
    let (r, st) = repeat_at_max_scroll(100);
    let (checked, bad, worst) = probe_versus_paint(&r, &st);
    println!("count 100, extent {ROW}: {bad} of {checked} rows disagree (bound 0); worst spacing error {worst:.1} px (bound 0.5)");
    assert!(checked > 0, "setup: no materialised row was inside the viewport");
    assert_eq!(bad, 0);
    assert!(worst <= 0.5);
}

// ---- M44/T44.10: the keyboard, and a drag on the bar -------------------

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct Buttons {
    a: fulgurite_widgets::ops::Button<ScApp>,
    b: fulgurite_widgets::ops::Button<ScApp>,
    c: fulgurite_widgets::ops::Button<ScApp>,
    d: fulgurite_widgets::ops::Button<ScApp>,
}

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct ScUi {
    #[widget_id("sv")]
    sv: ScrollView<Buttons>,
}

#[derive(fulgurite::App, Default)]
struct ScApp {
    #[tree]
    ui: ScUi,
}

struct Sc {
    app: ScApp,
    sty: Vec<fulgurite::Style>,
    st: Vec<NodeState>,
    input: fulgurite::event::InputState,
}

impl Sc {
    /// Four 60 px buttons, 240 px of content, in a 100 px viewport.
    fn new() -> Sc {
        let mut app = ScApp::default();
        for b in [&mut app.ui.sv.content.a, &mut app.ui.sv.content.b, &mut app.ui.sv.content.c, &mut app.ui.sv.content.d] {
            b.label = "b";
        }
        let sheet = [
            // Full width, so the bar is drawn **over** the buttons: a press
            // there must take the bar, not the button under it. With
            // narrower buttons the bar sat over empty space and the view
            // was hit anyway, so dropping the bar's priority left the drag
            // gate green.
            Rule::new(Selector::Kind("button"), Patch::new().height(Length::Fixed(60.0)).width(Length::Fixed(200.0))),
            Rule::new(Selector::Id("sv"), Patch::new().height(Length::Fixed(100.0)).width(Length::Fixed(200.0))),
        ];
        let mut sty = pass::default_styles(&app.ui);
        fulgurite::style::cascade_deep(&mut app.ui, Stylesheet::new(&sheet), &mut sty);
        let mut f = Sc { app, sty, st: vec![NodeState::default(); ScUi::NODE_COUNT], input: Default::default() };
        f.frame();
        f
    }
    fn frame(&mut self) {
        pass::layout(&mut self.app.ui, &self.sty, &mut self.st, VIEW);
    }
    fn send(&mut self, ev: fulgurite::Event) -> bool {
        let h = pass::dispatch(&mut self.app, &self.sty, &mut self.st, &mut self.input, &ev);
        self.frame();
        h
    }
}

/// **PageDown, End and Home scroll the view** from a focused control
/// inside it, and focus stays where it was.
#[test]
fn the_keyboard_scrolls_a_scroll_view_from_a_control_inside_it() {
    use fulgurite::{Event, Key};
    let mut f = Sc::new();
    assert!(f.st[1].size.h == 100.0 && f.st[2].size.h == 240.0, "setup: 240 px of content in a 100 px view");
    f.input.focus = Some(3); // the first button
    let mut seen = Vec::new();
    for key in [Key::PageDown, Key::End, Key::Home] {
        let handled = f.send(Event::Key { key, down: true });
        seen.push((key, handled, f.app.ui.sv.scroll));
    }
    println!("from the first button: {seen:?} (expected 90, 140, 0); focus {:?}", f.input.focus);
    assert_eq!(seen.iter().map(|x| x.2).collect::<Vec<_>>(), vec![90.0, 140.0, 0.0], "the keyboard did not scroll");
    assert_eq!(f.input.focus, Some(3), "scrolling moved focus");
    // At the top, PageUp declines: a parent scroller would get it.
    assert!(!f.send(Event::Key { key: Key::PageUp, down: true }), "PageUp at the top was consumed");
}

/// **The bar can be dragged**: a press on the thumb takes it, a move
/// scrolls in proportion, and after the release a move scrolls nothing.
/// A press on the content beside the bar does not grab it.
#[test]
fn a_drag_on_the_bar_scrolls_and_a_press_beside_it_does_not() {
    use fulgurite::Event;
    let mut f = Sc::new();
    let sv = f.st[1];
    // The thumb: 100 / 240 of a 100 px track, at the top.
    let (bx, by) = (sv.pos.x + sv.size.w - 4.0, sv.pos.y + 10.0);
    let hit = pass::hit_test(&f.app.ui, &f.st, bx, by).expect("the bar");
    println!("press on the bar at ({bx}, {by}) hits node {} (the view is 1)", hit.node);
    assert_eq!(hit.node, 1, "a press on the bar hit the button under it instead of the bar");
    f.send(Event::down(bx, by));
    assert_eq!(f.input.capture, Some(1), "the press on the bar did not take the drag");
    f.send(Event::PointerMove { x: bx, y: by + 29.0 });
    let dragged = f.app.ui.sv.scroll;
    f.send(Event::up(bx, by + 29.0));
    f.send(Event::PointerMove { x: bx, y: by + 60.0 });
    println!("dragged 29 px of a 58 px run: scroll {dragged} (expected 70 of 140); after release {}", f.app.ui.sv.scroll);
    assert!((dragged - 70.0).abs() < 1.0, "the drag scrolled {dragged}, not half the overflow");
    assert_eq!(f.app.ui.sv.scroll, dragged, "a move after the release still dragged");

    let mut g = Sc::new();
    g.send(Event::down(sv.pos.x + 20.0, by));
    g.send(Event::PointerMove { x: sv.pos.x + 20.0, y: by + 29.0 });
    g.send(Event::up(sv.pos.x + 20.0, by + 29.0));
    println!("press on the content beside the bar, dragged: scroll {} (expected 0)", g.app.ui.sv.scroll);
    assert_eq!(g.app.ui.sv.scroll, 0.0, "a press on the content scrolled like the bar");
}
