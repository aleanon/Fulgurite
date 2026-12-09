# M100/T100.11 (tier: build, it compiles the index). A spelling is added to
# the corpus once, and no scan is widened for it: every scan that reads the
# call role and cannot classify it must be named. The spelling, a call in
# macro tokens that do not parse as expressions (`m!(@at x.f(y))`), is an
# index limit, so the plant stays red whatever any scan later learns.
CHECK='cargo test -q -p fulgurite-source-index --test corpus'
EXPECT='red: case_fold misses call\.macro_at'
plant() {
    write tools/source-index/tests/fixtures/spellings/corpus/call/macro_at.method.rs.tmpl '// expect: 1
fn probe(x: &__RECV__, y: &__RECV__) {
    probe_macro!(@at x.__NAME__(y));
}'
}
