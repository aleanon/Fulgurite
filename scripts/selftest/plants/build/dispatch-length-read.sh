# M96/T96.1 (R-j-frame-4), moved to the index by M98/T98.10 (tier: build):
# the visibility delivery marked what the eight-slot set appended, so a
# ninth node went unmarked. Reading the set's length as a mark again.
CHECK='cargo test -q -p fulgurite-source-index --test dispatch_answers'
EXPECT='hooks\.rs:[0-9]+: `after_dispatch` reads the consumed set.s length as a mark'
plant() {
    replace crates/fulgurite-shell/src/hooks.rs 'let mark = consumed.mark();' 'let mark = consumed.nodes().len() as u32;'
}
