# M96/T96.0 (R-j-frame-3), moved to the index by M98/T98.14 (tier: build).
# Dropping the Tab rule's `site:` marker leaves `overlaid` a reader with
# no case, and an asker of `top_active` with none.
CHECK='cargo test -q -p fulgurite-source-index --test overlay_readers'
EXPECT='pass\.rs:[0-9]+ `overlaid` asks `top_active` and has no `site: overlaid` case'
plant() {
    replace crates/fulgurite-shell/tests/overlay_passive_tip.rs '// ---- site: overlaid (the Tab rule, and Escape)' '// ---- the Tab rule, and Escape'
}
