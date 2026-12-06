# M61/T61.2, moved to the index by M98/T98.11 (tier: build): a `.lss`
# keyword lowers to the core variant by name, so a mirror that falls behind
# its enum lowers to the wrong one. Drop `Fill` from `Align`'s mirror.
CHECK='cargo test -q -p fulgurite-source-index --test lss_setters'
EXPECT='mirror Align -- core \["Start", "Center", "End", "Fill"\], mirror \["Start", "Center", "End"\]'
plant() {
    replace crates/fulgurite-lss/src/lower.rs 'Align { Start = "start", Center = "center", End = "end", Fill = "fill" }' 'Align { Start = "start", Center = "center", End = "end" }'
}
