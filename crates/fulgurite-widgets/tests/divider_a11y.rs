//! **A divider a keyboard moves is one a screen reader can move** —
//! M95/T95.11 (R-i-widgets-5).
//!
//! `SplitPane` and `PaneGrid` are Tab stops that own their arrows, but
//! published no actions, no range and no name, and ignored
//! `Action::Increment`: a screen reader's step was unhandled while the
//! arrow key moved the divider. `Slider` and `RangeSlider` got these in
//! M54/T54.4; this is their twin. A `PaneGrid`'s actions move the divider
//! its keyboard is on (R-i-widgets-6 shows which).
//!
//! The actions are delivered through a `Host`, as a reader's are; what is
//! published is read back from the emitted node. The other direction: an
//! action at the divider's end moves nothing and is answered unhandled.
#![cfg(feature = "a11y")]

use fulgurite::observe::accesskit::{Action as Ak, Node as AkNode, Role};
use fulgurite::widget::Node;
use fulgurite::{Action, App as DeriveApp, Event, StaticTree, Widget};
use fulgurite_shell::Host;
use fulgurite_widgets::{Label, PaneGrid, SplitPane};

type Split = SplitPane<Label, Label>;
type Grid = PaneGrid<Label, Label, Label, Label>;

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct Ui {
    #[widget_id("split")]
    split: Split,
    #[widget_id("grid")]
    grid: Grid,
}

#[derive(DeriveApp, Default)]
struct App {
    #[tree]
    ui: Ui,
}

fn idx(wid: &str) -> usize {
    fulgurite::style::index_of_wid(<Ui as Widget>::SUB_TABLE, wid).unwrap()
}

fn host() -> Host<App> {
    let mut app = App::default();
    app.ui.split = SplitPane::new(Label::new("a"), Label::new("b"));
    app.ui.split.set_label("Sidebar width");
    app.ui.grid = PaneGrid::new(Label::new("a"), Label::new("b"), Label::new("c"), Label::new("d"));
    app.ui.grid.set_label("Workspace");
    let mut h: Host<App> = Host::new(app, 400, 600);
    h.pump();
    h
}

fn act(h: &mut Host<App>, node: usize, action: Action) -> bool {
    h.post(Event::Action { node: node as u32, action });
    h.pump()
}

fn observed<N: Node>(n: &N, h: &Host<App>, i: usize) -> AkNode {
    let mut node = AkNode::new(Role::Unknown);
    let mut extra = Default::default();
    n.observe(&h.states, i, 1, &mut node, &mut extra);
    node
}

#[test]
fn a_split_pane_takes_a_readers_step() {
    let mut h = host();
    let i = idx("split");
    let before = h.app.ui.split.split();
    let up = act(&mut h, i, Action::Increment);
    let after = h.app.ui.split.split();
    let down = act(&mut h, i, Action::Decrement);
    let back = h.app.ui.split.split();
    let set = act(&mut h, i, Action::SetValue(0.3));
    let at = h.app.ui.split.split();
    println!("SplitPane: Increment {up} {before} -> {after}, Decrement {down} -> {back}, SetValue(0.3) {set} -> {at}");
    assert!(up && after > before, "a SplitPane ignored Action::Increment ({before} -> {after}, handled {up})");
    assert!(down && back < after, "a SplitPane ignored Action::Decrement");
    assert!(set && (at - 0.3).abs() < 1e-6, "a SplitPane ignored Action::SetValue(0.3): {at}");
}

#[test]
fn a_split_pane_publishes_its_actions_range_and_name() {
    let h = host();
    let n = observed(&h.app.ui.split, &h, idx("split"));
    let acts = [Ak::Increment, Ak::Decrement, Ak::SetValue].map(|a| n.supports_action(a));
    println!(
        "SplitPane: role {:?}, actions {acts:?}, value {:?} in {:?}..{:?}, name {:?}",
        n.role(),
        n.numeric_value(),
        n.min_numeric_value(),
        n.max_numeric_value(),
        n.label()
    );
    assert_eq!(acts, [true; 3], "a SplitPane publishes no step actions");
    let (lo, hi) = (n.min_numeric_value().unwrap_or(f64::NAN), n.max_numeric_value().unwrap_or(f64::NAN));
    assert!(lo > 0.0 && hi < 1.0 && lo < hi, "a SplitPane publishes no range its divider keeps to: {lo}..{hi}");
    assert_eq!(n.label(), Some("Sidebar width"), "a SplitPane publishes no name");
}

#[test]
fn a_pane_grid_takes_a_readers_step_on_its_keyboard_divider() {
    let mut h = host();
    let i = idx("grid");
    let v = h.app.ui.grid.vertical();
    let up = act(&mut h, i, Action::Increment);
    let v1 = h.app.ui.grid.vertical();
    let set = act(&mut h, i, Action::SetValue(0.3));
    let v2 = h.app.ui.grid.vertical();
    println!("PaneGrid: Increment {up} {v} -> {v1}, SetValue(0.3) {set} -> {v2}");
    assert!(up && v1 > v, "a PaneGrid ignored Action::Increment on its vertical divider ({v} -> {v1})");
    assert!(set && (v2 - 0.3).abs() < 1e-6, "a PaneGrid ignored Action::SetValue(0.3): {v2}");
    let n = observed(&h.app.ui.grid, &h, i);
    let acts = [Ak::Increment, Ak::Decrement, Ak::SetValue].map(|a| n.supports_action(a));
    println!("PaneGrid: actions {acts:?}, value {:?} in {:?}..{:?}, name {:?}", n.numeric_value(), n.min_numeric_value(), n.max_numeric_value(), n.label());
    assert_eq!(acts, [true; 3], "a PaneGrid publishes no step actions");
    assert!((n.numeric_value().unwrap_or(f64::NAN) - 0.3).abs() < 1e-6, "a PaneGrid's numeric value is not its keyboard divider's");
    assert!(n.min_numeric_value().is_some_and(|m| m > 0.0), "a PaneGrid publishes no range");
    assert_eq!(n.label(), Some("Workspace"), "a PaneGrid publishes no name");
}

/// The other direction: at its end, a step moves nothing and is
/// answered unhandled, so it can go on to what holds the divider.
#[test]
fn a_step_past_the_end_is_declined() {
    let mut h = host();
    let i = idx("split");
    act(&mut h, i, Action::SetValue(1.0));
    let end = h.app.ui.split.split();
    let more = act(&mut h, i, Action::Increment);
    println!("SplitPane at its end {end}: Increment handled {more} -> {}", h.app.ui.split.split());
    assert!(end > 0.5 && end < 1.0, "setup: SetValue(1.0) did not move the divider to its clamped end: {end}");
    assert!(!more, "a step past the divider's end answered handled");
    assert_eq!(h.app.ui.split.split(), end, "a step past the end moved the divider");
}
