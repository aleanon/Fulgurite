# M57/A17 (widget-audit X9): a widget whose Node impl has no `observe`
# publishes GenericContainer with no value. Renaming Slider's observe is
# the one-line form of forgetting it. (M91/T91.53, R-scripts-gates-9.)
CHECK='./scripts/check_observe.sh'
EXPECT='no observe: crates/fulgurite-widgets/src/slider.rs: Slider'
plant() {
    replace crates/fulgurite-widgets/src/slider.rs '    fn observe(' '    fn observe_planted('
}
