# M92/T92.94 (R-g-trait-9): the check with nothing to hold. With the
# fixture's container gone a scan of the leaf alone finds no hidden name
# and would pass, so the check asserts its own setup. Routing `node_mut`
# to a child is how it knows a container when it sees one.
CHECK='./scripts/check_extender_surface.sh'
EXPECT='extender-surface: fixtures/widget-ext has no hand-written container'
plant() {
    replace fixtures/widget-ext/src/framed.rs 'self.content.node_mut(k - 1)' 'self.content.node(k - 1); unreachable!()'
}
