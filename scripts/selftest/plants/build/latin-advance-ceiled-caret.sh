# M99/T99.14, R-n-text-6 (tier: build, it runs a test). fontdue's caret
# pen ceiled again (`shape_into`, the base's rule) while its glyphs stay on
# the rounded fractional pen: every caret of a Latin string moves when one
# shaped character is appended, and the gate names the largest.
CHECK='cargo test -q -p fulgurite-shell --features shaping,fonts --test latin_advance'
EXPECT='pinned: a caret moves [0-9.]+ px when a shaped character is appended'
plant() {
    replace crates/fulgurite-shell/src/text.rs '                pen += advance(faces.get(g.font_index).0, g.key.glyph_index, px);' '                pen += advance(faces.get(g.font_index).0, g.key.glyph_index, px).ceil();'
}
