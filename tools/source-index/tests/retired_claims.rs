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

use fulgurite_source_index::{scans, workspace_root};

#[test]
fn every_doc_form_is_read_and_a_comment_is_left_to_the_lexer() {
    scans::retired_claims::every_doc_form_is_read_and_a_comment_is_left_to_the_lexer();
}

#[test]
fn no_doc_attribute_claims_a_retired_mechanism() {
    scans::retired_claims::no_doc_attribute_claims_a_retired_mechanism(&workspace_root());
}
