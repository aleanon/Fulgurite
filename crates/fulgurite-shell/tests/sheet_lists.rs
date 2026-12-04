//! **Every sheet in the repository fits the cascade's lists** — M96/T96.13
//! (`docs/plan-review-fixes-c2108d4e.md`, R-j-style-3).
//!
//! The cascade keeps two fixed-size lists on the stack so a node can skip
//! rules it cannot meet: the rules needing no id that follow the sheet's
//! first id rule (`LOW_RULES`, 32), and the state rules `restyle_states`
//! asks about (`STATE_RULES`, 32). A sheet past either still styles
//! correctly and pays more for every node. R5 found the reference
//! application past the first: until T96.13 the list began at rule 0, so
//! `showcase.lss`'s 76 no-id rules overflowed it and every node walked all
//! 54 id rules (`docs/results-frame-cost.md`, "The showcase's real
//! sheet"). The family is enumerated, not listed: **every `.lss` file in
//! the repository**, every `@sheet` block of each, counted by
//! `fulgurite::style::cascade_lists`, the cascade's own walk. A planted
//! sheet past both lists is the positive control that the count can see an
//! overflow at all.

use fulgurite::style::{cascade_lists, Complex, Patch, Rule, Selector, Simple, StateSet, Step, Stylesheet};

fn lss_files(dir: &std::path::Path, out: &mut Vec<std::path::PathBuf>) {
    for e in std::fs::read_dir(dir).expect("a readable directory") {
        let p = e.expect("an entry").path();
        let name = p.file_name().and_then(|n| n.to_str()).unwrap_or("");
        if p.is_dir() {
            if !matches!(name, "target" | ".git" | "node_modules") {
                lss_files(&p, out);
            }
        } else if name.ends_with(".lss") {
            out.push(p);
        }
    }
}

fn over(sheet: Stylesheet) -> Vec<String> {
    let [(low, low_cap), (st, st_cap)] = cascade_lists(sheet);
    let mut v = Vec::new();
    if low > low_cap {
        v.push(format!("{low} no-id rules after the first id rule (LOW_RULES {low_cap})"));
    }
    if st > st_cap {
        v.push(format!("{st} state rules (STATE_RULES {st_cap})"));
    }
    v
}

#[test]
fn every_sheet_in_the_repository_fits_the_cascade_lists() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut files = Vec::new();
    lss_files(&root, &mut files);
    files.sort();
    let (mut sheets, mut bad, mut showcase) = (0, Vec::new(), None);
    for f in &files {
        let src = std::fs::read_to_string(f).expect("a readable sheet");
        // Refusal fixtures (`tests/ui-lss/fail_*`) lower to nothing.
        let Ok(lowered) = fulgurite_lss::compile(&src) else { continue };
        let blocks = std::iter::once(None).chain(lowered.blocks.iter().map(|b| Some(b.name.as_str())));
        for b in blocks {
            let rules = fulgurite_shell::lss::load_str(&f.display().to_string(), &src, b).expect("a sheet that compiled loads");
            let rules: &'static mut [Rule] = Box::leak(rules.into_boxed_slice());
            let n = rules.len();
            let sheet = Stylesheet::sort(rules);
            let lists = cascade_lists(sheet);
            let name = format!("{}{}", f.strip_prefix(&root).unwrap_or(f).display(), b.map(|b| format!(" @sheet {b}")).unwrap_or_default());
            println!("{name}: {n} rules, lists {lists:?}");
            if f.ends_with("examples/showcase/showcase.lss") && b.is_none() {
                showcase = Some(n);
            }
            sheets += 1;
            bad.extend(over(sheet).into_iter().map(|o| format!("{name}: {o}")));
        }
    }
    // The planted member: an `Id` rule, then 33 `#x kN:hovered` rules,
    // each needing no id of its subject (an ancestor's does not count),
    // sorting after the id rule, and naming a state.
    let leak = |s: String| -> &'static str { Box::leak(s.into_boxed_str()) };
    const UNDER_X: &[Step] = &[Step::descendant(&[Simple::Id("x")])];
    let mut planted = vec![Rule::new(Selector::Id("x"), Patch::new().radius(1.0))];
    for k in 0..33 {
        let c: &'static Complex = Box::leak(Box::new(Complex::new(
            Box::leak(vec![Simple::Kind(leak(format!("k{k}"))), Simple::State(StateSet::HOVERED)].into_boxed_slice()),
            UNDER_X,
        )));
        planted.push(Rule::new(Selector::Complex(c), Patch::new().radius(2.0)));
    }
    let planted = Stylesheet::sort(Box::leak(planted.into_boxed_slice()));
    let caught = over(planted);
    println!("{} files, {sheets} sheets; the planted sheet: {caught:?}; over: {bad:?} (bound none)", files.len());
    assert_eq!(showcase, Some(130), "setup: showcase.lss was not read as its 130 rules");
    assert!(sheets >= 8, "setup: only {sheets} sheets found");
    assert_eq!(caught.len(), 2, "setup: the planted sheet past both lists was not caught by both: {caught:?}");
    assert!(bad.is_empty(), "a sheet in the repository is past a cascade list: {bad:#?}");
}
