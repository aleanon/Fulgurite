# M98/T98.4, R-m-shell-1 (tier: build, it needs a compile). A method added
# to `Session` (and to `Local`, so the shell itself builds) that the one
# entry list does not name: `tests/session_guard.rs`'s `Forward` implements
# the trait from that list, and neither trait has a provided method, so the
# guard sweep does not compile until the method is listed, and then decided.
CHECK='cargo test -q -p fulgurite-shell --features session --test session_guard --no-run'
EXPECT='error\[E0046\]: not all trait items implemented, missing: `planted`'
plant() {
    # Each edit must take: `&&`, so a stale anchor fails the plant.
    replace crates/fulgurite-shell/src/session.rs \
        '    fn forget_held_keys(&mut self);
}' \
        '    fn forget_held_keys(&mut self);
    fn planted(&self) -> bool;
}' &&
    replace crates/fulgurite-shell/src/session.rs \
        '    fn menu_state(&mut self) -> Option<fulgurite::menu::MenuMask> {
        // No tray: no guarded entry at all' \
        '    fn planted(&self) -> bool {
        false
    }

    fn menu_state(&mut self) -> Option<fulgurite::menu::MenuMask> {
        // No tray: no guarded entry at all'
}
