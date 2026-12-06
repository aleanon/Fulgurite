# M98/T98.5, R-m-platform-1 (tier: build, it runs a test). The window's
# focus loss forgets nothing, as before: an Enter held as focus left (no
# release, as on Wayland) stays held, and the first whole Enter after focus
# returns is read as an auto-repeat.
CHECK='cargo test -q -p fulgurite-winit --test key_text focus_loss'
EXPECT='the whole Enter after focus came back read as an auto-repeat'
plant() {
    replace crates/fulgurite-winit/src/keys.rs \
        '        session.forget_held_keys();' \
        '        let _ = &session;'
}
