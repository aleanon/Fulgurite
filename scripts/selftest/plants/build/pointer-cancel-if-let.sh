# M97/T97.10 (R-k-gates-3), moved to the index by M98/T98.13 (tier:
# build). A receiver whose release is an `if let` naming every field, with
# no cancel arm.
CHECK='cargo test -q -p fulgurite-source-index --test pointer_cancel'
EXPECT='planted\.rs:[0-9]+ `Planted::on_event` receives a release and names no cancel'
plant() {
    write crates/fulgurite-widgets/src/planted.rs 'impl Node for Planted {
    fn on_event(&mut self, ev: &Event, cx: &EventCtx) -> bool {
        if let Event::PointerUp { x, y, button } = *ev {
            let _ = (x, y, button, cx);
            self.held = false;
            return true;
        }
        false
    }
}'
}
