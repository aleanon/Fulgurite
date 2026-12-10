//! **A pane's scrollbar is the pane's** — M100/T100.4
//! (`docs/plan-review-fixes-fc924cb5.md`, R-o-widgets-other-2, Q4 (a)).
//!
//! A split's divider claims a grab margin three times the bar it draws,
//! and claimed it ahead of its panes: a scroller against the divider gave
//! 6 of its bar's 8 columns to the split, and a drag there moved the split
//! (0.500 -> 0.576) instead of scrolling. The margin now yields to a
//! pane's child that takes a press there (`fulgurite::hit::claims_press`)
//! and to nothing else.
//!
//! Three families, each enumerated by the program and printed with a floor:
//! - **scrollers by containers** ([`scrollers_against_every_divider`]):
//!   every kind here that draws a scrollbar (`ScrollView` and `DataGrid`;
//!   `Repeat` answers `Scroll` and draws none, printed) placed in every
//!   pane of `SplitPane` (both axes) and `PaneGrid`: every column of every
//!   bar answers the scroller, and a press and drag on it scrolls and moves
//!   no divider;
//! - **the other direction** ([`beside_a_label_the_margin_is_the_dividers`]):
//!   beside a pane holding a plain `Label`, every column of the margin
//!   answers the divider;
//! - **the claim against dispatch** ([`the_catalogue_claims_what_it_takes`]):
//!   over every node of the catalogue, a press point whose `PointerDown`
//!   is handled is claimed, and a point `Node::takes_press` answers `true`
//!   at is handled. This is what keeps the claim from going stale when a
//!   kind starts taking a press without being focusable.
//!
//! R9's `panedrag.rs` (a `PaneGrid` whose panes hold a `Slider` and a
//! `RangeSlider`) is [`a_control_in_a_pane_keeps_its_drag`].

use fulgurite::prelude::*;
use fulgurite::{Event, PointerButton};
use fulgurite_shell::Host;
use fulgurite_widgets::prelude::*;
use fulgurite_widgets::{DataGrid, PaneGrid, RangeSlider, SplitPane};

mod catalogue;

#[derive(StaticTree, Default)]
#[widget(column, spacing = 4.0)]
struct Rows {
    a: Label, b: Label, c: Label, d: Label, e: Label, f: Label, g: Label, h: Label,
    i: Label, j: Label, k: Label, l: Label, m: Label, n: Label, o: Label, p: Label,
}

fn rows() -> ScrollView<Rows> {
    let mut r = Rows::default();
    for l in [
        &mut r.a, &mut r.b, &mut r.c, &mut r.d, &mut r.e, &mut r.f, &mut r.g, &mut r.h, &mut r.i, &mut r.j, &mut r.k,
        &mut r.l, &mut r.m, &mut r.n, &mut r.o, &mut r.p,
    ] {
        *l = Label::new("a row of text in the sidebar");
    }
    ScrollView::new(r)
}

fn cell(l: &mut Label<String>, i: usize, _: &()) {
    *l = Label::new(format!("row {i}"));
}

fn grid() -> DataGrid<Label<String>, (), 2> {
    DataGrid::new(["Name", "Size"], 60, 20.0, cell)
}

type Sv = ScrollView<Rows>;
type Dg = DataGrid<Label<String>, (), 2>;

macro_rules! app {
    ($app:ident, $name:ident, $field:ty) => {
        #[derive(StaticTree, Default)]
        #[widget(column, spacing = 0.0)]
        struct $name {
            #[widget_id("c")]
            c: $field,
        }
        #[derive(fulgurite::App, Default)]
        struct $app {
            #[tree]
            ui: $name,
        }
    };
}

app!(SvH, SvHT, SplitPane<Sv, Label>);
app!(SvV, SvVT, SplitPane<Sv, Label, true>);
app!(SvG, SvGT, PaneGrid<Sv, Sv, Sv, Sv>);
app!(DgH, DgHT, SplitPane<Dg, Label>);
app!(DgV, DgVT, SplitPane<Dg, Label, true>);
app!(DgG, DgGT, PaneGrid<Dg, Dg, Dg, Dg>);
app!(LbH, LbHT, SplitPane<Label, Label>);
app!(LbV, LbVT, SplitPane<Label, Label, true>);
app!(LbG, LbGT, PaneGrid<Label, Label, Label, Label>);
app!(Ctl, CtlT, PaneGrid<Slider, RangeSlider, Label, Label>);

/// The child indices of the tree's one container (`#c`).
fn panes(t: &[fulgurite::desc::NodeDesc]) -> (usize, Vec<usize>) {
    let c = t.iter().position(|d| d.wid == "c").expect("setup: #c");
    let mut kids = vec![];
    let mut k = t[c].first_child as usize;
    for _ in 0..t[c].child_count {
        kids.push(k);
        k = t[k].next_sibling as usize;
    }
    (c, kids)
}

/// Every pane of the container holding a scroller with a bar: each column
/// of the bar answers the pane's root, and a press and a drag down the bar
/// scrolls it and moves no divider. Returns (pairs, failures).
fn sweep<A: fulgurite::event::App>(name: &str, make: impl Fn() -> A, w: u32, h: u32) -> (usize, Vec<String>) {
    let mut fails = vec![];
    let mut pairs = 0;
    let t = <A::Tree as Widget>::SUB_TABLE;
    let (c, kids) = panes(t);
    for &p in &kids {
        let mut host: Host<A> = Host::new(make(), w, h);
        host.pump();
        host.pump();
        let s = host.states[p];
        let tree = fulgurite::event::App::tree(&host.app);
        let node = tree.node(p);
        // The bar: the columns of the pane's box its own `takes_press`
        // answers at, scanned on a horizontal through the box's middle.
        let y = s.pos.y + s.size.h / 2.0;
        // A `DataGrid` is focusable and claims its whole box; its strip
        // is its documented `SCROLLBAR_W` at the right.
        let cols: Vec<f32> = match node.kind_name() {
            "scrollview" => (0..(s.size.w as i32))
                .map(|dx| dx as f32 + 0.5)
                .filter(|&dx| node.takes_press(Point { x: dx, y: y - s.pos.y }))
                .collect(),
            "datagrid" => (0..DataGrid::<Label<String>, (), 2>::SCROLLBAR_W as i32).map(|d| s.size.w - d as f32 - 0.5).collect(),
            _ => continue,
        };
        let who = format!("{name} pane {p} ({}) at {:.0}..{:.0}", node.kind_name(), s.pos.x, s.pos.x + s.size.w);
        if cols.is_empty() {
            fails.push(format!("{who}: setup: no bar column found"));
            continue;
        }
        pairs += 1;
        let mut stolen = 0;
        for &dx in &cols {
            let hit = host.probe(s.pos.x + dx, y).map(|h| h.node as usize);
            if hit != Some(p) {
                stolen += 1;
            }
        }
        println!("  {who}: {} bar columns, {stolen} answered by another node", cols.len());
        if stolen > 0 {
            fails.push(format!("{who}: {stolen} of {} bar columns did not answer the scroller", cols.len()));
        }
        // A press on the bar's outermost column and a 90 px drag down.
        let x = s.pos.x + cols[cols.len() - 1];
        let look = |host: &Host<A>| {
            let tree = fulgurite::event::App::tree(&host.app);
            // A `DataGrid`'s offset is its rows' (`#rows`, a repeater).
            (p..p + 2).find_map(|k| tree.node(k).scroll_offset())
        };
        let before_scroll = look(&host);
        let before_box: Vec<_> = kids.iter().map(|&k| (host.states[k].pos, host.states[k].size)).collect();
        host.post(Event::PointerDown { x, y, button: PointerButton::Left, clicks: 1 });
        let down = host.pump();
        host.post(Event::PointerMove { x: x + 30.0, y: s.pos.y + 100.0 });
        host.pump();
        host.post(Event::PointerUp { x: x + 30.0, y: s.pos.y + 100.0, button: PointerButton::Left });
        host.pump();
        let after_scroll = look(&host);
        let after_box: Vec<_> = kids.iter().map(|&k| (host.states[k].pos, host.states[k].size)).collect();
        println!("    press handled {down}; scroll {before_scroll:?} -> {after_scroll:?}; panes moved {}", before_box != after_box);
        if !down {
            fails.push(format!("{who}: setup: the press on the bar was not handled"));
        }
        if before_scroll == after_scroll {
            fails.push(format!("{who}: a drag on the bar did not scroll ({before_scroll:?})"));
        }
        if before_box != after_box {
            fails.push(format!("{who}: a drag on the bar moved a divider (container node {c})"));
        }
    }
    (pairs, fails)
}

#[test]
fn scrollers_against_every_divider() {
    let mut fails = vec![];
    let mut pairs = 0;
    let mut run = |(n, f): (usize, Vec<String>)| {
        pairs += n;
        fails.extend(f);
    };
    run(sweep::<SvH>("SplitPane<ScrollView, Label>", || SvH { ui: SvHT { c: SplitPane::new(rows(), Label::default()) } }, 400, 200));
    run(sweep::<SvV>("SplitPane<ScrollView, Label, V>", || SvV { ui: SvVT { c: SplitPane::new(rows(), Label::default()) } }, 400, 300));
    run(sweep::<SvG>("PaneGrid<ScrollView x4>", || SvG { ui: SvGT { c: PaneGrid::new(rows(), rows(), rows(), rows()) } }, 400, 300));
    run(sweep::<DgH>("SplitPane<DataGrid, Label>", || DgH { ui: DgHT { c: SplitPane::new(grid(), Label::default()) } }, 400, 200));
    run(sweep::<DgV>("SplitPane<DataGrid, Label, V>", || DgV { ui: DgVT { c: SplitPane::new(grid(), Label::default()) } }, 400, 400));
    run(sweep::<DgG>("PaneGrid<DataGrid x4>", || DgG { ui: DgGT { c: PaneGrid::new(grid(), grid(), grid(), grid()) } }, 400, 300));
    println!("Repeat answers Scroll and draws no bar: no columns to sweep");
    println!("scroller-and-pane pairs swept: {pairs} (floor 10: the SplitPane and PaneGrid pairs)");
    assert!(pairs >= 10, "setup: only {pairs} pairs");
    assert!(fails.is_empty(), "{} failures:\n{}", fails.len(), fails.join("\n"));
}

/// Every column of the divider's margin beside a pane holding a plain
/// label, at a scan through each pane's middle: the divider's.
fn margin<A: fulgurite::event::App>(name: &str, make: impl Fn() -> A, w: u32, h: u32) -> (usize, Vec<String>) {
    let t = <A::Tree as Widget>::SUB_TABLE;
    let (c, kids) = panes(t);
    let mut host: Host<A> = Host::new(make(), w, h);
    host.pump();
    let mut fails = vec![];
    let mut cols = 0;
    let cs = host.states[c];
    // Every point of the box no pane covers is the divider's bar; each
    // pane's own edge strips 6 px deep that face one are the margin.
    for &p in &kids {
        let s = host.states[p];
        let (x0, y0, x1, y1) = (s.pos.x, s.pos.y, s.pos.x + s.size.w, s.pos.y + s.size.h);
        let (mx, my) = ((x0 + x1) / 2.0, (y0 + y1) / 2.0);
        let mut pts = vec![];
        for d in 0..6 {
            let d = d as f32 + 0.5;
            if x1 < cs.pos.x + cs.size.w - 1.0 {
                pts.push((x1 - d, my));
            }
            if x0 > cs.pos.x + 1.0 {
                pts.push((x0 + d, my));
            }
            if y1 < cs.pos.y + cs.size.h - 1.0 {
                pts.push((mx, y1 - d));
            }
            if y0 > cs.pos.y + 1.0 {
                pts.push((mx, y0 + d));
            }
        }
        for (x, y) in pts {
            cols += 1;
            let hit = host.probe(x, y).map(|h| h.node as usize);
            if hit != Some(c) {
                fails.push(format!("{name}: ({x:.1}, {y:.1}) in pane {p}'s margin answered {hit:?}, not the divider {c}"));
            }
        }
    }
    println!("  {name}: {cols} margin points");
    (cols, fails)
}

#[test]
fn beside_a_label_the_margin_is_the_dividers() {
    let lab = || Label::new("a label");
    let mut fails = vec![];
    let mut cols = 0;
    for (n, f) in [
        margin::<LbH>("SplitPane<Label, Label>", || LbH { ui: LbHT { c: SplitPane::new(lab(), lab()) } }, 400, 200),
        margin::<LbV>("SplitPane<Label, Label, V>", || LbV { ui: LbVT { c: SplitPane::new(lab(), lab()) } }, 400, 300),
        margin::<LbG>("PaneGrid<Label x4>", || LbG { ui: LbGT { c: PaneGrid::new(lab(), lab(), lab(), lab()) } }, 400, 300),
    ] {
        cols += n;
        fails.extend(f);
    }
    println!("margin points beside a label: {cols}");
    assert!(cols >= 48, "setup: only {cols} margin points");
    assert!(fails.is_empty(), "{} failures:\n{}", fails.len(), fails.join("\n"));
}

/// R9's `panedrag.rs`: a press on a slider 25 px inside its pane, and a
/// drag across the divider, is the control's drag.
#[test]
fn a_control_in_a_pane_keeps_its_drag() {
    let t = <CtlT as Widget>::SUB_TABLE;
    let (_, kids) = panes(t);
    for (k, which) in [(kids[0], "Slider"), (kids[1], "RangeSlider")] {
        for inset in [25.0f32, 2.5] {
            let mut host: Host<Ctl> = Host::new(
                Ctl { ui: CtlT { c: PaneGrid::new(Slider::default(), RangeSlider::new(0.2, 0.8), Label::new("c"), Label::new("d")) } },
                400,
                300,
            );
            host.pump();
            let s = host.states[k];
            let (x, y) = (s.pos.x + s.size.w - inset, s.pos.y + s.size.h / 2.0);
            let v0 = host.app.ui.c.vertical();
            host.post(Event::PointerDown { x, y, button: PointerButton::Left, clicks: 1 });
            let down = host.pump();
            let cap = host.input.capture;
            for dx in [20.0, 60.0, 100.0] {
                host.post(Event::PointerMove { x: x + dx, y: y + 40.0 });
                host.pump();
            }
            host.post(Event::PointerUp { x: x + 100.0, y: y + 40.0, button: PointerButton::Left });
            host.pump();
            let v1 = host.app.ui.c.vertical();
            println!("  {which} pressed {inset} px inside its right edge: handled {down}, capture {cap:?}, vertical {v0:.3} -> {v1:.3}");
            assert!(down, "{which} at {inset} px: setup: the press was not handled");
            assert_eq!(cap, Some(k as u32), "{which} at {inset} px: the control did not take the capture");
            assert_eq!(v0, v1, "{which} at {inset} px: the drag moved the divider");
        }
    }
}

/// Over every node of the catalogue: a press point whose `PointerDown` is
/// handled is claimed by `hit::claims_press` (from the hit to the root),
/// and a point some node's `takes_press` answers `true` at is handled.
#[test]
fn the_catalogue_claims_what_it_takes() {
    use catalogue::{build, CatApp, Ui};
    let t = <Ui as Widget>::SUB_TABLE;
    let mut base: Host<CatApp> = Host::new(CatApp { ui: build() }, 1200, 4000);
    base.pump();
    let n = t.len();
    let boxes: Vec<_> = (0..n).map(|i| base.states[i]).collect();
    drop(base);
    let (mut probed, mut handled, mut claimed_by_takes) = (0, 0, 0);
    let mut fails = vec![];
    let mut seen = std::collections::BTreeSet::new();
    for (i, s) in boxes.iter().enumerate() {
        if s.size.w <= 0.0 || s.size.h <= 0.0 {
            continue;
        }
        let (x0, y0, x1, y1) = (s.pos.x, s.pos.y, s.pos.x + s.size.w, s.pos.y + s.size.h);
        for (x, y) in [((x0 + x1) / 2.0, (y0 + y1) / 2.0), (x1 - 3.5, (y0 + y1) / 2.0), (x1 - 3.5, y1 - 3.5), ((x0 + x1) / 2.0, y1 - 3.5)] {
            let mut h: Host<CatApp> = Host::new(CatApp { ui: build() }, 1200, 4000);
            h.pump();
            let Some(hit) = h.probe(x, y) else { continue };
            if !seen.insert((hit.node, hit.inner.map(|r| r.row), (x as i32) / 4, (y as i32) / 4)) {
                continue;
            }
            probed += 1;
            let tree = fulgurite::event::App::tree(&h.app);
            let claims = fulgurite::hit::claims_press(tree, 0, &h.states, &hit);
            // Which node on the chain, if any, answers `takes_press`.
            let mut k = hit.node as usize;
            let mut takes = None;
            loop {
                let ks = h.states[k];
                if tree.node(k).takes_press(Point { x: x - ks.pos.x, y: y - ks.pos.y }) {
                    takes = Some(k);
                    break;
                }
                if t[k].parent == fulgurite::desc::NO_PARENT {
                    break;
                }
                k = t[k].parent as usize;
            }
            let kind = tree.node(hit.node as usize).kind_name();
            h.post(Event::PointerDown { x, y, button: PointerButton::Left, clicks: 1 });
            let down = h.pump();
            if down {
                handled += 1;
            }
            let who = format!("{kind} (node {}, under #{} at {x:.1}, {y:.1})", hit.node, t[i].wid);
            if down && !claims {
                fails.push(format!("{who}: the press was handled and nothing on the chain claims it"));
            }
            if let Some(k) = takes {
                claimed_by_takes += 1;
                if !down {
                    fails.push(format!("{who}: node {k} answers takes_press and the press was not handled"));
                }
            }
        }
    }
    println!("catalogue: {probed} press points, {handled} handled, {claimed_by_takes} claimed through takes_press");
    assert!(probed >= 100 && handled >= 20, "setup: {probed} points, {handled} handled");
    assert!(fails.is_empty(), "{} failures:\n{}", fails.len(), fails.join("\n"));
}
