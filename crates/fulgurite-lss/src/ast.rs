//! The `.lss` syntax tree — v1's grammar (`docs/plan-lss.md` §2.1).
//!
//! Adopted from Lumen's `lumen-style` (`ast.rs`) and trimmed to what the
//! cascade here can apply: a rule has a list of selectors, each a
//! compound of simple parts (M62/T62.5), and no nested rules -- the parser
//! desugars those into the rules they stand for (M64/T64.2); the only
//! at-rules are `@tokens`, `@sheet`, `@theme`, `@fills` and `@media`
//! (M64/T64.7).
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
    /// (`include_lss!(Tree, "f.lss", name)`). Not CSS: it stood in for
    /// run-time classes (§2.1) until M64/T64.8 built them; it stays the
    /// tool when much more than a class changes.
    Sheet(SheetBlock),
    /// `@theme name { role: colour; … }` — M62/T62.3: palette roles, over
    /// the core palette of the same name (`light`, `dark`,
    /// `high-contrast`); or `@theme name extends base { … }`, a name of
    /// the program's own over a core palette or a theme defined above it
    /// (2026-11-23, `docs/plan-lss-selectors.md` T62.3).
    Theme(ThemeBlock),
    /// `@fills { name: linear-gradient(..); … }` — M64/T64.4: the
    /// program's fill table, each entry named, in order. A node selects an
    /// entry with `background-fill: name`.
    Fills(FillsBlock),
    /// `@media (min-width: 600px) and (prefers-color-scheme: dark) { … }`
    /// — M64/T64.7: rules a host adds while its window matches the query.
    Media(MediaBlock),
}

/// `@media query, query { rules }`: any query may match (CSS's comma).
#[derive(Clone, Debug, PartialEq)]
pub struct MediaBlock {
    pub queries: Vec<MediaQuery>,
    pub rules: Vec<Rule>,
    pub span: Span,
}

/// One query: conditions joined by `and`, as written. What each feature
/// means, and whether v1 has it, is the lowering's.
#[derive(Clone, Debug, PartialEq)]
pub struct MediaQuery {
    pub conds: Vec<MediaCond>,
    pub span: Span,
}

/// `(feature: value)`.
#[derive(Clone, Debug, PartialEq)]
pub struct MediaCond {
    pub feature: String,
    /// The value's number and its unit as written (`600` and `px`, `2` and
    /// `dppx`), or a word (`dark`) with an empty unit and `word` set.
    pub value: MediaValue,
    pub span: Span,
    /// Where the value starts.
    pub value_span: Span,
}

/// A media feature's value: one token.
#[derive(Clone, Debug, PartialEq)]
pub enum MediaValue {
    /// A number as written, and its unit as written (`px`, `dppx`, `x`, or
    /// none).
    Number(String, String),
    /// A bare word.
    Word(String),
}

/// `@fills { … }`: one binding per entry, in table order.
#[derive(Clone, Debug, PartialEq)]
pub struct FillsBlock {
    pub entries: Vec<Binding>,
    pub span: Span,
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
    /// The block's own `@media` blocks — M64/T64.7: composed with this
    /// sheet's rules when the sheet is the one chosen.
    pub media: Vec<MediaBlock>,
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
    /// `!important` after the value — M64/T64.5: the lowering splits the
    /// declaration off its rule into a rule of its own in the important
    /// tier (`fulgurite::style::Complex::important`).
    pub important: bool,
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
    /// `calc(..)` — M64/T64.3: an expression the lowering evaluates, after
    /// substituting its `$tokens`, to the one number it stands for.
    Calc(Box<Calc>),
}

/// A `calc(..)` expression, as written: CSS's precedence is in its shape
/// (a product binds tighter than a sum), and parentheses leave none.
#[derive(Clone, Debug, PartialEq)]
pub enum Calc {
    /// A number and its unit, as written.
    Num(String, Unit),
    /// A `$token`.
    Var(String),
    /// Two operands and the operator between them.
    Bin(Op, Box<Calc>, Box<Calc>),
}

/// `calc(..)`'s four operators.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Op {
    Add,
    Sub,
    Mul,
    Div,
}

impl Op {
    /// As written.
    pub fn symbol(self) -> &'static str {
        match self {
            Op::Add => "+",
            Op::Sub => "-",
            Op::Mul => "*",
            Op::Div => "/",
        }
    }
}

impl core::fmt::Display for Calc {
    /// The expression with every operand that is itself an operation in
    /// parentheses, which parses back to the same tree.
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Calc::Num(n, u) => write!(f, "{n}{}", u.suffix()),
            Calc::Var(v) => write!(f, "${v}"),
            Calc::Bin(op, l, r) => {
                let side = |f: &mut core::fmt::Formatter<'_>, c: &Calc| match c {
                    Calc::Bin(..) => write!(f, "({c})"),
                    _ => write!(f, "{c}"),
                };
                side(f, l)?;
                write!(f, " {} ", op.symbol())?;
                side(f, r)
            }
        }
    }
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
    /// Seconds — M64/T64.3: `0.15s` is `150ms` wherever a duration is
    /// taken.
    S,
    /// Degrees — M64/T64.3, for a gradient's angle (T64.4).
    Deg,
    /// Turns — M64/T64.3: `0.25turn` is `90deg`.
    Turn,
}

impl Unit {
    /// The unit as written after a number.
    pub fn suffix(self) -> &'static str {
        match self {
            Unit::None => "",
            Unit::Px => "px",
            Unit::Percent => "%",
            Unit::Ms => "ms",
            Unit::S => "s",
            Unit::Deg => "deg",
            Unit::Turn => "turn",
        }
    }
}

impl core::fmt::Display for Value {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Value::Number(n, u) => write!(f, "{n}{}", u.suffix()),
            Value::Calc(c) => write!(f, "calc({c})"),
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
