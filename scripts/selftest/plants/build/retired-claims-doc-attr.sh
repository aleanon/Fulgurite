# M99/T99.23 (R-n-gates-3): a retired phrase in a `#[doc = ..]` attribute,
# a string literal the comment lexer does not read; the parsed index does
# (`just scans`).
CHECK='cargo test -q -p fulgurite-source-index --test retired_claims'
EXPECT='hatch\.rs:[0-9]+: "styled from a template instance" -- a retired mechanism'
plant() {
    append crates/fulgurite/src/hatch.rs '#[doc = "Rows are styled from a template instance."]' &&
        append crates/fulgurite/src/hatch.rs 'const PLANTED: u8 = 0;'
}
