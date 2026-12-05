# M97/T97.5 (R-k-core-frame-2): core's hand-written containers are
# held too, and one that lays its content out through a destructured
# binding (`let Dyn { inner, .. } = self; inner.layout(..)`) is found:
# the scan matched only `self.<field>.layout(`, so List and Dyn laid out
# across their offer unasked. Dropping Dyn's case marker must be refused
# by name.
CHECK='./scripts/check_wrappers.sh'
EXPECT='hatch\.rs: `Dyn` lays out its children by hand and has no `own-size: Dyn` case'
plant() {
    replace crates/fulgurite-shell/tests/wrapper_contract.rs '// own-size: Dyn' '// Dyn'
}
