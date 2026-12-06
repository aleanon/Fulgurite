# M97/T97.11 (R-k-gates-5), moved to the index by M98/T98.14 (tier: build).
# `saturating_sub(1)` on another receiver name, in the shell.
CHECK='cargo test -q -p fulgurite-source-index --test overlay_readers'
EXPECT='hooks\.rs:[0-9]+ `planted_top` reads an overlay sink \(`open_overlays\.(entry|len)\(\.\.\)`\)'
plant() {
    append crates/fulgurite-shell/src/hooks.rs 'fn planted_top<O: fulgurite::overlay::OverlaySink>(open_overlays: &O) -> u32 {
    open_overlays.entry(open_overlays.len().saturating_sub(1)).node
}'
}
