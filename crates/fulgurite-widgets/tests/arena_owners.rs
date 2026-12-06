//! M97/T97.14 (`docs/plan-review-fixes-a24949d4.md`, R-k-core-style-lss-5):
//! **every arena owner shows its template whether it holds rows or not.**
//!
//! The sheet lint (`lint_sheet_deep`, W1010) and the arena cascade reach a
//! row template only through `Node::arena_count` and `Node::arena_mut`. An
//! owner that answers either from what it holds hides its template while it
//! is empty, which is when a list usually starts (R-j-style-2, M96/T96.14:
//! `List::arena_mut` began `items.first()?`). M96's guard was a scan of one
//! spelling, and `arena_count` was not judged at all.
//!
//! So the family is enumerated from the source, not listed: every type with
//! a `fn arena_mut` body under `crates/*/src` must have a row in `OWNERS`,
//! which the parsed source index holds (`tools/source-index/tests/
//! arena_owners.rs`, `just scans`, M98/T98.8: this file's own line scan
//! missed a qualified `Node for` header, R-m-core-style-lss-1), and each
//! row builds its owner **empty and filled** and requires the two
//! to agree on what an outside walk sees: per node, its `arena_count`, and
//! per arena, the template's kinds; and the lint's findings for a sheet of
//! one rule per template kind. The filled leg is the setup check that the
//! template is reached at all. `Dyn` always holds its one island, so it has
//! no empty form, and its row builds it once.
//!
//! With every owner found, this sweep is the rule: the spelling scan that
//! stood beside it (`check_arena_mut.sh`, M97 Q9) retired in M98/T98.8,
//! and its plants are edits to real owners that this sweep refuses.

extern crate alloc;

use fulgurite::hatch::{Dyn, List};
use fulgurite::repeat::{noop_bind, Repeat};
use fulgurite::style::{lint_sheet_deep, Stylesheet};
use fulgurite::{Color, Patch, Rule, Selector, Widget};
use fulgurite_widgets::menu::ContextMenu;
use fulgurite_widgets::ops::Fixed;
use fulgurite_widgets::DataGrid;
use fulgurite_widgets::select::Select;
use fulgurite_widgets::Label;

/// What an outside walk sees of a tree's arenas: per node with any,
/// `(node, arena_count, [template kinds per arena])`.
type Seen = Vec<(usize, usize, Vec<Option<Vec<&'static str>>>)>;

fn seen<W: Widget>(w: &mut W) -> Seen {
    let mut out = Seen::new();
    for i in 0..W::SUB_TABLE.len() {
        let n = w.node_mut(i);
        let c = n.arena_count();
        // One past the count too: an owner that hides its template behind a
        // zero count but still answers `arena_mut(0)` is reported as such.
        let arenas: Vec<_> =
            (0..c.max(1)).map(|a| n.arena_mut(a).map(|m| m.seeds.iter().map(|s| s.kind).collect())).collect();
        if c > 0 || arenas.iter().any(Option::is_some) {
            out.push((i, c, arenas));
        }
    }
    out
}

/// The lint's findings for one rule per kind in `kinds`.
fn lint<W: Widget>(w: &mut W, kinds: &[&'static str]) -> Vec<String> {
    let rules: Vec<Rule> =
        kinds.iter().map(|k| Rule::new(Selector::Kind(k), Patch::new().color(Color(1, 2, 3, 255)))).collect();
    let rules: &'static [Rule] = Box::leak(rules.into_boxed_slice());
    let mut out = Vec::new();
    lint_sheet_deep(w, Stylesheet::new(rules), &mut |f| out.push(format!("{f:?}")));
    out
}

/// `(seen, findings)` for a built owner, with the sheet written from the
/// filled build's template kinds.
fn probe<W: Widget>(mut w: W, kinds: &[&'static str]) -> (Seen, Vec<String>) {
    let s = seen(&mut w);
    (s, lint(&mut w, kinds))
}

fn kinds_of(s: &Seen) -> Vec<&'static str> {
    let mut k: Vec<_> = s.iter().flat_map(|(_, _, a)| a.iter().flatten().flatten().copied()).collect();
    k.sort();
    k.dedup();
    k
}

type Build<W> = fn(bool) -> W;

/// Builds an owner empty (`false`) or filled (`true`), and reports both.
fn case<W: Widget>(build: Build<W>) -> [(Seen, Vec<String>); 2] {
    let kinds = kinds_of(&seen(&mut build(true)));
    [probe(build(false), &kinds), probe(build(true), &kinds)]
}

fn repeat(full: bool) -> Repeat<Fixed, ()> {
    Repeat::new(full as usize, 10.0, noop_bind)
}

/// Every arena owner, by the type name its `impl Node for` names.
#[allow(clippy::type_complexity)]
const OWNERS: &[(&str, fn() -> [(Seen, Vec<String>); 2])] = &[
    ("List", || case(|full| List::new(if full { vec![Fixed::default()] } else { Vec::new() }))),
    ("Repeat", || case(repeat)),
    ("Dyn", || {
        let one = || -> (Seen, Vec<String>) {
            let kinds = kinds_of(&seen(&mut Dyn::<()>::new(Fixed::default())));
            probe(Dyn::<()>::new(Fixed::default()), &kinds)
        };
        [one(), one()]
    }),
    ("Select", || case(|full| Select::<(), ()>::new(full as usize, 20.0, noop_bind))),
    ("ContextMenu", || case(|full| ContextMenu::new(repeat(full), &[]))),
    ("DataGrid", || case(|full| DataGrid::<Label<String>, (), 2>::new(["A", "B"], full as usize, 20.0, noop_bind))),
];

#[test]
fn every_arena_owner_shows_its_template_empty_or_filled() {
    let listed: Vec<&str> = OWNERS.iter().map(|(n, _)| *n).collect();
    println!("arena owners in the sweep: {listed:?}");

    let mut bad = Vec::new();
    for (name, run) in OWNERS {
        let [(empty_seen, empty_lint), (full_seen, full_lint)] = run();
        println!("{name}: empty {empty_seen:?} lint {empty_lint:?}; filled {full_seen:?} lint {full_lint:?}");
        assert!(
            full_seen.iter().any(|(_, c, a)| *c > 0 && a.iter().all(Option::is_some)),
            "setup: a filled `{name}` shows no template"
        );
        if empty_seen != full_seen {
            bad.push(format!("an empty `{name}` answers its arenas differently: {empty_seen:?} against {full_seen:?}"));
        }
        if empty_lint != full_lint {
            bad.push(format!("an empty `{name}` changes the lint's findings: {empty_lint:?} against {full_lint:?}"));
        }
    }
    assert!(bad.is_empty(), "{bad:#?}");
}
