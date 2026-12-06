# M98/T98.4, R-m-close-3 (tier: build, it runs a test). `Session::copy`
# caught, as it was: a panic in the focused widget's `selection` answers
# nothing and raises no screen. The sweep names the entry.
CHECK='cargo test -q -p fulgurite-shell --features session --test session_guard every_entry'
EXPECT='copy \(Guarded\): reached `selection` and raised no screen'
plant() {
    replace crates/fulgurite-shell/src/session.rs \
        '        self.guarded(|h, _| h.copy().map(str::to_owned)).flatten()' \
        '        self.caught(None, |h| h.copy().map(str::to_owned))'
}
