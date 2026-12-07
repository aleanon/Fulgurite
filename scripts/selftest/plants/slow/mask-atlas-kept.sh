# M98/T98.26 (tier: slow, it needs an adapter). The glyph and path
# atlases give back a peak after quiet whole-surface draws: with the
# settle step returning at once, one 4K frame of 400 px text keeps 2048²
# of glyphs through 1,000 small frames, named.
CHECK='FULGURITE_REQUIRE_GPU=1 cargo test -q -p fulgurite-wgpu --test atlas_shrink the_mask_atlases_give_back'
EXPECT='the glyph atlas kept its peak: 2048² after 1,000 small frames'
plant() {
    replace crates/fulgurite-wgpu/src/lib.rs \
        '    fn settle_mask_atlases(&mut self) {
        if !std::mem::take(&mut self.drew_whole) {' \
        '    fn settle_mask_atlases(&mut self) {
        if true || !std::mem::take(&mut self.drew_whole) { // PLANTED: never settles'
}
