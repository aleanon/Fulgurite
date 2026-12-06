# M97/T97.14 (R-k-core-style-lss-5), moved to the behaviour by M98/T98.8
# (tier: build): a `List` that counts its arena from its rows hides the
# template from the walk while it is empty.
CHECK='cargo test -q -p fulgurite-widgets --test arena_owners'
EXPECT='an empty `List` answers its arenas differently'
plant() {
    sub crates/fulgurite/src/hatch.rs '(fn arena_count\(&self\) -> usize \{\n)        1\n(    \}\n\n    fn arena_mut\(&mut self, a: usize\) -> Option<crate::arena::ArenaMut<.\_>> \{\n        if a != 0 \{\n            return None;\n        \}\n        // \*\*By its index alone)' '\1        usize::from(!self.items.is_empty())\n\2'
}
