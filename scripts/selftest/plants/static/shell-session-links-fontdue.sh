# M92/T92.16 (scripts/check_shell_headless.sh): the shell's `session`
# build -- the session, the backend and the fonts object -- names no font
# library, so a consumer's own face and renderer link no fontdue. The edit
# is the edge itself: `session` asks for fontdue, as `truetype` does.
CHECK='./scripts/check_shell_headless.sh'
EXPECT="the shell's session build depends on fontdue"
plant() {
    replace crates/fulgurite-shell/Cargo.toml \
        'session = ["dep:raw-window-handle"]' 'session = ["dep:raw-window-handle", "dep:fontdue"]'
}
