//! **An open list publishes its keyboard row** — M100/T100.3
//! (`docs/plan-review-fixes-fc924cb5.md`, R-o-widgets-other-1), R9's
//! probe committed: a `PickList` opened by Tab and a `ContextMenu` opened
//! by `ContextRequest`, Down three times, the whole display list and the
//! emitted accessibility tree compared before and after each press. At
//! the base every press read "paint changed true, a11y changed false" for
//! both; the selected row and the list's active descendant are what
//! changes now. The catalogue-wide sweep is `a11y_follows_keys.rs`'s
//! `an_open_lists_keyboard_row_is_published`.
#![cfg(feature = "a11y")]

use fulgurite::menu::MenuEntry;
use fulgurite::observe::{emit_root, AkNode, NodeId};
use fulgurite::prelude::*;
use fulgurite::{Event, Key};
use fulgurite_shell::Host;
use fulgurite_widgets::prelude::*;
use fulgurite_widgets::{ContextMenu, PickList};

const ENTRIES: [MenuEntry; 3] = [MenuEntry::new("Cut", 10), MenuEntry::new("Copy", 20), MenuEntry::new("Paste", 30)];

#[derive(StaticTree, Default)]
#[widget(column, spacing = 4.0)]
struct Ui {
    #[widget_id("pick")]
    pick: PickList<4>,
    #[widget_id("ctx")]
    ctx: ContextMenu<Label>,
}

#[derive(fulgurite::App, Default)]
struct App {
    #[tree]
    ui: Ui,
}

fn tree(h: &Host<App>) -> Vec<(NodeId, AkNode)> {
    let mut out: Vec<(NodeId, AkNode)> = Vec::new();
    emit_root(<Ui as Widget>::SUB_TABLE, &h.app.ui, &h.states, &|i: usize| (i + 1) as u64, &mut out);
    out
}

fn key(h: &mut Host<App>, k: Key) {
    h.post(Event::Key { key: k, down: true });
    h.pump();
    h.post(Event::Key { key: k, down: false });
    h.pump();
}

/// The label of the node the tree names as some node's active
/// descendant, if one does.
fn active(t: &[(NodeId, AkNode)]) -> Option<String> {
    let id = t.iter().find_map(|(_, n)| n.active_descendant())?;
    t.iter().find(|(i, _)| *i == id).and_then(|(_, n)| n.label().map(str::to_owned))
}

fn app() -> App {
    let mut app = App::default();
    app.ui.pick = PickList::new(["Apple", "Banana", "Cherry", "Date"]);
    app.ui.ctx = ContextMenu::new(Label::new("right-click me"), &ENTRIES);
    app
}

/// Down three times; each press must change the paint and name a new
/// active row, which is the one paint lit.
fn walk(h: &mut Host<App>, what: &str) {
    let mut prev = (format!("{:?}", h.list.cmds), format!("{:?}", tree(h)));
    let mut rows = Vec::new();
    for n in 0..3 {
        key(h, Key::Down);
        let t = tree(h);
        let now = (format!("{:?}", h.list.cmds), format!("{t:?}"));
        let row = active(&t);
        println!("{what}: Down {n}: paint changed {}, a11y changed {}, active row {row:?}", now.0 != prev.0, now.1 != prev.1);
        assert!(now.0 != prev.0, "setup: {what}: Down {n} changed no paint");
        assert!(now.1 != prev.1, "{what}: Down {n} changed the paint and nothing it publishes");
        rows.push(row);
        prev = now;
    }
    assert!(rows.iter().all(Option::is_some), "{what}: no active row published: {rows:?}");
    rows.dedup();
    assert_eq!(rows.len(), 3, "{what}: the active row did not follow the highlight: {rows:?}");
}

#[test]
fn an_open_picklist_publishes_its_keyboard_row() {
    let mut h: Host<App> = Host::new(app(), 400, 400);
    h.pump();
    key(&mut h, Key::Tab);
    assert!(h.app.ui.pick.list.open, "setup: Tab did not open the PickList (focus {:?})", h.input.focus);
    walk(&mut h, "picklist");
}

#[test]
fn an_open_context_menu_publishes_its_keyboard_row() {
    let mut h: Host<App> = Host::new(app(), 400, 400);
    h.pump();
    let i = fulgurite::style::index_of_wid(<Ui as Widget>::SUB_TABLE, "ctx").unwrap();
    let s = h.states[i];
    h.post(Event::ContextRequest { x: s.pos.x + 5.0, y: s.pos.y + 5.0 });
    h.pump();
    h.pump();
    assert!(h.app.ui.ctx.is_open(), "setup: the ContextRequest did not open the menu");
    walk(&mut h, "context menu");
}
