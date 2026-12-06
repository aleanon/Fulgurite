# M98/T98.10, R-m-core-frame-3 (tier: build): R7's spelling `let _ = !f()`, which
# check_dispatch_marks.sh, rustc's `unused_must_use` and clippy's
# `let_underscore_must_use` all read as a use. Not a listed shape of use.
CHECK='cargo test -q -p fulgurite-source-index --test dispatch_answers'
EXPECT='driver\.rs:[0-9]+: `intake` discards what `dispatch_now` answered \(`let _`\)'
plant() {
    replace crates/fulgurite/src/driver.rs 'let took = self.dispatch_now(p, &ev, consumed);' 'let _ = !self.dispatch_now(p, &ev, consumed);
            let took = false;'
}
