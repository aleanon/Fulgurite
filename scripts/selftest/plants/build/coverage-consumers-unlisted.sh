# M100/T100.24 (tier: build, it compiles the index): a consumer of a
# `TextPaint::coverage` slice that `CONSUMERS` does not name is refused.
CHECK='cargo test -q -p fulgurite-source-index --test coverage_consumers'
EXPECT='`coverage` in Band::run_chunked: a consumer of a `TextPaint::coverage` slice not in `CONSUMERS`'
plant() {
    sub tools/source-index/src/scans/coverage_consumers.rs '        "run_chunked",' '        "run_chunked_planted",'
}
