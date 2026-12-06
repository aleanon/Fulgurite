# M97/T97.9 (R-k-gates-2), moved to the index by M98/T98.10 (tier: build):
# `let _: bool = f()` over the context request.
CHECK='cargo test -q -p fulgurite-source-index --test dispatch_answers'
EXPECT='driver\.rs:[0-9]+: `[a-z_]+` discards what `request_context_at` answered \(`let _ : bool`\)'
plant() {
    replace crates/fulgurite/src/driver.rs 'if pass::request_context_at(p.app, p.states, p.input, &self.overlays, _at, &mut consumed) {' 'let _: bool = pass::request_context_at(p.app, p.states, p.input, &self.overlays, _at, &mut consumed);
                if false {'
}
