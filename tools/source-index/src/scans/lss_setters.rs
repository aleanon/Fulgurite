//! The site logic of `tools/source-index/tests/lss_setters.rs`, whose header says
//! what the scan holds and what it cannot see (M100/T100.11: every scan's
//! logic is the library's, so `tests/corpus.rs` can run it on the spelling
//! corpus).

use std::collections::BTreeSet;

use crate::{line, Index};
use proc_macro2::TokenTree;
use syn::visit::Visit;

const LOWER: &str = "crates/fulgurite-lss/src/lower.rs";

fn lit_str(e: &syn::Expr) -> Option<String> {
    match e {
        syn::Expr::Lit(syn::ExprLit { lit: syn::Lit::Str(s), .. }) => Some(s.value()),
        _ => None,
    }
}

/// The declared setter names: `setter: "x"`, `also_setter: "x"`,
/// `role_setter: Some("x")` in any struct literal of a module-level `const`
/// (`PROPERTIES`, `ALSO`). A `Property` a function builds at run time (a
/// palette role, `@fills`) names no setter (`setter: ""`) and is no row.
fn declared(file: &syn::File) -> BTreeSet<String> {
    struct D(BTreeSet<String>);
    impl<'ast> Visit<'ast> for D {
        fn visit_expr_struct(&mut self, s: &'ast syn::ExprStruct) {
            for fv in &s.fields {
                let syn::Member::Named(n) = &fv.member else { continue };
                let v = match n.to_string().as_str() {
                    "setter" | "also_setter" => lit_str(&fv.expr),
                    "role_setter" => match &fv.expr {
                        syn::Expr::Call(c) if matches!(&*c.func, syn::Expr::Path(p) if p.path.is_ident("Some")) => {
                            c.args.first().and_then(lit_str)
                        }
                        _ => None,
                    },
                    _ => None,
                };
                self.0.extend(v);
            }
            syn::visit::visit_expr_struct(self, s);
        }
    }
    let mut d = D(BTreeSet::new());
    for item in &file.items {
        if let syn::Item::Const(c) = item {
            d.visit_expr(&c.expr);
        }
    }
    d.0
}

/// Every `mirror!(.. Name { Var = "kw", .. })`: the name and its variants.
fn mirrors(file: &syn::File) -> Vec<(String, usize, Vec<String>)> {
    let mut out = Vec::new();
    for item in &file.items {
        let syn::Item::Macro(m) = item else { continue };
        if !m.mac.path.is_ident("mirror") {
            continue;
        }
        let toks: Vec<TokenTree> = m.mac.tokens.clone().into_iter().collect();
        let Some(k) = toks.windows(2).position(|w| {
            matches!((&w[0], &w[1]), (TokenTree::Ident(_), TokenTree::Group(g)) if g.delimiter() == proc_macro2::Delimiter::Brace)
        }) else {
            panic!("{LOWER}:{}: a `mirror!` with no `Name {{ .. }}`", line(m.mac.path.segments[0].ident.span()));
        };
        let (TokenTree::Ident(name), TokenTree::Group(body)) = (&toks[k], &toks[k + 1]) else { unreachable!() };
        let inner: Vec<TokenTree> = body.stream().into_iter().collect();
        let vars = inner
            .windows(2)
            .filter_map(|w| match (&w[0], &w[1]) {
                (TokenTree::Ident(v), TokenTree::Punct(p)) if p.as_char() == '=' => Some(v.to_string()),
                _ => None,
            })
            .collect();
        out.push((name.to_string(), line(name.span()), vars));
    }
    out
}

pub fn every_patch_setter_has_a_declaration_and_every_mirror_matches(root: &std::path::Path) {
    let root = root.to_path_buf();
    let core = Index::of_dirs(&root, &["crates/fulgurite/src"]);
    // Read from the impl items, which keep the visibility.
    let mut pub_setters = BTreeSet::new();
    let mut impl_blocks = 0;
    for i in core.impls() {
        if i.self_name != "Patch" || i.trait_name.is_some() {
            continue;
        }
        impl_blocks += 1;
        for m in i.methods() {
            let by_value = matches!(m.sig.inputs.first(), Some(syn::FnArg::Receiver(r)) if r.reference.is_none());
            let ret = match &m.sig.output {
                syn::ReturnType::Type(_, t) => crate::type_last(t),
                syn::ReturnType::Default => None,
            };
            if by_value && matches!(ret.as_deref(), Some("Self" | "Patch")) && matches!(m.vis, syn::Visibility::Public(_)) {
                pub_setters.insert(m.sig.ident.to_string());
            }
        }
    }
    for u in core.unseen() {
        println!("unseen (not judged): {}:{} {}", u.file, u.line, u.what);
    }

    let lower = Index::of_files(&root, &[LOWER]);
    let file = &lower.file(LOWER).expect("lower.rs is indexed").ast;
    let table = declared(file);
    let missing: Vec<_> = pub_setters.difference(&table).collect();
    let extra: Vec<_> = table.difference(&pub_setters).collect();
    println!(
        "lss-setters: {impl_blocks} `impl Patch` blocks, {} setters; the .lss table names {}; without a declaration: {missing:?} (bound []), naming no setter: {extra:?} (bound [])",
        pub_setters.len(),
        table.len()
    );
    let mut bad = Vec::new();
    assert!(impl_blocks >= 1 && pub_setters.len() > 30 && table.len() > 30, "setup: {impl_blocks} blocks, {} setters, {} declarations -- the index is blind", pub_setters.len(), table.len());
    if !missing.is_empty() {
        bad.push(format!("Patch setters with no .lss declaration: {missing:?} -- add them to PROPERTIES in {LOWER}"));
    }
    if !extra.is_empty() {
        bad.push(format!(".lss declarations naming no Patch setter: {extra:?}"));
    }

    let ms = mirrors(file);
    let enums: Vec<(String, Vec<String>)> = core
        .files
        .iter()
        .flat_map(|f| f.ast.items.iter())
        .filter_map(|i| match i {
            syn::Item::Enum(e) => Some((e.ident.to_string(), e.variants.iter().map(|v| v.ident.to_string()).collect())),
            _ => None,
        })
        .collect();
    for (name, at, mirror) in &ms {
        let found: Vec<_> = enums.iter().filter(|(n, _)| n == name).collect();
        match found.as_slice() {
            [(_, core_vars)] => {
                let same = core_vars == mirror;
                println!("lss-setters: {name}: core {} variants, .lss mirror {}, {}", core_vars.len(), mirror.len(), if same { "the same, in order" } else { "DIFFERENT" });
                if !same {
                    bad.push(format!("{LOWER}:{at}: mirror {name} -- core {core_vars:?}, mirror {mirror:?}"));
                }
            }
            [] => bad.push(format!("{LOWER}:{at}: mirror {name} names no enum in crates/fulgurite/src")),
            more => bad.push(format!("{LOWER}:{at}: mirror {name} names {} enums in crates/fulgurite/src", more.len())),
        }
    }
    assert!(ms.len() >= 9, "setup: {} `mirror!` invocations found, expected at least 9", ms.len());
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}
