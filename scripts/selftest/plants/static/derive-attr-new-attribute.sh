# M97/T97.22: an attribute added to a derive's `attributes(..)` list, the
# list written across lines (a spelling no current derive uses), with no
# unknown-key, duplicate or empty case, must be refused by name.
CHECK='python3 scripts/check_derive_attr_cases.py'
EXPECT='derive-attr-cases: `#\[reload_skip\]` \(Reloadable\) has no row'
plant() {
    replace crates/fulgurite-macros/src/lib.rs '#[proc_macro_derive(Reloadable, attributes(reload))]' '#[proc_macro_derive(
    Reloadable,
    attributes(reload, reload_skip)
)]'
}
