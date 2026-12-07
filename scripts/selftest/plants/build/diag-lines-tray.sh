# M98/T98.34, R-m-platform-3 (tier: build, it compiles the index's tests).
# The tray's start-up failure printed on stderr, as before the fix: the
# index finds an `eprintln!` in the window crate with no `// stderr:`
# reason, by name.
CHECK='cargo test -q -p fulgurite-source-index --test diagnostic_lines'
EXPECT='tray\.rs:[0-9]+ `eprintln!`: a print outside the program'"'"'s diagnostic hook'
plant() {
    replace crates/fulgurite-winit/src/tray.rs \
        '            say(&format!("fulgurite: no tray: {e}"));' \
        '            eprintln!("fulgurite: no tray: {e}");'
}
