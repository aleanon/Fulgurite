# M96/T96.14 (R-j-style-2), moved to the behaviour by M98/T98.8 (tier:
# build, it runs the sweep): List::arena_mut began `items.first()?`, so an
# empty list hid its template from the sheet lint. Put back, the sweep's
# empty build must disagree with its filled one, by name.
CHECK='cargo test -q -p fulgurite-widgets --test arena_owners'
EXPECT='an empty `List` answers its arenas differently'
plant() {
    replace crates/fulgurite/src/hatch.rs 'let List { arena, .. } = self;' 'let List { items, arena, .. } = self;
        let _t = items.first()?;'
}
