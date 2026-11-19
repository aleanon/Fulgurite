# M92/T92.22, row 14 (the plan's stop rule reads it): a display-server
# feature that forwards to softbuffer without the `?` turns the optional
# dependency on, so a GPU build that left `software` out links softbuffer
# again and nothing that compiles or runs can tell.
CHECK='./scripts/check_backend_sets.sh'
EXPECT='14 GPU, no software presenter: 1 softbuffer crates in fulgurite-winit .*bound 0'
plant() {
    replace crates/fulgurite-winit/Cargo.toml \
        'x11 = ["winit/x11", "softbuffer?/x11"]' \
        'x11 = ["winit/x11", "softbuffer/x11"]'
}
