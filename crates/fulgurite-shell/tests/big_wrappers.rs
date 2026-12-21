//! **A wrapper holds a thousand nodes** — M104/T104.5 (GitHub #4,
//! `docs/plan-issues-m104.md`).
//!
//! `ScrollView` built its tables in arrays of `MAX_SCROLL_NODES` (256)
//! entries, and `Fitted`'s ladder ended at `MAX_FITTED_NODES` (256), so a
//! scroller over a 300-node page did not build. Seven more wrappers had the
//! same 256 (`docs/results-issues-2026-12-20.md`, #4). Each is instantiated
//! here over a 335-node page, which at the base is a compile error naming
//! its cap; each table must be well formed and its length the node count,
//! and the scroller is laid out and scrolled to its last row.

use fulgurite::prelude::*;
use fulgurite::style::{Patch, Rule, Selector};
use fulgurite::Event;
use fulgurite_shell::Host;
use fulgurite_widgets::prelude::*;

/// Ten labels: 11 nodes.
#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
pub struct Ten {
    a: Label<&'static str>,
    b: Label<&'static str>,
    c: Label<&'static str>,
    d: Label<&'static str>,
    e: Label<&'static str>,
    f: Label<&'static str>,
    g: Label<&'static str>,
    h: Label<&'static str>,
    i: Label<&'static str>,
    j: Label<&'static str>,
}

/// Ten of those: 111 nodes.
#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
pub struct Hundred {
    a: Ten,
    b: Ten,
    c: Ten,
    d: Ten,
    e: Ten,
    f: Ten,
    g: Ten,
    h: Ten,
    i: Ten,
    j: Ten,
}

/// Three of those and a last label: 335 nodes.
#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
pub struct Big {
    a: Hundred,
    b: Hundred,
    c: Hundred,
    #[widget_id("last")]
    last: Label<&'static str>,
}

/// A generic derived container over it: built through `Fitted`, whose
/// ladder ended at 256.
#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
pub struct Panel<W> {
    title: Label<&'static str>,
    body: W,
}

fn check<W: Widget>(name: &str, expect: usize) -> Option<String> {
    let t = W::SUB_TABLE;
    let ok = t.len() == W::NODE_COUNT && W::SEEDS.len() == W::NODE_COUNT && fulgurite::widget::table_is_well_formed(t);
    println!("{name:28} NODE_COUNT {:>5} (want {expect:>5}), table {:>5}, seeds {:>5}, well formed {ok}", W::NODE_COUNT, t.len(), W::SEEDS.len());
    (W::NODE_COUNT != expect || !ok).then(|| format!("{name}: {} nodes, table {}, seeds {}", W::NODE_COUNT, t.len(), W::SEEDS.len()))
}

#[test]
fn every_wrapper_holds_a_page_past_the_old_cap() {
    let n = Big::NODE_COUNT;
    assert_eq!(n, 335, "setup: the page is not 335 nodes");
    assert!(n > 256, "setup: the page fits the old cap of 256");
    let mut bad = Vec::new();
    // The scroller (#4) and the seven wrappers that shared its cap.
    bad.extend(check::<ScrollView<Big>>("ScrollView (MAX_SCROLL)", 1 + n));
    bad.extend(check::<Glass<Big>>("Glass (MAX_GLASS)", 1 + n));
    bad.extend(check::<Modal<Big>>("Veil (MAX_VEIL)", 1 + n));
    bad.extend(check::<Popup<Big>>("Popup (MAX_POPUP)", 1 + n));
    bad.extend(check::<ContextMenu<Big>>("ContextMenu (MAX_CONTEXT)", <ContextMenu<Label<&'static str>> as Widget>::NODE_COUNT - 1 + n));
    bad.extend(check::<SplitPane<Big, Big>>("SplitPane (MAX_SPLIT)", <SplitPane<Label<&'static str>, Label<&'static str>> as Widget>::NODE_COUNT - 2 + 2 * n));
    bad.extend(check::<Collapsible<Big>>("Collapsible (MAX_SPLIT)", <Collapsible<Label<&'static str>> as Widget>::NODE_COUNT - 1 + n));
    bad.extend(check::<PullToRefresh<Big>>("PullToRefresh (MAX_PULL)", <PullToRefresh<Label<&'static str>> as Widget>::NODE_COUNT - 1 + n));
    bad.extend(check::<Card<Big>>("Card (MAX_SURFACE)", 1 + n));
    bad.extend(check::<Pin<Big>>("Pin (MAX_SURFACE)", <Pin<Label<&'static str>> as Widget>::NODE_COUNT - 1 + n));
    // `Fitted`'s ladder, through a generic derived container.
    bad.extend(check::<Panel<Big>>("Panel<W> (MAX_FITTED)", 2 + n));
    assert!(bad.is_empty(), "a wrapper over {n} nodes is malformed:\n{}", bad.join("\n"));
}

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct Ui {
    #[widget_id("sv")]
    sv: ScrollView<Big>,
}

#[derive(DeriveApp, Default)]
struct App {
    #[tree]
    ui: Ui,
}

#[test]
fn a_scroller_over_the_page_lays_it_out_and_reaches_its_last_row() {
    let mut a = App::default();
    a.ui.sv.content.last = Label::new("last");
    let mut h: Host<App> = Host::new(a, 300, 400);
    h.set_stylesheet(&[Rule::new(Selector::Kind("label"), Patch::new().height(Length::Fixed(10.0)))]);
    h.pump();
    h.pump();
    let table = <Ui as Widget>::SUB_TABLE;
    let sv = fulgurite::style::index_of_wid(table, "sv").expect("#sv");
    let last = fulgurite::style::index_of_wid(table, "last").expect("#last");
    let content = h.states[sv + 1].size.h;
    println!("scroller {} px over {content} px of content; last row at index {last}, {} px tall", h.states[sv].size.h, h.states[last].size.h);
    assert!(last > 256, "setup: the last row's index {last} is inside the old cap");
    assert_eq!(h.states[last].size.h, 10.0, "the last row was not laid out");
    let s = h.states[sv];
    let (x, y) = (s.pos.x + s.size.w / 2.0, s.pos.y + s.size.h / 2.0);
    for _ in 0..20 {
        h.post(Event::Scroll { x, y, dx: fulgurite::Pan::ZERO, dy: -400.0 });
        h.pump();
    }
    h.pump();
    let l = h.states[last];
    let inside = l.pos.y >= s.pos.y && l.pos.y + l.size.h <= s.pos.y + s.size.h + 0.5;
    println!("scrolled to {:?}: last row at y {} (viewport {}..{})", h.app.ui.sv.scroll_offset(), l.pos.y, s.pos.y, s.pos.y + s.size.h);
    assert!(inside, "the last row is not in the viewport after scrolling to the end");
}
