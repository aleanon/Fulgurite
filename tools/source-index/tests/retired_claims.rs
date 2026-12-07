//! **Doc text that is not a comment reads no retired claim** — M99/T99.23
//! (`docs/plan-review-fixes-a78486f0.md`, R-n-gates-3).
//!
//! `scripts/check_retired_claims.py` holds a table of present-tense claims
//! of retired mechanisms (an arena styled from a template instance; an
//! image larger than the GPU's atlas refused). It reads every comment
//! through `scripts/lib/rustsrc.py`'s lexer in `just static`. Doc text that
//! is not a comment is not a token the lexer sees: it is a string literal
//! in an attribute. Here the parsed index reads it, in every file the
//! script reads (`--list`):
//!
//! - `#[doc = "..."]` and `#![doc = "..."]`;
//! - a `doc = "..."` inside `#[cfg_attr(<predicate>, ..)]`, nested
//!   `cfg_attr`s included;
//! - the string literals of a `concat!(..)` given as a doc's value, joined.
//!
//! A doc attribute written as a comment (`///`, `//!`, `/** */`) is the
//! lexer's, and skipped here: its attribute's first character in the
//! source is `/`, not `#`. Each attribute's text is handed to the script's
//! `--blocks FILE` mode, so the retired phrases are one table.
//!
//! **What it cannot see** (the index's limits): a doc a macro builds from
//! anything but string literals (`stringify!`, `include_str!`, a
//! `macro_rules!` body emitting `#[doc = $x]`), and a doc in a file the
//! script does not list. Each such value is counted and printed as unread.

use std::path::Path;
use std::process::Command;

use fulgurite_source_index::{line, workspace_root, Index};
use proc_macro2::TokenTree;
use syn::punctuated::Punctuated;
use syn::visit::Visit;

/// One doc text: its line and its words, or why it could not be read.
#[derive(Debug, PartialEq)]
enum Doc {
    Text(usize, String),
    Unread(usize, String),
}

/// The doc texts of every non-comment doc attribute in `src`, and how
/// many comment-form doc attributes were skipped.
fn docs(src: &str) -> (Vec<Doc>, usize) {
    let file = syn::parse_file(src).expect("parses");
    let lines: Vec<&str> = src.lines().collect();
    let mut v = Docs { lines, out: Vec::new(), sugared: 0 };
    v.visit_file(&file);
    (v.out, v.sugared)
}

struct Docs<'a> {
    lines: Vec<&'a str>,
    out: Vec<Doc>,
    sugared: usize,
}

impl Docs<'_> {
    /// Whether an attribute starting at `span` is written as a comment.
    fn is_comment(&self, span: proc_macro2::Span) -> bool {
        let at = span.start();
        let l = self.lines.get(at.line.wrapping_sub(1)).copied().unwrap_or("");
        l.chars().nth(at.column) == Some('/')
    }

    fn value(&mut self, at: usize, e: &syn::Expr) {
        match e {
            syn::Expr::Lit(syn::ExprLit { lit: syn::Lit::Str(s), .. }) => self.out.push(Doc::Text(at, s.value())),
            syn::Expr::Macro(m) if m.mac.path.segments.last().is_some_and(|s| s.ident == "concat") => {
                let mut text = String::new();
                for t in m.mac.tokens.clone() {
                    match t {
                        TokenTree::Literal(l) => match syn::parse_str::<syn::LitStr>(&l.to_string()) {
                            Ok(s) => text.push_str(&s.value()),
                            Err(_) => text.push_str(&l.to_string()),
                        },
                        TokenTree::Punct(p) if p.as_char() == ',' => {}
                        other => {
                            self.out.push(Doc::Unread(at, format!("concat! of `{other}`")));
                            return;
                        }
                    }
                }
                self.out.push(Doc::Text(at, text));
            }
            other => {
                use quote::ToTokens;
                self.out.push(Doc::Unread(at, other.to_token_stream().to_string()));
            }
        }
    }

    fn meta(&mut self, at: usize, m: &syn::Meta) {
        match m {
            syn::Meta::NameValue(nv) if nv.path.is_ident("doc") => self.value(at, &nv.value),
            syn::Meta::List(l) if l.path.is_ident("cfg_attr") => {
                let Ok(args) = l.parse_args_with(Punctuated::<syn::Meta, syn::Token![,]>::parse_terminated) else {
                    self.out.push(Doc::Unread(at, "a cfg_attr whose arguments are not metas".into()));
                    return;
                };
                for inner in args.iter().skip(1) {
                    self.meta(at, inner);
                }
            }
            _ => {}
        }
    }
}

impl<'ast> Visit<'ast> for Docs<'_> {
    fn visit_attribute(&mut self, a: &'ast syn::Attribute) {
        if a.path().is_ident("doc") && self.is_comment(a.pound_token.span) {
            self.sugared += 1;
            return;
        }
        self.meta(line(a.pound_token.span), &a.meta);
    }
}

/// The files `scripts/check_retired_claims.py` reads.
fn listed(root: &Path) -> Vec<String> {
    let out = Command::new("python3").arg("scripts/check_retired_claims.py").arg("--list").current_dir(root).output().expect("python3");
    assert!(out.status.success(), "--list failed: {}", String::from_utf8_lossy(&out.stderr));
    String::from_utf8(out.stdout).unwrap().lines().map(str::to_owned).collect()
}

#[test]
fn every_doc_form_is_read_and_a_comment_is_left_to_the_lexer() {
    // The forms, in a fixture: each must be read, a comment-form doc
    // skipped, and a string that looks like a doc in code not read.
    let src = r##"
#![doc = "inner"]
/// sugared
/** sugared block */
#[doc = "outer"]
#[cfg_attr(feature = "x", doc = "in cfg_attr")]
#[cfg_attr(all(), cfg_attr(feature = "y", doc = "nested"))]
#[doc = concat!("con", "cat")]
#[doc = include_str!("x.md")]
fn f() { let _ = "#[doc = \"in a string\"]"; }
"##;
    let (got, sugared) = docs(src);
    println!("fixture: {got:?}, {sugared} comment-form docs skipped");
    let texts: Vec<&str> = got.iter().filter_map(|d| if let Doc::Text(_, t) = d { Some(t.as_str()) } else { None }).collect();
    assert_eq!(texts, ["inner", "outer", "in cfg_attr", "nested", "concat"], "the forms read");
    assert_eq!(sugared, 2, "comment-form docs skipped");
    assert!(matches!(got.last(), Some(Doc::Unread(_, w)) if w.contains("include_str")), "include_str! is unread, and said");
}

#[test]
fn no_doc_attribute_claims_a_retired_mechanism() {
    let root = workspace_root();
    let files = listed(&root);
    let names: Vec<&str> = files.iter().map(String::as_str).collect();
    let ix = Index::of_files(&root, &names);
    let (mut rows, mut unread, mut sugared) = (String::new(), Vec::new(), 0);
    let mut read = 0;
    for f in &ix.files {
        let text = std::fs::read_to_string(root.join(&f.path)).expect("read");
        let (got, s) = docs(&text);
        sugared += s;
        for d in got {
            match d {
                Doc::Text(at, t) => {
                    read += 1;
                    rows.push_str(&format!("{}\t{at}\t{}\n", f.path, t.replace(['\n', '\t'], " ")));
                }
                Doc::Unread(at, why) => unread.push(format!("{}:{at}: {why}", f.path)),
            }
        }
    }
    for u in &unread {
        println!("unread: {u}");
    }
    println!(
        "retired-claims (index): {} files listed, {read} doc attribute(s) read, {} unread, {sugared} comment-form docs left to the lexer (floor 5000)",
        ix.files.len(),
        unread.len()
    );
    assert!(ix.files.len() >= 50, "setup: {} files listed -- the list is blind", ix.files.len());
    assert!(sugared >= 5000, "setup: {sugared} comment-form docs seen -- the visitor is blind to attributes");
    let tmp = std::env::temp_dir().join(format!("retired-claims-{}.tsv", std::process::id()));
    std::fs::write(&tmp, &rows).expect("write");
    let out = Command::new("python3").arg("scripts/check_retired_claims.py").arg("--blocks").arg(&tmp).current_dir(&root).output().expect("python3");
    let _ = std::fs::remove_file(&tmp);
    let said = String::from_utf8_lossy(&out.stdout);
    print!("{said}");
    assert!(out.status.success(), "a doc attribute claims a retired mechanism:\n{said}{}", String::from_utf8_lossy(&out.stderr));
}
