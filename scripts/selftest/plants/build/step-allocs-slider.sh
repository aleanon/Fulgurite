# M98/T98.28 (tier: build). Every catalogue node that takes a step action
# is held to 0 allocations and 0 frees: one `format!` on the slider's
# Increment, a kind the sweep was not written for, is named by its path.
CHECK='cargo test -q -p fulgurite-widgets --test step_allocs'
EXPECT='slider #Slider: Increment/Decrement: allocs 20 frees 20'
plant() {
    replace crates/fulgurite-widgets/src/slider.rs \
        '            Event::Action { action: fulgurite::Action::Increment, .. } => {
                let v = self.value + self.step;' \
        '            Event::Action { action: fulgurite::Action::Increment, .. } => {
                // PLANTED: one heap allocation a step.
                core::hint::black_box(alloc::format!("{}", self.step));
                let v = self.value + self.step;'
}
