# M92/T92.20, row 2: accesskit_winit's own default features turn
# `winit/x11` and `winit/wayland` on, so taking it with defaults puts the
# Wayland stack back into an X11-only build that asks for `a11y` -- the
# showcase's default. Nothing else in the build moves.
CHECK='./scripts/check_backend_sets.sh'
EXPECT='2 X11 only, a11y: [1-9][0-9]* wayland crates in fulgurite-winit .*bound 0'
plant() {
    # The workspace declares it without defaults (M92/T92.97), so the
    # plant asks for them by name.
    replace crates/fulgurite-winit/Cargo.toml \
        'accesskit_winit = { workspace = true, optional = true, features = ["accesskit_unix", "async-io", "rwh_06"] }' \
        'accesskit_winit = { workspace = true, optional = true, features = ["default"] }'
}
