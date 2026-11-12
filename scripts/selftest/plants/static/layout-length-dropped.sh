# M91 (R-l-26): the chapter's intro said "three lengths" over a list of
# four. A variant of `enum Length` that opens no item of the chapter's
# list is named.
CHECK='./scripts/check_attr_table.sh'
EXPECT='layout\.md: .*missing: .*Flexible \(length\)'
plant() {
    replace book/src/layout.md '* `Flexible(k)` — ' '* A flexible length — '
}
