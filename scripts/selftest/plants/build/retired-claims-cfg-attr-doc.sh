# M99/T99.23 (R-n-gates-3): a retired phrase in a `doc = ..` inside
# `#[cfg_attr(..)]`.
CHECK='cargo test -q -p fulgurite-source-index --test retired_claims'
EXPECT='hatch\.rs:[0-9]+: "styled from a template instance" -- a retired mechanism'
plant() {
    append crates/fulgurite/src/hatch.rs '#[cfg_attr(feature = "std", doc = "Rows are styled from a template instance.")]' &&
        append crates/fulgurite/src/hatch.rs 'const PLANTED: u8 = 0;'
}
