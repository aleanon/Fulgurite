// R7 §3 A: a widget in a submodule directory, which no `mod` declares.
impl Node for Inner {
    fn arena_mut(&mut self, a: usize) -> Option<ArenaMut<'_>> {
        if a != 0 {
            return None;
        }
        match self.items.first_mut() {
            Some(t) => Some(t.handle()),
            _ => Option::None,
        }
    }
}
