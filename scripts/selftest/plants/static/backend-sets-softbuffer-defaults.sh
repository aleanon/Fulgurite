# M92/T92.20, row 1 (the plan's stop rule reads it): softbuffer taken with
# its default features links its Wayland and KMS presenters into a build
# whose only feature is `x11`.
CHECK='./scripts/check_backend_sets.sh'
EXPECT='1 X11 only: [1-9][0-9]* wayland crates in fulgurite-winit .*bound 0'
plant() {
    replace crates/fulgurite-winit/Cargo.toml \
        'softbuffer = { version = "0.4", optional = true, default-features = false }' \
        'softbuffer = { version = "0.4", optional = true }'
}
