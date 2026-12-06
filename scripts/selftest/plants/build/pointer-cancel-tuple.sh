# M98/T98.13, R-m-gates-3 (tier: build, it compiles the index). R7's plant:
# a `feed` whose release is a pattern naming every field inside a tuple,
# `(Some(Event::PointerUp { x, y, button: _ }), true) =>`, with no cancel.
# check_pointer_cancel.sh's pattern regex never read it as a release.
CHECK='cargo test -q -p fulgurite-source-index --test pointer_cancel'
EXPECT='drag\.rs:[0-9]+ `Plant::feed` receives a release and names no cancel'
plant() {
    append crates/fulgurite/src/drag.rs 'pub struct Plant { held: Option<(f32, f32)> }
impl Plant {
    pub fn feed(&mut self, ev: Option<&Event>, live: bool) -> bool {
        match (ev.copied(), live) {
            (Some(Event::PointerUp { x, y, button: _ }), true) => { self.held = Some((x, y)); true }
            _ => false,
        }
    }
}'
}
