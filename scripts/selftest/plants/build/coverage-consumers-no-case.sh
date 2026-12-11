# M100/T100.24 (tier: build): a listed consumer whose hostile case is gone
# from its test file is refused.
CHECK='cargo test -q -p fulgurite-source-index --test coverage_consumers'
EXPECT='`run_chunked`.s hostile case `a_short_coverage_slice_draws_what_it_covers_on_the_band` is not in crates/fulgurite-device/tests/parity.rs'
plant() {
    sub crates/fulgurite-device/tests/parity.rs '^fn a_short_coverage_slice_draws_what_it_covers_on_the_band\(\)' 'fn a_short_slice_renamed()'
}
