# M98/T98.4, R-m-shell-1 (tier: build, it runs a test). A resize guarded
# whole: `Host::guard` runs nothing while a failure is kept, so a size given
# under M36's screen is dropped, and after R the application is laid out at
# its old size (R-close-1's shape).
CHECK='cargo test -q -p fulgurite-shell --features session --test session_guard a_resize_under_the_screen'
EXPECT='the size given under the screen was lost'
plant() {
    replace crates/fulgurite-shell/src/session.rs \
        '        self.host.resize_deferred(width, height);
        let _ = self.guarded(|h, _| h.settle_view());' \
        '        let _ = self.guarded(|h, _| h.resize(width, height));'
}
