//! **What a key changes on screen, the accessibility tree says** —
//! M96/T96.16 (R-j-widgets-3, `docs/plan-review-fixes-c2108d4e.md`).
//!
//! `Tree` is focusable and keyboard-driven, and published neither its
//! selection nor its branches' state, so a screen reader heard nothing
//! when Down moved the selection. Its siblings (Strip, Collapsible) each
//! publish theirs, from hand-written observe bodies that nothing held to
//! the widget's paint. (This said `OptionList` did too; it published its
//! shown options and never which one the keyboard was on, and neither did
//! `CommandList`, until M100/T100.3 — R-o-widgets-other-1, which this
//! test could not see: it judged with every popup closed and compared the
//! focused node's own paint. `an_open_lists_keyboard_row_is_published`
//! below opens every popup the catalogue can open.) So this file enumerates the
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

/// Siblings this sweep finds, filed and not yet fixed, as `(kind #id, finding)`.
/// A listed member must still be silent, so its fix removes it from here.
/// Empty: the first run's three (R-j-close-7, -8, -9 in
/// `docs/results-review-c2108d4e.md` §7) are fixed, each in its own commit.
const FILED: &[(&str, &str)] = &[];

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

/// Every key a node could be opened by: one of each `KeyKind`, the two
/// context-menu requests among them.
fn opener_keys() -> Vec<(Key, Mods)> {
    use fulgurite::KeyKind as K;
    K::ALL
        .iter()
        .flat_map(|&k| -> Vec<(Key, Mods)> {
            match k {
                K::Enter => vec![(Key::Enter, Mods::NONE)],
                K::Space => vec![(Key::Space, Mods::NONE)],
                K::Escape => vec![(Key::Escape, Mods::NONE)],
                K::Tab => vec![(Key::Tab, Mods::NONE)],
                K::Backspace => vec![(Key::Backspace, Mods::NONE)],
                K::Delete => vec![(Key::Delete, Mods::NONE)],
                K::Left => vec![(Key::Left, Mods::NONE)],
                K::Right => vec![(Key::Right, Mods::NONE)],
                K::Up => vec![(Key::Up, Mods::NONE)],
                K::Down => vec![(Key::Down, Mods::NONE)],
                K::Home => vec![(Key::Home, Mods::NONE)],
                K::End => vec![(Key::End, Mods::NONE)],
                K::PageUp => vec![(Key::PageUp, Mods::NONE)],
                K::PageDown => vec![(Key::PageDown, Mods::NONE)],
                K::Insert => vec![(Key::Insert, Mods::NONE)],
                K::Char => vec![(Key::Char('a'), Mods::NONE)],
                K::F => vec![(Key::F(10), Mods::SHIFT)],
                K::Menu => vec![(Key::Menu, Mods::NONE)],
            }
        })
        .collect()
}

/// An action of each kind.
fn opener_actions() -> Vec<fulgurite::Action> {
    use fulgurite::{Action, ActionKind as A};
    A::ALL
        .iter()
        .map(|&k| match k {
            A::Default => Action::Default,
            A::Increment => Action::Increment,
            A::Decrement => Action::Decrement,
            A::SetValue => Action::SetValue(0.5),
            A::Expand => Action::Expand,
            A::Collapse => Action::Collapse,
            A::Focus => Action::Focus,
            A::ContextMenu => Action::ContextMenu,
            A::ScrollPage => Action::ScrollPage { dx: 0, dy: 1 },
        })
        .collect()
}

#[derive(Clone, Copy, Debug)]
enum Opener {
    Key(Key, Mods),
    Act(fulgurite::Action),
    /// `Event::ContextRequest` at the node's centre: the opener a
    /// `ContextMenu`'s unfocusable content has.
    Ctx,
}

impl T {
    fn press(&mut self, k: Key, mods: Mods) -> bool {
        self.h.post(Event::Modifiers(mods));
        let took = self.key(k);
        self.h.post(Event::Modifiers(Mods::NONE));
        self.pump();
        took
    }

    fn open(&mut self, i: usize, o: Opener) {
        match o {
            Opener::Key(k, m) => {
                self.press(k, m);
            }
            Opener::Act(a) => {
                self.h.action(i as u32, a);
                self.pump();
                self.pump();
            }
            Opener::Ctx => {
                let s = self.h.states[i];
                self.h.post(Event::ContextRequest { x: s.pos.x + s.size.w / 2.0, y: s.pos.y + s.size.h / 2.0 });
                self.pump();
                self.pump();
            }
        }
    }

    /// Every node's active descendant, with that descendant's label and
    /// whether it says it is selected: what a reader announces after a
    /// key moves a highlight.
    fn active(&self) -> String {
        let mut out: Vec<(NodeId, AkNode)> = Vec::new();
        emit_root(<catalogue::Ui as Widget>::SUB_TABLE, &self.h.app.ui, &self.h.states, &|i: usize| (i + 1) as u64, &mut out);
        let mut v = Vec::new();
        for (id, n) in &out {
            if let Some(a) = n.active_descendant() {
                let d = out.iter().find(|(i, _)| *i == a).map(|(_, d)| (d.label().map(str::to_owned), d.is_selected()));
                v.push(format!("{id:?}->{a:?} {d:?}"));
            }
        }
        v.join(";")
    }

    /// The whole frame's paint.
    fn frame(&self) -> String {
        format!("{:?}", self.h.list.cmds)
    }
}

use fulgurite::Mods;

/// **An open list publishes its keyboard row** — M100/T100.3
/// (`docs/plan-review-fixes-fc924cb5.md`, R-o-widgets-other-1). The test
/// above judges with every popup closed and compares node i's own paint,
/// so a key that moved the highlight inside an open `PickList`'s list (a
/// popup, painted in the overlay pass) was outside it, and the list
/// published nothing. Here the openers are found, not listed: for each
/// focusable node, every `KeyKind` and every `ActionKind` is tried on a
/// fresh catalogue and kept when `open_overlays()` rises, and every other
/// node with a box is sent a context request (printed per node, floor:
/// the PickList's and the Combobox's triggers, the MenuBar, and a
/// ContextMenu's content). With
/// the popup open, each navigation key is pressed, and a press that was
/// consumed and changed **the whole frame's** paint must change an
/// **active descendant** in the whole emitted tree (which row, its label,
/// whether it says it is selected): a reader announces the row a key moved
/// to, and any other change of the tree is not that.
#[test]
fn an_open_lists_keyboard_row_is_published() {
    let base = T::new();
    let focus = focusable(&base);
    // Every node with a box: the focusable ones are tried with every key
    // and action, the rest with a context request alone.
    let table = <catalogue::Ui as Widget>::SUB_TABLE;
    let nodes: Vec<usize> = (0..table.len())
        .filter(|&i| base.h.styles[i].visible && base.h.states[i].size.w > 0.0 && base.h.states[i].size.h > 0.0)
        .collect();
    let keys = opener_keys();
    let acts = opener_actions();
    let openers: Vec<Opener> =
        keys.iter().map(|&(k, m)| Opener::Key(k, m)).chain(acts.iter().map(|&a| Opener::Act(a))).collect();
    let (mut opened_kinds, mut judged, mut changed, mut silent) = (Vec::new(), 0usize, 0usize, Vec::new());
    for &i in &nodes {
        let probe = T::new();
        let who = probe.name(i);
        let kind = probe.h.app.ui.node(i).kind_name();
        let mut found = Vec::new();
        let mine: Vec<Opener> = if focus.contains(&i) { openers.iter().copied().chain([Opener::Ctx]).collect() } else { vec![Opener::Ctx] };
        for o in mine {
            let mut t = T::new();
            if focus.contains(&i) {
                t.focus(i);
            }
            let before = t.h.open_overlays();
            t.open(i, o);
            if t.h.open_overlays() <= before {
                continue;
            }
            found.push(format!("{o:?}"));
            for k in NAV_KEYS {
                // The focused node, which an opener (Tab) may have moved.
                let f = t.h.input.focus.map_or(i, |f| f as usize);
                let (p0, a0, own0) = (t.frame(), t.active(), t.paint(f));
                let took = t.key(k);
                if t.h.open_overlays() <= before {
                    break;
                }
                judged += 1;
                if !took || t.frame() == p0 {
                    continue;
                }
                // A field's own caret move is out of this family, as above;
                // a key a combobox's field hands its open list is in it.
                if TEXT_EDITORS.contains(&t.h.app.ui.node(f).kind_name()) && t.paint(f) != own0 {
                    continue;
                }
                changed += 1;
                if t.active() == a0 {
                    silent.push(format!("{who} opened by {o:?}: {k:?} changed the frame and no active descendant"));
                }
            }
        }
        if !found.is_empty() {
            println!("  openers: {who}: {}", found.join(", "));
            opened_kinds.push(who);
        }
    }
    silent.sort();
    silent.dedup();
    for s in &silent {
        println!("  silent: {s}");
    }
    println!(
        "kinds opened: {opened_kinds:?}; presses with a popup open {judged}, that changed the frame {changed} (bound >= 10); silent {} (bound 0)",
        silent.len()
    );
    // The floor, by author id: the two choosers' triggers (PickList and
    // Combobox), the MenuBar, and a ContextMenu's content.
    for (want, n) in [("#chooser-trigger", 2), ("#MenuBar", 1), ("#context-menu-content", 1)] {
        let got = opened_kinds.iter().filter(|k| k.ends_with(want)).count();
        assert!(got >= n, "setup: {got} nodes {want} opened a popup (floor {n}): {opened_kinds:?}");
    }
    assert!(changed >= 10, "setup: only {changed} presses changed the frame with a popup open");
    assert!(silent.is_empty(), "a key changed an open popup and the accessibility tree did not: {silent:#?}");
}
