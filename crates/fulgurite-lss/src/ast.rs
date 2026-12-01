//! The `.lss` syntax tree — v1's grammar (`docs/plan-lss.md` §2.1).
//!
//! Adopted from Lumen's `lumen-style` (`ast.rs`) and trimmed to what the
//! cascade here can apply: a rule has a list of selectors, each a
//! compound of simple parts (M62/T62.5), and no nested rules -- the parser
//! desugars those into the rules they stand for (M64/T64.2); the only
//! at-rules are `@tokens`, `@sheet` and `@theme`.
//! Everything Lumen's grammar adds beyond that is refused by the parser
//! with a message, not represented here.

/// A source position, 1-based — the `line:col` of every error.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct Span {
    pub line: u32,
    pub col: u32,
}

/// A parsed stylesheet: top-level items in source order.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Stylesheet {
    pub items: Vec<Item>,
}

/// A top-level item.
#[derive(Clone, Debug, PartialEq)]
pub enum Item {
    /// A style rule.
    Rule(Rule),
    /// `@tokens { name: value; … }` — compile-time constants, used as
    /// `$name`.
    Tokens(Vec<Binding>),
    /// `@sheet name { rules }` — a named block of rules, chosen by name
    /// (`include_lss!(Tree, "f.lss", name)`). Not CSS: it stands in for
    /// the run-time classes this framework does not have (§2.1).
    Sheet(SheetBlock),
    /// `@theme name { role: colour; … }` — M62/T62.3: palette roles, over
    /// the core palette of the same name (`light`, `dark`,
    /// `high-contrast`); or `@theme name extends base { … }`, a name of
    /// the program's own over a core palette or a theme defined above it
    /// (2026-11-23, `docs/plan-lss-selectors.md` T62.3).
    Theme(ThemeBlock),
}

/// `@theme name [extends base] { … }`: one binding per role it sets.
#[derive(Clone, Debug, PartialEq)]
pub struct ThemeBlock {
    pub name: String,
    /// The theme named after `extends`, and where that name is written.
    /// Whether it may be there, and what it names, is the lowering's.
    pub extends: Option<(String, Span)>,
    pub roles: Vec<Binding>,
    pub span: Span,
}

/// `@sheet name { … }`.
#[derive(Clone, Debug, PartialEq)]
pub struct SheetBlock {
    pub name: String,
    pub rules: Vec<Rule>,
    pub span: Span,
}

/// `name: value;` inside `@tokens`.
#[derive(Clone, Debug, PartialEq)]
pub struct Binding {
    pub name: String,
    pub value: Value,
    pub span: Span,
}

/// `selector, selector { declarations }`. A comma list is several rules
/// with one patch.
#[derive(Clone, Debug, PartialEq)]
pub struct Rule {
    pub selectors: Vec<Selector>,
    pub declarations: Vec<Declaration>,
}

/// One selector and where it starts. `parts` is the **subject**, a
/// compound: the parts written with nothing between them (`#card.wide`,
/// `button.primary`), all of which must hold on one node — M62/T62.5. One
/// part is a simple selector. `ancestors` are the compounds to its left,
/// **nearest first**, each with the combinator written to its right —
/// M62/T62.6: `.x > .y .z` is the subject `.z`, then `.y` (descendant),
/// then `.x` (child).
#[derive(Clone, Debug, PartialEq)]
pub struct Selector {
    pub parts: Vec<Part>,
    pub ancestors: Vec<Step>,
    pub span: Span,
}

/// One compound to the left of a selector's subject.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Step {
    pub combinator: Combinator,
    pub parts: Vec<Part>,
}

/// `>` or whitespace.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Combinator {
    /// `a > b`: the parent.
    Child,
    /// `a b`: any ancestor.
    Descendant,
}

/// A compound as written.
pub fn compound(parts: &[Part]) -> String {
    parts.iter().map(|p| p.to_string()).collect()
}

impl core::fmt::Display for Selector {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        for s in self.ancestors.iter().rev() {
            f.write_str(&compound(&s.parts))?;
            f.write_str(match s.combinator {
                Combinator::Child => " > ",
                Combinator::Descendant => " ",
            })?;
        }
        f.write_str(&compound(&self.parts))
    }
}

/// The simple selectors the cascade matches on — `fulgurite::Simple`'s
/// variants.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Part {
    /// `#id`.
    Id(String),
    /// `.class`.
    Class(String),
    /// A bare word: a widget kind, spelled as `Node::kind_name` reports
    /// it (lowercase leaves, struct idents for containers).
    Kind(String),
    /// `*`.
    Any,
    /// `:name` — a state (M62/T62.7a), by its name as written; the
    /// lowering says whether v1 has it (`lower::STATES`).
    State(String),
}

impl core::fmt::Display for Part {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Part::Id(s) => write!(f, "#{s}"),
            Part::Class(s) => write!(f, ".{s}"),
            Part::Kind(s) => f.write_str(s),
            Part::Any => f.write_str("*"),
            Part::State(s) => write!(f, ":{s}"),
        }
    }
}

/// `property: value;`.
#[derive(Clone, Debug, PartialEq)]
pub struct Declaration {
    pub property: String,
    pub value: Value,
    /// Where the property name starts.
    pub span: Span,
    /// Where the value starts.
    pub value_span: Span,
}

/// A parsed value: one atom, or a space-separated list of them.
#[derive(Clone, Debug, PartialEq)]
pub enum Value {
    /// A number, **as written**, and its unit. The text is kept so a
    /// lowering can parse it straight to `f32`: through `f64` first, a
    /// decimal can round twice and land one ulp from the literal a person
    /// would have typed — which K1's byte comparison would see.
    Number(String, Unit),
    /// `#rrggbb` or `#rrggbbaa`.
    Color([u8; 4]),
    /// A bare word (`center`, `fill`, `true`).
    Keyword(String),
    /// A `$token` reference.
    Var(String),
    /// `name(args…)` — `fixed(12px)`, `fill(2)`.
    Function(String, Vec<Value>),
    /// A space-separated list: `padding: 4px 8px`.
    List(Vec<Value>),
    /// A double-quoted string. No property takes one; kept so the error
    /// can say so rather than calling it a syntax error.
    Str(String),
}

/// A number's unit.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unit {
    /// Unitless.
    None,
    /// Logical pixels.
    Px,
    /// Percent — a colour function's channel, and `opacity` (M63/T63.4);
    /// lexed everywhere so any other property's error can name it.
    Percent,
    /// Milliseconds — M86/T86.1, for `transition-duration: 150ms`.
    Ms,
}

impl core::fmt::Display for Value {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Value::Number(n, Unit::None) => f.write_str(n),
            Value::Number(n, Unit::Px) => write!(f, "{n}px"),
            Value::Number(n, Unit::Percent) => write!(f, "{n}%"),
            Value::Number(n, Unit::Ms) => write!(f, "{n}ms"),
            Value::Color([r, g, b, a]) => write!(f, "#{r:02x}{g:02x}{b:02x}{a:02x}"),
            Value::Keyword(k) => f.write_str(k),
            Value::Var(v) => write!(f, "${v}"),
            Value::Str(s) => write!(f, "\"{s}\""),
            Value::Function(name, args) => {
                write!(f, "{name}(")?;
                for (i, a) in args.iter().enumerate() {
                    if i > 0 {
                        f.write_str(", ")?;
                    }
                    write!(f, "{a}")?;
                }
                f.write_str(")")
            }
            Value::List(items) => {
                for (i, a) in items.iter().enumerate() {
                    if i > 0 {
                        f.write_str(" ")?;
                    }
                    write!(f, "{a}")?;
                }
                Ok(())
            }
        }
    }
}
