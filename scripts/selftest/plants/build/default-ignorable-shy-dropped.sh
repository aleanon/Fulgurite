# M99/T99.11, R-n-text-4 (tier: build, it runs a test). The soft hyphen
# taken out of core's generated Default_Ignorable_Code_Point table (its
# row made U+00AE's, so the array keeps its length): the
# fontdue path lays it out as the face's hyphen again, and the gate,
# whose domain is the UCD file and not the predicate, names it.
CHECK='cargo test -q -p fulgurite-shell --features shaping,fonts --test default_ignorable'
EXPECT='dejavu, basic: [0-9]+ mismatches, first \["U\+00AD'
plant() {
    replace crates/fulgurite/src/ucd.rs '    (0x00AD, 0x00AD),' '    (0x00AE, 0x00AE),'
}
