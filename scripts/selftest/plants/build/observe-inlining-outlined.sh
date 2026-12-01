# R-scripts-gates-R1 (M91/T91.53, optional, S4): check_observe_inlining.sh
# had no standing positive control -- its nm pattern was shown to match
# at T35.0 and under T35.1's injection, in scratch commits nothing re-runs.
# `#[inline(never)]` on Label's layout leaves a standalone
# `<Label<S> as fulgurite::widget::Node>::layout` symbol in every build,
# which is exactly what the pattern exists to see; a rename that broke the
# pattern would turn this plant green. Anchored on the label's
# `style_state` (M64/T64.8 put it first in the impl, which made the old
# `{\n    fn layout(` anchor miss: 'edit did not apply' at 12602ed8).
CHECK='./scripts/check_observe_inlining.sh'
EXPECT='FAIL (plain|second|a11y)/(list|repeat): a row widget.s layout/paint is not inlined'
plant() {
    replace crates/fulgurite-widgets/src/ops.rs \
        $'the only state a label has.\n    #[cfg(feature = "std")]\n    fn style_state(&self) -> fulgurite::style::StateSet {\n        self.classes.state()\n    }\n\n    fn layout(' \
        $'the only state a label has.\n    #[cfg(feature = "std")]\n    fn style_state(&self) -> fulgurite::style::StateSet {\n        self.classes.state()\n    }\n\n    #[inline(never)]\n    fn layout('
}
