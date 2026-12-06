# M98/T98.15, R-m-gates-5 (tier: build, it runs the alloc gate with
# `session`). A take-and-free on one host entry's own path, which no
# per-frame arm calls on its own: `Session::next_deadline_ms` allocating a
# buffer and dropping it. Its arm names it, against a bound of 0.
CHECK='cargo test -q -p fulgurite-shell --features session --test alloc_gate every_host_entry'
EXPECT='next_deadline_ms: allocs 40 frees 40, bound 0 and 0'
plant() {
    replace crates/fulgurite-shell/src/session.rs '    fn next_deadline_ms(&mut self) -> Option<f32> {
        self.deadline()' '    fn next_deadline_ms(&mut self) -> Option<f32> {
        core::hint::black_box(Vec::<u8>::with_capacity(8));
        self.deadline()'
}
