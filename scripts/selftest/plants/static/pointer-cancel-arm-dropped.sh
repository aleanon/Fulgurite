# M96/T96.4 (R-j-critic-2): PullToRefresh ignored PointerCancel, and a
# cancelled pull refreshed on the next tap. Dropping its arm must be
# refused by name.
CHECK='./scripts/check_pointer_cancel.sh'
EXPECT='nav\.rs:[0-9]+ `PullToRefresh::on_event` handles a release and not a cancel'
plant() {
    replace crates/fulgurite-widgets/src/nav.rs 'Event::PointerCancel { .. } => {
                let held' 'Event::Leave => {
                let held'
}
