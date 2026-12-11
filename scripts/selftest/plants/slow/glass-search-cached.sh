# M98/T98.27 (tier: slow, it needs an adapter). The GPU searches a glass
# blur's windows once per blur value: with the kept windows never looked
# up, two panels over 30 frames search 60 times against 2.
CHECK='FULGURITE_REQUIRE_GPU=1 cargo test -q -p fulgurite-wgpu --test glass_parity a_glass_blur_is_searched_once'
EXPECT='the windows were searched 60 times for two blur values'
plant() {
    replace crates/fulgurite-wgpu/src/lib.rs \
        '.find(|(b, s, _)| *b == key && *s == side) {' \
        '.find(|(b, s, _)| *b == key && *s == side && false) { // PLANTED: never kept'
}
