//! M98/T98.22 (R-m-agent-reload-macros-1): `#[reload(..)]` on a
//! `Reloadable` enum's variant or its field is refused. A variant is
//! saved whole, by name, and `expand_reloadable_enum` reads no attribute,
//! so both compiled and kept nothing.
use fulgurite::{Reloadable, StaticTree};
use fulgurite_widgets::ops::Label;

#[derive(StaticTree, Reloadable)]
enum OnAVariant {
    #[reload(keep)]
    A(Label),
}

#[derive(StaticTree, Reloadable)]
enum OnAVariantField {
    A(#[reload(keep)] Label),
}

fn main() {}
