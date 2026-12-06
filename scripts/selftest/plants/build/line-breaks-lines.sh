# M98/T98.6's index half, rule 13 (tier: build): `str::lines`, whose
# breaks are its own, is a site.
CHECK='cargo test -q -p fulgurite-source-index --test line_breaks'
EXPECT="input\.rs:[0-9]+ \`\.lines\(\)\` in \`count_lines\`"
plant() {
    append crates/fulgurite-widgets/src/input.rs 'pub(crate) fn count_lines(s: &str) -> usize {
    s.lines().count()
}'
}
