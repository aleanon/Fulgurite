# M99/T99.13, R-n-text-1 (tier: build, it runs a test). A line's reorder
# copies the whole paragraph's levels again, as unicode-bidi's
# `visual_runs` did, once a line: the wrapped 16 KB paragraph's model
# count reads 470 entries a byte against the bound of 2, by name.
CHECK='cargo test -q -p fulgurite-text --lib a_wrapped_bidi_paragraph'
EXPECT='16428 B in 470 lines, 7721160 level entries copied, 470\.00 per byte'
plant() {
    replace crates/fulgurite-text/src/lib.rs \
        "        copied(line.len());
        self.levels.clear();
        self.levels.extend_from_slice(&info.levels[line.clone()]);" \
        "        let whole = info.levels.clone();
        copied(whole.len());
        self.levels.clear();
        self.levels.extend_from_slice(&whole[line.clone()]);"
}
