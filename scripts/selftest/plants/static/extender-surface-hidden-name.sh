# M92/T92.94 (R-g-trait-9): a widget written outside the framework that
# reaches for a `#[doc(hidden)]` item of the core. `loose_child` is one
# the derive calls and the kit does not document; the fixture's wrapper
# naming it is the state the whole crate was in before the kit (four
# hidden names, six uses).
CHECK='./scripts/check_extender_surface.sh'
EXPECT='extender-surface: fixtures/widget-ext/src/framed.rs:[0-9]+: `loose_child` is `#\[doc\(hidden\)\]` in the core'
plant() {
    replace fixtures/widget-ext/src/framed.rs \
        'record_painted, resolve_self, within_own_size};' \
        'loose_child, record_painted, resolve_self, within_own_size};'
}
