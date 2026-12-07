# M98/T98.26 (tier: slow, it needs an adapter). Quiet is judged over what
# is live on screen: with every draw counted as one of the whole surface,
# 300 draws over a corner shrink the atlases the big page still needs.
CHECK='FULGURITE_REQUIRE_GPU=1 cargo test -q -p fulgurite-wgpu --test atlas_shrink partial_draws_over_a_corner'
EXPECT='partial draws shrank an atlas the screen needs'
plant() {
    replace crates/fulgurite-wgpu/src/lib.rs \
        '        if !std::mem::take(&mut self.drew_whole) {
            return;
        }' \
        '        let _ = std::mem::take(&mut self.drew_whole); // PLANTED: every draw is whole'
}
