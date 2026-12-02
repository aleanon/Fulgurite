# M94/T94.15 (R-h-gates-3): a gate line that selects its test by name and
# does not check that it ran one. A renamed test then runs `0 passed; N
# filtered out` and exits 0. Planted as `threads`' banded line stood.
CHECK='./scripts/check_filtered_tests.sh'
EXPECT='justfile:[0-9]+: `cargo test` selects by name \(a_store_with_no_image_drawn_still_bands\)'
plant() {
    replace justfile \
        './scripts/tests_ran.sh cargo test -q -p fulgurite-shell --features threads,fonts,raster-counters --test banded a_store_with_no_image_drawn_still_bands' \
        'cargo test -q -p fulgurite-shell --features threads,fonts,raster-counters --test banded a_store_with_no_image_drawn_still_bands'
}
