# M97/T97.9 (R-k-gates-2): `let _took = f()` binds the answer to a name the
# compiler lets go unread, so no lint reads it. Written over a multi-line
# call at the node clock, it must be refused by name.
CHECK='./scripts/check_dispatch_marks.sh'
EXPECT='driver\.rs:[0-9]+: `clock` discards what `deliver` answered \(`?let _name =`?\)'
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
