//! **Every focusable control keeps its own navigation keys at both ends**
//! — M96/T96.3 (`docs/plan-review-fixes-c2108d4e.md`, R-j-widgets-2).
//!
//! A `ScrollView` scrolls by Home, End, PageUp and PageDown arriving from
//! a focused control inside it, bubbling (M44/T44.10). A control that
//! answered "handled" only when the key *moved* something let the key
//! bubble at its boundary: Home on a `Pagination`'s first page scrolled
//! the page to its top and carried the control out of view. M95/T95.4
//! fixed the text fields and sliders from a hand-written list, and R5
//! found Pagination, the strips and Tree still doing it. So this file
//! enumerates the family instead of listing it: **every focusable node of
//! the catalogue** (`tests/catalogue`, one field per `Node` impl), closed
//! and — where Enter opens an overlay — open.
//!
//! For each node and each pair of keys (Home/End, PageUp/PageDown) it
//! presses the first key twelve times, the second twelve times and the
//! first twelve times again, which walks any control in the catalogue to
//! each end and presses past it. A key is **owned** when its kind's row in
//! `tests/catalogue/keys.rs` lists it, or some press of it was consumed;
//! an owned key must be consumed at every press, at either end. **The
//! row, not the presses, is the enumeration** — M97/T97.4, R-k-gates-1:
//! a key counted as owned only when some press took it let a control
//! that stopped handling the key altogether own nothing, so it was never
//! judged (`DataGrid`'s PageUp and PageDown dropped left this file green).
//! "Consumed" is `Host::pump`'s answer: the catalogue's root is a
//! column, so a key no node took is a key a `ScrollView` around the
//! control would have taken. `tests/own_keys_in_scroll.rs` holds the same
//! cases inside a real `ScrollView`, by its scroll.
//!
//! Prints every owned key's count of presses consumed of presses made,
//! and the failures by kind and author id (bound 0). Setup asserted: at
//! least 15 focusable nodes judged, at least 10 owning a key, and the
//! catalogue's `Button` owning none (the positive control that a bubble is
//! visible to this gate).

mod catalogue;

use catalogue::CatApp;
use fulgurite::event::Key;
use fulgurite::widget::{Node, Widget};
use fulgurite::Event;
use fulgurite_shell::text::{FontMetrics, FontStack};
use fulgurite_shell::Host;

#[path = "../../fulgurite-shell/tests/fonts/pinned.rs"]
mod pinned;

/// Presses per run: more than any catalogue control's span (Pagination
/// has five pages; the grid, tree and lists fewer rows).
const N: usize = 12;

const PAIRS: [(Key, Key); 2] = [(Key::Home, Key::End), (Key::PageUp, Key::PageDown)];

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

    /// Press `k`; whether its down was consumed.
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

fn name(t: &T, i: usize) -> String {
    format!("{} #{}", t.h.app.ui.node(i).kind_name(), <catalogue::Ui as Widget>::SUB_TABLE[i].wid)
}

/// The page keys `node`'s kind's row lists, closed or `open`.
fn listed(t: &T, node: usize, open: bool) -> Vec<Key> {
    let kind = t.h.app.ui.node(node).kind_name();
    let r = catalogue::keys::row(kind, open).unwrap_or_else(|| panic!("no row for kind {kind:?} (open {open}) in tests/catalogue/keys.rs"));
    r.takes.iter().chain(r.holds).copied().filter(|k| PAIRS.iter().any(|(a, b)| a == k || b == k)).collect()
}

/// One node's verdict in its current state: the owned keys' counts, and
/// the presses of an owned key that bubbled.
fn judge(t: &mut T, who: &str, listed: &[Key], owned: &mut Vec<String>, bad: &mut Vec<String>) {
    for (a, b) in PAIRS {
        let mut took = [(0usize, 0usize); 2];
        let mut fell = [Vec::new(), Vec::new()];
        for (run, k) in [(0, a), (1, b), (0, a)] {
            for p in 0..N {
                let c = t.key(k);
                took[run].1 += 1;
                if c {
                    took[run].0 += 1;
                } else {
                    fell[run].push(p);
                }
            }
        }
        for (run, k) in [(0, a), (1, b)] {
            let (c, of) = took[run];
            if c > 0 || listed.contains(&k) {
                owned.push(format!("{who}: {k:?} {c}/{of}"));
                if c < of {
                    bad.push(format!("{who}: {k:?} consumed {c} of {of} presses; bubbled at the end (presses {:?})", fell[run]));
                }
            }
        }
    }
}

#[test]
fn every_focusable_control_keeps_its_navigation_keys_at_both_ends() {
    let nodes = focusable(&T::new());
    let mut owned = Vec::new();
    let mut bad = Vec::new();
    let mut opened = Vec::new();
    let mut button_owned = None;
    for &i in &nodes {
        // A fresh catalogue per node, so one control's keys leave no
        // state behind for the next.
        let mut t = T::new();
        let who = name(&t, i);
        t.focus(i);
        assert_eq!(t.h.input.focus, Some(i as u32), "setup: focus did not stay on {who}");
        let before = owned.len();
        let keys = listed(&t, i, false);
        judge(&mut t, &who, &keys, &mut owned, &mut bad);
        if who == "button #Button" {
            button_owned = Some(owned.len() - before);
        }
        // Open, where a key opens something (Enter, Space or Down, the
        // first that does), and judge the open state: its keys go to
        // whatever holds focus once it is open.
        for opener in [Key::Enter, Key::Space, Key::Down] {
            let mut t = T::new();
            t.focus(i);
            let shut = t.h.open_overlays();
            t.key(opener);
            if t.h.open_overlays() > shut {
                let who = format!("{who} (open by {opener:?}, focus {})", t.h.input.focus.map_or("none".into(), |f| name(&t, f as usize)));
                opened.push(who.clone());
                let keys = t.h.input.focus.map_or(Vec::new(), |f| listed(&t, f as usize, true));
                judge(&mut t, &who, &keys, &mut owned, &mut bad);
                break;
            }
        }
    }
    // A `Menu` has no trigger (its trigger is laid out with no box, M57/B23)
    // and opens from code; its list is then the focusable node.
    {
        let mut t = T::new();
        let shut = t.h.open_overlays();
        assert!(t.h.app.ui.menu.open(), "setup: the catalogue's Menu did not open");
        t.h.invalidate_all();
        t.pump();
        assert!(t.h.open_overlays() > shut, "setup: the Menu's list is not an open overlay");
        let fresh: Vec<usize> = focusable(&t).into_iter().filter(|k| !nodes.contains(k)).collect();
        assert_eq!(fresh.len(), 1, "setup: an open Menu should add one focusable node, its list: {fresh:?}");
        let who = format!("{} (Menu open from code)", name(&t, fresh[0]));
        t.focus(fresh[0]);
        opened.push(who.clone());
        let keys = listed(&t, fresh[0], true);
        judge(&mut t, &who, &keys, &mut owned, &mut bad);
    }
    for o in &owned {
        println!("  owned {o}");
    }
    println!(
        "focusable nodes judged {} (bound >= 15), opened {} {opened:?}, owned keys {} (bound >= 10); \
         bubbled at an end {} (bound 0)",
        nodes.len(),
        opened.len(),
        owned.len(),
        bad.len()
    );
    assert!(nodes.len() >= 15, "setup: only {} focusable nodes laid out", nodes.len());
    assert!(owned.len() >= 10, "setup: only {} owned keys -- the presses are not landing", owned.len());
    assert_eq!(button_owned, Some(0), "setup: the catalogue's Button was not judged, or consumed a navigation key");
    assert!(bad.is_empty(), "an owned navigation key bubbled at the control's end: {bad:#?}");
}
