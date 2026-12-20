# M103/T103.7: the cache keys every step on one digest of the files a
# compile could read, which leaves out docs/, book/ and *.md. A compile-time
# include of a doc would make a docs-only commit reuse a build that read it.
CHECK='python3 scripts/ci_cache.py check-includes'
EXPECT="includes \.\./\.\./\.\./docs/README\.md .*which the cache's code digest does not cover"
plant() {
    append crates/fulgurite/src/lib.rs 'const _PLANTED: &str = include_str!("../../../docs/README.md");'
}
