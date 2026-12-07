# M98/T98.18, R-m-core-style-lss-3 (tier: build, it compiles the shell's
# tests). A state the lowering gains (a row in `lower::STATES`) with no arm
# in the run-time reader's `state()`: an `unreachable!` panic before, a load
# error by name now, as a live window reports it.
CHECK='cargo test -q -p fulgurite-shell --test lss_parity'
EXPECT=':planted \(PLANTED\): load error: .*the run-time reader has no arm for'
plant() {
    replace crates/fulgurite-lss/src/lower.rs \
        '    ("selected", "SELECTED"),
];' \
        '    ("selected", "SELECTED"),
    ("planted", "PLANTED"),
];'
}
