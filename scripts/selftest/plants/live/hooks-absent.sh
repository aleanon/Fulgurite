# M92/T92.25 (R-g-api-14): a live leg against a build WITHOUT the window
# crate's `test-hooks`. The launcher sets `FULGURITE_WINDOW_INACTIVE` (and
# a position, with a second monitor) for every window it opens; until the
# hooks were a feature, a build that did not read a variable ran on as if
# it had -- a leg that set `FULGURITE_SCALE=2` passed at scale 1 (M91's
# R-scripts-gates-3). Now such a build refuses to start, naming the first
# of the six it was handed, and the launcher shows that line as the
# child's death. The plant unhooks the window crate's `agent`, so the
# tally -- which is always an agent build -- is a build without them.
CHECK='./scripts/live_gate.sh'
EXPECT='`FULGURITE_WINDOW_(POS|INACTIVE)` is set, and this binary was built without the window crate.s `test-hooks` feature'
plant() {
    replace crates/fulgurite-winit/Cargo.toml '"fulgurite-shell/agent", "test-hooks"]' '"fulgurite-shell/agent"]'
}
