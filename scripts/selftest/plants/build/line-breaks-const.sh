# M98/T98.6's index half, rule 13 (tier: build): a line break given a
# name at item level is a site too.
CHECK='cargo test -q -p fulgurite-source-index --test line_breaks'
EXPECT="input\.rs:[0-9]+ '\\\\u\{2028\}' in \`\`"
plant() {
    append crates/fulgurite-widgets/src/input.rs 'pub(crate) const PLANTED_SEP: char = '"'"'\u{2028}'"'"';'
}
