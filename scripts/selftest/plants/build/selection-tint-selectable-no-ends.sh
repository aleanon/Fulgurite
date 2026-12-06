# M98/T98.12, R-m-widgets-text-4 (tier: build, it shapes the catalogue
# under the pinned face). The behaviour the caret-spans scan is paired
# with: `Selectable` passing `&[]` for its ends leaves the last glyph of
# every wrapped line untinted (R-j-text-2), and the sweep -- membership by
# Ctrl+A, the reference the pixels -- names it at width 40 (ink 4 to 13 px
# past the tint, bound 2; the clean tree reads at most 1).
CHECK='cargo test -q -p fulgurite-shell --features fonts --test selection_tint_sweep'
EXPECT='#Selectable \(node [0-9]+\) at width 40: the line in rows [0-9]+\.\.[0-9]+: ink to x [0-9]+, tint to x [0-9.]+ -- its last glyph is not tinted'
plant() {
    replace crates/fulgurite-widgets/src/selectable.rs 'crate::caret::spans(&self.clusters, sel, &self.line_ends, 0, &mut f);' 'crate::caret::spans(&self.clusters, sel, &[], 0, &mut f);'
}
