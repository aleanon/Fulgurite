# M98/T98.10, R-m-core-frame-3 (tier: build): a function that returns the
# answer without `#[must_use]` lets every caller discard it as `_ = f()`,
# which rustc and clippy pass. Refused unless it is `#[must_use]` (and then
# its callers are judged) or RETURNS names it with its reason.
CHECK='cargo test -q -p fulgurite-source-index --test dispatch_answers'
EXPECT='`relay` discards what `dispatch_now` answered \(returned by `Relay::relay`, which is not #\[must_use\]'
plant() {
    write crates/fulgurite/src/planted_relay.rs 'impl Relay {
    pub fn relay(&mut self, p: &mut Parts, ev: &Event, consumed: &mut Consumed) -> bool {
        self.driver.dispatch_now(p, ev, consumed)
    }
}'
}
