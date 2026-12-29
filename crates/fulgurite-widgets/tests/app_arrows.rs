//! **Alt+Left and Alt+Right are the application's, from any focus** —
//! M104/T104.19 (issue #24, `docs/plan-issues-m104.md`).
//!
//! A program that answers Alt+Left and Alt+Right in `Program::on_key`, to
//! go back and forward as a browser does, got them only with nothing
//! focused: a text field moved its caret (it matched the arrow whatever
//! the modifiers), the arrow-group rule moved focus off a button, and a
//! node answering `Node::owns_arrows` kept the key from the accelerators
//! and `on_key` even when it declined it. Off macOS an arrow with Alt or
//! Super held is a shortcut, not navigation: `fulgurite::Key::to_app`.
//!
//! The issue named two widgets and the group rule; at the base this file
//! failed 29 of the catalogue's focusable kinds (106 failures), through
//! their own arrows or through the group rule. So it enumerates the
//! family instead of listing it, as
//! `boundary_keys.rs` does: **every focusable node of the catalogue**
//! (`tests/catalogue`, one field per `Node` impl), closed and — where
//! Enter, Space or Down opens an overlay — open. For each node and each of
//! Alt and Super it presses Left and Right with the modifier held and
//! asserts:
//!
//! - the key hook was handed both presses, with the modifier;
//! - focus did not move;
//! - the whole tree's paint (every command, overlays included) hashes the
//!   same before and after, so no caret, value, selection or highlight
//!   moved.
//!
//! **Positive controls**, so the gate cannot pass blind: with no modifier,
//! Right on the catalogue's `TextInput` changes the paint hash (the caret
//! moved) and does not reach the hook, and Right on its `Button` moves
//! focus. And the paint hash of a node pumped with no key at all is
//! asserted stable, so the comparison is not noise.
//!
//! Prints the nodes judged (bound >= 15), the opened states, and the
//! failures by kind and author id (bound 0). macOS keeps Alt+arrow as word
//! movement and Cmd+arrow as the field's, which this Linux-built file
//! does not judge; `Key::to_app`'s unit test in core holds the rule.

mod catalogue;

use std::cell::RefCell;

use catalogue::CatApp;
use fulgurite::event::{Key, Mods};
use fulgurite::widget::{Node, Widget};
use fulgurite::Event;
use fulgurite_shell::program::KeyOutcome;
use fulgurite_shell::text::{FontMetrics, FontStack};
use fulgurite_shell::Host;

#[path = "../../fulgurite-shell/tests/fonts/pinned.rs"]
mod pinned;

thread_local! {
    /// Every key the hook was handed, in order.
    ///
    /// The initializer is `const` already; clippy on `aarch64-linux-android`
    /// reads the macro's expansion and asks for it anyway (`just
    /// mobile-clippy`), so the lint is allowed here, as in `font_heap.rs`.
    #[allow(clippy::missing_const_for_thread_local)]
    static HEARD: RefCell<Vec<(Key, Mods)>> = const { RefCell::new(Vec::new()) };
}

fn hook(_: &mut <CatApp as fulgurite::event::App>::State, key: Key, mods: Mods) -> KeyOutcome {
    HEARD.with(|h| h.borrow_mut().push((key, mods)));
    KeyOutcome::Handled
}

fn heard() -> Vec<(Key, Mods)> {
    HEARD.with(|h| std::mem::take(&mut *h.borrow_mut()))
}

struct T {
    h: Host<CatApp>,
    m: FontMetrics,
}

impl T {
    fn new() -> T {
        let font = FontStack::from_bytes(pinned::bytes(), None).expect("the pinned face parses");
        let mut t = T { h: Host::new(CatApp { ui: catalogue::build() }, 800, 4000), m: FontMetrics::new(font) };
        t.h.set_on_key(hook);
        t.pump();
        heard();
        t
    }

    fn pump(&mut self) -> bool {
        self.h.pump_with(&mut self.m)
    }

    fn key(&mut self, k: Key) {
        self.h.post(Event::Key { key: k, down: true });
        self.pump();
        self.h.post(Event::Key { key: k, down: false });
        self.pump();
    }

    fn mods(&mut self, m: Mods) {
        self.h.post(Event::Modifiers(m));
        self.pump();
    }

    /// Focus node `i`, and publish it: focus written to `input` reaches
    /// the node states only with the next event the pass handles
    /// (`pass::publish_focus`), so an empty modifier change settles it,
    /// or the first input judged would show the focus arriving.
    fn focus(&mut self, i: usize) {
        self.h.input.focus = Some(i as u32);
        self.h.invalidate_all();
        self.pump();
        self.mods(Mods::NONE);
    }

    /// The whole tree's paint, overlays included, as one hash.
    fn paint_hash(&self) -> u64 {
        let mut dl = fulgurite::DisplayList::new();
        let mut ov = fulgurite::overlay::Overlays::<8>::default();
        {
            let mut d = fulgurite::overlay::Deferring::new(&mut dl, &mut ov);
            self.h.app.ui.node(0).paint(&self.h.states, 0, &mut d);
        }
        let mut h = dl.hash_from(0);
        use fulgurite::overlay::OverlaySink;
        for k in 0..ov.len() {
            if let Some((n, s, i)) = fulgurite::pass::overlay_node(&self.h.app.ui, &self.h.states, ov.entry(k)) {
                let mut o = fulgurite::DisplayList::new();
                n.paint(s, i, &mut o);
                h = h.rotate_left(7) ^ o.hash_from(0);
            }
        }
        h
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

fn idx(wid: &str) -> usize {
    fulgurite::style::index_of_wid(<catalogue::Ui as Widget>::SUB_TABLE, wid).unwrap_or_else(|| panic!("#{wid}"))
}

/// Alt (then Super) with Left and Right, on whatever `t` has focused.
fn judge(t: &mut T, who: &str, bad: &mut Vec<String>) {
    for m in [Mods::ALT, Mods::META] {
        let (focus, paint) = (t.h.input.focus, t.paint_hash());
        heard();
        t.mods(m);
        t.key(Key::Left);
        t.key(Key::Right);
        t.mods(Mods::NONE);
        let got = heard();
        let want = vec![(Key::Left, m), (Key::Right, m)];
        if got != want {
            bad.push(format!("{who}, {m:?}: the hook heard {got:?}, want {want:?}"));
        }
        if t.h.input.focus != focus {
            bad.push(format!(
                "{who}, {m:?}: focus moved to {}",
                t.h.input.focus.map_or("none".into(), |f| name(t, f as usize))
            ));
        }
        if t.paint_hash() != paint {
            bad.push(format!("{who}, {m:?}: the tree's paint changed (the widget acted on the arrow)"));
        }
    }
}

#[test]
fn alt_and_super_arrows_reach_the_program_from_every_focusable_control() {
    // The controls, first: that the gate can see an arrow land.
    {
        let mut t = T::new();
        let field = idx("TextInput");
        t.focus(field);
        let before = t.paint_hash();
        t.pump();
        assert_eq!(t.paint_hash(), before, "setup: the paint hash moved with no input at all");
        t.key(Key::Home);
        let home = t.paint_hash();
        heard();
        t.key(Key::Right);
        assert_ne!(t.paint_hash(), home, "setup: a plain Right in the TextInput moved no caret the hash can see");
        assert!(heard().is_empty(), "setup: a plain Right in a field reached the key hook");
        let mut t = T::new();
        let b = idx("Button");
        t.focus(b);
        t.key(Key::Right);
        assert_ne!(t.h.input.focus, Some(b as u32), "setup: a plain Right on the Button did not move focus through its group");
    }

    let nodes = focusable(&T::new());
    let mut bad = Vec::new();
    let mut opened = Vec::new();
    for &i in &nodes {
        let mut t = T::new();
        let who = name(&t, i);
        t.focus(i);
        assert_eq!(t.h.input.focus, Some(i as u32), "setup: focus did not stay on {who}");
        judge(&mut t, &who, &mut bad);
        for opener in [Key::Enter, Key::Space, Key::Down] {
            let mut t = T::new();
            t.focus(i);
            let shut = t.h.open_overlays();
            t.key(opener);
            heard();
            if t.h.open_overlays() > shut {
                let who = format!(
                    "{who} (open by {opener:?}, focus {})",
                    t.h.input.focus.map_or("none".into(), |f| name(&t, f as usize))
                );
                opened.push(who.clone());
                judge(&mut t, &who, &mut bad);
                break;
            }
        }
    }
    for b in &bad {
        println!("  {b}");
    }
    println!(
        "focusable nodes judged {} (bound >= 15), opened {} {opened:?}; failures {} (bound 0)",
        nodes.len(),
        opened.len(),
        bad.len()
    );
    assert!(nodes.len() >= 15, "setup: only {} focusable nodes laid out", nodes.len());
    assert!(!opened.is_empty(), "setup: no control opened, so no open state was judged");
    assert!(bad.is_empty(), "{} Alt/Super arrow presses did not reach the program untouched", bad.len());
}
