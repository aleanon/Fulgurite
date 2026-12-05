# M97/T97.14 (R-k-core-style-lss-5): `List::arena_mut` rewritten as
# `items.first().map(..)`, which has no `?` and no `None` at all and hides
# the template while the list is empty. Refused by name.
CHECK='./scripts/check_arena_mut.sh'
EXPECT='hatch\.rs:[0-9]+ `arena_mut` reads what the owner holds \(`\.first\(`\)'
plant() {
    replace crates/fulgurite/src/hatch.rs '        let List { arena, .. } = self;
        arena.ensure_style(W::SEEDS);
        Some(crate::arena::ArenaMut {
            table: W::SUB_TABLE,
            style: arena.style_mut(),
            seeds: W::SEEDS,
            looks: None,
        })' '        let List { arena, items, .. } = self;
        items.first().map(|_| {
            arena.ensure_style(W::SEEDS);
            crate::arena::ArenaMut { table: W::SUB_TABLE, style: arena.style_mut(), seeds: W::SEEDS, looks: None }
        })'
}
