//! **The cascade as it was before M62/T62.5, frozen** — one pass per
//! specificity level, from `crates/fulgurite/src/style.rs` at `8a5a588e`
//! (M92/T92.63's loop), copied here so the new loop has something
//! independent to agree with (`docs/lss-selectors-decision.md` §1.4).
//!
//! T62.5 made the order a property of the sheet: a sheet is sorted by
//! specificity, stably, and the cascade walks it once per node. For a
//! sheet of simple selectors that must give exactly what this loop gives
//! for the same rules in any order, since this loop's order *is* a stable
//! sort by level. [`assert_same_as_tiers`] holds a sheet to that.
//!
//! **What it shares with the new loop, and what not.** Its matcher, its
//! levels, its skips and its lists are its own, written out below. It
//! calls the core only for a seed's defaults (`Seed::style`) and to apply
//! one patch (`Patch::apply_to`), which are not what T62.5 changed. It
//! takes simple selectors only, and a sheet with no rule the cascade
//! repairs (it has no copy of the repair, which is private).
//!
//! Included by `#[path]` from each crate whose sheets it checks, so that
//! there is one copy.
#![allow(dead_code)]

use fulgurite::desc::NodeDesc;
use fulgurite::style::{Palette, Rule, Seed, Selector, Style, Stylesheet};

fn level(sel: &Selector) -> u8 {
    match sel {
        Selector::Id(_) => 3,
        Selector::Class(_) => 2,
        Selector::Kind(_) => 1,
        Selector::Any => 0,
        Selector::Complex(_) => panic!("the frozen tier loop takes simple selectors only"),
    }
}

fn tier_matches(sel: &Selector, d: &NodeDesc, kind: &str) -> bool {
    match sel {
        Selector::Any => true,
        Selector::Kind(k) => kind == *k,
        Selector::Id(id) => d.wid == *id,
        Selector::Class(c) => d.classes.contains(c),
        Selector::Complex(_) => unreachable!(),
    }
}

const LOW_RULES: usize = 32;

/// HEAD's `cascade_range` over the whole table, `sheet` in any order.
pub fn tier_cascade(table: &[NodeDesc], seeds: &[Seed], sheet: &[Rule], palette: &Palette, out: &mut [Style]) {
    let mut levels = 0u8;
    let mut empty_id = false;
    let mut low = [0u16; LOW_RULES];
    let mut n_low = 0usize;
    for (k, r) in sheet.iter().enumerate() {
        assert!(!r.patch.needs_repair(), "the frozen tier loop has no repair: rule {k} needs one");
        levels |= 1 << level(&r.selector);
        empty_id |= matches!(r.selector, Selector::Id(""));
        if level(&r.selector) < 3 {
            if n_low < LOW_RULES {
                low[n_low] = k as u16;
            }
            n_low += 1;
        }
    }
    let listed = n_low <= LOW_RULES;
    for (i, d) in table.iter().enumerate() {
        let mut s = seeds[i].style(palette);
        let kind = seeds[i].kind;
        let mut here = levels;
        if d.wid.is_empty() && !empty_id {
            here &= !(1 << 3);
        }
        if d.classes.is_empty() {
            here &= !(1 << 2);
        }
        for spec in 0..=3u8 {
            if here & (1 << spec) == 0 {
                continue;
            }
            if spec < 3 && listed {
                for &k in &low[..n_low] {
                    let r = &sheet[k as usize];
                    if level(&r.selector) == spec && tier_matches(&r.selector, d, kind) {
                        r.patch.apply_to(&mut s, palette);
                    }
                }
                continue;
            }
            for r in sheet {
                if level(&r.selector) == spec && tier_matches(&r.selector, d, kind) {
                    r.patch.apply_to(&mut s, palette);
                }
            }
        }
        out[i] = s;
    }
}

/// `sheet` (any order, simple selectors) styles `table` identically under
/// the frozen tier loop and under the core's cascade of the same sheet
/// sorted, as a host sorts it. Returns how many (node, field-changing
/// rule) matches the sheet made, so a caller can assert its setup is not
/// a sheet that matches nothing.
pub fn assert_same_as_tiers(what: &str, table: &[NodeDesc], seeds: &[Seed], sheet: &[Rule], palette: &Palette) -> usize {
    let mut old = vec![Style::default(); table.len()];
    tier_cascade(table, seeds, sheet, palette, &mut old);
    let mut sorted = sheet.to_vec();
    let mut new = vec![Style::default(); table.len()];
    fulgurite::style::cascade_with(table, seeds, Stylesheet::sort(&mut sorted), palette, &fulgurite::style::Interaction::NONE, &mut new);
    let moved = sheet.iter().filter(|r| r.selector != Selector::Any).count();
    let mut defaults = vec![Style::default(); table.len()];
    fulgurite::style::cascade_with(table, seeds, Stylesheet::EMPTY, palette, &fulgurite::style::Interaction::NONE, &mut defaults);
    let styled = (0..table.len()).filter(|&i| old[i] != defaults[i]).count();
    let reordered = sorted.iter().zip(sheet).filter(|(a, b)| a != b).count();
    println!(
        "{what}: {} rules ({moved} not `*`, {reordered} moved by the sort), {} nodes, {styled} styled off their defaults",
        sheet.len(),
        table.len()
    );
    for i in 0..table.len() {
        assert_eq!(
            new[i], old[i],
            "{what}: node {i} (`{}`) styles differently under the sorted single walk than under the tier loop",
            table[i].wid
        );
    }
    styled
}
