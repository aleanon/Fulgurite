# M98/T98.36, R-m-widgets-other-3 (tier: build, it compiles the index's
# tests). The filter's ASCII-only fold, as before Q13's reversal: the
# index finds an `eq_ignore_ascii_case` outside `same_fold` with no
# `// fold:` reason, by name.
CHECK='cargo test -q -p fulgurite-source-index --test case_fold'
EXPECT='choose\.rs:[0-9]+ `eq_ignore_ascii_case` in contains_fold: a case fold that is not `same_fold`'
plant() {
    replace crates/fulgurite-widgets/src/choose.rs \
        '        needle.chars().all(|n| h.next().is_some_and(|c| same_fold(c, n)))' \
        '        needle.chars().all(|n| h.next().is_some_and(|c| (c as u32) < 128 && (c as u8).eq_ignore_ascii_case(&(n as u8))))'
}
