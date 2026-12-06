# M98/T98.13, R-m-gates-3 (tier: build). A release inside an `Option`
# pattern naming every field, `Some(Event::PointerUp { x, y, button }) =>`,
# in a function handed an `Event` by parameter (not an `on_event`).
CHECK='cargo test -q -p fulgurite-source-index --test pointer_cancel'
EXPECT='drag\.rs:[0-9]+ `settle` receives a release and names no cancel'
plant() {
    append crates/fulgurite/src/drag.rs 'pub fn settle(ev: Option<&Event>) -> Option<(f32, f32)> {
    match ev.copied() {
        Some(Event::PointerUp { x, y, button }) => { let _ = button; Some((x, y)) }
        _ => None,
    }
}'
}
