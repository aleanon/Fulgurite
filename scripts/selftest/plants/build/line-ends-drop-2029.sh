# M98/T98.6, R-m-widgets-text-1 (tier: build, it runs a test). The line
# ending predicate without U+2029: the core measurers follow it, the
# desktop's two do not (they break by fontdue's and unicode_linebreak's
# rules), so the sweep over the Basic Multilingual Plane names the
# character each of them breaks at that the predicate no longer does.
CHECK='cargo test -q -p fulgurite-shell --features shaping,fonts --test line_ends every_measurer'
EXPECT='basic: breaks where the predicate does not say \["U\+2029"\]'
plant() {
    replace crates/fulgurite/src/text.rs \
        "'\\u{85}' | '\\u{2028}' | '\\u{2029}')" \
        "'\\u{85}' | '\\u{2028}')"
}
