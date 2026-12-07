# M99/T99.27, R-n-core-1 (tier: build, it runs the matrix). `Repeat`'s
# wheel arm comparing its clamped target with the raw offset, as before
# the fix: the raw offset is kept past the end (T27.10), so after the rows
# shrank below the viewport the first wheel was taken with nothing moved.
# The consumed column's shrunk repeater is the member that sees it.
CHECK='cargo test -q -p fulgurite-widgets --test event_matrix -- --exact consumed'
EXPECT='Consumed x Ev\(Scroll\): [0-9]+ failures, first: repeat #core-repeat shrunk to 1 row: a wheel of -?[0-9]+: taken by repeat #core-repeat and the frame did not change'
plant() {
    replace crates/fulgurite/src/repeat.rs \
        '                let off = self.offset(self.viewport);
                let want = crate::num::clamp(off - dy, 0.0, self.max_scroll(self.viewport));
                if want == off {' \
        '                let want = crate::num::clamp(self.scroll - dy, 0.0, self.max_scroll(self.viewport));
                if want == self.scroll {'
}
