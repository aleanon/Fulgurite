# M96/T96.1 (R-j-frame-1), moved to the index by M98/T98.10 (tier: build):
# the re-hover threw `dispatch_now`'s answer away. A bare call is a
# statement, which is not a listed shape of use.
CHECK='cargo test -q -p fulgurite-source-index --test dispatch_answers'
EXPECT='driver\.rs:[0-9]+: `intake` discards what `dispatch_now` answered \(a statement\)'
plant() {
    replace crates/fulgurite/src/driver.rs 'if moved && self.dispatch_now(p, &Event::PointerMove { x: at.x, y: at.y }, consumed) {' 'self.dispatch_now(p, &Event::PointerMove { x: at.x, y: at.y }, consumed);
                if moved {'
}
