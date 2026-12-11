//! **Every structural scan's site logic, one module per scan** —
//! M100/T100.11 (`docs/plan-review-fixes-fc924cb5.md`, Q2, rule 24).
//!
//! Each `tests/<name>.rs` keeps its header (what the scan holds, and the
//! `// cannot-see: <role>.<spelling>` lines naming what it cannot) and calls
//! its module here. A scan that reads one of the corpus's roles ([`Role`])
//! also answers [`Scan::sites`]: the same site logic its test judges, run on
//! a root, its directories and its targets, so `tests/corpus.rs` can hold it
//! to every spelling in `tests/fixtures/spellings/corpus/`. One
//! computation: the workspace check calls the same `sites` the corpus does.

use std::path::Path;

pub mod arena_owners;
pub mod cache_bounds;
pub mod caret_spans;
pub mod coverage_consumers;
pub mod case_fold;
pub mod catalogue_rows;
pub mod containers;
pub mod diagnostic_lines;
pub mod dispatch_answers;
pub mod frame_take;
pub mod harness_claims;
pub mod hostile_hooks;
pub mod ident_from_string;
pub mod line_breaks;
pub mod lss_setters;
pub mod methods;
pub mod overlay_readers;
pub mod pointer_cancel;
pub mod redraw_reasons;
pub mod retired_claims;
pub mod stack_series;

/// What a corpus template spells, and what a scan reads.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Role {
    /// A call of a target function, however it is called.
    Call,
    /// A take of a target buffer field.
    Take,
    /// A literal holding a target character.
    Literal,
    /// A code region: plain, or under one of the test `cfg`s.
    Region,
    /// A field declaration, however it is written.
    Field,
}

impl Role {
    /// The corpus directory's name, and a member's prefix (`call.ufcs`).
    pub fn name(self) -> &'static str {
        match self {
            Role::Call => "call",
            Role::Take => "take",
            Role::Literal => "literal",
            Role::Region => "region",
            Role::Field => "field",
        }
    }
}

/// One of a scan's targets, as the corpus substitutes it: `name` is what
/// the scan matches (`to_lowercase`, `'\n'`, `Vec`), `kinds` the template
/// kinds it fits (`method`, `fn`, `assoc`, `char`, `ascii`, `buffer`,
/// `field`), `subs` the placeholders (`__NAME__` -> `to_lowercase`).
#[derive(Clone, Debug)]
pub struct Target {
    pub name: String,
    pub kinds: Vec<&'static str>,
    pub subs: Vec<(&'static str, String)>,
}

impl Target {
    pub fn new(name: &str, kinds: &[&'static str], subs: &[(&'static str, &str)]) -> Target {
        let mut subs: Vec<(&'static str, String)> = subs.iter().map(|(k, v)| (*k, v.to_string())).collect();
        if !subs.iter().any(|(k, _)| *k == "__NAME__") {
            subs.push(("__NAME__", name.to_string()));
        }
        Target { name: name.to_string(), kinds: kinds.to_vec(), subs }
    }

    /// A method `name` on a receiver type (`str`), its path for a UFCS call
    /// and the trait a qualified call names.
    pub fn method(name: &str, recv: &str, rpath: &str, tr: &str) -> Target {
        Target::new(name, &["method"], &[("__RECV__", recv), ("__RPATH__", rpath), ("__TRAIT__", tr)])
    }

    /// A free function at `path` (`crate::caret::spans`).
    pub fn func(path: &str) -> Target {
        let name = path.rsplit("::").next().unwrap_or(path);
        Target::new(name, &["fn"], &[("__PATH__", path)])
    }

    /// An associated function `name` of the type at `ty` (`proc_macro2::Ident`).
    pub fn assoc(ty: &str, name: &str) -> Target {
        let tyname = ty.rsplit("::").next().unwrap_or(ty);
        Target::new(name, &["assoc"], &[("__TY__", ty), ("__TYNAME__", tyname)])
    }

    /// A character, as a char and string escape (`\u{a}`) and, when ASCII, a
    /// byte escape (`\x0a`), and itself raw where a raw string may hold it.
    pub fn character(c: char) -> Target {
        let esc = format!("\\u{{{:x}}}", c as u32);
        let mut t = Target::new(&format!("{c:?}"), &["char"], &[("__CHAR__", &esc), ("__RAW__", &c.to_string())]);
        // A bare CR may not stand in a raw string (the lexer refuses it).
        if c != '\r' {
            t.kinds.push("raw");
        }
        if c.is_ascii() {
            t.kinds.push("ascii");
            t.subs.push(("__BYTE__", format!("\\x{:02x}", c as u32)));
        }
        t
    }

    /// A field declared with type `ty` (`Vec<u8>`), whose base path makes an
    /// empty one (`Vec::new()`), named `field`.
    pub fn typed(ty: &str, field: &str, kinds: &[&'static str]) -> Target {
        let base = ty.split('<').next().unwrap_or(ty);
        Target::new(base, kinds, &[("__TYPE__", ty), ("__BASE__", base), ("__NAME__", field)])
    }
}

/// **The reason a `marker` comment gives the site at line `at`** (1-based):
/// the nearest line holding `marker` with a non-empty reason after it, on
/// the site's own line or in the `window` lines above, **provided no other
/// site of the same scan in the file lies between them** (`sites`, their
/// lines). A reason binds to the next site only (M100/T100.14): a window
/// alone let one site's `// stderr:` excuse a second print below it.
pub fn reason_above(lines: &[&str], at: usize, marker: &str, window: usize, sites: &[usize]) -> Option<String> {
    let lo = at.saturating_sub(window).max(1);
    for r in (lo..=at).rev() {
        let Some(reason) = lines.get(r - 1).and_then(|l| l.split_once(marker)).map(|(_, r)| r.trim().to_owned()) else { continue };
        if reason.is_empty() {
            return None;
        }
        // A site on the reason's line, or between it and this one, owns it.
        if sites.iter().any(|&s| r <= s && s < at) {
            return None;
        }
        return Some(reason);
    }
    None
}

/// A site a scan reports.
#[derive(Clone, Debug)]
pub struct Site {
    pub file: String,
    pub line: usize,
    pub what: String,
}

/// The site logic of a scan that reads one or more corpus roles.
pub type SitesFn = fn(root: &Path, dirs: &[&str], targets: &[Target]) -> Vec<Site>;

/// A scan, as `tests/corpus.rs` instantiates the corpus for it.
pub struct Scan {
    /// Its module's and its test file's name.
    pub name: &'static str,
    /// The roles it reads; empty for a scan of impls, tables or docs.
    pub roles: &'static [Role],
    /// Where the corpus writes an instantiated template, relative to the
    /// fixture root: one of the directories the scan reads.
    pub dir: &'static str,
    /// Its targets, read from the workspace at the given root where the
    /// scan reads them there (the line-break predicate's set).
    pub targets: fn(&Path) -> Vec<Target>,
    /// For [`Role::Region`]: one expression that is a site.
    pub site: &'static str,
    /// For [`Role::Field`]: an item using the field as `self.__ACCESS__`,
    /// or empty when declaring the field is the site.
    pub field_use: &'static str,
    /// The scan's site logic; `None` with no roles.
    pub sites: Option<SitesFn>,
}

fn none(_: &Path) -> Vec<Target> {
    Vec::new()
}

impl Scan {
    /// A scan of impls, tables or docs: no corpus role.
    pub const fn roleless(name: &'static str) -> Scan {
        Scan { name, roles: &[], dir: "", targets: none, site: "", field_use: "", sites: None }
    }
}

/// Every scan, by its module's name.
pub fn all() -> Vec<Scan> {
    vec![
        Scan::roleless("arena_owners"),
        cache_bounds::scan(),
        caret_spans::scan(),
        coverage_consumers::scan(),
        case_fold::scan(),
        Scan::roleless("catalogue_rows"),
        Scan::roleless("containers"),
        diagnostic_lines::scan(),
        dispatch_answers::scan(),
        frame_take::scan(),
        Scan::roleless("harness_claims"),
        Scan::roleless("hostile_hooks"),
        ident_from_string::scan(),
        line_breaks::scan(),
        Scan::roleless("lss_setters"),
        Scan::roleless("methods"),
        overlay_readers::scan(),
        Scan::roleless("pointer_cancel"),
        redraw_reasons::scan(),
        Scan::roleless("retired_claims"),
        Scan::roleless("stack_series"),
    ]
}
