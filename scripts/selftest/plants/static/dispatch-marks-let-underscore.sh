# M97/T97.9 (R-k-gates-2): `let _: bool = f()` over the context request.
# Clippy's `let_underscore_must_use` refuses it where the module denies it;
# the scan refuses it in every module, by name.
CHECK='./scripts/check_dispatch_marks.sh'
EXPECT='driver\.rs:[0-9]+: `[a-z_]+` discards what `request_context_at` answered \(`?let _: T =`?\)'
plant() {
    replace crates/fulgurite/src/driver.rs 'if pass::request_context_at(p.app, p.states, p.input, &self.overlays, _at, &mut consumed) {' 'let _: bool = pass::request_context_at(p.app, p.states, p.input, &self.overlays, _at, &mut consumed);
                if false {'
}
