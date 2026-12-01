//! **The agent and the stylesheet read one answer** — M62/T62.7b
//! (`docs/lss-selectors-decision.md` §3.3, §3.4).
//!
//! A widget that answers `Node::style_state` publishes its `toggled` and
//! `expanded` from that answer (`fulgurite::observe::publish_style_state`),
//! so a screen reader, the agent and a `:checked` or `:expanded` rule
//! cannot be told two different things. This holds the two equal on
//! **every node of the catalogue** — one of every `Node` impl in this
//! crate, the toggles in both states — read back from the emitted
//! `accesskit::Node`, once as built and once with every disclosure,
//! chooser, picker and `Select` open:
//!
//! - a node whose answer carries `:checked`/`:unchecked` publishes
//!   `toggled` true/false, and one whose answer carries neither publishes
//!   no `toggled`;
//! - likewise `:expanded`/`:collapsed` and `expanded`;
//! - and `:readonly` and `readOnly` (M64/T64.6): a pick list's trigger
//!   answers it, the catalogue's `TextInput` does not, and every other
//!   node neither answers nor publishes it.
//!
//! So a widget that publishes either from another field — the shape this
//! exists to refuse — fails here by name, whichever of the two it changed.
#![cfg(feature = "a11y")]

use std::collections::BTreeMap;

use fulgurite::observe::accesskit::Toggled;
use fulgurite::observe::{emit_root, AkNode, NodeId};
use fulgurite::style::StateSet;
use fulgurite::widget::{Node, Widget};
use fulgurite::{pass, Constraints};

mod catalogue;
use catalogue::{build, Ui};

/// Every table node: its author id or kind, what `style_state` answered,
/// and what was published. The fourth count is the nodes answering
/// `:readonly`.
fn compare(ui: &mut Ui, pass_name: &str) -> (usize, usize, usize, usize) {
    let styles = pass::default_styles(ui);
    let mut st = vec![fulgurite::NodeState::default(); <Ui as Widget>::NODE_COUNT];
    pass::layout(ui, &styles, &mut st, Constraints { min_w: 0.0, max_w: 800.0, min_h: 0.0, max_h: 20000.0 });
    let table = <Ui as Widget>::SUB_TABLE;
    let seeds = <Ui as Widget>::SEEDS;
    let mut out: Vec<(NodeId, AkNode)> = Vec::new();
    emit_root(table, &*ui, &st, &|i: usize| (i + 1) as u64, &mut out);
    let by_id: BTreeMap<u64, AkNode> = out.into_iter().map(|(i, n)| (i.0, n)).collect();
    let (mut answered, mut compared, mut expanded, mut readonly) = (0, 0, 0, 0);
    let mut bad = Vec::new();
    for i in 0..table.len() {
        let Some(n) = by_id.get(&(i as u64 + 1)) else { continue };
        compared += 1;
        let s = Node::node(ui, i).style_state();
        if s.intersects(StateSet::WIDGET) {
            answered += 1;
        }
        if s.intersects(StateSet::EXPANDED) {
            expanded += 1;
        }
        let want_t = if s.intersects(StateSet::CHECKED) {
            Some(Toggled::True)
        } else if s.intersects(StateSet::UNCHECKED) {
            Some(Toggled::False)
        } else {
            None
        };
        let want_e = if s.intersects(StateSet::EXPANDED) {
            Some(true)
        } else if s.intersects(StateSet::COLLAPSED) {
            Some(false)
        } else {
            None
        };
        let want_r = s.intersects(StateSet::READONLY);
        readonly += usize::from(want_r);
        let name = if table[i].wid.is_empty() { seeds[i].kind } else { table[i].wid };
        if n.toggled() != want_t || n.is_expanded() != want_e || n.is_read_only() != want_r {
            bad.push(format!(
                "node {i} ({name}): style_state {:#06x}, published toggled {:?} expanded {:?} readOnly {}, want {want_t:?} \
                 {want_e:?} {want_r}",
                s.bits(),
                n.toggled(),
                n.is_expanded(),
                n.is_read_only()
            ));
        }
    }
    println!(
        "{pass_name}: {compared} emitted nodes compared, {answered} answered a widget state, {expanded} expanded, \
         {readonly} read-only"
    );
    assert!(bad.is_empty(), "{pass_name}: the agent and the cascade disagree:\n  {}", bad.join("\n  "));
    (compared, answered, expanded, readonly)
}

#[test]
fn every_widget_publishes_the_state_the_cascade_reads() {
    let mut ui = build();
    let (compared, closed, none, readonly) = compare(&mut ui, "as built");
    // The pick list's trigger (M64/T64.6); the catalogue's own `TextInput`
    // is editable, so a field answering `:readonly` for every input fails.
    assert_eq!(readonly, 1, "setup: {readonly} nodes answered `:readonly`, want the pick list's trigger alone");
    assert_eq!(none, 0, "setup: something was built open");
    assert!(compared > 100, "setup: the catalogue emitted {compared} nodes");
    // The toggles in both states, a chip, and everything that opens: the
    // count is printed so a row that stops answering is visible.
    assert!(closed >= 14, "setup: only {closed} nodes answered a widget state as built");
    assert!(ui.collapsible.set_open(true), "setup: the disclosure was already open");
    ui.picklist.open();
    ui.combobox.open();
    ui.menu.open();
    ui.select.open();
    for p in [&mut ui.color as &mut dyn Open, &mut ui.date, &mut ui.time, &mut ui.file] {
        p.open_it();
    }
    let (_, open, expanded, _) = compare(&mut ui, "opened");
    assert_eq!(open, closed, "opening changed how many nodes answer");
    // The disclosure, three choosers, the `Select` and four pickers (each
    // picker's trigger is the picker itself, `node(1)`).
    assert!(expanded >= 9, "setup: only {expanded} nodes answered expanded after opening");
}

/// The four pickers, opened alike.
trait Open {
    fn open_it(&mut self);
}

impl<const K: u8, const N: usize, S: fulgurite::text::TextStorage> Open for fulgurite_widgets::Picker<K, N, S> {
    fn open_it(&mut self) {
        self.open();
    }
}
