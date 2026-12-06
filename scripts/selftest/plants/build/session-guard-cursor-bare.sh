# M98/T98.4, R-m-shell-1 (tier: build, it runs a test). `Session::cursor`
# asked bare, as it was: the hovered widget's `cursor_at` panics out of the
# session instead of raising M36's screen. The sweep names the entry.
CHECK='cargo test -q -p fulgurite-shell --features session --test session_guard every_entry'
EXPECT='cursor \(Guarded\): the panic in `cursor_at` escaped the session'
plant() {
    replace crates/fulgurite-shell/src/session.rs \
        '        self.guarded(|h, _| h.cursor()).unwrap_or(Cursor::Default)' \
        '        self.host.cursor()'
}
