//! **The divider a `PaneGrid`'s keyboard is on is drawn and published** —
//! M95/T95.11 (R-i-widgets-6).
//!
//! Tab walks a pane grid's three dividers (M57/B48) and the arrows move
//! the one it names, but paint never read which and `observe` did not say:
//! a keyboard user could not tell which divider the next arrow would move.
//! `RangeSlider` had the same problem with two handles and draws its
//! active one larger while focused (M57/B25); this is its twin. The
//! focused grid draws its keyboard divider thicker, and publishes which
//! one as the node's state description.
//!
//! Through a `Host`, focused by Tab. The other direction: unfocused, the
//! three dividers are drawn alike.
#![cfg(feature = "a11y")]

use fulgurite::display::Cmd;
use fulgurite::observe::accesskit::{Node as AkNode, Role};
use fulgurite::widget::Node;
use fulgurite::{App as DeriveApp, Event, Key, StaticTree, Widget};
use fulgurite_shell::Host;
use fulgurite_widgets::{Label, PaneGrid};

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct Ui {
    #[widget_id("grid")]
    grid: PaneGrid<Label, Label, Label, Label>,
}

#[derive(DeriveApp, Default)]
struct App {
    #[tree]
    ui: Ui,
}

fn host() -> Host<App> {
    let mut app = App::default();
    app.ui.grid = PaneGrid::new(Label::new("a"), Label::new("b"), Label::new("c"), Label::new("d"));
    let mut h: Host<App> = Host::new(app, 400, 300);
    h.pump();
    h
}

fn tab(h: &mut Host<App>) {
    h.post(Event::Key { key: Key::Tab, down: true });
    h.post(Event::Key { key: Key::Tab, down: false });
    h.pump();
}

/// The bars the grid draws: every `Rect` in its own colour, by thickness.
fn bars(h: &Host<App>) -> Vec<[f32; 4]> {
    let fg = h.states[0].fg;
    let g = h.states[fulgurite::style::index_of_wid(<Ui as Widget>::SUB_TABLE, "grid").unwrap()];
    h.list
        .cmds
        .iter()
        .filter_map(|c| match c {
            Cmd::Rect { rect, color } if *color == g.fg || *color == fg => Some(*rect),
            _ => None,
        })
        .collect()
}

fn described(h: &Host<App>) -> Option<String> {
    let i = fulgurite::style::index_of_wid(<Ui as Widget>::SUB_TABLE, "grid").unwrap();
    let mut node = AkNode::new(Role::Unknown);
    let mut extra = Default::default();
    h.app.ui.grid.observe(&h.states, i, 1, &mut node, &mut extra);
    node.state_description().map(str::to_owned)
}

#[test]
fn the_keyboard_divider_is_drawn_and_published() {
    let mut h = host();
    let i = fulgurite::style::index_of_wid(<Ui as Widget>::SUB_TABLE, "grid").unwrap() as u32;
    tab(&mut h);
    assert_eq!(h.input.focus, Some(i), "setup: Tab did not focus the grid");
    let mut seen = Vec::new();
    for k in 0..3 {
        let b = bars(&h);
        let d = described(&h);
        println!("kbd {k}: bars {b:?}, described {d:?}");
        seen.push((b, d));
        if k < 2 {
            tab(&mut h);
            assert_eq!(h.input.focus, Some(i), "setup: Tab left the grid before its last divider");
        }
    }
    assert!(seen[0].0 != seen[1].0 && seen[1].0 != seen[2].0, "the three keyboard dividers paint alike: an arrow moves a divider nobody can see");
    assert!(
        seen.iter().all(|(_, d)| d.is_some()) && seen[0].1 != seen[1].1 && seen[1].1 != seen[2].1,
        "the keyboard divider is not published: {:?}",
        seen.iter().map(|(_, d)| d.clone()).collect::<Vec<_>>()
    );
}

/// The other direction: unfocused, the dividers are drawn at one width.
#[test]
fn unfocused_the_dividers_are_drawn_alike() {
    let h = host();
    let b = bars(&h);
    let thick: Vec<f32> = b.iter().map(|r| (r[2] - r[0]).min(r[3] - r[1])).collect();
    println!("unfocused: bars {b:?}, thicknesses {thick:?}");
    assert_eq!(b.len(), 3, "setup: the grid did not draw its three dividers");
    assert!(thick.iter().all(|t| (t - thick[0]).abs() < 1e-3), "unfocused dividers are drawn at different widths: {thick:?}");
}
