# M99/T99.21, R-n-gates-1 (tier: build, it compiles and runs the canvas's
# churn gate, about 8 s): one heap allocation a frame, a 64 B box pushed
# into a list nothing empties. Twice the warm heap passed it (1.200x);
# the slope reads about 76 B a frame against 16.
CHECK='cargo test -q -p fulgurite-shell --features fonts --test churn'
EXPECT='the canvas.s live heap grew [0-9.]+ B a frame over [0-9]+ frames, over 16 B a frame'
plant() {
    replace crates/fulgurite-shell/src/software.rs \
        "    fn render_scene(&mut self, mut scene: Scene<'_>) {" \
        "    fn render_scene(&mut self, mut scene: Scene<'_>) {
        // PLANTED: one 64 B allocation kept a frame.
        { static KEPT: std::sync::Mutex<Vec<Box<[u8; 64]>>> = std::sync::Mutex::new(Vec::new()); KEPT.lock().unwrap().push(Box::new([7; 64])); }"
}
