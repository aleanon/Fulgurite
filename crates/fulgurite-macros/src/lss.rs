//! `include_lss!` — a `.lss` stylesheet as `const` rules, parsed while the
//! invoking crate compiles (M61/T61.3, `docs/plan-lss.md` §2.2).
//!
//! ```text
//! include_lss!(Tree, "app.lss")         // the top-level rules
//! include_lss!(Tree, "app.lss", pos)    // …then `@sheet pos`'s
//! include_lss!(Tree, "app.lss", crate = ::lightning)   // the core, renamed
//! ```
//!
//! `crate = path` is last, after the sheet's name when there is one. It is
//! the derives' argument (M92/T92.25) for a macro with no attribute to
//! carry it (M92/T92.94): every `::fulgurite` in the expansion becomes
//! that path. `fixtures/renamed-dep` uses both forms.
//!
//! The expansion is a block whose value is a `&'static [Rule]` built from
//! `Rule::new` / `Patch::new().setter(..)` — **the tokens a person writes
//! by hand**, as a `const`, so a sheet authored this way links to the same
//! bytes (kill rule K1, `scripts/check_lss_parity.sh`). The rules are in
//! ascending specificity, as `Stylesheet::new` requires, and a `const _`
//! of that check asserts it (M62/T62.5). Beside it:
//!
//! - `const _: &[u8] = include_bytes!("<absolute path>");` — a proc macro
//!   that reads a file is invisible to cargo, and this is what makes rustc
//!   record the file as an input, so an edited `.lss` rebuilds the crate
//!   (`scripts/lss_tracking.sh`). A `const _`, never a `static`: the bytes
//!   are only an input, and must not be linked.
//! - one `const` assertion per `#id` and `.class` part the file names, in
//!   every compound and every step of a selector (M62/T62.5, T62.6), that the
//!   tree or one of its `Repeat`/`List` row templates has it (T61.4 and
//!   M91/T91.42, `docs/plan-lss.md` §2.3). A name only a `Dyn`'s content
//!   carries is refused: its type is erased, so the build cannot know it.
//!   **A rule with a `:state` part is checked against the tree's own
//!   table alone** (M62/T62.7a): the arena cascade meets no state, so a
//!   state rule naming only a row template would style nothing.
//!
//! **The path is relative to the invoking source file**, as
//! `include_bytes!`'s is — not to `CARGO_MANIFEST_DIR`, which §2.2 first
//! said; the plan's "What building found" records why.
//!
//! A mistake in the file is a `compile_error!` carrying
//! `file:line:col: message` -- `file` resolved from the invoking source
//! and shown relative to where the build runs (M91/T91.44) -- spanned to
//! the path literal — one per error
//! the parser and the lowering found, not only the first.

use proc_macro2::{Literal, Span, TokenStream as Ts2};
use quote::{quote, quote_spanned};
use syn::parse::{Parse, ParseStream};
use syn::{LitStr, Token, Type};

use fulgurite_lss::lower::{Edges, FillEntry, Length, Media, Query, Rule, Scheme, Shape, Theme, Val};
use fulgurite_lss::ast::{Combinator, Part};

/// `Tree, "path"`, an optional `, sheet`, and an optional
/// `, crate = path` last.
struct Args {
    tree: Type,
    path: LitStr,
    sheet: Option<syn::Ident>,
    /// Where the core is, for a consumer that renames it (M92/T92.94,
    /// R-g-close-44): the derives' `crate = path`, as a macro argument
    /// because a function-like macro has no attribute to carry it.
    krate: Option<syn::Path>,
}

impl Parse for Args {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let tree: Type = input.parse()?;
        input.parse::<Token![,]>()?;
        let path: LitStr = input.parse()?;
        let mut sheet = None;
        let mut krate = None;
        // Up to two more arguments, in this order, each optional, with an
        // optional trailing comma.
        while input.peek(Token![,]) {
            input.parse::<Token![,]>()?;
            if input.is_empty() {
                break;
            }
            if input.peek(Token![crate]) {
                input.parse::<Token![crate]>()?;
                input.parse::<Token![=]>()?;
                krate = Some(input.call(syn::Path::parse_mod_style).map_err(|e| {
                    syn::Error::new(
                        e.span(),
                        "expected a path to the core after `crate =`, as in `crate = ::my_facade::fulgurite`",
                    )
                })?);
                if input.peek(Token![,]) {
                    input.parse::<Token![,]>()?;
                }
                if !input.is_empty() {
                    return Err(input.error("`crate = path` is the last argument of `include_lss!`"));
                }
                break;
            }
            if sheet.is_some() {
                return Err(input.error("expected `crate = path` or the end of `include_lss!`'s arguments"));
            }
            sheet = Some(input.parse()?);
        }
        Ok(Args { tree, path, sheet, krate })
    }
}

/// The expansion, or the errors as `compile_error!`s. `invoker` is the
/// file the macro was called from, when the compiler knows it.
pub(crate) fn expand(input: Ts2, invoker: Option<std::path::PathBuf>) -> Ts2 {
    let args: Args = match syn::parse2(input) {
        Ok(a) => a,
        Err(e) => return e.to_compile_error(),
    };
    let written = args.path.value();
    let span = args.path.span();
    let base = invoker
        .as_deref()
        .and_then(|f| f.parent())
        .map(|d| d.to_path_buf())
        .or_else(|| std::env::var_os("CARGO_MANIFEST_DIR").map(Into::into))
        .unwrap_or_default();
    let path = base.join(&written);
    let src = match std::fs::read_to_string(&path) {
        Ok(s) => s,
        Err(e) => {
            let msg = format!(
                "include_lss!: cannot read `{written}` ({}): {e} -- the path is relative to the file \
                 that invokes the macro",
                path.display()
            );
            return errors_in_place(vec![(span, msg)]);
        }
    };
    // **Errors name the file by where it is** (M91/T91.44, R-lss-7): the
    // path as written is relative to the invoking `.rs`, and
    // `../app.lss:12:5` resolves nowhere from where the build runs, which
    // is where an editor and a terminal resolve a `file:line:col` from.
    let shown = shown_path(&path);
    let sheet = match fulgurite_lss::compile(&src) {
        Ok(s) => s,
        Err(errors) => return errors_in_place(errors.iter().map(|e| (span, e.at(&shown))).collect()),
    };
    let block = args.sheet.as_ref().map(|i| i.to_string());
    let rules = match sheet.select(block.as_deref()) {
        Ok(r) => r,
        Err(msg) => {
            let at = args.sheet.as_ref().map_or(span, |i| i.span());
            return errors_in_place(vec![(at, format!("include_lss!: {shown}: {msg}"))]);
        }
    };
    // The tracking line wants an absolute path: `include_bytes!` resolves
    // a relative one against the file its expansion is attributed to,
    // which need not be the invoker's.
    let absolute = std::fs::canonicalize(&path).unwrap_or(path);
    let absolute = absolute.to_string_lossy().into_owned();
    let rules: Vec<Ts2> = rules.iter().map(|r| rule(r)).collect();
    let checks = tree_checks(&args.tree, sheet.all_rules(), &shown, span);
    // Every path below names the core `::fulgurite`; with `crate = path`
    // given, that path stands in its place, by the rewrite the derives
    // use (`in_crate`). The tree checks' error messages are string
    // literals and the file's bytes are tracked by an absolute path, so
    // neither holds a `::fulgurite` to rewrite.
    crate::in_crate(
        quote! {{
            const _: &[u8] = ::core::include_bytes!(#absolute);
            #(#checks)*
            const __FULGURITE_LSS: &[::fulgurite::style::Rule] = &[#(#rules),*];
            // The rules are in the cascade's order (`Sheet::select` sorts
            // them, M62/T62.5), and the core's own check says so at build
            // time: a sort here that disagreed with the core's specificity
            // would fail to compile rather than cascade wrongly.
            const _: ::fulgurite::style::Stylesheet<'static> = ::fulgurite::style::Stylesheet::new(__FULGURITE_LSS);
            __FULGURITE_LSS
        }},
        args.krate.as_ref(),
    )
}

/// **`include_lss_media!(Tree, "app.lss" [, sheet] [, crate = path])`** —
/// M64/T64.7: the file's top-level `@media` blocks, then those of `@sheet
/// sheet` when one is named, as a `&'static [Media]` for `Program::media`,
/// each `Media::new(&[MediaQuery::ALL.min_width(..)…], &[Rule::new(..)…])`.
/// `include_lss!` with the same arguments emits the rules the blocks are
/// composed with; neither emits the other's. The blocks' `#id`s and
/// `.class`es are checked against the tree as `include_lss!`'s are, and the
/// file is tracked the same way. A file with no `@media` is the empty list.
pub(crate) fn expand_media(input: Ts2, invoker: Option<std::path::PathBuf>) -> Ts2 {
    let args: Args = match syn::parse2(input) {
        Ok(a) => a,
        Err(e) => return e.to_compile_error(),
    };
    let written = args.path.value();
    let span = args.path.span();
    let base = invoker
        .as_deref()
        .and_then(|f| f.parent())
        .map(|d| d.to_path_buf())
        .or_else(|| std::env::var_os("CARGO_MANIFEST_DIR").map(Into::into))
        .unwrap_or_default();
    let path = base.join(&written);
    let src = match std::fs::read_to_string(&path) {
        Ok(s) => s,
        Err(e) => {
            let msg = format!(
                "include_lss_media!: cannot read `{written}` ({}): {e} -- the path is relative to the file \
                 that invokes the macro",
                path.display()
            );
            return errors_in_place(vec![(span, msg)]);
        }
    };
    let shown = shown_path(&path);
    let sheet = match fulgurite_lss::compile(&src) {
        Ok(s) => s,
        Err(errors) => return errors_in_place(errors.iter().map(|e| (span, e.at(&shown))).collect()),
    };
    let block = args.sheet.as_ref().map(|i| i.to_string());
    let media = match sheet.select_media(block.as_deref()) {
        Ok(m) => m,
        Err(msg) => {
            let at = args.sheet.as_ref().map_or(span, |i| i.span());
            return errors_in_place(vec![(at, format!("include_lss_media!: {shown}: {msg}"))]);
        }
    };
    let absolute = std::fs::canonicalize(&path).unwrap_or(path);
    let absolute = absolute.to_string_lossy().into_owned();
    let checks = tree_checks(&args.tree, media.iter().flat_map(|m| m.rules.iter()), &shown, span);
    let blocks = media.iter().map(|m| media_block(m));
    crate::in_crate(
        quote! {{
            const _: &[u8] = ::core::include_bytes!(#absolute);
            #(#checks)*
            const __FULGURITE_MEDIA: &[::fulgurite::style::Media] = &[#(#blocks),*];
            __FULGURITE_MEDIA
        }},
        args.krate.as_ref(),
    )
}

/// `Media::new(&[queries], &[rules])`, each query `MediaQuery::ALL` with
/// only the bounds it sets.
fn media_block(m: &Media) -> Ts2 {
    let queries = m.any.iter().map(|q| {
        let mut calls = Vec::new();
        for (name, v, unset) in [
            ("min_width", q.min_width, Query::ALL.min_width),
            ("max_width", q.max_width, Query::ALL.max_width),
            ("min_height", q.min_height, Query::ALL.min_height),
            ("max_height", q.max_height, Query::ALL.max_height),
            ("min_scale", q.min_scale, Query::ALL.min_scale),
            ("max_scale", q.max_scale, Query::ALL.max_scale),
        ] {
            if v != unset {
                // ident: `name` is this table's own literal, a `Query` field.
                let m = syn::Ident::new(name, Span::call_site());
                let l = f32_lit(v);
                calls.push(quote!(.#m(#l)));
            }
        }
        if q.scheme != Scheme::Any {
            let s = variant(quote!(Scheme), q.scheme.variant());
            calls.push(quote!(.scheme(#s)));
        }
        quote!(::fulgurite::style::MediaQuery::ALL #(#calls)*)
    });
    let rules = m.rules.iter().map(rule);
    quote!(::fulgurite::style::Media::new(&[#(#queries),*], &[#(#rules),*]))
}

/// `"path", theme` and an optional `, crate = path` — `include_lss_theme!`.
struct ThemeArgs {
    path: LitStr,
    theme: LitStr,
    krate: Option<syn::Path>,
}

impl Parse for ThemeArgs {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let path: LitStr = input.parse()?;
        input.parse::<Token![,]>()?;
        // A string, because `high-contrast` is not a Rust identifier.
        let theme: LitStr = input.parse()?;
        let mut krate = None;
        if input.peek(Token![,]) {
            input.parse::<Token![,]>()?;
            if input.peek(Token![crate]) {
                input.parse::<Token![crate]>()?;
                input.parse::<Token![=]>()?;
                krate = Some(input.call(syn::Path::parse_mod_style)?);
                if input.peek(Token![,]) {
                    input.parse::<Token![,]>()?;
                }
            }
        }
        if !input.is_empty() {
            return Err(input.error("`include_lss_theme!(\"file.lss\", \"dark\" [, crate = path])`"));
        }
        Ok(ThemeArgs { path, theme, krate })
    }
}

/// **`include_lss_theme!("app.lss", "dark")`** — M62/T62.3: the file's
/// `@theme dark` block as a `const` `Palette`, the core's palette of that
/// name with each role the block sets laid over it, in order:
/// `Palette::DARK.with(Role::Accent, Color(..))…`. A theme of the
/// program's own name (`@theme ocean extends dark`) is its chain's core
/// palette with every role up the chain laid over it, farthest first. The whole file is
/// lowered, so a mistake anywhere in it is an error here too, and the file
/// is tracked as `include_lss!`'s is.
pub(crate) fn expand_theme(input: Ts2, invoker: Option<std::path::PathBuf>) -> Ts2 {
    let args: ThemeArgs = match syn::parse2(input) {
        Ok(a) => a,
        Err(e) => return e.to_compile_error(),
    };
    let written = args.path.value();
    let span = args.path.span();
    let base = invoker
        .as_deref()
        .and_then(|f| f.parent())
        .map(|d| d.to_path_buf())
        .or_else(|| std::env::var_os("CARGO_MANIFEST_DIR").map(Into::into))
        .unwrap_or_default();
    let path = base.join(&written);
    let src = match std::fs::read_to_string(&path) {
        Ok(s) => s,
        Err(e) => {
            let msg = format!(
                "include_lss_theme!: cannot read `{written}` ({}): {e} -- the path is relative to the file \
                 that invokes the macro",
                path.display()
            );
            return theme_errors_in_place(vec![(span, msg)]);
        }
    };
    let shown = shown_path(&path);
    let sheet = match fulgurite_lss::compile(&src) {
        Ok(s) => s,
        Err(errors) => return theme_errors_in_place(errors.iter().map(|e| (span, e.at(&shown))).collect()),
    };
    let theme = match sheet.theme(&args.theme.value()) {
        Ok(t) => t,
        Err(msg) => return theme_errors_in_place(vec![(args.theme.span(), format!("include_lss_theme!: {shown}: {msg}"))]),
    };
    let absolute = std::fs::canonicalize(&path).unwrap_or(path);
    let absolute = absolute.to_string_lossy().into_owned();
    let palette = theme_palette(theme);
    crate::in_crate(
        quote! {{
            const _: &[u8] = ::core::include_bytes!(#absolute);
            const __FULGURITE_THEME: ::fulgurite::style::Palette = #palette;
            __FULGURITE_THEME
        }},
        args.krate.as_ref(),
    )
}

/// `"path"` and an optional `, crate = path` — `include_lss_fills!`.
struct FillsArgs {
    path: LitStr,
    krate: Option<syn::Path>,
}

impl Parse for FillsArgs {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let path: LitStr = input.parse()?;
        let mut krate = None;
        if input.peek(Token![,]) {
            input.parse::<Token![,]>()?;
            if input.peek(Token![crate]) {
                input.parse::<Token![crate]>()?;
                input.parse::<Token![=]>()?;
                krate = Some(input.call(syn::Path::parse_mod_style)?);
                if input.peek(Token![,]) {
                    input.parse::<Token![,]>()?;
                }
            }
        }
        if !input.is_empty() {
            return Err(input.error("`include_lss_fills!(\"file.lss\" [, crate = path])`"));
        }
        Ok(FillsArgs { path, krate })
    }
}

/// **`include_lss_fills!("app.lss")`** — M64/T64.4: the file's `@fills`
/// table as a `&'static [Fill]`, entry for entry, each a `Fill { stops,
/// roles, shape }` literal, for `Program::fills`. A stop written as a
/// palette role keeps its role, so the host re-resolves it on every
/// palette change. A file with no `@fills` is an error: a program that
/// asks for a table expects one. The whole file is lowered, and tracked,
/// as `include_lss!`'s is.
pub(crate) fn expand_fills(input: Ts2, invoker: Option<std::path::PathBuf>) -> Ts2 {
    let args: FillsArgs = match syn::parse2(input) {
        Ok(a) => a,
        Err(e) => return e.to_compile_error(),
    };
    let written = args.path.value();
    let span = args.path.span();
    let base = invoker
        .as_deref()
        .and_then(|f| f.parent())
        .map(|d| d.to_path_buf())
        .or_else(|| std::env::var_os("CARGO_MANIFEST_DIR").map(Into::into))
        .unwrap_or_default();
    let path = base.join(&written);
    let src = match std::fs::read_to_string(&path) {
        Ok(s) => s,
        Err(e) => {
            let msg = format!(
                "include_lss_fills!: cannot read `{written}` ({}): {e} -- the path is relative to the file \
                 that invokes the macro",
                path.display()
            );
            return theme_errors_in_place(vec![(span, msg)]);
        }
    };
    let shown = shown_path(&path);
    let sheet = match fulgurite_lss::compile(&src) {
        Ok(s) => s,
        Err(errors) => return theme_errors_in_place(errors.iter().map(|e| (span, e.at(&shown))).collect()),
    };
    if sheet.fills.is_empty() {
        return theme_errors_in_place(vec![(span, format!("include_lss_fills!: {shown}: the file has no `@fills` table"))]);
    }
    let absolute = std::fs::canonicalize(&path).unwrap_or(path);
    let absolute = absolute.to_string_lossy().into_owned();
    let fills = sheet.fills.iter().map(fill);
    crate::in_crate(
        quote! {{
            const _: &[u8] = ::core::include_bytes!(#absolute);
            const __FULGURITE_FILLS: &[::fulgurite::style::Fill] = &[#(#fills),*];
            __FULGURITE_FILLS
        }},
        args.krate.as_ref(),
    )
}

/// One lowered `@fills` entry as the `Fill` literal a person writes.
fn fill(f: &FillEntry) -> Ts2 {
    let at = f.at.map(Literal::u8_suffixed);
    let color = f.color.iter().map(|c| val(&Val::Color(*c)));
    let roles = f.roles.iter().map(|r| match r {
        Some(r) => {
            let r = variant(quote!(Role), r.variant());
            quote!(::core::option::Option::Some(#r))
        }
        None => quote!(::core::option::Option::None),
    });
    let len = Literal::u8_suffixed(f.len);
    let shape = match f.shape {
        Shape::Linear { angle } => {
            let a = f32_lit(angle);
            quote!(::fulgurite::display::GradShape::Linear { angle: #a })
        }
        Shape::Radial { center: [x, y], radius } => {
            let (x, y, r) = (f32_lit(x), f32_lit(y), f32_lit(radius));
            quote!(::fulgurite::display::GradShape::Radial { center: [#x, #y], radius: #r })
        }
    };
    quote! {
        ::fulgurite::style::Fill {
            stops: ::fulgurite::display::Stops { at: [#(#at),*], color: [#(#color),*], len: #len },
            roles: [#(#roles),*],
            shape: #shape,
        }
    }
}

/// `Palette::<BASE>.with(Role::R, Color(..))…` for a lowered theme: its
/// core base, and the roles of its whole `extends` chain, which the
/// lowering has already flattened, farthest first.
fn theme_palette(t: &Theme) -> Ts2 {
    // ident: a core `Palette` constant's name, from the lowering's table.
    let base = quote::format_ident!("{}", t.base.constant());
    let calls = t.roles.iter().map(|(role, c)| {
        let r = variant(quote!(Role), role.variant());
        let c = val(&Val::Color(*c));
        quote!(.with(#r, #c))
    });
    quote!(::fulgurite::style::Palette::#base #(#calls)*)
}

/// `path` as an error should print it: `..` and `.` folded away, and
/// relative to the directory the build runs in when it lies under it — the
/// convention rustc's own `--> file:line:col` follows. Lexical, not
/// `canonicalize`: a symlinked checkout keeps the path its user knows.
fn shown_path(path: &std::path::Path) -> String {
    use std::path::Component;
    let mut out = std::path::PathBuf::new();
    for c in path.components() {
        match c {
            Component::CurDir => {}
            Component::ParentDir if out.file_name().is_some() => {
                out.pop();
            }
            other => out.push(other),
        }
    }
    let rel = std::env::current_dir().ok().and_then(|cwd| out.strip_prefix(cwd).ok().map(|p| p.to_path_buf()));
    rel.unwrap_or(out).display().to_string()
}

/// **Ids and classes are checked against the tree type** (T61.4,
/// `docs/plan-lss.md` §2.3): one `const` assertion per distinct `#id` and
/// `.class` part in the whole file — every part of a compound, M62/T62.5 — — every block, not only the one selected —
/// that some node of `Tree` carries it, **or some row template does**:
/// a `Repeat`'s or a `List`'s rows are off the table and styled from their
/// template, and `Widget::ARENA_NAMES` publishes those templates' names
/// (M91/T91.42, R-macros-4). A `Dyn`'s content is type-erased, so its
/// names cannot be known here and are refused; a kind selector reaches
/// them, and `W1010` reports one that matches nothing at run time. "Some node", not `wid_index!`'s
/// "exactly one": styling several nodes with one id is allowed; only
/// addressing them is not.
///
/// **The table is walked once**, into the list of the tree's ids
/// (`style::wids_of`) and of its classes (`style::classes_of`), and each
/// assertion reads the short list. Asserting `count_wid(..) > 0` per id
/// walked the whole table per id, and in `const` evaluation that was 88 ms
/// of a warm build for the showcase's 42 names (`docs/results-lss.md`, K2).
///
/// **Not checked: that a compound's parts meet on one node.** That needs a
/// table walk per compound in `const` evaluation, the cost the lists above
/// exist to avoid; `W1010` reports such a compound as unmatched on the
/// first sheet set, since the lint calls the cascade's own matcher
/// (`docs/lss-selectors-decision.md` §1.3).
///
/// **Kinds are not checked**: `NodeDesc` carries no kind, which is
/// `Node::kind_name`, a run-time method. A kind selector is left to
/// `W1010` at run time (`fulgurite-agent`'s `tests/lss_kind.rs` pins
/// that), and checking it here would need a `const KIND` on `Widget` —
/// the plan's §4 says why that is its own change.
fn tree_checks<'r>(tree: &Type, rules: impl Iterator<Item = &'r Rule>, written: &str, span: Span) -> Vec<Ts2> {
    let tree_name = quote!(#tree).to_string().replace(' ', "");
    let table = quote_spanned!(span=> <#tree as ::fulgurite::widget::Widget>::SUB_TABLE);
    // (is an id, the name, how it is checked): one assertion each.
    let mut seen: Vec<(bool, &str, Check)> = Vec::new();
    let mut out = Vec::new();
    let mut rowless_checked = false;
    for r in rules {
        // **A `:selected` rule whose subject names no id or class** (a kind,
        // or `*`) has no name to check against a template's root (M94/T94.4,
        // R-h-style-1): the tree must have a row template at all, since no
        // main-table node is ever selected. One assertion per file.
        if !rowless_checked
            && r.selector.names_selected()
            && !r.selector.subject.iter().any(|p| matches!(p, Part::Id(_) | Part::Class(_)))
        {
            rowless_checked = true;
            let at = format!("{written}:{}:{}", r.span.line, r.span.col);
            let msg = format!(
                "{at}: `{}` is a `:selected` rule, and `{tree_name}` has no row template -- `:selected` is a \
                 row's state, never a main-table node's (docs/lss-selectors-decision.md §7)",
                r.selector
            )
            .replace('{', "{{")
            .replace('}', "}}");
            let arena = quote_spanned!(span=> <#tree as ::fulgurite::widget::Widget>::ARENA_NAMES);
            out.push(quote_spanned! {span=>
                const _: () = ::core::assert!(#arena.any_template(), #msg);
            });
        }
        // **A state rule's names must be on the main table** (M62/T62.7a,
        // `docs/lss-selectors-decision.md` §3.3): a row template's style is
        // every row's, so the arena cascade meets no state, and a state rule
        // naming a template would style nothing. So no `ARENA_NAMES`
        // fallback for it — **except a row rule** (M64/T64.15, §7 there):
        // `:hovered` or `:selected` on a subject, no other state, colours
        // only. Its subject may name a row template's *root*, whose look it
        // gives every row; its steps check as any rule's do. A `:selected`
        // rule's subject must name a root, since no main-table node is ever
        // selected.
        let state = r.selector.has_state();
        let row = state && r.selector.row_shaped();
        let offender = if row { r.row_offender() } else { None };
        let parts = r
            .selector
            .subject
            .iter()
            .map(|p| (true, p))
            .chain(r.selector.ancestors.iter().flat_map(|s| s.parts.iter().map(|p| (false, p))));
        for (in_subject, part) in parts {
            let (is_id, name) = match part {
                Part::Id(s) => (true, s.as_str()),
                Part::Class(s) => (false, s.as_str()),
                Part::Kind(_) | Part::Any | Part::State(_) => continue,
            };
            let check = match (state, row && offender.is_none(), in_subject) {
                (false, _, _) | (true, true, false) => Check::Anywhere,
                (true, true, true) if r.selector.names_selected() => Check::Root,
                (true, true, true) => Check::MainOrRoot,
                (true, false, _) => Check::Main(if in_subject { offender } else { None }),
            };
            if seen.contains(&(is_id, name, check)) {
                continue;
            }
            seen.push((is_id, name, check));
            let at = format!("{written}:{}:{}", r.span.line, r.span.col);
            let sigil = if is_id { '#' } else { '.' };
            // A format string under edition 2021's `assert!`: braces doubled.
            let msg = match check {
                Check::Main(Some(prop)) => format!(
                    "{at}: `{sigil}{name}` is in a rule on a row's state that sets `{prop}`, and names no node of \
                     `{tree_name}`'s own table -- a state rule reaches a row template's root only to set \
                     `background`, `color` and `border-color`: a row's look is per template and painted per row \
                     (docs/lss-selectors-decision.md §7)"
                ),
                Check::Main(None) => format!(
                    "{at}: `{sigil}{name}` is in a rule with a state, and names no node of `{tree_name}`'s own \
                     table -- state rules reach main-table nodes; a row template's style is shared by every \
                     row, and only its root takes `:hovered` or `:selected`, in the subject and with no other \
                     state (docs/lss-selectors-decision.md §3.3, §7)"
                ),
                Check::MainOrRoot => format!(
                    "{at}: `{sigil}{name}` is in a rule on a row's state, and names neither a node of \
                     `{tree_name}`'s own table nor a row template's root -- a row's state is its root's, so a \
                     rule on it names the root (docs/lss-selectors-decision.md §7)"
                ),
                Check::Root => format!(
                    "{at}: `{sigil}{name}` is in a `:selected` rule, and names no row template's root in \
                     `{tree_name}` -- `:selected` is a row's state, never a main-table node's \
                     (docs/lss-selectors-decision.md §7)"
                ),
                Check::Anywhere if is_id => format!(
                    "{at}: `#{name}` names no node -- there is no `#[widget_id(\"{name}\")]` in `{tree_name}` \
                     or in a row template it holds; a `Dyn`'s content is not known at build time \
                     (docs/plan-lss.md §2.3)"
                ),
                Check::Anywhere => format!(
                    "{at}: `.{name}` names no node -- there is no `#[widget_class(\"{name}\")]` in \
                     `{tree_name}` or in a row template it holds; a `Dyn`'s content is not known at build \
                     time (docs/plan-lss.md §2.3)"
                ),
            }
            .replace('{', "{{")
            .replace('}', "}}");
            let list = if is_id { quote!(__FULGURITE_LSS_IDS) } else { quote!(__FULGURITE_LSS_CLASSES) };
            let arena = quote_spanned!(span=> <#tree as ::fulgurite::widget::Widget>::ARENA_NAMES);
            // The main table first; the row templates (`Widget::ARENA_NAMES`,
            // M91/T91.42) only for a name it lacks -- `||` is lazy in `const`
            // evaluation too, so a sheet naming only table nodes walks nothing
            // more than it did (K2). A state rule's names, the table alone;
            // a row rule's subject, the table or a template's root.
            out.push(match check {
                Check::Main(_) => quote_spanned! {span=>
                    const _: () = ::core::assert!(::fulgurite::style::names_contain(&#list, #name), #msg);
                },
                Check::MainOrRoot => quote_spanned! {span=>
                    const _: () = ::core::assert!(
                        ::fulgurite::style::names_contain(&#list, #name) || #arena.contains_root(#name, #is_id),
                        #msg
                    );
                },
                Check::Root => quote_spanned! {span=>
                    const _: () = ::core::assert!(#arena.contains_root(#name, #is_id), #msg);
                },
                Check::Anywhere => quote_spanned! {span=>
                    const _: () = ::core::assert!(
                        ::fulgurite::style::names_contain(&#list, #name) || #arena.contains(#name, #is_id),
                        #msg
                    );
                },
            });
        }
    }
    if out.is_empty() {
        return out;
    }
    let mut lists = Vec::new();
    // A `:selected` rule's names are checked against the templates alone,
    // so a sheet whose only names are those builds neither list.
    if seen.iter().any(|(id, _, c)| *id && *c != Check::Root) {
        lists.push(quote_spanned! {span=>
            const __FULGURITE_LSS_IDS: [&str; ::fulgurite::style::wid_count(#table)] =
                ::fulgurite::style::wids_of::<{ ::fulgurite::style::wid_count(#table) }>(#table);
        });
    }
    if seen.iter().any(|(id, _, c)| !*id && *c != Check::Root) {
        lists.push(quote_spanned! {span=>
            const __FULGURITE_LSS_CLASSES: [&str; ::fulgurite::style::class_count(#table)] =
                ::fulgurite::style::classes_of::<{ ::fulgurite::style::class_count(#table) }>(#table);
        });
    }
    lists.extend(out);
    lists
}

/// How [`tree_checks`] checks one name (M64/T64.15).
#[derive(Clone, Copy, PartialEq, Eq)]
enum Check {
    /// A rule with no state, or a row rule's step: the main table, or any
    /// row template.
    Anywhere,
    /// A state rule's name: the main table alone. `Some` the property that
    /// kept a rule on a row's state from being a row rule.
    Main(Option<&'static str>),
    /// A row rule's subject: the main table, or a row template's root.
    MainOrRoot,
    /// A `:selected` rule's subject: a row template's root alone.
    Root,
}

/// Every error as its own `compile_error!`, in a block that still has the
/// expansion's type — so the author reads the sheet's errors and not a
/// type mismatch they caused.
fn errors_in_place(errors: Vec<(Span, String)>) -> Ts2 {
    errors_then(errors, quote!(&[]))
}

/// `include_lss_theme!`'s errors in place. Its expression is a `Palette`,
/// so `&[]` would add a mismatched-types error to every report; `!`
/// coerces to it, and names no path to the core either.
fn theme_errors_in_place(errors: Vec<(Span, String)>) -> Ts2 {
    errors_then(errors, quote!(loop {}))
}

fn errors_then(errors: Vec<(Span, String)>, tail: Ts2) -> Ts2 {
    let each = errors.iter().map(|(span, msg)| quote_spanned!(*span=> ::core::compile_error!(#msg);));
    // An expression with no type named: the errors are the whole report,
    // and a path to the core here would add an unresolved-crate error to
    // each of them in a crate that renames it.
    quote! {{
        #(#each)*
        #tail
    }}
}

/// `Rule::new(selector, Patch::new().a(..).b(..))`. A compound, or a
/// selector with combinators, is
/// `Selector::Complex(&Complex::new(&[Simple::..], &[Step::child(..), ..]))`,
/// which the core's `const` constructor keys (M62/T62.5, T62.6); an
/// important rule's (M64/T64.5) is always one, with `.important()`.
fn rule(r: &Rule) -> Ts2 {
    fn parts(ps: &[Part]) -> Ts2 {
        let each = ps.iter().map(|p| match p {
            Part::Id(s) => quote!(::fulgurite::style::Simple::Id(#s)),
            Part::Class(s) => quote!(::fulgurite::style::Simple::Class(#s)),
            Part::Kind(s) => quote!(::fulgurite::style::Simple::Kind(#s)),
            Part::Any => quote!(::fulgurite::style::Simple::Any),
            Part::State(name) => {
                let c = fulgurite_lss::lower::state_const(name).expect("the lowering refuses a state v1 lacks");
                // ident: a `StateSet` constant's name, `lower::STATES`' table.
                let c = syn::Ident::new(c, Span::call_site());
                quote!(::fulgurite::style::Simple::State(::fulgurite::style::StateSet::#c))
            }
        });
        quote!(&[#(#each),*])
    }
    let sel = match r.selector.simple() {
        Some(Part::Id(s)) => quote!(::fulgurite::style::Selector::Id(#s)),
        Some(Part::Class(s)) => quote!(::fulgurite::style::Selector::Class(#s)),
        Some(Part::Kind(s)) => quote!(::fulgurite::style::Selector::Kind(#s)),
        Some(Part::Any) => quote!(::fulgurite::style::Selector::Any),
        Some(Part::State(_)) => unreachable!("`Sel::simple` answers a state as a compound"),
        None => {
            let subject = parts(&r.selector.subject);
            let steps = r.selector.ancestors.iter().map(|s| {
                let ps = parts(&s.parts);
                match s.combinator {
                    Combinator::Child => quote!(::fulgurite::style::Step::child(#ps)),
                    Combinator::Descendant => quote!(::fulgurite::style::Step::descendant(#ps)),
                }
            });
            // M64/T64.5: an important rule's selector in the tier.
            let tier = r.selector.important.then(|| quote!(.important()));
            quote!(::fulgurite::style::Selector::Complex(&::fulgurite::style::Complex::new(#subject, &[#(#steps),*]) #tier))
        }
    };
    let calls = r.setters.iter().map(|s| {
        // ident: a `Patch` method's name, `lower::Setter`'s `&'static str`.
        let m = syn::Ident::new(s.method, Span::call_site());
        let v = val(&s.value);
        quote!(.#m(#v))
    });
    quote!(::fulgurite::style::Rule::new(#sel, ::fulgurite::style::Patch::new() #(#calls)*))
}

fn f32_lit(v: f32) -> Literal {
    Literal::f32_suffixed(v)
}

fn val(v: &Val) -> Ts2 {
    match *v {
        Val::F32(x) => {
            let l = f32_lit(x);
            quote!(#l)
        }
        Val::U8(x) => {
            let l = Literal::u8_suffixed(x);
            quote!(#l)
        }
        Val::Bool(b) => quote!(#b),
        // M100/T100.32: `.box_shadow(blur, None, SHADOW_COLOR)`.
        Val::ShadowDrop(b) => {
            let b = f32_lit(b);
            quote!(#b, ::core::option::Option::None, ::fulgurite::display::SHADOW_COLOR)
        }
        // M63/T63.6: a two-argument setter, `.shadow_offset(x, y)`.
        Val::Pair(x, y) => {
            let (x, y) = (f32_lit(x), f32_lit(y));
            quote!(#x, #y)
        }
        Val::Millis(x) => {
            let l = Literal::u16_suffixed(x);
            quote!(#l)
        }
        Val::Color([r, g, b, a]) => {
            let [r, g, b, a] = [r, g, b, a].map(Literal::u8_suffixed);
            quote!(::fulgurite::display::Color(#r, #g, #b, #a))
        }
        Val::Role(role) => variant(quote!(Role), role.variant()),
        Val::Align(a) => variant(quote!(Align), a.variant()),
        Val::Cursor(c) => variant(quote!(Cursor), c.variant()),
        Val::TextOverflow(o) => variant(quote!(TextOverflow), o.variant()),
        Val::TextAlign(a) => variant(quote!(TextAlign), a.variant()),
        Val::Justify(j) => variant(quote!(Justify), j.variant()),
        Val::Overflow(o) => variant(quote!(Overflow), o.variant()),
        Val::TextDecoration(d) => variant(quote!(TextDecoration), d.variant()),
        Val::Length(Length::Fixed(x)) => {
            let l = f32_lit(x);
            quote!(::fulgurite::style::Length::Fixed(#l))
        }
        Val::Length(Length::Shrink) => quote!(::fulgurite::style::Length::Shrink),
        Val::Length(Length::FillPortion(k)) => {
            let l = Literal::u16_suffixed(k);
            quote!(::fulgurite::style::Length::FillPortion(#l))
        }
        Val::Length(Length::Flexible(k)) => {
            let l = Literal::u16_suffixed(k);
            quote!(::fulgurite::style::Length::Flexible(#l))
        }
        Val::Edges(Edges { left, right, top, bottom }) => {
            let [l, r, t, b] = [left, right, top, bottom].map(f32_lit);
            quote!(::fulgurite::style::Edges { left: #l, right: #r, top: #t, bottom: #b })
        }
    }
}

fn variant(ty: Ts2, name: &str) -> Ts2 {
    // ident: every caller hands a core enum's variant name from the
    // lowering's tables (`variant()` on a lowered value), never source text.
    let v = syn::Ident::new(name, Span::call_site());
    quote!(::fulgurite::style::#ty::#v)
}

