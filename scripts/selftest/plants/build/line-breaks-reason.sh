# M98/T98.6's index half, rule 13 (tier: build): a site whose function
# loses its reason is named.
CHECK='cargo test -q -p fulgurite-source-index --test line_breaks'
EXPECT="textarea\.rs:[0-9]+ '\\\\n' in \`move_home\`"
plant() {
    sub crates/fulgurite-widgets/src/textarea.rs '(    pub fn move_home\(&mut self\) -> bool \{\n)        // line-break:' '\1        //'
}
