//! **What a key changes on screen, the accessibility tree says** —
//! M96/T96.16 (R-j-widgets-3, `docs/plan-review-fixes-c2108d4e.md`).
//!
//! `Tree` is focusable and keyboard-driven, and published neither its
//! selection nor its branches' state, so a screen reader heard nothing
//! when Down moved the selection. Its siblings (Strip, OptionList,
//! Collapsible) each publish theirs, from hand-written observe bodies
//! that nothing held to the widget's paint. So this file enumerates the
//! family instead of listing it: **every focusable node of the
//! catalogue** (`tests/catalogue`, one field per `Node` impl), each
//! focused on a fresh catalogue and pressed with each navigation key.
//!
//! For a press that was consumed and changed what the node paints, the
//! emitted accessibility tree (every node, with the synthesised children)
//! must change too. A change a reader cannot hear is the finding.
//! Prints every such press by kind and author id (bound 0), and the count
//! judged. Setup asserted: at least 15 focusable nodes, at least 10
//! presses that changed paint, and the catalogue's Tree among them (the
//! planted member: R-j-widgets-3's).
#![cfg(feature = "a11y")]

mod catalogue;

use catalogue::CatApp;
use fulgurite::display::DisplayList;
use fulgurite::event::Key;
use fulgurite::observe::{emit_root, AkNode, NodeId};
use fulgurite::widget::{Node, Widget};
use fulgurite::Event;
use fulgurite_shell::text::{FontMetrics, FontStack};
use fulgurite_shell::Host;

#[path = "../../fulgurite-shell/tests/fonts/pinned.rs"]
mod pinned;

/// **Out of this family, by kind: a caret.** An arrow in a text field
/// moves its caret, and no widget publishes a caret — that needs
/// accesskit's text runs, which nothing in the framework emits. That is a
/// limit of every text widget at once, not a sibling of a selection that
/// one widget forgot; the count skipped is printed.
const TEXT_EDITORS: [&str; 4] = ["textinput", "textarea", "numberinput", "searchinput"];

/// Siblings this sweep found on its first run, each filed and fixed in its
/// own commit (`docs/results-review-c2108d4e.md` §7). A listed member must
/// still be silent, so its fix removes it from here.
const FILED: &[(&str, &str)] = &[
    ("datepicker #picker-trigger", "R-j-close-7"),
    ("timepicker #picker-trigger", "R-j-close-7"),
    ("datagrid #DataGrid", "R-j-close-8"),
    ("markdown #LinkedMarkdown", "R-j-close-9"),
];

const NAV_KEYS: [Key; 8] = [Key::Down, Key::Up, Key::Right, Key::Left, Key::Home, Key::End, Key::PageDown, Key::PageUp];

struct T {
    h: Host<CatApp>,
    m: FontMetrics,
}

impl T {
    fn new() -> T {
        let font = FontStack::from_bytes(pinned::bytes(), None).expect("the pinned face parses");
        let mut t = T { h: Host::new(CatApp { ui: catalogue::build() }, 800, 4000), m: FontMetrics::new(font) };
        t.pump();
        t
    }

    fn pump(&mut self) -> bool {
        self.h.pump_with(&mut self.m)
    }

    fn key(&mut self, k: Key) -> bool {
        self.h.post(Event::Key { key: k, down: true });
        let took = self.pump();
        self.h.post(Event::Key { key: k, down: false });
        self.pump();
        took
    }

    fn focus(&mut self, i: usize) {
        self.h.input.focus = Some(i as u32);
        self.h.invalidate_all();
        self.pump();
    }

    /// What node `i` paints.
    fn paint(&self, i: usize) -> String {
        let mut dl = DisplayList::new();
        self.h.app.ui.node(i).paint(&self.h.states, i, &mut dl);
        format!("{:?}", dl.cmds)
    }

    /// The whole emitted accessibility tree.
    fn a11y(&self) -> String {
        let mut out: Vec<(NodeId, AkNode)> = Vec::new();
        emit_root(<catalogue::Ui as Widget>::SUB_TABLE, &self.h.app.ui, &self.h.states, &|i: usize| (i + 1) as u64, &mut out);
        format!("{out:?}")
    }

    fn name(&self, i: usize) -> String {
        format!("{} #{}", self.h.app.ui.node(i).kind_name(), <catalogue::Ui as Widget>::SUB_TABLE[i].wid)
    }
}

fn focusable(t: &T) -> Vec<usize> {
    let table = <catalogue::Ui as Widget>::SUB_TABLE;
    (0..table.len())
        .filter(|&i| {
            let s = t.h.states[i];
            table[i].is_focusable() && t.h.styles[i].visible && s.size.w > 0.0 && s.size.h > 0.0
        })
        .collect()
}

#[test]
fn every_key_that_changes_a_control_changes_what_it_publishes() {
    let nodes = focusable(&T::new());
    let (mut judged, mut changed, mut editors) = (0usize, 0usize, 0usize);
    let mut tree_changed = false;
    let mut silent = Vec::new();
    for &i in &nodes {
        let mut t = T::new();
        let who = t.name(i);
        t.focus(i);
        assert_eq!(t.h.input.focus, Some(i as u32), "setup: focus did not stay on {who}");
        for k in NAV_KEYS {
            let (p0, a0) = (t.paint(i), t.a11y());
            let took = t.key(k);
            judged += 1;
            // A press that moved focus away is the host's to announce
            // (focus is not in the emitted tree), and whatever the node
            // dropped on losing focus goes with it.
            if !took || t.h.input.focus != Some(i as u32) || t.paint(i) == p0 {
                continue;
            }
            if TEXT_EDITORS.contains(&t.h.app.ui.node(i).kind_name()) {
                editors += 1;
                continue;
            }
            changed += 1;
            tree_changed |= who.starts_with("tree ");
            if t.a11y() == a0 {
                silent.push(format!("{who}: {k:?} changed its paint and nothing it publishes"));
            }
        }
    }
    for s in &silent {
        println!("  silent: {s}");
    }
    for (who, id) in FILED {
        assert!(silent.iter().any(|s| s.starts_with(who)), "{who} ({id}) is no longer silent: take it out of FILED");
    }
    silent.retain(|s| !FILED.iter().any(|(who, _)| s.starts_with(who)));
    println!(
        "focusable nodes {} (bound >= 15), presses {judged}, presses that changed paint {changed} (bound >= 10), \
         the tree among them {tree_changed}, text editors' caret moves skipped {editors}; silent {} (bound 0)",
        nodes.len(),
        silent.len()
    );
    assert!(nodes.len() >= 15, "setup: only {} focusable nodes laid out", nodes.len());
    assert!(changed >= 10, "setup: only {changed} presses changed a control's paint -- the presses are not landing");
    assert!(tree_changed, "setup: no key changed the catalogue's Tree, the planted member");
    assert!(silent.is_empty(), "a key changed a control and its accessibility tree did not: {silent:#?}");
}
