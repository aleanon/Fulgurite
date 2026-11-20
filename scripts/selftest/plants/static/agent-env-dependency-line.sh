# M92/T92.95 (R-g-robust-2): an example that turns the window crate's
# `agent` on in its dependency line links the endpoint into every build of
# it, release included, with no feature asked -- the tally's state before
# T92.95, and four more examples'.
CHECK='./scripts/check_agent_env.sh'
EXPECT='agent-env: examples/counter-window/Cargo.toml:[0-9]+: the fulgurite-winit dependency turns on `agent`'
plant() {
    replace examples/counter-window/Cargo.toml \
        'fulgurite-winit = { path = "../../crates/fulgurite-winit", default-features = false }' \
        'fulgurite-winit = { path = "../../crates/fulgurite-winit", default-features = false, features = ["agent"] }'
}
