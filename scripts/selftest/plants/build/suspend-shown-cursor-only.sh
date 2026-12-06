# M98/T98.5, R-m-platform-5 (tier: build, it runs a test). A suspend that
# resets the cursor mirror by hand and not the slot's `Shown` whole: the
# title the dropped window showed is kept, and the new window is never
# given it. The test names the field.
CHECK='cargo test -q -p fulgurite-winit --lib a_suspend_forgets'
EXPECT='the slot kept what its dropped window showed: \["title'
plant() {
    replace crates/fulgurite-winit/src/lib.rs \
        '            slot.shown = windows::Shown::default();' \
        '            slot.shown.cursor = fulgurite::style::Cursor::Default;'
}
