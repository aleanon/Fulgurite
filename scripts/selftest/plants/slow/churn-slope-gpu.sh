# M99/T99.21, R-n-gates-1 (tier: slow, it needs an adapter and runs the
# GPU's churn gate, about 22 s): one heap allocation a frame, a 64 B box
# pushed into a list nothing empties. Twice the warm heap passed it
# (1.319x); the slope reads about 78 B a frame against 16.
CHECK='cargo test -q -p fulgurite-wgpu --test churn'
EXPECT='CPU heap grew [0-9.]+ B a frame \(bound 16\)'
plant() {
    replace crates/fulgurite-wgpu/src/lib.rs \
        '    pub fn draw(&mut self, list: &DisplayList, damage: Option<Rect>, page: Option<(Color, Rect)>) {' \
        '    pub fn draw(&mut self, list: &DisplayList, damage: Option<Rect>, page: Option<(Color, Rect)>) {
        // PLANTED: one 64 B allocation kept a frame.
        { static KEPT: std::sync::Mutex<Vec<Box<[u8; 64]>>> = std::sync::Mutex::new(Vec::new()); KEPT.lock().unwrap().push(Box::new([7; 64])); }'
}
