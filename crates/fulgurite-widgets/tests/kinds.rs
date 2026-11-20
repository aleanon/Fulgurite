//! **Every node answers the kind its seed carries** — M92/T92.96,
//! R-g-close-49.
//!
//! A node's `kind_name` is what the agent reports and the cascade's arena
//! fallback asks, and the table's seed is what a stylesheet matches; when
//! the two disagree, a rule matches one node and the agent names another.
//! The provided `Node::kind_name` answers `"widget"`, so a hand-written
//! container that forgets to override it reports every instance as a
//! generic widget. `fixtures/widget-ext` checked its own two containers
//! this way (T92.94); nothing checked the crate's. This walks every node
//! of the catalogue (one field per `Node` impl in this crate) that
//! answers for itself, by the agent's rule (a node whose object's
//! `node_count` is the table's subtree size at that index; a stand-in for
//! a hidden branch answers with its container, by design), and compares.
#![allow(clippy::field_reassign_with_default)]

use fulgurite::widget::{Node, Widget};

mod catalogue;
use catalogue::{build, Ui};

#[test]
fn every_live_node_reports_the_kind_its_seed_carries() {
    let ui = build();
    let (table, seeds) = (<Ui as Widget>::SUB_TABLE, <Ui as Widget>::SEEDS);
    let mut sizes = vec![1usize; table.len()];
    for i in (1..table.len()).rev() {
        if table[i].parent != fulgurite::NO_PARENT {
            sizes[table[i].parent as usize] += sizes[i];
        }
    }
    let mut live = vec![true; table.len()];
    let mut wrong = Vec::new();
    for i in 0..table.len() {
        let p = table[i].parent;
        live[i] = ui.node(i).node_count() == sizes[i] && (p == fulgurite::NO_PARENT || live[p as usize]);
        if live[i] && ui.node(i).kind_name() != seeds[i].kind {
            wrong.push(format!("node {i}: instance {:?}, seed {:?}", ui.node(i).kind_name(), seeds[i].kind));
        }
    }
    let n = live.iter().filter(|l| **l).count();
    println!("live nodes {n} of {} (setup: more than 100); kinds that differ from the seed: {wrong:#?} (bound: none)", table.len());
    assert!(n > 100, "setup: only {n} live nodes in the catalogue");
    assert!(wrong.is_empty(), "{} node(s) answer a kind other than their seed's:\n{}", wrong.len(), wrong.join("\n"));
}
