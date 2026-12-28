//! The three derives: `StaticTree` (a container's shape),
//! `Reloadable` (what survives a hot swap), and `App` (the application
//! root and its bindings).
//!
//! ```
//! use fulgurite_widgets::ops::{Fixed, Label, Spacer};
//! use fulgurite::StaticTree;
//!
//! #[derive(StaticTree, Default)]
//! #[widget(row, spacing = 4.0)]   // or `column`, or `stack`
//! struct Header {
//!     #[widget_id("title")]
//!     title: Label,
//!     gap: Spacer,
//!     close: Fixed,
//! }
//! ```
//!
//! Every field is a child widget — a leaf from `fulgurite::ops`, or
//! another derived struct. What `StaticTree` emits is all const:
//! `NODE_COUNT` and `DEPTH` summed over the field types, `STACK` priced
//! by the container's shape and child count over its costliest field
//! (M98/T98.24, `fulgurite::desc::level_stack_bytes`), and a
//! `SUB_TABLE` of `NodeDesc` entries spliced at compile time from the
//! fields' own sub-tables, carrying parent/child/sibling links plus the
//! `#[widget_id]` and `#[widget_class]` selector inputs.
//!
//! **A struct may be generic** in types and consts (M92/T92.98), which is
//! what lets one derived component serve every application's state type:
//!
//! ```
//! use fulgurite_widgets::ops::{Button, Label};
//! use fulgurite::{StaticTree, Widget};
//!
//! #[derive(StaticTree)]
//! #[widget(row, spacing = 4.0)]
//! struct Confirm<S: 'static> {
//!     question: Label,
//!     yes: Button<S>,
//!     no: Button<S>,
//! }
//!
//! struct Editor;
//! struct Settings;
//! assert_eq!(<Confirm<Editor> as Widget>::NODE_COUNT, 4);
//! assert_eq!(<Confirm<Settings> as Widget>::SUB_TABLE.len(), 4);
//! ```
//!
//! Each field's type is bounded `Widget` on the impls, so a parameter
//! that *is* a child (`struct Panel<W> { body: W }`) needs no bound
//! written. Three things to know. The standard `#[derive(Default)]` asks
//! `S: Default`, so a component generic in a state type usually writes
//! `impl<S> Default` by hand. A generic struct's tables cannot be exact
//! arrays (a length may not depend on a type parameter): they are built
//! in arrays of `fulgurite::widget::MAX_FITTED_NODES` entries and
//! published through `fulgurite::widget::Fitted`, so an instantiation of
//! more nodes than that fails to build, by name, and one within it pays
//! for its entries (`docs/results-embedded.md`, "Wrapper tables"). And a
//! lifetime parameter is refused, as is a generic *enum*.
//!
//! The table is *addressing*, not dispatch. Traversal is recursive
//! descent — a container calls its children through `&mut dyn Node` —
//! so there is no kind list and no `fn`-pointer table
//! (`docs/results-traversal.md`). Two const assertions ride along with
//! every expansion (for a generic struct, with every instantiation whose
//! table is read): the spliced table is well-formed — DFS pre-order,
//! forward sibling links, and a last child's link 0, which is what
//! `subtree_range` and every chain walk assume (tightened by M41/T41.6;
//! see `table_is_well_formed`) — and `DEPTH` fits `MAX_DEPTH`, so a
//! runaway recursion does not compile. That is not a device's stack: a
//! firmware holds a tree to its budget with `fulgurite::assert_stack_budget!`
//! (M94/T94.23, R-h-embedded-2).
//!
//! **A consumer that knows the core by another name** says so once per
//! type: `crate = path` on the container's `#[widget(..)]`, `#[app(..)]`
//! or `#[reload(..)]` (M92/T92.25). Every expansion names the core
//! `::fulgurite`, which resolves only where the dependency is called
//! that; with a path given, that path stands in its place (`crate_path`,
//! `in_crate`). `include_lss!` takes the same argument last, since it has
//! no attribute (M92/T92.94). `fixtures/renamed-dep` is a crate that
//! renames it.
#![forbid(unsafe_code)]

mod lss;

use proc_macro::TokenStream;
use proc_macro2::TokenStream as Ts2;
use quote::{quote, quote_spanned};
use syn::spanned::Spanned;
use syn::{parse_macro_input, Data, DeriveInput, Fields};

/// A container's declared mode. **Not `ops::Axis`** — that enum has two
/// variants and every method on it (`main`, `cross`, `size`, and the two
/// `Length` accessors) presupposes a main axis. A stack has none, so it
/// is a third *codegen* branch here rather than a third value there
/// (M11/T11.6).
#[derive(Clone, Copy, PartialEq)]
enum Axis {
    Row,
    Column,
    /// Children share the container's rect. Painted in order, so the
    /// last field is on top; hit in reverse, so the topmost is found
    /// first.
    Stack,
    /// Children flow left to right and wrap — M27/T27.8.
    ///
    /// **`wrap` and `grid` are one lowering, not two.** A grid is a wrap
    /// whose line break is a *count* instead of a width, and the rest —
    /// measuring loosely, accumulating a line, carrying the tallest
    /// child down — is identical. Two lowerings would have been two
    /// places for the cross-axis arithmetic to disagree, which is the
    /// `Deferring` shape in a macro.
    ///
    /// `None` wraps on width; `Some(n)` breaks every `n` children.
    Flow(Option<usize>),
}

/// `include_lss!(Tree, "file.lss" [, sheet] [, crate = path])` — a `.lss` stylesheet as
/// `const` rules, parsed while the crate compiles (M61,
/// `docs/plan-lss.md`). The expansion and its guarantees are described in
/// this crate's `lss` module; `fulgurite::include_lss`'s rustdoc is the
/// user's page.
#[proc_macro]
pub fn include_lss(input: TokenStream) -> TokenStream {
    lss::expand(input.into(), proc_macro::Span::call_site().local_file()).into()
}

/// `include_lss_theme!("file.lss", "dark" [, crate = path])` — the file's
/// `@theme dark` block as a `const` `Palette` (M62/T62.3). The user's page
/// is `fulgurite::include_lss_theme`'s rustdoc.
#[proc_macro]
pub fn include_lss_theme(input: TokenStream) -> TokenStream {
    lss::expand_theme(input.into(), proc_macro::Span::call_site().local_file()).into()
}

/// `include_lss_fills!("file.lss" [, crate = path])` — the file's `@fills`
/// table as a `&'static [Fill]` (M64/T64.4). The user's page is
/// `fulgurite::include_lss_fills`'s rustdoc.
#[proc_macro]
pub fn include_lss_fills(input: TokenStream) -> TokenStream {
    lss::expand_fills(input.into(), proc_macro::Span::call_site().local_file()).into()
}

/// `include_lss_media!(Tree, "file.lss" [, sheet] [, crate = path])` — the
/// file's `@media` blocks as a `&'static [Media]` (M64/T64.7). The user's
/// page is `fulgurite::include_lss_media`'s rustdoc.
#[proc_macro]
pub fn include_lss_media(input: TokenStream) -> TokenStream {
    lss::expand_media(input.into(), proc_macro::Span::call_site().local_file()).into()
}

#[proc_macro_derive(StaticTree, attributes(widget, widget_id, widget_class))]
pub fn derive_static_tree(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    let krate = crate_path(&input.attrs);
    match krate.and_then(|k| Ok(in_crate(expand(input)?, k.as_ref()))) {
        Ok(ts) => ts.into(),
        Err(e) => e.to_compile_error().into(),
    }
}

/// **Where the core is, when it is not `::fulgurite`** — M92/T92.25
/// (R-g-trait-13): `crate = path` on a container's `#[widget(..)]`,
/// `#[app(..)]` or `#[reload(..)]`.
///
/// Every expansion names the core by the absolute path `::fulgurite`,
/// which resolves only in a crate whose manifest calls the dependency
/// that. A consumer that renames it (`lightning = { package =
/// "fulgurite", .. }`), or reaches it through a facade crate's re-export,
/// had no derive at all. With `#[widget(row, crate = ::lightning)]` the
/// expansion is the same tokens with that path in place of `::fulgurite`
/// ([`in_crate`]).
///
/// **Any of the three attributes serves every derive on the type**, so a
/// struct that derives `StaticTree` and `Reloadable` says it once. Given
/// twice it is refused, as every other key is (M55/T55.2). Only the
/// `crate = path` argument is read here; the rest of each attribute is
/// its own derive's to parse, and each of those accepts the key and
/// skips it.
fn crate_path(attrs: &[syn::Attribute]) -> syn::Result<Option<syn::Path>> {
    let mut found: Option<syn::Path> = None;
    for attr in attrs {
        if !["widget", "app", "reload"].iter().any(|n| attr.path().is_ident(n)) {
            continue;
        }
        let Ok(list) = attr.meta.require_list() else { continue };
        for path in crate_args(list.tokens.clone())? {
            if let Some(first) = &found {
                let mut e = syn::Error::new_spanned(&path, "`crate` given twice: a type names the core once");
                e.combine(syn::Error::new_spanned(first, "the first is here"));
                return Err(e);
            }
            found = Some(path);
        }
    }
    Ok(found)
}

/// The paths of every `crate = path` argument in an attribute's tokens,
/// split at top-level commas. Lenient about the other arguments, which
/// have grammars of their own (`msg = Type`, `spacing = 4.0`).
fn crate_args(tokens: Ts2) -> syn::Result<Vec<syn::Path>> {
    use proc_macro2::TokenTree as Tt;
    let mut out = Vec::new();
    let mut segment: Vec<Tt> = Vec::new();
    let mut flush = |segment: &mut Vec<Tt>| -> syn::Result<()> {
        let is_crate = matches!(segment.first(), Some(Tt::Ident(i)) if i == "crate")
            && matches!(segment.get(1), Some(Tt::Punct(p)) if p.as_char() == '=');
        if is_crate {
            let rest: Ts2 = segment.drain(..).skip(2).collect();
            let path: syn::Path = syn::parse2(rest.clone()).map_err(|_| {
                syn::Error::new_spanned(
                    &rest,
                    "expected a path to the core after `crate =`, as in `crate = ::my_facade::fulgurite`",
                )
            })?;
            out.push(path);
        }
        segment.clear();
        Ok(())
    };
    for tt in tokens {
        match &tt {
            Tt::Punct(p) if p.as_char() == ',' => flush(&mut segment)?,
            _ => segment.push(tt),
        }
    }
    flush(&mut segment)?;
    Ok(out)
}

/// `true` when an attribute's arguments are `crate = path` and nothing
/// else: the one `#[widget(..)]` an enum switch takes.
fn only_names_the_crate(attr: &syn::Attribute) -> bool {
    use proc_macro2::TokenTree as Tt;
    let Ok(list) = attr.meta.require_list() else { return false };
    let tokens: Vec<Tt> = list.tokens.clone().into_iter().collect();
    let no_comma = !tokens.iter().any(|t| matches!(t, Tt::Punct(p) if p.as_char() == ','));
    no_comma
        && matches!(tokens.first(), Some(Tt::Ident(i)) if i == "crate")
        && matches!(tokens.get(1), Some(Tt::Punct(p)) if p.as_char() == '=')
}

/// An expansion with every leading `::fulgurite` replaced by `krate` —
/// [`crate_path`]'s second half. `None` is the default and returns the
/// tokens untouched.
///
/// A rewrite of the finished tokens, not a parameter threaded through
/// 320 `quote!` sites: a site added later cannot forget it. It is sound
/// because it runs only when the consumer has said the core is somewhere
/// else, and there `::fulgurite` resolves to nothing, so no token the
/// user wrote can mean it. Each replacement token takes the span of the
/// `fulgurite` it replaces, so an error the expansion provokes still
/// points where it did.
/// The keywords that can stand directly before a path without being part
/// of it. `crate`, `self`, `Self` and `super` are absent: they start one.
const KEYWORDS: [&str; 34] = [
    "as", "async", "await", "break", "const", "continue", "dyn", "else", "enum", "extern", "false", "fn", "for",
    "if", "impl", "in", "let", "loop", "match", "mod", "move", "mut", "pub", "ref", "return", "static", "struct",
    "trait", "true", "type", "unsafe", "use", "where", "while",
];

fn in_crate(ts: Ts2, krate: Option<&syn::Path>) -> Ts2 {
    use proc_macro2::{Group, TokenTree as Tt};
    use quote::ToTokens;
    let Some(krate) = krate else { return ts };
    let tokens: Vec<Tt> = ts.into_iter().collect();
    let mut out: Vec<Tt> = Vec::with_capacity(tokens.len());
    let is_colon = |t: Option<&Tt>, joint: bool| {
        matches!(t, Some(Tt::Punct(p)) if p.as_char() == ':'
            && (p.spacing() == proc_macro2::Spacing::Joint) == joint)
    };
    let mut i = 0;
    while i < tokens.len() {
        // `::fulgurite` with no path segment before it: not
        // `facade::fulgurite`, which is how a field's type names a
        // re-export. A keyword before it (`as ::fulgurite`, `impl
        // ::fulgurite`) is not a segment, and neither is the `>` that
        // closes `impl<A>` before the trait's path.
        let leading = match out.last() {
            Some(Tt::Ident(id)) => KEYWORDS.contains(&id.to_string().as_str()),
            _ => true,
        };
        if leading
            && is_colon(tokens.get(i), true)
            && is_colon(tokens.get(i + 1), false)
            && matches!(tokens.get(i + 2), Some(Tt::Ident(id)) if id == "fulgurite")
        {
            let span = tokens[i + 2].span();
            out.extend(krate.to_token_stream().into_iter().map(|mut t| {
                t.set_span(span);
                t
            }));
            i += 3;
            continue;
        }
        match &tokens[i] {
            Tt::Group(g) => {
                let mut inner = Group::new(g.delimiter(), in_crate(g.stream(), Some(krate)));
                inner.set_span(g.span());
                out.push(Tt::Group(inner));
            }
            other => out.push(other.clone()),
        }
        i += 1;
    }
    out.into_iter().collect()
}

/// `#[widget_class("row", "striped")]` — the documented spelling — or the
/// bare-ident form `#[widget_class(row, striped)]`. Both are accepted;
/// anything else is an error rather than an empty class list. On a field,
/// `dynamic("pos", "neg")` too (M64/T64.8, [`parse_classes`]).
///
/// This used to be `let _ = attr.parse_nested_meta(...)`, which silently
/// produced `&[]` for the *documented* form, because `parse_nested_meta`
/// yields paths and a string literal is not one. `Selector::Class` was
/// therefore unreachable through the derive for anyone who read the docs
/// (`docs/plan-review-fixes.md` F1.5).
/// The same, for a **struct-level** `#[widget_class(...)]` — the
/// container's own node.
///
/// **It was accepted and silently ignored until M27/T27.7.**
/// `attributes(widget, widget_id, widget_class)` let it through, nothing
/// read it, and the class never reached the table — so a rule written
/// against it matched no node. That is exactly the F1.5 shape the
/// comment above describes, one level up: the documented-looking
/// spelling produced `&[]`. Found because `every_stylesheet_rule_changes_something`
/// reported the rule as `Unmatched`, which is the sheet lint doing the
/// job it was built for (M25/T25.2).
///
/// **Dynamic classes on the container's own node** — M104/T104.6 (#8):
/// accepted when the container names the field that keeps their bits,
/// `#[widget(classes = field)]` (`keeps_bits`), and stored as a field's
/// are, after the static names with the prefix byte, at most four.
fn parse_struct_classes(attrs: &[syn::Attribute], keeps_bits: bool) -> syn::Result<Ts2> {
    let mut out: Vec<String> = Vec::new();
    let mut dynamic: Vec<String> = Vec::new();
    for attr in attrs {
        if !attr.path().is_ident("widget_class") {
            continue;
        }
        attr.parse_args_with(|input: syn::parse::ParseStream| {
            let names =
                syn::punctuated::Punctuated::<ClassName, syn::Token![,]>::parse_terminated(input)?;
            refuse_no_classes(attr, &names)?;
            for c in names {
                match c {
                    ClassName::Static(n, span) => {
                        if out.contains(&n) || dynamic.contains(&n) {
                            return Err(syn::Error::new(span, format!("the class `{n}` is declared twice on this container")));
                        }
                        out.push(n)
                    }
                    // M64/T64.8: a derived container keeps no field the
                    // derive could answer the bits from -- unless it names
                    // one (M104/T104.6).
                    ClassName::Dynamic(_, span) if !keeps_bits => {
                        return Err(syn::Error::new(
                            span,
                            "`dynamic(..)` on a derived container needs the field that keeps its bits: \
                             `#[widget(classes = field)]` with a `fulgurite::style::Classes` field; or put it \
                             on a field whose widget carries them (`Label`, `Button`, any `HasClasses`)",
                        ))
                    }
                    ClassName::Dynamic(ns, span) => {
                        for n in ns {
                            if dynamic.contains(&n) || out.contains(&n) {
                                return Err(syn::Error::new(span, format!("the class `{n}` is declared twice on this container")));
                            }
                            dynamic.push(n);
                        }
                        if dynamic.len() > 4 {
                            return Err(syn::Error::new(
                                span,
                                "a container declares at most 4 dynamic classes: four bits of `StateSet::DYNAMIC` \
                                 (`fulgurite::style::Classes::MAX`)",
                            ));
                        }
                    }
                }
            }
            Ok(())
        })?;
    }
    out.extend(dynamic.into_iter().map(|n| format!("\u{1f}{n}")));
    Ok(if out.is_empty() { quote! { &[] } } else { quote! { &[#(#out),*] } })
}

/// A field's classes, and whether it declares a dynamic one — M64/T64.8.
/// A dynamic class is stored after the static ones with the prefix byte
/// `fulgurite::style::DYN_PREFIX` (`\u{1f}`) before its name, which is how
/// `NodeDesc::with_classes` and the cascade tell it from a static one; at
/// most `Classes::MAX` (4), and none twice.
fn parse_classes(f: &syn::Field) -> syn::Result<(Ts2, bool)> {
    let mut out: Vec<String> = Vec::new();
    let mut dynamic: Vec<String> = Vec::new();
    for attr in &f.attrs {
        if !attr.path().is_ident("widget_class") {
            continue;
        }
        attr.parse_args_with(|input: syn::parse::ParseStream| {
            let names =
                syn::punctuated::Punctuated::<ClassName, syn::Token![,]>::parse_terminated(input)?;
            refuse_no_classes(attr, &names)?;
            for c in names {
                match c {
                    // M97/T97.22 (R-k-agent-reload-macros-3): a static
                    // name after a dynamic one of the same name was pushed
                    // unchecked, and its always-on copy defeated the toggle.
                    ClassName::Static(n, span) => {
                        if dynamic.contains(&n) || out.contains(&n) {
                            return Err(syn::Error::new(span, format!("the class `{n}` is declared twice on this field")));
                        }
                        out.push(n)
                    }
                    ClassName::Dynamic(ns, span) => {
                        for n in ns {
                            if dynamic.contains(&n) || out.contains(&n) {
                                return Err(syn::Error::new(span, format!("the class `{n}` is declared twice on this field")));
                            }
                            dynamic.push(n);
                        }
                        if dynamic.len() > 4 {
                            return Err(syn::Error::new(
                                span,
                                "a field declares at most 4 dynamic classes: four bits of `StateSet::DYNAMIC` \
                                 (`fulgurite::style::Classes::MAX`)",
                            ));
                        }
                    }
                }
            }
            Ok(())
        })?;
    }
    let has_dynamic = !dynamic.is_empty();
    out.extend(dynamic.into_iter().map(|n| format!("\u{1f}{n}")));
    Ok((if out.is_empty() { quote! { &[] } } else { quote! { &[#(#out),*] } }, has_dynamic))
}

/// **An empty `#[widget_class()]` or `dynamic()` is refused** — M97/T97.22
/// (R-k-close-18): it named no class, compiled, and was ignored, which is
/// "each key once, and nothing ignored" (M55/T55.2) missed on its empty
/// side.
fn refuse_no_classes(
    attr: &syn::Attribute,
    names: &syn::punctuated::Punctuated<ClassName, syn::Token![,]>,
) -> syn::Result<()> {
    if names.is_empty() {
        return Err(syn::Error::new_spanned(attr, "an empty `#[widget_class()]` names no class; name one or remove it"));
    }
    for c in names {
        if let ClassName::Dynamic(ns, span) = c {
            if ns.is_empty() {
                return Err(syn::Error::new(*span, "an empty `dynamic()` names no class; name one or remove it"));
            }
        }
    }
    Ok(())
}

/// One class name — a string literal or a bare identifier — or, since
/// M64/T64.8, `dynamic("pos", "neg")`: classes the widget turns on and off
/// at run time.
enum ClassName {
    Static(String, proc_macro2::Span),
    Dynamic(Vec<String>, proc_macro2::Span),
}

impl syn::parse::Parse for ClassName {
    fn parse(input: syn::parse::ParseStream) -> syn::Result<Self> {
        if input.peek(syn::Ident) && input.peek2(syn::token::Paren) {
            let kw: syn::Ident = input.fork().parse()?;
            if kw == "dynamic" {
                let kw: syn::Ident = input.parse()?;
                let content;
                syn::parenthesized!(content in input);
                let names = syn::punctuated::Punctuated::<StaticName, syn::Token![,]>::parse_terminated(&content)?;
                return Ok(ClassName::Dynamic(names.into_iter().map(|n| n.0).collect(), kw.span()));
            }
        }
        let span = input.span();
        Ok(ClassName::Static(input.parse::<StaticName>()?.0, span))
    }
}

/// A plain class name, a string literal or a bare identifier.
///
/// **Not empty, and no whitespace** (M97/T97.22,
/// R-k-agent-reload-macros-3): no selector can name `""`, and `.two
/// words` is two selectors, so either class would be styled by no rule.
/// `#[widget_id("")]` is refused for the same reason (M55).
struct StaticName(String);

impl syn::parse::Parse for StaticName {
    fn parse(input: syn::parse::ParseStream) -> syn::Result<Self> {
        if input.peek(syn::LitStr) {
            let lit = input.parse::<syn::LitStr>()?;
            let v = lit.value();
            if v.is_empty() {
                return Err(syn::Error::new_spanned(lit, "an empty class name: no selector can name it"));
            }
            if v.chars().any(char::is_whitespace) {
                return Err(syn::Error::new_spanned(
                    lit,
                    format!("the class name `{v}` holds whitespace: `.{v}` would be more than one selector, so no rule can name it"),
                ));
            }
            Ok(StaticName(v))
        } else if input.peek(syn::Ident) {
            Ok(StaticName(input.parse::<syn::Ident>()?.to_string()))
        } else {
            Err(input.error("expected a class name: `\"striped\"` or `striped`"))
        }
    }
}

/// `#[widget_id("save")]`. The bare-ident form is rejected rather than
/// silently yielding an empty id — `wid` is the agent's stable address
/// and a selector input, so a dropped one fails far from the typo.
///
/// **So are a second one and an empty one** — M55/T55.2 (R16-F4). This
/// returned the *first* `#[widget_id]` and dropped the rest, and
/// `#[widget_id("")]` meant the same as no id at all: both compiled, and
/// the author's selector then matched nothing, far from the attribute.
/// One on the struct is refused in [`expand`].
fn parse_wid(f: &syn::Field) -> syn::Result<String> {
    let mut found: Option<(&syn::Attribute, String)> = None;
    for attr in &f.attrs {
        if attr.path().is_ident("widget_id") {
            let lit: syn::LitStr = attr.parse_args().map_err(|_| {
                syn::Error::new_spanned(
                    attr,
                    "expected a string literal: `#[widget_id(\"save\")]`",
                )
            })?;
            if lit.value().is_empty() {
                return Err(syn::Error::new_spanned(
                    &lit,
                    "an empty `#[widget_id]` addresses nothing; name the node or remove the attribute",
                ));
            }
            if let Some((prev, _)) = found {
                let mut e = syn::Error::new_spanned(attr, "a second `#[widget_id]` on one field");
                e.combine(syn::Error::new_spanned(prev, "the first is here"));
                return Err(e);
            }
            found = Some((attr, lit.value()));
        }
    }
    Ok(found.map(|(_, id)| id).unwrap_or_default())
}

/// Refuse `#[widget_id]` on a container struct — M55/T55.2 (R16-F4).
///
/// A node's id is given by the field that holds it, in its *parent*: the
/// struct's own node is the root, or a field of some other container,
/// and that field is where its id goes. On the struct it was accepted and
/// nothing read it, so the root kept the empty id.
fn refuse_struct_wid(attrs: &[syn::Attribute]) -> syn::Result<()> {
    match attrs.iter().find(|a| a.path().is_ident("widget_id")) {
        Some(a) => Err(syn::Error::new_spanned(
            a,
            "`#[widget_id]` goes on the field that holds this container, not on the struct: \
             a node's id is given by its parent",
        )),
        None => Ok(()),
    }
}

/// Refuse a `StaticTree` attribute on an enum or its variants — M55/T55.2.
///
/// An enum is a variant switch: it has no axis, and its node's id and
/// classes come from the field that holds it. `attributes(widget,
/// widget_id, widget_class)` let all three through here, and nothing
/// read them.
fn refuse_enum_attrs(data: &syn::DataEnum, attrs: &[syn::Attribute]) -> syn::Result<()> {
    let is_ours = |a: &&syn::Attribute| {
        ["widget", "widget_id", "widget_class"].iter().any(|n| a.path().is_ident(n))
    };
    let variant_attrs = data.variants.iter().flat_map(|v| {
        v.attrs.iter().chain(v.fields.iter().flat_map(|f| f.attrs.iter()))
    });
    // The one exception (M92/T92.25): `#[widget(crate = path)]` on the
    // enum itself, which is where a renamed core is named for it.
    let attrs = attrs.iter().filter(|a| !(a.path().is_ident("widget") && only_names_the_crate(a)));
    match attrs.chain(variant_attrs).find(is_ours) {
        Some(a) => Err(syn::Error::new_spanned(
            a,
            "an enum widget takes no `#[widget]`, `#[widget_id]` or `#[widget_class]`: it has no \
             axis, and its id and classes go on the field that holds it (`#[widget(crate = path)]` \
             alone is the exception)",
        )),
        None => Ok(()),
    }
}

/// Reject a generic or lifetime-parameterized item with one sentence,
/// where the derive has no generic lowering: an enum widget, a
/// `Reloadable` enum, and a reloadable application.
///
/// `expand_enum` and `expand_reloadable_enum` ignore `generics`
/// entirely, so a generic enum produced a cascade of a dozen raw
/// resolution failures inside generated code. Three lines turn that into
/// one error at the parameter list (F6.2). A struct takes type and const
/// parameters since M92/T92.98; see [`generic_parts`].
fn reject_generics(input: &DeriveInput, what: &str) -> syn::Result<()> {
    if !input.generics.params.is_empty() {
        return Err(syn::Error::new_spanned(
            &input.generics,
            format!("{what} does not support generic or lifetime parameters"),
        ));
    }
    Ok(())
}

/// What a derive on a generic struct needs, M92/T92.98: the struct's
/// generics with one bound added per field, so `struct Panel<W> { body: W }`
/// needs no bound written on it, and an unmet one is reported at the
/// field's type.
///
/// **A lifetime parameter is refused.** A tree owns its widgets: the
/// tables are `'static` data and a node is reached as `&dyn Node` for as
/// long as the host lives, so a borrowed field has nothing to borrow from.
fn generic_parts(
    input: &DeriveInput,
    what: &str,
    field_bounds: impl Iterator<Item = Ts2>,
) -> syn::Result<syn::Generics> {
    if let Some(l) = input.generics.lifetimes().next() {
        return Err(syn::Error::new_spanned(
            l,
            format!("{what} does not support lifetime parameters: a tree owns its widgets"),
        ));
    }
    let mut g = input.generics.clone();
    if !g.params.is_empty() {
        let w = g.make_where_clause();
        for b in field_bounds {
            w.predicates.push(syn::parse2(b)?);
        }
    }
    Ok(g)
}

/// Where a helper attribute can sit on the item a derive is given.
#[derive(Clone, Copy, PartialEq, Eq)]
enum At {
    /// The struct, enum or union itself.
    Type,
    /// A struct's (or union's) field.
    Field,
    /// An enum's variant.
    Variant,
    /// A field of an enum's variant.
    VariantField,
}

impl At {
    fn name(self) -> &'static str {
        match self {
            At::Type => "the type",
            At::Field => "a field",
            At::Variant => "a variant",
            At::VariantField => "a variant's field",
        }
    }
}

/// **A derive's attribute where that derive does not read it is refused**
/// — M98/T98.22 (R-m-agent-reload-macros-1). `attributes(..)` makes a
/// helper legal on *every* position of the item, so a field-level
/// `#[widget(column)]`, a field-level `#[app(after_update = f)]`, a
/// struct-level `#[state]` or `#[bind(..)]`, and a `#[reload(keep)]` on a
/// `Reloadable` enum's variant or its field all compiled and did nothing.
/// Each derive lists, per attribute it declares, the positions it reads
/// and where the attribute goes, in words; any other position is an
/// error at the attribute. It runs after a derive's own
/// position checks (`refuse_struct_wid`, `refuse_enum_attrs`,
/// `refuse_type_level_reload`), whose sentences are the more specific.
/// Only a derive's own attributes are judged: another derive on the same
/// item reads its own.
fn refuse_misplaced(input: &DeriveInput, derive: &str, reads: &[(&str, &[At], &str)]) -> syn::Result<()> {
    let check = |attrs: &[syn::Attribute], at: At| -> syn::Result<()> {
        for a in attrs {
            let Some((name, ok, goes)) = reads.iter().find(|(n, _, _)| a.path().is_ident(n)) else { continue };
            if !ok.contains(&at) {
                return Err(syn::Error::new_spanned(
                    a,
                    format!("`#[{name}]` on {} is not read by `{derive}`, so it would do nothing: {goes}", at.name()),
                ));
            }
        }
        Ok(())
    };
    check(&input.attrs, At::Type)?;
    match &input.data {
        Data::Struct(d) => {
            for f in &d.fields {
                check(&f.attrs, At::Field)?;
            }
        }
        Data::Enum(d) => {
            for v in &d.variants {
                check(&v.attrs, At::Variant)?;
                for f in &v.fields {
                    check(&f.attrs, At::VariantField)?;
                }
            }
        }
        Data::Union(d) => {
            for f in &d.fields.named {
                check(&f.attrs, At::Field)?;
            }
        }
    }
    Ok(())
}

fn expand(input: DeriveInput) -> syn::Result<Ts2> {
    let name = &input.ident;
    let name_str = name.to_string();

    // An enum is a variant switch, not a container: it has no axis and
    // takes no `#[widget(...)]`.
    if let Data::Enum(e) = &input.data {
        reject_generics(&input, "StaticTree on an enum")?;
        refuse_enum_attrs(e, &input.attrs)?;
        let line = input.ident.span().start().line as u32;
        return expand_enum(name, &name_str, e, line);
    }
    refuse_struct_wid(&input.attrs)?;
    refuse_misplaced(
        &input,
        "StaticTree",
        &[
            ("widget", &[At::Type], "it goes on the container struct"),
            ("widget_id", &[At::Field], "it goes on the field that holds the node"),
            ("widget_class", &[At::Type, At::Field], "it goes on the container struct or a field"),
        ],
    )?;

    // ---- #[widget(row|column|stack, spacing = <f32>, fuse)] ----
    //
    // **Every key once** — M55/T55.2 (R16-F4). They used to overwrite:
    // `#[widget(row, column)]` laid out as a column, and so did the same
    // two keywords in two separate `#[widget]` attributes, which read as
    // though both applied. An axis given twice names the first; any
    // other key given twice is refused at the repeat.
    let mut axis = None;
    let mut axis_kw: Option<syn::Path> = None;
    let mut seen: Vec<String> = Vec::new();
    let mut spacing = 0.0f32;
    let mut spacing_span = None;
    let mut columns: Option<usize> = None;
    let mut columns_span: Option<syn::LitInt> = None;
    let mut fuse = false;
    // M104/T104.6 (#8): the field that keeps the container's dynamic-class
    // bits, which is then not a child.
    let mut classes_field: Option<syn::Ident> = None;
    for attr in &input.attrs {
        if !attr.path().is_ident("widget") {
            continue;
        }
        attr.parse_nested_meta(|meta| {
            // `crate = path` is `crate_path`'s (M92/T92.25); it refuses a
            // second one itself.
            if meta.path.is_ident("crate") {
                let _: syn::Path = meta.value()?.parse()?;
                return Ok(());
            }
            let mode = if meta.path.is_ident("row") {
                Some(Axis::Row)
            } else if meta.path.is_ident("column") {
                Some(Axis::Column)
            } else if meta.path.is_ident("stack") {
                Some(Axis::Stack)
            } else if meta.path.is_ident("wrap") {
                Some(Axis::Flow(None))
            } else if meta.path.is_ident("grid") {
                Some(Axis::Flow(Some(0)))
            } else {
                None
            };
            if let Some(mode) = mode {
                if let Some(first) = &axis_kw {
                    let name = |p: &syn::Path| p.get_ident().map(|i| i.to_string()).unwrap_or_default();
                    let mut e = meta.error(format!(
                        "a second container mode: `{}` after `{}` — a container has one",
                        name(&meta.path),
                        name(first)
                    ));
                    e.combine(syn::Error::new_spanned(first, "the first is here"));
                    return Err(e);
                }
                axis = Some(mode);
                axis_kw = Some(meta.path.clone());
                return Ok(());
            }
            let key = meta.path.get_ident().map(|i| i.to_string()).unwrap_or_default();
            if seen.contains(&key) {
                return Err(meta.error(format!("`{key}` given twice")));
            }
            if meta.path.is_ident("columns") {
                let lit: syn::LitInt = meta.value()?.parse()?;
                columns = Some(lit.base10_parse()?);
                columns_span = Some(lit);
            } else if meta.path.is_ident("spacing") {
                let lit: syn::LitFloat = meta.value()?.parse()?;
                spacing = lit.base10_parse()?;
                // **Finite, at its literal** (M95/T95.7, R-i-agent-5):
                // `base10_parse::<f32>` reads `1e39` as infinity without an
                // error, and emitting that tripped proc_macro2's own
                // `assert!(f.is_finite())` -- a panicked derive, not a
                // spanned error.
                if !spacing.is_finite() {
                    return Err(syn::Error::new_spanned(
                        &lit,
                        "`spacing` must be a finite number of px that fits an `f32`",
                    ));
                }
                spacing_span = Some(lit);
            } else if meta.path.is_ident("fuse") {
                fuse = true;
            } else if meta.path.is_ident("classes") {
                classes_field = Some(meta.value()?.parse()?);
            } else {
                return Err(meta.error(
                    "expected `row`, `column`, `stack`, `wrap`, `grid`, \
                     `columns = <int>`, `spacing = <float>`, `fuse`, `classes = field`, or `crate = path`",
                ));
            }
            seen.push(key);
            Ok(())
        })?;
    }
    let Some(axis) = axis else {
        return Err(syn::Error::new_spanned(
            &input.ident,
            "StaticTree needs #[widget(row)], #[widget(column)], #[widget(stack)], \
             #[widget(wrap)] or #[widget(grid, columns = N)]",
        ));
    };
    // **`columns` belongs to `grid` and nothing else.** Accepting it on
    // a row and ignoring it is the shape the `stack`/`spacing` check
    // below exists to refuse, so it is an error at the token that asked.
    // (The same shape as a repeated key, which the loop above refuses —
    // M55/T55.2.)
    let axis = match (axis, columns) {
        (Axis::Flow(Some(_)), Some(0)) => {
            return Err(syn::Error::new_spanned(
                columns_span.unwrap(),
                "a grid needs at least one column",
            ))
        }
        (Axis::Flow(Some(_)), Some(c)) => Axis::Flow(Some(c)),
        (Axis::Flow(Some(_)), None) => {
            return Err(syn::Error::new_spanned(
                &input.ident,
                "#[widget(grid)] needs `columns = <int>`; without one it is a wrap",
            ))
        }
        (_, Some(_)) => {
            return Err(syn::Error::new_spanned(
                columns_span.unwrap(),
                "`columns` applies to `grid` only — a row, column, stack or wrap has none",
            ))
        }
        (other, None) => other,
    };
    // **A stack has no gaps to space.** Accepting the attribute and
    // ignoring it is the shape that makes someone spend an afternoon on
    // a layout that was never going to move, so it is an error at the
    // token that asked for it.
    if axis == Axis::Stack {
        if let Some(lit) = spacing_span {
            return Err(syn::Error::new_spanned(
                lit,
                "`spacing` has no meaning on #[widget(stack)]: its children share one rect \
                 rather than sitting next to each other",
            ));
        }
    }
    let Data::Struct(data) = &input.data else {
        return Err(syn::Error::new_spanned(
            &input.ident,
            "StaticTree derives structs (containers) and enums (variant switches)",
        ));
    };
    let Fields::Named(fields) = &data.fields else {
        return Err(syn::Error::new_spanned(&input.ident, "StaticTree needs named fields"));
    };

    // **The children: every field but the one that keeps the bits**
    // (M104/T104.6). That field is data, not a node: it takes no table
    // entry, no layout and no attribute a node takes.
    let mut classes_ty_span = proc_macro2::Span::call_site();
    if let Some(c) = &classes_field {
        let Some(f) = fields.named.iter().find(|f| f.ident.as_ref() == Some(c)) else {
            return Err(syn::Error::new_spanned(c, format!("`#[widget(classes = {c})]` names no field of this struct")));
        };
        classes_ty_span = syn::spanned::Spanned::span(&f.ty);
        if let Some(a) = f.attrs.iter().find(|a| a.path().is_ident("widget_id") || a.path().is_ident("widget_class")) {
            return Err(syn::Error::new_spanned(
                a,
                "the field `#[widget(classes = ..)]` names keeps the container's class bits and is not a node: \
                 it takes no `#[widget_id]` or `#[widget_class]`",
            ));
        }
    }
    let kids: Vec<&syn::Field> =
        fields.named.iter().filter(|f| classes_field.as_ref().is_none_or(|c| f.ident.as_ref() != Some(c))).collect();
    let field_ident: Vec<_> = kids.iter().map(|f| f.ident.clone().unwrap()).collect();
    let field_ty: Vec<_> = kids.iter().map(|f| f.ty.clone()).collect();
    // M98/T98.24: a row or column keeps a run per child, so its level grows
    // with them; a stack, wrap or grid barely does (`desc::level_stack_bytes`).
    let stack_per_child = match axis {
        Axis::Row | Axis::Column => quote! { ::fulgurite::desc::LINE_CHILD_STACK_BYTES },
        Axis::Stack | Axis::Flow(_) => quote! { ::fulgurite::desc::CHILD_STACK_BYTES },
    };
    let stack_children = field_ty.len();
    // **A generic struct** — M92/T92.98. `Row<S>` holding a `CheckBox<S>`
    // is one component for every application's state type. Each field's
    // type is bounded `Widget` on the impls, and the tables are built
    // another way (`tables` below), because an array's length may not
    // depend on a type parameter.
    let generics = generic_parts(
        &input,
        "StaticTree",
        field_ty.iter().map(|t| quote_spanned! {t.span()=> #t: ::fulgurite::widget::Widget }),
    )?;
    let is_generic = !generics.params.is_empty();
    let (impl_g, ty_g, where_g) = generics.split_for_impl();
    let self_ty = quote! { #name #ty_g };
    // The `Handlers<__LnS>` impl's own generics: the struct's, and the
    // handler state it is generic in.
    let mut handler_generics = generics.clone();
    handler_generics.params.insert(0, syn::parse_quote!(__LnS));
    {
        let w = handler_generics.make_where_clause();
        for t in &field_ty {
            w.predicates.push(syn::parse_quote!(#t: ::fulgurite::event::Handlers<__LnS>));
        }
    }
    let (handler_impl_g, _, handler_where_g) = handler_generics.split_for_impl();
    let n = field_ident.len();
    let n_f32 = n as f32;
    let sp = spacing;
    let spaced_total = if n > 1 { spacing * (n - 1) as f32 } else { 0.0 };
    let first_child: u32 = if n > 0 { 1 } else { 0 };
    let child_count = n as u16;
    let has_children = n > 0;

    // §9 provenance + author ids.
    let root_line = input.ident.span().start().line as u32;
    // **M104/T104.6 (#8): a container that keeps class bits answers them.**
    // `#[widget(classes = field)]` names a `fulgurite::style::Classes` the
    // application writes (`#[bind(ui.row.bits, ..)]`'s value form, or a
    // repeater's row bind); the container's `style_state` answers it, as a
    // `Label`'s does, so the host's snapshot (main table) and a repeater's
    // per-row variant (`Repeat`) read the bits, and `HasClasses` lets a
    // parent's field declare `dynamic(..)` on it too. Spelled through a
    // typed binding so a field of another type is reported at the field.
    let (classes_impl, classes_state) = match &classes_field {
        Some(c) => {
            // The field's own ident, re-spanned (a raw `r#name` stays one).
            let mut at = c.clone();
            at.set_span(classes_ty_span);
            let bits_let = quote_spanned! {classes_ty_span=>
                let bits: &::fulgurite::style::Classes = &self.#at;
            };
            (
            quote! {
                impl #impl_g ::fulgurite::style::HasClasses for #self_ty #where_g {}
            },
            quote! {
                fn style_state(&self) -> ::fulgurite::style::StateSet {
                    #bits_let
                    bits.state()
                }
            },
        )
        }
        None => (quote! {}, quote! {}),
    };
    let field_line: Vec<u32> =
        kids.iter().map(|f| f.ident.as_ref().unwrap().span().start().line as u32).collect();
    let root_classes = parse_struct_classes(&input.attrs, classes_field.is_some())?;
    let (field_classes, field_dynamic): (Vec<Ts2>, Vec<bool>) = kids
        .iter()
        .map(|f| parse_classes(f))
        .collect::<syn::Result<Vec<_>>>()?
        .into_iter()
        .unzip();
    // M64/T64.8: a field declaring a dynamic class names a type that can
    // carry the bits, or the build stops here.
    let field_dyn_check: Vec<Ts2> = field_dynamic
        .iter()
        .zip(field_ty.iter())
        .map(|(d, ty)| if *d { quote! { let _: () = <#ty as ::fulgurite::style::HasClasses>::CARRIES_CLASSES; } } else { quote! {} })
        .collect();
    let field_wid: Vec<String> =
        kids.iter().map(|f| parse_wid(f)).collect::<syn::Result<Vec<_>>>()?;

    // Only the row/column bodies mention it; the stack bodies have no
    // axis to name.
    let axis_expr = match axis {
        // A flow runs along the row axis; its wrapping is the cross one.
        Axis::Row | Axis::Stack | Axis::Flow(_) => quote! { ::fulgurite::ops::Axis::Row },
        Axis::Column => quote! { ::fulgurite::ops::Axis::Column },
    };
    // A container fills across its cross axis and shrinks along its main
    // one — the shape that makes a column of rows behave as expected.
    let (default_w, default_h) = (
        quote! { ::fulgurite::Length::FILL },
        quote! { ::fulgurite::Length::Shrink },
    );
    let _ = (n_f32, spaced_total);

    // `fuse` is a *call style*, not a separate lowering: the same bodies
    // with static calls, so the subtree monomorphizes into one kind.
    //
    // The field's own identifier, not one rebuilt from its name: `"r#type"`
    // is no identifier `syn::Ident::new` accepts, so a raw-identifier field
    // panicked the derive (M98/T98.23, R-m-agent-reload-macros-2).
    let call_child = |m: &syn::Ident| {
        if fuse {
            quote! { let d = &mut self.#m; }
        } else {
            quote! { let d: &mut dyn ::fulgurite::Node = &mut self.#m; }
        }
    };
    let call_child_ref = |m: &syn::Ident| {
        if fuse {
            quote! { let d = &self.#m; }
        } else {
            quote! { let d: &dyn ::fulgurite::Node = &self.#m; }
        }
    };
    let mut_calls: Vec<Ts2> = field_ident.iter().map(call_child).collect();
    let ref_calls: Vec<Ts2> = field_ident.iter().map(call_child_ref).collect();
    // Each child's start index as a `const` expression, so the hit walk
    // can run in **reverse** without accumulating `at` forward. A stack
    // paints in field order, so the last field is on top and must be
    // hit first; every other container may walk forward because its
    // children cannot overlap (M11/T11.6).
    let child_at: Vec<Ts2> = (0..n)
        .map(|k| {
            let prev = field_ty[..k].to_vec();
            quote! { i + 1 #( + <#prev as ::fulgurite::widget::Widget>::NODE_COUNT )* }
        })
        .collect();

    let opaque_stmt = if cfg!(feature = "rdyn_opaque") && !fuse {
        quote! { let d = ::core::hint::black_box(d); }
    } else {
        quote! {}
    };

    // Declared, not inferred: `W1004` must tell an intended overlap from
    // an accidental one, and geometry cannot.
    let overlaps_impl = match axis {
        Axis::Stack => quote! {
            fn overlaps_children(&self) -> bool {
                true
            }
        },
        // A flow's children cannot overlap: each is placed past the
        // last, and a wrap moves *down* rather than back over.
        Axis::Row | Axis::Column | Axis::Flow(_) => quote! {},
    };

    // ---- the three bodies that differ by mode (M11/T11.6) ----
    //
    // `paint` is **not** among them: a stack paints its children in
    // field order exactly as a row does, and that order is what puts the
    // last field on top. Only measuring, placing and hitting change.
    let layout_use = match axis {
        Axis::Row | Axis::Column => quote! {
            use ::fulgurite::ops::{
                inner_limits, loose_child, resolve_self, spaced, Axis,
            };
        },
        Axis::Stack => quote! {
            use ::fulgurite::ops::{inner_limits, resolve_self, stack_child};
        },
        Axis::Flow(_) => quote! {
            use ::fulgurite::ops::{inner_limits, resolve_self};
        },
    };
    let place_use = match axis {
        Axis::Row | Axis::Column => quote! {
            use ::fulgurite::ops::{align_offset, Axis};
        },
        Axis::Stack => quote! {
            use ::fulgurite::ops::align_offset;
        },
        // A flow positions from the sizes `layout` already recorded; it
        // needs no alignment helper, because a wrapped line is packed
        // from its start by definition.
        Axis::Flow(_) => quote! {},
    };

    // A grid's column count, and whether this flow is one (M57/A19): a
    // grid places every cell at its *column's* x, a wrap packs each line.
    // `flow_col` is a cell's column: a wrap has one, and emitting it as
    // `in_line % 1` put clippy's modulo-one lint on every crate that derives
    // a `wrap` (the M56 merge's clippy gate, `tests/flow.rs`).
    let (flow_cols, flow_grid, flow_col) = match axis {
        Axis::Flow(Some(c)) => (quote! { #c }, quote! { true }, quote! { in_line % #c }),
        _ => (quote! { 1usize }, quote! { false }, quote! { 0usize }),
    };
    // `None` wraps on the line's width; `Some(n)` breaks every `n`.
    let flow_break = match axis {
        Axis::Flow(Some(c)) => quote! { in_line >= #c },
        _ => quote! { in_line > 0 && cur + s.w > inner.max_w + 0.01 },
    };
    let layout_body = match axis {
        Axis::Row | Axis::Column => quote! {
                    let axis = #axis_expr;
                    let inner = inner_limits(limits, me.padding);
                    // **Gaps between visible children only** — M91,
                    // R-macros-3. A hidden child takes no space, so it
                    // takes no gap either; counting every field doubled
                    // the gap where the middle of three was hidden.
                    // Nor does one that hides *itself* in its own
                    // `layout` -- a `None`, a closed `Veil`, a `Popup`:
                    // `ops::occupies` asks the field as well as its style,
                    // since by the time it is laid out it has been counted
                    // (M104/T104.0, GitHub #6, #7, #10).
                    let shown = 0usize #( + ::fulgurite::ops::occupies(<#field_ty as ::fulgurite::widget::Widget>::SEEDS, &style[#child_at], &self.#field_ident) as usize )*;
                    let gaps = spaced(shown, me.spacing);
                    // What `Fill` divides up. Normally the inner
                    // maximum; inside a scroll region that maximum is
                    // unbounded, and dividing infinity among portions
                    // produces NaN sizes (A5). `fill_extent` answers
                    // with the scroller's viewport there.
                    let fill_span = cx.fill_extent(
                        axis.main_of(inner),
                        ::fulgurite::ops::is_vertical(axis),
                    );

                    // Scan 1: everything that is neither Fill nor
                    // Flexible along the main axis. Shrink children
                    // measure their content here.
                    let mut used = gaps;
                    let mut cross = 0.0f32;
                    let mut portions: u32 = 0;
                    let mut flex_portions: u32 = 0;
                    let mut at = i + 1;
                    #(
                        {
                            let cs = style[at];
                            let l = axis.main_len(&cs);
                            // A hidden child takes no Fill or Flexible
                            // portion (R-macros-3): it is laid out here,
                            // where its own `layout` zeroes its subtree,
                            // and scan 2 passes it by.
                            let shown = ::fulgurite::ops::occupies(<#field_ty as ::fulgurite::widget::Widget>::SEEDS, &style[at], &self.#field_ident);
                            if shown && l.is_fill() {
                                portions += l.portion() as u32;
                            } else if shown && l.is_flexible() {
                                flex_portions += l.flex_portion() as u32;
                            } else {
                                let avail = (axis.main_of(inner) - used).max(0.0);
                                #mut_calls
                                #opaque_stmt
                                // M63/T63.2: offered its room less its
                                // margin, and taking its box plus it.
                                // The plain arm is the call this site always made, with its
                                // offer inline: a named temporary moved the firmware's stack
                                // slots and grew its cold frame 336 B (T63.2).
                                // M64/T64.10: the child's own `align-self`
                                // over the container's (`ops::align_for`).
                                let s = if ::fulgurite::ops::HONOURS_MARGIN && !style[at].margin.is_none() {
                                    let lim = loose_child(axis, inner, avail, ::fulgurite::ops::align_for(me.align, &style[at]));
                                    let shown_m = ::fulgurite::ops::occupies(<#field_ty as ::fulgurite::widget::Widget>::SEEDS, &style[at], &*d);
                                    ::fulgurite::ops::lay_in_margin(d, cx, lim.min_w, lim.max_w, lim.min_h, lim.max_h, style, st, at, shown_m)
                                } else {
                                    d.layout(cx, loose_child(axis, inner, avail, ::fulgurite::ops::align_for(me.align, &style[at])), style, st, at)
                                };
                                used += axis.main(s);
                                // A child that stretches across the
                                // container conforms to it; it must not
                                // also define its cross size, or a
                                // `Fill` spacer in a `Shrink` row would
                                // inflate the row to the whole viewport.
                                // Its natural size is counted below,
                                // where this container shrinks across
                                // (M104/T104.13, `ops::HONOURS_SHRINK_FILL`).
                                if !axis.cross_len(&cs).is_fill() {
                                    cross = cross.max(axis.cross(s));
                                }
                            }
                            at += <#field_ty as ::fulgurite::widget::Widget>::NODE_COUNT;
                        }
                    )*

                    // Scan 2, in two rounds over one emitted body (M85/T85.1).
                    //
                    // **2a** lays each Flexible child out once, under a
                    // main-axis maximum of its share of what is left —
                    // shares counted over Flexible and Fill portions
                    // together — so it ends at min(content, share).
                    // **2b** divides what is left after that among the
                    // fills: what a Flexible child leaves goes to the
                    // fills and **never to another Flexible**, so every
                    // child is laid out exactly once (K85a). No
                    // freeze-and-redistribute loop exists, because
                    // nothing here can be squeezed below its content.
                    //
                    // One body run twice, not two bodies, with what differs
                    // between the rounds decided out of line by
                    // `ops::Round` (whose doc says why a body asks
                    // `takes` and then `limits`: the stack). A second
                    // copy of every field's call cost 1,616 B of firmware `.text`, over K4's 1,000
                    // (`docs/results-layout-input.md` T85.1). A round with
                    // no children of its kind is skipped, so a row without
                    // Flexible divides exactly as it always did, and one
                    // with no fills — the common case — runs neither.
                    let mut free = (fill_span - used).max(0.0);
                    let mut flex_used = 0.0f32;
                    // The round count is opaque so the loop is not
                    // unrolled back into two bodies.
                    let rounds = ::core::hint::black_box(2u8);
                    let mut r = 0u8;
                    while r < rounds {
                        let fills = r == 1;
                        r += 1;
                        if fills {
                            free = (free - flex_used).max(0.0);
                        }
                        if (if fills { portions } else { flex_portions }) == 0 {
                            continue;
                        }
                        let round = ::fulgurite::ops::Round {
                            axis,
                            inner,
                            align: me.align,
                            fills,
                            free,
                            div: (if fills { portions } else { portions + flex_portions }) as f32,
                        };
                        let mut at = i + 1;
                    #(
                        {
                            if ::fulgurite::ops::occupies(<#field_ty as ::fulgurite::widget::Widget>::SEEDS, &style[at], &self.#field_ident) && round.takes(&style[at]) {
                                #mut_calls
                                #opaque_stmt
                                // The plain arm is the call this site always made, with its
                                // offer inline: a named temporary moved the firmware's stack
                                // slots and grew its cold frame 336 B (T63.2).
                                let s = if ::fulgurite::ops::HONOURS_MARGIN && !style[at].margin.is_none() {
                                    let lim = round.limits(&style[at]);
                                    let shown_m = ::fulgurite::ops::occupies(<#field_ty as ::fulgurite::widget::Widget>::SEEDS, &style[at], &*d);
                                    ::fulgurite::ops::lay_in_margin(d, cx, lim.min_w, lim.max_w, lim.min_h, lim.max_h, style, st, at, shown_m)
                                } else {
                                    d.layout(cx, round.limits(&style[at]), style, st, at)
                                };
                                used += axis.main(s);
                                flex_used += round.flexible_took(axis.main(s));
                                if !axis.cross_len(&style[at]).is_fill() {
                                    cross = cross.max(axis.cross(s));
                                }
                            }
                            at += <#field_ty as ::fulgurite::widget::Widget>::NODE_COUNT;
                        }
                    )*
                        let _ = at;
                    }

                    // **Fill inside shrink** — M104/T104.13 (GitHub #15),
                    // `ops::HONOURS_SHRINK_FILL`, a `const` the firmware
                    // folds to nothing. Only where this container's own cross
                    // axis resolves from its content: each shown cross-`Fill`
                    // child (one with no margin; `lay_in_margin` is the
                    // scans' path for those) is laid out under an unbounded
                    // cross axis, where `Fill` is its content, and counted;
                    // then again at the extent this container settles on, so
                    // its descendants are measured against that and not the
                    // looser bound the scans offered.
                    if ::fulgurite::ops::HONOURS_SHRINK_FILL && ::fulgurite::ops::shrinks_across(axis, me) {
                        let mut natural = false;
                        let mut at = i + 1;
                    #(
                        {
                            if ::fulgurite::ops::occupies(<#field_ty as ::fulgurite::widget::Widget>::SEEDS, &style[at], &self.#field_ident)
                                && axis.cross_len(&style[at]).is_fill()
                                && (!::fulgurite::ops::HONOURS_MARGIN || style[at].margin.is_none())
                            {
                                #mut_calls
                                let before = axis.main(st[at].size);
                                let s = d.layout(cx, ::fulgurite::ops::natural_limits(axis, st[at].constraints), style, st, at);
                                used += axis.main(s) - before;
                                cross = cross.max(axis.cross(s));
                                natural = true;
                            }
                            at += <#field_ty as ::fulgurite::widget::Widget>::NODE_COUNT;
                        }
                    )*
                        let _ = at;
                        if natural {
                            let extent = ::fulgurite::ops::shrink_extent(axis, limits, me, used, cross);
                            let mut at = i + 1;
                    #(
                            {
                                if ::fulgurite::ops::occupies(<#field_ty as ::fulgurite::widget::Widget>::SEEDS, &style[at], &self.#field_ident)
                                    && axis.cross_len(&style[at]).is_fill()
                                    && (!::fulgurite::ops::HONOURS_MARGIN || style[at].margin.is_none())
                                {
                                    #mut_calls
                                    let before = axis.main(st[at].size);
                                    let s = d.layout(cx, ::fulgurite::ops::at_extent(axis, st[at].constraints, extent), style, st, at);
                                    used += axis.main(s) - before;
                                }
                                at += <#field_ty as ::fulgurite::widget::Widget>::NODE_COUNT;
                            }
                    )*
                            let _ = at;
                        }
                    }

                    let content = axis.size(used, cross);
                    let padded = ::fulgurite::Size {
                        w: content.w + me.padding.horizontal(),
                        h: content.h + me.padding.vertical(),
                    };
        },
        // **Every child is offered the same box.** There is no scan for
        // fills and no remaining space to divide, because nothing is
        // divided: the container's size is the largest child on each
        // axis, independently.
        Axis::Stack => quote! {
            let inner = inner_limits(limits, me.padding);
            // A stack inside a scroll region. The scroller's axis is
            // unbounded, and `Fill` there cannot mean the maximum
            // because it is infinite (A5) -- `fill_extent` answers with
            // the viewport. Row and column ask this on their main axis;
            // a stack has none, so it asks on both.
            let box_ = ::fulgurite::Constraints {
                min_w: inner.min_w,
                max_w: cx.fill_extent(inner.max_w, false),
                min_h: inner.min_h,
                max_h: cx.fill_extent(inner.max_h, true),
            };
            let kid = stack_child(box_, me.align);
            let mut cw = 0.0f32;
            let mut ch = 0.0f32;
            let mut at = i + 1;
            #(
                {
                    #mut_calls
                    #opaque_stmt
                    // M63/T63.2: inset by its margin in the shared box.
                    // The plain arm is the call this site always made, with its
                    // offer inline: a named temporary moved the firmware's stack
                    // slots and grew its cold frame 336 B (T63.2).
                    // M64/T64.10: a child with its own `align-self` is
                    // offered the box by it, and every other by the stack's.
                    let kid = if ::fulgurite::ops::HONOURS_ALIGN_SELF && style[at].arrange.align_self().is_some() {
                        stack_child(box_, ::fulgurite::ops::align_for(me.align, &style[at]))
                    } else {
                        kid
                    };
                    let s = if ::fulgurite::ops::HONOURS_MARGIN && !style[at].margin.is_none() {
                        let lim = kid;
                        let shown_m = ::fulgurite::ops::occupies(<#field_ty as ::fulgurite::widget::Widget>::SEEDS, &style[at], &*d);
                                    ::fulgurite::ops::lay_in_margin(d, cx, lim.min_w, lim.max_w, lim.min_h, lim.max_h, style, st, at, shown_m)
                    } else {
                        d.layout(cx, kid, style, st, at)
                    };
                    cw = cw.max(s.w);
                    ch = ch.max(s.h);
                    at += <#field_ty as ::fulgurite::widget::Widget>::NODE_COUNT;
                }
            )*
            let _ = at;
            // `record_painted` is the template's, shared with the
            // row/column body -- one place where a node's own box is
            // recorded, not two that must agree forever.
            let padded = ::fulgurite::Size {
                w: cw + me.padding.horizontal(),
                h: ch + me.padding.vertical(),
            };
        },
        // ---- a flow: children left to right, wrapping -------------
        //
        // **Measured loosely, every child.** A flow cannot divide `Fill`
        // among its children the way a row does, because it does not
        // know how many will share a line until it has measured them —
        // so a `Fill` child in a flow takes its natural size. That is a
        // real limitation and it is stated here rather than discovered:
        // a wrap of `Fill` items is a column with extra steps.
        Axis::Flow(_) => quote! {
            let inner = inner_limits(limits, me.padding);
            let loose = ::fulgurite::Constraints {
                min_w: 0.0,
                max_w: inner.max_w,
                min_h: 0.0,
                max_h: inner.max_h,
            };
            let mut at = i + 1;
            // The line being filled, and what is finished above it.
            let mut cur = 0.0f32;
            let mut line_h = 0.0f32;
            let mut in_line: usize = 0;
            let mut cw = 0.0f32;
            let mut ch = 0.0f32;
            // A grid's column widths: the widest cell in each (M57/A19).
            let mut col_w = [0.0f32; #flow_cols];
            #(
                {
                    #mut_calls
                    #opaque_stmt
                    // M63/T63.2: a cell or item is its box plus its margin.
                    // The plain arm is the call this site always made, with its
                    // offer inline: a named temporary moved the firmware's stack
                    // slots and grew its cold frame 336 B (T63.2).
                    let s = if ::fulgurite::ops::HONOURS_MARGIN && !style[at].margin.is_none() {
                        let lim = loose;
                        let shown_m = ::fulgurite::ops::occupies(<#field_ty as ::fulgurite::widget::Widget>::SEEDS, &style[at], &*d);
                                    ::fulgurite::ops::lay_in_margin(d, cx, lim.min_w, lim.max_w, lim.min_h, lim.max_h, style, st, at, shown_m)
                    } else {
                        d.layout(cx, loose, style, st, at)
                    };
                    // A hidden child is laid out (its own `layout` zeroes
                    // it) and then left out of the flow: no gap, no line
                    // slot, no grid column (M91, R-macros-3). `place`
                    // skips it the same way, or the two would disagree.
                    if ::fulgurite::ops::occupies(<#field_ty as ::fulgurite::widget::Widget>::SEEDS, &style[at], &self.#field_ident) {
                        if #flow_grid {
                            let c = #flow_col;
                            if s.w > col_w[c] { col_w[c] = s.w; }
                        }
                        if #flow_break {
                            // Close the line: its width is what was placed
                            // minus the trailing gap, and the next line
                            // starts `spacing` below it.
                            cw = cw.max(cur - me.spacing);
                            // The gap between lines (M64/T64.9).
                            ch += line_h + ::fulgurite::ops::line_gap(me);
                            cur = 0.0;
                            line_h = 0.0;
                            in_line = 0;
                        }
                        cur += s.w + me.spacing;
                        in_line += 1;
                        if s.h > line_h { line_h = s.h; }
                    }
                    at += <#field_ty as ::fulgurite::widget::Widget>::NODE_COUNT;
                }
            )*
            let _ = at;
            let _ = in_line;
            // The last line, which no break closed.
            cw = cw.max(cur - me.spacing).max(0.0);
            ch += line_h;
            // A grid is as wide as its columns, not as its widest line:
            // cells are placed on shared column edges (M57/A19).
            if #flow_grid {
                let used = col_w.iter().filter(|w| **w > 0.0).count();
                cw = col_w.iter().sum::<f32>() + me.spacing * used.saturating_sub(1) as f32;
            }
            let padded = ::fulgurite::Size {
                w: cw + me.padding.horizontal(),
                h: ch + me.padding.vertical(),
            };
        },
    };

    let place_body = match axis {
        Axis::Row | Axis::Column => quote! {
                    let axis = #axis_expr;
                    let cross_extent = axis.cross(st[i].size)
                        - match axis {
                            Axis::Row => me.padding.vertical(),
                            Axis::Column => me.padding.horizontal(),
                        };
                    let mut main = axis.main(::fulgurite::Size { w: at_pos.x, h: at_pos.y })
                        + match axis {
                            Axis::Row => me.padding.left,
                            Axis::Column => me.padding.top,
                        };
                    let cross0 = axis.cross(::fulgurite::Size { w: at_pos.x, h: at_pos.y })
                        + match axis {
                            Axis::Row => me.padding.top,
                            Axis::Column => me.padding.left,
                        };
                    // M64/T64.9: the free main-axis space, spread by the
                    // container's justify. Free is what the children
                    // left *after* the fills took their shares, read from
                    // the sizes `layout` recorded, so a row with a fill
                    // has none. A build that stores no justify folds this
                    // away (`ops::HONOURS_JUSTIFY`), and `Start` skips it.
                    let mut between = 0.0f32;
                    if ::fulgurite::ops::HONOURS_JUSTIFY
                        && me.arrange.justify() != ::fulgurite::style::Justify::Start
                    {
                        let mut used = 0.0f32;
                        let mut shown = 0usize;
                        let mut at = i + 1;
                        #(
                            {
                                if ::fulgurite::ops::occupies(<#field_ty as ::fulgurite::widget::Widget>::SEEDS, &style[at], &self.#field_ident) {
                                    used += axis.main(::fulgurite::ops::outer_by(::fulgurite::ops::margin_of(&style[at]), st[at].size));
                                    shown += 1;
                                }
                                at += <#field_ty as ::fulgurite::widget::Widget>::NODE_COUNT;
                            }
                        )*
                        let _ = at;
                        let extent = axis.main(st[i].size)
                            - match axis {
                                Axis::Row => me.padding.horizontal(),
                                Axis::Column => me.padding.vertical(),
                            };
                        let (lead, gap) = ::fulgurite::ops::justify_space(
                            me.arrange.justify(),
                            extent - used - ::fulgurite::ops::spaced(shown, me.spacing),
                            shown,
                        );
                        main += lead;
                        between = gap;
                    }
                    let mut at = i + 1;
                    #(
                        {
                            // Stretch a cross-`Fill` child to the extent
                            // its container settled on. Its descendants
                            // were measured against the looser bound —
                            // the documented non-iterative limit.
                            // A hidden child is not stretched, nor one out
                            // of flow (`Node::in_flow`, M104/T104.0): `layout`
                            // zeroed its subtree, and cross-stretching it
                            // back to the container's extent would leave
                            // a hidden node reporting real geometry to
                            // the journal, the audit and the agent.
                            //
                            // `stretch_cross` honours the child's own size
                            // limits (M63/T63.1), so `place` cannot undo a
                            // `max-width` its layout clamped.
                            if style[at].visible && ::fulgurite::widget::Node::in_flow(&self.#field_ident) && axis.cross_len(&style[at]).is_fill() {
                                let s = st[at].size;
                                st[at].size = ::fulgurite::ops::stretch_cross(axis, &style[at], s, cross_extent);
                            }
                            // The child's margin box (M63/T63.2): what it
                            // takes along the line and what is aligned.
                            let m = ::fulgurite::ops::margin_of(&style[at]);
                            let size = ::fulgurite::ops::outer_by(m, st[at].size);
                            let off = align_offset(::fulgurite::ops::align_for(me.align, &style[at]), cross_extent, axis.cross(size));
                            let p = match axis {
                                Axis::Row => ::fulgurite::Point { x: main, y: cross0 + off },
                                Axis::Column => ::fulgurite::Point { x: cross0 + off, y: main },
                            };
                            #mut_calls
                            d.place(::fulgurite::ops::inset_margin(p, m), style, st, at);
                            // No gap after a hidden child (R-macros-3).
                            if ::fulgurite::ops::occupies(<#field_ty as ::fulgurite::widget::Widget>::SEEDS, &style[at], &self.#field_ident) {
                                main += axis.main(size) + me.spacing;
                                // Behind the const: `+ 0.0` is not a no-op to
                                // the compiler (-0.0), and cost every
                                // firmware an add per child (T64.9).
                                if ::fulgurite::ops::HONOURS_JUSTIFY {
                                    main += between;
                                }
                            }
                            at += <#field_ty as ::fulgurite::widget::Widget>::NODE_COUNT;
                        }
                    )*
                    let _ = (at, main);
        },
        Axis::Stack => quote! {
            let inner_w = (st[i].size.w - me.padding.horizontal()).max(0.0);
            let inner_h = (st[i].size.h - me.padding.vertical()).max(0.0);
            let x0 = at_pos.x + me.padding.left;
            let y0 = at_pos.y + me.padding.top;
            let mut at = i + 1;
            #(
                {
                    // Stretch a `Fill` child to the box the container
                    // settled on -- the step a row takes for a
                    // cross-`Fill` child, on both axes because a stack
                    // has no cross axis. Its descendants were measured
                    // against the looser bound, which is the documented
                    // non-iterative limit. A hidden child is left alone,
                    // and one out of flow (M104/T104.0):
                    // `layout` zeroed its subtree and stretching it back
                    // would have a hidden node reporting real geometry.
                    // `stretch_stack` honours the child's size limits
                    // (M63/T63.1).
                    if style[at].visible && ::fulgurite::widget::Node::in_flow(&self.#field_ident) {
                        let s = st[at].size;
                        st[at].size = ::fulgurite::ops::stretch_stack(&style[at], s, inner_w, inner_h);
                    }
                    let m = ::fulgurite::ops::margin_of(&style[at]);
                    let size = ::fulgurite::ops::outer_by(m, st[at].size);
                    let a = ::fulgurite::ops::align_for(me.align, &style[at]);
                    let p = ::fulgurite::Point {
                        x: x0 + align_offset(a, inner_w, size.w),
                        y: y0 + align_offset(a, inner_h, size.h),
                    };
                    #mut_calls
                    d.place(::fulgurite::ops::inset_margin(p, m), style, st, at);
                    at += <#field_ty as ::fulgurite::widget::Widget>::NODE_COUNT;
                }
            )*
            let _ = at;
        },
        // **The same walk, from the sizes `layout` recorded.** `place`
        // has no `LayoutCx` and must not re-measure; every child's size
        // is already in `st`, so the break test can be re-run against it
        // and must produce the same lines. The two are written to look
        // alike on purpose: a flow whose place disagreed with its layout
        // would draw children outside the box it reported.
        Axis::Flow(_) => quote! {
            let p = style[i].padding;
            let inner = ::fulgurite::Constraints {
                min_w: 0.0,
                max_w: (st[i].size.w - p.horizontal()).max(0.0),
                min_h: 0.0,
                max_h: (st[i].size.h - p.vertical()).max(0.0),
            };
            let me_copy: ::fulgurite::Style;
            let me: &::fulgurite::Style = if ::fulgurite::ops::BORROW_OWN_STYLE { &style[i] } else { me_copy = style[i]; &me_copy };
            // **Pass 1: each line's width, and a grid's column widths** —
            // M57/A19. A grid placed each cell after the previous one on
            // its line, so a column's x depended on the widths of the cells
            // before it and unequal cells made jagged columns; and every
            // line was packed from the left, whatever `align` said.
            let mut line_w = [0.0f32; #n + 1];
            let mut col_w = [0.0f32; #flow_cols];
            {
                let mut at = i + 1;
                let mut cur = 0.0f32;
                let mut in_line: usize = 0;
                let mut line: usize = 0;
                #(
                    {
                        let s = ::fulgurite::ops::outer_by(::fulgurite::ops::margin_of(&style[at]), st[at].size);
                        // Left out of the flow, as `layout` left it out.
                        if ::fulgurite::ops::occupies(<#field_ty as ::fulgurite::widget::Widget>::SEEDS, &style[at], &self.#field_ident) {
                            if #flow_break {
                                line_w[line] = cur - me.spacing;
                                line += 1;
                                cur = 0.0;
                                in_line = 0;
                            }
                            if #flow_grid {
                                let c = #flow_col;
                                if s.w > col_w[c] { col_w[c] = s.w; }
                            }
                            cur += s.w + me.spacing;
                            in_line += 1;
                        }
                        at += <#field_ty as ::fulgurite::widget::Widget>::NODE_COUNT;
                    }
                )*
                line_w[line] = (cur - me.spacing).max(0.0);
                let _ = in_line;
            }
            let grid_w = col_w.iter().sum::<f32>()
                + me.spacing * col_w.iter().filter(|w| **w > 0.0).count().saturating_sub(1) as f32;
            let line_off = |w: f32| ::fulgurite::ops::align_offset(me.align, inner.max_w, w);
            let mut at = i + 1;
            let mut cur = 0.0f32;
            let mut line_y = 0.0f32;
            let mut line_h = 0.0f32;
            let mut in_line: usize = 0;
            let mut line: usize = 0;
            #(
                {
                    let m = ::fulgurite::ops::margin_of(&style[at]);
                    let s = ::fulgurite::ops::outer_by(m, st[at].size);
                    // A hidden child is placed where the next visible one
                    // would go and takes none of the line (R-macros-3);
                    // its own `place` collapses its subtree there.
                    let shown = ::fulgurite::ops::occupies(<#field_ty as ::fulgurite::widget::Widget>::SEEDS, &style[at], &self.#field_ident);
                    if shown && #flow_break {
                        line_y += line_h + ::fulgurite::ops::line_gap(me);
                        cur = 0.0;
                        line_h = 0.0;
                        in_line = 0;
                        line += 1;
                    }
                    #mut_calls
                    #opaque_stmt
                    // A grid cell sits at its column's edge; a wrapped
                    // item after the one before it, its line aligned.
                    // An empty column takes no gap (M91, R-macros-7):
                    // `grid_w` and `layout` count gaps only between
                    // non-empty columns, so `place` must too, or a
                    // 0/50/50 grid put its last column past its own box.
                    let x = if #flow_grid {
                        let c = #flow_col;
                        line_off(grid_w)
                            + col_w[..c].iter().filter(|w| **w > 0.0).map(|w| w + me.spacing).sum::<f32>()
                    } else {
                        line_off(line_w[line]) + cur
                    };
                    d.place(
                        ::fulgurite::ops::inset_margin(
                            ::fulgurite::Point {
                                x: at_pos.x + p.left + x,
                                y: at_pos.y + p.top + line_y,
                            },
                            m,
                        ),
                        style,
                        st,
                        at,
                    );
                    if shown {
                        cur += s.w + me.spacing;
                        in_line += 1;
                        if s.h > line_h { line_h = s.h; }
                    }
                    at += <#field_ty as ::fulgurite::widget::Widget>::NODE_COUNT;
                }
            )*
            let _ = (at, in_line, line_y, inner, line);
        },
    };

    // Reversed for a stack, and only for a stack. `child_at` exists so
    // this needs no running offset -- walking backwards while
    // accumulating forwards is how you get an off-by-one that only
    // shows up on the third child.
    let hit_rev_at: Vec<Ts2> = child_at.iter().rev().cloned().collect();
    let hit_rev_ref: Vec<Ts2> = ref_calls.iter().rev().cloned().collect();
    let hit_body = match axis {
        // A flow walks forward like a row: its children cannot overlap.
        Axis::Row | Axis::Column | Axis::Flow(_) => quote! {
                    let mut at = i + 1;
                    #(
                        {
                            #ref_calls
                            if let ::core::option::Option::Some(h) = d.hit(st, at, x, y) {
                                return ::core::option::Option::Some(h);
                            }
                            at += <#field_ty as ::fulgurite::widget::Widget>::NODE_COUNT;
                        }
                    )*
                    let _ = at;
        },
        Axis::Stack => quote! {
            #(
                {
                    let at = #hit_rev_at;
                    #hit_rev_ref
                    if let ::core::option::Option::Some(h) = d.hit(st, at, x, y) {
                        return ::core::option::Option::Some(h);
                    }
                }
            )*
        },
    };

    // **The seed mask is per axis** — M91, R-macros-6. A stack offers
    // every child the same box and never reads `spacing`, so declaring it
    // kept W1010 silent on a `spacing` rule that does nothing there.
    // `style_reads.rs` measures all five modes and holds each mask to it.
    // Every mode declares `Fields::MARGIN_HONOURED` (M63/T63.2): on a seed
    // the bit means "honours its *children's* margins", which all five
    // modes do through `ops::lay_in_margin`, `ops::outer_by` and
    // `ops::inset_margin`, and the lint judges a margin rule by the parent's seed.
    let spacing_read = match axis {
        Axis::Stack => quote! {},
        Axis::Row | Axis::Column | Axis::Flow(_) => quote! { ::fulgurite::style::Fields::SPACING, },
    };
    // M64/T64.9: a row and a column spread their free main-axis space by
    // the justify; a wrap and a grid space their lines by the line gap.
    // Each `*_HONOURED` is empty in a build that stores neither.
    // M64/T64.10: a row, a column and a stack honour their children's
    // `align-self`; a flow places each item at its line's top, and has no
    // cross alignment for one to override.
    let arrange_read = match axis {
        Axis::Stack => quote! { ::fulgurite::style::Fields::ALIGN_SELF_HONOURED, },
        Axis::Row | Axis::Column => quote! { ::fulgurite::style::Fields::JUSTIFY_HONOURED, ::fulgurite::style::Fields::ALIGN_SELF_HONOURED, },
        Axis::Flow(_) => quote! { ::fulgurite::style::Fields::LINE_GAP_HONOURED, },
    };
    // **Which way `align` points** — M91, R-l-5. A row's cross axis is
    // vertical and a stack's is both, so a right-to-left locale must not
    // mirror either (`i18n::mirror_styles`); a column's and a wrap's line
    // alignment are horizontal.
    let align_axis = match axis {
        Axis::Row | Axis::Stack => quote! { .align_vertical() },
        Axis::Column | Axis::Flow(_) => quote! {},
    };

    // ---- the two tables, built one of two ways (M92/T92.98) ----
    //
    // The fill is the same either way: the container's own entry, then
    // each field's sub-table spliced after it.
    let table_fill = quote! {
                t[0] = ::fulgurite::desc::NodeDesc::new(
                    #first_child,
                    ::fulgurite::NO_PARENT,
                    0,
                    #child_count,
                    {
                        let mut f = if #has_children { ::fulgurite::desc::NodeDesc::CONTAINER } else { 0 };
                        if <#self_ty as ::fulgurite::widget::Widget>::IS_RIGID { f |= ::fulgurite::desc::NodeDesc::RIGID; }
                        f
                    },
                )
                .with_src(::core::file!(), #root_line)
                .with_classes(#root_classes);
                let mut at: usize = 1;
                let mut prev_root: usize = 0;
                #(
                    ::fulgurite::widget::splice_child(
                        &mut t, at, <#field_ty as ::fulgurite::widget::Widget>::SUB_TABLE, 0,
                    );
                    // A child's root carries its *field* site; the
                    // child's internals keep their own.
                    #field_dyn_check
                    t[at] = t[at]
                        .with_src(::core::file!(), #field_line)
                        .with_id(#field_wid)
                        .with_classes(#field_classes);
                    if prev_root != 0 { t[prev_root].next_sibling = at as u32; }
                    prev_root = at;
                    at += <#field_ty as ::fulgurite::widget::Widget>::NODE_COUNT;
                )*
                let _ = (at, prev_root);
    };
    let seeds_fill = quote! {
                s[0] = ::fulgurite::style::Seed::new(
                    <#self_ty as ::fulgurite::widget::Widget>::KIND,
                    <#self_ty as ::fulgurite::widget::Widget>::type_defaults, ::fulgurite::style::Fields::of(&[::fulgurite::style::Fields::WIDTH, ::fulgurite::style::Fields::HEIGHT, ::fulgurite::style::Fields::PADDING, #spacing_read #arrange_read ::fulgurite::style::Fields::ALIGN, ::fulgurite::style::Fields::CURSOR, ::fulgurite::style::Fields::VISIBLE, ::fulgurite::style::Fields::BACKGROUND, ::fulgurite::style::Fields::BORDER, ::fulgurite::style::Fields::BACKGROUND_FILL, ::fulgurite::style::Fields::RADIUS, ::fulgurite::style::Fields::SHADOW, ::fulgurite::style::Fields::PRESSED_DIM, ::fulgurite::style::Fields::HOVER_DIM, ::fulgurite::style::Fields::TRANSITION, ::fulgurite::style::Fields::MARGIN_HONOURED, ::fulgurite::style::Fields::BOX_OVERFLOW_HONOURED])) #align_axis;
                let mut at: usize = 1;
                #(
                    ::fulgurite::widget::splice_seeds(
                        &mut s, at, <#field_ty as ::fulgurite::widget::Widget>::SEEDS,
                    );
                    at += <#field_ty as ::fulgurite::widget::Widget>::NODE_COUNT;
                )*
                let _ = at;
    };
    let node_count = quote! { <#self_ty as ::fulgurite::widget::Widget>::NODE_COUNT };
    let (tables, sub_table, seeds_slice) = if is_generic {
        // **A generic struct's tables are padded and published fitted.**
        // An array of `NODE_COUNT` entries cannot be named here: the
        // count depends on a type parameter. So the tables are built in
        // arrays of `MAX_FITTED_NODES`, as a hand-written wrapper's are,
        // and published through `fulgurite::widget::Fitted`, which keeps
        // only an array close to the entries' number in the binary
        // (`docs/either-reopened.md`, "Fitted tables"). The assertions a
        // concrete struct makes as items are made inside the constant,
        // so they run for every instantiation whose table is read.
        let type_params: Vec<&syn::Ident> = generics.type_params().map(|t| &t.ident).collect();
        (
            quote! {
                #[doc(hidden)]
                #[allow(dead_code)]
                pub struct __LnTables #impl_g (
                    ::core::marker::PhantomData<fn() -> (#(#type_params,)*)>,
                );

                impl #impl_g __LnTables #ty_g #where_g {
                    const ARRAY: [::fulgurite::desc::NodeDesc; ::fulgurite::widget::MAX_FITTED_NODES] = {
                        assert!(
                            #node_count <= ::fulgurite::widget::MAX_FITTED_NODES,
                            "a generic derived container holds at most MAX_FITTED_NODES nodes",
                        );
                        assert!(<#self_ty as ::fulgurite::widget::Widget>::DEPTH <= ::fulgurite::MAX_DEPTH);
                        let mut t = [::fulgurite::desc::NodeDesc::EMPTY; ::fulgurite::widget::MAX_FITTED_NODES];
                        #table_fill
                        assert!(::fulgurite::widget::table_is_well_formed(t.split_at(#node_count).0));
                        t
                    };
                    const SEED_ARRAY: [::fulgurite::style::Seed; ::fulgurite::widget::MAX_FITTED_NODES] = {
                        let mut s = [::fulgurite::style::Seed::WIDGET; ::fulgurite::widget::MAX_FITTED_NODES];
                        #seeds_fill
                        s
                    };
                }

                impl #impl_g ::fulgurite::widget::Padded for __LnTables #ty_g #where_g {
                    const NODES: &'static [::fulgurite::desc::NodeDesc] = Self::ARRAY.split_at(#node_count).0;
                    const SEEDS: &'static [::fulgurite::style::Seed] = Self::SEED_ARRAY.split_at(#node_count).0;
                }
            },
            quote! { ::fulgurite::widget::Fitted::<__LnTables #ty_g>::NODES },
            quote! { ::fulgurite::widget::Fitted::<__LnTables #ty_g>::SEEDS },
        )
    } else {
        (
            quote! {
            const TABLE: [::fulgurite::desc::NodeDesc; <#self_ty as ::fulgurite::widget::Widget>::NODE_COUNT] = {
                let mut t = [::fulgurite::desc::NodeDesc::EMPTY; <#self_ty as ::fulgurite::widget::Widget>::NODE_COUNT];
                #table_fill
                t
            };

            /// One seed per node, spliced from the fields exactly as
            /// `TABLE` is — the cascade reads this instead of walking the
            /// live tree, so a hidden subtree still resolves from its own
            /// type (M24/T24.0).
            const SEEDS: [::fulgurite::style::Seed;
                1 #(+ <#field_ty as ::fulgurite::widget::Widget>::NODE_COUNT)*] = {
                let mut s = [::fulgurite::style::Seed::WIDGET;
                    1 #(+ <#field_ty as ::fulgurite::widget::Widget>::NODE_COUNT)*];
                #seeds_fill
                s
            };

            // Proof-carrying table: the compiler re-checks the macro's
            // own output at every expansion, and the depth cap turns the
            // stack-overflow hazard into a compile error.
            const _: () = assert!(::fulgurite::widget::table_is_well_formed(&TABLE));
            const _: () = assert!(<#self_ty as ::fulgurite::widget::Widget>::DEPTH <= ::fulgurite::MAX_DEPTH);
            // **The lengths, asserted** (M26/T26.16).
            //
            // "The derive half is unfalsifiable" is true of exactly one
            // of four cases: only the *struct* derive's table length
            // literally is the node count. The struct derive's **seed**
            // length and both of the enum derive's lengths are
            // re-spelled sums and can drift from it — a splice written
            // with one offset wrong produces a table of the right
            // length and a seeds array of the wrong one, and nothing
            // said so.
            const _: () = assert!(
                TABLE.len() == <#self_ty as ::fulgurite::widget::Widget>::NODE_COUNT,
                "the spliced table's length is not this tree's NODE_COUNT",
            );
            const _: () = assert!(
                SEEDS.len() == <#self_ty as ::fulgurite::widget::Widget>::NODE_COUNT,
                "the spliced seeds array's length is not this tree's NODE_COUNT",
            );
            },
            quote! { &TABLE },
            quote! { &SEEDS },
        )
    };

    let __out = quote! {
        const _: () = {
            // No `use` block: it would shadow a user type of the same
            // name at the point the impl is written, so a widget struct
            // named `Size`, `Node` or `Point` failed with an error
            // naming a framework type it never mentioned. Everything is
            // spelled out instead (F6.2).

            #tables

            impl #impl_g ::fulgurite::widget::Widget for #self_ty #where_g {
                const NODE_COUNT: usize = 1 #(+ <#field_ty as ::fulgurite::widget::Widget>::NODE_COUNT)*;
                const DEPTH: usize = 1 + {
                    let mut d = 0usize;
                    #( if <#field_ty as ::fulgurite::widget::Widget>::DEPTH > d { d = <#field_ty as ::fulgurite::widget::Widget>::DEPTH; } )*
                    d
                };
                // M98/T98.24: this level's own cost by shape and child
                // count, plus the largest child's, as `DEPTH` takes a max.
                const STACK: usize = ::fulgurite::desc::level_stack_bytes(#stack_per_child, #stack_children) + {
                    let mut d = 0usize;
                    #( if <#field_ty as ::fulgurite::widget::Widget>::STACK > d { d = <#field_ty as ::fulgurite::widget::Widget>::STACK; } )*
                    d
                };
                const IS_RIGID: bool = true #(&& <#field_ty as ::fulgurite::widget::Widget>::IS_RIGID)*;
                const SUB_TABLE: &'static [::fulgurite::desc::NodeDesc] = #sub_table;

                const KIND: &'static str = #name_str;

                // M91/T91.42: every field's arena names, so a sheet can
                // name a row template's ids through this struct.
                const ARENA_NAMES: ::fulgurite::widget::ArenaNames = ::fulgurite::widget::ArenaNames::union(
                    &[#(<#field_ty as ::fulgurite::widget::Widget>::ARENA_NAMES),*],
                );

                // **The static bind walk** — M52/T52.5. Each field's own
                // walk, on its concrete type: no `&dyn Node`, so a bound
                // tree links no vtable for `bind::node_of`'s sake.
                //
                // M94/T94.24 (R-h-close-43): the struct itself first, when
                // it *is* the target -- its first field shares its first
                // byte, and may share its size.
                fn bind_walk(&self, target: ::fulgurite::bind::Target) -> ::core::option::Option<usize> {
                    let lo = self as *const Self as usize;
                    let size = ::core::mem::size_of::<Self>();
                    if !target.within(lo, size) {
                        return ::core::option::Option::None;
                    }
                    if target.is(lo, size, <Self as ::fulgurite::widget::Widget>::NODE_COUNT) {
                        return ::core::option::Option::Some(0);
                    }
                    let mut at: usize = 1;
                    #(
                        if let ::core::option::Option::Some(j) =
                            <#field_ty as ::fulgurite::widget::Widget>::bind_walk(&self.#field_ident, target)
                        {
                            return ::core::option::Option::Some(at + j);
                        }
                        at += <#field_ty as ::fulgurite::widget::Widget>::NODE_COUNT;
                    )*
                    let _ = at;
                    ::core::option::Option::Some(0)
                }

                fn type_defaults() -> ::fulgurite::Style {
                    ::fulgurite::Style {
                        width: #default_w,
                        height: #default_h,
                        spacing: #sp,
                        ..::fulgurite::Style::default()
                    }
                }

                const SEEDS: &'static [::fulgurite::style::Seed] = #seeds_slice;
            }

            /// Delegates by index range, like `node`. The where-clause
            /// is what makes a mis-typed `Button<Other>` a compile error
            /// at the *container* that holds it.
            impl #handler_impl_g ::fulgurite::event::Handlers<__LnS> for #self_ty
            #handler_where_g
            {
                fn handler(
                    &self,
                    sel: ::fulgurite::event::NodeSel,
                ) -> ::core::option::Option<fn(&mut __LnS, &::fulgurite::EventCtx)> {
                    if sel.i == 0 { return ::core::option::Option::None; }
                    let mut at: usize = 1;
                    #(
                        {
                            let c = <#field_ty as ::fulgurite::widget::Widget>::NODE_COUNT;
                            if sel.i < at + c {
                                return ::fulgurite::event::Handlers::handler(
                                    &self.#field_ident,
                                    ::fulgurite::event::NodeSel { i: sel.i - at, inner: sel.inner },
                                );
                            }
                            at += c;
                        }
                    )*
                    let _ = at;
                    ::core::option::Option::None
                }
            }

            #classes_impl

            impl #impl_g ::fulgurite::widget::Node for #self_ty #where_g {
                fn kind_name(&self) -> &'static str {
                    <Self as ::fulgurite::widget::Widget>::KIND
                }

                #classes_state

                // M48/T48.7: the agent's structural stand-in test.
                ::fulgurite::node_count!();

                fn defaults(&self) -> ::fulgurite::Style {
                    <Self as ::fulgurite::widget::Widget>::type_defaults()
                }

                /// iced's `resolve`, per container: one scan lays out the
                /// non-`Fill` children (which is where `Shrink` gets its
                /// content size), a second divides the remainder among
                /// the `Fill` ones. Each child's `layout` is called
                /// exactly once — no intrinsic pass, no correction pass
                /// (`docs/layout-and-storage-decisions.md` §2).
                fn layout(
                    &mut self,
                    cx: &mut ::fulgurite::LayoutCx,
                    limits: ::fulgurite::Constraints,
                    style: &[::fulgurite::Style],
                    st: &mut [::fulgurite::desc::NodeState],
                    i: usize,
                ) -> ::fulgurite::Size {
                    #layout_use
                    // **The relayout boundary** — `docs/plan-invalidation.md`
                    // T16.9, and the property the design spec's §2 ranks
                    // first of the four that produce performance.
                    //
                    // A subtree nothing marked, re-measured under the
                    // constraints it was already measured under, cannot
                    // have a different size. `st[i]` still holds that
                    // size and `record` still holds the limits it was
                    // taken under, so the answer is already here and the
                    // walk below is pure cost.
                    //
                    // Both halves are required. The dirty set alone is
                    // not enough: a clean subtree given *different*
                    // limits genuinely re-resolves, which is what
                    // happens to every child of a container that
                    // changed width. And the constraints alone are not
                    // enough: identical limits say nothing about
                    // whether the content changed.
                    //
                    // Under `Everything` — the oracle — `can_skip()` is
                    // false, so this is a load and a branch the
                    // optimizer removes, and the code below is what the
                    // crate shipped before T16.9.
                    //
                    // `place` still runs over the skipped subtree: a
                    // node whose *size* did not change may still have
                    // moved, because a sibling before it changed. Size
                    // and position are separate questions and only the
                    // first one is answered here.
                    if cx.changed.can_skip()
                        && cx.changed.is_clean(
                            i..i + <Self as ::fulgurite::widget::Widget>::NODE_COUNT,
                        )
                        && st[i].constraints == limits
                    {
                        return st[i].size;
                    }
                    // **Borrowed on a host, copied on the firmware**
                    // (`ops::BORROW_OWN_STYLE`, M63/T63.1). A copy made
                    // every container's layout pay for `Style`'s size:
                    // eight unread bytes on `Style` cost `crossover`'s
                    // `10/static` 4.3%, and the copy's overlapping 16-byte
                    // stores stalled the next read of a field they split.
                    // Borrowed, the firmware's cascade build grew 540 B
                    // under `size`'s inlining, so it keeps the copy
                    // (`docs/plan-style-capabilities.md` T63.1).
                    let me_copy: ::fulgurite::Style;
                    let me: &::fulgurite::Style = if ::fulgurite::ops::BORROW_OWN_STYLE { &style[i] } else { me_copy = style[i]; &me_copy };
                    if !me.visible {
                        // The whole subtree, not just this node. Zeroing
                        // only `i` left descendants holding last frame's
                        // geometry, which `paint` then drew and the
                        // journal and audit then read — a hidden panel
                        // stayed on screen at its old position
                        // (`docs/plan-review-fixes.md` F1.6).
                        return ::fulgurite::ops::hide_subtree(
                            st, i, limits, <Self as ::fulgurite::widget::Widget>::NODE_COUNT,
                        );
                    }
                    // **The content is laid out inside the container's
                    // own size**, where that size is `Fixed` — not across
                    // the whole offer (`ops::within_own_size`, M56). The
                    // offer itself is still what is recorded and what the
                    // box resolves against, so the relayout boundary
                    // above keys on the same limits it always did.
                    let offered = limits;
                    let limits = ::fulgurite::ops::within_own_size(offered, &me);
                    #layout_body
                    // M64/T64.11: the clip bit `paint` and `clips_children`
                    // read; a container's alone, so no leaf pays the copy.
                    ::fulgurite::ops::stamp_clip(st, i, me);
                    // `record_painted(resolve_self(..))`, with the size
                    // limits' cold call at the tail (`ops::settle`).
                    ::fulgurite::ops::settle(st, i, offered, padded, me)
                }

                fn place(
                    &mut self,
                    at_pos: ::fulgurite::Point,
                    style: &[::fulgurite::Style],
                    st: &mut [::fulgurite::desc::NodeState],
                    i: usize,
                ) {
                    #place_use
                    st[i].pos = at_pos;
                    let me_copy: ::fulgurite::Style;
                    let me: &::fulgurite::Style = if ::fulgurite::ops::BORROW_OWN_STYLE { &style[i] } else { me_copy = style[i]; &me_copy };
                    if !me.visible {
                        // Collapse descendant positions too, so nothing
                        // downstream can read a stale one.
                        for k in i..(i + <Self as ::fulgurite::widget::Widget>::NODE_COUNT).min(st.len()) {
                            st[k].pos = at_pos;
                        }
                        return;
                    }
                    #place_body
                }

                #overlaps_impl

                fn paint(
                    &self,
                    st: &[::fulgurite::desc::NodeState],
                    i: usize,
                    out: &mut dyn ::fulgurite::Painter,
                ) {
                    // A container's own shadow and fill, before its
                    // children. This is what makes a card a card.
                    // Its spread, colour and offset as the node's style
                    // resolved them (M63/T63.6).
                    ::fulgurite::ops::shadow(st, i, out);
                    // M82/T82.3: the node's fill table entry, if it has
                    // one, under the flat `bg` so a background colour
                    // still covers it.
                    ::fulgurite::ops::fill(st, i, out);
                    // **Guarded, like the shadow above it** (M26/T26.9).
                    // A fully transparent fill draws nothing a renderer
                    // can see, and every layout container in a tree has
                    // one — so this emitted a command per container per
                    // frame that retention then hashed, retained a slot
                    // for, and handed to a sink that dropped it. `hit`
                    // has had the same predicate since `examples/glass`
                    // found an empty wrapper swallowing the frame's
                    // input; now `paint` agrees with it.
                    if st[i].bg.3 != 0 {
                        out.rounded_rect(
                            ::fulgurite::ops::rect_of(&st[i]),
                            st[i].bg,
                            st[i].radius,
                        );
                    }
                    // Over the fill, under the children: a card's border
                    // belongs to the card, not in front of its content.
                    ::fulgurite::ops::border(st, i, out);
                    // M64/T64.11: `overflow: clip` keeps the children inside
                    // the box, as `hit` already refuses a point outside it.
                    let clip = ::fulgurite::ops::clips(&st[i]);
                    if clip {
                        out.push_clip(::fulgurite::ops::rect_of(&st[i]));
                    }
                    // **One bounds check for every child below**, where the
                    // build applies an opacity (M63/T63.4): `ops::paint_child`
                    // reads each child's fade, and a slice ending at this
                    // subtree lets the compiler drop the per-child checks,
                    // −0.6 of the 2.9% the check cost `crossover`
                    // (`docs/plan-style-capabilities.md` T63.4). A const, so
                    // a build without `opacity` keeps the plain slice.
                    let st = if ::fulgurite::ops::HONOURS_OPACITY {
                        &st[..i + <Self as ::fulgurite::widget::Widget>::NODE_COUNT]
                    } else {
                        st
                    };
                    let mut at = i + 1;
                    #(
                        {
                            #ref_calls
                            // Through the one helper a parent paints a child
                            // by, so the child's opacity applies (M63/T63.4).
                            ::fulgurite::ops::paint_child(d, st, at, out);
                            at += <#field_ty as ::fulgurite::widget::Widget>::NODE_COUNT;
                        }
                    )*
                    let _ = at;
                    if clip {
                        out.pop_clip();
                    }
                }

                fn hit(&self, st: &[::fulgurite::desc::NodeState], i: usize, x: f32, y: f32)
                    -> ::core::option::Option<::fulgurite::Hit>
                {
                    // Outside the box is outside every child, so a child laid
                    // out past the edge is never hit there: the clip's other
                    // half (M64/T64.11), which every derived container has
                    // had, `overflow: visible` or not.
                    if !::fulgurite::hit::contains(&st[i], x, y) {
                        return ::core::option::Option::None;
                    }
                    #hit_body
                    // **A container claims a hit only where it painted
                    // something.** Hit testing follows painting: a
                    // transparent gap between children was never drawn,
                    // so nothing was clicked there.
                    //
                    // Invisible in a row or a column, whose children
                    // cannot overlap -- declining there only returns the
                    // parent instead of the child, and the handler walk
                    // ends up in the same place. It matters in a
                    // `stack`, where a later transparent layer sits
                    // *over* the content and is hit first: without this
                    // an empty layout wrapper swallows the whole frame's
                    // input, which is what it did to `examples/glass`.
                    if st[i].bg.3 == 0 && st[i].shadow <= 0.0 {
                        return ::core::option::Option::None;
                    }
                    ::core::option::Option::Some(::fulgurite::Hit {
                        node: i as u32,
                        inner: ::core::option::Option::None,
                        local: ::fulgurite::Point { x: x - st[i].pos.x, y: y - st[i].pos.y },
                    })
                }

                fn node(&self, i: usize) -> &dyn ::fulgurite::widget::Node {
                    if i == 0 { return self; }
                    let mut at: usize = 1;
                    #(
                        {
                            let c = <#field_ty as ::fulgurite::widget::Widget>::NODE_COUNT;
                            if i < at + c { return ::fulgurite::widget::Node::node(&self.#field_ident, i - at); }
                            at += c;
                        }
                    )*
                    let _ = at;
                    ::core::unreachable!("node index out of range")
                }

                fn node_mut(&mut self, i: usize) -> &mut dyn ::fulgurite::widget::Node {
                    if i == 0 { return self; }
                    let mut at: usize = 1;
                    #(
                        {
                            let c = <#field_ty as ::fulgurite::widget::Widget>::NODE_COUNT;
                            if i < at + c {
                                return ::fulgurite::widget::Node::node_mut(&mut self.#field_ident, i - at);
                            }
                            at += c;
                        }
                    )*
                    let _ = at;
                    ::core::unreachable!("node index out of range")
                }

                // **The static stats walk** — M102/T102.20, the audit's
                // row walk (`Node::arena_row_stats`): this node, then each
                // field's subtree through the field's own walk, so a derived
                // row is never coerced to `&dyn Node` for the audit, as
                // `observe_walk` below is not for the agent.
                ::fulgurite::observe_items! {
                    fn stats_walk(
                        &self,
                        _len: usize,
                        f: &mut dyn FnMut(usize, usize, &::fulgurite::desc::NodeStats),
                    ) {
                        let mut s = ::fulgurite::desc::NodeStats::default();
                        ::fulgurite::widget::Node::stats(self, &mut s);
                        f(0, <Self as ::fulgurite::widget::Widget>::NODE_COUNT, &s);
                        let mut at: usize = 1;
                        #(
                            {
                                let c = <#field_ty as ::fulgurite::widget::Widget>::NODE_COUNT;
                                let base = at;
                                ::fulgurite::widget::Node::stats_walk(&self.#field_ident, c, &mut |k, n, st| f(base + k, n, st));
                                at += c;
                            }
                        )*
                        let _ = at;
                    }
                }

                // **The static observe walk** — M35/T35.1. This node's
                // entry, then each field's subtree through
                // `emit_subtree`, which walks a field statically when it
                // has a walk of its own. So a derived row inside a `List`
                // or `Repeat` is never coerced to `&dyn Node` for the
                // agent's sake. Gated through `a11y_items!` (M54/T54.1:
                // the walk follows the screen-reader tree, not the agent)
                // because this expands in the user's crate, where a `cfg`
                // would read the wrong features.
                ::fulgurite::a11y_items! {
                    fn observe_walk(
                        &self,
                        _table: &[::fulgurite::desc::NodeDesc],
                        st: &[::fulgurite::NodeState],
                        id_of: &dyn Fn(usize) -> u64,
                        out: &mut ::fulgurite::observe::ObsVec<(
                            ::fulgurite::observe::NodeId,
                            ::fulgurite::observe::AkNode,
                        )>,
                    ) {
                        let table = <Self as ::fulgurite::widget::Widget>::SUB_TABLE;
                        ::fulgurite::observe::emit_node(table, st, 0, id_of, out, |n, o| {
                            ::fulgurite::widget::Node::observe(self, st, 0, id_of(0), n, o)
                        });
                        let mut at: usize = 1;
                        #(
                            {
                                let c = <#field_ty as ::fulgurite::widget::Widget>::NODE_COUNT;
                                let base = at;
                                let ids = |t: usize| id_of(base + t);
                                ::fulgurite::observe::emit_subtree(&self.#field_ident, &st[at..at + c], &ids, out);
                                at += c;
                            }
                        )*
                        let _ = at;
                    }
                }
            }
        };
    };
    Ok(__out)
}

// ---- #[derive(Reloadable)] (handoff §7) -------------------------------------

enum ReloadMode {
    /// `#[reload(keep)]` — serde data, migrated across the swap.
    Keep,
    /// `#[reload(fresh)]` / `#[reload(reset)]` — restore never touches it;
    /// the value from the fresh tree (new dylib's code) stands.
    Skip,
    /// No attribute — a nested `Reloadable` (widget subtree); recurse.
    Nested,
}

/// Emits `save` (keep fields as a JSON object) and `restore` with
/// per-field fallback: an incompatible or missing saved field keeps its
/// fresh value and is logged — the §12.2 rule applied to every field,
/// enum variants included. A fn pointer marked `keep` fails to compile
/// (no `Serialize`), keeping §7's "Saved cannot contain code pointers"
/// property structural. No constructor: an application is built by its
/// program's boot (M49/T49.4).
///
/// **On a widget enum** (M49/T49.5) — the shape `StaticTree` accepts,
/// one widget per variant — it saves which variant shows, by name, and
/// that variant's own state; a variant the new build lacks keeps the
/// fresh one, logged.
#[proc_macro_derive(Reloadable, attributes(reload))]
pub fn derive_reloadable(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    let krate = crate_path(&input.attrs);
    match krate.and_then(|k| Ok(in_crate(expand_reloadable(input)?, k.as_ref()))) {
        Ok(ts) => ts.into(),
        Err(e) => e.to_compile_error().into(),
    }
}

/// A field's reload mode: `keep`, `fresh`/`reset`, or none (a nested
/// `Reloadable`).
///
/// **Once** — M55/T55.2 (R16-F4). The last mode used to win, so
/// `#[reload(keep)] #[reload(fresh)]` dropped the value the first
/// attribute asked to keep, silently.
fn reload_mode(field: &syn::Field) -> syn::Result<ReloadMode> {
    let mut mode = ReloadMode::Nested;
    let mut first: Option<syn::Path> = None;
    for attr in &field.attrs {
        if !attr.path().is_ident("reload") {
            continue;
        }
        // M97/T97.22 (R-k-close-18): an empty `#[reload()]` named no mode
        // and read as an untagged (nested) field.
        if attr.meta.require_list().is_ok_and(|l| l.tokens.is_empty()) {
            return Err(syn::Error::new_spanned(attr, "an empty `#[reload()]` names no mode: `keep`, `fresh` or `reset`"));
        }
        attr.parse_nested_meta(|meta| {
            let m = if meta.path.is_ident("keep") {
                ReloadMode::Keep
            } else if meta.path.is_ident("fresh") || meta.path.is_ident("reset") {
                ReloadMode::Skip
            } else {
                return Err(meta.error("expected `keep`, `fresh`, or `reset`"));
            };
            if let Some(prev) = &first {
                let mut e = meta.error("a field has one reload mode");
                e.combine(syn::Error::new_spanned(prev, "the first is here"));
                return Err(e);
            }
            first = Some(meta.path.clone());
            mode = m;
            Ok(())
        })?;
    }
    Ok(mode)
}

/// **A type-level `#[reload(..)]` takes `crate = path` and nothing else**
/// — M97/T97.22 (R-k-agent-reload-macros-2). A reload mode is a field's
/// (`reload_mode`); on the struct or enum, `#[reload(keep)]` reads as
/// "keep the whole type", and before T97.22 it compiled and did nothing,
/// as any other argument did, against the crate root's "each key once,
/// and nothing ignored" (M55/T55.2). A bare `#[reload]` and an empty
/// `#[reload()]` name nothing and are refused too.
fn refuse_type_level_reload(attrs: &[syn::Attribute]) -> syn::Result<()> {
    use proc_macro2::TokenTree as Tt;
    for attr in attrs {
        if !attr.path().is_ident("reload") {
            continue;
        }
        let list = attr.meta.require_list().map_err(|_| {
            syn::Error::new_spanned(attr, "a bare `#[reload]` on a type names nothing: it takes `crate = path` only")
        })?;
        if list.tokens.is_empty() {
            return Err(syn::Error::new_spanned(attr, "an empty `#[reload()]` on a type names nothing: it takes `crate = path` only"));
        }
        let mut segment: Vec<Tt> = Vec::new();
        let tokens: Vec<Tt> = list.tokens.clone().into_iter().collect();
        for (k, tt) in tokens.iter().enumerate() {
            let end = matches!(tt, Tt::Punct(p) if p.as_char() == ',');
            if !end {
                segment.push(tt.clone());
            }
            if end || k + 1 == tokens.len() {
                let is_crate = matches!(segment.first(), Some(Tt::Ident(i)) if i == "crate")
                    && matches!(segment.get(1), Some(Tt::Punct(p)) if p.as_char() == '=');
                if !is_crate {
                    let at: Ts2 = if segment.is_empty() { tt.clone().into() } else { segment.iter().cloned().collect() };
                    return Err(syn::Error::new_spanned(
                        at,
                        "a type's `#[reload(..)]` takes `crate = path` only: a reload mode (`keep`, `fresh`, `reset`) goes on a field",
                    ));
                }
                segment.clear();
            }
        }
    }
    Ok(())
}

fn expand_reloadable(input: DeriveInput) -> syn::Result<Ts2> {
    refuse_type_level_reload(&input.attrs)?;
    // A mode is a struct field's; an enum's variants are saved whole, by
    // name (`expand_reloadable_enum` reads no attribute).
    refuse_misplaced(
        &input,
        "Reloadable",
        &[("reload", &[At::Type, At::Field], "a mode goes on a struct's field, and the type takes `crate = path` only")],
    )?;
    let name = &input.ident;
    let name_str = name.to_string();
    if let Data::Enum(data) = &input.data {
        reject_generics(&input, "Reloadable on an enum")?;
        return expand_reloadable_enum(name, &name_str, data);
    }
    let Data::Struct(data) = &input.data else {
        return Err(syn::Error::new_spanned(&input.ident, "Reloadable derives structs and widget enums, not unions"));
    };
    let Fields::Named(fields) = &data.fields else {
        return Err(syn::Error::new_spanned(&input.ident, "Reloadable needs named fields"));
    };

    let mut save_stmts = Vec::new();
    let mut restore_stmts = Vec::new();
    // A generic struct's nested fields, each bounded `Reloadable` on the
    // impl (M92/T92.98), so a component generic in its handler state can
    // sit in a kept subtree.
    let mut nested_tys: Vec<&syn::Type> = Vec::new();
    for f in &fields.named {
        let ident = f.ident.clone().unwrap();
        let key = ident.to_string();
        let mode = reload_mode(f)?;
        if matches!(mode, ReloadMode::Nested) {
            nested_tys.push(&f.ty);
        }
        match mode {
            ReloadMode::Keep => {
                // Both halves live in the core (`save_keep`,
                // `restore_keep`), so the rules — a failed save is left
                // out, a null over a non-null fresh value is refused —
                // are code the core's own tests reach (M49/T49.6).
                // Spanned on the field's type (M49/T49.8, R5-F7): a type
                // with no `Serialize` is reported on the field, not on
                // the derive.
                let ty = &f.ty;
                save_stmts.push(quote_spanned! {ty.span()=>
                    ::fulgurite::reload::save_keep(&mut m, &self.#ident, #name_str, #key);
                });
                restore_stmts.push(quote_spanned! {ty.span()=>
                    ::fulgurite::reload::restore_keep(&mut self.#ident, obj.get(#key), #name_str, #key);
                });
            }
            ReloadMode::Skip => {}
            ReloadMode::Nested => {
                // Reported on the field (M49/T49.8, R5-F7), with
                // `Reloadable`'s `on_unimplemented` note naming the
                // attribute to add. **The spelling is what does it**:
                // `<#ty as Reloadable>::save` carries the field type's own
                // tokens, so the unmet bound is reported at them. With
                // `Reloadable::save(&self.#ident)` the error landed on the
                // derive whether or not the statement was spanned — the
                // injection that removed only the span left the gate
                // green, and that is how this was found.
                let ty = &f.ty;
                save_stmts.push(quote_spanned! {ty.span()=>
                    m.insert(#key.to_owned(), <#ty as ::fulgurite::reload::Reloadable>::save(&self.#ident));
                });
                restore_stmts.push(quote_spanned! {ty.span()=>
                    match obj.get(#key) {
                        Some(v) => <#ty as ::fulgurite::reload::Reloadable>::restore(&mut self.#ident, v),
                        // A widget added by this build that keeps nothing
                        // (a label, say) lost nothing: no line, so the
                        // bar does not cry wolf on every added node.
                        None if <#ty as ::fulgurite::reload::Reloadable>::save(&self.#ident).is_null() => {}
                        None => ::fulgurite::reload::log_fallback(#name_str, #key, "missing from saved state"),
                    }
                });
            }
        }
    }

    // **An application is the thing with a `#[tree]` field** — M31.
    //
    // `#[tree]` is the `App` derive's attribute, but a field attribute
    // is visible to *every* derive on the struct, so this one can tell
    // an application from a widget with no new attribute and no
    // coordination between the two derives.
    //
    // It used to decide where `fresh()` came from: `Application::build`
    // for an application, `Default` for a widget. **`fresh()` is gone**
    // (M49/T49.4, R5-F10): an application is built by its program's boot
    // — the window swap boots the new library's `program()`, and
    // `Host::reload` re-runs the boot the host was built from — so
    // routing a second constructor here was M31's two-path defect back
    // in a new shape, and it made `application(boot)` with a free
    // function un-reloadable (E0277 on `Application`). A container that
    // needs a fresh row takes `Default`. What remains keyed on `#[tree]`
    // is the guard below.
    let is_application = fields
        .named
        .iter()
        .any(|f| f.attrs.iter().any(|a| a.path().is_ident("tree")));

    // **A reloadable application must not also implement `Default`** —
    // M31/T31.2, kept by M49/T49.4.
    //
    // A `Default` beside the program's boot is a *second* construction
    // path that nothing reconciles: whatever calls one and whatever calls
    // the other drift until a handler assigned in only one of them comes
    // back as its placeholder. Nothing in the framework calls `Default`
    // on an application any more, which is exactly why a `Default` there
    // could only be a trap.
    //
    // Rust has no negative bounds, so this is the coherence trick: the
    // blanket covers `Self` only if `Self: Default`, and then the two
    // impls overlap and rustc refuses with E0119. When `Self` is not
    // `Default` the blanket does not apply and nothing conflicts. The
    // trait's *name* is the error message — E0119 prints it — which is
    // why it is a sentence rather than an identifier.
    //
    // Scoped to applications that reload, which is where the two paths
    // can exist at all: a test fixture that never swaps has one path
    // already and keeps `Default` (`docs/plan-application.md` T31.1).
    if is_application {
        // The guard below is one impl for one type; a generic application
        // would need it per instantiation.
        reject_generics(&input, "Reloadable on an application")?;
    }
    let generics = generic_parts(
        &input,
        "Reloadable",
        nested_tys.iter().map(|t| quote_spanned! {t.span()=> #t: ::fulgurite::reload::Reloadable }),
    )?;
    let (impl_g, ty_g, where_g) = generics.split_for_impl();
    let no_default = if is_application {
        quote! {
            const _: () = {
                trait AnApplicationThatReloadsMustNotAlsoDeriveDefault {}
                impl<T: ::core::default::Default>
                    AnApplicationThatReloadsMustNotAlsoDeriveDefault for T {}
                impl AnApplicationThatReloadsMustNotAlsoDeriveDefault for #name {}
            };
        }
    } else {
        quote! {}
    };

    // Through the core's `__reloadable!` (M49/T49.9): nothing at all
    // unless the core's `reload` feature is on.
    Ok(quote! { ::fulgurite::__reloadable! {
        #no_default

        impl #impl_g ::fulgurite::reload::Reloadable for #name #ty_g #where_g {
            fn save(&self) -> ::fulgurite::reload::Value {
                let mut m = ::fulgurite::reload::Map::new();
                #(#save_stmts)*
                ::fulgurite::reload::Value::Object(m)
            }
            fn restore(&mut self, saved: &::fulgurite::reload::Value) {
                let Some(obj) = saved.as_object() else {
                    ::fulgurite::reload::log_fallback(#name_str, "<self>", "saved state is not an object");
                    return;
                };
                #(#restore_stmts)*
            }
        }
    }})
}

/// `#[derive(Reloadable)]` on a widget enum — M49/T49.5
/// (`docs/plan-reload-hardening.md` §2.3).
///
/// The shape `StaticTree` accepts: each variant holds exactly one widget.
/// It saves **which variant is showing, by name**, and that variant's own
/// save. Restore restores into the variant the new build booted when the
/// saved one is the same variant; **when it is not, the booted variant is
/// kept and the saved one dropped, with a log line naming both**
/// (M97/T97.21, R-k-agent-reload-macros-1, decision Q2 (b) of
/// `docs/plan-review-fixes-a24949d4.md`). Until T97.21 it switched to the
/// saved variant built with `Default`, a second construction path (M31's
/// defect) that dropped everything the build sets: a button's handler and
/// label, a label's text. A name the new build does not have keeps the
/// fresh variant and logs it too — the §12.2 rule a kept serde enum
/// already follows. By name rather than index, so reordering the variants
/// in an edit keeps the user's place.
///
/// Before T49.5 the derive refused enums, so a `StaticTree` enum could
/// not sit inside a kept subtree at all.
fn expand_reloadable_enum(name: &syn::Ident, name_str: &str, data: &syn::DataEnum) -> syn::Result<Ts2> {
    let mut idents = Vec::new();
    for v in &data.variants {
        let syn::Fields::Unnamed(f) = &v.fields else {
            return Err(syn::Error::new_spanned(v, "a Reloadable enum's variants each hold one widget: `Variant(Widget)`"));
        };
        if f.unnamed.len() != 1 {
            return Err(syn::Error::new_spanned(v, "a Reloadable enum's variants each hold exactly one widget"));
        }
        idents.push(v.ident.clone());
    }
    let names: Vec<String> = idents.iter().map(|i| i.to_string()).collect();
    Ok(quote! { ::fulgurite::__reloadable! {
        impl ::fulgurite::reload::Reloadable for #name {
            fn save(&self) -> ::fulgurite::reload::Value {
                match self {
                    #(Self::#idents(w) => ::fulgurite::reload::json!({
                        "variant": #names,
                        "state": ::fulgurite::reload::Reloadable::save(w),
                    }),)*
                }
            }
            fn restore(&mut self, saved: &::fulgurite::reload::Value) {
                let Some(variant) = saved.get("variant").and_then(::fulgurite::reload::Value::as_str) else {
                    ::fulgurite::reload::log_fallback(#name_str, "<variant>", "saved state names no variant");
                    return;
                };
                let state = saved.get("state").unwrap_or(&::fulgurite::reload::Value::Null);
                // The booted variant is the only one this build knows how
                // to make (Q2 (b)): a saved one that differs is dropped,
                // never built another way.
                let booted = match self {
                    #(Self::#idents(_) => #names,)*
                };
                match (variant, self) {
                    #((#names, Self::#idents(w)) => ::fulgurite::reload::Reloadable::restore(w, state),)*
                    (other, _) if [#(#names),*].contains(&other) => ::fulgurite::reload::log_fallback(
                        #name_str,
                        "<variant>",
                        &format!("saved variant `{other}` dropped: this build booted `{booted}`, and only its boot builds a variant"),
                    ),
                    (other, _) => ::fulgurite::reload::log_fallback(
                        #name_str,
                        "<variant>",
                        &format!("variant `{other}` is not in this build"),
                    ),
                }
            }
        }
    }})
}

/// `#[derive(StaticTree)]` on an enum — plan T4.4, §6's variant hatch.
///
/// This is the case the old `base + offset` path could not express:
/// variants overlap in memory, so no const byte offset identifies a node
/// inside one. The accessor path matches the discriminant instead, which
/// is why adopting it unblocked this task
/// (`docs/layout-and-storage-decisions.md` §4d).
///
/// The enum contributes one container node **plus every variant's
/// subtable**, each variant at its own index range: `NODE_COUNT` is
/// `1 + Σ variants`, so a node's index means the same thing whichever
/// variant is showing (F4.3; `TABLE` below). Inactive variants are
/// on-table and *hidden* — laid out as zero-sized, the way an empty
/// `Option` is — not kept off-table. `Either` has the same shape since
/// its own rework (`1 + A + B`, `fulgurite::hatch`). *Corrected in
/// M46/T46.3 (R2-F8): this paragraph said "one table node", "off-table
/// with its own state arena" and "independent of how many variants",
/// the pre-F4.3 shape, and "like `Either`", which was stale for the same
/// reason; `tests/table_invariants.rs` pins the count.* Each variant
/// must be a single unnamed field holding a widget.
fn expand_enum(
    name: &syn::Ident,
    name_str: &str,
    data: &syn::DataEnum,
    root_line: u32,
) -> syn::Result<Ts2> {
    let mut var_ident = Vec::new();
    let mut var_ty = Vec::new();
    for v in &data.variants {
        let syn::Fields::Unnamed(f) = &v.fields else {
            return Err(syn::Error::new_spanned(
                v,
                "each variant must hold exactly one widget: `Variant(Widget)`",
            ));
        };
        if f.unnamed.len() != 1 {
            return Err(syn::Error::new_spanned(v, "each variant must hold exactly one widget"));
        }
        var_ident.push(v.ident.clone());
        var_ty.push(f.unnamed[0].ty.clone());
    }
    if var_ident.is_empty() {
        return Err(syn::Error::new_spanned(name, "an enum widget needs at least one variant"));
    }
    let nvars = var_ident.len();
    let var_no: Vec<syn::Index> = (0..nvars).map(syn::Index::from).collect();

    Ok(quote! {
        const _: () = {
            // No `use` block: it would shadow a user type of the same
            // name at the point the impl is written, so a widget struct
            // named `Size`, `Node` or `Point` failed with an error
            // naming a framework type it never mentioned. Everything is
            // spelled out instead (F6.2).

            /// Where each variant's subtree starts, plus a terminator.
            const STARTS: [usize; #nvars + 1] = {
                let counts = [#(<#var_ty as ::fulgurite::widget::Widget>::NODE_COUNT),*];
                let mut s = [0usize; #nvars + 1];
                s[0] = 1;
                let mut k = 0;
                while k < #nvars {
                    s[k + 1] = s[k] + counts[k];
                    k += 1;
                }
                s
            };

            /// Every variant gets its own index range — `1 + sum`, not
            /// `1`. That is handoff §6's shape, and what it buys is that
            /// a node's index means the same thing whichever variant is
            /// showing, so agent ids and provenance survive a switch.
            ///
            /// The previous shape was `NODE_COUNT = 1` with the active
            /// variant laid out into a scratch `Vec` allocated per call.
            /// It could not paint (no retained geometry), could not be
            /// hit, could not carry handlers, and allocated twice per
            /// enum node per frame in framework-generated code
            /// (`docs/plan-review-fixes.md` F4.3).
            const TABLE: [::fulgurite::desc::NodeDesc; 1 #(+ <#var_ty as ::fulgurite::widget::Widget>::NODE_COUNT)*] = {
                let mut t = [::fulgurite::desc::NodeDesc::EMPTY; 1 #(+ <#var_ty as ::fulgurite::widget::Widget>::NODE_COUNT)*];
                t[0] = ::fulgurite::desc::NodeDesc::new(
                    1,
                    ::fulgurite::NO_PARENT,
                    0,
                    #nvars as u16,
                    ::fulgurite::desc::NodeDesc::CONTAINER,
                )
                .with_src(::core::file!(), #root_line);
                let mut at: usize = 1;
                let mut prev_root: usize = 0;
                #(
                    ::fulgurite::widget::splice_child(
                        &mut t, at, <#var_ty as ::fulgurite::widget::Widget>::SUB_TABLE, 0,
                    );
                    if prev_root != 0 { t[prev_root].next_sibling = at as u32; }
                    prev_root = at;
                    at += <#var_ty as ::fulgurite::widget::Widget>::NODE_COUNT;
                )*
                let _ = (at, prev_root);
                t
            };

            impl ::fulgurite::widget::Widget for #name {
                const NODE_COUNT: usize = 1 #(+ <#var_ty as ::fulgurite::widget::Widget>::NODE_COUNT)*;
                const DEPTH: usize = 1 + {
                    let mut d = 0usize;
                    #( if <#var_ty as ::fulgurite::widget::Widget>::DEPTH > d { d = <#var_ty as ::fulgurite::widget::Widget>::DEPTH; } )*
                    d
                };
                // M98/T98.24: an enum lays out one variant, so its level
                // keeps no per-child run; the largest variant's cost on top.
                const STACK: usize = ::fulgurite::desc::level_stack_bytes(::fulgurite::desc::CHILD_STACK_BYTES, #nvars) + {
                    let mut d = 0usize;
                    #( if <#var_ty as ::fulgurite::widget::Widget>::STACK > d { d = <#var_ty as ::fulgurite::widget::Widget>::STACK; } )*
                    d
                };
                const IS_RIGID: bool = true #(&& <#var_ty as ::fulgurite::widget::Widget>::IS_RIGID)*;
                const SUB_TABLE: &'static [::fulgurite::desc::NodeDesc] = &TABLE;

                const KIND: &'static str = #name_str;

                // M91/T91.42: every variant's arena names, active or not,
                // as `SEEDS` covers every variant.
                const ARENA_NAMES: ::fulgurite::widget::ArenaNames = ::fulgurite::widget::ArenaNames::union(
                    &[#(<#var_ty as ::fulgurite::widget::Widget>::ARENA_NAMES),*],
                );

                // **The static bind walk** — M52/T52.5: the active
                // variant's own walk, offset to where its indices start.
                // An inactive variant's indices are never answered, which
                // is what the vtable walk's degenerate-index skip does.
                //
                // M94/T94.24 (R-h-close-43): the enum itself first, when it
                // *is* the target -- an active payload at offset 0 (a niche
                // layout) has the enum's first byte and may have its size.
                fn bind_walk(&self, target: ::fulgurite::bind::Target) -> ::core::option::Option<usize> {
                    let lo = self as *const Self as usize;
                    let size = ::core::mem::size_of::<Self>();
                    if !target.within(lo, size) {
                        return ::core::option::Option::None;
                    }
                    if target.is(lo, size, <Self as ::fulgurite::widget::Widget>::NODE_COUNT) {
                        return ::core::option::Option::Some(0);
                    }
                    match self {
                        #( #name::#var_ident(w) => {
                            if let ::core::option::Option::Some(j) =
                                <#var_ty as ::fulgurite::widget::Widget>::bind_walk(w, target)
                            {
                                return ::core::option::Option::Some(STARTS[#var_no] + j);
                            }
                        } ),*
                    }
                    ::core::option::Option::Some(0)
                }

                /// **A container's defaults, like every other
                /// container's.** The enum switch emitted no `defaults`
                /// at all and so inherited `Node`'s `Style::default()`
                /// — `Shrink` on both axes, where `row`, `column` and
                /// `stack` all resolve `FILL` across and `Shrink` along.
                ///
                /// Nothing caught it because nothing had put an enum
                /// where the difference shows. `examples/showcase` did,
                /// in M24/T24.3: its stage is centred by a `FILL` spacer
                /// either side, and a `Shrink` middle child is measured
                /// in the row's *first* pass against all the space there
                /// is — so it took the whole 960 px and the spacers got
                /// nothing. The demo moved to the left edge.
                fn type_defaults() -> ::fulgurite::Style {
                    ::fulgurite::Style {
                        width: ::fulgurite::Length::FILL,
                        height: ::fulgurite::Length::Shrink,
                        ..::fulgurite::Style::default()
                    }
                }

                const SEEDS: &'static [::fulgurite::style::Seed] = &SEEDS;
            }

            /// One seed per node, **including every inactive variant's**.
            ///
            /// This is what the switch was missing. An inactive variant
            /// has no instance, so `node(i)` on those indices returns the
            /// enum itself — deliberately, so the agent can walk them —
            /// and the cascade therefore resolved a hidden `CheckBox`
            /// from the *enum's* kind and defaults: `Fixed(24.0)` became
            /// `Shrink`, which on screen is a control with no size of its
            /// own. A seed is a property of the variant's type, which is
            /// known here whether or not it is the one showing.
            /// `docs/plan-select.md` §1.
            const SEEDS: [::fulgurite::style::Seed;
                1 #(+ <#var_ty as ::fulgurite::widget::Widget>::NODE_COUNT)*] = {
                let mut s = [::fulgurite::style::Seed::WIDGET;
                    1 #(+ <#var_ty as ::fulgurite::widget::Widget>::NODE_COUNT)*];
                s[0] = ::fulgurite::style::Seed::new(
                    <#name as ::fulgurite::widget::Widget>::KIND,
                    <#name as ::fulgurite::widget::Widget>::type_defaults,
                    // No `CURSOR`: an enum is never hit itself, only its
                    // active variant is (M91, R-macros-5), so the host
                    // never reads the enum's cursor.
                    ::fulgurite::style::Fields::of(&[::fulgurite::style::Fields::WIDTH, ::fulgurite::style::Fields::HEIGHT, ::fulgurite::style::Fields::VISIBLE]));
                let mut at: usize = 1;
                #(
                    ::fulgurite::widget::splice_seeds(
                        &mut s, at, <#var_ty as ::fulgurite::widget::Widget>::SEEDS,
                    );
                    at += <#var_ty as ::fulgurite::widget::Widget>::NODE_COUNT;
                )*
                let _ = at;
                s
            };

            const _: () = assert!(::fulgurite::widget::table_is_well_formed(&TABLE));
            const _: () = assert!(<#name as ::fulgurite::widget::Widget>::DEPTH <= ::fulgurite::MAX_DEPTH);
            // **The lengths, asserted** (M26/T26.16).
            //
            // "The derive half is unfalsifiable" is true of exactly one
            // of four cases: only the *struct* derive's table length
            // literally is the node count. The struct derive's **seed**
            // length and both of the enum derive's lengths are
            // re-spelled sums and can drift from it — a splice written
            // with one offset wrong produces a table of the right
            // length and a seeds array of the wrong one, and nothing
            // said so.
            const _: () = assert!(
                TABLE.len() == <#name as ::fulgurite::widget::Widget>::NODE_COUNT,
                "the spliced table's length is not this tree's NODE_COUNT",
            );
            const _: () = assert!(
                SEEDS.len() == <#name as ::fulgurite::widget::Widget>::NODE_COUNT,
                "the spliced seeds array's length is not this tree's NODE_COUNT",
            );

            impl ::fulgurite::widget::Node for #name {
                fn kind_name(&self) -> &'static str {
                    <Self as ::fulgurite::widget::Widget>::KIND
                }

                // M48/T48.7: the agent's structural stand-in test.
                ::fulgurite::node_count!();

                fn defaults(&self) -> ::fulgurite::Style {
                    <Self as ::fulgurite::widget::Widget>::type_defaults()
                }

                fn layout(
                    &mut self,
                    cx: &mut ::fulgurite::LayoutCx,
                    limits: ::fulgurite::Constraints,
                    style: &[::fulgurite::Style],
                    st: &mut [::fulgurite::desc::NodeState],
                    i: usize,
                ) -> ::fulgurite::Size {
                    let me_copy: ::fulgurite::Style;
                    let me: &::fulgurite::Style = if ::fulgurite::ops::BORROW_OWN_STYLE { &style[i] } else { me_copy = style[i]; &me_copy };
                    // **A hidden enum hides its whole span**, the active
                    // variant included, as the struct derive does — M91,
                    // R-macros-1. This read nothing of `me.visible`, so
                    // only the enum's own slot collapsed (`resolve_self`
                    // zeroes a hidden node) while the active variant was
                    // laid out at full size, painted, and kept as a Tab
                    // stop. Restyling it visible again marks the whole
                    // subtree (`Host::restyle_subtree`, or a full sheet's
                    // `mark_all`), so the stamp below cannot be returned
                    // by the variant's own relayout boundary.
                    if !me.visible {
                        return ::fulgurite::ops::hide_subtree(
                            st, i, limits, <Self as ::fulgurite::widget::Widget>::NODE_COUNT,
                        );
                    }
                    // Inactive variants are hidden, not stale: their
                    // slots would otherwise keep the geometry from
                    // whenever they were last active, which paint, the
                    // journal and the audit all read.
                    //
                    // **The ranges either side of the active variant, not
                    // the whole span** — M26/T26.1. `hide_subtree` stamps
                    // `constraints = limits` as well as zeroing the size,
                    // and a derived container's `layout` begins with
                    // `can_skip() && is_clean(..) && st[i].constraints ==
                    // limits -> return st[i].size`. Hiding the active
                    // variant first therefore handed it a zero that its
                    // own relayout boundary then returned, on any frame
                    // where the enum was reached but its subtree was
                    // clean: the stage vanished under `Boundaries` and
                    // was correct under `Everything`, which is why no
                    // test had ever seen it
                    // (`crates/fulgurite-shell/tests/enum_relayout.rs`).
                    // The active variant's range, then two hides around
                    // it — two call sites, not two per arm.
                    let (astart, aend) = match self {
                        #( #name::#var_ident(_) => (STARTS[#var_no], STARTS[#var_no + 1]), )*
                    };
                    ::fulgurite::ops::hide_subtree(st, i + 1, limits, astart - 1);
                    ::fulgurite::ops::hide_subtree(
                        st,
                        i + aend,
                        limits,
                        <Self as ::fulgurite::widget::Widget>::NODE_COUNT - aend,
                    );
                    let size = match self {
                        #( #name::#var_ident(w) => {
                            w.layout(cx, limits, style, st, i + STARTS[#var_no])
                        } ),*
                    };
                    // The enum's own opacity, for its parent's
                    // `ops::paint_child` (M63/T63.4): it resolves no other
                    // paint state, so this is all it stamps.
                    ::fulgurite::ops::record_fade(st, i, me);
                    ::fulgurite::ops::record(
                        st,
                        i,
                        limits,
                        ::fulgurite::ops::resolve_self(limits, &me, size),
                    )
                }

                fn place(
                    &mut self,
                    at: ::fulgurite::Point,
                    style: &[::fulgurite::Style],
                    st: &mut [::fulgurite::desc::NodeState],
                    i: usize,
                ) {
                    st[i].pos = at;
                    match self {
                        #( #name::#var_ident(w) => {
                            w.place(at, style, st, i + STARTS[#var_no])
                        } ),*
                    }
                }

                fn paint(
                    &self,
                    st: &[::fulgurite::desc::NodeState],
                    i: usize,
                    out: &mut dyn ::fulgurite::Painter,
                ) {
                    match self {
                        // The active variant, through `ops::paint_child`
                        // (M63/T63.4), as a struct body paints a field.
                        #( #name::#var_ident(w) => {
                            ::fulgurite::ops::paint_child(w, st, i + STARTS[#var_no], out)
                        } ),*
                    }
                }

                fn hit(&self, st: &[::fulgurite::desc::NodeState], i: usize, x: f32, y: f32)
                    -> ::core::option::Option<::fulgurite::Hit>
                {
                    if !::fulgurite::hit::contains(&st[i], x, y) {
                        return ::core::option::Option::None;
                    }
                    // **The active variant's answer, and nothing of the
                    // enum's own** — M91, R-macros-5. An enum paints
                    // nothing of itself and defaults to FILL width, so
                    // claiming every point in its box (as this did) let a
                    // toast layer in a `stack` swallow every click beside
                    // the toast. The struct derive declines a hit where it
                    // painted nothing for the same reason.
                    match self {
                        #( #name::#var_ident(w) => {
                            w.hit(st, i + STARTS[#var_no], x, y)
                        } ),*
                    }
                }

                /// The match the byte-offset path could not express: the
                /// discriminant selects which subtree index `i` names.
                ///
                /// Indices belonging to an *inactive* variant resolve to
                /// the enum node itself rather than panicking — they are
                /// real table entries with real state, they are simply
                /// hidden, and the agent walks them.
                fn node(&self, i: usize) -> &dyn ::fulgurite::widget::Node {
                    if i == 0 { return self; }
                    match self {
                        #( #name::#var_ident(w) => {
                            let (lo, hi) = (STARTS[#var_no], STARTS[#var_no + 1]);
                            if i >= lo && i < hi {
                                return ::fulgurite::widget::Node::node(w, i - lo);
                            }
                        } ),*
                    }
                    self
                }

                fn node_mut(&mut self, i: usize) -> &mut dyn ::fulgurite::widget::Node {
                    if i == 0 { return self; }
                    let active = match self {
                        #( #name::#var_ident(_) => (STARTS[#var_no], STARTS[#var_no + 1]) ),*
                    };
                    if i < active.0 || i >= active.1 {
                        return self;
                    }
                    let off = active.0;
                    match self {
                        #( #name::#var_ident(w) => ::fulgurite::widget::Node::node_mut(w, i - off) ),*
                    }
                }
            }

            /// Delegates to the active variant. The where-clause makes a
            /// mis-typed handler a compile error at the enum, as it does
            /// for a struct container.
            impl<__LnS> ::fulgurite::event::Handlers<__LnS> for #name
            where
                #(#var_ty: ::fulgurite::event::Handlers<__LnS>,)*
            {
                fn handler(
                    &self,
                    sel: ::fulgurite::event::NodeSel,
                ) -> ::core::option::Option<fn(&mut __LnS, &::fulgurite::EventCtx)> {
                    if sel.i == 0 { return ::core::option::Option::None; }
                    match self {
                        #( #name::#var_ident(w) => {
                            let (lo, hi) = (STARTS[#var_no], STARTS[#var_no + 1]);
                            if sel.i >= lo && sel.i < hi {
                                return ::fulgurite::event::Handlers::handler(
                                    w,
                                    ::fulgurite::event::NodeSel { i: sel.i - lo, inner: sel.inner },
                                );
                            }
                        } ),*
                    }
                    ::core::option::Option::None
                }
            }
        };
    })
}

// ---------------------------------------------------------------------
// `#[derive(App)]` — the application root: tree accessors plus the
// update step, generated from `#[bind(...)]` declarations (plan T6.3).
// ---------------------------------------------------------------------

/// What one `#[bind(...)]` attribute says.
struct BindSpec {
    /// Path to the target widget, relative to `self` (`ui.value`).
    target: syn::Expr,
    kind: BindKind,
}

enum BindKind {
    /// `#[bind(t, "fmt {}", extra…)]` — the annotated field is the first
    /// format argument; further arguments are written out in full, and
    /// are evaluated in the user's scope only: the expansion's own locals
    /// are `Span::mixed_site()` and cannot be named from them (M55/T55.1).
    ///
    /// The optional [`syn::Expr`] is a path **within** the annotated
    /// field, so `#[bind(ui.value, count, "count: {}")]` on a field
    /// `state: Tally` formats `self.state.count` — M32. Relative to the
    /// field for the same reason `target` is relative to `self`: the
    /// thing you name is the thing the attribute is attached to, one
    /// level in. Without it the field itself is the source, which is
    /// every binding written before this existed.
    /// Boxed: a bare `syn::Expr` is ~216 B and made this variant four
    /// times the size of `With`, which `clippy::large_enum_variant`
    /// refuses.
    Fmt(Option<Box<syn::Expr>>, syn::LitStr, Vec<syn::Expr>),
    /// `#[bind(t, with = f)]` — `f: fn(&mut Target, &Source)`.
    With(syn::Path),
    /// `#[bind(t, source)]` — copy a value, M33/T33.1. `source` is a path
    /// within the annotated field, as the format form's is; the target
    /// implements `fulgurite::bind::BindValue` for its type, which
    /// compares before it writes, so the binding reports precisely — the
    /// property `with =` gives up, and the reason this form exists (a
    /// `Select`'s `open`, a glass material's blur).
    Value(Box<syn::Expr>),
}

impl syn::parse::Parse for BindSpec {
    fn parse(input: syn::parse::ParseStream) -> syn::Result<Self> {
        let target: syn::Expr = input.parse()?;
        input.parse::<syn::Token![,]>().map_err(|_| {
            syn::Error::new_spanned(
                &target,
                "expected `#[bind(target, \"format {}\")]`, `#[bind(target, source)]` or \
                 `#[bind(target, with = func)]`",
            )
        })?;

        if input.peek(syn::Ident) && input.peek2(syn::Token![=]) {
            let kw: syn::Ident = input.parse()?;
            if kw != "with" {
                return Err(syn::Error::new_spanned(&kw, "expected `with`"));
            }
            input.parse::<syn::Token![=]>()?;
            return Ok(BindSpec { target, kind: BindKind::With(input.parse()?) });
        }

        // **A source path, if one is given** — M32. Unambiguous without
        // lookahead games: the format string is a literal, so anything
        // else in this position is a path into the annotated field.
        let source: Option<Box<syn::Expr>> = if input.peek(syn::LitStr) {
            None
        } else {
            let src: syn::Expr = input.parse()?;
            // No format string after the source: the value form.
            if input.is_empty() {
                return Ok(BindSpec { target, kind: BindKind::Value(Box::new(src)) });
            }
            input.parse::<syn::Token![,]>().map_err(|_| {
                syn::Error::new_spanned(
                    &src,
                    "expected `#[bind(target, source, \"format {}\")]` — a source path \
                     must be followed by a format string",
                )
            })?;
            Some(Box::new(src))
        };

        let fmt: syn::LitStr = input.parse()?;
        let mut extra = Vec::new();
        while input.peek(syn::Token![,]) {
            input.parse::<syn::Token![,]>()?;
            if input.is_empty() {
                break;
            }
            extra.push(input.parse()?);
        }
        Ok(BindSpec { target, kind: BindKind::Fmt(source, fmt, extra) })
    }
}

/// The application root. Emits `impl App`: the tree accessors, and an
/// `update` built from the `#[bind]` declarations on the state fields.
///
/// ```
/// use fulgurite_widgets::ops::Label;
/// use fulgurite::{App, StaticTree};
///
/// #[derive(StaticTree, Default)]
/// #[widget(column, spacing = 0.0)]
/// struct Ui {
///     #[widget_id("value")]
///     value: Label<String>,
/// }
///
/// // `-> bool`: whether it changed anything the frame can see. A hook
/// // that cannot report leaves the derive no choice but to mark every
/// // pump changed, and a frame that never settles damages the whole
/// // window on every interaction (M27/T27.3).
/// fn recompute(c: &mut Counter) -> bool {
///     c.recomputed += 1;
///     false
/// }
///
/// #[derive(App, Default)]
/// #[app(after_update = recompute)]     // optional, fn(&mut Self) -> bool
/// // #[app(tick = advance)]             // optional, fn(&mut Self, f32) -> bool
/// // #[app(wake = next_frame)]          // optional, fn(&Self) -> Option<f32>
/// // #[app(images = store)]             // optional, fn(&Self) -> Option<&dyn ImageSource>
/// // #[app(requests = queue)]            // optional (std), fn(&mut Self) -> Option<&mut AnyRequests>
/// // #[app(msg = Msg, apply = take)]     // optional together, fn(&mut Self::State, Msg) -> bool
/// // #[app(subscriptions = subs)]        // optional, fn(&mut Self) -> Option<&mut AnySubs>
/// // #[app(jobs = job_for)]              // optional, needs msg, fn(Descriptor) -> Option<JobFn<Msg>>
/// // #[app(long_jobs = long)]            // optional (std), needs jobs, fn(Descriptor) -> bool
/// // #[app(timers = table)]              // optional, fn(&mut Self) -> Option<&mut AnyTimers>
/// // #[app(outbox = queue)]              // optional, fn(&mut Self) -> Option<&mut AnyOutbox>
/// // #[app(now = answer)]                // optional, needs msg, fn(Descriptor) -> Option<Msg>
/// // #[app(clip_for = clip)]             // optional (std), fn(&mut Self, u64) -> Option<Clip<'_>>
/// // #[app(answered = take)]             // optional (std), needs msg, fn(u64, Answer<'_>) -> Option<Msg>
/// // #[app(failed = lost)]               // optional (std), needs msg, fn(Descriptor, Failure) -> Option<Msg>
/// struct Counter {
///     #[tree]
///     ui: Ui,
///     #[bind(ui.value, "count: {}")]
///     count: i64,
///     recomputed: u32,
/// }
///
/// # fn main() {
/// use fulgurite::event::App as _;
/// let mut c = Counter { count: 7, ..Default::default() };
/// c.update();                                    // what the frame loop calls
/// assert_eq!(c.ui.value.as_str(), "count: 7");
/// assert_eq!(c.recomputed, 1);
/// # }
/// ```
///
/// **A format binding is capped at 256 bytes without `std`.** With `std`
/// it formats into a reused `String` and stores the whole value; in a
/// `no_std` build it formats into a 256-byte stack buffer and stores the
/// prefix up to the last `char` boundary that fits, the rule
/// `InlineText::set_from_str` follows. `fixtures/embedded/tests/bind_nostd.rs`
/// runs that branch (M43/T43.8).
///
/// The whole impl is generated so that nothing about the update step is
/// hand-written: a derive that only emitted the binding body would still
/// leave the author to call it from `update`, which is the wiring this
/// is meant to remove.
#[proc_macro_derive(App, attributes(tree, state, bind, app))]
pub fn derive_app(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    let krate = crate_path(&input.attrs);
    match krate.and_then(|k| Ok(in_crate(expand_app(input)?, k.as_ref()))) {
        Ok(ts) => ts.into(),
        Err(e) => e.to_compile_error().into(),
    }
}

fn expand_app(input: DeriveInput) -> syn::Result<Ts2> {
    let name = &input.ident;
    let Data::Struct(data) = &input.data else {
        return Err(syn::Error::new_spanned(name, "App derives a struct with named fields"));
    };
    let Fields::Named(fields) = &data.fields else {
        return Err(syn::Error::new_spanned(name, "App needs named fields"));
    };
    refuse_misplaced(
        &input,
        "App",
        &[
            ("app", &[At::Type], "it goes on the application struct"),
            ("tree", &[At::Field], "it goes on the field that holds the tree"),
            ("state", &[At::Field], "it goes on the field handlers are given"),
            ("bind", &[At::Field], "it goes on the field whose value it binds"),
        ],
    )?;

    // Struct-level `#[app(after_update = path)]`, `#[app(tick = path)]`,
    // `#[app(wake = path)]` (M84/T84.3), `#[app(images = path)]`
    // (M84/T84.6), `msg`, `apply`, `subscriptions` and `jobs`
    // (M84/T84.8), `timers`, `outbox` and `now` (M92/T92.99), and
    // `clip_for`, `answered` and `failed` (M104/T104.7).
    let mut after_update: Option<syn::Path> = None;
    let mut tick: Option<syn::Path> = None;
    let mut wake: Option<syn::Path> = None;
    let mut images: Option<syn::Path> = None;
    // M89/T89.7: `App::requests` for a derived application -- what a
    // handler pushes `Request::OpenWindow` onto.
    let mut requests: Option<syn::Path> = None;
    // M84/T84.8: deferred work for a derived application -- its message
    // type, the `apply` that interprets one, its subscriptions and the
    // jobs they run. A derived app deferred nothing until then (`Msg =
    // Never`), so a video fed by a subscription could not be derived.
    let mut msg: Option<syn::Type> = None;
    let mut apply: Option<syn::Path> = None;
    let mut subscriptions: Option<syn::Path> = None;
    let mut jobs: Option<syn::Path> = None;
    // M92/T92.99 (R-g-close-21): the deferred tables below std -- the
    // application's own timer table and outbox, and the hook that
    // answers a fired descriptor with a message in the same frame. With
    // them an application with a timer derives; it was a hand-written
    // `impl App` on every tier.
    let mut timers: Option<syn::Path> = None;
    let mut outbox: Option<syn::Path> = None;
    let mut now: Option<syn::Path> = None;
    // M104/T104.7 (#11): the request seam's two hooks and a job's
    // failure. Without them a derived application could queue a
    // clipboard write and never say what to write (`clip_for`'s default
    // answers `Refused(Empty)`), and an answer or a failed job reached it
    // only as a counter; the way out was a hand-written `impl App`.
    let mut clip_for: Option<syn::Path> = None;
    let mut answered: Option<syn::Path> = None;
    let mut failed: Option<syn::Path> = None;
    // M104/T104.17 (GitHub #21): `App::long_job`, which jobs run on a
    // thread of their own.
    let mut long_jobs: Option<syn::Path> = None;
    let mut msg_span: Option<proc_macro2::Span> = None;
    for attr in &input.attrs {
        if !attr.path().is_ident("app") {
            continue;
        }
        // M97/T97.22 (R-k-close-18): an empty `#[app()]` named no key and
        // was ignored.
        if attr.meta.require_list().is_ok_and(|l| l.tokens.is_empty()) {
            return Err(syn::Error::new_spanned(attr, "an empty `#[app()]` names no key; name one or remove it"));
        }
        // Each key once (M55/T55.2, R16-F4): `tick = t1, tick = t2` used
        // to run `t2`, silently.
        attr.parse_nested_meta(|meta| {
            let twice = |key: &str| meta.error(format!("`#[app({key} = ..)]` given twice"));
            // `crate = path` is `crate_path`'s (M92/T92.25).
            if meta.path.is_ident("crate") {
                let _: syn::Path = meta.value()?.parse()?;
                return Ok(());
            }
            if meta.path.is_ident("msg") {
                if msg.is_some() {
                    return Err(twice("msg"));
                }
                msg_span = Some(meta.path.span());
                msg = Some(meta.value()?.parse()?);
                return Ok(());
            }
            let (slot, key) = if meta.path.is_ident("after_update") {
                (&mut after_update, "after_update")
            } else if meta.path.is_ident("tick") {
                (&mut tick, "tick")
            } else if meta.path.is_ident("wake") {
                (&mut wake, "wake")
            } else if meta.path.is_ident("images") {
                (&mut images, "images")
            } else if meta.path.is_ident("requests") {
                (&mut requests, "requests")
            } else if meta.path.is_ident("apply") {
                (&mut apply, "apply")
            } else if meta.path.is_ident("subscriptions") {
                (&mut subscriptions, "subscriptions")
            } else if meta.path.is_ident("jobs") {
                (&mut jobs, "jobs")
            } else if meta.path.is_ident("timers") {
                (&mut timers, "timers")
            } else if meta.path.is_ident("outbox") {
                (&mut outbox, "outbox")
            } else if meta.path.is_ident("now") {
                (&mut now, "now")
            } else if meta.path.is_ident("clip_for") {
                (&mut clip_for, "clip_for")
            } else if meta.path.is_ident("answered") {
                (&mut answered, "answered")
            } else if meta.path.is_ident("failed") {
                (&mut failed, "failed")
            } else if meta.path.is_ident("long_jobs") {
                (&mut long_jobs, "long_jobs")
            } else {
                return Err(meta.error(
                    "expected `after_update = path`, `tick = path`, `wake = path`, `images = path`, `requests = path`, \
                     `msg = Type`, `apply = path`, `subscriptions = path`, `jobs = path`, `timers = path`, \
                     `outbox = path`, `now = path`, `clip_for = path`, `answered = path`, `failed = path`, \
                     `long_jobs = path` or `crate = path`",
                ));
            };
            if slot.is_some() {
                return Err(twice(key));
            }
            *slot = Some(meta.value()?.parse()?);
            Ok(())
        })?;
    }
    // `msg` and `apply` come together: a message type nothing interprets
    // is the "deferred work that silently never lands" `App::apply`'s
    // rustdoc refuses a default for, and an `apply` with no type has
    // nothing to take. `jobs` names job bodies for that type.
    match (&msg, &apply) {
        (Some(_), None) => {
            return Err(syn::Error::new(
                msg_span.unwrap_or_else(proc_macro2::Span::call_site),
                "`#[app(msg = ..)]` needs `apply = path` to interpret it",
            ))
        }
        (None, Some(p)) => {
            return Err(syn::Error::new_spanned(p, "`#[app(apply = ..)]` needs `msg = Type`"))
        }
        _ => {}
    }
    // `jobs`, `now`, `answered` and `failed` all produce the
    // application's message, so each needs the type named.
    for (key, hook) in [("jobs", &jobs), ("now", &now), ("answered", &answered), ("failed", &failed)] {
        if let (None, Some(p)) = (&msg, hook) {
            return Err(syn::Error::new_spanned(p, format!("`#[app({key} = ..)]` needs `msg = Type`")));
        }
    }

    // A long mark with no job table marks nothing a host would spawn.
    if let (None, Some(p)) = (&jobs, &long_jobs) {
        return Err(syn::Error::new_spanned(p, "`#[app(long_jobs = ..)]` needs `jobs = path`"));
    }

    let mut tree_field: Option<&syn::Field> = None;
    let mut bind_specs: Vec<(BindSpec, syn::Ident)> = Vec::new();
    for f in &fields.named {
        let ident = f.ident.clone().unwrap();
        for attr in &f.attrs {
            if attr.path().is_ident("tree") {
                // A marker: arguments were accepted and ignored until
                // M55/T55.2 (R16-F4), so `#[tree(junk = 5)]` compiled.
                attr.meta.require_path_only().map_err(|_| {
                    syn::Error::new_spanned(attr, "`#[tree]` takes no arguments")
                })?;
                if let Some(prev) = tree_field {
                    let mut e = syn::Error::new_spanned(f, "a second `#[tree]` field");
                    e.combine(syn::Error::new_spanned(prev, "the first is here"));
                    return Err(e);
                }
                tree_field = Some(f);
            } else if attr.path().is_ident("bind") {
                let spec: BindSpec = attr.parse_args()?;
                bind_specs.push((spec, ident.clone()));
            }
        }
    }

    let Some(tree) = tree_field else {
        return Err(syn::Error::new_spanned(
            name,
            "App needs a `#[tree]` field naming the widget tree, e.g. `#[tree] ui: Ui`",
        ));
    };
    let tree_ident = tree.ident.clone().unwrap();
    let tree_ty = &tree.ty;
    let generic = !input.generics.params.is_empty();
    // **The expansion's own locals are hygienic** — M55/T55.1 (R16-F3).
    //
    // They sit beside the user's `#[bind]` tokens — a format argument, a
    // `with =` path, a source path — and were declared at call-site
    // span, so a user item named `changed` resolved to the derive's
    // `bool`: `with = changed` became a fn-pointer mismatch at the
    // user's token, and an extra argument `changed()` became "expected
    // function, found `bool`". At `Span::mixed_site()` a local binding is
    // visible only to tokens carrying the same span, so the user's tokens
    // — which keep their own spans, so errors still point at them — can
    // no longer name one. The `__ln_` prefix stays as the second line of
    // defence, and is the *only* one for `__ln_site` in the non-generic
    // arm: that is a `static` item, and `mixed_site` does not hide item
    // names. A user item called `__ln_site` in the same module collides;
    // that is accepted (`docs/plan-derive-dx.md` §4).
    // ident: a fixed `__ln_` name this derive chooses, hygienic by its span.
    let hyg = |name: &str| syn::Ident::new(name, proc_macro2::Span::mixed_site());
    let changed = hyg("__ln_changed");
    let all = hyg("__ln_all");
    let mark = hyg("__ln_mark");
    let site_id = hyg("__ln_site");
    let ptr = hyg("__ln_p");
    let idx = hyg("__ln_i");
    let hook = hyg("__ln_f");
    let binds: Vec<Ts2> = bind_specs
        .iter()
        .map(|(spec, ident)| {
            let target = &spec.target;
            // **M29/T29.3: a binding that wrote marks the node it wrote**,
            // found by address (`bind::node_of`, T29.2) and cached per
            // binding site. A generic application gets no static — one
            // would be shared by every instantiation — and walks per
            // write. An address outside the table (an arena row) marks
            // everything, the conservative answer.
            let site = if generic {
                quote! { let #site_id = ::fulgurite::bind::BindSite::new(); }
            } else {
                quote! { static #site_id: ::fulgurite::bind::BindSite = ::fulgurite::bind::BindSite::new(); }
            };
            let locate = |write: Ts2| {
                quote! {
                    if #write {
                        #changed = true;
                        #site
                        // M94/T94.24 (R-h-close-43): the target's address,
                        // size and, for a widget, node count, so a container
                        // whose first byte is also a child's names itself.
                        // Asked inside the site's closure: once per site.
                        match #site_id.get(|| {
                            use ::fulgurite::bind::{TargetOfAny as _, TargetOfWidget as _};
                            let #ptr = (&&::fulgurite::bind::Probe(&self.#target)).target();
                            ::fulgurite::bind::node_of(&self.#tree_ident, #ptr)
                        }) {
                            ::core::option::Option::Some(#idx) => #mark(
                                ::fulgurite::style::subtree_range(
                                    <#tree_ty as ::fulgurite::widget::Widget>::SUB_TABLE,
                                    #idx,
                                ),
                            ),
                            ::core::option::Option::None => #all = true,
                        }
                    }
                }
            };
            let _ = ident;
            match &spec.kind {
                        // `format_into` compares before it writes and says
                        // so, so a binding reports precisely (T16.10).
                        BindKind::Fmt(source, fmt, extra) => {
                            // `self.field` or `self.field.path.into.it`.
                            let src = match source {
                                Some(p) => quote! { self.#ident.#p },
                                None => quote! { self.#ident },
                            };
                            let write = quote! {
                                ::fulgurite::bind::format_into(
                                    &mut self.#target,
                                    ::core::format_args!(#fmt, &#src #(, #extra)*),
                                )
                            };
                            locate(write)
                        }
                        BindKind::Value(p) => locate(quote! {
                            ::fulgurite::bind::BindValue::bind_value(
                                &mut self.#target,
                                &self.#ident.#p,
                            )
                        }),
                        BindKind::With(path) => quote! {
                            // Spelled out so a mismatched `with =` names the
                            // expected signature instead of failing inside
                            // the generated call.
                            //
                            // **Reports `true` unconditionally**: the hook
                            // returns nothing, so whether it wrote anything
                            // is unknowable from here. A `with =` binding
                            // therefore opts its application out of the
                            // still-frame optimisation, which is the
                            // conservative direction — the alternative is a
                            // frame that skipped a change.
                            {
                                let #hook: fn(&mut _, &_) = #path;
                                #hook(&mut self.#target, &self.#ident);
                                #changed = true;
                                #all = true;
                            }
                        },
                    }
        })
        .collect();

    let rebind = if binds.is_empty() { quote! {} } else { quote! { #(#binds)* } };
    let after = after_update.map(|p| {
        quote! {
            // Typed through a binding so a wrong signature is reported
            // at the hook, not at the call.
            //
            // **`-> bool`, mirroring `tick`, since M27/T27.3.** It was
            // `fn(&mut Self)` and the derive then had to set
            // `changed = true` unconditionally, because a hook that may
            // write anything and reports nothing leaves the frame not
            // still (T16.10). The cost was invisible until a drive
            // script measured per-widget damage and got **170x the
            // widget's own box** — the whole window, every pump, for a
            // click on a button. A hook that knows whether it changed
            // anything is the only thing that can say so.
            let #hook: fn(&mut Self) -> bool = #p;
            // A hook may write anything, so a hook that wrote marks
            // everything (M29 §2.4): it reports a `bool`, not ranges.
            if #hook(self) {
                #changed = true;
                #all = true;
                // **And the bindings run again** — M92/T92.72
                // (R-g-close-64). The hook runs after them, so state it
                // wrote (a value copied off a widget, the one place a
                // split application can read it) reached its bound label
                // a frame late: the bar read "= 549" over a state of 552.
                // Only when the hook says it wrote, and only in an
                // application with both.
                #rebind
            }
        }
    });

    // **M22/T22.4.** Without this a derived app could not advance an
    // animation at all: the derive writes the whole `App` impl, so
    // `tick` could only come from the trait default, and a widget that
    // animates — `Glass`'s press deformation is the first — would
    // retarget and then never move. The hook mirrors `after_update`.
    let dt = hyg("__ln_dt_ms");
    let tick_fn = tick.map(|p| {
        quote! {
            fn tick(&mut self, #dt: f32) -> bool {
                // Typed through a binding so a wrong signature is
                // reported at the hook, not at the call.
                let #hook: fn(&mut Self, f32) -> bool = #p;
                #hook(self, #dt)
            }
        }
    });

    // **M84/T84.3.** `App::wake_in_ms` for a derived application: when
    // it next needs a frame. An animated image's tick answers `true` only
    // on a change, so without this its window would idle after the first
    // frame; with it, the window sleeps until the next change is due.
    let wake_fn = wake.map(|p| {
        quote! {
            fn wake_in_ms(&self) -> ::core::option::Option<f32> {
                // Typed through a binding so a wrong signature is
                // reported at the hook, not at the call.
                let #hook: fn(&Self) -> ::core::option::Option<f32> = #p;
                #hook(self)
            }
        }
    });

    // **M84/T84.6.** `App::images` for a derived application: the store
    // the renderer reads through the frame, asked every present. A hot
    // window's fixture derives `App` (`fixtures/hot-window`), so the key
    // is what lets its swapped-in build's assets reach the renderer
    // without a hand-written `impl App`.
    let images_fn = images.map(|p| {
        quote! {
            fn images(&self) -> ::core::option::Option<&dyn ::fulgurite::ImageSource> {
                // Typed through a binding so a wrong signature is
                // reported at the hook, not at the call.
                let #hook: fn(&Self) -> ::core::option::Option<&dyn ::fulgurite::ImageSource> = #p;
                #hook(self)
            }
        }
    });

    // **M89/T89.7.** `App::requests` for a derived application: the
    // queue a handler pushes platform requests onto (S1) -- a window to
    // open, above all. `fixtures/hot-window` derives `App`, and its
    // primary opens its panel through this without a hand-written impl.
    let requests_fn = requests.map(|p| {
        quote! {
            fn requests(&mut self) -> ::core::option::Option<&mut ::fulgurite::request::AnyRequests> {
                let #hook: fn(&mut Self) -> ::core::option::Option<&mut ::fulgurite::request::AnyRequests> = #p;
                #hook(self)
            }
        }
    });

    // **M84/T84.8.** Deferred work: `msg` with `apply`, and the
    // subscriptions and jobs that produce messages. Absent, a derived app
    // defers nothing (M28/T28.2): `Never` is uninhabited, so nothing can
    // be sent and the field costs the application nothing.
    let msg_items = match (&msg, &apply) {
        (Some(ty), Some(p)) => quote! {
            type Msg = #ty;

            fn apply(state: &mut Self::State, m: Self::Msg) -> bool {
                // Typed through a binding so a wrong signature is
                // reported at the hook, not at the call.
                let #hook: fn(&mut Self::State, Self::Msg) -> bool = #p;
                #hook(state, m)
            }
        },
        _ => quote! {
            type Msg = ::fulgurite::event::Never;

            /// Unreachable by construction: `Never` has no values.
            fn apply(_: &mut Self::State, m: Self::Msg) -> bool {
                match m {}
            }
        },
    };
    let subs_fn = subscriptions.map(|p| {
        quote! {
            fn subscriptions(&mut self) -> ::core::option::Option<&mut ::fulgurite::deferred::AnySubs> {
                let #hook: fn(&mut Self) -> ::core::option::Option<&mut ::fulgurite::deferred::AnySubs> = #p;
                #hook(self)
            }
        }
    });
    let jobs_fn = jobs.map(|p| {
        quote! {
            fn job_for(
                d: ::fulgurite::deferred::Descriptor,
            ) -> ::core::option::Option<::fulgurite::spawn::JobFn<Self::Msg>> {
                let #hook: fn(
                    ::fulgurite::deferred::Descriptor,
                ) -> ::core::option::Option<::fulgurite::spawn::JobFn<Self::Msg>> = #p;
                #hook(d)
            }
        }
    });

    // **M92/T92.99 (R-g-close-21).** `App::timers`, `App::outbox` and
    // `App::now`, in every tier: none of the three is behind `std`
    // (M92/T92.31). The table hooks answer the application's sized table
    // with its length erased, so the derive names no capacity either.
    let timers_fn = timers.map(|p| {
        quote! {
            fn timers(&mut self) -> ::core::option::Option<&mut ::fulgurite::deferred::AnyTimers> {
                let #hook: fn(&mut Self) -> ::core::option::Option<&mut ::fulgurite::deferred::AnyTimers> = #p;
                #hook(self)
            }
        }
    });
    let outbox_fn = outbox.map(|p| {
        quote! {
            fn outbox(&mut self) -> ::core::option::Option<&mut ::fulgurite::deferred::AnyOutbox> {
                let #hook: fn(&mut Self) -> ::core::option::Option<&mut ::fulgurite::deferred::AnyOutbox> = #p;
                #hook(self)
            }
        }
    });
    let now_fn = now.map(|p| {
        quote! {
            fn now(
                d: ::fulgurite::deferred::Descriptor,
            ) -> ::core::option::Option<Self::Msg> {
                let #hook: fn(::fulgurite::deferred::Descriptor) -> ::core::option::Option<Self::Msg> = #p;
                #hook(d)
            }
        }
    });

    // **M104/T104.7 (#11).** `App::clip_for`, `App::answered` and
    // `App::failed`, all three std-only in the trait (M88/T88.3,
    // M28/T28.9), as `requests` and `subscriptions` are: a key written
    // below `std` names a method the trait does not have there.
    // The parameters are hygienic, as the derive's other locals are
    // (M55/T55.1): a user's hook named `tag` must not resolve to one.
    let tag = hyg("__ln_tag");
    let answer = hyg("__ln_answer");
    let desc = hyg("__ln_desc");
    let why = hyg("__ln_why");
    let clip_for_fn = clip_for.map(|p| {
        quote! {
            fn clip_for(&mut self, #tag: u64) -> ::core::option::Option<::fulgurite::request::Clip<'_>> {
                let #hook: fn(&mut Self, u64) -> ::core::option::Option<::fulgurite::request::Clip<'_>> = #p;
                #hook(self, #tag)
            }
        }
    });
    let answered_fn = answered.map(|p| {
        quote! {
            fn answered(
                #tag: u64,
                #answer: ::fulgurite::request::Answer<'_>,
            ) -> ::core::option::Option<Self::Msg> {
                let #hook: fn(u64, ::fulgurite::request::Answer<'_>) -> ::core::option::Option<Self::Msg> = #p;
                #hook(#tag, #answer)
            }
        }
    });
    let long_jobs_fn = long_jobs.map(|p| {
        quote! {
            fn long_job(#desc: ::fulgurite::deferred::Descriptor) -> bool {
                let #hook: fn(::fulgurite::deferred::Descriptor) -> bool = #p;
                #hook(#desc)
            }
        }
    });
    let failed_fn = failed.map(|p| {
        quote! {
            fn failed(
                #desc: ::fulgurite::deferred::Descriptor,
                #why: ::fulgurite::spawn::Failure,
            ) -> ::core::option::Option<Self::Msg> {
                let #hook: fn(
                    ::fulgurite::deferred::Descriptor,
                    ::fulgurite::spawn::Failure,
                ) -> ::core::option::Option<Self::Msg> = #p;
                #hook(#desc, #why)
            }
        }
    });

    // **`#[state]` names what a handler may touch** — M33
    // (`docs/plan-state-split.md`).
    //
    // Absent, `State = Self` and a handler gets the whole application,
    // which is what every app did before this existed. Present, the tree
    // is out of a handler's reach *by type*, and `App::STATE_IS_SPLIT`
    // says so — which is what lets `Host::pump_with` narrow the mark for
    // a consumed event (M29/T29.6). So the two ways that constant could
    // lie are refused here rather than trusted: `#[state]` on the tree
    // itself, and a second `#[state]` field (the prototype silently took
    // the first).
    let mut state_field: Option<&syn::Field> = None;
    for f in fields.named.iter() {
        let mut states = f.attrs.iter().filter(|a| a.path().is_ident("state"));
        let Some(first) = states.next() else {
            continue;
        };
        // A marker, like `#[tree]` (M55/T55.2): `#[state(junk)]` was
        // detected by its path alone and compiled.
        for a in f.attrs.iter().filter(|a| a.path().is_ident("state")) {
            a.meta.require_path_only().map_err(|_| {
                syn::Error::new_spanned(a, "`#[state]` takes no arguments")
            })?;
        }
        if let Some(again) = states.next() {
            let mut e = syn::Error::new_spanned(again, "a second `#[state]` field");
            e.combine(syn::Error::new_spanned(first, "the first is here"));
            return Err(e);
        }
        if f.attrs.iter().any(|a| a.path().is_ident("tree")) {
            return Err(syn::Error::new_spanned(
                f,
                "`#[state]` on the `#[tree]` field would hand the tree to every handler — \
                 the state must be a sibling of the tree, not the tree itself",
            ));
        }
        if let Some(prev) = state_field {
            let mut e = syn::Error::new_spanned(f, "a second `#[state]` field");
            e.combine(syn::Error::new_spanned(prev, "the first is here"));
            return Err(e);
        }
        state_field = Some(f);
    }
    let split = state_field.is_some();
    let (state_ty, state_expr, lent) = match state_field {
        Some(f) => {
            let ident = f.ident.as_ref().unwrap();
            let ty = &f.ty;
            (quote! { #ty }, quote! { &mut self.#ident }, quote! { &self.#ident })
        }
        // An unsplit application's state contains the tree, so it has
        // nothing to lend a row bind beside it (M92/T92.90).
        None => (quote! { Self }, quote! { self }, quote! { &() }),
    };

    let (impl_g, ty_g, where_g) = input.generics.split_for_impl();
    Ok(quote! {
        impl #impl_g ::fulgurite::event::App for #name #ty_g #where_g {
            type Tree = #tree_ty;

            type State = #state_ty;

            #[inline]
            fn state_mut(&mut self) -> &mut Self::State {
                #state_expr
            }

            const STATE_IS_SPLIT: bool = #split;

            #msg_items

            #[inline]
            fn tree(&self) -> &Self::Tree {
                &self.#tree_ident
            }

            #[inline]
            fn tree_mut(&mut self) -> &mut Self::Tree {
                &mut self.#tree_ident
            }

            #[inline]
            fn layout_parts(&mut self) -> (&mut Self::Tree, &dyn ::core::any::Any) {
                (&mut self.#tree_ident, #lent)
            }

            fn update_marked(
                &mut self,
                #mark: &mut dyn FnMut(::core::ops::Range<usize>),
            ) -> ::fulgurite::event::Wrote {
                #[allow(unused_mut)]
                let mut #changed = false;
                #[allow(unused_mut)]
                let mut #all = false;
                #(#binds)*
                #after
                ::fulgurite::event::Wrote::of(#changed, #all)
            }

            fn update(&mut self) -> bool {
                !::core::matches!(self.update_marked(&mut |_| {}), ::fulgurite::event::Wrote::Nothing)
            }

            #tick_fn

            #wake_fn

            #images_fn
            #requests_fn

            #subs_fn

            #jobs_fn

            #timers_fn

            #outbox_fn

            #now_fn

            #clip_for_fn

            #answered_fn

            #failed_fn

            #long_jobs_fn
        }
    })
}
