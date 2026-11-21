//! **A widget's hover highlight clears when the pointer leaves** —
//! M57/B50 (`docs/plan-widget-fixes.md`).
//!
//! A widget that highlights a *row* learns which one from `Event::Hover`,
//! which is offered to the node under the pointer. When the pointer moved
//! off it, nothing told it: a tree kept its dark highlight on the last row
//! after the pointer had left (`docs/widget-audit.md`, Tree). `dispatch`
//! now sends `Event::Leave` to the node the pointer left.

use fulgurite::{App as DeriveApp, Event, StaticTree, Widget};
use fulgurite_shell::Host;
use fulgurite_widgets::{Branch};

// The capacities are the application's (M92/T92.92): this file's own.
type Tree = fulgurite_widgets::Tree<3>;

const ROWS: [Branch; 3] = [Branch::new("a", 0), Branch::new("b", 1), Branch::new("c", 0)];

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct Ui {
    #[widget_id("tree")]
    tree: Tree,
}

#[derive(DeriveApp, Default)]
struct App {
    #[tree]
    ui: Ui,
}

#[test]
fn a_trees_highlight_clears_when_the_pointer_leaves() {
    let mut app = App::default();
    app.ui.tree = Tree::new(ROWS);
    let mut h: Host<App> = Host::new(app, 300, 300);
    h.set_stylesheet(&[fulgurite::style::Rule::new(
        fulgurite::style::Selector::Id("tree"),
        fulgurite::style::Patch::new().width(fulgurite::style::Length::Fixed(200.0)),
    )]);
    h.pump();
    let before = (h.list.len(), h.list.hash_from(0));
    let i = fulgurite::style::index_of_wid(<Ui as Widget>::SUB_TABLE, "tree").unwrap();
    let s = h.states[i];
    h.post(Event::PointerMove { x: s.pos.x + 20.0, y: s.pos.y + 12.0 });
    h.pump();
    let hovered = (h.list.len(), h.list.hash_from(0));
    assert_ne!(hovered, before, "setup: hovering a row painted nothing different");
    // Off the tree entirely: below it, on nothing.
    h.post(Event::PointerMove { x: s.pos.x + 20.0, y: 295.0 });
    h.pump();
    let after = (h.list.len(), h.list.hash_from(0));
    println!("commands: before {}, hovered {}, after leaving {}", before.0, hovered.0, after.0);
    assert_eq!(after, before, "the highlight stayed after the pointer left the tree");
}

/// **A press elsewhere, with no move first, clears it too** — M91/T91.13,
/// R-core-event-8 (`docs/results-review-26ff183.md`). The agent's
/// `input.click` posts a down and an up and no move, and a touch tap
/// arrives the same way. The press moved `hovered` off the tree without
/// `Event::Leave`, so the row stayed lit. The test above only ever moved.
#[test]
fn a_trees_highlight_clears_when_a_press_lands_elsewhere() {
    let mut app = App::default();
    app.ui.tree = Tree::new(ROWS);
    let mut h: Host<App> = Host::new(app, 300, 300);
    h.set_stylesheet(&[fulgurite::style::Rule::new(
        fulgurite::style::Selector::Id("tree"),
        fulgurite::style::Patch::new().width(fulgurite::style::Length::Fixed(200.0)),
    )]);
    h.pump();
    let before = (h.list.len(), h.list.hash_from(0));
    let i = fulgurite::style::index_of_wid(<Ui as Widget>::SUB_TABLE, "tree").unwrap();
    let s = h.states[i];
    h.post(Event::PointerMove { x: s.pos.x + 20.0, y: s.pos.y + 12.0 });
    h.pump();
    let hovered = (h.list.len(), h.list.hash_from(0));
    assert_ne!(hovered, before, "setup: hovering a row painted nothing different");
    assert_eq!(h.input.hovered, Some(i as u32), "setup: the move did not hover the tree");
    // A click off the tree, with no move to it: down, up.
    let (x, y) = (s.pos.x + 20.0, 295.0);
    h.post(Event::PointerDown { x, y, button: fulgurite::PointerButton::Left, clicks: 1 });
    h.pump();
    h.post(Event::PointerUp { x, y, button: fulgurite::PointerButton::Left });
    h.pump();
    let after = (h.list.len(), h.list.hash_from(0));
    println!(
        "commands: before {}, hovered {}, after a press elsewhere {}; hovered now {:?} (tree is {i})",
        before.0, hovered.0, after.0, h.input.hovered
    );
    assert_ne!(h.input.hovered, Some(i as u32), "setup: the press did not move hover off the tree");
    assert_eq!(after, before, "the highlight stayed after a press elsewhere moved hover off the tree");
}

/// **The pointer leaving the window clears it too** — M92/T92.51
/// (R-g-mob-8). The host's `Event::PointerLeft` (winit's `CursorLeft`, and
/// a lifted finger) is turned by dispatch into `Event::Leave` for the
/// hovered node, as a move off it is. Until it existed nothing reached the
/// host when the pointer left, so the row stayed lit and `hovered` stayed
/// set. Both halves are asserted: the hover landed first, then it is gone
/// from the input state and from the paint.
#[test]
fn a_trees_highlight_clears_when_the_pointer_leaves_the_window() {
    let mut app = App::default();
    app.ui.tree = Tree::new(ROWS);
    let mut h: Host<App> = Host::new(app, 300, 300);
    h.set_stylesheet(&[fulgurite::style::Rule::new(
        fulgurite::style::Selector::Id("tree"),
        fulgurite::style::Patch::new().width(fulgurite::style::Length::Fixed(200.0)),
    )]);
    h.pump();
    let before = (h.list.len(), h.list.hash_from(0));
    let i = fulgurite::style::index_of_wid(<Ui as Widget>::SUB_TABLE, "tree").unwrap();
    let s = h.states[i];
    h.post(Event::PointerMove { x: s.pos.x + 20.0, y: s.pos.y + 12.0 });
    h.pump();
    let hovered = (h.list.len(), h.list.hash_from(0));
    assert_ne!(hovered, before, "setup: hovering a row painted nothing different");
    assert_eq!(h.input.hovered, Some(i as u32), "setup: the move did not hover the tree");
    h.post(Event::PointerLeft);
    h.pump();
    let after = (h.list.len(), h.list.hash_from(0));
    println!(
        "commands: before {}, hovered {}, after the pointer left the window {}; hovered now {:?} (want None), \
         the tree's bit {} (want false)",
        before.0, hovered.0, after.0, h.input.hovered, h.states[i].hovered
    );
    assert_eq!(h.input.hovered, None, "the pointer left the window and the tree is still hovered");
    assert!(!h.states[i].hovered, "the tree's hovered bit survived the pointer leaving");
    assert_eq!(after, before, "the highlight stayed after the pointer left the window");
}
