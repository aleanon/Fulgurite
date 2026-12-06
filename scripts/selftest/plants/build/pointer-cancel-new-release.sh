# M96/T96.4 (R-j-critic-2), moved to the index by M98/T98.13 (tier:
# build). The family is found, not listed: a new widget whose on_event
# commits on a release, with no cancel arm and no reason, must be named.
CHECK='cargo test -q -p fulgurite-source-index --test pointer_cancel'
EXPECT='planted\.rs:[0-9]+ `Planted::on_event` receives a release and names no cancel'
plant() {
    write crates/fulgurite-widgets/src/planted.rs 'impl Node for Planted {
    fn on_event(&mut self, ev: &Event, cx: &EventCtx) -> bool {
        match ev {
            Event::PointerDown { .. } => { self.held = true; true }
            Event::PointerUp { .. } => core::mem::take(&mut self.held),
            _ => false,
        }
    }
}'
}
