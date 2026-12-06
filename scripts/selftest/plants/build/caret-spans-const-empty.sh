# M98/T98.12, R-m-widgets-text-4 (tier: build). `Selectable` passes a
# `const` empty slice for its ends: not the text `&[]`, so the old scan read
# it as ends. A const is not a shape of correct use (rule 2).
CHECK='cargo test -q -p fulgurite-source-index --test caret_spans'
EXPECT='selectable\.rs:[0-9]+ `tint_rows` passes no line ends to caret::spans: `NO_ENDS`, a const or static'
plant() {
    replace crates/fulgurite-widgets/src/selectable.rs 'crate::caret::spans(&self.clusters, sel, &self.line_ends, 0, &mut f);' 'crate::caret::spans(&self.clusters, sel, NO_ENDS, 0, &mut f);'
    append crates/fulgurite-widgets/src/selectable.rs 'const NO_ENDS: &[f32] = &[];'
}
