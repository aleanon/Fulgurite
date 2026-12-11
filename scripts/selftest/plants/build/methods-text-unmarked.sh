# M100/T100.9, R-o-agent-reload-macros-2 (tier: build, it runs `just
# scans`' methods scan). `input.paste` reads a `text` parameter; dropped
# from `TEXT_METHODS`, the line-break matrix would no longer send it every
# break. The scan names it.
CHECK='cargo test -q -p fulgurite-source-index --test methods'
EXPECT='`input\.paste` reads a `text` parameter and is not in TEXT_METHODS'
plant() {
    replace crates/fulgurite-agent/src/lib.rs 'pub const TEXT_METHODS: &[&str] = &["input.compose", "input.fill", "input.paste", "input.type"];' 'pub const TEXT_METHODS: &[&str] = &["input.compose", "input.fill", "input.type"];'
}
