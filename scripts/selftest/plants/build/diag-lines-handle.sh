# M98/T98.34, R-m-close-8 (tier: build). A live `.lss` error written to
# the stderr handle rather than with a macro: the path call
# `std::io::stderr()` is a site, by name.
CHECK='cargo test -q -p fulgurite-source-index --test diagnostic_lines'
EXPECT='program\.rs:[0-9]+ `std::io::stderr\(\)`: a print outside the program'"'"'s diagnostic hook'
plant() {
    replace crates/fulgurite-shell/src/program.rs \
        '            say(&format!("fulgurite: {e}\n  (drawing with the sheet this build compiled in)"));' \
        '            let _ = std::io::Write::write_all(&mut std::io::stderr(), format!("fulgurite: {e}\n").as_bytes());'
}
