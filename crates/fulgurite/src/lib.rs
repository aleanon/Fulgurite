//! A GUI framework where the widget tree's shape lives in the type.
//!
//! A `#[derive(StaticTree)]` struct *is* the tree. Its fields are its
//! children, `NODE_COUNT` and the node table are computed at compile
//! time, and the tree's passes allocate nothing in steady state — the
//! shell's truetype text path included, since M50/T50.2
//! (`docs/results-allocation.md`, "The truetype path, covered").
//!
//! ```
//! use fulgurite::prelude::*;
//! use fulgurite_widgets::prelude::*;
//!
//! #[derive(StaticTree, Default)]
//! #[widget(column, spacing = 4.0)]
//! struct Ui {
//!     #[widget_id("title")]
//!     title: Label,
//!     gap: Spacer,
//!     #[widget_id("badge")]
//!     badge: Fixed,
//! }
//!
//! # fn main() {
//! assert_eq!(<Ui as Widget>::NODE_COUNT, 4);   // itself plus three fields
//! # }
//! ```
//!
//! # Writing a widget
//!
//! ## `Node` and `Widget` are two halves of one thing
//!
//! [`Widget`] carries the compile-time facts — `NODE_COUNT`, `DEPTH`,
//! `SUB_TABLE` — which is exactly what a trait object cannot have.
//! [`Node`] carries the methods and is object-safe, so a container
//! reaches a child as `&mut dyn Node`. Every widget implements both.
//!
//! The practical consequence, and the first thing most people hit:
//! **calling `.node(i)`, `.layout(..)` or `.defaults()` needs
//! `use fulgurite::Node` in scope**, because they are trait methods on
//! the object-safe half. `prelude` brings it in.
//!
//! ## The attributes
//!
//! Across three derives. How many is not written here (it was wrong
//! twice): `scripts/check_attr_table.sh` requires every attribute the
//! derives declare, and every key their parsers accept, to have a row in
//! this table and in the book's (`book/src/attributes.md`).
//!
//! | attribute | on | meaning |
//! |---|---|---|
//! | `#[widget(row \| column \| stack, spacing = 4.0)]` | a `StaticTree` struct | container mode, and the gap between children. `stack`'s children share its rect (M11/T11.6) and it takes no spacing |
//! | `#[widget(wrap)]` | a `StaticTree` struct | children flow left to right and wrap onto the next line when the width runs out (M27/T27.8) |
//! | `#[widget(grid, columns = 3)]` | a `StaticTree` struct | a wrap that breaks every `columns` children instead of on width; `columns` belongs to `grid` alone, and 0 is refused |
//! | `#[widget(fuse)]` | a `StaticTree` struct | emit static calls instead of `&dyn` — the erasure dial |
//! | `#[widget(classes = bits)]` | a `StaticTree` struct | the `fulgurite::style::Classes` field that keeps the container's own dynamic-class bits, which lets the struct declare `dynamic(..)`; that field is data, not a child (M104/T104.6) |
//! | `#[widget_id("save")]` | a field | stable author id: an agent selector, and `#save` in a stylesheet |
//! | `#[widget_class("row", "striped")]` | a field **or the struct** | style classes, matched by `.row`; on the struct they land on the container's own node. On a field, `dynamic("pos", ..)` declares classes the widget turns on and off at run time (M64/T64.8, [`style::Classes`]), at most four; on the struct, with `#[widget(classes = bits)]` (M104) |
//! | `#[reload(keep \| fresh \| reset)]` | a `Reloadable` field | survives a hot swap / comes from the new code / recomputed |
//! | `#[tree]` | an `App` field | which field is the widget tree |
//! | `#[state]` | an `App` field | what a handler receives, and the tree is not in it. Absent, a handler gets the whole application |
//! | `#[bind(ui.value, "count: {}")]` | an `App` field | how this state reaches the screen |
//! | `#[bind(ui.value, with = f)]` | an `App` field | a `fn(&mut Target, &Source)` projection; it cannot say whether it wrote, so it marks everything |
//! | `#[app(after_update = f)]` | an `App` struct | `fn(&mut Self) -> bool`, run after the bindings, which run again when it answers `true`; the `bool` says whether it changed anything |
//! | `#[app(tick = f)]` | an `App` struct | `fn(&mut Self, f32) -> bool`, called each frame with the elapsed ms; the `bool` says whether anything is still moving (M22/T22.4) |
//! | `#[app(wake = f)]` | an `App` struct | `fn(&Self) -> Option<f32>`, `App::wake_in_ms`: the ms until this application next needs a frame, which the window waits on; `None` waits for input (M84/T84.3) |
//! | `#[app(images = f)]` | an `App` struct | `fn(&Self) -> Option<&dyn ImageSource>`, `App::images`: the store the renderer reads through the frame, before the window's own; asked every present (M84/T84.6) |
//! | `#[app(requests = f)]` | an `App` struct | `fn(&mut Self) -> Option<&mut AnyRequests>`, `App::requests` (std): the queue a handler pushes platform requests onto — a window to open (M89/T89.7) |
//! | `#[app(msg = T, apply = f)]` | an `App` struct | `type Msg = T` and `fn(&mut Self::State, T) -> bool`, `App::apply`: the message deferred work sends and what interprets it; either without the other is an error (M84/T84.8) |
//! | `#[app(subscriptions = f)]` | an `App` struct | `fn(&mut Self) -> Option<&mut AnySubs>`, `App::subscriptions`: what should be running, which the host diffs each frame (M84/T84.8) |
//! | `#[app(jobs = f)]` | an `App` struct | `fn(Descriptor) -> Option<JobFn<Msg>>`, `App::job_for`: the job body for a descriptor, from the build that is loaded; needs `msg` (M84/T84.8) |
//! | `#[app(timers = f)]` | an `App` struct | `fn(&mut Self) -> Option<&mut AnyTimers>`, `App::timers`: the application's own `Timers<N>`, which the host advances each frame; in every tier (M92/T92.99) |
//! | `#[app(outbox = f)]` | an `App` struct | `fn(&mut Self) -> Option<&mut AnyOutbox>`, `App::outbox`: the application's own `Outbox<N>`, which a handler and a fired timer push descriptors onto and the host drains; in every tier (M92/T92.99) |
//! | `#[app(now = f)]` | an `App` struct | `fn(Descriptor) -> Option<Msg>`, `App::now`: the message a descriptor becomes at once, with no job and no thread, which is how a timer reaches an application below `std`; needs `msg` (M92/T92.99) |
//! | `#[app(clip_for = f)]` | an `App` struct | `fn(&mut Self, u64) -> Option<Clip<'_>>`, `App::clip_for` (std): what a `Request::ClipboardWrite` with that tag puts on the clipboard; absent, every write is answered `Refused(Empty)` (M104/T104.7) |
//! | `#[app(answered = f)]` | an `App` struct | `fn(u64, Answer<'_>) -> Option<Msg>`, `App::answered` (std): the message a request's answer becomes, applied inside the call that delivers it; needs `msg` (M104/T104.7) |
//! | `#[app(failed = f)]` | an `App` struct | `fn(Descriptor, Failure) -> Option<Msg>`, `App::failed` (std): the message a job that panicked or never started becomes; needs `msg` (M104/T104.7) |
//! | `#[app(long_jobs = f)]` | an `App` struct | `fn(Descriptor) -> bool`, `App::long_job` (std): which jobs run on a thread of their own rather than a pool worker; needs `jobs` (M104/T104.17) |
//! | `#[widget(crate = path)]`, `#[app(crate = path)]`, `#[reload(crate = path)]` | the struct or enum | where the core is, for a consumer that knows it by another name (a renamed dependency, a facade's re-export). The default is `::fulgurite`. Any one of the three serves every derive on the type; a second is refused. On an enum it is the one `#[widget]` allowed (M92/T92.25) |
//!
//! **Each key once, and nothing ignored** (M55/T55.2). A repeated key —
//! two container modes, `spacing` twice, a second `#[widget_id]` on a
//! field, `tick` twice, two reload modes — is an error, not a silent
//! overwrite; so are `#[tree]` or `#[state]` with arguments, an empty or
//! struct-level `#[widget_id]`, a `StaticTree` attribute on an enum, and
//! a type-level `#[reload(..)]` with anything but `crate = path`
//! (M97/T97.22). An empty list -- `#[widget_class()]`, `dynamic()`, a
//! field's `#[reload()]`, `#[app()]` -- names nothing and is refused too
//! (M97/T97.22); `scripts/check_derive_attr_cases.py` holds an unknown
//! key, a duplicate and an empty value for every attribute.
//!
//! `#[bind]` also takes `with = f` for a `fn(&mut Target, &Source)`
//! projection, and extra format arguments after the string — evaluated
//! in your scope, never the derive's: a function of yours called
//! `changed` is yours (M55/T55.1). A **source
//! path** may sit between the target and the format string —
//! `#[bind(ui.value, count, "count: {}")]` on a field `state: Tally`
//! formats `self.state.count` — which is what lets an application whose
//! state is its own struct keep the comparing form instead of falling
//! back on `with =`. With a source path and **no** format string it is
//! the **value form** — `#[bind(ui.pane.w, blur)]` copies
//! `self.state.blur` through [`bind::BindValue`], which compares first —
//! for a target that is not text (M33/T33.1).
//!
//! ## Two naming conventions for `kind_name`
//!
//! Selectors match on it, and it is not uniform: **built-in leaves are
//! lowercase** (`label`, `button`, `fixed`, `spacer`) while **derived
//! containers use the struct's own PascalCase ident** (`Ui`, `Controls`).
//! So `Selector::Kind("label")` and `Selector::Kind("Ui")` are both
//! right. Worth knowing before writing a stylesheet.
//!
//! ## Where state lives
//!
//! Application state sits in sibling fields; widget fields hold the
//! *presentation copy*, because only owned storage can invalidate a
//! measurement cache (`docs/layout-and-storage-decisions.md` §1).
//! `#[bind]` keeps the two in agreement, and the frame loop runs it
//! between input and layout so it cannot be forgotten.
//!
//! Off-table constructs — `Repeat`,
//! `List`, [`Either`], `Dyn` —
//! keep their instances outside the table's parallel arrays, in an
//! `Arena` (all but `Either` are behind `alloc`). A stylesheet reaches inside them by template
//! (`style::cascade_deep`); per-instance styling does not exist.
//!
//! # Design record
//!
//! Spec: `docs/00-handoff-static-tree.md`. Traversal is recursive descent
//! over the widget struct (`docs/results-traversal.md`); the const node
//! table survives for index addressing, which the agent surface, change
//! journal and ambient audit are keyed on. No `unsafe` in a release
//! build — see `docs/results-safe-prototype.md`, and
//! `scripts/check_no_unsafe.sh`, which enforces it.

// M13/T13.1. `std` and `alloc` are both default-on and there is no
// `no_std` feature, because cargo features are additive: a subtractive
// one would let a dependent strip `std` from crates that never asked.
// `docs/plan-embedded.md` T13.1 has the argument.
#![cfg_attr(not(feature = "std"), no_std)]
// M0's "no `unsafe` in the core", held by the compiler since M43/T43.1
// rather than by a text scan: `forbid` cannot be overridden by an inner
// `allow`, and it covers `#[path]` modules and code a build script writes
// to OUT_DIR for the crate to include, which a scan of `src/` never reads.
// Every crate but `fulgurite-reload` (the FFI shims) carries it;
// `scripts/check_no_unsafe.sh` checks that it does.
#![forbid(unsafe_code)]
// **On Android, clippy 1.94 reports every `const { .. }` initializer of a
// `thread_local!` as one that "can be made `const`"**, from inside std's
// expansion of the macro for that target (M92/T92.50, R-g-close-54). The
// lint is allowed there and nowhere else, so a real miss still fails the
// desktop's clippy.
#![cfg_attr(target_os = "android", allow(clippy::missing_const_for_thread_local))]

// The release-shape tripwire (M43/T43.7). `just release-shape` builds with
// `--cfg fulgurite_release_shape` in its own target directory; under it, core
// refuses to compile with the dev surface on. A dev-dependency's features
// unify into the crate under test, so an edge that asks for `observe` or
// `reload` silently turns the "shipped shape" gate into a dev build --
// which is what core's own dev edge on the widgets did until M43 (R12-F1).
#[cfg(all(fulgurite_release_shape, any(feature = "observe", feature = "reload")))]
compile_error!(
    "release-shape tripwire: fulgurite was built with `observe` or `reload` on in a \
     release-shape build -- some dependency edge (often a dev-dependency) enabled it. \
     `cargo tree -p fulgurite -e features -i fulgurite` names the edge."
);

// Available in a `std` build too -- `std` re-exports it -- so this needs
// no cfg of its own beyond the tier that supplies `Vec` and `String`.
#[cfg(feature = "alloc")]
extern crate alloc;

pub mod anim;
#[cfg(feature = "alloc")]
pub mod arena;
#[cfg(feature = "alloc")]
pub mod assemble;
pub mod bind;
pub mod cx;
// Deferred work as data: descriptors, the outbox, timers (M92/T92.31).
// No thread and no channel, so every tier.
pub mod deferred;
pub mod desc;
pub mod display;
pub mod drag;
// The frame's order, written once, for every tier (M92/T92.30).
pub mod driver;
pub mod event;
pub mod font;
pub mod gesture;
pub mod hatch;
pub mod hit;
pub mod i18n;
pub mod inline;
pub mod invalidate;
// M90/T90.4: a menu's tables -- data, no code.
pub mod menu;
// `mpsc`, so `std` (M13/T13.1). Deferred work handed back to the frame
// loop from another thread is not an embedded concern.
#[cfg(feature = "std")]
pub mod inbox;
pub mod ops;
pub mod num;
// Threads and the inbox both, so `std` for the same reason (M13/T13.1).
// What a job, a timer and a subscription ARE is data and lives in
// `deferred`, in every tier (M92/T92.31).
#[cfg(feature = "std")]
pub mod spawn;
// Platform requests out to the window (M88/T88.3, S1): the queue sits
// beside the outbox and, like it, is not an embedded concern.
#[cfg(feature = "std")]
pub mod request;
// The accessibility tree (`a11y`, M54/T54.1); its JSON view for agents
// is the `observe` half inside the module.
#[cfg(feature = "a11y")]
pub mod observe;

/// Whether this build of the core has `observe` on — M48/T48.9 (R12-F3).
///
/// A dependent crate's `cfg` cannot see another crate's features, so a
/// test that must know which graph it runs in asks this. **Code does not
/// branch on it**: an item that exists only under the feature is written
/// inside [`observe_items!`], which decides it here, where the feature
/// lives (M92/T92.23). Until then `fulgurite-widgets` gated on a feature
/// of its own and used this constant to refuse the graph where the two
/// disagreed (`docs/results-widget-crate.md`, "One feature seam").
pub const OBSERVE: bool = cfg!(feature = "observe");

/// Whether this build of the core has `a11y` on — M54/T54.1. As
/// [`OBSERVE`], one level down: `a11y` puts `Node::observe` on the trait,
/// and a widget's impl of it is written inside [`a11y_items!`]. `observe`
/// implies `a11y`.
pub const A11Y: bool = cfg!(feature = "a11y");
pub mod overlay;
// What a host loop does between frames, on plain durations (M92/T92.35).
pub mod pacing;
pub mod pass;
#[cfg(feature = "reload")]
pub mod reload;
pub mod raster;
pub mod retain;
#[cfg(feature = "alloc")]
pub mod repeat;
pub mod style;
pub mod text;
// Generated Unicode tables (M99/T99.11, `scripts/gen_ucd.py`), read
// through `text`'s predicates.
mod ucd;
pub mod widget;
// A display list as build-independent bytes (M37/T37.0). Measured as the
// hot-reload boundary and **not** used for it: the window's boundary is
// borrowed pointers behind an ABI stamp (`wire`'s module docs). Needs a
// `Vec`, and a `no_std` build that never names it links none of it.
#[cfg(feature = "alloc")]
pub mod wire;

pub use desc::{
    level_stack_bytes, max_stack, partial_tree_stack_bytes, tree_stack_bytes, Constraints, NodeDesc, NodeState,
    Point, Size, CHILD_STACK_BYTES, LEAF_STACK_BYTES, LEVEL_STACK_BYTES, LINE_CHILD_STACK_BYTES, MAX_DEPTH,
    NO_PARENT, EITHER_STACK_BYTES, OPTION_STACK_BYTES, PARTIAL_STACK_BASE_BYTES, STACK_BASE_BYTES, WRAPPER_STACK_BYTES,
};
// `Dyn` and `List` own runtime-sized content, so they follow `alloc`
// (T13.4). `Either` and `Side` are compile-time and always present.
pub use hatch::{Either, Side};
pub use invalidate::{Boundaries, Everything, Invalidation};
#[cfg(feature = "alloc")]
pub use hatch::{Dyn, List, NodeFor};
pub use hit::{Hit, Inner};
pub use cx::{BlockMetrics, Cluster, GlyphSink, LayoutCx, LineCount, LineIx, NoSink, PathSink, TextMeasure};
#[cfg(feature = "alloc")]
pub use cx::LentLayout;
// T13.8 removed the `&DisplayList` from `Retention`, so retention is
// available with no allocator: `Streaming<N>` keeps `(hash, ink)` in a
// fixed array. Only `Incremental`, whose buffer grows, needs `alloc`.
pub use retain::{Damage, Rebuild, Recording, Retention, Streaming};
#[cfg(feature = "alloc")]
pub use retain::Incremental;
// `DisplayList` is one `Painter`, not the vocabulary: it owns a `Vec`
// of commands and a `String` of text, so it follows `alloc` (T13.4).
// A host without one paints straight through the trait (M10a).
pub use display::{Cmd, Color, ImageId, ImageSource, Painter, Scaled};
#[cfg(feature = "alloc")]
pub use display::{DisplayList, Renderer, Scene};
// M83/T83.3: custom shaders, behind the core's `shader` (D3).
#[cfg(feature = "shader")]
pub use display::{ShaderId, MAX_UNIFORMS};
pub use style::{Align, Arrange, Combinator, Complex, Edges, Justify, Length, Limits, LineGap, Patch, Rule, Scalars, Selector, Opacity, Overflow, Simple, Step, Style, Stylesheet, TextAlign, TextFlow, TextOverflow};
pub use inline::{InlineClusters, InlineText};
pub use text::{ClusterBuf, Dirty, Fold, FoldedKey, MeasureKey, Measured, NoClusters, TextBuffer, TextStorage};
#[cfg(feature = "reload")]
pub use text::TextRestore;
pub use event::{Action, ActionKind, Event, EventCtx, EventKind, InputQueue, InputRing, Key, KeyKind, Mods, Pan, PointerButton, TouchPhase};
// `App` is both a trait and a derive; they live in different namespaces,
// so `use fulgurite::App` brings in whichever the position calls for.
pub use event::App;
/// The three derives, behind the default-on `derive` feature
/// (M92/T92.25). Each takes `crate = path` on its container attribute
/// (`#[widget(..)]`, `#[app(..)]`, `#[reload(..)]`) for a consumer that
/// knows this crate by another name, and one of them serves every derive
/// on the type.
#[cfg(feature = "derive")]
pub use fulgurite_macros::{App, Reloadable, StaticTree};
/// **A `.lss` stylesheet as `const` rules, parsed at compile time** — M61
/// (`docs/plan-lss.md`).
///
/// ```text
/// const BASE: &[Rule] = include_lss!(Page, "../app.lss");       // the top-level rules
/// const POS: &[Rule] = include_lss!(Page, "../app.lss", pos);   // …then `@sheet pos`'s
/// ```
///
/// The file is read while the invoking crate compiles, and the expansion
/// is the `Rule::new(..)` / `Patch::new().setter(..)` a person would
/// write, as a `const` — so it links to the same bytes as the hand-written
/// sheet (kill rule K1, `scripts/check_lss_parity.sh`) and costs nothing at
/// run time. The path is relative to the invoking source file, as
/// `include_bytes!`'s is, and an edited file rebuilds the crate
/// (`scripts/lss_tracking.sh`).
///
/// **A mistake is a compile error at the file's line and column**: an
/// unknown property, a value its setter cannot take, and everything v1
/// refuses — `@keyframes`, a sibling combinator, a state no widget models
/// — each with its own message. `@media` blocks are not among the rules
/// this emits: [`include_lss_media!`] emits them (M64/T64.7). The grammar is the book's styling chapter's
/// (`book/src/styling.md`).
///
/// **Every `#id` and `.class` must name a node of `Tree`, or of a row
/// template it holds**: a `Repeat`'s or a `List`'s rows are styled from
/// their template, whose names [`Widget::ARENA_NAMES`] publishes
/// (M91/T91.42). **A `Dyn`'s content is the exception**: its type is
/// erased, so a name only it carries is refused at build time — reach it
/// by kind, which `W1010` checks at run time (`docs/plan-lss.md` §2.3).
///
/// Behind the default-on `derive` feature, with the derives (M92/T92.25).
/// **A consumer that knows this crate by another name** says so in a last
/// argument, `include_lss!(Page, "../app.lss", crate = ::lightning)`, after
/// the sheet's name when there is one: the derives' `crate = path`, for a
/// macro that has no attribute to carry it (M92/T92.94;
/// `fixtures/renamed-dep` uses it).
#[cfg(feature = "derive")]
pub use fulgurite_macros::include_lss;

/// **A `.lss` file's `@theme` block as a `const` [`Palette`](style::Palette)**
/// — M62/T62.3 (`docs/plan-lss-selectors.md`).
///
/// ```text
/// const DARK: Palette = include_lss_theme!("../app.lss", "dark");
/// const HC: Palette = include_lss_theme!("../app.lss", "high-contrast");
/// const OCEAN: Palette = include_lss_theme!("../app.lss", "ocean");
/// ```
///
/// `@theme dark { accent: #4d7cfe; page: oklch(0.2 0.02 260); }` is the
/// core's [`Palette::DARK`](style::Palette::DARK) with those two roles set
/// over it, in order, through [`Palette::with`](style::Palette::with): a
/// theme named `light`, `dark` or `high-contrast` starts from the core
/// palette of that name. **A theme of the program's own name says what it
/// starts from** (2026-11-23): `@theme ocean extends dark { accent: #0f8ba0; }`
/// is a core palette or a theme defined *above* it in the same file, whose
/// roles apply first; a name the file defines is the file's theme, so
/// `extends dark` starts from the file's `@theme dark` when it has one.
/// Without `extends` such a name is an error, as is a base defined below
/// (so a chain cannot loop) and `extends` on a core name. Asking for a
/// name the file does not define is an error naming the ones it does.
/// Each value is a colour — a hex colour, a
/// colour function or a token — and never another role, since the theme is
/// what roles resolve against. The name is a string because
/// `high-contrast` is not an identifier. The path, the tracking and the
/// errors are [`include_lss!`]'s, and `crate = path` is its last argument
/// in the same way. **A theme reaches the window two ways**: as the
/// program's palette (`Program::palette`, `palette_by`), and by name
/// through the agent's `app.setPalette`, which takes the names the program
/// publishes (`Program::palettes`). A theme that sets `page` reaches the
/// cleared pixels only when the program's page follows its palette
/// (`Program::page_from_palette`).
#[cfg(feature = "derive")]
pub use fulgurite_macros::include_lss_theme;

/// **A `.lss` file's `@fills` table as a `&'static [Fill]`** — M64/T64.4
/// (`docs/plan-lss-parity.md`), for `Program::fills`.
///
/// ```text
/// const FILLS: &[Fill] = include_lss_fills!("../app.lss");
/// // application(boot).fills(FILLS)
/// ```
///
/// `@fills { hero: linear-gradient(90deg, $accent, #ffffff); calm: radial-gradient(circle at 25% 75%, #000000, #ffffff 80%); }`
/// is a table of two [`Fill`](style::Fill)s, in order, and a rule selects
/// one by name, `background-fill: hero`, which lowers to its index (entry
/// `k` is index `k + 1`; a number still works). CSS's two functions, with
/// what the core draws: an angle in `deg` or `turn` or `to <side>` (CSS's
/// `90deg` runs left to right; the default is `to bottom`), a circle
/// centred `at <x>% <y>%` reaching the farthest corner, and two to four
/// stops, each a colour, a token or a palette role, with an optional
/// position in `%`, spread as CSS spreads the unwritten ones. **A role
/// stop keeps its role**, so the host re-resolves it whenever the palette
/// changes, as a hand-written [`Fill::role`](style::Fill::role). A name a
/// rule uses that the table lacks is a build error naming the table's
/// entries; a file with no `@fills` is an error here. The path, the
/// tracking and the errors are [`include_lss!`]'s, and `crate = path` is
/// its last argument in the same way.
#[cfg(feature = "derive")]
pub use fulgurite_macros::include_lss_fills;

/// **A `.lss` file's `@media` blocks as a `&'static [Media]`** — M64/T64.7
/// (`docs/plan-lss-parity.md`), for `Program::media`.
///
/// ```text
/// const BASE: &[Rule] = include_lss!(Page, "../app.lss");
/// const MEDIA: &[Media] = include_lss_media!(Page, "../app.lss");
/// // application(boot).style(BASE).media(MEDIA)
/// ```
///
/// `@media (min-width: 600px) and (prefers-color-scheme: dark) { … }` is a
/// [`Media`](style::Media): its queries, any of which may match (a comma
/// list), each a conjunction of inclusive bounds on the window's logical
/// `width` and `height` (`min-`, `max-`, or exact), its `resolution` (the
/// scale, in `dppx` or `x`) and `prefers-color-scheme` (the desktop's theme
/// as the last `Event::Theme` reported it), and the rules it adds. A host
/// composes the rules of every block that matches its window with its sheet
/// when the set that matches changes — on a resize, a scale change or a
/// theme event — and re-cascades once; a resize that crosses no breakpoint
/// costs nothing. **No pointer or platform query**: a build knows its
/// platform, and `cfg` is the tool for it. Range syntax (`width > 600px`),
/// media types, `not`, `only` and nested `@media` are refused by name.
/// With a sheet's name, the top-level blocks and then that `@sheet`'s own,
/// as `include_lss!` selects rules. `#id`s and `.class`es are checked
/// against the tree, and the path, the tracking and the errors are
/// [`include_lss!`]'s, `crate = path` last.
#[cfg(feature = "derive")]
pub use fulgurite_macros::include_lss_media;

/// **What `#[derive(Reloadable)]` expands through** — M49/T49.9, R5-F8.
///
/// The derive and its `#[reload(..)]` attribute are always registered, so
/// an application that derives `Reloadable` builds whether or not hot
/// reload is on. The derive wraps everything it emits in this macro, and
/// the core defines it twice: with the `reload` feature it passes the
/// tokens through, and without it it expands to **nothing** — no impl,
/// no path into `fulgurite::reload` (which does not exist then), no
/// serde. So the dev surface costs a release build nothing, which
/// handoff §9 requires, and `just reload-gating` checks.
#[doc(hidden)]
#[cfg(feature = "reload")]
#[macro_export]
macro_rules! __reloadable {
    ($($t:tt)*) => { $($t)* };
}

/// See the `reload` definition above; this one is the release shape.
#[doc(hidden)]
#[cfg(not(feature = "reload"))]
#[macro_export]
macro_rules! __reloadable {
    ($($t:tt)*) => {};
}
pub use overlay::{Deferred, NoOverlays, OverlaySink, Overlays};
pub use anim::{Animated, Easing, Lerp};
#[cfg(feature = "alloc")]
pub use anim::Playback;
pub use drag::{Drag, DragPhase};
pub use i18n::{Catalogue, Direction};
pub use widget::{Node, Widget};

/// Everything an application needs to build a tree.
///
/// There was no prelude, and the root re-exports were inverted: the rare
/// escape hatches (`Dyn`, `Either`, `List`) were at the root while
/// `Label` and `Button` needed `fulgurite::ops::`. The shipped
/// example imports from three modules plus the root for a forty-line app
/// (`docs/plan-review-fixes.md` F6.1).
///
/// `Node` is here because a container reaches its children as
/// `&mut dyn Node`, so calling `.node(i)` needs the trait in scope — and
/// the first place most people meet that fact is a rustc error.
pub mod prelude {
    pub use crate::desc::{Constraints, NodeState, Point, Size};
    pub use crate::event::{App, EventCtx, Event, Key, Mods, PointerButton};
    pub use crate::hatch::{Either, Side};
    #[cfg(feature = "alloc")]
    pub use crate::hatch::{Dyn, List};
    #[cfg(feature = "alloc")]
    pub use crate::repeat::Repeat;
    pub use crate::style::{Align, Complex, Edges, Length, Patch, Rule, Selector, Simple, Style, Stylesheet};
    pub use crate::widget::{Node, Widget};
    pub use crate::pass;
    #[cfg(feature = "derive")]
    pub use crate::{App as DeriveApp, Reloadable, StaticTree};
}
