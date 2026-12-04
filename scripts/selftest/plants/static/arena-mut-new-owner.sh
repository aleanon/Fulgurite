# M96/T96.14 (R-j-style-2): the family is found, not listed. A new owner
# that answers no arena while it holds nothing must be named.
CHECK='./scripts/check_arena_mut.sh'
EXPECT='planted\.rs:[0-9]+ `arena_mut` returns None other than under a guard on the index'
plant() {
    write crates/fulgurite-widgets/src/planted.rs 'impl Node for Planted {
    fn arena_mut(&mut self, a: usize) -> Option<ArenaMut<'"'"'_>> {
        if self.rows.is_empty() {
            return None;
        }
        self.rows.arena_mut(a)
    }
}'
}
