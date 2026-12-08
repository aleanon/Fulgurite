# M99/T99.12, R-n-text-5 (tier: build, it runs a test). The shaper's
# CRLF merge reverted: with a right-to-left character present, a CR
# followed by LF ends a paragraph and the LF ends a second, so "a\r\na"
# breaks twice under Complex, which the right-to-left sweep names.
CHECK='cargo test -q -p fulgurite-shell --features shaping,fonts --test line_ends with_a_right_to_left'
EXPECT='complex: "a\\r\\na" broke 2 times, want 1'
plant() {
    replace crates/fulgurite-text/src/lib.rs \
        "(c == '\\r' && chars.peek().is_some_and(|&(_, n)| n == '\\n'))" \
        "false"
}
