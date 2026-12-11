# M100/T100.39, R-o-embedded-docs-goals-2: the first page says every
# snippet is included from the repository or run by `just book`, so an
# inline ```rust block that does not run is refused.
CHECK='./scripts/check_book_includes.sh'
EXPECT='book/src/glossary\.md:[0-9]+: an inline ```rust,no_run block does not run'
plant() {
    append book/src/glossary.md $'\n```rust,no_run\nlet planted = 1;\n```'
}
