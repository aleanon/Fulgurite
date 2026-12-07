# M98/T98.27 (tier: build). The narrowed window search is held to the
# quadratic one it replaced, kept in the test: a narrowing that skips one
# valid candidate (`q` up to `p`, not `p + 2`) answers differently on 202
# of 467 plans.
CHECK='cargo test -q -p fulgurite-shell --test glass_blur the_narrowed_window_search'
EXPECT='the narrowed search answers differently'
plant() {
    replace crates/fulgurite-shell/src/software.rs \
        '        for q in (lo..=(p + 2).min(max)).step_by(2) {' \
        '        for q in (lo..=p.min(max)).step_by(2) { // PLANTED: one candidate short'
}
