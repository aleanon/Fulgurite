# M96/T96.14 (R-j-style-2): List::arena_mut began `items.first()?`, so an
# empty list hid its template from the sheet lint. Restoring the guard must
# be refused by name.
CHECK='./scripts/check_arena_mut.sh'
EXPECT='hatch\.rs:[0-9]+ `arena_mut` uses `\?`'
plant() {
    replace crates/fulgurite/src/hatch.rs 'let List { arena, .. } = self;' 'let List { items, arena, .. } = self;
        let _t = items.first()?;'
}
