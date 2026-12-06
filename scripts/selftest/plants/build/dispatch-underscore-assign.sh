# M97/T97.9 (R-k-gates-2), moved to the index by M98/T98.10 (tier: build):
# `_ = f()`, which neither rustc nor clippy reads.
CHECK='cargo test -q -p fulgurite-source-index --test dispatch_answers'
EXPECT='hooks\.rs:[0-9]+: `after_dispatch` discards what `deliver` answered \(`_ =`\)'
plant() {
    replace crates/fulgurite-shell/src/hooks.rs 'let took = pass::deliver(cx.app, node, Event::Visibility { visible }, cx.input.mods, None, consumed);' '_ = pass::deliver(cx.app, node, Event::Visibility { visible }, cx.input.mods, None, consumed);
                let took = false;'
}
