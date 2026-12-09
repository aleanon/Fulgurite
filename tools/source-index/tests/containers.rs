//! **Every container keeps the wrapper contracts: the index's half** —
//! M98/T98.9 (`docs/plan-review-fixes-f0cbf519.md`, R-m-gates-7).
//!
//! `scripts/check_wrappers.sh` counted a type as a container when its
//! `layout` body matched `<binding>.layout(`, so a child laid out by UFCS
//! or by `.layout (` (R7's two plants, "containers 31" before and after)
//! was never asked for an `own-size:` or a `forwards:` case in
//! `crates/fulgurite-shell/tests/wrapper_contract.rs`; and no spelling can
//! see a child laid out through a helper (`fulgurite::ops::lay_in_margin`)
//! or by a derive. So the scan is retired and its claim split:
//!
//! - **Which widgets are containers is answered by the program**: a
//!   catalogue row whose node owns another row of the table or an arena
//!   (`fulgurite-widgets/tests/a11y_roles.rs`,
//!   `every_catalogue_container_has_an_own_size_case`). The catalogue holds
//!   every widget (`catalogue_rows.rs`).
//! - **Core's hand-written `impl Node`s are containers unless listed** here
//!   with the reason they are not (rule 2: refuse by default). The
//!   catalogue does not hold core's types, and a runtime test cannot build
//!   a type from a parsed name, so this half is a completeness check of
//!   names against cases, and says so.
//! - **A type with a widget slot has a `forwards:` case**: every `impl
//!   Node` (widgets and core) whose self type takes a type parameter bound
//!   by `Widget`, in the impl's generics or its `where` clause.
//!
//! **What it cannot see** (the index's limits): an impl a macro emits
//! (printed as unseen), and a slot not spelled as a type parameter bound
//! by `Widget` (a `Box<dyn Node>`): `Dyn` holds one, and is a container by
//! the core rule above, not by its slot.

use fulgurite_source_index::{scans, workspace_root};

#[test]
fn every_core_container_and_every_slot_has_its_case() {
    scans::containers::every_core_container_and_every_slot_has_its_case(&workspace_root());
}
