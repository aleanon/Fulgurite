# M98/T98.18, R-m-core-style-lss-3 (tier: build, it compiles the shell's
# tests). The run-time reader maps `:unchecked` to `CHECKED`: green before
# `lss_every_variant.lss` named every state, since no compared sheet used
# `:unchecked`; red now on the rule that does.
CHECK='cargo test -q -p fulgurite-shell --test lss_parity'
EXPECT='lss_every_variant.lss None: rule [0-9]+ .*differs'
plant() {
    replace crates/fulgurite-shell/src/lss.rs \
        'Some("UNCHECKED") => StateSet::UNCHECKED,' \
        'Some("UNCHECKED") => StateSet::CHECKED,'
}
