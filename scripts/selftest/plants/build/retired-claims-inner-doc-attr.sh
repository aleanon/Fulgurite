# M99/T99.23 (R-n-gates-3): a retired phrase in a `#![doc = ..]` inner
# attribute at the head of a module.
CHECK='cargo test -q -p fulgurite-source-index --test retired_claims'
EXPECT='hatch\.rs:1: "styled from a template instance" -- a retired mechanism'
plant() {
    sub crates/fulgurite/src/hatch.rs '\A//! The ' '#![doc = "Rows are styled from a template instance."]\n//! The '
}
