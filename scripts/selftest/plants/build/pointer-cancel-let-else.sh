# M97/T97.10 (R-k-gates-3), moved to the index by M98/T98.13 (tier:
# build). A `let .. else` over the release, in a helper's `feed`, with no
# cancel arm.
CHECK='cargo test -q -p fulgurite-source-index --test pointer_cancel'
EXPECT='planted\.rs:[0-9]+ `Gesture::feed` receives a release and names no cancel'
plant() {
    write crates/fulgurite/src/planted.rs 'impl Gesture {
    pub fn feed(&mut self, ev: &crate::Event) -> bool {
        let crate::Event::PointerUp { x, y, button: _ } = *ev else {
            return false;
        };
        self.end = Some((x, y));
        true
    }
}'
}
