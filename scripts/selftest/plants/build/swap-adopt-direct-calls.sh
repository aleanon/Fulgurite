# M99/T99.16, R-i-platform-3 (tier: build, it compiles the window crate's
# tests under `hot`). `swap_step`'s adopt sets the scale, the size and the
# insets itself again, as before T99.16, instead of telling the session
# its window through `tell_window_state`: the theme and the held modifiers
# are not told, so a swap turns a dark desktop's window light.
CHECK='./scripts/tests_ran.sh --passed 5 cargo test -q -p fulgurite-winit --features hot --lib hot_tests'
EXPECT="the swap's adopt did not tell the new session \`post\(Theme"
plant() {
    replace crates/fulgurite-winit/src/lib.rs \
        '    if let Some(st) = state {
        tell_window_state(s, st);
    }' \
        '    if let Some(st) = state {
        s.set_scale(st.scale);
        s.resize(st.size.0.max(1), st.size.1.max(1));
        s.set_insets(st.insets);
    }'
}
