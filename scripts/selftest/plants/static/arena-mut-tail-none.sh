# M97/T97.14 (R-k-core-style-lss-5): `List::arena_mut` rewritten to answer
# its arena only while it holds rows, with a tail `None` and no `?` and no
# `return None` -- a spelling the M96 scan passed. Refused by name.
CHECK='./scripts/check_arena_mut.sh'
EXPECT='hatch\.rs:[0-9]+ `arena_mut` answers None other than under a guard on the index'
plant() {
    replace crates/fulgurite/src/hatch.rs '        let List { arena, .. } = self;
        arena.ensure_style(W::SEEDS);
        Some(crate::arena::ArenaMut {
            table: W::SUB_TABLE,
            style: arena.style_mut(),
            seeds: W::SEEDS,
            looks: None,
        })' '        let List { arena, items, .. } = self;
        if items.len() > 0 {
            arena.ensure_style(W::SEEDS);
            Some(crate::arena::ArenaMut {
                table: W::SUB_TABLE,
                style: arena.style_mut(),
                seeds: W::SEEDS,
                looks: None,
            })
        } else {
            None
        }'
}
