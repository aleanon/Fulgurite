# Row 4: the Adwaita decoration stack is in the default set (the owner's
# decision of 2026-11-20). Taking it out leaves a default window on
# GNOME's Wayland session with no frame to drag or resize by.
CHECK='./scripts/check_backend_sets.sh'
EXPECT='4 default: no csd crate in fulgurite-winit .*bound above 0'
plant() {
    replace crates/fulgurite-winit/Cargo.toml \
        'default = ["clipboard", "fonts", "software", "x11", "x11-dlopen", "wayland", "wayland-dlopen", "wayland-csd-adwaita"]' \
        'default = ["clipboard", "fonts", "software", "x11", "x11-dlopen", "wayland", "wayland-dlopen"]'
}
