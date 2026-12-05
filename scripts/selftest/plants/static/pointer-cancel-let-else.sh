# M97/T97.10 (R-k-gates-3): a `let .. else` over the release, in a helper's
# `feed`, with no cancel arm.
CHECK='./scripts/check_pointer_cancel.sh'
EXPECT='planted\.rs:[0-9]+ `Gesture::feed` handles a release and not a cancel'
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
