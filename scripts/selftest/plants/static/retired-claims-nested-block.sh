# M99/T99.23 (R-n-gates-3): a retired phrase in a nested block comment,
# after the inner comment closes (a reader that ends the comment at the
# first `*/` reads it as code).
CHECK='python3 scripts/check_retired_claims.py'
EXPECT='hatch\.rs:[0-9]+: "styled from a template instance" -- a retired mechanism'
plant() {
    append crates/fulgurite/src/hatch.rs '/* outer /* inner */ Rows are styled from a template instance. */'
}
