# M92/T92.20, row 4 (decision D7): the Adwaita decoration stack is not in
# the default set. Putting it back links tiny-skia and ab_glyph, a second
# rasteriser and a second font stack, into every default window.
CHECK='./scripts/check_backend_sets.sh'
EXPECT='4 default: [1-9][0-9]* csd crates in fulgurite-winit .*bound 0'
plant() {
    replace crates/fulgurite-winit/Cargo.toml \
        'default = ["clipboard", "software", "x11", "x11-dlopen", "wayland", "wayland-dlopen"]' \
        'default = ["clipboard", "software", "x11", "x11-dlopen", "wayland", "wayland-dlopen", "wayland-csd-adwaita"]'
}
