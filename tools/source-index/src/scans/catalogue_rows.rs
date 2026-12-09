//! The site logic of `tools/source-index/tests/catalogue_rows.rs`, whose header says
//! what the scan holds and what it cannot see (M100/T100.11: every scan's
//! logic is the library's, so `tests/corpus.rs` can run it on the spelling
//! corpus).

use std::collections::BTreeSet;

use crate::{Index};

const ROWS_FILE: &str = "crates/fulgurite-widgets/tests/a11y_roles.rs";

fn lit_str(e: &syn::Expr) -> Option<String> {
    match e {
        syn::Expr::Lit(syn::ExprLit { lit: syn::Lit::Str(s), .. }) => Some(s.value()),
        _ => None,
    }
}

/// The struct literal a constructor `fn` builds, searched in its body.
fn struct_lit(b: &syn::Block, ty: &str) -> Option<syn::ExprStruct> {
    struct Find<'a>(&'a str, Option<syn::ExprStruct>);
    impl<'ast> syn::visit::Visit<'ast> for Find<'_> {
        fn visit_expr_struct(&mut self, s: &'ast syn::ExprStruct) {
            if s.path.is_ident(self.0) && self.1.is_none() {
                self.1 = Some(s.clone());
            }
            syn::visit::visit_expr_struct(self, s);
        }
    }
    let mut f = Find(ty, None);
    syn::visit::Visit::visit_block(&mut f, b);
    f.1
}

/// The value of `field` in a `const` table of `Row`s, per row, evaluated
/// through each row's constructor.
pub fn table_field(ix: &Index, file: &str, table: &str, ty: &str, field: &str) -> Vec<String> {
    let f = ix.file(file).unwrap_or_else(|| panic!("{file} not indexed"));
    let fns = ix.fns();
    let init = f
        .ast
        .items
        .iter()
        .find_map(|i| match i {
            syn::Item::Const(c) if c.ident == table => Some((*c.expr).clone()),
            _ => None,
        })
        .unwrap_or_else(|| panic!("no `const {table}` in {file}"));
    let syn::Expr::Reference(r) = init else { panic!("`{table}` is not `&[..]`") };
    let syn::Expr::Array(a) = *r.expr else { panic!("`{table}` is not `&[..]`") };
    let mut out = Vec::new();
    for e in &a.elems {
        let syn::Expr::Call(c) = e else { panic!("{file}: a row of `{table}` is not a call: {}", quote::quote!(#e)) };
        let syn::Expr::Path(p) = &*c.func else { panic!("{file}: a row's constructor is not a path") };
        let ctor = p.path.segments.last().unwrap().ident.to_string();
        let def = fns.iter().find(|d| d.file == file && d.name == ctor).unwrap_or_else(|| panic!("{file}: no `fn {ctor}`"));
        let lit = struct_lit(&def.block, ty).unwrap_or_else(|| panic!("{file}: `{ctor}` builds no `{ty}`"));
        let v = lit.fields.iter().find(|fv| matches!(&fv.member, syn::Member::Named(n) if n == field));
        let v = v.unwrap_or_else(|| panic!("{file}: `{ctor}` sets no `{field}`"));
        let value = lit_str(&v.expr).or_else(|| {
            // A parameter: the call's argument at its position.
            let syn::Expr::Path(name) = &v.expr else { return None };
            let k = def.sig.inputs.iter().position(|a| {
                matches!(a, syn::FnArg::Typed(t) if matches!(&*t.pat, syn::Pat::Ident(i) if name.path.is_ident(&i.ident)))
            })?;
            c.args.iter().nth(k).and_then(lit_str)
        });
        out.push(value.unwrap_or_else(|| panic!("{file}: a `{ctor}` row's `{field}` is not a string the index can read")));
    }
    out
}

pub fn every_node_impl_in_the_widgets_crate_has_a_catalogue_row(root: &std::path::Path) {
    let root = root.to_path_buf();
    let src = Index::of_dirs(&root, &["crates/fulgurite-widgets/src"]);
    let impls: BTreeSet<String> = src.impls_of("Node").into_iter().map(|i| i.self_name).collect();
    let rows_ix = Index::of_files(&root, &[ROWS_FILE]);
    let rows: BTreeSet<String> = table_field(&rows_ix, ROWS_FILE, "ROWS", "Row", "impl_name").into_iter().collect();
    for u in src.unseen() {
        println!("unseen (not judged): {}:{} {}", u.file, u.line, u.what);
    }
    println!("Node impls in fulgurite-widgets/src: {} {impls:?}", impls.len());
    println!("rows' impl names in {ROWS_FILE}: {}", rows.len());
    let missing: Vec<_> = impls.difference(&rows).collect();
    let stale: Vec<_> = rows.difference(&impls).collect();
    assert!(impls.len() > 30 && rows.len() > 30, "setup: {} impls and {} rows -- the index is blind", impls.len(), rows.len());
    let mut bad = Vec::new();
    if !missing.is_empty() {
        bad.push(format!("Node impls in fulgurite-widgets/src with no row in {ROWS_FILE}'s ROWS: {missing:?}"));
    }
    if !stale.is_empty() {
        bad.push(format!("rows in {ROWS_FILE}'s ROWS naming no `impl Node` in fulgurite-widgets/src: {stale:?}"));
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}
