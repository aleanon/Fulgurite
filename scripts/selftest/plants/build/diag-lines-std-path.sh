# M98/T98.34, R-m-close-8 (tier: build). The shell's no-face line spelled
# with a qualified path, `std::eprintln!`: the macro is matched by its
# last segment, by name.
CHECK='cargo test -q -p fulgurite-source-index --test diagnostic_lines'
EXPECT='text\.rs:[0-9]+ `eprintln!`: a print outside the program'"'"'s diagnostic hook'
plant() {
    replace crates/fulgurite-shell/src/text.rs \
        '                say(&format!("fulgurite: no face for {:?} — falling back to block glyphs", source.primary));' \
        '                std::eprintln!("fulgurite: no face for {:?} — falling back to block glyphs", source.primary);'
}
