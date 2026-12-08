# M99/T99.9, R-n-text-2 (tier: build, it runs a test). The shaper's
# cluster face withheld from a cluster holding a variation selector: the
# selector goes to the primary face and its base to a script fallback, so
# the cluster is shaped as two runs and the base face never sees the
# selector (a Hebrew letter loses the glyph its face gives the pair),
# which the sweep names by code point.
CHECK='cargo test -q -p fulgurite-shell --features shaping,fonts --test cluster_face every_extending'
EXPECT='U\+FE0[0-9A-F] after U\+05E9: glyphs \[\(2, 96\)\], want face 2 alone'
plant() {
    replace crates/fulgurite-text/src/lib.rs \
        "        let mut chars = g.chars();
        let first = chars.next()?;" \
        "        if g.chars().any(|c| matches!(c, '\\u{fe00}'..='\\u{fe0f}')) {
            return None;
        }
        let mut chars = g.chars();
        let first = chars.next()?;"
}
