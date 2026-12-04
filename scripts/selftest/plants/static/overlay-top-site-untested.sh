# M96/T96.0 (R-j-frame-3): every caller of `pass::top_active` has a case
# with a passive overlay open. Dropping the Tab rule's marker must name the
# rule that lost its case.
CHECK='./scripts/check_overlay_top.sh'
EXPECT='pass\.rs:[0-9]+: `overlaid` asks `top_active` and has no `site: overlaid` case'
plant() {
    replace crates/fulgurite-shell/tests/overlay_passive_tip.rs '// ---- site: overlaid (the Tab rule, and Escape)' '// ---- the Tab rule, and Escape'
}
