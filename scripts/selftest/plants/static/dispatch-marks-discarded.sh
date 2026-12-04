# M96/T96.1 (R-j-frame-1): the re-hover threw `dispatch_now`'s answer away,
# so what consumed it was never marked. Putting the bare call back must be
# refused by name.
CHECK='./scripts/check_dispatch_marks.sh'
EXPECT='driver\.rs:[0-9]+: `intake` discards what `dispatch_now` answered'
plant() {
    replace crates/fulgurite/src/driver.rs 'if moved && self.dispatch_now(p, &Event::PointerMove { x: at.x, y: at.y }, consumed) {' 'self.dispatch_now(p, &Event::PointerMove { x: at.x, y: at.y }, consumed);
                if moved {'
}
