# M98/T98.7 (tier: build). The index names a trait by its path's first
# segment, so `impl fulgurite::widget::Node for X` reads as `fulgurite` --
# R7's qualified spelling (R-m-gates-2, R-m-core-style-lss-1). The
# self-test must name the qualified fixture as missed.
CHECK='cargo test -q -p fulgurite-source-index --test index'
EXPECT='`impl Node for Qualified` not found'
plant() {
    replace tools/source-index/src/lib.rs \
        'let trait_name = i.trait_.as_ref().and_then(|(_, p, _)| resolve(self.file, p).last().cloned());
        let self_name' \
        'let trait_name = i.trait_.as_ref().and_then(|(_, p, _)| p.segments.first().map(|s| s.ident.to_string()));
        let self_name'
}
