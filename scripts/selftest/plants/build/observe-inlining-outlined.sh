# R-scripts-gates-R1 (M91/T91.53, optional, S4): check_observe_inlining.sh
# had no standing positive control -- its nm pattern was shown to match
# at T35.0 and under T35.1's injection, in scratch commits nothing re-runs.
# `#[inline(never)]` on Label's layout leaves a standalone
# `<Label<S> as fulgurite::widget::Node>::layout` symbol in every build,
# which is exactly what the pattern exists to see; a rename that broke the
# pattern would turn this plant green.
CHECK='./scripts/check_observe_inlining.sh'
EXPECT='FAIL (plain|second|a11y)/(list|repeat): a row widget.s layout/paint is not inlined'
plant() {
    replace crates/fulgurite-widgets/src/ops.rs \
        $'impl<S: TextStorage> Node for Label<S> {\n    fn layout(' \
        $'impl<S: TextStorage> Node for Label<S> {\n    #[inline(never)]\n    fn layout('
}
