# M90/T90.7, K90c clause 1: the tray adds no more crates than a11y. A
# tray feature that drags a11y in with it costs a11y's crates and ksni's
# four, which the bound refuses. (M91/T91.53, R-scripts-gates-9.)
CHECK='./scripts/check_tray_cost.sh'
EXPECT='K90c fires -- tray adds [0-9]+ crates, more than a11y'
plant() {
    replace crates/fulgurite-winit/Cargo.toml 'tray = ["dep:ksni"]' 'tray = ["dep:ksni", "a11y"]'
}
