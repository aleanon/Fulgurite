//! **Size limits and an aspect ratio clamp a node's own box** — M63/T63.1
//! (`docs/plan-style-capabilities.md` §2.3, §8.3 item 14).
//!
//! A box is decided twice since M56 and M92/T92.94: before its children,
//! `ops::within_own_size` turns the node's own size into what its content
//! is offered, and after them `ops::resolve_self` resolves the box from
//! the content. **So the limits clamp in both**, and the gate that tells
//! the two apart is a `Fill` child: a `max-width: 200px` `Fill` column
//! offered 500 px resolves 200 wide either way, but only the first clamp
//! lays its `Fill` child out 200 wide rather than 500 — M56's `Fixed`
//! defect again, which is the injection (clamp in `resolve_self` only).
//!
//! The gates: a minimum wins over a `Shrink` box, a maximum over `Fill`
//! and over `Fixed`, a minimum over a maximum; the ratio holds under each
//! axis's constraint; a label with a `max-width` wraps at its limit
//! rather than at its offer; and a repeater's row is clamped too.

use fulgurite::display::{Cmd, DisplayList};
use fulgurite::repeat::Repeat;
use fulgurite::style::{Length, Patch, Rule, Selector, Style, Stylesheet};
use fulgurite::widget::{Node, Widget};
use fulgurite::ops::{resolve_self, within_own_size};
use fulgurite::{Constraints, NodeState, Point, Size, StaticTree};
use fulgurite_widgets::ops::{Label, Spacer};

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct Boxed {
    #[widget_id("fill")]
    fill: Spacer,
}

/// A column around the box, so its cross-`Fill` stretch in `place` is in
/// every case too: a stretch to the column's width would undo the clamp.
#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct Ui {
    #[widget_id("box")]
    boxed: Boxed,
}

/// The same box as a row, so its width is the main axis: a column's width
/// is its cross axis, and `place` stretches a cross-`Fill` child to the
/// column's settled width afterwards, which repairs the child itself (not
/// what it laid out inside it) whichever clamp is missing.
#[derive(StaticTree, Default)]
#[widget(row, spacing = 0.0)]
struct RowBoxed {
    #[widget_id("fill")]
    fill: Spacer,
}

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct RowUi {
    #[widget_id("box")]
    boxed: RowBoxed,
}

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct Text {
    #[widget_id("label")]
    label: Label<&'static str>,
}

const LONG: &str = "a label to wrap at 100 px";

fn offer(w: f32, h: f32) -> Constraints {
    Constraints { min_w: 0.0, max_w: w, min_h: 0.0, max_h: h }
}

/// Lay `ui` out and place it under `limits` with `sheet`; answer each
/// node's size, by id.
fn laid_out<W: Widget + Node>(ui: &mut W, limits: Constraints, sheet: &[Rule], ids: &[&str]) -> Vec<(f32, f32)> {
    let mut styles = vec![Style::default(); W::NODE_COUNT];
    fulgurite::style::cascade_deep(ui, Stylesheet::new(sheet), &mut styles);
    let mut st = vec![NodeState::default(); W::NODE_COUNT];
    let mut m = fulgurite::cx::BlockMetrics;
    {
        let mut cx = fulgurite::LayoutCx::new(&mut m);
        Node::layout(ui, &mut cx, limits, &styles, &mut st, 0);
    }
    Node::place(ui, Point { x: 0.0, y: 0.0 }, &styles, &mut st, 0);
    let table = W::SUB_TABLE;
    ids.iter()
        .map(|w| {
            let k = fulgurite::style::index_of_wid(table, w).expect("a node");
            (st[k].size.w, st[k].size.h)
        })
        .collect()
}

/// `#box` styled by `boxed` and its child `#fill` by `fill`, under `limits`:
/// the box's size and the child's.
fn sizes_with(limits: Constraints, boxed: Patch, fill: Patch) -> [(f32, f32); 2] {
    let sheet = [Rule::new(Selector::Id("box"), boxed), Rule::new(Selector::Id("fill"), fill)];
    let v = laid_out(&mut Ui::default(), limits, &sheet, &["box", "fill"]);
    [v[0], v[1]]
}

/// The same with the child `Fill` both ways.
fn sizes(limits: Constraints, boxed: Patch) -> [(f32, f32); 2] {
    sizes_with(limits, boxed, Patch::new().width(Length::FILL).height(Length::FILL))
}

fn boxed(boxed: Patch) -> [(f32, f32); 2] {
    sizes(offer(500.0, 400.0), boxed)
}

/// `#label`, holding [`LONG`] and styled by `label`, offered 500x400.
fn label(label: Patch) -> (f32, f32) {
    let mut ui = Text { label: Label::new(LONG) };
    laid_out(&mut ui, offer(500.0, 400.0), &[Rule::new(Selector::Id("label"), label)], &["label"])[0]
}

/// **A maximum wins over `Fill`, and its `Fill` child is laid out inside
/// it** — the gate that names the child. Clamped in `resolve_self` alone,
/// the box still reads 200 and the child 500.
#[test]
fn a_max_width_fill_column_lays_its_fill_child_out_inside_the_limit() {
    let [b, f] = boxed(Patch::new().width(Length::FILL).height(Length::Fixed(40.0)).max_width(200.0));
    println!("offered 500x400; a Fill column with max-width 200: box {b:?}, its Fill child {f:?} (bound 200 wide)");
    assert_eq!(b, (200.0, 40.0), "max-width did not win over Fill: the box is {b:?}");
    assert_eq!(f.0, 200.0, "the Fill child #fill was laid out {} px wide inside a 200 px max-width column", f.0);
    // The width as a main axis: a row's `Fill` child takes its share of
    // what the row offers its content, and nothing re-stretches it.
    let sheet = [
        Rule::new(Selector::Id("box"), Patch::new().width(Length::FILL).height(Length::Fixed(40.0)).max_width(200.0)),
        Rule::new(Selector::Id("fill"), Patch::new().width(Length::FILL).height(Length::FILL)),
    ];
    let v = laid_out(&mut RowUi::default(), offer(500.0, 400.0), &sheet, &["box", "fill"]);
    println!("a Fill row with max-width 200: box {:?}, its Fill child {:?} (bound 200 wide)", v[0], v[1]);
    assert_eq!(v[0], (200.0, 40.0), "max-width did not win over Fill on a row");
    assert_eq!(v[1].0, 200.0, "the Fill child #fill was laid out {} px wide inside a 200 px max-width row", v[1].0);
    // And the same for the height axis.
    let [b, f] = boxed(Patch::new().width(Length::Fixed(40.0)).height(Length::FILL).max_height(120.0));
    println!("a Fill column with max-height 120: box {b:?}, its Fill child {f:?}");
    assert_eq!(b, (40.0, 120.0), "max-height did not win over Fill");
    assert_eq!(f.1, 120.0, "the Fill child #fill was laid out {} px tall inside a 120 px max-height column", f.1);
}

/// **A minimum wins over a `Shrink` box**, whose content here is an empty
/// `Shrink` child.
#[test]
fn a_min_width_wins_over_a_shrink_box() {
    let shrink = Patch::new().width(Length::Shrink).height(Length::Shrink);
    let [b, f] = sizes_with(offer(500.0, 400.0), shrink.min_width(120.0).min_height(50.0), shrink);
    println!("a Shrink column with min 120x50 around an empty Shrink child: box {b:?}, child {f:?}");
    assert_eq!(b, (120.0, 50.0), "the minimum did not win over Shrink");
    // Direction: no limit, and the box shrinks to its (empty) content.
    let [b, _] = sizes_with(offer(500.0, 400.0), shrink, shrink);
    assert_eq!(b, (0.0, 0.0), "setup: the unlimited Shrink box is not empty");
}

/// **A maximum wins over `Fixed`, a minimum over a maximum, and the offer
/// over both.**
#[test]
fn a_limit_beats_fixed_a_minimum_beats_a_maximum_and_the_offer_beats_both() {
    let [b, _] = boxed(Patch::new().width(Length::Fixed(300.0)).max_width(200.0));
    println!("Fixed(300) under max-width 200: {b:?}");
    assert_eq!(b.0, 200.0, "max-width did not win over Fixed");
    let [b, _] = sizes_with(offer(500.0, 400.0), Patch::new().min_width(250.0).max_width(200.0), Patch::new());
    println!("min-width 250 over max-width 200: {b:?}");
    assert_eq!(b.0, 250.0, "the minimum did not win over the maximum");
    let [b, _] = sizes_with(offer(500.0, 400.0), Patch::new().min_width(900.0), Patch::new());
    println!("min-width 900 offered 500: {b:?}");
    assert_eq!(b.0, 500.0, "a minimum took the box past its offer");
}

/// **The ratio holds under each axis's constraint**: a `Fill` width
/// derives the height; a height cut by the offer pulls the width with it; a
/// `Fixed` height derives the width; a maximum on the decided axis is
/// followed. The `Fill` child is laid out inside the derived box each time,
/// so the offer was made tight as well as the box.
#[test]
fn an_aspect_ratio_holds_under_both_axes_constraints() {
    let ratio = || Patch::new().aspect_ratio(16.0 / 9.0);
    let cases = [
        ("Fill width, open height, offered 320x400", offer(320.0, 400.0), ratio().width(Length::FILL), (320.0, 180.0)),
        ("Fill width, open height, offered 320x90", offer(320.0, 90.0), ratio().width(Length::FILL), (160.0, 90.0)),
        ("Fixed(90) height, open width", offer(500.0, 400.0), ratio().width(Length::Shrink).height(Length::Fixed(90.0)), (160.0, 90.0)),
        ("Fill width, max-width 160", offer(500.0, 400.0), ratio().width(Length::FILL).max_width(160.0), (160.0, 90.0)),
        ("Fill width, max-height 45", offer(320.0, 400.0), ratio().width(Length::FILL).max_height(45.0), (80.0, 45.0)),
    ];
    for (what, limits, p, want) in cases {
        let [b, f] = sizes(limits, p);
        println!("16 / 9, {what}: box {b:?} (want {want:?}), its Fill child {f:?}");
        assert_eq!(b, want, "{what}: the ratio did not hold");
        assert_eq!(f, want, "{what}: the Fill child #fill was laid out {f:?}, not inside the {want:?} box");
    }
    // Direction: without the ratio, the first case's height is the content's.
    let [b, _] = sizes_with(offer(320.0, 400.0), Patch::new().width(Length::FILL), Patch::new().height(Length::Shrink));
    assert_eq!(b, (320.0, 0.0), "setup: the open height is not the content's without a ratio");

    // **Unbounded width** (M100/T100.33, R-o-core-style-lss-2): a `Fill`
    // width with a `max-width` in a horizontal scroller. `Fill` under an
    // infinite offer means the content, whatever `max-width` says, so the
    // offer must not make the height tight from the maximum while the box
    // derives it from the content: before T100.33 the content was offered a
    // tight 168.75 and a 120 px child got a 120 x 67.5 box.
    let s = styled(ratio().width(Length::FILL).max_width(300.0));
    let unbounded = offer(f32::INFINITY, f32::INFINITY);
    let inner = within_own_size(unbounded, &s);
    let content = inner.clamp(Size { w: 120.0, h: 0.0 });
    let b = resolve_self(unbounded, &s, content);
    println!("16 / 9, Fill width, max-width 300, offered INF x INF: content offered {inner:?}, laid out {content:?}, box {b:?}");
    assert!(
        b.h >= inner.min_h && b.h <= inner.max_h,
        "the box's height {} is outside the {}..{} its content was offered",
        b.h, inner.min_h, inner.max_h
    );
    assert_eq!(b, Size { w: 120.0, h: 67.5 }, "the unbounded Fill width did not resolve as its content");
}

fn styled(p: Patch) -> Style {
    let mut s = Style::default();
    p.apply_to(&mut s, &fulgurite::style::Palette::LIGHT);
    s
}

/// **The offer and the box decide every axis the same way** (M100/T100.33,
/// R-o-core-style-lss-2 and R-o-close-13; plan §1 rule 23). `within_own_size` decides what a
/// node's content is offered and `resolve_self` its box from that content;
/// they are two computations of one decision, so this sweeps the inputs that
/// make them differ: every `Length` kind on each axis, no limit, a minimum, a
/// maximum or both on each, with and without an aspect ratio, each axis
/// offered bounded or unbounded, and content laid out anywhere inside the
/// offer (its minimum corner, a middle size, its maximum corner). The
/// ratios are 16 / 9 and 9 / 16, so a `Fixed(250)` axis's derived partner
/// is cut by a 300 px maximum on either axis.
///
/// The invariant, per axis: the box lies inside what its content was
/// offered. Under `Shrink` (and `Flexible`, and `Fill` unbounded) the box is
/// the content and the offer only a maximum; where the style fixes the axis
/// (`Fixed`, `Fill` under a bounded offer, the axis a ratio derives from a
/// fixed one) the offer is tight and the box equals it.
#[test]
fn the_offer_and_the_box_decide_every_axis_the_same_way() {
    let kinds = [Length::Fixed(250.0), Length::Shrink, Length::FILL, Length::Flexible(1)];
    // (min, max) on one axis; 0 means none.
    let limits = [(0.0, 0.0), (100.0, 0.0), (0.0, 300.0), (100.0, 300.0)];
    let offers = [800.0, f32::INFINITY];
    let probes = [Size { w: 0.0, h: 0.0 }, Size { w: 120.0, h: 67.0 }, Size { w: 1e5, h: 1e5 }];
    let (mut n, mut worst, mut fixed_axes, mut bad) = (0usize, 0.0f32, 0usize, Vec::new());
    for wk in kinds {
        for hk in kinds {
            for (wl, hl) in limits.iter().flat_map(|a| limits.iter().map(move |b| (*a, *b))) {
                for ratio in [None, Some(16.0 / 9.0), Some(9.0 / 16.0)] {
                    for (ow, oh) in offers.iter().flat_map(|a| offers.iter().map(move |b| (*a, *b))) {
                        let mut p = Patch::new().width(wk).height(hk);
                        if wl.0 > 0.0 { p = p.min_width(wl.0); }
                        if wl.1 > 0.0 { p = p.max_width(wl.1); }
                        if hl.0 > 0.0 { p = p.min_height(hl.0); }
                        if hl.1 > 0.0 { p = p.max_height(hl.1); }
                        if let Some(r) = ratio { p = p.aspect_ratio(r); }
                        let s = styled(p);
                        let o = offer(ow, oh);
                        let inner = within_own_size(o, &s);
                        fixed_axes += (inner.min_w == inner.max_w) as usize + (inner.min_h == inner.max_h) as usize;
                        for probe in probes {
                            n += 1;
                            let content = inner.clamp(probe);
                            let b = resolve_self(o, &s, content);
                            let off = |v: f32, lo: f32, hi: f32| if v < lo { lo - v } else if v > hi { v - hi } else { 0.0 };
                            let d = off(b.w, inner.min_w, inner.max_w).max(off(b.h, inner.min_h, inner.max_h));
                            worst = worst.max(d);
                            if d > 0.01 && bad.len() < 8 {
                                bad.push(format!(
                                    "{wk:?} x {hk:?}, limits w {wl:?} h {hl:?}, ratio {ratio:?}, offered {ow} x {oh}: content offered {inner:?}, laid out {content:?}, box {b:?}"
                                ));
                            }
                        }
                    }
                }
            }
        }
    }
    // R-o-close-13, named: a `Fixed(250)` height whose 16 / 9 width a
    // `max-width: 300px` cuts. The box pulls the height back to 168.75 to keep
    // the ratio; before T100.33 the offer kept it at the `Fixed` 250.
    let s = styled(Patch::new().height(Length::Fixed(250.0)).max_width(300.0).aspect_ratio(16.0 / 9.0));
    let inner = within_own_size(offer(800.0, 800.0), &s);
    let b = resolve_self(offer(800.0, 800.0), &s, inner.clamp(Size { w: 0.0, h: 0.0 }));
    println!("Fixed(250) height, max-width 300, 16 / 9, offered 800 x 800: content offered {inner:?}, box {b:?}");
    assert_eq!((inner.max_w, inner.max_h), (300.0, 168.75), "R-o-close-13: the offer kept the Fixed height its box gave up");
    assert_eq!(b, Size { w: 300.0, h: 168.75 }, "R-o-close-13: the box");
    println!(
        "{n} (style, offer, content) cases, {fixed_axes} tight offered axes; largest distance of a box outside its content's offer: {worst} px (bound 0.01)"
    );
    assert!(fixed_axes > 0, "setup: no case fixed an axis, so `equals the offer` was never asked");
    assert!(worst <= 0.01, "the box left its content's offer by {worst} px:\n{}", bad.join("\n"));
}

/// **A label with a `max-width` wraps at its limit**, not at its offer:
/// `Label`'s `text_room` read only a `Fixed` width, so the text was
/// measured 500 px wide, one line, and the box clipped it at 100.
#[test]
fn a_max_width_label_wraps_at_its_limit() {
    let one = label(Patch::new());
    let held = label(Patch::new().max_width(100.0));
    let fixed = label(Patch::new().width(Length::Fixed(100.0)));
    println!("label unlimited {one:?}; max-width 100 {held:?}; Fixed(100) {fixed:?} (bound: the Fixed label's height)");
    assert!(one.0 > 100.0, "setup: the label fits in 100 px unlimited, so a limit can wrap nothing");
    assert_eq!(held.0, 100.0, "the label's box is not its max-width");
    assert_eq!(
        held.1, fixed.1,
        "a max-width label is {} px tall where the same label Fixed at that width is {} -- it was measured at its offer",
        held.1, fixed.1
    );
    assert!(held.1 > one.1, "setup: the wrapped label is no taller than one line");
}

// ---- a repeater's row is clamped too ---------------------------------------

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct Row {
    #[widget_id("cell")]
    l: Label<String>,
}

fn bind(r: &mut Row, i: usize, _: &()) {
    r.l.set(format!("row {i}"));
}

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct List {
    #[widget_id("list")]
    list: Repeat<Row, ()>,
}

/// The widest text run of a 300 px repeater whose rows' `Fill` cell is
/// styled by `cell`: a cell's run is its box less padding, so this is the
/// cell's width.
fn widest_cell(cell: Patch) -> f32 {
    let mut ui = List { list: Repeat::new(6, 20.0, bind) };
    let sheet = [
        Rule::new(Selector::Id("list"), Patch::new().width(Length::Fixed(300.0)).height(Length::Fixed(120.0))),
        Rule::new(Selector::Id("cell"), cell.width(Length::FILL).height(Length::Fixed(20.0))),
    ];
    let mut styles = vec![Style::default(); List::NODE_COUNT];
    fulgurite::style::cascade_deep(&mut ui, Stylesheet::new(&sheet), &mut styles);
    let mut st = vec![NodeState::default(); List::NODE_COUNT];
    let mut m = fulgurite::cx::BlockMetrics;
    {
        let mut cx = fulgurite::LayoutCx::new(&mut m);
        Node::layout(&mut ui, &mut cx, offer(960.0, 400.0), &styles, &mut st, 0);
    }
    Node::place(&mut ui, Point { x: 0.0, y: 0.0 }, &styles, &mut st, 0);
    let mut list = DisplayList::new();
    Node::paint(&ui, &st, 0, &mut list);
    let runs: Vec<f32> = list
        .cmds
        .iter()
        .filter_map(|c| match c {
            Cmd::Text { rect, .. } => Some(rect[2] - rect[0]),
            _ => None,
        })
        .collect();
    assert!(runs.len() >= 6, "setup: {} rows painted, not 6", runs.len());
    runs.into_iter().fold(0.0, f32::max)
}

#[test]
fn a_repeater_row_is_clamped_too() {
    let (free, held) = (widest_cell(Patch::new()), widest_cell(Patch::new().max_width(120.0)));
    println!("a repeater's Fill cell: {free} px wide unlimited, {held} px under max-width 120 (bound 120)");
    assert_eq!(free, 300.0, "setup: the unlimited cell is not the repeater's width");
    assert_eq!(held, 120.0, "a repeater row's cell is {held} px wide under max-width 120");
}
