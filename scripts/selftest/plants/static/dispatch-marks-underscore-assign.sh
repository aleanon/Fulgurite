# M97/T97.9 (R-k-gates-2): `_ = f()` throws a `#[must_use]` answer away
# and no lint reads it (neither rustc's `unused_must_use` nor clippy's
# `let_underscore_must_use`). Written at a site the other plants do not
# touch, with a `pass::` receiver, it must be refused by name.
CHECK='./scripts/check_dispatch_marks.sh'
EXPECT='hooks\.rs:[0-9]+: `after_dispatch` discards what `deliver` answered \(`?_ =`?\)'
plant() {
    replace crates/fulgurite-shell/src/hooks.rs 'let took = pass::deliver(cx.app, node, Event::Visibility { visible }, cx.input.mods, None, consumed);' '_ = pass::deliver(cx.app, node, Event::Visibility { visible }, cx.input.mods, None, consumed);
                let took = false;'
}
