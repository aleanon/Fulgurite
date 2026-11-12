# M91, R-l-32: the orphan-anchor lookup was `grep -qF`, a substring match
# over lines `file<TAB>included-name`, so an anchor nobody includes passed
# whenever its name prefixed an included one in the same file --
# `recording` beside `recording_image`.
CHECK='./scripts/check_book_includes.sh'
EXPECT='retain\.rs: `// ANCHOR: recording` is included by no chapter'
plant() {
    grep -q 'ANCHOR: recording_image' crates/fulgurite/src/retain.rs || return 1
    append crates/fulgurite/src/retain.rs $'// ANCHOR: recording\n// ANCHOR_END: recording'
}
