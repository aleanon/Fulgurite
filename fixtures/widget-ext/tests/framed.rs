//! M92/T92.94 (R-g-trait-9): a container written outside the framework,
//! from documented items only, is a widget like any other.
//!
//! `Framed<W>` is `fixtures/widget-ext`'s one-child wrapper: its tables
//! are `fulgurite::wrapper_tables!`'s, and its layout calls the kit
//! (`hide_subtree`, `within_own_size`). Placed in a derived tree it is
//! laid out, painted, hit, styled, hidden and spoken for.

use fulgurite::display::{Cmd, Color};
use fulgurite::event::EventCtx;
use fulgurite::prelude::*;
use fulgurite::style::{index_of_wid, Length, Patch, Rule, Selector};
use fulgurite::widget::{table_is_well_formed, Widget};
use fulgurite_shell::Host;
use fulgurite_widgets::ops::{Button, Label};
use widget_ext::{Framed, Meter};

#[derive(Default)]
struct Count {
    n: u32,
}

#[derive(StaticTree, Default)]
#[widget(column, spacing = 8.0)]
struct Ui {
    #[widget_id("frame")]
    frame: Framed<Button<Count>>,
    #[widget_id("level")]
    level: Framed<Meter>,
    #[widget_id("after")]
    after: Label,
}

#[derive(fulgurite::App, Default)]
struct Demo {
    #[tree]
    ui: Ui,
    #[state]
    count: Count,
}

const INSET: f32 = 6.0;
const BORDER: Color = Color(200, 30, 30, 255);

fn demo() -> Host<Demo> {
    let mut app = Demo::default();
    app.ui.frame.inset = INSET;
    app.ui.frame.content.label = "press";
    app.ui.frame.content.on_click = Some(|c: &mut Count, _: &EventCtx| c.n += 1);
    app.ui.level.inset = 2.0;
    app.ui.level.content.level = 0.5;
    app.ui.after.set("after");
    let mut host = Host::new(app, 240, 160);
    host.set_stylesheet(&[Rule::new(Selector::Kind("framed"), Patch::new().border_color(BORDER).border_width(1))]);
    host.pump();
    host
}

fn at(wid: &str) -> usize {
    index_of_wid(<Ui as Widget>::SUB_TABLE, wid).unwrap_or_else(|| panic!("#{wid} is not on the table"))
}

fn rect(host: &Host<Demo>, i: usize) -> [f32; 4] {
    let s = &host.states[i];
    [s.pos.x, s.pos.y, s.size.w, s.size.h]
}

/// The tables `wrapper_tables!` built are a wrapper's: its own entry and
/// its content's, well-formed, and spliced into the tree's.
#[test]
fn the_kits_tables_are_a_one_child_wrappers() {
    let t = <Framed<Button<Count>> as Widget>::SUB_TABLE;
    println!(
        "Framed<Button>: {} nodes (want 2), first_child {}, child_count {}, child's parent {}; Ui: {} nodes",
        t.len(),
        t[0].first_child,
        t[0].child_count,
        t[1].parent,
        <Ui as Widget>::NODE_COUNT
    );
    assert_eq!(t.len(), 2);
    assert_eq!((t[0].first_child, t[0].child_count, t[1].parent), (1, 1, 0));
    assert!(table_is_well_formed(t) && table_is_well_formed(<Ui as Widget>::SUB_TABLE));
    assert_eq!(<Framed<Button<Count>> as Widget>::SEEDS.len(), 2);
    assert_eq!(<Framed<Button<Count>> as Widget>::SEEDS[0].kind, "framed");
    // Root, two frames with a child each, a label.
    assert_eq!(<Ui as Widget>::NODE_COUNT, 6);
}

/// Every node answers, as an instance, the kind its seed carries: what
/// the agent reports, and half of what tells a node of its own from one
/// standing in for its parent. The provided `Node::kind_name` answers
/// "widget".
#[test]
fn every_node_reports_the_kind_its_seed_carries() {
    let host = demo();
    let ui = &host.app.ui;
    let seeds = <Ui as Widget>::SEEDS;
    let kinds: Vec<(&str, &str)> = (0..<Ui as Widget>::NODE_COUNT).map(|k| (ui.node(k).kind_name(), seeds[k].kind)).collect();
    println!("(instance, seed) kinds: {kinds:?}");
    for (k, (got, want)) in kinds.iter().enumerate() {
        assert_eq!(got, want, "node {k} reports kind {got:?}, its seed {want:?}");
    }
    let f = at("frame");
    assert_eq!(ui.node(f).defaults(), <Framed<Button<Count>> as Widget>::type_defaults());
}

/// Laid out by its own rule, painted, and transparent to a press: the
/// child sits `inset` inside, the border is drawn in the cascade's
/// colour, and a click on the child runs the child's handler through the
/// wrapper's `Handlers` forward.
#[test]
fn a_hand_written_container_is_laid_out_painted_and_pressed() {
    let mut host = demo();
    let f = at("frame");
    let (frame, child) = (rect(&host, f), rect(&host, f + 1));
    println!("frame {frame:?}, its child {child:?} (want the child {INSET} px inside on every side)");
    assert!(child[2] > 0.0 && child[3] > 0.0, "setup: the button has no box");
    assert_eq!((child[0] - frame[0], child[1] - frame[1]), (INSET, INSET), "the child is not placed at the inset");
    assert_eq!((frame[2] - child[2], frame[3] - child[3]), (2.0 * INSET, 2.0 * INSET), "the frame is not its child plus the gap");

    let borders = host.list.cmds.iter().filter(|c| matches!(c, Cmd::StrokedRect { color, .. } if *color == BORDER)).count();
    println!("borders drawn in the sheet's colour: {borders} (want 2, one per frame)");
    assert_eq!(borders, 2, "a `framed` rule did not reach the wrapper's own paint");

    let before = host.app.count.n;
    host.click(child[0] + child[2] / 2.0, child[1] + child[3] / 2.0);
    let handled = host.pump();
    println!("a click on the child: handled {handled}, count {} -> {}", before, host.app.count.n);
    assert!(handled && host.app.count.n == before + 1, "the wrapper did not forward the press or the handler");

    // The gap is the frame's, and the frame takes nothing.
    host.click(frame[0] + 1.0, frame[1] + 1.0);
    let handled = host.pump();
    assert!(!handled && host.app.count.n == before + 1, "a press on the frame's own gap was taken by something");
}

/// Hidden means the whole subtree: the child has no box, and what
/// follows moves up.
#[test]
fn hiding_the_container_hides_its_child() {
    let mut host = demo();
    let (f, after) = (at("frame"), at("after"));
    let y_before = host.states[after].pos.y;
    host.set_stylesheet(&[Rule::new(Selector::Id("frame"), Patch::new().visible(false))]);
    host.pump();
    let (frame, child) = (rect(&host, f), rect(&host, f + 1));
    println!("hidden: frame {frame:?}, child {child:?}; #after y {y_before} -> {}", host.states[after].pos.y);
    assert_eq!((frame[2], frame[3], child[2], child[3]), (0.0, 0.0, 0.0, 0.0), "a hidden frame left a box behind");
    assert!(host.states[after].pos.y < y_before, "what follows a hidden frame did not move up");
}

/// A `Fixed` frame offers its child its own size, not what it was
/// offered: M56's defect, which `within_own_size` is in the kit for.
#[test]
fn a_fixed_container_lays_its_child_out_inside_its_own_size() {
    let mut host = demo();
    let f = at("level");
    host.set_stylesheet(&[
        Rule::new(Selector::Id("level"), Patch::new().width(Length::Fixed(60.0))),
        Rule::new(Selector::Kind("meter"), Patch::new().width(Length::FILL)),
    ]);
    host.pump();
    let (frame, child) = (rect(&host, f), rect(&host, f + 1));
    println!("a Fixed(60) frame in a 240 px window: frame {} wide, its Fill child {} wide (bound <= 56)", frame[2], child[2]);
    assert_eq!(frame[2], 60.0);
    assert!(child[2] > 0.0 && child[2] <= 56.0, "the child was laid out across the frame's offer, not its size");
}

/// The default accessibility walk reaches through the wrapper: the
/// child speaks though the wrapper wrote no `observe` of its own.
#[test]
fn the_child_of_a_hand_written_container_speaks() {
    use fulgurite::observe::accesskit::Role;
    let host = demo();
    let update = fulgurite::observe::snapshot(&host.app.ui, &host.states);
    let roles: Vec<Role> = update.nodes.iter().map(|(_, n)| n.role()).collect();
    println!("roles under the tree: {roles:?}");
    assert!(roles.contains(&Role::Button), "the button inside the frame is not in the accessibility tree");
    assert!(roles.contains(&Role::Meter), "the meter inside the frame is not in the accessibility tree");
}
