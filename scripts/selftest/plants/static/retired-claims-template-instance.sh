# M96/T96.18 (R-j-style-4): four comments still said arenas were styled
# from a probe or a template instance, which M26/T26.10 removed. A fifth,
# broken across two comment lines as two of the four were, must be refused
# by name.
CHECK='python3 scripts/check_retired_claims.py'
EXPECT='hatch\.rs:[0-9]+: "from a template instance" -- a retired mechanism'
plant() {
    append crates/fulgurite/src/hatch.rs '// Rows are styled by `cascade_arenas` from a'
    append crates/fulgurite/src/hatch.rs '// template instance, as they always were.'
}
