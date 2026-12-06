# M97/T97.9 (R-k-gates-2), moved to the index by M98/T98.10 (tier: build):
# `let _took = f()` binds the answer to a name the compiler lets go
# unread, written over a multi-line call at the node clock.
CHECK='cargo test -q -p fulgurite-source-index --test dispatch_answers'
EXPECT='driver\.rs:[0-9]+: `clock` discards what `deliver` answered \(`let _took`\)'
plant() {
    replace crates/fulgurite/src/driver.rs 'if pass::deliver(p.app, n, ev, p.input.mods, trap, &mut consumed) {
            self.mark_consumed::<A>(&consumed, 0);' 'let _took = pass::deliver(
            p.app,
            n,
            ev,
            p.input.mods,
            trap,
            &mut consumed,
        );
        if false {
            self.mark_consumed::<A>(&consumed, 0);'
}
