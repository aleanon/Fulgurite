# M98/T98.23 (R-m-agent-reload-macros-2): a derive with no raw-identifier
# item in the pass case (here `App`'s, its derive dropped) must be refused
# by name, so a derive added later is held to a raw field too.
CHECK='python3 scripts/check_derive_attr_cases.py'
EXPECT='derive-attr-cases: pass_raw_ident\.rs has no raw-identifier item deriving `App`'
plant() {
    replace crates/fulgurite-macros/tests/ui/pass_raw_ident.rs '#[derive(App, Default)]' '#[derive(Default)]'
}
