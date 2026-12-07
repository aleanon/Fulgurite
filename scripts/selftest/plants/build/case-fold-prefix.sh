# M98/T98.36, R-m-widgets-other-3 (tier: build, it compiles the index's
# tests). Type-ahead folding on its own again, beside the shared fold
# rather than through it: the index finds the `to_lowercase` in
# `find_prefix` with no `// fold:` reason, by name.
CHECK='cargo test -q -p fulgurite-source-index --test case_fold'
EXPECT='choose\.rs:[0-9]+ `to_lowercase` in OptionList::find_prefix: a case fold that is not `same_fold`'
plant() {
    replace crates/fulgurite-widgets/src/choose.rs \
        'is_some_and(|c| same_fold(c, ch))' \
        'is_some_and(|c| c.to_lowercase().eq(ch.to_lowercase()))'
}
