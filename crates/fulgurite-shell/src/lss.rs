//! **Reading a `.lss` sheet at run time** — M61/T61.5
//! (`docs/plan-lss.md` §2.4).
//!
//! The same parser and lowering `include_lss!` runs at build time
//! (`fulgurite_lss::compile`), turned into [`Rule`](fulgurite::style::Rule) *values* here
//! instead of `const` tokens — two independent lowerings of one IR, held
//! to each other by T61.5's parity gate (every `.lss` in the repository,
//! `include_lss!` and [`load`](crate::lss::load) equal; `scripts/check_lss_coverage.sh`
//! refuses a `.lss` with no such test).
//!
//! It is what lets a colour change reach a running window without a
//! rebuild: `Program::live_lss` reads the program's file, and again when
//! its modification time or length changes, or its bytes do in the same
//! timestamp tick (M100/T100.21; `MtimeKey`'s doc in `program.rs`). **The window calls that in debug and
//! `reload` builds only**; a release build without `reload` never names
//! anything here, and the linker drops it (kill rule K3: no
//! `fulgurite_lss` symbol, `scripts/check_lss_release.sh`). The gate is
//! the window crate's and not a `cfg` in this module, because the
//! workspace's dev profile builds this crate without debug assertions —
//! see `Program::live_lss`.
//!
//! **Selectors are interned and leaked.** A `Rule`'s selector is a
//! `&'static str`, and a sheet read at run time has no `'static` text to
//! point into. Each distinct id, class and kind is leaked once and reused
//! (`intern`), so what a session leaks is bounded by the distinct names
//! it ever styled — not by how many times the file was saved. A compound
//! or a combinator (M62/T62.5, T62.6) needs `'static` slices of parts and
//! steps and a `'static` `Complex` too; each distinct selector is leaked
//! once the same way (`intern_complex`), so the bound is the distinct
//! selectors, not the saves. Recorded, not hidden (§2.4).

use std::collections::HashSet;
use std::path::Path;
use std::sync::{Mutex, OnceLock};

use fulgurite::display::Color;
use fulgurite::style::{self, Align, Complex, Cursor, Edges, Length, Patch, Role, Rule, Selector, Simple, Step, TextAlign, TextOverflow};
use fulgurite_lss::ast::{Combinator, Part};
use fulgurite_lss::lower::{self, Val};

/// Why a sheet could not be read: every error, as `file:line:col: message`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LssError {
    /// bound: one sheet read's errors, handed to the caller; no frame keeps it.
    pub messages: Vec<String>,
}

impl core::fmt::Display for LssError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str(&self.messages.join("\n"))
    }
}

impl std::error::Error for LssError {}

/// Read and lower the sheet at `path`: its top-level rules, then those of
/// `@sheet block` when one is named — what `include_lss!(Tree, path,
/// block)` emits, as values.
///
/// **No tree checks.** `include_lss!` asserts every `#id` and `.class`
/// against the tree at compile time; a sheet read here was checked when
/// the build that ships it compiled, and between builds `W1010` reports
/// what matches nothing.
pub fn load(path: impl AsRef<Path>, block: Option<&str>) -> Result<Vec<Rule>, LssError> {
    let path = path.as_ref();
    let name = path.display().to_string();
    let src = std::fs::read_to_string(path)
        .map_err(|e| LssError { messages: vec![format!("{name}: cannot read: {e}")] })?;
    load_str(&name, &src, block)
}

/// **What a window hands a session to make it live** — M91/T91.43
/// (R-shell-session-3): [`read`], as a `fn` pointer.
///
/// A pointer and not a flag, because the reader must stay unlinked in a
/// release window without `reload` (kill rule K3,
/// `scripts/check_lss_release.sh`). A second window's session is built
/// behind `OpenProgram`'s vtable, so a `bool` there would compile the
/// reader into every such build whatever it said; a `None` names nothing.
/// The window passes `Some(READER)` in the builds where it reads the
/// primary's file live, and `None` otherwise.
///
/// **Three readers, since M102/T102.4**: a live window re-reads the
/// file's rules, and, for a program that said its `@media` blocks
/// ([`Program::media_lss`](crate::program::Program::media_lss)) or its
/// `@fills` table ([`Program::fills_lss`](crate::program::Program::fills_lss))
/// came from the same file, those too. Before, an edit inside `@media` or
/// `@fills` needed a rebuild.
#[derive(Clone, Copy)]
pub struct Reader {
    /// The file's top-level rules, then `@sheet block`'s: [`read`].
    pub rules: fn(&str, Option<&str>) -> Result<Vec<Rule>, LssError>,
    /// The file's `@media` blocks, made `'static`: [`read_media`].
    pub media: fn(&str, Option<&str>) -> Result<&'static [style::Media], LssError>,
    /// The file's `@fills` table: [`read_fills`].
    pub fills: fn(&str) -> Result<Vec<style::Fill>, LssError>,
}

/// The readers a live window hands over: [`read`], [`read_media`] and
/// [`read_fills`].
pub const READER: Reader = Reader { rules: read, media: read_media, fills: read_fills };

/// [`load`] with a `&str` path: the rules a live session reads.
pub fn read(path: &str, block: Option<&str>) -> Result<Vec<Rule>, LssError> {
    load(path, block)
}

/// [`load_fills`] with a `&str` path: the fill table a live session reads.
pub fn read_fills(path: &str) -> Result<Vec<style::Fill>, LssError> {
    load_fills(path)
}

/// The file's `@media` blocks (the top level's, then `@sheet block`'s), as
/// the `'static` blocks a host keeps — M102/T102.4.
///
/// **Leaked, once per distinct content.** A host holds `&'static [Media]`
/// because `include_lss_media!`'s blocks are `const`s; a read at run time
/// has nothing `'static` to point into. Equal blocks read again are the
/// same leak, so a session leaks one copy per distinct version of the
/// file's media blocks it ever read, not per save. Recorded, as the
/// selectors' interning is (this module's note).
pub fn read_media(path: &str, block: Option<&str>) -> Result<&'static [style::Media], LssError> {
    let src = std::fs::read_to_string(path)
        .map_err(|e| LssError { messages: vec![format!("{path}: cannot read: {e}")] })?;
    Ok(intern_media(load_media_str(path, &src, block)?))
}

/// One read's blocks and the `'static` copy made of them.
type MediaLeak = (Vec<MediaBlock>, &'static [style::Media]);

/// The leak [`read_media`] reuses for equal blocks.
fn intern_media(blocks: Vec<MediaBlock>) -> &'static [style::Media] {
    // bound: one entry per distinct media content a session read (read_media's note)
    static SEEN: OnceLock<Mutex<Vec<MediaLeak>>> = OnceLock::new();
    let mut seen = SEEN.get_or_init(|| Mutex::new(Vec::new())).lock().unwrap_or_else(|p| p.into_inner());
    if let Some((_, leaked)) = seen.iter().find(|(b, _)| *b == blocks) {
        return leaked;
    }
    let leaked: &'static [style::Media] = Box::leak(
        blocks
            .iter()
            .map(|b| style::Media::new(Box::leak(b.any.clone().into_boxed_slice()), Box::leak(b.rules.clone().into_boxed_slice())))
            .collect::<Vec<_>>()
            .into_boxed_slice(),
    );
    seen.push((blocks, leaked));
    leaked
}

/// [`load`], from text already in hand. `file` is only for the messages.
pub fn load_str(file: &str, src: &str, block: Option<&str>) -> Result<Vec<Rule>, LssError> {
    let sheet = fulgurite_lss::compile(src)
        .map_err(|errors| LssError { messages: errors.iter().map(|e| e.at(file)).collect() })?;
    let rules = sheet.select(block).map_err(|m| LssError { messages: vec![format!("{file}: {m}")] })?;
    rules.into_iter().map(|r| rule(file, r)).collect::<Result<_, _>>().map_err(|m| LssError { messages: vec![m] })
}

/// The file's `@theme name` block as a [`Palette`](fulgurite::style::Palette)
/// — M62/T62.3: what `include_lss_theme!(path, name)` emits, as a value.
/// The core palette the theme starts from (its own name's, or its
/// `extends` chain's) with every role up the chain laid over it, farthest
/// first, in order. A name the file does not define is an error naming
/// the themes it does. The whole file is lowered, so a mistake anywhere in
/// it is an error here too, as at build time.
pub fn load_theme(path: impl AsRef<Path>, name: &str) -> Result<fulgurite::style::Palette, LssError> {
    let path = path.as_ref();
    let file = path.display().to_string();
    let src = std::fs::read_to_string(path)
        .map_err(|e| LssError { messages: vec![format!("{file}: cannot read: {e}")] })?;
    load_theme_str(&file, &src, name)
}

/// [`load_theme`], from text already in hand. `file` is only for the
/// messages.
pub fn load_theme_str(file: &str, src: &str, name: &str) -> Result<fulgurite::style::Palette, LssError> {
    let sheet = fulgurite_lss::compile(src)
        .map_err(|errors| LssError { messages: errors.iter().map(|e| e.at(file)).collect() })?;
    let theme = sheet.theme(name).map_err(|m| LssError { messages: vec![format!("{file}: {m}")] })?;
    use fulgurite::style::Palette;
    let base = match theme.base {
        lower::Base::Light => Palette::LIGHT,
        lower::Base::Dark => Palette::DARK,
        lower::Base::HighContrast => Palette::HIGH_CONTRAST,
    };
    Ok(theme.roles.iter().fold(base, |p, (r, c)| p.with(role(*r), colour(*c))))
}

/// The file's `@fills` table as [`Fill`](fulgurite::style::Fill)s — M64/T64.4:
/// what `include_lss_fills!(path)` emits, as values, entry for entry. A
/// file with no `@fills` is an error, as at build time; the whole file is
/// lowered, so a mistake anywhere in it is one too.
pub fn load_fills(path: impl AsRef<Path>) -> Result<Vec<fulgurite::style::Fill>, LssError> {
    let path = path.as_ref();
    let file = path.display().to_string();
    let src = std::fs::read_to_string(path)
        .map_err(|e| LssError { messages: vec![format!("{file}: cannot read: {e}")] })?;
    load_fills_str(&file, &src)
}

/// [`load_fills`], from text already in hand. `file` is only for the
/// messages.
pub fn load_fills_str(file: &str, src: &str) -> Result<Vec<fulgurite::style::Fill>, LssError> {
    use fulgurite::display::{GradShape, Stops};
    let sheet = fulgurite_lss::compile(src)
        .map_err(|errors| LssError { messages: errors.iter().map(|e| e.at(file)).collect() })?;
    if sheet.fills.is_empty() {
        return Err(LssError { messages: vec![format!("{file}: the file has no `@fills` table")] });
    }
    Ok(sheet
        .fills
        .iter()
        .map(|f| fulgurite::style::Fill {
            stops: Stops { at: f.at, color: f.color.map(colour), len: f.len },
            roles: f.roles.map(|r| r.map(role)),
            shape: match f.shape {
                lower::Shape::Linear { angle } => GradShape::Linear { angle },
                lower::Shape::Radial { center, radius } => GradShape::Radial { center, radius },
            },
        })
        .collect())
}

/// One `@media` block read at run time — M64/T64.7: what
/// `include_lss_media!` emits as a `fulgurite::style::Media`, as owned
/// values, for the parity gate and for [`read_media`], which a live
/// window calls for a program that gave its blocks with
/// `Program::media_lss` (M102/T102.4).
#[derive(Clone, Debug, PartialEq)]
// bound: a parsed sheet's value, replaced when the sheet is
pub struct MediaBlock {
    pub any: Vec<style::MediaQuery>,
    pub rules: Vec<Rule>,
}

impl PartialEq<style::Media> for MediaBlock {
    fn eq(&self, m: &style::Media) -> bool {
        self.any == m.any && self.rules == m.rules
    }
}

/// The file's `@media` blocks, the top level's and then `@sheet block`'s
/// when one is named — `include_lss_media!(Tree, path, block)`, as values.
/// `file` is only for the messages.
pub fn load_media_str(file: &str, src: &str, block: Option<&str>) -> Result<Vec<MediaBlock>, LssError> {
    let sheet = fulgurite_lss::compile(src)
        .map_err(|errors| LssError { messages: errors.iter().map(|e| e.at(file)).collect() })?;
    let media = sheet.select_media(block).map_err(|m| LssError { messages: vec![format!("{file}: {m}")] })?;
    media
        .into_iter()
        .map(|m| Ok(MediaBlock {
            any: m
                .any
                .iter()
                .map(|q| style::MediaQuery {
                    min_width: q.min_width,
                    max_width: q.max_width,
                    min_height: q.min_height,
                    max_height: q.max_height,
                    min_scale: q.min_scale,
                    max_scale: q.max_scale,
                    scheme: match q.scheme {
                        lower::Scheme::Any => style::Scheme::Any,
                        lower::Scheme::Light => style::Scheme::Light,
                        lower::Scheme::Dark => style::Scheme::Dark,
                    },
                })
                .collect(),
            rules: m.rules.iter().map(|r| rule(file, r)).collect::<Result<_, _>>().map_err(|m| LssError { messages: vec![m] })?,
        }))
        .collect()
}

/// One lowered rule as a value, or why the reader cannot make it: a
/// state the lowering accepts and [`state`] has no arm for (M98/T98.18),
/// as `file:line:col: message`.
fn rule(file: &str, r: &lower::Rule) -> Result<Rule, String> {
    let at = |m: String| format!("{file}:{}:{}: {m}", r.span.line, r.span.col);
    let selector = match r.selector.simple() {
        Some(Part::Id(s)) => Selector::Id(intern(s)),
        Some(Part::Class(s)) => Selector::Class(intern(s)),
        Some(Part::Kind(s)) => Selector::Kind(intern(s)),
        Some(Part::Any) => Selector::Any,
        // `Sel::simple` answers a lone state as a compound.
        Some(Part::State(_)) | None => Selector::Complex(intern_complex(&r.selector).map_err(at)?),
    };
    let patch = r.setters.iter().fold(Patch::new(), |p, s| set(p, s.method, s.value));
    Ok(Rule::new(selector, patch))
}

/// One setter call, by name — the run-time twin of the macro's
/// `.#method(#value)`. An unknown pairing is a bug in this function or in
/// the table, and `tools/source-index/tests/lss_setters.rs` plus the parity gate are
/// what would show it; it panics rather than drop a declaration.
fn set(p: Patch, method: &str, v: Val) -> Patch {
    match (method, v) {
        ("width", Val::Length(l)) => p.width(length(l)),
        ("height", Val::Length(l)) => p.height(length(l)),
        ("padding", Val::Edges(e)) => p.padding(Edges { left: e.left, right: e.right, top: e.top, bottom: e.bottom }),
        ("padding_top", Val::F32(x)) => p.padding_top(x),
        ("padding_right", Val::F32(x)) => p.padding_right(x),
        ("padding_bottom", Val::F32(x)) => p.padding_bottom(x),
        ("padding_left", Val::F32(x)) => p.padding_left(x),
        ("margin", Val::Edges(e)) => p.margin(Edges { left: e.left, right: e.right, top: e.top, bottom: e.bottom }),
        ("margin_top", Val::F32(x)) => p.margin_top(x),
        ("margin_right", Val::F32(x)) => p.margin_right(x),
        ("margin_bottom", Val::F32(x)) => p.margin_bottom(x),
        ("margin_left", Val::F32(x)) => p.margin_left(x),
        ("min_width", Val::F32(x)) => p.min_width(x),
        ("max_width", Val::F32(x)) => p.max_width(x),
        ("min_height", Val::F32(x)) => p.min_height(x),
        ("max_height", Val::F32(x)) => p.max_height(x),
        ("aspect_ratio", Val::F32(x)) => p.aspect_ratio(x),
        ("spacing", Val::F32(x)) => p.spacing(x),
        ("align", Val::Align(a)) => p.align(align(a)),
        ("align_self", Val::Align(a)) => p.align_self(align(a)),
        ("visible", Val::Bool(b)) => p.visible(b),
        ("disabled", Val::Bool(b)) => p.disabled(b),
        ("cursor", Val::Cursor(c)) => p.cursor(cursor(c)),
        ("focus_ring", Val::U8(x)) => p.focus_ring(x),
        ("color", Val::Color(c)) => p.color(colour(c)),
        ("color_role", Val::Role(r)) => p.color_role(role(r)),
        ("background", Val::Color(c)) => p.background(colour(c)),
        ("background_role", Val::Role(r)) => p.background_role(role(r)),
        ("border_width", Val::U8(x)) => p.border_width(x),
        ("border_color", Val::Color(c)) => p.border_color(colour(c)),
        ("border_color_role", Val::Role(r)) => p.border_color_role(role(r)),
        ("radius", Val::F32(x)) => p.radius(x),
        ("font_size", Val::F32(x)) => p.font_size(x),
        ("font_weight", Val::F32(x)) => p.font_weight(x),
        ("shadow", Val::F32(x)) => p.shadow(x),
        ("shadow_offset", Val::Pair(x, y)) => p.shadow_offset(x, y),
        ("box_shadow", Val::ShadowDrop(b)) => p.box_shadow(b, None, fulgurite::display::SHADOW_COLOR),
        ("shadow_color", Val::Color(c)) => p.shadow_color(colour(c)),
        ("pressed_dim", Val::F32(x)) => p.pressed_dim(x),
        ("hover_dim", Val::F32(x)) => p.hover_dim(x),
        ("line_height", Val::F32(x)) => p.line_height(x),
        ("background_fill", Val::U8(x)) => p.background_fill(x),
        ("overflow", Val::TextOverflow(o)) => p.overflow(overflow(o)),
        ("text_align", Val::TextAlign(a)) => p.text_align(text_align(a)),
        ("justify", Val::Justify(j)) => p.justify(justify(j)),
        ("box_overflow", Val::Overflow(o)) => p.box_overflow(box_overflow(o)),
        ("text_decoration", Val::TextDecoration(d)) => p.text_decoration(text_decoration(d)),
        ("line_gap", Val::F32(x)) => p.line_gap(x),
        ("transition_ms", Val::Millis(x)) => p.transition_ms(x),
        ("opacity", Val::F32(x)) => p.opacity(x),
        (m, v) => panic!("fulgurite_shell::lss: no setter `{m}` taking {v:?}"),
    }
}

fn colour([r, g, b, a]: [u8; 4]) -> Color {
    Color(r, g, b, a)
}

fn length(l: lower::Length) -> Length {
    match l {
        lower::Length::Fixed(x) => Length::Fixed(x),
        lower::Length::Shrink => Length::Shrink,
        lower::Length::FillPortion(k) => Length::FillPortion(k),
        lower::Length::Flexible(k) => Length::Flexible(k),
    }
}

fn justify(j: lower::Justify) -> fulgurite::style::Justify {
    use fulgurite::style::Justify;
    match j {
        lower::Justify::Start => Justify::Start,
        lower::Justify::Center => Justify::Center,
        lower::Justify::End => Justify::End,
        lower::Justify::SpaceBetween => Justify::SpaceBetween,
        lower::Justify::SpaceAround => Justify::SpaceAround,
        lower::Justify::SpaceEvenly => Justify::SpaceEvenly,
    }
}

fn align(a: lower::Align) -> Align {
    match a {
        lower::Align::Start => Align::Start,
        lower::Align::Center => Align::Center,
        lower::Align::End => Align::End,
        lower::Align::Fill => Align::Fill,
    }
}

fn cursor(c: lower::Cursor) -> Cursor {
    match c {
        lower::Cursor::Default => Cursor::Default,
        lower::Cursor::Text => Cursor::Text,
        lower::Cursor::Pointer => Cursor::Pointer,
        lower::Cursor::Grab => Cursor::Grab,
        lower::Cursor::Grabbing => Cursor::Grabbing,
        lower::Cursor::ColResize => Cursor::ColResize,
        lower::Cursor::RowResize => Cursor::RowResize,
        lower::Cursor::NotAllowed => Cursor::NotAllowed,
    }
}

fn text_align(a: lower::TextAlign) -> TextAlign {
    match a {
        lower::TextAlign::Start => TextAlign::Start,
        lower::TextAlign::Center => TextAlign::Center,
        lower::TextAlign::End => TextAlign::End,
    }
}

fn text_decoration(d: lower::TextDecoration) -> fulgurite::style::TextDecoration {
    use fulgurite::style::TextDecoration;
    match d {
        lower::TextDecoration::None => TextDecoration::None,
        lower::TextDecoration::Underline => TextDecoration::Underline,
        lower::TextDecoration::LineThrough => TextDecoration::LineThrough,
    }
}

fn box_overflow(o: lower::Overflow) -> fulgurite::style::Overflow {
    use fulgurite::style::Overflow;
    match o {
        lower::Overflow::Visible => Overflow::Visible,
        lower::Overflow::Clip => Overflow::Clip,
    }
}

fn overflow(o: lower::TextOverflow) -> TextOverflow {
    match o {
        lower::TextOverflow::Wrap => TextOverflow::Wrap,
        lower::TextOverflow::Clip => TextOverflow::Clip,
        lower::TextOverflow::Ellipsis => TextOverflow::Ellipsis,
    }
}

fn role(r: lower::Role) -> Role {
    match r {
        lower::Role::Page => Role::Page,
        lower::Role::Surface => Role::Surface,
        lower::Role::Control => Role::Control,
        lower::Role::Text => Role::Text,
        lower::Role::Muted => Role::Muted,
        lower::Role::Accent => Role::Accent,
        lower::Role::OnAccent => Role::OnAccent,
        lower::Role::Focus => Role::Focus,
        lower::Role::Raised => Role::Raised,
        lower::Role::Border => Role::Border,
        lower::Role::Track => Role::Track,
        lower::Role::Placeholder => Role::Placeholder,
        lower::Role::Scrim => Role::Scrim,
        lower::Role::Danger => Role::Danger,
        lower::Role::OnDanger => Role::OnDanger,
        lower::Role::Selection => Role::Selection,
    }
}

/// `s` as a `&'static str`, leaked the first time it is seen and reused
/// after — see the module's note on what that bounds.
fn intern(s: &str) -> &'static str {
    static NAMES: OnceLock<Mutex<HashSet<&'static str>>> = OnceLock::new();
    let mut names = NAMES.get_or_init(Default::default).lock().unwrap_or_else(|e| e.into_inner());
    if let Some(&kept) = names.get(s) {
        return kept;
    }
    let kept: &'static str = Box::leak(s.to_owned().into_boxed_str());
    names.insert(kept);
    kept
}

fn simple(p: &Part) -> Result<Simple, String> {
    Ok(match p {
        Part::Id(s) => Simple::Id(intern(s)),
        Part::Class(s) => Simple::Class(intern(s)),
        Part::Kind(s) => Simple::Kind(intern(s)),
        Part::Any => Simple::Any,
        Part::State(name) => Simple::State(state(name)?),
    })
}

/// A v1 state by its `.lss` name (M62/T62.7a, T62.7b); the lowering has refused
/// every other, so the table is `lower::STATES`'s, constant for constant.
///
/// **A state the lowering accepts and this has no arm for is a load error,
/// not a panic** (M98/T98.18, R-m-core-style-lss-3): `lower::STATES` and the
/// core may gain a state that `include_lss!` lowers at once, and a live
/// window reading a sheet that names it reports the error and draws with
/// the sheet the build compiled in (`program.rs`'s `read_lss`; Q6 (a) of
/// `docs/plan-review-fixes-fc924cb5.md`, M100/T100.37: not the last good
/// sheet, so a broken save reverts earlier live edits until it is fixed,
/// which `tests/lss_live.rs`' broken-save leg pins). `tests/lss_parity.rs`
/// iterates `STATES` and compares every arm here with `include_lss!`'s.
fn state(name: &str) -> Result<fulgurite::style::StateSet, String> {
    use fulgurite::style::StateSet;
    Ok(match fulgurite_lss::lower::state_const(name) {
        Some("HOVERED") => StateSet::HOVERED,
        Some("PRESSED") => StateSet::PRESSED,
        Some("FOCUSED") => StateSet::FOCUSED,
        Some("FOCUS_VISIBLE") => StateSet::FOCUS_VISIBLE,
        Some("CHECKED") => StateSet::CHECKED,
        Some("UNCHECKED") => StateSet::UNCHECKED,
        Some("EXPANDED") => StateSet::EXPANDED,
        Some("COLLAPSED") => StateSet::COLLAPSED,
        Some("READONLY") => StateSet::READONLY,
        Some("DISABLED") => StateSet::DISABLED,
        Some("SELECTED") => StateSet::SELECTED,
        other => return Err(format!("`:{name}` ({other:?}) is a state the lowering accepts and the run-time reader has no arm for")),
    })
}

/// A selector as a `&'static Complex`, leaked the first time it is seen
/// and reused after, as [`intern`] does for a name: its subject's parts,
/// each step's parts, the step slice and the value. A list searched by
/// value: it holds the distinct selectors a session styled, and a sheet is
/// read only when its file changes.
fn intern_complex(sel: &lower::Sel) -> Result<&'static Complex, String> {
    static KEPT: OnceLock<Mutex<Vec<&'static Complex>>> = OnceLock::new();
    let subject: Vec<Simple> = sel.subject.iter().map(simple).collect::<Result<_, _>>()?;
    let steps: Vec<(Combinator, Vec<Simple>)> = sel
        .ancestors
        .iter()
        .map(|s| Ok((s.combinator, s.parts.iter().map(simple).collect::<Result<_, String>>()?)))
        .collect::<Result<_, String>>()?;
    let same = |c: &Complex| {
        c.is_important() == sel.important
            && c.subject() == subject.as_slice()
            && c.ancestors().len() == steps.len()
            && c.ancestors().iter().zip(&steps).all(|(a, (k, ps))| {
                a.parts() == ps.as_slice()
                    && matches!(
                        (a.combinator(), k),
                        (style::Combinator::Child, Combinator::Child) | (style::Combinator::Descendant, Combinator::Descendant)
                    )
            })
    };
    let mut kept = KEPT.get_or_init(Default::default).lock().unwrap_or_else(|e| e.into_inner());
    if let Some(&c) = kept.iter().find(|c| same(c)) {
        return Ok(c);
    }
    let subject: &'static [Simple] = Box::leak(subject.into_boxed_slice());
    let steps: Vec<Step> = steps
        .into_iter()
        .map(|(k, ps)| {
            let ps: &'static [Simple] = Box::leak(ps.into_boxed_slice());
            match k {
                Combinator::Child => Step::child(ps),
                Combinator::Descendant => Step::descendant(ps),
            }
        })
        .collect();
    let steps: &'static [Step] = Box::leak(steps.into_boxed_slice());
    // M64/T64.5: an important rule's selector in the tier.
    let c = Complex::new(subject, steps);
    let c: &'static Complex = Box::leak(Box::new(if sel.important { c.important() } else { c }));
    kept.push(c);
    Ok(c)
}

