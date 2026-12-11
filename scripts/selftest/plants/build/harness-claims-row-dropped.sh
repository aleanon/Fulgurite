# M100/T100.19 (R-o-agent-reload-macros-3): `expect_visible` passed a node
# its scroller clipped, and nothing listed which `TestApp` methods claim a
# node can be reached. expect_reach.rs classes every public method in
# `CLAIMS` and runs each claim on two out-of-reach fixtures; the index holds
# the table to `impl TestApp`. Dropping a method's row must be named.
CHECK='cargo test -q -p fulgurite-source-index --test harness_claims'
EXPECT='public methods of TestApp with no row in crates/fulgurite-agent/tests/expect_reach.rs.s CLAIMS \(a claim, or the reason it is none\): \["expect_visible"\]'
plant() {
    replace crates/fulgurite-agent/tests/expect_reach.rs '    ("expect_visible", "claim"),
' ''
}
