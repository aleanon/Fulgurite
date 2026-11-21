# M92/T92.26, row 27: the window crate taking the shell's fontdue stack
# unconditionally (its dependency line naming `fonts`, as it did before
# T92.26) puts a font library into a window that draws a baked face.
CHECK='./scripts/check_backend_sets.sh'
EXPECT='27 a window drawing a baked face: [1-9][0-9]* fontlib crates in baked-window .*bound 0'
plant() {
    replace crates/fulgurite-winit/Cargo.toml \
        'fulgurite-shell = { path = "../fulgurite-shell", version = "0.1.0", features = ["session"] }' \
        'fulgurite-shell = { path = "../fulgurite-shell", version = "0.1.0", features = ["fonts"] }'
}
