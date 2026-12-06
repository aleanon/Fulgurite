# M96/T96.4 (R-j-critic-2), moved to the index by M98/T98.13 (tier:
# build). PullToRefresh ignored PointerCancel, and a cancelled pull
# refreshed on the next tap. Dropping its arm must be refused by name.
CHECK='cargo test -q -p fulgurite-source-index --test pointer_cancel'
EXPECT='nav\.rs:[0-9]+ `PullToRefresh::on_event` receives a release and names no cancel'
plant() {
    replace crates/fulgurite-widgets/src/nav.rs 'Event::PointerCancel { .. } => {
                let held' 'Event::Leave => {
                let held'
}
