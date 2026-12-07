# M98/T98.23 (R-m-agent-reload-macros-2; tier: build, it compiles the
# index's tests). The derive rebuilding a field's identifier from its
# name, as before the fix (it panics on `r#type`): the index finds an
# `Ident::new` with no `// ident:` reason.
CHECK='cargo test -q -p fulgurite-source-index --test ident_from_string'
EXPECT='crates/fulgurite-macros/src/lib.rs:[0-9]+: `syn::Ident::new` builds an identifier from a string with no `// ident:` reason'
plant() {
    replace crates/fulgurite-macros/src/lib.rs \
        '    let call_child = |m: &syn::Ident| {
        if fuse {' \
        '    let call_child = |m: &syn::Ident| {
        let m = syn::Ident::new(&m.to_string(), proc_macro2::Span::call_site());
        if fuse {'
}
