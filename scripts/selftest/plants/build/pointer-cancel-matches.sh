# M98/T98.13, R-m-gates-3 (tier: build). R7's `on_event` reading the
# release through `matches!(ev, Event::PointerUp { x: _, y: _, button: _ })`:
# a macro's tokens, which the index reads by identifier.
CHECK='cargo test -q -p fulgurite-source-index --test pointer_cancel'
EXPECT='drag\.rs:[0-9]+ `Plant::on_event` receives a release and names no cancel'
plant() {
    append crates/fulgurite/src/drag.rs 'pub struct Plant { held: bool }
impl Plant {
    pub fn on_event(&mut self, ev: &Event) -> bool {
        if matches!(ev, Event::PointerUp { x: _, y: _, button: _ }) { self.held = false; return true; }
        false
    }
}'
}
