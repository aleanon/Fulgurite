# M97/T97.14 (R-k-core-style-lss-5), moved to the behaviour by M98/T98.8
# (tier: build): `List::arena_mut` rewritten as `items.first().map(..)`,
# with no `?` and no `None`, hides the template while the list is empty.
CHECK='cargo test -q -p fulgurite-widgets --test arena_owners'
EXPECT='an empty `List` answers its arenas differently'
plant() {
    replace crates/fulgurite/src/hatch.rs '        let List { arena, .. } = self;
        arena.ensure_style(W::SEEDS);
        Some(crate::arena::ArenaMut {
            table: W::SUB_TABLE,
            style: arena.style_mut(),
            seeds: W::SEEDS,
            looks: None,
            #[cfg(feature = "rich-style")]
            classed: None,
        })' '        let List { arena, items, .. } = self;
        items.first().map(|_| {
            arena.ensure_style(W::SEEDS);
            crate::arena::ArenaMut {
                table: W::SUB_TABLE,
                style: arena.style_mut(),
                seeds: W::SEEDS,
                looks: None,
                #[cfg(feature = "rich-style")]
                classed: None,
            }
        })'
}
