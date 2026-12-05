# M97/T97.10 (R-k-gates-3): the review's plant. A receiver whose release is
# an `if let` naming every field, with no cancel arm, was not listed
# (release sites 20 -> 21, not 22). It must be named.
CHECK='./scripts/check_pointer_cancel.sh'
EXPECT='planted\.rs:[0-9]+ `Planted::on_event` handles a release and not a cancel'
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
