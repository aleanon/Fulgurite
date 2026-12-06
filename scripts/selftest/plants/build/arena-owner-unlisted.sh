# M98/T98.8, R-m-core-style-lss-1 (tier: build, it compiles the index).
# R7's owner: written `impl fulgurite::widget::Node for X`, reading its
# rows through `.first_mut()` and answering `Option::None`, which both the
# sweep's line scan and the retired check_arena_mut.sh passed. Without a
# row in the sweep it must be named.
CHECK='cargo test -q -p fulgurite-source-index --test arena_owners'
EXPECT='arena owners with no empty/filled row in .*OWNERS: \["PlantedOwner"\]'
plant() {
    write crates/fulgurite/src/planted_owner.rs 'impl fulgurite::widget::Node for PlantedOwner {
    fn arena_mut(&mut self, a: usize) -> Option<ArenaMut<'"'"'_>> {
        if a != 0 {
            return None;
        }
        match self.items.first_mut() {
            Some(t) => Some(t.handle()),
            _ => Option::None,
        }
    }
}'
}
