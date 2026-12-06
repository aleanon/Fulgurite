# M98/T98.6's index half, rule 13 (tier: build, it compiles the index): a
# split at '\n' alone in a widget is named.
CHECK='cargo test -q -p fulgurite-source-index --test line_breaks'
EXPECT="input\.rs:[0-9]+ '\\\\n' in \`first_line\`"
plant() {
    append crates/fulgurite-widgets/src/input.rs 'pub(crate) fn first_line(s: &str) -> &str {
    s.split('"'"'\n'"'"').next().unwrap_or("")
}'
}
