# M92/T92.24 (R-g-mob-7), row 17: arboard gated on "not Android" alone, as
# it was. iOS is a unix arboard does not know, so it selects its X11
# implementation there and an iOS build's graph gains x11rb. Nothing
# fails to build, on any target.
CHECK='./scripts/check_backend_sets.sh'
EXPECT='17 iOS, default features: [1-9][0-9]* x11 crates in fulgurite-winit .*bound 0'
plant() {
    replace crates/fulgurite-winit/Cargo.toml \
        "[target.'cfg(not(any(target_os = \"android\", target_os = \"ios\")))'.dependencies]" \
        "[target.'cfg(not(target_os = \"android\"))'.dependencies]"
}
