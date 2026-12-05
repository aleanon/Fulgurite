//! The `.lss` parser — adopted from Lumen's `lumen-style` (`parser.rs`),
//! trimmed to v1's grammar (`docs/plan-lss.md` §2.1).
//!
//! Recursive descent over [`crate::lexer`]'s tokens, collecting every
//! error it can find rather than stopping at the first, each with the
//! `line:col` it starts at. **What v1 does not have is refused, not
//! skipped**: `@keyframes` gets its own message naming the plan's §4.
//! `@media` parses since M64/T64.7 (`docs/plan-lss-parity.md`): a query
//! list of conditions in parentheses joined by `and`, at the top level or
//! inside `@sheet`, never nested, and bounded ([`MAX_MEDIA`],
//! [`MAX_MEDIA_QUERIES`], [`MAX_MEDIA_CONDS`]) so a hostile file is
//! refused at a `line:col` rather than costing without limit. A stylesheet that silently dropped a rule would
//! be the vacuous-gate shape in another medium. `!important` ends a
//! declaration since M64/T64.5 (`docs/plan-lss-parity.md`), and only a
//! declaration: inside a function's parentheses it is refused.
//!
//! **A nested rule is desugared here** (M64/T64.2,
//! `docs/plan-lss-parity.md`): `#card { &:hovered { … } .title { … } >
//! .icon { … } }` becomes the rules `#card:hovered`, `#card .title` and
//! `#card > .icon`, so the syntax tree, the lowering and both of its
//! consumers never see one. `&` joins its compound to the parent's
//! subject, a bare selector is a descendant step and a leading `>` a
//! child step. The parent's own declarations are one rule, emitted before
//! its nested rules (and not at all when it has none but has nested
//! rules), and the nested rules follow in source order, depth first. `&`
//! stands only at the start of a nested selector, and nowhere at the top
//! level.
//!
//! What the parser does not judge is *meaning*: whether a property exists
//! and whether its value fits is the lowering's (T61.2), because
//! that is where the property table is.

use crate::ast::*;
use crate::lexer::{lex, Tk, Token};

/// Where the refusals point: the plan section that says why each is out.
const SCOPE: &str = "docs/plan-lss.md §4";

/// How deep rules may nest (M64/T64.2). Each level is a recursion of the
/// parser, so a hostile file cannot run it out of stack; a chain this
/// deep is already at the lowering's [`crate::lower::MAX_STEPS`] when
/// every level adds a step.
pub const MAX_NESTING: usize = 8;

/// The most selectors one nested rule may desugar to (M64/T64.2): its
/// parent's list times its own. A bound, because the product compounds
/// with depth, and a few short comma lists nested a few times would
/// otherwise make a file of a kilobyte lower to millions of rules.
pub const MAX_JOINED: usize = 256;

/// The most `@media` blocks a file may hold (M64/T64.7): a host keeps
/// which of a sheet's blocks match as one bit each of a `u64`.
pub const MAX_MEDIA: usize = 64;

/// The most queries one `@media` block may list, comma-separated
/// (M64/T64.7).
pub const MAX_MEDIA_QUERIES: usize = 16;

/// The most conditions one media query may join with `and` (M64/T64.7):
/// v1 has seven features, so more is a repeat.
pub const MAX_MEDIA_CONDS: usize = 8;

/// How a nested selector meets its parent's (M64/T64.2).
#[derive(Clone, Copy)]
enum Lead {
    /// `&…`: the first compound is the parent's subject, extended.
    Amp,
    /// `> …`: a child of the parent.
    Child,
    /// A bare selector: a descendant of the parent.
    Descendant,
}

/// The nested selector `n`, written under `parent`, as the selector it
/// stands for: what the same rule says written out at the top level.
fn join(parent: &Selector, lead: Lead, n: &Selector) -> Selector {
    let mut out = n.clone();
    match lead {
        Lead::Amp => {
            // The compound `&` heads is the one written first: the subject
            // when there is no combinator, else the farthest step.
            let first = match out.ancestors.last_mut() {
                Some(step) => &mut step.parts,
                None => &mut out.parts,
            };
            let mut parts = parent.parts.clone();
            parts.append(first);
            *first = parts;
        }
        Lead::Child | Lead::Descendant => {
            let combinator = if matches!(lead, Lead::Child) { Combinator::Child } else { Combinator::Descendant };
            out.ancestors.push(Step { combinator, parts: parent.parts.clone() });
        }
    }
    out.ancestors.extend(parent.ancestors.iter().cloned());
    out
}

/// One error, and where in the file it is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Error {
    pub span: Span,
    pub msg: String,
}

impl Error {
    pub(crate) fn new(span: Span, msg: impl Into<String>) -> Error {
        Error { span, msg: msg.into() }
    }

    /// `file:line:col: message` — the form every consumer prints, so a
    /// terminal or an editor can jump to it.
    pub fn at(&self, file: &str) -> String {
        format!("{file}:{}:{}: {}", self.span.line, self.span.col, self.msg)
    }
}

/// Parse `src`. The stylesheet is usable only if the error list is empty.
pub fn parse(src: &str) -> (Stylesheet, Vec<Error>) {
    let mut toks = lex(src);
    let mut errors = Vec::new();
    // **An unclosed `/*` is an error at its line and column** — M97/T97.24
    // (R-k-core-style-lss-3). It ran to the end of the file and took every
    // rule after it, at build time and live, and nothing said so. Refused
    // here and taken out of the stream, so the rules before it still
    // report their own errors.
    if let Some(i) = toks.iter().position(|t| t.kind == Tk::UnclosedComment) {
        errors.push(Error::new(
            toks[i].span,
            "an unclosed `/*`: it runs to the end of the file and hides every rule after it -- close it with `*/`",
        ));
        toks.remove(i);
    }
    let mut p = Parser { toks, pos: 0, errors, calc_operands: 0, media: 0, fn_depth: 0 };
    let sheet = p.stylesheet();
    (sheet, p.errors)
}

struct Parser {
    toks: Vec<Token>,
    pos: usize,
    errors: Vec<Error>,
    /// The operands of the `calc(..)` being parsed, against
    /// [`MAX_CALC_OPERANDS`] (M64/T64.3).
    calc_operands: usize,
    /// The `@media` blocks seen so far, against [`MAX_MEDIA`] (M64/T64.7).
    media: usize,
    /// The functions open around the value being parsed, against
    /// [`MAX_FN_DEPTH`] (M95/T95.6).
    fn_depth: usize,
}


impl Parser {
    fn cur(&self) -> &Tk {
        &self.toks[self.pos].kind
    }
    fn span(&self) -> Span {
        self.toks[self.pos].span
    }
    fn ws_before(&self) -> bool {
        self.toks[self.pos].ws_before
    }
    fn bump(&mut self) -> Tk {
        let k = self.toks[self.pos].kind.clone();
        if self.pos + 1 < self.toks.len() {
            self.pos += 1;
        }
        k
    }
    fn at(&self, k: &Tk) -> bool {
        self.cur() == k
    }
    fn eof(&self) -> bool {
        matches!(self.cur(), Tk::Eof)
    }
    fn err(&mut self, span: Span, msg: impl Into<String>) {
        self.errors.push(Error::new(span, msg));
    }

    /// Skip a balanced `{ … }` starting at the current `{`.
    fn skip_block(&mut self) {
        if !self.at(&Tk::LBrace) {
            return;
        }
        let mut depth = 0usize;
        loop {
            match self.bump() {
                Tk::LBrace => depth += 1,
                Tk::RBrace => {
                    depth -= 1;
                    if depth == 0 {
                        return;
                    }
                }
                Tk::Eof => return,
                _ => {}
            }
        }
    }

    /// Skip to the end of whatever starts here: through a balanced block,
    /// or past a `;`, whichever comes first.
    fn skip_statement(&mut self) {
        while !self.eof() {
            match self.cur() {
                Tk::LBrace => return self.skip_block(),
                Tk::Semi => {
                    self.bump();
                    return;
                }
                Tk::RBrace => return,
                _ => {
                    self.bump();
                }
            }
        }
    }

    fn stylesheet(&mut self) -> Stylesheet {
        let mut items = Vec::new();
        let mut sheets: Vec<(String, Span)> = Vec::new();
        let mut themes: Vec<(String, Span)> = Vec::new();
        let mut fills: Option<Span> = None;
        while !self.eof() {
            let before = self.pos;
            if let Tk::At(kw) = self.cur().clone() {
                match kw.as_str() {
                    "tokens" => items.push(Item::Tokens(self.tokens_block())),
                    "sheet" => {
                        if let Some(b) = self.sheet_block() {
                            if let Some((_, first)) = sheets.iter().find(|(n, _)| *n == b.name) {
                                let msg = format!(
                                    "`@sheet {}` is defined twice (first at {}:{})",
                                    b.name, first.line, first.col
                                );
                                self.err(b.span, msg);
                            } else {
                                sheets.push((b.name.clone(), b.span));
                                items.push(Item::Sheet(b));
                            }
                        }
                    }
                    // M62/T62.3.
                    "theme" => {
                        if let Some(t) = self.theme_block() {
                            if let Some((_, first)) = themes.iter().find(|(n, _)| *n == t.name) {
                                let msg = format!(
                                    "`@theme {}` is defined twice (first at {}:{})",
                                    t.name, first.line, first.col
                                );
                                self.err(t.span, msg);
                            } else {
                                themes.push((t.name.clone(), t.span));
                                items.push(Item::Theme(t));
                            }
                        }
                    }
                    // M64/T64.4: one table a file.
                    "fills" => {
                        let span = self.span();
                        self.bump();
                        if self.expect_open("`@fills`") {
                            let entries = self.bindings("fill", "");
                            match fills {
                                Some(first) => {
                                    let msg = format!(
                                        "`@fills` is defined twice (first at {}:{}): a file has one fill table",
                                        first.line, first.col
                                    );
                                    self.err(span, msg);
                                }
                                None => {
                                    fills = Some(span);
                                    items.push(Item::Fills(FillsBlock { entries, span }));
                                }
                            }
                        }
                    }
                    // M64/T64.7.
                    "media" => items.extend(self.media_block().map(Item::Media)),
                    _ => self.refuse_at_rule(&kw),
                }
            } else if matches!(self.cur(), Tk::RBrace) {
                let span = self.span();
                self.err(span, "unmatched `}`");
                self.bump();
            } else {
                items.extend(self.rule().into_iter().map(Item::Rule));
            }
            if self.pos == before {
                let span = self.span();
                let msg = format!("unexpected {}", describe(self.cur()));
                self.err(span, msg);
                self.bump();
            }
        }
        Stylesheet { items }
    }

    /// An at-rule v1 does not have: say which and why, and skip it.
    fn refuse_at_rule(&mut self, kw: &str) {
        let span = self.span();
        let msg = match kw {
            "keyframes" => format!(
                "`@{kw}` is not in v1: it needs cascade machinery this framework does not have ({SCOPE})"
            ),
            // M64/T64.16 (`docs/plan-lss-parity.md` §4, Q1): decided against.
            "container" => format!(
                "`@{kw}` is not in v1: a container query asks an ancestor's laid-out size, and the cascade \
                 runs before layout; `@media` asks the window"
            ),
            _ => format!("unknown at-rule `@{kw}`: v1 has `@tokens`, `@sheet`, `@theme`, `@fills` and `@media`"),
        };
        self.err(span, msg);
        self.bump();
        self.skip_statement();
    }

    fn tokens_block(&mut self) -> Vec<Binding> {
        self.bump(); // @tokens
        if !self.expect_open("`@tokens`") {
            return Vec::new();
        }
        self.bindings("token", "$")
    }

    /// `name: value;` up to the closing `}`, which it consumes — the body
    /// of `@tokens` (a `noun` of "token", quoted as `$name`) and of
    /// `@theme` (a palette role, quoted bare). A name given twice is
    /// refused at the second.
    fn bindings(&mut self, noun: &str, sigil: &str) -> Vec<Binding> {
        let mut out: Vec<Binding> = Vec::new();
        while !self.at(&Tk::RBrace) && !self.eof() {
            let span = self.span();
            let name = match self.cur().clone() {
                Tk::Ident(s) => {
                    self.bump();
                    s
                }
                other => {
                    self.err(span, format!("expected a {noun} name, found {}", describe(&other)));
                    self.skip_statement();
                    continue;
                }
            };
            if !self.at(&Tk::Colon) {
                let (s, found) = (self.span(), describe(self.cur()));
                self.err(s, format!("expected `:` after the {noun} name `{name}`, found {found}"));
                self.skip_statement();
                continue;
            }
            self.bump();
            let Some(value) = self.value(&format!("`{sigil}{name}`"), false) else {
                self.skip_statement();
                continue;
            };
            self.end_declaration();
            if let Some(first) = out.iter().find(|b| b.name == name) {
                let msg = format!(
                    "{noun} `{sigil}{name}` is defined twice (first at {}:{})",
                    first.span.line, first.span.col
                );
                self.err(span, msg);
                continue;
            }
            out.push(Binding { name, value, span });
        }
        self.expect_close();
        out
    }

    /// `@theme name [extends base] { role: colour; … }` — M62/T62.3, and
    /// `extends` since 2026-11-23. Whether the name may be a theme, what
    /// the base names, and whether each binding is a role is the
    /// lowering's.
    fn theme_block(&mut self) -> Option<ThemeBlock> {
        let span = self.span();
        self.bump(); // @theme
        let name = match self.cur().clone() {
            Tk::Ident(s) => {
                self.bump();
                s
            }
            other => {
                let s = self.span();
                self.err(s, format!("expected a name after `@theme`, found {}", describe(&other)));
                self.skip_statement();
                return None;
            }
        };
        let mut extends = None;
        if matches!(self.cur(), Tk::Ident(k) if k == "extends") {
            self.bump();
            let s = self.span();
            match self.cur().clone() {
                Tk::Ident(base) => {
                    self.bump();
                    extends = Some((base, s));
                }
                other => {
                    self.err(s, format!("expected a theme to extend after `@theme {name} extends`, found {}", describe(&other)));
                    self.skip_statement();
                    return None;
                }
            }
        }
        let head = match &extends {
            Some((base, _)) => format!("`@theme {name} extends {base}`"),
            None => format!("`@theme {name}`"),
        };
        if !self.expect_open(&head) {
            return None;
        }
        let roles = self.bindings("role", "");
        Some(ThemeBlock { name, extends, roles, span })
    }

    fn sheet_block(&mut self) -> Option<SheetBlock> {
        let span = self.span();
        self.bump(); // @sheet
        let name = match self.cur().clone() {
            Tk::Ident(s) => {
                self.bump();
                s
            }
            other => {
                let s = self.span();
                self.err(s, format!("expected a name after `@sheet`, found {}", describe(&other)));
                self.skip_statement();
                return None;
            }
        };
        if !self.expect_open(&format!("`@sheet {name}`")) {
            return None;
        }
        let mut rules = Vec::new();
        let mut media = Vec::new();
        while !self.at(&Tk::RBrace) && !self.eof() {
            let before = self.pos;
            if let Tk::At(kw) = self.cur().clone() {
                let s = self.span();
                match kw.as_str() {
                    "tokens" | "sheet" | "theme" | "fills" => {
                        self.err(s, format!("`@{kw}` belongs at the top level, not inside `@sheet {name}`"));
                        self.bump();
                        self.skip_statement();
                    }
                    // M64/T64.7: a block of this sheet's, composed with it.
                    "media" => media.extend(self.media_block()),
                    _ => self.refuse_at_rule(&kw),
                }
            } else {
                rules.extend(self.rule());
            }
            if self.pos == before {
                let s = self.span();
                let msg = format!("unexpected {}", describe(self.cur()));
                self.err(s, msg);
                self.bump();
            }
        }
        self.expect_close();
        Some(SheetBlock { name, rules, media, span })
    }

    /// `@media query, query { rules }` — M64/T64.7. `None`, after
    /// skipping the block, when the head was refused; the body's own rules
    /// are parsed either way, for their errors.
    fn media_block(&mut self) -> Option<MediaBlock> {
        let span = self.span();
        self.bump(); // @media
        self.media += 1;
        if self.media > MAX_MEDIA {
            self.err(
                span,
                format!(
                    "a file holds at most {MAX_MEDIA} `@media` blocks: a host keeps which of them match as one \
                     bit each -- join blocks that share a query"
                ),
            );
            self.skip_statement();
            return None;
        }
        let mut queries = Vec::new();
        let mut ok = true;
        loop {
            match self.media_query() {
                Some(q) => queries.push(q),
                None => {
                    ok = false;
                    break;
                }
            }
            if self.at(&Tk::Comma) {
                self.bump();
                if queries.len() == MAX_MEDIA_QUERIES {
                    let s = self.span();
                    self.err(s, format!("an `@media` block lists at most {MAX_MEDIA_QUERIES} queries"));
                    ok = false;
                    break;
                }
                continue;
            }
            break;
        }
        if !ok {
            while !matches!(self.cur(), Tk::LBrace | Tk::RBrace | Tk::Eof) {
                self.bump();
            }
        }
        if !self.expect_open("the `@media` query") {
            return None;
        }
        let mut rules = Vec::new();
        while !self.at(&Tk::RBrace) && !self.eof() {
            let before = self.pos;
            if let Tk::At(kw) = self.cur().clone() {
                let s = self.span();
                let msg = if kw == "media" {
                    "`@media` does not nest: join the two queries with `and` in one block".to_string()
                } else {
                    format!("`@{kw}` inside `@media`: a media block holds rules only")
                };
                self.err(s, msg);
                self.bump();
                self.skip_statement();
            } else {
                rules.extend(self.rule());
            }
            if self.pos == before {
                let s = self.span();
                let msg = format!("unexpected {}", describe(self.cur()));
                self.err(s, msg);
                self.bump();
            }
        }
        self.expect_close();
        ok.then_some(MediaBlock { queries, rules, span })
    }

    /// One media query: conditions joined by `and`.
    fn media_query(&mut self) -> Option<MediaQuery> {
        let span = self.span();
        if let Tk::Ident(w) = self.cur().clone() {
            if matches!(w.as_str(), "not" | "only" | "screen" | "print" | "all" | "speech") {
                self.err(
                    span,
                    format!(
                        "`{w}`: a v1 media query is conditions in parentheses joined by `and`, as in \
                         `(min-width: 600px) and (prefers-color-scheme: dark)` -- a window is always a screen, and \
                         there is no `not` or `only`"
                    ),
                );
                return None;
            }
        }
        let mut conds = Vec::new();
        loop {
            conds.push(self.media_cond()?);
            match self.cur() {
                Tk::Ident(w) if w == "and" => {
                    let s = self.span();
                    self.bump();
                    if conds.len() == MAX_MEDIA_CONDS {
                        self.err(s, format!("a media query joins at most {MAX_MEDIA_CONDS} conditions"));
                        return None;
                    }
                }
                Tk::Ident(w) if w == "or" => {
                    let s = self.span();
                    self.err(s, "`or` is not in v1: list the queries with a comma, which matches when any does");
                    return None;
                }
                _ => break,
            }
        }
        Some(MediaQuery { conds, span })
    }

    /// `(feature: value)`, one token of value.
    fn media_cond(&mut self) -> Option<MediaCond> {
        let span = self.span();
        if !self.at(&Tk::LParen) {
            let found = describe(self.cur());
            self.err(span, format!("expected `(` to start a media condition, as in `(min-width: 600px)`, found {found}"));
            return None;
        }
        self.bump();
        let feature = match self.cur().clone() {
            Tk::Ident(f) => {
                self.bump();
                f
            }
            other => {
                let s = self.span();
                self.err(s, format!("expected a media feature, as in `(min-width: 600px)`, found {}", describe(&other)));
                return None;
            }
        };
        if matches!(self.cur(), Tk::Gt | Tk::Other('<') | Tk::Other('=')) {
            let s = self.span();
            self.err(
                s,
                format!(
                    "range syntax is not in v1: write `(min-{feature}: ..)` or `(max-{feature}: ..)`, each \
                     inclusive"
                ),
            );
            return None;
        }
        if !self.at(&Tk::Colon) {
            let (s, found) = (self.span(), describe(self.cur()));
            self.err(s, format!("expected `:` after the media feature `{feature}`, found {found}"));
            return None;
        }
        self.bump();
        let value_span = self.span();
        let value = match self.cur().clone() {
            Tk::Num(n, u) => MediaValue::Number(n, u.suffix().to_string()),
            Tk::NumBadUnit(n, u) => MediaValue::Number(n, u),
            Tk::Ident(w) => MediaValue::Word(w),
            other => {
                self.err(value_span, format!("expected a value for `{feature}`, found {}", describe(&other)));
                return None;
            }
        };
        self.bump();
        if !self.at(&Tk::RParen) {
            let (s, found) = (self.span(), describe(self.cur()));
            self.err(s, format!("expected `)` to close `({feature}: ..`, found {found}"));
            return None;
        }
        self.bump();
        Some(MediaCond { feature, value, span, value_span })
    }

    /// Consume `{`, or report what was there instead.
    fn expect_open(&mut self, what: &str) -> bool {
        if self.at(&Tk::LBrace) {
            self.bump();
            return true;
        }
        let (s, found) = (self.span(), describe(self.cur()));
        self.err(s, format!("expected `{{` after {what}, found {found}"));
        self.skip_statement();
        false
    }

    fn expect_close(&mut self) {
        if self.at(&Tk::RBrace) {
            self.bump();
        } else {
            let s = self.span();
            self.err(s, "expected `}` before the end of the file");
        }
    }

    /// `selectors { declarations }`, at the top level or in an `@sheet`:
    /// the rule and, desugared after it, every rule nested in it
    /// (M64/T64.2). Nothing when a selector was refused -- the body is
    /// still parsed, so its own errors are reported too.
    fn rule(&mut self) -> Vec<Rule> {
        self.rule_in(None, 0)
    }

    /// A rule whose selectors are written under `parents` (`None` at the
    /// top level), `depth` levels down.
    fn rule_in(&mut self, parents: Option<&[Selector]>, depth: usize) -> Vec<Rule> {
        let start = self.span();
        let selectors = match parents {
            None => self.selector_list(),
            Some(parents) => self.nested_selector_list().and_then(|nested| {
                let joined: Vec<Selector> =
                    parents.iter().flat_map(|p| nested.iter().map(move |(lead, n)| join(p, *lead, n))).collect();
                if joined.len() > MAX_JOINED {
                    self.err(
                        start,
                        format!(
                            "this nested rule stands for {} selectors (its parent's times its own): a nested rule \
                             may stand for at most {MAX_JOINED} -- write the long lists out",
                            joined.len()
                        ),
                    );
                    return None;
                }
                Some(joined)
            }),
        };
        if !self.at(&Tk::LBrace) {
            if selectors.is_some() {
                let (s, found) = (self.span(), describe(self.cur()));
                let why = match self.cur() {
                    // M64/T64.16: a reason, as `docs/plan-lss-parity.md` §7 says.
                    Tk::Other('+' | '~') => {
                        ": v1 has no sibling combinator, because a node's style may not depend on its \
                         siblings for the cascade to re-run only what changed"
                    }
                    _ => "",
                };
                self.err(s, format!("expected `{{` after the selector, found {found}{why}"));
            }
            self.skip_statement();
            return Vec::new();
        }
        self.bump();
        let mut declarations = Vec::new();
        let mut nested = Vec::new();
        while !self.at(&Tk::RBrace) && !self.eof() {
            let before = self.pos;
            match self.cur().clone() {
                Tk::At(kw) => {
                    let s = self.span();
                    self.err(s, format!("`@{kw}` inside a rule: at-rules belong at the top level"));
                    self.bump();
                    self.skip_statement();
                }
                _ if self.starts_nested_rule() => {
                    if depth + 1 > MAX_NESTING {
                        let s = self.span();
                        self.err(s, format!("rules nest at most {MAX_NESTING} deep: write this one out at the top level"));
                        self.skip_statement();
                    } else {
                        // A parent that was refused still has its nested
                        // rules parsed, for their errors, under no parent.
                        let parents = selectors.as_deref().unwrap_or(&[]);
                        nested.extend(self.rule_in(Some(parents), depth + 1));
                    }
                }
                _ => {
                    if let Some(d) = self.declaration() {
                        declarations.push(d);
                    }
                }
            }
            if self.pos == before {
                self.bump();
            }
        }
        self.expect_close();
        let Some(selectors) = selectors.filter(|s| !s.is_empty()) else { return Vec::new() };
        let mut out = Vec::with_capacity(1 + nested.len());
        if !declarations.is_empty() || nested.is_empty() {
            out.push(Rule { selectors, declarations });
        }
        out.append(&mut nested);
        out
    }

    /// Whether the body item starting here is a nested rule rather than a
    /// declaration (M64/T64.2): it starts with `&` or `>`, or a `{` comes
    /// before the `;` or `}` that would end a declaration. A declaration's
    /// value holds no `{`, so the look ahead decides `button:hovered { … }`
    /// from `color: #fff;`, whose first two tokens are alike.
    fn starts_nested_rule(&self) -> bool {
        if matches!(self.cur(), Tk::Amp | Tk::Gt) {
            return true;
        }
        let mut parens = 0usize;
        for t in &self.toks[self.pos..] {
            match t.kind {
                Tk::LParen => parens += 1,
                Tk::RParen => parens = parens.saturating_sub(1),
                Tk::LBrace if parens == 0 => return true,
                Tk::Semi | Tk::RBrace | Tk::Eof => return false,
                _ => {}
            }
        }
        false
    }

    /// A nested rule's comma list: each selector and how it meets the
    /// parent's.
    fn nested_selector_list(&mut self) -> Option<Vec<(Lead, Selector)>> {
        let mut sels = Vec::new();
        let mut ok = true;
        loop {
            match self.nested_selector() {
                Some(s) => sels.push(s),
                None => ok = false,
            }
            if self.at(&Tk::Comma) {
                self.bump();
                continue;
            }
            break;
        }
        ok.then_some(sels)
    }

    /// One nested selector: `&` and the parts glued to it, a leading `>`,
    /// or a bare selector; then the combinators and compounds any selector
    /// has.
    fn nested_selector(&mut self) -> Option<(Lead, Selector)> {
        let span = self.span();
        let (lead, first) = match self.cur() {
            Tk::Amp => {
                self.bump();
                // `&:hovered` extends the parent's compound; `& .x` and
                // `& > .x` leave it as it is.
                let glued = if self.starts_part() && !self.ws_before() { self.compound()? } else { Vec::new() };
                (Lead::Amp, glued)
            }
            Tk::Gt => {
                let at = self.span();
                self.bump();
                match self.compound() {
                    Some(c) => (Lead::Child, c),
                    None => {
                        self.err(at, format!("expected a selector after `>`, found {}", describe(self.cur())));
                        self.skip_to_selector_end();
                        return None;
                    }
                }
            }
            _ => (Lead::Descendant, self.first_compound(span)?),
        };
        self.selector_from(span, first).map(|s| (lead, s))
    }

    fn selector_list(&mut self) -> Option<Vec<Selector>> {
        let mut sels = Vec::new();
        let mut ok = true;
        loop {
            match self.selector() {
                Some(s) => sels.push(s),
                None => ok = false,
            }
            if self.at(&Tk::Comma) {
                self.bump();
                continue;
            }
            break;
        }
        ok.then_some(sels)
    }

    fn starts_part(&self) -> bool {
        matches!(self.cur(), Tk::Hash(_) | Tk::Dot | Tk::Colon | Tk::Star | Tk::Ident(_))
    }

    fn raw_part(&mut self) -> Option<Part> {
        match self.cur().clone() {
            Tk::Hash(s) => {
                self.bump();
                Some(Part::Id(s))
            }
            Tk::Dot => {
                self.bump();
                match self.cur().clone() {
                    Tk::Ident(s) => {
                        self.bump();
                        Some(Part::Class(s))
                    }
                    _ => Some(Part::Class(String::new())),
                }
            }
            // A state, by name (M62/T62.7a); whether v1 has it is the
            // lowering's question, where the list of names is.
            Tk::Colon => {
                self.bump();
                match self.cur().clone() {
                    Tk::Ident(s) if !self.ws_before() => {
                        self.bump();
                        Some(Part::State(s))
                    }
                    _ => Some(Part::State(String::new())),
                }
            }
            Tk::Star => {
                self.bump();
                Some(Part::Any)
            }
            Tk::Ident(s) => {
                self.bump();
                Some(Part::Kind(s))
            }
            _ => None,
        }
    }

    /// One compound: simple parts with no whitespace between them, from
    /// the current token. `None` when none starts here.
    fn compound(&mut self) -> Option<Vec<Part>> {
        let mut parts = vec![self.raw_part()?];
        while self.starts_part() && !self.ws_before() {
            match self.raw_part() {
                Some(p) => parts.push(p),
                None => break,
            }
        }
        Some(parts)
    }

    /// The first compound of a top-level selector, or the error saying
    /// why none starts here.
    fn first_compound(&mut self, span: Span) -> Option<Vec<Part>> {
        if let Some(c) = self.compound() {
            return Some(c);
        }
        if self.at(&Tk::Amp) {
            self.err(
                span,
                "`&` at the top level: it stands for the selector of the rule it is nested in, and a top-level \
                 rule is nested in none -- write the selector out",
            );
            self.skip_to_selector_end();
            return None;
        }
        let msg = format!("expected a selector (`#id`, `.class`, a kind or `*`), found {}", describe(self.cur()));
        self.err(span, msg);
        None
    }

    /// One selector: compounds joined by combinators, `>` or whitespace
    /// (M62/T62.5, T62.6), each of which may carry states (T62.7a).
    fn selector(&mut self) -> Option<Selector> {
        let span = self.span();
        let first = self.first_compound(span)?;
        self.selector_from(span, first)
    }

    /// The rest of a selector whose first compound is `first` (empty for a
    /// bare `&`, M64/T64.2).
    fn selector_from(&mut self, span: Span, first: Vec<Part>) -> Option<Selector> {
        // Left to right: each compound, and the combinator after it.
        let mut written: Vec<(Vec<Part>, Option<Combinator>)> = vec![(first, None)];
        loop {
            let child = self.at(&Tk::Gt);
            if !(child || (self.ws_before() && (self.starts_part() || self.at(&Tk::Amp)))) {
                break;
            }
            let combinator = if child {
                let at = self.span();
                self.bump();
                if !(self.starts_part() || self.at(&Tk::Amp)) {
                    self.err(at, format!("expected a selector after `>`, found {}", describe(self.cur())));
                    self.skip_to_selector_end();
                    return None;
                }
                Combinator::Child
            } else {
                Combinator::Descendant
            };
            written.last_mut().expect("one compound at least").1 = Some(combinator);
            match self.compound() {
                Some(c) => written.push((c, None)),
                None if self.at(&Tk::Amp) => {
                    self.err(
                        self.span(),
                        "`&` stands only at the start of a nested selector, as in `&:hovered` or `& > .icon`",
                    );
                    self.skip_to_selector_end();
                    return None;
                }
                None => {
                    self.err(self.span(), format!("expected a selector, found {}", describe(self.cur())));
                    self.skip_to_selector_end();
                    return None;
                }
            }
        }
        if written.iter().any(|(c, _)| c.iter().any(|p| matches!(p, Part::State(s) if s.is_empty()))) {
            self.err(span, "expected a state name after `:`, as in `:hovered`");
            return None;
        }
        if written.iter().any(|(c, _)| c.iter().any(|p| matches!(p, Part::Class(c) if c.is_empty()))) {
            self.err(span, "expected a class name after `.`");
            return None;
        }
        // M97/T97.24 (R-k-core-style-lss-2): a bare `#` was `Id("")`, which
        // the core reads as "needs no id" -- every unnamed node -- so a live
        // sheet recoloured them all while `include_lss!` refused it with a
        // misleading message.
        if written.iter().any(|(c, _)| c.iter().any(|p| matches!(p, Part::Id(i) if i.is_empty()))) {
            self.err(span, "expected an id after `#`: a bare `#` names no node");
            return None;
        }
        let (parts, _) = written.pop().expect("one compound at least");
        let ancestors = written
            .into_iter()
            .rev()
            .map(|(parts, c)| Step { combinator: c.expect("a combinator follows every compound but the last"), parts })
            .collect();
        Some(Selector { parts, ancestors, span })
    }

    /// Consume the rest of a refused selector, to its `{` or `,`.
    fn skip_to_selector_end(&mut self) {
        while !matches!(self.cur(), Tk::LBrace | Tk::Comma | Tk::Eof) {
            self.bump();
        }
    }

    fn declaration(&mut self) -> Option<Declaration> {
        let span = self.span();
        let property = match self.cur().clone() {
            Tk::Ident(s) => {
                self.bump();
                s
            }
            other => {
                self.err(span, format!("expected a property name, found {}", describe(&other)));
                self.skip_statement();
                return None;
            }
        };
        if !self.at(&Tk::Colon) {
            let (s, found) = (self.span(), describe(self.cur()));
            self.err(s, format!("expected `:` after `{property}`, found {found}"));
            self.skip_statement();
            return None;
        }
        self.bump();
        let value_span = self.span();
        let value = self.value(&format!("`{property}`"), false);
        // M64/T64.5: `!important` ends the value. Anything else after the
        // `!` is refused by name, and the declaration with it.
        let mut important = false;
        let mut ok = true;
        if self.at(&Tk::Bang) {
            self.bump();
            match self.cur().clone() {
                Tk::Ident(i) if i == "important" => {
                    self.bump();
                    important = true;
                }
                other => {
                    let s = self.span();
                    self.err(s, format!("expected `important` after `!`, found {}", describe(&other)));
                    if matches!(other, Tk::Ident(_)) {
                        self.bump();
                    }
                    ok = false;
                }
            }
        }
        self.end_declaration();
        if !ok {
            return None;
        }
        Some(Declaration { property, value: value?, span, value_span, important })
    }

    /// A declaration ends in `;`, or at the `}` that closes its rule.
    fn end_declaration(&mut self) {
        match self.cur() {
            Tk::Semi => {
                self.bump();
            }
            Tk::RBrace | Tk::Eof => {}
            _ => {
                let (s, found) = (self.span(), describe(self.cur()));
                self.err(s, format!("expected `;`, found {found}"));
                while !matches!(self.cur(), Tk::Semi | Tk::RBrace | Tk::Eof) {
                    self.bump();
                }
                if self.at(&Tk::Semi) {
                    self.bump();
                }
            }
        }
    }

    /// A value: a run of atoms up to `;`, `}`, `!` or `)`.
    ///
    /// **Inside a function's parentheses** (`in_args`) a `,` ends one
    /// argument rather than being refused — M62/T62.2, for the colour
    /// functions' two CSS forms, `rgba(0, 0, 255, 50%)` and
    /// `rgb(0 0 255 / 50%)`. Anywhere else a `,` is still refused: a
    /// property's list is separated by spaces. A `/` is an atom of its own,
    /// kept as the keyword `/`, inside a function (M62/T62.2) and, since
    /// M63/T63.1, outside one too, for `aspect-ratio: 16 / 9`.
    fn value(&mut self, of: &str, in_args: bool) -> Option<Value> {
        let span = self.span();
        let mut atoms = Vec::new();
        let mut ok = true;
        loop {
            if matches!(self.cur(), Tk::Semi | Tk::RBrace | Tk::Bang | Tk::RParen | Tk::Eof) {
                break;
            }
            if in_args && self.at(&Tk::Comma) {
                break;
            }
            // And outside a function since M63/T63.1, for `aspect-ratio:
            // 16 / 9`; a property that takes no `/` refuses the keyword.
            if self.at(&Tk::Other('/')) {
                self.bump();
                atoms.push(Value::Keyword("/".into()));
                continue;
            }
            if self.at(&Tk::Comma) {
                let s = self.span();
                self.err(s, format!("`,` in the value of {of}: a list is separated by spaces"));
                self.bump();
                ok = false;
                continue;
            }
            match self.atom() {
                Some(Some(a)) => atoms.push(a),
                Some(None) => ok = false,
                None => {
                    let (s, found) = (self.span(), describe(self.cur()));
                    self.err(s, format!("unexpected {found} in the value of {of}"));
                    self.bump();
                    ok = false;
                }
            }
        }
        if atoms.is_empty() {
            if ok {
                self.err(span, format!("expected a value for {of}"));
            }
            return None;
        }
        if !ok {
            return None;
        }
        Some(if atoms.len() == 1 { atoms.pop().expect("one atom") } else { Value::List(atoms) })
    }

    /// One atom. `None`: nothing here is an atom. `Some(None)`: there was
    /// one, and it was refused (already reported).
    fn atom(&mut self) -> Option<Option<Value>> {
        let span = self.span();
        Some(match self.cur().clone() {
            Tk::Num(n, u) => {
                self.bump();
                Some(Value::Number(n, u))
            }
            Tk::NumBadUnit(n, unit) => {
                self.bump();
                self.err(
                    span,
                    format!("unknown unit in `{n}{unit}`: v1 takes `px`, `ms`, `s`, `deg`, `turn`, `%` or a bare number"),
                );
                None
            }
            Tk::Hash(h) => {
                self.bump();
                match hex_colour(&h) {
                    Some(c) => Some(Value::Color(c)),
                    None => {
                        self.err(span, format!("invalid colour `#{h}`: v1 takes `#rrggbb` or `#rrggbbaa`"));
                        None
                    }
                }
            }
            Tk::Var(v) => {
                self.bump();
                Some(Value::Var(v))
            }
            Tk::Str(s) => {
                self.bump();
                Some(Value::Str(s))
            }
            // M64/T64.3: `calc(..)` has a grammar of its own.
            Tk::Ident(name) if name == "calc" && matches!(self.toks.get(self.pos + 1), Some(t) if t.kind == Tk::LParen && !t.ws_before) => {
                self.bump();
                self.bump();
                self.calc_operands = 0;
                let c = self.calc_sum(0);
                if c.is_none() {
                    self.skip_to_close_paren();
                }
                if self.at(&Tk::RParen) {
                    self.bump();
                } else if c.is_some() {
                    let (s, found) = (self.span(), describe(self.cur()));
                    self.err(s, format!("expected an operator or `)` in `calc(..)`, found {found}"));
                    self.skip_to_close_paren();
                    if self.at(&Tk::RParen) {
                        self.bump();
                    }
                    return Some(None);
                }
                c.map(|c| Value::Calc(Box::new(c)))
            }
            Tk::Ident(name) => {
                self.bump();
                if self.at(&Tk::LParen) && !self.ws_before() {
                    let open = self.span();
                    self.bump();
                    // **Bounded, as `calc()` is** (M95/T95.6, R-i-style-2):
                    // the arguments below are parsed by `value()` again.
                    if self.fn_depth >= MAX_FN_DEPTH {
                        self.err(open, format!("a function's arguments nest at most {MAX_FN_DEPTH} deep"));
                        self.skip_to_close_paren();
                        if self.at(&Tk::RParen) {
                            self.bump();
                        }
                        return Some(None);
                    }
                    self.fn_depth += 1;
                    let args = self.fn_args(&name);
                    self.fn_depth -= 1;
                    return Some(args.map(|args| Value::Function(name, args)));
                }
                Some(Value::Keyword(name))
            }
            _ => return None,
        })
    }

    /// A function's arguments, after its `(`, through its `)`; `None` when
    /// any is refused (each error already pushed).
    fn fn_args(&mut self, name: &str) -> Option<Vec<Value>> {
        let mut args = Vec::new();
        let mut ok = true;
        // The loop stops wherever `value()` does, `!` included:
        // `value()` stops on `!` without consuming it, and a loop
        // that did not would ask it again forever, pushing an
        // error each time until memory ran out (M91/T91.4,
        // R-lss-1). The `!` is then refused by `declaration`.
        while !matches!(self.cur(), Tk::RParen | Tk::Semi | Tk::RBrace | Tk::Bang | Tk::Eof) {
            let before = self.pos;
            match self.value(&format!("`{name}(..)`"), true) {
                Some(v) => args.push(v),
                None => ok = false,
            }
            if self.at(&Tk::Comma) {
                self.bump();
            }
            // Whatever else `value()` may stop on, every turn
            // advances: the same guard the rule and sheet loops
            // carry.
            if self.pos == before {
                let (s, found) = (self.span(), describe(self.cur()));
                self.err(s, format!("unexpected {found} in the arguments of `{name}(`"));
                self.bump();
                ok = false;
            }
        }
        if self.at(&Tk::RParen) {
            self.bump();
        } else {
            let s = self.span();
            self.err(s, format!("expected `)` to close `{name}(`"));
            return None;
        }
        ok.then_some(args)
    }
}

impl Parser {
    /// `calc(..)`'s sum: products joined by `+` and `-` — M64/T64.3. A
    /// product binds tighter, which is CSS's precedence. `depth` counts
    /// open parentheses, bounded by [`MAX_CALC_DEPTH`] so a hostile file
    /// cannot run the recursion out of stack.
    fn calc_sum(&mut self, depth: usize) -> Option<Calc> {
        let mut left = self.calc_product(depth)?;
        loop {
            let op = match self.cur() {
                Tk::Other('+') => Op::Add,
                Tk::Other('-') => Op::Sub,
                _ => return Some(left),
            };
            self.bump();
            let right = self.calc_product(depth)?;
            left = Calc::Bin(op, Box::new(left), Box::new(right));
        }
    }

    /// `calc(..)`'s product: terms joined by `*` and `/`.
    fn calc_product(&mut self, depth: usize) -> Option<Calc> {
        let mut left = self.calc_term(depth)?;
        loop {
            let op = match self.cur() {
                Tk::Star => Op::Mul,
                Tk::Other('/') => Op::Div,
                _ => return Some(left),
            };
            self.bump();
            let right = self.calc_term(depth)?;
            left = Calc::Bin(op, Box::new(left), Box::new(right));
        }
    }

    /// One operand: a number, a `$token`, or a parenthesised sum (written
    /// `( .. )` or, as CSS allows, `calc( .. )`).
    fn calc_term(&mut self, depth: usize) -> Option<Calc> {
        let span = self.span();
        if matches!(self.cur(), Tk::Num(..) | Tk::Var(_)) {
            self.calc_operands += 1;
            if self.calc_operands > MAX_CALC_OPERANDS {
                self.err(
                    span,
                    format!("`calc(..)` takes at most {MAX_CALC_OPERANDS} operands: compute the rest in a `$token`"),
                );
                return None;
            }
        }
        match self.cur().clone() {
            Tk::Num(n, u) => {
                self.bump();
                Some(Calc::Num(n, u))
            }
            Tk::Var(v) => {
                self.bump();
                Some(Calc::Var(v))
            }
            Tk::LParen | Tk::Ident(_) if depth >= MAX_CALC_DEPTH => {
                self.err(span, format!("`calc(..)` nests parentheses at most {MAX_CALC_DEPTH} deep"));
                None
            }
            Tk::Ident(k) if k == "calc" && matches!(self.toks.get(self.pos + 1), Some(t) if t.kind == Tk::LParen) => {
                self.bump();
                self.calc_group(depth)
            }
            Tk::LParen => self.calc_group(depth),
            Tk::NumBadUnit(n, unit) => {
                self.bump();
                self.err(span, format!("unknown unit in `{n}{unit}`: v1 takes `px`, `ms`, `s`, `deg`, `turn`, `%` or a bare number"));
                None
            }
            other => {
                self.err(
                    span,
                    format!(
                        "expected a number or a `$token` in `calc(..)`, found {}: it computes with numbers, `px`, \
                         `ms`, `s`, `deg`, `turn` and `$tokens`, joined by `+`, `-`, `*` and `/`",
                        describe(&other)
                    ),
                );
                None
            }
        }
    }

    /// `( sum )`, from the `(`.
    fn calc_group(&mut self, depth: usize) -> Option<Calc> {
        self.bump(); // (
        let inner = self.calc_sum(depth + 1)?;
        if self.at(&Tk::RParen) {
            self.bump();
            Some(inner)
        } else {
            let (s, found) = (self.span(), describe(self.cur()));
            self.err(s, format!("expected an operator or `)` in `calc(..)`, found {found}"));
            None
        }
    }

    /// After a refused `calc(..)`: to the `)` that closes it, balanced,
    /// without passing the end of the declaration.
    fn skip_to_close_paren(&mut self) {
        let mut depth = 0usize;
        loop {
            match self.cur() {
                Tk::LParen => depth += 1,
                Tk::RParen if depth == 0 => return,
                Tk::RParen => depth -= 1,
                Tk::Semi | Tk::RBrace | Tk::LBrace | Tk::Eof => return,
                _ => {}
            }
            self.bump();
        }
    }
}

/// How deep `calc(..)`'s parentheses may nest (M64/T64.3): each level is a
/// recursion of the parser.
pub const MAX_CALC_DEPTH: usize = 16;

/// How deep a function's arguments may nest, `f(g(h(..)))` — M95/T95.6
/// (R-i-style-2): each level is a recursion of the parser, and the lowering
/// walks the same depth again. `calc()`'s bound was written for a hostile
/// file running the recursion out of stack, and a function's arguments
/// were the same recursion one production away, unbounded: about 5,000
/// nested `f(` aborted the process, which neither M36's screen nor
/// `include_lss!` can report. Sixteen is the deepest a real value comes
/// near times eight (`linear-gradient(.., rgb(..))` is two).
pub const MAX_FN_DEPTH: usize = 16;

/// The most operands one `calc(..)` may have, nested groups and `calc`s
/// included (M64/T64.3). The parser builds a sum or a product as a
/// left-nested tree, so a flat `calc(1px + 1px + …)` is a tree as deep as
/// its operand count, and the lowering's evaluation and the tree's `Drop`
/// recurse that deep: 100,000 operands overflowed the stack, in a live
/// window's reader and inside `include_lss!` alike, which
/// [`MAX_CALC_DEPTH`] never saw. With this bound a `calc` is at most 64
/// leaves and 63 operators, however it is written.
pub const MAX_CALC_OPERANDS: usize = 64;

/// `#rrggbb` or `#rrggbbaa` as RGBA.
fn hex_colour(h: &str) -> Option<[u8; 4]> {
    if !(h.len() == 6 || h.len() == 8) || !h.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    let byte = |i: usize| u8::from_str_radix(&h[i..i + 2], 16).ok();
    Some([byte(0)?, byte(2)?, byte(4)?, if h.len() == 8 { byte(6)? } else { 0xff }])
}

/// A token as it was written, for a message quoting source.
fn token_text(t: &Tk) -> String {
    match t {
        Tk::Ident(s) => s.clone(),
        Tk::At(s) => format!("@{s}"),
        Tk::Hash(s) => format!("#{s}"),
        Tk::Var(s) => format!("${s}"),
        Tk::Str(s) => format!("\"{s}\""),
        Tk::Num(n, u) => format!("{n}{}", u.suffix()),
        Tk::NumBadUnit(n, u) => format!("{n}{u}"),
        Tk::Dot => ".".into(),
        Tk::Colon => ":".into(),
        Tk::Semi => ";".into(),
        Tk::Comma => ",".into(),
        Tk::LBrace => "{".into(),
        Tk::RBrace => "}".into(),
        Tk::LParen => "(".into(),
        Tk::RParen => ")".into(),
        Tk::Gt => ">".into(),
        Tk::Amp => "&".into(),
        Tk::Bang => "!".into(),
        Tk::Star => "*".into(),
        Tk::Other(c) => c.to_string(),
        Tk::UnclosedComment => "/*".into(),
        Tk::Eof => String::new(),
    }
}

/// A token for "found X" in a message.
fn describe(t: &Tk) -> String {
    match t {
        Tk::Eof => "the end of the file".into(),
        other => format!("`{}`", token_text(other)),
    }
}

impl core::fmt::Display for Stylesheet {
    /// The sheet as canonical `.lss` — what the round-trip test parses
    /// back.
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        fn rule(f: &mut core::fmt::Formatter<'_>, r: &Rule, indent: &str) -> core::fmt::Result {
            let sels: Vec<String> = r.selectors.iter().map(|s| s.to_string()).collect();
            writeln!(f, "{indent}{} {{", sels.join(", "))?;
            for d in &r.declarations {
                let bang = if d.important { " !important" } else { "" };
                writeln!(f, "{indent}    {}: {}{bang};", d.property, d.value)?;
            }
            writeln!(f, "{indent}}}")
        }
        fn media(f: &mut core::fmt::Formatter<'_>, m: &MediaBlock, indent: &str) -> core::fmt::Result {
            let qs: Vec<String> = m
                .queries
                .iter()
                .map(|q| {
                    let cs: Vec<String> = q
                        .conds
                        .iter()
                        .map(|c| match &c.value {
                            MediaValue::Number(n, u) => format!("({}: {n}{u})", c.feature),
                            MediaValue::Word(w) => format!("({}: {w})", c.feature),
                        })
                        .collect();
                    cs.join(" and ")
                })
                .collect();
            writeln!(f, "{indent}@media {} {{", qs.join(", "))?;
            let inner = format!("{indent}    ");
            for r in &m.rules {
                rule(f, r, &inner)?;
            }
            writeln!(f, "{indent}}}")
        }
        for item in &self.items {
            match item {
                Item::Rule(r) => rule(f, r, "")?,
                Item::Tokens(bs) => {
                    writeln!(f, "@tokens {{")?;
                    for b in bs {
                        writeln!(f, "    {}: {};", b.name, b.value)?;
                    }
                    writeln!(f, "}}")?;
                }
                Item::Sheet(s) => {
                    writeln!(f, "@sheet {} {{", s.name)?;
                    for r in &s.rules {
                        rule(f, r, "    ")?;
                    }
                    for m in &s.media {
                        media(f, m, "    ")?;
                    }
                    writeln!(f, "}}")?;
                }
                Item::Media(m) => media(f, m, "")?,
                Item::Fills(b) => {
                    writeln!(f, "@fills {{")?;
                    for e in &b.entries {
                        writeln!(f, "    {}: {};", e.name, e.value)?;
                    }
                    writeln!(f, "}}")?;
                }
                Item::Theme(t) => {
                    match &t.extends {
                        Some((base, _)) => writeln!(f, "@theme {} extends {base} {{", t.name)?,
                        None => writeln!(f, "@theme {} {{", t.name)?,
                    }
                    for b in &t.roles {
                        writeln!(f, "    {}: {};", b.name, b.value)?;
                    }
                    writeln!(f, "}}")?;
                }
            }
        }
        Ok(())
    }
}
