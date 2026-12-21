# M97/T97.14 (R-k-core-style-lss-5), moved to the behaviour by M98/T98.8
# (tier: build): `List::arena_mut` answering its arena only while it holds
# rows, with a tail `None` -- a spelling the M96 scan passed.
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
        if items.len() > 0 {
            arena.ensure_style(W::SEEDS);
            Some(crate::arena::ArenaMut {
                table: W::SUB_TABLE,
                style: arena.style_mut(),
                seeds: W::SEEDS,
                looks: None,
                #[cfg(feature = "rich-style")]
                classed: None,
            })
        } else {
            None
        }'
}
