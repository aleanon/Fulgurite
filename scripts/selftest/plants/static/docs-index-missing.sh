# M91/T91.56 (R-docs-5): a document added to docs/ with no row in
# docs/README.md. The index listed 57 of 130 before this check existed.
# The planted name is built from parts so check_doc_paths does not read
# this file as citing a document that does not exist.
CHECK='./scripts/check_docs_index.sh'
EXPECT='docs/plan-planted\.md is not indexed in docs/README\.md'
PLANTED="docs/plan-planted"
plant() {
    write "$PLANTED.md" $'# A planted plan\n\nNothing indexes this.\n'
}
applied() { [ -f "$PLANTED.md" ] && ! grep -qF "](${PLANTED#docs/}.md)" docs/README.md; }
