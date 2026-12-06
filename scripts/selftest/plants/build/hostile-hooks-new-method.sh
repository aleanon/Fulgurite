# M98/T98.4's index half, rule 13 (tier: build): a `Node` method added to
# the core with a provided body is named until the hostile overrides it.
CHECK='cargo test -q -p fulgurite-source-index --test hostile_hooks'
EXPECT='`Node::planted_hook` is a hook a widget writes and `Hostile` leaves it'
plant() {
    replace crates/fulgurite/src/widget.rs '    fn virtualizes(&self) -> bool {' '    /// PLANTED.
    fn planted_hook(&self) -> bool {
        false
    }
    fn virtualizes(&self) -> bool {'
}
