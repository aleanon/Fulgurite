# M98/T98.6's index half, rule 13 (tier: build): a CR LF in a macro's
# tokens is a site.
CHECK='cargo test -q -p fulgurite-source-index --test line_breaks'
EXPECT='input\.rs:[0-9]+ "\\r\\n" in a macro in `crlf`'
plant() {
    append crates/fulgurite-widgets/src/input.rs 'pub(crate) fn crlf(s: &str) -> bool {
    matches!(s, "\r\n")
}'
}
