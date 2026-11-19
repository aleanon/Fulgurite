# M92/T92.40 (R-g-emb-3): a range slice of a `str` links the message for
# its boundary panic -- `slice_error_fail`, `escape_debug_ext`,
# `is_printable` and its tables, 3.6 KB of `.text` on `release` -- into a
# firmware whose handler shows nothing. The class is bound 0 and must
# fire by name in the interactive binary, the one that links the editor.
#
# Like float formatting (text-float-fmt.sh) it is nearly invisible on the
# gated `size` profile: two stubs, +140 B, far under the ceiling. So the
# count is what catches it, mostly from the names build.
CHECK='./scripts/check_text.sh'
EXPECT='firmware_interactive: str-panic symbols [1-9][0-9]* \(bound 0\)'
plant() {
    replace crates/fulgurite-widgets/src/edit.rs \
        's.get(..at)?.char_indices().next_back().map(|(i, _)| i)' \
        's[..at].char_indices().next_back().map(|(i, _)| i)'
}
