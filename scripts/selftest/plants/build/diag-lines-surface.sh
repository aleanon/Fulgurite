# M98/T98.34, R-m-platform-3 (tier: build). A dropped software present
# printed on stderr, as before the fix, by name.
CHECK='cargo test -q -p fulgurite-source-index --test diagnostic_lines'
EXPECT='surface\.rs:[0-9]+ `eprintln!`: a print outside the program'"'"'s diagnostic hook'
plant() {
    replace crates/fulgurite-winit/src/surface.rs \
        '                say(&format!("fulgurite: {e}; the frame is dropped"));' \
        '                eprintln!("fulgurite: {e}; the frame is dropped");'
}
