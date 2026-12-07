# M98/T98.18, R-m-core-style-lss-3 (tier: build, it compiles the shell's
# tests). The run-time reader maps `prefers-color-scheme: light` to `Dark`:
# green before `lss_media.lss` named the light scheme; red now on its block.
CHECK='cargo test -q -p fulgurite-shell --test lss_media'
EXPECT='None: block [0-9]+: load MediaBlock .*scheme: Dark'
plant() {
    replace crates/fulgurite-shell/src/lss.rs \
        'lower::Scheme::Light => style::Scheme::Light,' \
        'lower::Scheme::Light => style::Scheme::Dark,'
}
