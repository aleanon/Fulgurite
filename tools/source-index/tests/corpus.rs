//! **Every scan is held to one spelling corpus** — M100/T100.11
//! (`docs/plan-review-fixes-fc924cb5.md`, Q2, rule 24).
//!
//! R7 found every structural scan passing a member spelled another way, and
//! R9 found the same loop moved from regexes to `syn` filters: `case_fold`
//! read method calls only (R-o-gates-1), `frame_take` missed a reassignment
//! and a UFCS drain (R-o-gates-2), two scans read `cfg(not(test))` as test
//! code (R-o-gates-3), `line_breaks` read no byte literal (R-o-gates-4), and
//! `cache_bounds` skipped a field not at the start of its own line
//! (R-o-gpu-6). Widening a scan by one spelling at a time does not converge,
//! so a spelling is added **here**, once, and every scan that reads its
//! role is held to it.
//!
//! The corpus is `tests/fixtures/spellings/corpus/<role>/<spelling>.<kind>.rs.tmpl`:
//! templates for five roles (a call of a target function, a take of a
//! target buffer, a literal holding a target character, a code region, a
//! field declaration), each in every spelling R7 and R9 found. A template
//! says how many sites it holds (`// expect: N`: a region under a test-only
//! `cfg` holds none). For every scan that reads a role
//! (`fulgurite_source_index::scans::all`), each template of that role is
//! **instantiated with the scan's own targets** (its fold list, its dispatch
//! entries, its buffer types, the line-break predicate's characters, read
//! from the workspace), written under the directory the scan reads in a
//! scratch tree, and the scan's own site logic is run on it. Per (scan,
//! member) the count must be exact for every target, or the scan's test
//! file must name the member in a line `// cannot-see: <role>.<spelling>`
//! (both directions: a `cannot-see` for a member the scan does classify is
//! refused, as is one naming no member), or the member must be in [`KNOWN`]
//! with the finding that fixes it (refused once it classifies).
//!
//! And the scan list is held to the source: the modules under
//! `src/scans/` are the scans, every one is in `scans::all()`, every one has
//! a test file that calls its entry, and every file under `tests/` but
//! [`NOT_SCANS`] calls one.
//!
//! **What it cannot see**: a spelling nobody has added. A new one goes in
//! the corpus, never into one scan (AGENT.md, the structural scans).

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use fulgurite_source_index::scans::{self, Role, Target};
use fulgurite_source_index::{workspace_root, Index};

/// The files under `tests/` that are not scans.
const NOT_SCANS: &[&str] = &["index.rs", "corpus.rs"];

/// Members a scan misses today, each with the finding whose fix turns it
/// green; an entry that classifies is refused, so the list empties as they
/// land (T100.12–T100.16).
const KNOWN: &[(&str, &str, &str)] = &[
    ("cache_bounds", "field.attr_same_line", "R-o-gpu-6"),
    ("cache_bounds", "field.one_line", "R-o-gpu-6"),
    ("cache_bounds", "field.pub_in_path", "R-o-gpu-6"),
    ("cache_bounds", "field.tuple", "R-o-gpu-6"),
    ("case_fold", "call.fn_ref", "R-o-gates-1"),
    ("case_fold", "call.path", "R-o-gates-1"),
    ("case_fold", "call.trait_qualified", "R-o-gates-1"),
    ("case_fold", "call.type_qualified", "R-o-gates-1"),
    ("diagnostic_lines", "region.cfg_any_test", "R-o-gates-3"),
    ("diagnostic_lines", "region.cfg_not_test", "R-o-gates-3"),
    ("diagnostic_lines", "region.out_of_line_mod", "R-o-gates-3"),
    ("frame_take", "take.drain_collect_path", "R-o-gates-2"),
    ("frame_take", "take.reassign", "R-o-gates-2"),
    ("line_breaks", "literal.byte", "R-o-gates-4"),
    ("line_breaks", "literal.byte_string", "R-o-gates-4"),
    ("line_breaks", "region.cfg_any_test", "R-o-gates-3"),
    ("line_breaks", "region.cfg_not_test", "R-o-gates-3"),
    ("line_breaks", "region.feature_test_hooks", "R-o-gates-3"),
    ("line_breaks", "region.out_of_line_mod", "R-o-gates-3"),
    ("line_breaks", "region.test_attr", "R-o-gates-3"),
    ("overlay_readers", "field.type_alias", "R-o-close-2"),
];

const ROLES: [Role; 5] = [Role::Call, Role::Take, Role::Literal, Role::Region, Role::Field];

struct Template {
    member: String,
    kind: String,
    expect: usize,
    access: Option<String>,
    /// `(file name, text)`; the first is `lib.rs`.
    files: Vec<(String, String)>,
}

fn corpus_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/spellings/corpus")
}

fn templates(role: Role) -> Vec<Template> {
    let dir = corpus_dir().join(role.name());
    let mut names: Vec<PathBuf> = std::fs::read_dir(&dir).unwrap_or_else(|e| panic!("{}: {e}", dir.display())).flatten().map(|e| e.path()).collect();
    names.sort();
    let mut out = Vec::new();
    for p in names {
        let fname = p.file_name().unwrap().to_string_lossy().to_string();
        let stem = fname.strip_suffix(".rs.tmpl").unwrap_or_else(|| panic!("corpus: {fname} is not a `<spelling>.<kind>.rs.tmpl`"));
        let (spelling, kind) = stem.split_once('.').unwrap_or_else(|| panic!("corpus: {fname} names no kind"));
        let text = std::fs::read_to_string(&p).unwrap();
        let (mut expect, mut access) = (None, None);
        let mut files = vec![("lib.rs".to_string(), String::new())];
        for l in text.lines() {
            if let Some(v) = l.strip_prefix("// expect: ") {
                expect = Some(v.trim().parse().expect("expect: a count"));
            } else if let Some(v) = l.strip_prefix("// access: ") {
                access = Some(v.trim().to_string());
            } else if let Some(v) = l.strip_prefix("// file: ") {
                files.push((v.trim().to_string(), String::new()));
            } else {
                let last = files.last_mut().unwrap();
                last.1.push_str(l);
                last.1.push('\n');
            }
        }
        out.push(Template {
            member: format!("{}.{spelling}", role.name()),
            kind: kind.to_string(),
            expect: expect.unwrap_or_else(|| panic!("corpus: {fname} has no `// expect:` line")),
            access,
            files,
        });
    }
    out
}

fn substitute(text: &str, subs: &[(&str, String)]) -> String {
    let mut subs: Vec<&(&str, String)> = subs.iter().collect();
    subs.sort_by_key(|(k, _)| std::cmp::Reverse(k.len()));
    let mut t = text.to_string();
    for (k, v) in subs {
        t = t.replace(k, v);
    }
    t
}

/// The `// cannot-see:` members a scan's test file names.
fn cannot_see(name: &str) -> BTreeSet<String> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("tests/{name}.rs"));
    std::fs::read_to_string(&path)
        .unwrap_or_default()
        .lines()
        .filter_map(|l| l.trim().strip_prefix("// cannot-see:").map(|m| m.split_whitespace().next().unwrap_or("").to_string()))
        .collect()
}

#[test]
fn every_scan_classifies_every_spelling_of_the_roles_it_reads() {
    let ws = workspace_root();
    let scratch = Path::new(env!("CARGO_TARGET_TMPDIR")).join("corpus");
    let _ = std::fs::remove_dir_all(&scratch);
    let all = scans::all();
    let mut bad = Vec::new();
    let mut known_hit = BTreeSet::new();
    let (mut runs, mut members) = (0, 0);
    for scan in &all {
        let Some(sites) = scan.sites else { continue };
        let targets = (scan.targets)(&ws);
        let unseen = cannot_see(scan.name);
        let mut read = BTreeSet::new();
        for role in scan.roles {
            for t in templates(*role) {
                let fits: Vec<Option<&Target>> = if *role == Role::Region {
                    vec![None]
                } else {
                    targets.iter().filter(|g| g.kinds.contains(&t.kind.as_str())).map(Some).collect()
                };
                if fits.is_empty() {
                    continue;
                }
                read.insert(t.member.clone());
                let mut counts = Vec::new();
                for (k, target) in fits.iter().enumerate() {
                    let root = scratch.join(scan.name).join(&t.member).join(format!("{}-{k}", t.kind));
                    let dir = root.join(scan.dir);
                    std::fs::create_dir_all(&dir).unwrap();
                    let mut subs: Vec<(&str, String)> = target.map(|g| g.subs.clone()).unwrap_or_default();
                    subs.push(("__SITE__", scan.site.to_string()));
                    for (n, (file, text)) in t.files.iter().enumerate() {
                        let mut text = substitute(text, &subs);
                        if *role == Role::Field && n == 0 && !scan.field_use.is_empty() {
                            let access = substitute(t.access.as_deref().unwrap_or("__NAME__"), &subs);
                            text.push('\n');
                            text.push_str(&substitute(&scan.field_use.replace("__ACCESS__", &access), &subs));
                            text.push('\n');
                        }
                        std::fs::write(dir.join(file), text).unwrap();
                    }
                    let given: Vec<Target> = match target {
                        Some(g) => vec![(*g).clone()],
                        None => targets.clone(),
                    };
                    let found = sites(&root, &[scan.dir], &given);
                    runs += 1;
                    let what = target.map_or_else(|| "-".to_string(), |g| g.name.clone());
                    counts.push((what, found.len()));
                }
                members += 1;
                let ok = counts.iter().all(|(_, n)| *n == t.expect);
                let shown: Vec<String> = counts.iter().map(|(w, n)| format!("{w}={n}")).collect();
                let known = KNOWN.iter().find(|(s, m, _)| *s == scan.name && *m == t.member);
                let says = unseen.contains(&t.member);
                let verdict = match (ok, says, known) {
                    (true, false, None) => "classified".to_string(),
                    (true, true, _) => {
                        bad.push(format!("{}: `// cannot-see: {}` names a member the scan classifies ({}); drop the line", scan.name, t.member, shown.join(" ")));
                        "classified, and said unseen".into()
                    }
                    (true, false, Some((_, _, f))) => {
                        bad.push(format!("{}: KNOWN lists {} for {f}, and the scan classifies it now; drop the entry", scan.name, t.member));
                        "classified, and listed KNOWN".into()
                    }
                    (false, true, _) => "cannot see (said)".into(),
                    (false, false, Some((_, _, f))) => {
                        known_hit.insert((scan.name, t.member.clone()));
                        format!("misses it (KNOWN, {f})")
                    }
                    (false, false, None) => {
                        bad.push(format!(
                            "red: {} misses {} (want {} site(s) per target, read {}): classify it, or name it `// cannot-see: {}` in tests/{}.rs's header",
                            scan.name,
                            t.member,
                            t.expect,
                            shown.join(" "),
                            t.member,
                            scan.name
                        ));
                        "MISSES IT".into()
                    }
                };
                println!("corpus: {} {} [{}] want {}: {} -- {verdict}", scan.name, t.member, t.kind, t.expect, shown.join(" "));
            }
        }
        for m in &unseen {
            if !read.contains(m) {
                bad.push(format!("{}: `// cannot-see: {m}` names no corpus member of a role the scan reads", scan.name));
            }
        }
    }
    for (s, m, f) in KNOWN {
        if !known_hit.contains(&(*s, m.to_string())) && !bad.iter().any(|b| b.contains(m) && b.contains(s)) {
            bad.push(format!("KNOWN lists {s} {m} ({f}), and no such member was run"));
        }
    }
    let by_role: BTreeMap<&str, usize> = ROLES.iter().map(|r| (r.name(), templates(*r).len())).collect();
    println!("corpus: {members} (scan, member) pairs, {runs} instantiations; spellings by role {by_role:?}; KNOWN {}", KNOWN.len());
    assert!(members >= 40 && runs >= 100, "setup: {members} members, {runs} runs -- the corpus is blind");
    assert!(bad.is_empty(), "{} refused:\n{}", bad.len(), bad.join("\n"));
}

#[test]
fn the_scans_are_the_modules_and_every_test_file_calls_one() {
    let here = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut modules: BTreeSet<String> = std::fs::read_dir(here.join("src/scans"))
        .unwrap()
        .flatten()
        .filter_map(|e| e.file_name().to_string_lossy().strip_suffix(".rs").map(str::to_owned))
        .collect();
    modules.remove("mod");
    let listed: BTreeSet<String> = scans::all().iter().map(|s| s.name.to_string()).collect();
    let mut bad = Vec::new();
    for m in modules.symmetric_difference(&listed) {
        bad.push(format!("`{m}` is a module under src/scans or in scans::all(), and not both"));
    }
    let tests = Index::of_dirs(here, &["tests"]);
    let mut called: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for c in tests.calls() {
        if let Some(k) = c.path.iter().position(|s| s == "scans") {
            if let Some(m) = c.path.get(k + 1) {
                called.entry(c.file.clone()).or_default().insert(m.clone());
            }
        }
    }
    let mut files = 0;
    for f in &tests.files {
        if f.path.contains("/fixtures/") {
            continue;
        }
        files += 1;
        let name = f.path.rsplit('/').next().unwrap_or(&f.path);
        if NOT_SCANS.contains(&name) {
            continue;
        }
        let stem = name.trim_end_matches(".rs");
        match called.get(&f.path) {
            Some(ms) if ms.contains(stem) => {}
            Some(ms) => bad.push(format!("tests/{name} calls {ms:?}, not its own scan `scans::{stem}`")),
            None => bad.push(format!("tests/{name} calls no scan entry: a scan's logic is the library's (src/scans/), or the file is listed in NOT_SCANS")),
        }
    }
    for m in &listed {
        if !tests.files.iter().any(|f| f.path == format!("tests/{m}.rs")) {
            bad.push(format!("scan `{m}` has no tests/{m}.rs"));
        }
    }
    println!("scans: {} modules, {} listed, {files} test files ({} not scans)", modules.len(), listed.len(), NOT_SCANS.len());
    assert!(modules.len() >= 17, "setup: {} modules under src/scans", modules.len());
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}
