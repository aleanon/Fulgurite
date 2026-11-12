# M91 (R-l-26): book/src/layout.md taught "three container modes" while
# the derive lowered five; the keys check read attributes.md alone. A
# mode the derive accepts with no row in the chapter's table is named.
CHECK='./scripts/check_attr_table.sh'
EXPECT='layout\.md: .*missing: .*wrap \(mode\)'
plant() {
    drop_lines book/src/layout.md '| `wrap` |'
}
