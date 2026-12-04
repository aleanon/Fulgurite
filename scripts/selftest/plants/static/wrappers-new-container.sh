# M96/T96.2 (R-j-text-1): the family is found, not listed. A new
# hand-written container -- here a type whose layout lays out a field,
# appended to a widget source -- must be named for want of a case.
CHECK='./scripts/check_wrappers.sh'
EXPECT='planted\.rs: `Planted` lays out its children by hand and has no `own-size: Planted` case'
plant() {
    write crates/fulgurite-widgets/src/planted.rs 'impl Node for Planted {
    fn layout(&mut self) { self.inner.layout(cx, limits, style, st, i + 1); }
}'
}
