# M98/T98.34, R-m-platform-3 (tier: build). K82d's path-mask line printed
# on stderr, as before the fix, by name.
CHECK='cargo test -q -p fulgurite-source-index --test diagnostic_lines'
EXPECT='gpu\.rs:[0-9]+ `eprintln!`: a print outside the program'"'"'s diagnostic hook'
plant() {
    replace crates/fulgurite-winit/src/gpu.rs \
        '            (self.say)(&k82d_line(stats.path_texels, stats.path_masks));' \
        '            eprintln!("{}", k82d_line(stats.path_texels, stats.path_masks));'
}
