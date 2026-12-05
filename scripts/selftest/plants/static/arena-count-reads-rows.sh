# M97/T97.14 (R-k-core-style-lss-5): `arena_count` was not judged. A
# `List` that counts its arena from its rows hides the template from the
# walk while it is empty. Refused by name.
CHECK='./scripts/check_arena_mut.sh'
EXPECT='hatch\.rs:[0-9]+ `arena_count` is `usize::from\(!self\.items\.is_empty\(\)\)`'
plant() {
    sub crates/fulgurite/src/hatch.rs '(fn arena_count\(&self\) -> usize \{\n)        1\n(    \}\n\n    fn arena_mut\(&mut self, a: usize\) -> Option<crate::arena::ArenaMut<.\_>> \{\n        if a != 0 \{\n            return None;\n        \}\n        // \*\*By its index alone)' '\1        usize::from(!self.items.is_empty())\n\2'
}
