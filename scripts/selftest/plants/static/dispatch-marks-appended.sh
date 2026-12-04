# M96/T96.1 (R-j-frame-4): the visibility delivery marked what the
# de-duplicated, eight-slot set appended since it began, so a ninth node
# went unmarked. Reading the set's length as the mark again must be
# refused by name.
CHECK='./scripts/check_dispatch_marks.sh'
EXPECT='hooks\.rs:[0-9]+: `after_dispatch` reads the consumed set.s length as a mark'
plant() {
    replace crates/fulgurite-shell/src/hooks.rs 'let mark = consumed.mark();' 'let mark = consumed.nodes().len() as u32;'
}
