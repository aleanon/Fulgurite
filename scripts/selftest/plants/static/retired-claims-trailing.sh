# M99/T99.23 (R-n-gates-3): the check read only lines that start with `//`,
# so a retired phrase in a trailing comment passed. One plant per comment
# form, each red by its form.
CHECK='python3 scripts/check_retired_claims.py'
EXPECT='hatch\.rs:[0-9]+: "styled from a template instance" -- a retired mechanism'
plant() {
    append crates/fulgurite/src/hatch.rs 'const PLANTED: u8 = 0; // Rows are styled from a template instance.'
}
