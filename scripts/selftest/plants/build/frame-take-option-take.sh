# M98/T98.15, R-m-platform-4 (tier: build). R7's `.take()` on an
# `Option<Vec<_>>` field: the buffer leaves with the Option's value.
CHECK='cargo test -q -p fulgurite-source-index --test frame_take'
EXPECT='hooks\.rs:[0-9]+ `flush` takes `self \. pending` \(Option::take\)'
plant() {
    append crates/fulgurite-shell/src/hooks.rs 'pub struct PlantedQueue {
    pending: Option<Vec<u32>>,
}
impl PlantedQueue {
    pub fn flush(&mut self) -> usize {
        self.pending.take().map_or(0, |v| v.len())
    }
}'
}
