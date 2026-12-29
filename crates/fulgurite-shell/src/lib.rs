//! The host: the frame loop, a software renderer, and the surface an
//! agent drives — plan T5.3.
//!
//! This is everything between an application and the operating system
//! *except* the OS binding itself. A winit front end adds one thing:
//! translating window events into [`Host::post`] and blitting
//! [`Canvas::pixels`](software::Canvas). Keeping that seam explicit is what lets the loop be
//! tested headlessly, which is how every other subsystem here got its
//! acceptance test.
#![forbid(unsafe_code)]
// M97/T97.9 (R-k-gates-2): `let _ = f()` and `let _: T = f()` over a
// `#[must_use]` dispatch answer are refused here, a bare call by rustc's
// `unused_must_use`; every other shape that does not consume the answer, by
// `tools/source-index/tests/dispatch_answers.rs` (M98/T98.10, `just
// scans`). Three modules that dispatch
// nothing allow it for their own discards (`svg`, `recover`, `text`).
#![deny(clippy::let_underscore_must_use)]
// **On Android, clippy 1.94 reports every `const { .. }` initializer of a
// `thread_local!` as one that "can be made `const`"**, from inside std's
// expansion of the macro for that target (M92/T92.50, R-g-close-54). The
// lint is allowed there and nowhere else, so a real miss still fails the
// desktop's clippy.
#![cfg_attr(target_os = "android", allow(clippy::missing_const_for_thread_local))]

use fulgurite::cx::{BlockMetrics, TextMeasure};
use fulgurite::driver::mark_node;
use fulgurite::desc::NodeState;
use fulgurite::display::{Cmd, Color, DisplayList, Renderer, Scene};
use fulgurite::event::App;
use fulgurite::invalidate::Invalidation;
use fulgurite::retain::{Damage, Incremental, Retention};
use fulgurite::style::{Rule, Style};
use fulgurite::widget::{Node, Widget};
use fulgurite::{pass, Event};

/// M83/T83.1: what a backend must do to put a frame on screen, and what
/// it is built from (`docs/plan-gpu-extension.md`, D1 b). Behind
/// `session`, as the session module is: it names `FrameSource` and the
/// fonts object. Not behind `fonts` since M92/T92.16: a backend names
/// no font library.
#[cfg(feature = "session")]
pub mod backend;
/// M54/T54.0: WCAG contrast of each text run against what it is painted on.
pub mod contrast;
/// M53/T53.0: what a pump did, counted.
pub mod frame_cost;
mod hooks;
// M100/T100.7: the menu hook, reachable only through its mask check.
mod menu_hook;
/// M12/T12.2: golden images, with a diff artifact.
pub mod golden;
// M84/T84.1: `ImageStore`, the images an application owns, and behind
// the default-off `image` feature the PNG and GIF decoders that fill it.
// A line comment, not `///`: an outer doc joins the module's own, whose
// links then resolve from the crate root and break.
pub mod image;
/// M61/T61.5: a `.lss` sheet read at run time — reached only through
/// `Program::live_lss`, which the window calls in debug and `reload`
/// builds (kill rule K3, `docs/plan-lss.md` §5).
pub mod lss;
/// M60/T60.4: `FULGURITE_PROFILE`, the per-stage cost of a headless frame.
pub mod profile;

/// **Whether this crate, the rasteriser's, was compiled with debug
/// assertions** — M92/T92.25 (R-g-feat-5, R-g-deps-6).
///
/// It is the one thing a build can read about its own dev profile, and it
/// is `true` in the build Cargo gives an application by default: the
/// canvas unoptimised, with std's checks inside every slice operation of
/// its inner loops. `docs/results-frame-cost.md` ("A consumer's dev
/// build") has what that costs. A library cannot set a profile, so the
/// window crate reads this and says so once at start, naming the lines to
/// copy (`fulgurite_winit::hooks`' neighbour, `dev_profile_hint`).
///
/// `false` in every build this workspace makes by default: its own
/// manifest carries the lines. `tests/debug_assertions.rs` holds that,
/// and `just shell-debug-assertions` runs the suite with it `true`.
pub const DEBUG_ASSERTIONS: bool = cfg!(debug_assertions);
/// M32: `application(boot)` — the program described once.
pub mod program;
// M88/T88.3: a platform request on its way out to the window -- the
// owned `Outgoing` and `Payload` that `Host::take_requests` returns and
// `Session::take_requests` carries across the seam. A line comment, as
// `image`'s is: an outer doc joins the module's own and breaks its links.
pub mod request;
/// M36: a panic's report, and the host's recovery from it.
#[cfg(panic = "unwind")]
pub mod recover;
// Where a program's faces come from, and the stack a session is lent
// (M92/T92.10). Behind `session`, as the session it serves is.
#[cfg(feature = "session")]
pub mod fonts;
// What a renderer keeps of the text it draws: glyph coverage and each
// run's placements, filled through the core's `TextPaint` (M92/T92.16).
// Ungated: the software canvas draws text for any painter.
pub mod glyphs;
// A running application with its type erased: what a window drives,
// and what a hot library hands the loader (M37/T37.1). Behind `session`:
// it measures with the fonts object it is lent, whose fontdue
// implementor is `fonts`'s (M92/T92.16).
#[cfg(feature = "session")]
pub mod session;
/// M83/T83.4: a program's custom shaders, as data — the table a host
/// holds and a backend is handed. Ungated: `ShaderTable` exists, empty,
/// without `shader`, so `Session` and `Backend` keep one shape.
pub mod shader;
pub mod software;
pub mod svg;
#[cfg(feature = "fonts")]
pub mod text;
// M90/T90.6: a program's tray, declared as data (`TraySpec`), and what a
// window is handed of it across the session seam (`TrayModel`). A line
// comment, as `image`'s is: an outer doc joins the module's own.
pub mod tray;
// M84/T84.8: a video's producer -- `VideoFeed`, the subscription job that
// paces it, and behind `image` the reference `GifFeed`. A line comment,
// as `image`'s is: an outer doc joins the module's own and breaks its links.
pub mod video;

/// **Whole-tree cascades a host has run** — M64/T64.7
/// ([`Host::sheet_cascades`]): how many, and the main-table nodes they
/// cascaded in all. A stylesheet set, a palette changed, a key's sheet
/// re-asked, or the `@media` blocks that match changed; never a frame on
/// its own.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SheetCascades {
    pub sheets: u64,
    pub nodes: u64,
}

impl SheetCascades {
    pub(crate) fn count(&mut self, nodes: usize) {
        self.sheets += 1;
        self.nodes += nodes as u64;
    }
}

/// What the shadow oracle has compared, and the first place a bounded
/// frame disagreed with the whole-tree one — M34/T34.1.
#[cfg(feature = "shadow-oracle")]
#[derive(Clone, Copy, Debug, Default)]
pub struct Shadow {
    /// Frames compared. Zero means the oracle never ran — a drive that
    /// asserts "no divergence" must assert this is not zero first.
    pub compared: u64,
    /// Of those, frames the idle fast path skipped — M53/T53.3. Printed
    /// beside `compared` by every drive, so a run in which nothing was
    /// skipped cannot pass as one in which skipping was checked.
    pub skipped: u64,
    pub first: Option<Divergence>,
}

/// Where a bounded frame first differed from the whole-tree one.
#[cfg(feature = "shadow-oracle")]
#[derive(Clone, Copy, Debug)]
pub struct Divergence {
    pub frame: u64,
    pub node: u32,
    /// Which part of the node's state differed, from `NodeState`:
    /// `size`, `pos`, `colour`, `font`, `shape`, `fill`, `disabled`,
    /// `constraints`, `input` (pressed, hovered, focused) or `mix`
    /// (`paint_mix`) — every field, grouped as [`state_divergence`] says
    /// (M96/T96.10) — or `paint` when the states agreed and the painted
    /// lists did not: state a widget keeps for itself (M41/T41.2).
    pub field: &'static str,
}

/// Which part of two `NodeState`s differs, as the shadow oracle names it
/// in [`Divergence::field`]; `None` when they agree.
///
/// **Every field, by construction** — M96/T96.10 (R-j-shell-3). Both
/// states are destructured without `..`, so a field added to `NodeState`
/// does not compile here until it is compared. Before T96.10 this named
/// ten of twenty-three; a divergence in any other fell through to the
/// list comparison as `paint`, against the wrong node, or was not
/// reported at all when it reached no list (`constraints`, `disabled`).
/// `tests/shadow.rs` plants a difference in each field.
#[cfg(feature = "shadow-oracle")]
pub fn state_divergence(a: &fulgurite::NodeState, b: &fulgurite::NodeState) -> Option<&'static str> {
    let fulgurite::NodeState {
        constraints,
        size,
        pos,
        fg,
        bg,
        radius,
        font_size,
        font_weight,
        shadow,
        shadow_color,
        shadow_offset,
        pad,
        pressed,
        hovered,
        focused,
        focus_ring,
        border_color,
        border_width,
        disabled,
        line_height,
        text_look,
        fill,
        paint_mix,
    } = *a;
    let o = b;
    // The order is the names': `size` and `pos` first, because a leaf that
    // grew moves its siblings and grows its ancestors, and those are what
    // a reader looks at first.
    Some(if size != o.size {
        "size"
    } else if pos != o.pos {
        "pos"
    } else if bg != o.bg || fg != o.fg || border_color != o.border_color || shadow_color != o.shadow_color {
        "colour"
    } else if font_size != o.font_size
        || font_weight != o.font_weight
        || line_height != o.line_height
        || text_look != o.text_look
    {
        "font"
    } else if radius != o.radius
        || pad != o.pad
        || focus_ring != o.focus_ring
        || border_width != o.border_width
        || shadow != o.shadow
        || shadow_offset != o.shadow_offset
    {
        "shape"
    } else if fill != o.fill {
        "fill"
    } else if disabled != o.disabled {
        "disabled"
    } else if constraints != o.constraints {
        "constraints"
    } else if pressed != o.pressed || hovered != o.hovered || focused != o.focused {
        "input"
    } else if paint_mix != o.paint_mix {
        "mix"
    } else {
        return None;
    })
}

/// The oracle's buffers, kept across frames — M41/T41.2.
#[cfg(feature = "shadow-oracle")]
#[derive(Default)]
// bound: every field is cleared and refilled at each shadow check, so its capacity is one tree's
struct ShadowScratch {
    list: DisplayList,
    live: Vec<bool>,
    before: Vec<u64>,
    after: Vec<u64>,
}

/// `FULGURITE_SHADOW_TALLY`'s writer — see `Host::shadow_check`. `None` is
/// a compared frame, `Some` a host's first divergence.
#[cfg(feature = "shadow-oracle")]
fn shadow_tally(d: Option<&Divergence>) {
    use std::io::Write;
    static FILE: std::sync::OnceLock<Option<std::sync::Mutex<std::fs::File>>> =
        std::sync::OnceLock::new();
    let Some(file) = FILE.get_or_init(|| {
        let path = std::env::var_os("FULGURITE_SHADOW_TALLY")?;
        let f = std::fs::OpenOptions::new().create(true).append(true).open(path).ok()?;
        Some(std::sync::Mutex::new(f))
    }) else {
        return;
    };
    let line = match d {
        None => "c\n".to_string(),
        Some(d) => {
            let exe = std::env::current_exe().ok();
            let exe = exe.as_ref().and_then(|p| p.file_name()).and_then(|n| n.to_str()).unwrap_or("?");
            let thread = std::thread::current();
            let thread = thread.name().unwrap_or("?").replace(' ', "_");
            format!("d {exe} {thread} {} {} {}\n", d.frame, d.node, d.field)
        }
    };
    if let Ok(mut f) = file.lock() {
        // A trace line that cannot be written is dropped, not fatal.
        f.write_all(line.as_bytes()).ok();
    }
}

/// Which table indices `node(i)` answers for with a node of their own,
/// rather than with an enclosing container standing in for a branch that
/// is not laid out. The rule `fulgurite_agent::live_nodes` documents:
/// a stand-in is the same object, and the same kind, as its parent's.
#[cfg(feature = "shadow-oracle")]
fn shadow_live(root: &dyn Node, table: &[fulgurite::desc::NodeDesc], out: &mut Vec<bool>) {
    let ident = |n: &dyn Node| (n as *const dyn Node as *const (), n.kind_name());
    out.clear();
    out.resize(table.len(), true);
    for (i, d) in table.iter().enumerate() {
        if d.parent == fulgurite::NO_PARENT {
            continue;
        }
        let p = d.parent as usize;
        out[i] = out[p] && ident(root.node(i)) != ident(root.node(p));
    }
}

/// Each live leaf's own paint, hashed — the journal's per-node signature
/// (`fulgurite_agent`'s `measure_into`), in logical units. A container
/// signs nothing here: its own paint is resolved into `NodeState`, which
/// the oracle compares field by field.
#[cfg(feature = "shadow-oracle")]
fn sign_leaves(
    root: &dyn Node,
    table: &[fulgurite::desc::NodeDesc],
    live: &[bool],
    states: &[NodeState],
    list: &mut DisplayList,
    out: &mut Vec<u64>,
) {
    out.clear();
    out.resize(table.len(), 0);
    list.clear();
    list.set_bounds(None);
    for (i, d) in table.iter().enumerate() {
        if d.child_count == 0 && live[i] {
            let from = list.len();
            // As the journal does: a leaf's own fade in its sign (M63/T63.4).
            fulgurite::ops::paint_child(root.node(i), states, i, list);
            out[i] = list.hash_from(from);
        }
    }
}

/// [`Host`]'s frame driver: sixteen overlays (M92/T92.34; a menu inside a
/// menu inside a modal is four overlays deep) and an input queue on the
/// heap, whose capacity the program gives ([`Host::set_input_capacity`],
/// `Program::input_queue`; M92/T92.99). It was sixty-four events inline,
/// a constant of this alias.
pub type HostDriver<R, I> =
    fulgurite::driver::Driver<R, I, fulgurite::overlay::Overlays<16>, Vec<fulgurite::Event>>;

/// What a [`Host`] lends its driver for one call.
macro_rules! parts {
    ($s:ident) => {
        fulgurite::driver::Parts {
            app: &mut $s.app,
            styles: &mut $s.styles,
            states: &mut $s.states,
            input: &mut $s.input,
            palette: &mut $s.palette,
            size: $s.size,
            scale: $s.scale,
            insets: $s.insets,
        }
    };
}

/// A [`Host`]'s own points in the frame's order, over its fields
/// (`hooks.rs`). `$since` is when the stage now running began.
macro_rules! hooks {
    ($s:ident, $since:expr) => {
        hooks::HostHooks {
            inbox: &mut $s.inbox,
            ledger: &mut $s.ledger,
            spawner: &mut $s.spawner,
            unspawned: &mut $s.unspawned,
            unknown_kind: &mut $s.unknown_kind,
            refusals: &mut $s.refusals,
            answer_changed: &mut $s.answer_changed,
            view_watch: &$s.view_watch,
            view_seen: &mut $s.view_seen,
            view_pending: &mut $s.view_pending,
            running: &mut $s.running,
            unstarted: &mut $s.unstarted,
            sub_started: &mut $s.sub_started,
            sub_stopped: &mut $s.sub_stopped,
            sheet: &mut $s.sheet,
            #[cfg(feature = "lint")]
            sheet_findings: &mut $s.sheet_findings,
            sheet_source: &$s.sheet_source,
            media_source: &$s.media_source,
            composed: &mut $s.composed,
            sheet_key: &mut $s.sheet_key,
            palette_key: &mut $s.palette_key,
            fill_table: &mut $s.fill_table,
            fills_source: &$s.fills_source,
            refill: false,
            on_key: $s.on_key,
            on_menu: $s.on_menu,
            on_theme: $s.on_theme,
            on_navigate: $s.on_navigate,
            menu: $s.menu,
            tray: $s.tray,
            quit: &mut $s.quit,
            passes: &mut $s.passes,
            stages: &mut $s.stages,
            since: $since,
            #[cfg(feature = "shadow-oracle")]
            shadow: &mut $s.shadow,
            #[cfg(feature = "shadow-oracle")]
            shadow_scratch: &mut $s.shadow_scratch,
            #[cfg(feature = "shadow-oracle")]
            frame: $s.frame,
            #[cfg(feature = "shadow-oracle")]
            density: $s.driver.density(),
        }
    };
}

/// A running application: the tree, its parallel arrays, the frame
/// driver with its input queue, and the frame's display list.
pub struct Host<A: App, R: Retention = Incremental, I: Invalidation = fulgurite::Boundaries<256>> {
    pub app: A,
    /// Results produced off the frame loop — M28/T28.2.
    ///
    /// Drained in [`Host::pump_with`], immediately before
    /// [`App::update`] runs, so a message and the bindings that present
    /// it settle in the **same** frame. Draining after `update` would
    /// show every deferred result one frame late, which is the class of
    /// bug `docs/layout-and-storage-decisions.md` §1 exists to prevent
    /// for synchronous state.
    ///
    /// An application that defers nothing has `Msg = Never`, so this is
    /// an inbox of an uninhabited type: the channel exists, nothing can
    /// be put in it, and the drain is a `try_recv` that always answers
    /// empty.
    pub inbox: fulgurite::inbox::Inbox<A::Msg>,
    /// An answer applied by [`Host::answer`] changed something —
    /// M88/T88.3. The next pump ORs it into the drains' change flag
    /// before the idle-skip check, and [`Host::more_deferred`] reports
    /// it, so the window asks for the frame that shows it.
    answer_changed: bool,
    /// Answers [`App::answered`] did not model (`None`). Monotonic.
    unmodelled_answers: usize,
    /// The nodes whose table entry carries `NodeDesc::WATCHES_VIEW` —
    /// M85/T85.3, scanned from `SUB_TABLE` once, in [`Host::new`]. Empty
    /// for a tree with no such node, which then pays one empty-slice
    /// check per frame and nothing per node.
    // bound: the tree's watched nodes, scanned once from `SUB_TABLE`
    view_watch: Vec<u32>,
    /// Whether each of `view_watch`'s nodes was in view at the
    /// last `place`, by position in that list. Starts `false`, so a node
    /// in view on the first frame hears `true` and one never shown hears
    /// nothing.
    // bound: one per watched node, beside `view_watch`
    view_seen: Vec<bool>,
    /// Visibility changes the last `place` found and the next pump
    /// delivers, as `(node, visible)` — data, no `fn` pointer, so nothing
    /// here outlives a swap. While it is non-empty
    /// [`Host::next_deadline_ms`] answers `Some(0.0)`, which is what asks
    /// a waiting window for that pump.
    // bound: drained every frame, at most one entry per watched node between drains
    view_pending: Vec<(u32, bool)>,
    /// Where deferred work runs — M28/T28.3.
    ///
    /// `dyn` at the shell, which `docs/plan-agent-parity.md`'s appendix
    /// settled: never a widget field, never a fourth type parameter on
    /// `Host`. `None` until a shell installs one, and a spawn without a
    /// spawner is refused and counted rather than silently dropped —
    /// see [`Host::spawn`].
    spawner: Option<Box<dyn fulgurite::spawn::Spawner<A::Msg>>>,
    /// Timer firings coalesced for want of outbox room, over this host's
    /// life — M47/T47.2. [`Host::timer_coalesced`].
    timer_coalesced: u64,
    /// Every job spawned and not yet landed — M47/T47.3. Its length is
    /// the in-flight count ([`Host::in_flight`]).
    // bound: one entry per job in flight, removed as it lands
    ledger: fulgurite::spawn::Ledger<A::Msg>,
    /// Spawns refused for want of a spawner. Counted for the same reason
    /// the inbox counts refusals: a silent drop is the failure a gate
    /// exists to make visible.
    unspawned: usize,
    /// What the application's own tables had refused as of the last
    /// pump — M92/T92.36. [`Host::refusals`].
    refusals: fulgurite::deferred::Refusals,
    /// How many threads the window's pool may start, when the program
    /// said — M92/T92.36. [`Host::pool`].
    workers: Option<Workers>,
    /// Descriptors whose `(kind, step)` the loaded build does not
    /// recognise — M28/T28.4, `docs/plan-tasks.md` §2.1's stability
    /// rule.
    unknown_kind: usize,
    /// What the host has already started — M28/T28.10. Diffed each frame
    /// against what the application declares.
    // bound: the subscriptions the application declares, diffed each frame
    running: Vec<(u64, u64)>,
    /// The part of `running` whose job never started (M94/T94.24,
    /// R-h-close-41): `job_for` had none, or no spawner was installed.
    /// Listed in `running` so the diff does not ask again every frame
    /// (a refusal is reported once), and kept here so it is neither
    /// counted running nor counted stopped. [`Host::set_spawner`] takes
    /// back the ones that have a job, so they start on the next frame.
    // bound: declared subscriptions that have no job, at most one each
    unstarted: Vec<(u64, u64)>,
    /// Subscriptions started and stopped, since the host was made. A
    /// test reads the pair; a start that repeats every frame is the
    /// defect the diff exists to prevent, and a counter is how it
    /// becomes visible.
    sub_started: usize,
    sub_stopped: usize,
    // bound: one per node of the tree, sized at construction
    pub styles: Vec<Style>,
    // bound: one per node of the tree, sized at construction
    pub states: Vec<NodeState>,
    // bound: rebuilt every frame (cleared, then refilled), so its capacity is the largest frame's
    pub list: DisplayList,
    /// Focus, pointer capture and modifier state.
    ///
    /// One field since M14/T14.1. It was `focus` and `capture` as
    /// separate fields, and modifier tracking would have made a third —
    /// three things for a session recording to snapshot, and three
    /// places for `dispatch` to disagree with the host.
    ///
    /// `capture` is the node that owns the current pointer gesture
    /// (M11/T11.2): set when a node consumes a `PointerDown`, cleared on
    /// the release. While it is set, moves go straight to that node and
    /// nothing walks — which is what lets a slider keep tracking after
    /// the pointer has left it without reinstating the per-motion
    /// ancestor walk M9 refused.
    pub input: fulgurite::event::InputState,
    /// **The frame's order, and the state it keeps between frames** —
    /// M92/T92.34 (`docs/seams-decision.md` §1).
    ///
    /// [`Host::pump_with`] and [`Host::tick`] are this driver's `pump`
    /// and `tick`, with this host's fields lent to it and `hooks.rs` as
    /// its hooks. It holds what was this struct's until T92.34: the
    /// input queue, the overlays the last paint deferred (M24/T24.2:
    /// sixteen, and a full sink refuses rather than dropping silently),
    /// the retention `R` and the invalidation `I`, the wheel-end,
    /// hover-intent and long-press clocks, the touch that drives the
    /// pointer, whether an arena still owes the cascade a pass, and the
    /// last frame's damage and marks.
    ///
    /// `R` is a type parameter rather than a feature so `Rebuild` stays
    /// available in the same binary as the oracle every incremental gate
    /// is compared against (`docs/plan-architecture-v2.md` M8b). `I` is a
    /// second one for the same reason (`docs/plan-invalidation.md`
    /// T16.7): `Everything` is the whole-tree walk *and* the oracle a
    /// bounded walk is checked against. It defaults to `Boundaries<256>`
    /// since M34/T34.2 — the type the window runs by default
    /// (`session::DefaultInval`, chosen per program since M55/T55.4) — so
    /// a headless `Host<A>` and a window draw with one strategy.
    // bound: its widget states are one per node of the tree, and its input queue is a fixed ring
    pub driver: HostDriver<R, I>,
    /// Surface size in **physical** pixels — what a window reports.
    size: (u32, u32),
    /// Physical pixels per logical pixel (M10b).
    ///
    /// Everything above the renderer is logical: constraints, `Style`,
    /// `NodeState`, hit testing and every bound an agent reports. Only
    /// the display list is physical, produced by wrapping the painter in
    /// `Scaled`. Without this the framework laid out against *physical*
    /// pixels, so a window rendered half-size on a 2x display and a
    /// 24-logical-pixel accessibility floor was measured against numbers
    /// twice too large.
    ///
    /// **The monitor's scale times the application's zoom** since
    /// M104/T104.9 (issue #13): [`Host::set_scale`] sets the first,
    /// [`program::Program::scale_factor`] the second.
    scale: f32,
    /// The display's scale, as a shell last said ([`Host::set_scale`]) —
    /// M104/T104.9.
    monitor: f32,
    /// The application's zoom, from [`program::Program::scale_factor`]'s
    /// function of the state, clamped ([`zoom_of`]) — M104/T104.9. 1.0
    /// for a program that names none.
    zoom: f32,
    /// [`program::Program::scale_factor`]'s function — M104/T104.9.
    zoom_key: Option<fn(&A) -> f32>,
    /// What the platform covers at each edge, physical px — M92/T92.53
    /// ([`Host::set_insets`]).
    insets: [u32; 4],
    frame: u64,
    last_layout_ns: u64,
    last_place_ns: u64,
    last_paint_ns: u64,
    /// Passes run since construction — M53/T53.0. See [`Host::pass_counts`].
    passes: frame_cost::PassCounts,
    /// The last pump's stages and whole — M53/T53.1. See [`Host::stage_timings`].
    stages: frame_cost::StageTimes,
    /// The last stylesheet applied — M25/T25.2.
    ///
    /// Kept because the cascade consumes a sheet and keeps only its
    /// answer, so nothing afterwards could say which rule did nothing.
    /// `Rule` is `Copy`, and a sheet is set, not pumped.
    ///
    /// A `SheetBuf` since M62/T62.7a: sorted when it is taken, with what
    /// it names beside it, so the driver is handed it on a pointer move
    /// without a walk.
    // bound: the sheet as last set, replaced whole
    sheet: fulgurite::style::SheetBuf,
    /// What [`fulgurite::style::lint_sheet_deep`] found in `sheet`:
    /// rules whose selector matches nothing, or that set only fields no
    /// matched node reads. The agent reports them as `W1010`.
    #[cfg(feature = "lint")]
    // bound: the last sheet's findings, replaced on each `set_stylesheet`
    sheet_findings: Vec<fulgurite::style::SheetFinding>,
    /// The palette every look is resolved against — M25/T25.3.
    ///
    /// Data, swapped at runtime by [`Host::set_palette`], and handed to
    /// `layout` through [`fulgurite::LayoutCx::with_palette`]. `Palette::LIGHT` until
    /// set.
    palette: fulgurite::style::Palette,
    /// The fill table as the program wrote it — M82/T82.3, kept so
    /// [`Host::set_palette`] can re-resolve its role-named stops. What
    /// paint reads is the resolved copy in the frame list
    /// (`DisplayList::fills`), which [`Host::fills`] answers.
    // bound: the sheet's fill table, replaced with it
    fill_table: Vec<fulgurite::style::Fill>,
    /// The program's shader table — M83/T83.4 ([`Host::set_shaders`]).
    /// Never read by the frame: a backend gets it through
    /// `Session::shaders`. Empty for a host built with [`Host::new`].
    #[cfg(feature = "shader")]
    shaders: &'static [shader::ShaderDesc],
    /// Where the sheet comes from — M32 (`docs/plan-program.md`).
    ///
    /// Set by [`program::Program::host`], and re-asked by
    /// [`Host::adopt`], so a swapped-in application is styled by the
    /// same description that styled the first one. `None` for a host
    /// built with [`Host::new`] directly, which is styled only by what
    /// its caller sets.
    sheet_source: Option<std::rc::Rc<dyn program::Sheet<A>>>,
    /// Where the `@media` blocks come from — M64/T64.7, set by
    /// [`program::Program::host`] and re-asked wherever the sheet source
    /// is. `None`: the blocks [`Host::set_media`] last set, if any.
    media_source: Option<std::rc::Rc<dyn program::MediaSource<A>>>,
    /// A live program's fill table — M102/T102.4, set by
    /// [`program::Program::host`] for a program that read its `@fills`
    /// live, and re-asked wherever the media source is.
    fills_source: Option<program::FillsSource>,
    /// The sheet as given, the media blocks, which of them match the
    /// window, and the whole-tree cascades counted — M64/T64.7. The sheet
    /// in force, `sheet`, is composed from it.
    composed: hooks::Composed,
    /// The program's boot — M49/T49.4. Set by [`program::Program::host`]
    /// beside the sheet source, and what `Host::reload` rebuilds
    /// through: the one construction path, in process as in a window
    /// swap. `None` for a host built with [`Host::new`] directly.
    boot: Option<program::Boot<A>>,
    /// The key [`program::Program::style_by`] re-asks the sheet source
    /// on — M60/T60.2. `None` for a sheet that changes only on `adopt`.
    sheet_key: Option<Box<dyn program::SheetKey<A>>>,
    /// The key [`program::Program::palette_by`] re-asks the palette on —
    /// M92/T92.32. `None` for a palette only [`Host::set_palette`]
    /// changes.
    palette_key: Option<Box<dyn program::PaletteKey<A>>>,
    /// The key [`program::Program::page_by`] re-asks the page on —
    /// M92/T92.94. `None` for a page that is a constant.
    page_key: Option<Box<dyn program::PageKey<A>>>,
    /// What that key last answered: [`Host::page`].
    page: Option<fulgurite::Color>,
    /// The page the surface was last owed whole at — M96/T96.5
    /// (R-j-shell-1): `None` until the first pump, which paints every
    /// pixel anyway. [`Host::ask_page`] compares [`Host::page`] with it
    /// after every pump, so a page that moved by any path (the page's
    /// key, the palette's key, `on_theme`, `set_palette`, an adopted
    /// application) owes the whole surface once.
    painted_page: Option<Option<fulgurite::Color>>,
    /// [`Host::set_palettes`]: the palettes `app.setPalette` selects by
    /// name — M62/T62.3.
    palettes: &'static [(&'static str, fulgurite::style::Palette)],
    /// [`Host::set_page_from_palette`] — M62/T62.3.
    page_from_palette: bool,
    /// [`program::Program::on_theme`]'s hook — M92/T92.94.
    on_theme: Option<program::ThemeHook<A>>,
    /// [`program::Program::on_navigate`]'s hook — M104/T104.20.
    on_navigate: Option<program::NavigateHook<A>>,
    /// [`program::Program::on_resize`]'s hook — M104/T104.11.
    on_resize: Option<program::ResizeHook<A>>,
    /// The viewport `on_resize` was last told, so it is told a change
    /// once: `None` until it is first told.
    told_view: Option<(f32, f32, f32, bool)>,
    /// [`program::Program::on_lifecycle`]'s hook — M92/T92.54.
    on_lifecycle: Option<program::LifecycleHook<A>>,
    /// How many of each [`program::Lifecycle`] this host was told:
    /// suspended, resumed, low memory ([`Host::lifecycle_seen`]).
    lifecycle_seen: [u32; 3],
    /// [`program::Program::on_key`]'s hook — M60/T60.1.
    on_key: Option<program::KeyHook<A>>,
    /// [`program::Program::on_menu`]'s hook — M90/T90.4. `None` means no
    /// node is ever asked [`Node::take_menu`].
    /// Held as [`menu_hook::OnMenu`], whose only call checks the chosen
    /// entry's mask (M100/T100.7).
    on_menu: Option<menu_hook::OnMenu<A>>,
    /// [`program::Program::menu`]'s sections and enabled function —
    /// M90/T90.5: the accelerator table. `None` means no key is matched.
    menu: Option<program::ProgramMenu<A>>,
    /// [`program::Program::tray`]'s spec — M90/T90.6. Read by
    /// [`Host::tray_model`] and [`Host::tray_enabled`], which is what the
    /// session's `tray_model` and `menu_state` ask. `None` means no tray.
    tray: Option<tray::TraySpec<A>>,
    /// The key hook answered [`program::KeyOutcome::Quit`] — M60/T60.1.
    quit: bool,
    #[cfg(feature = "shadow-oracle")]
    shadow: Shadow,
    /// The oracle's retained buffers — M41/T41.2.
    #[cfg(feature = "shadow-oracle")]
    shadow_scratch: ShadowScratch,
    /// The panic the last guarded entry caught, until `retry` — M36.
    #[cfg(panic = "unwind")]
    failure: Option<recover::PanicReport>,
    /// The modifiers posted last while the screen was up, which a session
    /// refuses as it refuses every post — M95/T95.5 (R-i-close-6).
    /// [`Host::retry`] hands them to the host, so a retry by `app.retry`
    /// carries a modifier released under the screen as a retry by R does.
    #[cfg(panic = "unwind")]
    held_mods: Option<fulgurite::event::Mods>,
    /// The application's source directory, for the report's application
    /// frame — M36. `application(..)` records it; a test sets it.
    source_root: Option<&'static str>,
    /// Jobs a boot function returned before any spawner existed. Started
    /// by [`Host::set_spawner`]; see [`Host::hold_until_spawner`].
    // bound: jobs a boot returned before a spawner existed, drained once by `set_spawner`
    held: Vec<fulgurite::spawn::Job<A::Msg>>,
}

/// **A dropped host stops what it started** -- M94/T94.24, R-h-close-39.
///
/// Every job in the ledger is told to stop (`Ledger::stop_all`), so its
/// `Sender::is_stopped` answers true and a body written to the book's
/// contract returns. A window's hot swap drops the old session's host
/// (the new build declares its own subscriptions and starts them
/// itself); before this, nothing stopped the old ledger, and every swap
/// leaked one thread per running subscription, outside the new pool's
/// `long_cap`. A swap reads [`Host::reissuable`] before the drop, so the
/// work it re-issues is not lost to this. A sender the application holds
/// itself ([`Host::sender`], D6) is not in the ledger and is not told:
/// the inbox it fed is gone, so its sends fail from here on.
impl<A: App, R: Retention, I: Invalidation> Drop for Host<A, R, I> {
    fn drop(&mut self) {
        self.ledger.stop_all();
    }
}

impl<A: App, R: Retention, I: Invalidation> Host<A, R, I> {
    /// This host's invalidation strategy, by name: `type_name::<I>()`,
    /// e.g. `fulgurite::invalidate::Boundaries<256>` — M42/T42.1.
    ///
    /// What the agent's `app.diagnostics` reports as `process.strategy`,
    /// so a drive can check the strategy of the process it drove rather
    /// than trusting a label it set for itself (R18-F1). Read from the
    /// type parameter, not from a feature: the parameter is what the host
    /// actually runs.
    pub fn strategy(&self) -> &'static str {
        core::any::type_name::<I>()
    }

    /// Install the program's sheet, and keep its source so a later
    /// [`Host::adopt`] can re-ask it — M32.
    pub fn set_sheet_source(&mut self, source: std::rc::Rc<dyn program::Sheet<A>>) {
        let sheet = source.sheet(&self.app);
        self.sheet_source = Some(source);
        if !sheet.is_empty() {
            self.set_stylesheet(&sheet);
        }
    }

    /// Re-ask the sheet source whenever `key` changes — M60/T60.2,
    /// installed by [`program::Program::style_by`]. Asked once here, so
    /// the value the sheet was just built from is the one a change is
    /// measured against.
    pub fn set_sheet_key(&mut self, mut key: Box<dyn program::SheetKey<A>>) {
        let _ = key.changed(&self.app);
        self.sheet_key = Some(key);
    }

    /// Re-ask the palette whenever `key` changes — M92/T92.32, installed
    /// by [`program::Program::palette_by`]. Asked once here, and the
    /// palette it answers is set, so a host starts under the palette its
    /// boot state names and a change is measured from that value.
    ///
    /// After this, every pump asks the key after `App::update` and
    /// before layout (the after-update hook, `hooks.rs`), and
    /// [`Host::adopt`], `restore` and `reload` ask it for the application
    /// they install. [`Host::set_palette`] still works, and stands until
    /// the key's value next changes.
    pub fn set_palette_key(&mut self, mut key: Box<dyn program::PaletteKey<A>>) {
        if let Some(palette) = key.changed(&self.app) {
            self.set_palette(palette);
        }
        self.palette_key = Some(key);
    }

    /// **A page keyed on the application's state** — M92/T92.94
    /// (R-g-close-26), installed by [`program::Program::page_by`]. Asked
    /// once here, so a host starts on the page its boot state names.
    ///
    /// After this, every pump asks the key once the frame is painted, and
    /// [`Host::adopt`], `restore` and `reload` ask it for the application
    /// they install. A new answer is [`Host::page`]'s from then on, and
    /// the whole surface is owed ([`Host::repaint_all`]): the page shows
    /// wherever no node paints, which is no node's damage.
    pub fn set_page_key(&mut self, mut key: Box<dyn program::PageKey<A>>) {
        self.page = key.changed(&self.app).or(self.page);
        self.page_key = Some(key);
    }

    /// **The page this host's state names**, when its program keyed one
    /// ([`program::Program::page_by`]); `None` for a host whose page is
    /// whatever its driver clears with. A session answers this before its
    /// own constant (`Session::page`, behind `session`), and a window asks the
    /// session at every present, so a theme switch reaches the clear
    /// colour on the frame that made it.
    pub fn page(&self) -> Option<fulgurite::Color> {
        if self.page_from_palette {
            return Some(self.palette.page);
        }
        self.page
    }

    /// The palettes this host answers to by name — M62/T62.3, what the
    /// agent's `app.setPalette { name }` selects from;
    /// [`fulgurite::style::Palette::NAMED`] until
    /// [`Host::set_palettes`] (`Program::palettes`) names others.
    pub fn palettes(&self) -> &'static [(&'static str, fulgurite::style::Palette)] {
        self.palettes
    }

    /// Name the palettes `app.setPalette` selects from — M62/T62.3,
    /// installed by `Program::palettes`. Changes no palette in force.
    pub fn set_palettes(&mut self, palettes: &'static [(&'static str, fulgurite::style::Palette)]) {
        self.palettes = palettes;
    }

    /// **The page is the palette's `page` role** — M62/T62.3, installed by
    /// `Program::page_from_palette`: [`Host::page`] answers
    /// the palette in force's `page`, and a change of it owes the whole
    /// surface, as a keyed page does — by whatever path the palette
    /// changed: [`Host::set_palette`], the palette's key after a handler or
    /// `on_theme` (M96/T96.5, R-j-shell-1), or an adopted application.
    pub fn set_page_from_palette(&mut self, on: bool) {
        self.page_from_palette = on;
        if on {
            self.page_key = None;
        }
    }

    /// Ask the page's key, and owe the whole surface when the page in
    /// force ([`Host::page`]) is not the one the surface was last owed at.
    /// After `App::update`, like the palette's, but outside the frame's
    /// hooks: nothing in layout or paint reads the page, and the retained
    /// history it resets is the driver's.
    ///
    /// **Whatever moved it** — M96/T96.5 (R-j-shell-1). The page's own key
    /// was the only path asked here; a page that is the palette's
    /// (`Program::page_from_palette`) moved when the palette's key, asked
    /// in the after-update hook, assigned a palette, and nothing owed the
    /// surface: every pixel no node covers kept the old page. So the
    /// comparison is with the page last painted, not with the key's last
    /// answer, and covers every path at once.
    fn ask_page(&mut self) {
        if let Some(page) = self.page_key.as_mut().and_then(|k| k.changed(&self.app)) {
            self.page = Some(page);
        }
        let now = self.page();
        match self.painted_page {
            Some(was) if was != now => {
                self.painted_page = Some(now);
                self.repaint_all();
            }
            Some(_) => {}
            None => self.painted_page = Some(now),
        }
    }

    /// The hook the desktop's theme runs — M92/T92.94, installed by
    /// [`program::Program::on_theme`]. Until one is installed an
    /// [`Event::Theme`] changes nothing.
    pub fn set_on_theme(&mut self, hook: program::ThemeHook<A>) {
        self.on_theme = Some(hook);
    }

    /// The hook a request to go back or forward runs — M104/T104.20
    /// (issue #23), installed by [`program::Program::on_navigate`]. Until
    /// one is installed an [`Event::Navigate`] changes nothing.
    pub fn set_on_navigate(&mut self, hook: program::NavigateHook<A>) {
        self.on_navigate = Some(hook);
    }

    /// The hook the window's size runs — M104/T104.11 (#16), installed by
    /// [`program::Program::on_resize`]. Told the viewport at the start of
    /// the next pump, and after that at the start of each pump that finds
    /// it changed.
    pub fn set_on_resize(&mut self, hook: program::ResizeHook<A>) {
        self.on_resize = Some(hook);
        self.told_view = None;
    }

    /// **Tell `on_resize` a viewport it has not been told** — M104/T104.11.
    /// At the start of a pump, so what the hook writes is in the state
    /// `App::update_marked` and the after-update keys read in that pump.
    /// Whether the hook handled it. A changed size or scale has already
    /// reset retention (the next frame is a full layout); a `Handled`
    /// answer marks the tree as well, which a change of scheme alone does
    /// not reset.
    fn tell_view(&mut self) -> bool {
        let Some(hook) = self.on_resize else { return false };
        let v = self.composed.view;
        let now = (v.width, v.height, v.scale, v.dark);
        if self.told_view == Some(now) {
            return false;
        }
        self.told_view = Some(now);
        match hook(self.app.state_mut(), v) {
            program::KeyOutcome::Ignored => false,
            program::KeyOutcome::Handled => {
                self.driver.invalidation.mark_all();
                true
            }
            program::KeyOutcome::Quit => {
                self.quit = true;
                self.driver.invalidation.mark_all();
                true
            }
        }
    }

    /// The hook the lifecycle runs — M92/T92.54, installed by
    /// [`program::Program::on_lifecycle`].
    pub fn set_on_lifecycle(&mut self, hook: program::LifecycleHook<A>) {
        self.on_lifecycle = Some(hook);
    }

    /// **Tell the application where it is in its lifecycle** —
    /// M92/T92.54 (R-g-mob-9). Counted ([`Host::lifecycle_seen`]), then
    /// handed to the program's hook, now, with the state. Whether to draw
    /// again: the hook answered `Handled` or `Quit`, and everything is
    /// marked, because a hook may write any state; `false` with no hook,
    /// unless a suspend cancelled a touch that was down (its cancel is
    /// queued for the next frame).
    pub fn lifecycle(&mut self, l: program::Lifecycle) -> bool {
        let k = match l {
            program::Lifecycle::Suspended => 0,
            program::Lifecycle::Resumed => 1,
            program::Lifecycle::LowMemory => 2,
        };
        self.lifecycle_seen[k] = self.lifecycle_seen[k].saturating_add(1);
        // **A touch does not outlive its surface** (M102/T102.19). A
        // suspend takes the window away, and a lift that
        // arrives around it reaches no window, so the touch stayed primary
        // and every later tap was a second finger, dropped. The touch is
        // cancelled through the ordinary path, so the press, the capture,
        // the hover and the long press end as any cancelled touch's do.
        // The panic screen's recovery forgets it for the same reason
        // (M91/T91.37).
        let cancelled = if let (program::Lifecycle::Suspended, Some(id)) = (l, self.driver.primary_touch()) {
            self.post(Event::Touch { id, x: -1.0, y: -1.0, phase: fulgurite::event::TouchPhase::Cancel });
            true
        } else {
            false
        };
        let Some(hook) = self.on_lifecycle else { return cancelled };
        match hook(self.app.state_mut(), l) {
            program::KeyOutcome::Ignored => cancelled,
            program::KeyOutcome::Handled => {
                self.invalidate_all();
                true
            }
            program::KeyOutcome::Quit => {
                self.quit = true;
                self.invalidate_all();
                true
            }
        }
    }

    /// How many times this host was told each [`program::Lifecycle`]:
    /// `[suspended, resumed, low memory]` — `lifecycle` in
    /// `app.diagnostics`.
    pub fn lifecycle_seen(&self) -> [u32; 3] {
        self.lifecycle_seen
    }

    /// The hook for a key press no widget consumed — M60/T60.1,
    /// installed by [`program::Program::on_key`].
    pub fn set_on_key(&mut self, hook: program::KeyHook<A>) {
        self.on_key = Some(hook);
    }

    /// The hook a chosen menu entry runs — M90/T90.4, installed by
    /// [`program::Program::on_menu`]. Until one is installed no node is
    /// asked [`Node::take_menu`]
    /// and an [`Event::Menu`] goes nowhere.
    pub fn set_on_menu(&mut self, hook: program::MenuHook<A>) {
        self.on_menu = Some(menu_hook::OnMenu::new(hook));
    }

    /// The program's menu — M90/T90.5, installed by
    /// [`program::Program::menu`]: its entries' accelerators are matched
    /// against a key press no widget consumed, before the key hook.
    pub fn set_menu(&mut self, menu: program::ProgramMenu<A>) {
        self.menu = Some(menu);
    }

    /// The program's tray — M90/T90.6, installed by
    /// [`program::Program::tray`], so a hot swap's new session carries the
    /// new build's spec.
    pub fn set_tray(&mut self, spec: tray::TraySpec<A>) {
        self.tray = Some(spec);
    }

    /// Whether a tray spec is installed — M90/T90.6. Reads a field and
    /// runs no application code, so a session can skip the guarded
    /// [`Host::tray_enabled`] for a program with no tray.
    pub fn has_tray(&self) -> bool {
        self.tray.is_some()
    }

    /// **The tray, as owned data** — M90/T90.6
    /// ([`tray::TraySpec::model`]): its labels, tooltip and icon copied
    /// out, with their content hash. `None` without a tray. Reads the
    /// installed spec only; no application code runs.
    pub fn tray_model(&self) -> Option<tray::TrayModel> {
        self.tray.as_ref().map(tray::TraySpec::model)
    }

    /// **Which tray entries are enabled, now** — M90/T90.6: the spec's
    /// `enabled` function, called with the state. **Application code**,
    /// so a session asks it guarded (`Session::menu_state`). `&mut`
    /// because the state is reached through `App::state_mut`, as the
    /// accelerators reach `Program::menu`'s. `None` without a tray.
    pub fn tray_enabled(&mut self) -> Option<fulgurite::menu::MenuMask> {
        let spec = self.tray?;
        Some((spec.enabled)(self.app.state_mut()))
    }

    /// Whether the key hook asked to close — M60/T60.1. The window it
    /// came from closes on it (`Session::wants_quit`; since M89/T89.3 that
    /// ends the process only for a non-daemon program's primary window);
    /// nothing clears it.
    pub fn quit_requested(&self) -> bool {
        self.quit
    }

    /// Keep the program's boot, for `Host::reload` — M49/T49.4.
    pub fn set_boot(&mut self, boot: program::Boot<A>) {
        self.boot = Some(boot);
    }

    /// Keep a job until a spawner is installed — M32.
    ///
    /// Only for what a boot function returned: it runs before the window
    /// has installed its spawner, and a headless host may never install
    /// one. [`Host::spawn`] still *refuses* without a spawner, for the
    /// reason its rustdoc gives; a boot's jobs are the exception because
    /// they are known before the first frame and the spawner is known to
    /// be coming.
    pub fn hold_until_spawner(&mut self, job: fulgurite::spawn::Job<A::Msg>) {
        self.held.push(job);
    }

    /// What the last frame had marked — M29/T29.3. A narrowed frame and
    /// one that fell back to marking everything draw the same pixels;
    /// this is what tells them apart.
    pub fn last_marks(&self) -> fulgurite::invalidate::Marks {
        self.driver.last_marks()
    }

    /// Whether the last frame owed the arenas a cascade — M29/T29.4. Set
    /// by any binding write, narrowed or not, because nothing shows a
    /// binding cannot change a template's styles (§2.4).
    pub fn last_arenas_owed(&self) -> bool {
        self.driver.last_arenas_owed()
    }

    /// What the shadow oracle has seen — M34/T34.1.
    #[cfg(feature = "shadow-oracle")]
    pub fn shadow_report(&self) -> Shadow {
        self.shadow
    }

    /// Where the application's source lives, relative to where it was
    /// built — `fixtures/panic-app` — so a panic report can name the
    /// application's own line when the panic is inside the framework.
    /// Recorded by `program::application` from its caller; M36.
    pub fn set_source_root(&mut self, root: &'static str) {
        self.source_root = Some(root);
    }

    /// **Run `f` guarded** — M36/T36.1 (`docs/plan-panic-recovery.md`).
    ///
    /// A panic inside `f` — a handler, `apply`, a binding, a widget's
    /// `layout` or `paint`, `tick` — is caught, reported and recovered
    /// from: the host's own invariants are restored and the report is
    /// kept until [`Host::retry`]. `None` when it panicked. **While a
    /// failure is kept, `f` is not run at all**: running it would be an
    /// automatic retry, and a panic in `layout` would then spin.
    #[cfg(panic = "unwind")]
    pub fn guard<T>(&mut self, f: impl FnOnce(&mut Self) -> T) -> Option<T> {
        if self.failure.is_some() {
            return None;
        }
        recover::install();
        recover::clear();
        match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| f(&mut *self))) {
            Ok(t) => Some(t),
            Err(payload) => {
                let report = recover::report(&*payload, self.source_root);
                self.recover_from_panic();
                // take: a caught panic's report replaces the last one; a panic, not a frame
                self.failure = Some(report);
                None
            }
        }
    }

    /// The panic the last guarded entry caught, if it has not been
    /// retried — M36.
    #[cfg(panic = "unwind")]
    pub fn failure(&self) -> Option<&recover::PanicReport> {
        self.failure.as_ref()
    }

    /// Present `list` instead of the application's frame, as full damage
    /// — the panic screen (M36/T36.3). The next real frame is full damage
    /// too, because the retained journal no longer describes the surface.
    #[cfg(panic = "unwind")]
    pub fn show(&mut self, list: DisplayList) {
        // The fill table is the program's, not the frame's (M82/T82.3):
        // kept across the swap, or the frames after a retry would paint
        // every fill as nothing.
        let fills = core::mem::take(&mut self.list.fills);
        // take: the panic screen replaces the list whole (its fills put back below); once per caught panic
        self.list = list;
        self.list.fills = fills;
        self.repaint_all();
    }

    /// **The surface holds pixels this host did not draw**: repaint all
    /// of it, in every buffer the swapchain still has. Through the
    /// retained history rather than as one frame's full damage, because
    /// a buffer two presents old holds the foreign pixels too — M37/T37.4,
    /// where a reload's error bar outlived its fix on the older buffers.
    ///
    /// **Marks everything too** (M53/T53.3): the next pump must paint,
    /// or the idle fast path would keep a list nothing re-rendered and
    /// report no damage for a surface that needs all of it.
    pub fn repaint_all(&mut self) {
        self.driver.reset();
    }

    /// Clear the failure, so the next guarded entry runs again — M36.
    /// The host was reset when the panic was caught; the application's
    /// own state is as the panic left it (plan §2.2: no rollback).
    ///
    /// **The input queue is emptied too** (M91/T91.37, R-winit-1 /
    /// R-shell-session-4): anything posted while the screen was up was
    /// aimed at a frame the user never saw, and replayed on the first
    /// frame after R it would run against state the panic may have
    /// half-mutated (a tray's "Delete all", chosen twice).
    ///
    /// **And then the modifiers held now** (M95/T95.5, R-i-close-6): the
    /// last ones [`Host::hold_mods`] kept while the screen was up. They
    /// are the window's state, not input aimed at a lost frame, and R's
    /// arm in the window re-posted them where `app.retry`, which reaches
    /// only this, did not.
    #[cfg(panic = "unwind")]
    pub fn retry(&mut self) {
        // take: a retry drops the report; an explicit request, not a frame
        self.failure = None;
        while self.driver.queue.pop().is_some() {}
        if let Some(m) = self.held_mods.take() {
            self.post(Event::Modifiers(m));
        }
    }

    /// Keep `m`, the modifiers a window posted while the screen was up,
    /// for [`Host::retry`] — M95/T95.5 (R-i-close-6). A session refuses
    /// every post while failed and hands a `Modifiers` here instead.
    #[cfg(panic = "unwind")]
    pub fn hold_mods(&mut self, m: fulgurite::event::Mods) {
        self.held_mods = Some(m);
    }

    /// **Forget the activation keys held down** — M98/T98.5
    /// (R-m-platform-1). The window calls it (through the `session`
    /// feature's `Session::forget_held_keys`) when it loses keyboard focus: winit's Wayland back end sends no key
    /// release then, so an Enter held as focus left stayed held (M57/A10's
    /// latch), and the first whole press after focus returned read as an
    /// auto-repeat and activated nothing. No key-up is posted: one would
    /// reach the program's key hook, and X11 sends its own.
    pub fn forget_held_keys(&mut self) {
        self.input.held = 0;
    }

    /// Restore what a mid-frame panic can leave inconsistent — M36 §2.2.
    ///
    /// The display list, the overlays and the retained journal were
    /// possibly half-built, so the next frame is full damage. The marks
    /// may be partial, so everything is marked. **The input state is reset
    /// whole, naming only what it keeps** (M98/T98.5, R-m-platform-1):
    /// the focus with `focus_published` (coupled: the next focus move
    /// clears the old node's `focused` bit through it), the modifiers and
    /// the focus's visibility. Everything else dispatch latched before the
    /// panic is released — capture, the pressed and hovered node, the
    /// press latch, the click count, the overlays' return focus, and the
    /// activation keys held down, whose release the screen swallows (kept,
    /// the first whole Enter after R read as an auto-repeat) — and so is
    /// any field added later. So is the primary touch and its long press
    /// (M91/T91.37), whose lift the screen swallows. Events queued behind
    /// the one that panicked were produced against a frame that never
    /// finished, and are dropped.
    #[cfg(panic = "unwind")]
    fn recover_from_panic(&mut self) {
        self.list.clear();
        self.driver.overlays = Default::default();
        self.driver.reset();
        self.driver.owe_arenas();
        let kept = self.input;
        self.input = fulgurite::event::InputState {
            focus: kept.focus,
            focus_published: kept.focus_published,
            mods: kept.mods,
            focus_visible: kept.focus_visible,
            ..Default::default()
        };
        // **And the touch that drove the pointer** (M91/T91.37,
        // R-shell-host-1): the screen swallows its `End`, so a latched
        // primary made every later finger a second one, and its long
        // press still came due after the retry.
        self.driver.forget_touch();
        for n in self.states.iter_mut() {
            n.pressed = false;
            n.hovered = false;
        }
        while self.driver.queue.pop().is_some() {}
    }

    /// Jobs held for a spawner that has not been installed yet.
    pub fn held_jobs(&self) -> usize {
        self.held.len()
    }

    /// Adopt a newly built application and re-ask for a stylesheet.
    ///
    /// **The primitive half of a hot swap**, and the line that was
    /// missing: the host owns `sheet: Vec<Rule>`, nothing in the reload
    /// sequence touched it, and an edited stylesheet therefore never
    /// reached the frame. `crates/fulgurite-shell/tests/reload_sheet.rs`
    /// demonstrated that before this existed and guards it now.
    ///
    /// Takes the application rather than building it, so the reload
    /// sequence — `save`, boot, `restore` — stays with the caller that
    /// already has the `reload` surface, and this method needs neither
    /// the feature nor the bound. `Host::reload` (behind the
    /// `reload` feature) is the sugar for when it does — a plain code
    /// span, not a link, because a link to a `cfg`-gated item does not
    /// resolve in a default-feature doc build.
    pub fn adopt(&mut self, app: A) {
        self.app = app;
        self.reasked();
    }

    /// What adopting an application re-derives: the sheet, re-asked from
    /// the program's description (M32), the one place a sheet comes from
    /// — a host with no source keeps what it has — and every mark,
    /// because nothing about last frame's describes a new state.
    ///
    /// **For a host without a sheet source this mark is the only one**
    /// (M41/T41.0, R5-F6). With a source, `set_stylesheet` marks
    /// everything too and hides this line: deleting it left every
    /// reload gate green. A host built with [`Host::new`] has no source,
    /// and without this mark an adopted or restored application is
    /// drawn over last frame's layout — `tests/reload_oracle.rs`'s
    /// sourceless arms, which print the pixels a missing mark differs by.
    fn reasked(&mut self) {
        // The palette's key first (M92/T92.32): the sheet below is
        // cascaded under the palette in force, and the application just
        // installed may name another.
        if let Some(palette) = self.palette_key.as_mut().and_then(|k| k.changed(&self.app)) {
            self.set_palette(palette);
        }
        self.ask_page();
        // The zoom the installed application's state names (M104/T104.9),
        // before the media blocks, which query the scale.
        self.rezoom();
        // The installed state has not been told the window's size
        // (M104/T104.11): `on_resize` tells it at the next pump.
        self.told_view = None;
        // The media blocks before the sheet composed with them (M64/T64.7).
        if let Some(media) = self.media_source.clone() {
            self.composed.set_blocks(media.media(&self.app));
        }
        if let Some(fills) = self.fills_source.clone() {
            self.set_fills(&fills());
        }
        if let Some(source) = self.sheet_source.clone() {
            let sheet = source.sheet(&self.app);
            self.set_stylesheet(&sheet);
        }
        // The sheet just applied was built from this key's value, so a
        // change is measured from it (M60/T60.2).
        if let Some(key) = self.sheet_key.as_mut() {
            let _ = key.changed(&self.app);
        }
        self.driver.invalidate_all();
        // **Last frame's visibility describes the old application**
        // (M85/T85.3, X8): forget it, so the adopted one hears `true`
        // from each watched node already in view on its first frame.
        self.view_seen.iter_mut().for_each(|s| *s = false);
        self.view_pending.clear();
    }

    /// Graft saved `#[reload(keep)]` state onto the application this host
    /// already runs — M37/T37.1. A window's swap boots the **new**
    /// build's program (`docs/plan-window-reload.md` §2.2) and restores
    /// onto it here, so construction never goes through a pointer held
    /// across the swap.
    #[cfg(feature = "reload")]
    pub fn restore(&mut self, saved: &fulgurite::reload::Value)
    where
        A: fulgurite::reload::Reloadable,
    {
        self.app.restore(saved);
        self.reasked();
    }

    /// Rebuild the application through the **program's boot**, keeping
    /// what `save` kept, and re-ask for the stylesheet — M49/T49.4.
    ///
    /// The same construction a hot window's swap performs — it boots the
    /// new library's `program()` and restores onto it — so the two cannot
    /// disagree (`docs/plan-reload-hardening.md` §2.2). Jobs the boot
    /// returns start as a window's do: now if a spawner is installed,
    /// held until one is otherwise.
    ///
    /// **A host not built from a program has nothing to rebuild from**,
    /// and says so: `false`, with the application untouched. It used to
    /// call `Reloadable::fresh`, a second constructor routed to
    /// `Application::build`, which nothing checked against the boot.
    #[cfg(feature = "reload")]
    pub fn reload(&mut self) -> bool
    where
        A: fulgurite::reload::Reloadable,
    {
        let Some(boot) = self.boot.clone() else { return false };
        let saved = self.app.save();
        let (mut next, jobs) = boot();
        next.restore(&saved);
        self.adopt(next);
        for job in jobs {
            if self.spawner.is_some() {
                self.spawn(job);
            } else {
                self.hold_until_spawner(job);
            }
        }
        true
    }

    pub fn new(app: A, width: u32, height: u32) -> Self {
        let n = <A::Tree as Widget>::NODE_COUNT;
        let styles = pass::default_styles(app.tree());
        // M85/T85.3: the watched nodes, once. A `const` table, so this is
        // the whole cost of the pass for a tree that watches nothing.
        let view_watch: Vec<u32> = <A::Tree as Widget>::SUB_TABLE
            .iter()
            .enumerate()
            .filter(|(_, d)| d.flags & fulgurite::desc::NodeDesc::WATCHES_VIEW != 0)
            .map(|(i, _)| i as u32)
            .collect();
        let view_seen = vec![false; view_watch.len()];
        Host {
            app,
            inbox: fulgurite::inbox::Inbox::new(),
            answer_changed: false,
            unmodelled_answers: 0,
            view_watch,
            view_seen,
            view_pending: Vec::new(),
            spawner: None,
            ledger: fulgurite::spawn::Ledger::new(),
            timer_coalesced: 0,
            unspawned: 0,
            refusals: fulgurite::deferred::Refusals::default(),
            workers: None,
            unknown_kind: 0,
            running: Vec::new(),
            unstarted: Vec::new(),
            sub_started: 0,
            sub_stopped: 0,
            styles,
            states: vec![NodeState::default(); n],
            list: DisplayList::new(),
            input: fulgurite::event::InputState::default(),
            driver: HostDriver::with_queue(fulgurite::InputRing::with_capacity(Self::INPUT_QUEUE)),
            size: (width, height),
            scale: 1.0,
            monitor: 1.0,
            zoom: 1.0,
            zoom_key: None,
            insets: [0; 4],
            frame: 0,
            last_layout_ns: 0,
            last_place_ns: 0,
            last_paint_ns: 0,
            passes: frame_cost::PassCounts::default(),
            stages: frame_cost::StageTimes::default(),
            sheet: fulgurite::style::SheetBuf::new(),
            #[cfg(feature = "lint")]
            sheet_findings: Vec::new(),
            palette: fulgurite::style::Palette::LIGHT,
            fill_table: Vec::new(),
            #[cfg(feature = "shader")]
            shaders: &[],
            sheet_source: None,
            media_source: None,
            fills_source: None,
            composed: hooks::Composed::new(fulgurite::style::Viewport {
                width: width as f32,
                height: height as f32,
                scale: 1.0,
                dark: false,
            }),
            boot: None,
            sheet_key: None,
            palette_key: None,
            page_key: None,
            page: None,
            painted_page: None,
            palettes: fulgurite::style::Palette::NAMED,
            page_from_palette: false,
            on_theme: None,
            on_navigate: None,
            on_resize: None,
            told_view: None,
            on_lifecycle: None,
            lifecycle_seen: [0; 3],
            on_key: None,
            on_menu: None,
            tray: None,
            menu: None,
            quit: false,
            held: Vec::new(),
            #[cfg(feature = "shadow-oracle")]
            shadow: Shadow::default(),
            #[cfg(feature = "shadow-oracle")]
            shadow_scratch: ShadowScratch::default(),
            #[cfg(panic = "unwind")]
            failure: None,
            #[cfg(panic = "unwind")]
            held_mods: None,
            source_root: None,
        }
    }

    /// The palette the stylesheet's roles and every `layout` resolve
    /// against (M25/T25.3, T25.11).
    pub fn palette(&self) -> &fulgurite::style::Palette {
        &self.palette
    }

    /// Swap the palette (M25/T25.3).
    ///
    /// **Re-cascades the kept sheet** (M25/T25.11): a rule that names a
    /// `style::Role` resolved to a colour when it was cascaded, so the new
    /// palette reaches it only through another cascade. The whole sheet,
    /// because [`Host::stylesheet`] is the sheet now in force however it
    /// was applied — by `set_stylesheet` or by `restyle_subtree` — and it
    /// is one cascade on an event a user makes, not per frame.
    ///
    /// **Invalidates rather than damages.** Damage follows by itself:
    /// retention compares every painted command's hash with last frame's,
    /// so a node that paints a new colour is damaged where it paints. What
    /// nothing else supplies is the *layout* that stamps the new style —
    /// under `Boundaries` a clean subtree is skipped before a widget ever
    /// sees it — so this marks everything, as [`Host::set_stylesheet`]
    /// does. An equal palette neither cascades nor marks: a host that sets
    /// its palette every frame pays for none of it.
    pub fn set_palette(&mut self, palette: fulgurite::style::Palette) {
        if palette == self.palette {
            return;
        }
        // M62/T62.3: a page that is the palette's moved, and the page is
        // no node's damage.
        let page_moved = self.page_from_palette && palette.page != self.palette.page;
        self.palette = palette;
        if page_moved {
            self.repaint_all();
            // Owed now, so the pump's own check (`ask_page`) does not owe
            // it a second time.
            if self.painted_page.is_some() {
                self.painted_page = Some(self.page());
            }
        }
        // Under the interaction in force (M62/T62.7a), as `set_stylesheet`.
        fulgurite::style::cascade_deep_with(
            self.app.tree_mut(),
            self.sheet.sheet(),
            &self.palette,
            &fulgurite::style::Interaction::of(&self.input).with_widgets(self.driver.widgets.as_slice()),
            &mut self.styles,
        );
        self.composed.restyled.count(<A::Tree as Widget>::SUB_TABLE.len());
        self.driver.styled_under(fulgurite::style::Interaction::of(&self.input));
        // M82/T82.3: a fill's role-named stops resolve against the palette
        // too. Marked by the line below whether or not they moved.
        self.resolve_fills();
        self.driver.invalidation.mark_all();
    }

    /// Install the program's fill table — M82/T82.3
    /// (`docs/plan-paint-vocabulary.md`): entry `n - 1` is what a node
    /// with `Style::background_fill == n` paints, through `ops::fill`.
    ///
    /// The table is kept as written and **resolved** against the palette
    /// into the frame list ([`DisplayList::set_fills`]), so a role-named
    /// stop follows [`Host::set_palette`]. A resolved table that differs
    /// from the one in force marks the whole tree, as `set_palette` does:
    /// under `Boundaries<256>` a clean subtree is skipped before paint, so
    /// without the mark a changed entry would never reach the screen. The
    /// same table again marks nothing. [`program::Program::fills`] calls
    /// this from [`program::Program::host`], so a hot swap re-asks the new
    /// build's table.
    pub fn set_fills(&mut self, table: &[fulgurite::style::Fill]) {
        self.fill_table.clear();
        self.fill_table.extend_from_slice(table);
        if self.resolve_fills() {
            self.driver.invalidation.mark_all();
        }
    }

    /// The fill table as paint reads it: resolved against the current
    /// palette — M82/T82.3. What the agent's journal is handed
    /// (`TreeMut::with_fills`, and the dispatch view's `TreeRef::with_fills`),
    /// so it signs what the frame paints.
    pub fn fills(&self) -> &[fulgurite::style::Fill] {
        &self.list.fills
    }

    /// **Install the program's shader table** — M83/T83.4
    /// (`docs/plan-gpu-extension.md`, "Shaders are data"). Entry `n` is
    /// what a `Cmd::Shader` bracket with `ShaderId(n)` names.
    ///
    /// Data for the backend, never for the frame: nothing is marked,
    /// because the list a bracket records — the id, the uniforms and its
    /// fallback — does not depend on the table, so the pixels the software
    /// canvas draws cannot change with it. [`program::Program::host`]
    /// calls this, so every headless host has the table and a hot swap's
    /// new host has the new build's.
    #[cfg(feature = "shader")]
    pub fn set_shaders(&mut self, table: &'static [shader::ShaderDesc]) {
        self.shaders = table;
    }

    /// The shader table `Host::set_shaders` installed — what
    /// `Session::shaders` answers. [`shader::ShaderTable::EMPTY`] in a
    /// build without `shader`, and for a host nobody gave one.
    pub fn shaders(&self) -> shader::ShaderTable<'_> {
        #[cfg(feature = "shader")]
        {
            shader::ShaderTable::new(self.shaders)
        }
        #[cfg(not(feature = "shader"))]
        {
            shader::ShaderTable::EMPTY
        }
    }

    /// Resolve the kept table into the frame list; whether it changed.
    fn resolve_fills(&mut self) -> bool {
        let palette = self.palette;
        let same = self.list.fills.len() == self.fill_table.len()
            && self.fill_table.iter().zip(&self.list.fills).all(|(f, r)| f.resolve(&palette) == *r);
        if same {
            return false;
        }
        self.list.fills.clear();
        self.list.fills.extend(self.fill_table.iter().map(|f| f.resolve(&palette)));
        true
    }

    /// The last stylesheet applied (M25/T25.2), in the cascade's order:
    /// sorted by specificity, as [`Host::set_stylesheet`] keeps it.
    pub fn stylesheet(&self) -> &[Rule] {
        self.sheet.rules()
    }

    /// Rules in the last stylesheet that cannot change the frame
    /// (M25/T25.2) — empty for a sheet in which every rule does
    /// something. By index into [`Host::stylesheet`].
    /// **Requires the `lint` feature** — M26/T26.18. The lint is a
    /// development diagnostic costing 183 µs a sheet swap
    /// (`docs/results-frame-and-types.md` T26.0), and its only consumer
    /// is the agent's `ui.lint`, so a build without one neither runs it
    /// nor stores its findings.
    #[cfg(feature = "lint")]
    pub fn sheet_findings(&self) -> &[fulgurite::style::SheetFinding] {
        &self.sheet_findings
    }

    /// Mark the subtree rooted at **every** node carrying
    /// `#[widget_id(wid)]` as changed (T16.7; every match since
    /// M46/T46.2).
    ///
    /// An id is a set: a composite used twice carries its part ids twice,
    /// and styling already reads `Selector::Id` as every match. Marking
    /// only the first left the second instance's frame stale under
    /// `Boundaries` — the default — while this returned `true`
    /// (`tests/duplicate_id_host.rs`).
    ///
    /// Returns whether the id matched — a typo'd id is otherwise a
    /// silent no-op that shows up as a frame which quietly failed to
    /// redraw, which is the worst shape this class of bug takes.
    ///
    /// Under `Everything` this does nothing and everything is redrawn
    /// anyway, so an application can call it unconditionally and switch
    /// the parameter later.
    #[must_use = "false means the id matched no node and nothing was invalidated; \
                  true means every node carrying it was"]
    pub fn invalidate(&mut self, wid: &str) -> bool {
        // Owed, and paid only inside the subtrees marked below
        // (M53/T53.2): an id whose subtree holds no arena costs no
        // cascade.
        self.driver.owe_arenas();
        let table = <A::Tree as Widget>::SUB_TABLE;
        let mut any = false;
        for root in fulgurite::style::WidMatches::new(table, wid) {
            self.driver.invalidation.mark(fulgurite::style::subtree_range(table, root));
            any = true;
        }
        any
    }

    /// Mark everything changed — the answer whenever the blast radius
    /// is not known.
    pub fn invalidate_all(&mut self) {
        // A subtree may be new, and a new arena has never seen the
        // sheet (M27/T27.11).
        self.driver.invalidate_all();
    }

    /// What the frame just pumped considered changed. For tests and for
    /// finding out whether the set is collapsing every frame, which is
    /// the failure mode that makes the machinery pointless.
    pub fn changed(&self) -> fulgurite::invalidate::Changed<'_> {
        self.driver.invalidation.view()
    }

    /// Apply a stylesheet. Re-runs the cascade, which is the only pass
    /// that walks the table linearly and the only one that does not run
    /// every frame.
    ///
    /// **`sheet` may be in any order**: the host keeps a copy sorted into
    /// ascending specificity, stably (M62/T62.5,
    /// [`Stylesheet`](fulgurite::style::Stylesheet)), and
    /// [`Host::stylesheet`] and the lint's indices are into that copy.
    ///
    /// **Cascaded under the interaction in force** (M62/T62.7a,
    /// [`fulgurite::style::Interaction`]): a node the pointer is over keeps
    /// its `:hovered` style through a new sheet, and the driver is told so,
    /// so the next pointer move re-cascades only what it changes.
    pub fn set_stylesheet(&mut self, sheet: &[Rule]) {
        let live = fulgurite::style::Interaction::of(&self.input);
        hooks::apply_sheet(
            &mut self.app,
            &mut self.styles,
            &self.palette,
            &live,
            &mut self.driver.invalidation,
            &mut self.sheet,
            &mut self.composed,
            &mut self.driver.widgets,
            #[cfg(feature = "lint")]
            &mut self.sheet_findings,
            sheet,
        );
        self.driver.styled_under(live);
    }

    /// **The `@media` blocks this host composes with its sheet** —
    /// M64/T64.7 (`docs/plan-lss-parity.md`), what
    /// [`program::Program::media`] installs. The blocks whose query
    /// matches the window ([`Host::viewport`]) are composed with the sheet
    /// last set, sorted, and cascaded over the whole tree, now; from here
    /// on [`Host::resize`], [`Host::set_scale`] and a theme event compose
    /// again only when the set that matches changes. At most 64 blocks.
    pub fn set_media(&mut self, blocks: &'static [fulgurite::style::Media]) {
        self.composed.set_blocks(blocks);
        // Composed and cascaded whatever matched before: the blocks are new.
        self.remedia(true);
    }

    /// Install a live program's fill table source, and keep it so the
    /// frame re-asks it wherever it re-asks the sheet — M102/T102.4
    /// ([`program::Program::fills_lss`]).
    pub fn set_fills_source(&mut self, source: program::FillsSource) {
        self.set_fills(&source());
        self.fills_source = Some(source);
    }

    /// Install the program's media source, and keep it so a later
    /// [`Host::adopt`] or a change of the sheet's key can re-ask it —
    /// M64/T64.7.
    pub fn set_media_source(&mut self, source: std::rc::Rc<dyn program::MediaSource<A>>) {
        let blocks = source.media(&self.app);
        self.media_source = Some(source);
        self.set_media(blocks);
    }

    /// What this host's `@media` queries are asked about — M64/T64.7: the
    /// window's logical width and height (the surface over the scale),
    /// the scale, and whether the last [`Event::Theme`] said dark.
    pub fn viewport(&self) -> fulgurite::style::Viewport {
        self.composed.view
    }

    /// **How many whole-tree cascades this host has run, and over how many
    /// nodes** — M64/T64.7: a stylesheet applied, a palette changed, or the
    /// media blocks that match changed. What K64.5 is counted on: a resize
    /// that crosses no breakpoint adds nothing here.
    pub fn sheet_cascades(&self) -> SheetCascades {
        self.composed.restyled
    }

    /// Ask the media queries against the window now, and compose and
    /// cascade when the blocks that match changed.
    fn remedia(&mut self, force: bool) {
        let live = fulgurite::style::Interaction::of(&self.input);
        if hooks::remedia(
            &mut self.app,
            &mut self.styles,
            &self.palette,
            &live,
            &mut self.driver.invalidation,
            &mut self.sheet,
            &mut self.composed,
            &mut self.driver.widgets,
            #[cfg(feature = "lint")]
            &mut self.sheet_findings,
            force,
        ) {
            self.driver.styled_under(live);
        }
    }

    /// The window as the queries see it, from the size and the scale.
    /// **Asks nothing**: the queries are owed (`Composed::pending`), and
    /// asked by [`Host::settle_view`] or by the next pump's after-update
    /// hook — M98/T98.4 (R-m-shell-1). Asking them runs widget code (a
    /// widget-state rule asks `Node::style_state`; the cascade walks the
    /// tree), and a session applies a size or a scale outside its guard.
    fn view_moved(&mut self) {
        let v = &mut self.composed.view;
        v.width = self.size.0 as f32 / self.scale;
        v.height = self.size.1 as f32 / self.scale;
        v.scale = self.scale;
        self.composed.pending |= !self.composed.blocks.is_empty();
    }

    /// **Ask the media queries a resize or a scale change left owed** —
    /// M98/T98.4 (R-m-shell-1): compose and cascade when the blocks that
    /// match changed. Widget code, so a session runs it inside its guard;
    /// nothing owed, nothing done. [`Host::resize`] and [`Host::set_scale`]
    /// call it at once, and the next pump's after-update hook asks
    /// whatever is still owed, so a size given while M36's screen was up
    /// is laid out and queried on the first frame after the retry.
    pub fn settle_view(&mut self) {
        if self.composed.pending {
            self.remedia(false);
        }
    }

    /// Re-cascade the subtree under every node carrying `#[widget_id(wid)]`.
    ///
    /// The operation a class toggle performs — the tally swaps two
    /// rules when the sign flips — and the reason it is worth scoping:
    /// a full `set_stylesheet` re-resolves every node against every
    /// rule, measured at **36 µs for 901 nodes**, four times what a
    /// whole-tree layout and paint cost there
    /// (`docs/results-cascade-cost.md`).
    ///
    /// **Every match, not the first** (M46/T46.2): a rule on
    /// `Selector::Id(wid)` matches all of them, so restyling one left the
    /// rest on the old sheet — and a debug build panicked blaming the
    /// sheet for what was a duplicated id. See
    /// `style::cascade_wid_with`.
    ///
    /// `sheet` must differ from the last one cascaded only in rules that
    /// match inside those subtrees; debug builds check that against a
    /// full cascade, once, over the union. Returns whether the id was
    /// found — a typo'd id is a silent no-op otherwise, which is the
    /// failure mode this whole crate keeps finding.
    ///
    /// **The sheet in force is `sheet` composed with the `@media` blocks
    /// that match** (M64/T64.7), and that is what the subtree is cascaded
    /// with and what the widget states are watched from — M94/T94.6
    /// (R-h-shell-4): it cascaded `sheet` alone and composed afterwards,
    /// so a media block's rules left the restyled subtree until something
    /// cascaded the whole tree. A debug build of the core also compares
    /// every node with a full cascade under the sheet in force, the
    /// subtree included (`style::witness_cascade`), which is what an
    /// uncomposed cascade disagrees with.
    #[must_use = "false means the id matched no node and nothing was restyled; \
                  true means every node carrying it was"]
    pub fn restyle_subtree(&mut self, sheet: &[Rule], wid: &str) -> bool {
        let table = <A::Tree as Widget>::SUB_TABLE;
        if fulgurite::style::count_wid(table, wid) == 0 {
            return false;
        }
        // The whole sheet is the one in force from here, so it is the one
        // kept and linted, sorted as `set_stylesheet` sorts (M62/T62.5) and
        // composed with the media blocks that match (M64/T64.7): first, so
        // the cascade and the watch below read what is in force.
        hooks::keep_sheet(
            &mut self.app,
            &mut self.sheet,
            &mut self.composed,
            #[cfg(feature = "lint")]
            &mut self.sheet_findings,
            sheet,
        );
        // Its widget states are the ones watched (M62/T62.7b), before the
        // cascade reads them.
        self.driver.widgets.watch(self.app.tree(), self.sheet.sheet());
        let live = fulgurite::style::Interaction::of(&self.input).with_widgets(self.driver.widgets.as_slice());
        let n = fulgurite::style::cascade_wid_with(
            self.app.tree_mut(),
            self.sheet.sheet(),
            &self.palette,
            &live,
            &mut self.styles,
            wid,
        );
        debug_assert!(n > 0, "count_wid found `{wid}` and cascade_wid_with did not");
        // Every node against a full cascade under the sheet in force, the
        // subtree included: what an uncomposed cascade disagrees with. In
        // the core, whose debug assertions are on where the shell's are not.
        fulgurite::style::witness_cascade::<A::Tree>(
            self.sheet.sheet(),
            &self.palette,
            &live,
            &self.styles,
            "restyle_subtree (the sheet composed with its matching @media blocks)",
        );
        // Scoped, so the invalidation is too — the same ranges the
        // cascade just rewrote.
        for root in fulgurite::style::WidMatches::new(table, wid) {
            self.driver.invalidation.mark(fulgurite::style::subtree_range(table, root));
        }
        true
    }

    /// A new viewport. Everything is laid out against it, so nothing
    /// retained from the previous size describes the next frame:
    /// retention is reset and the next frame is a full redraw. The media
    /// queries are asked at once ([`Host::settle_view`]).
    pub fn resize(&mut self, width: u32, height: u32) {
        self.resize_deferred(width, height);
        self.settle_view();
    }

    /// **[`Host::resize`], with the media queries left owed** — M98/T98.4
    /// (R-m-shell-1). The size is the platform's and is applied whatever
    /// state the host is in, M36's screen included; the queries are widget
    /// code, asked by [`Host::settle_view`] or the next pump. What a
    /// session calls, outside its guard.
    pub fn resize_deferred(&mut self, width: u32, height: u32) {
        if self.size == (width, height) {
            return;
        }
        self.size = (width, height);
        // Every laid-out position changed, so nothing kept from the
        // previous frame describes the next one — including the dirty
        // set, whose ranges are about a tree that no longer has those
        // sizes.
        self.driver.reset();
        // Every position moved under the pointer (M97/T97.2,
        // R-k-core-frame-4).
        self.driver.owe_rehover();
        // M64/T64.7: a breakpoint crossed composes and cascades; none
        // crossed, nothing. Owed, not asked (M98/T98.4).
        self.view_moved();
    }

    /// Queue one input. OS input, agent-synthesized input and test input
    /// all arrive here — the single queue that makes a session replay.
    ///
    /// **Moves merge and releases are kept** — M44/T44.5, through
    /// [`InputRing::push_merged`](fulgurite::InputRing::push_merged).
    /// This was a bare `push` with its refusal discarded, and a window
    /// posts every `CursorMoved`: more than 64 events between redraws
    /// lost the tail, and when the tail held the `PointerUp` the capture
    /// was stranded — a later move with no button held still dragged the
    /// slider (R3-F2). What is still refused is counted, and
    /// [`Host::dropped_inputs`] says how much.
    pub fn post(&mut self, ev: Event) {
        self.driver.queue.push_merged(ev);
    }

    /// How many input events this host has ever lost for want of queue
    /// room — M44/T44.5. Non-zero means input was lost, not that the
    /// queue is full now; the agent reports it in `app.diagnostics`.
    pub fn dropped_inputs(&self) -> u32 {
        self.driver.queue.dropped()
    }

    /// How many text-measurer answers this host's layout has repaired,
    /// ever — M92/T92.96 (R-g-robust-10,
    /// [`fulgurite::driver::Driver::layout_repairs`]). A NaN, infinite or
    /// negative size is laid out as 0 in every build and counted here;
    /// the agent reports it in `app.diagnostics` as `layout_repairs`.
    pub fn layout_repairs(&self) -> u32 {
        self.driver.layout_repairs()
    }

    /// The capacity a host's input queue has until it is told another:
    /// 64, about a second of continuous input at human rates, which a
    /// frame drains.
    pub const INPUT_QUEUE: usize = 64;

    /// How many events may queue between two pumps.
    pub fn input_capacity(&self) -> usize {
        self.driver.queue.capacity()
    }

    /// **Size the input queue** — M92/T92.99 (R-g-close-20), under
    /// T92.36's rule that a capacity is the consumer's. An application
    /// fed in bursts (a scanner, a replayed session, an agent typing a
    /// page) asks for more than [`Host::INPUT_QUEUE`]; one that wants
    /// the memory back asks for less. A program says it once, with
    /// `Program::input_queue`.
    ///
    /// What is queued stays queued, in order, and the count of what was
    /// lost before is kept. Shrinking below what is queued refuses the
    /// newest and counts them.
    pub fn set_input_capacity(&mut self, capacity: usize) {
        self.driver.queue.set_capacity(capacity);
    }

    /// How many more events [`Host::post`] can take before a pump,
    /// counting none that would merge — what a caller feeding a burst
    /// (a paste, the agent's `input.type`) chunks against.
    pub fn input_room(&self) -> usize {
        self.driver.queue.room()
    }

    /// **An assistive technology's action on node `node`** — M54/T54.4
    /// (`docs/plan-a11y-platform.md` §2.4). Queued as
    /// [`Event::Action`], so the next pump
    /// dispatches it from `node` the way a key goes from the focused node:
    /// `on_event` up the chain, then — for `Action::Default` — the
    /// application's activation handler, exactly as a click would.
    pub fn action(&mut self, node: u32, action: fulgurite::Action) {
        self.post(Event::Action { node, action });
    }

    /// **A platform's Click on a row's control** — M99/T99.7
    /// (R-n-shell-1, `docs/plan-review-fixes-a78486f0.md`): the row `row`
    /// of the arena (or the link list) that table node `owner` holds, at
    /// template node `template` — the three fields of an
    /// [`fulgurite::observe::instance_id`]. **Run now, not queued**, since
    /// an [`Event`] cannot carry a row: input queued before it goes first
    /// (`intake_now`, as [`Host::compose`] does), then the activation walk
    /// starts at the row (`fulgurite::pass::activate_row`), and what it
    /// consumed is marked as a pump marks it. Answers whether the row's
    /// handler ran; refused for an owner off screen, disabled or behind an
    /// open modal, and a row nothing handles. Application code runs (the
    /// handler), so a session calls it guarded.
    ///
    /// It replaced a press and a release at the row's centre, which
    /// reached whatever lay there: the control under a scroller's clipped
    /// half, a control stacked over the row, nothing for a row scrolled
    /// away, and answered `true` for each.
    #[cfg(any(feature = "a11y", feature = "agent"))]
    pub fn activate_row(&mut self, owner: u32, row: u64, template: u32) -> bool {
        // Input queued before this goes first (M91/T91.9's order).
        let _ = self.driver.intake_now(parts!(self), &mut hooks!(self, std::time::Instant::now()));
        let mut consumed = pass::Consumed::default();
        let trap = pass::modal_span(&self.app, &self.states, &self.driver.overlays);
        let ran = pass::activate_row(&mut self.app, &self.styles, &self.states, owner, row, template, self.input.mods, trap, &mut consumed);
        if ran {
            self.driver.mark_handled::<A>(&consumed);
        }
        self.driver.last_consumed = consumed;
        ran
    }

    /// **What input consumed, and who took it** — M99/T99.7: the last
    /// pump's [`pass::Consumed`] (its dispatch and `after_dispatch`), or a
    /// row's activation run since (`Host::activate_row`, under `a11y` or `agent`), taken so the
    /// next read starts empty. `Frame::handled` answers only that something
    /// did; this names the nodes, so a test can ask whether an action
    /// landed on the node it named (`tests/a11y_actions_land.rs`).
    pub fn take_consumed(&mut self) -> pass::Consumed {
        // take: a `Copy` record read and cleared; it owns no buffer.
        core::mem::take(&mut self.driver.last_consumed)
    }

    /// **The accessibility tree a platform adapter sends** — M54/T54.2:
    /// every widget's role, name and state, the focused node, and every
    /// bound in the surface's physical pixels
    /// ([`fulgurite::observe::platform_tree`]), under a window node
    /// named `title`. Built from the frame last laid out.
    #[cfg(feature = "a11y")]
    pub fn accessibility_tree(&self, title: &str) -> fulgurite::observe::accesskit::TreeUpdate {
        fulgurite::observe::platform_tree(
            <A::Tree as Widget>::SUB_TABLE,
            self.app.tree(),
            &self.states,
            self.input.focus,
            self.scale,
            title,
        )
    }

    /// How many overlays — popups, menus, veils — were open on the last
    /// painted frame. A press outside all of them dismisses them and is
    /// consumed (`pass::dispatch_overlaid_into`), so a test that clicks
    /// something must know whether its press will reach it or only close
    /// a popup (M56's sidebar walk).
    pub fn open_overlays(&self) -> usize {
        fulgurite::overlay::OverlaySink::len(&self.driver.overlays)
    }

    /// **Where a press at `(x, y)` lands** — the node the host's own
    /// dispatch would deliver it to, with the overlays the last frame
    /// painted on top (`pass::hit_test_overlaid`). M95/T95.18: the
    /// agent's pointer methods ask it before they queue a press, to say
    /// whether it lands on the control their selector named.
    pub fn hit_at(&self, x: f32, y: f32) -> Option<fulgurite::hit::Hit> {
        fulgurite::pass::hit_test_overlaid(self.app.tree(), &self.states, &self.driver.overlays, x, y)
    }

    /// **The pointer has rested, now** -- what `LINGER_MS` of real time
    /// would have done: a pending hover intent is delivered by a zero
    /// tick instead of waiting out its clock. `false` when none was
    /// pending (nothing under the pointer, or it already arrived).
    ///
    /// For a drive that must let a hover finish before it measures the
    /// next input (`input.hover` with `rest`), which slept 700 ms per
    /// action for it and spent most of a widget-drive leg doing so.
    pub fn rest_now(&mut self) -> bool {
        if !self.driver.rest_now() {
            return false;
        }
        self.tick(0.0);
        true
    }

    pub fn frame_number(&self) -> u64 {
        self.frame
    }

    /// `(layout + place, paint)`, in nanoseconds.
    ///
    /// **The first element is both passes**, which is what every figure
    /// taken from this accessor has always meant. It is stated here
    /// because it is not what the name suggests, and a review read the
    /// grid probe's "layout" column as layout alone and compared it with
    /// a layout-only ratio from another milestone — AGENT.md's
    /// "bound computed from the wrong quantity", in a results table.
    /// [`Host::timings3`] separates them; prefer it for anything that
    /// attributes a cost to one pass.
    pub fn timings(&self) -> (u64, u64) {
        (self.last_layout_ns + self.last_place_ns, self.last_paint_ns)
    }

    /// `(layout, place, paint)`, in nanoseconds — the three passes apart.
    ///
    /// **Three of the pump's six stages, not the frame** (M53/T53.1): the
    /// input-and-bindings stage, the arena cascade and `finish` are not
    /// in it. Use [`Host::stage_timings`] for a frame's cost.
    ///
    /// **`place` is unconditional and no invalidation narrows it**: the
    /// derive's `place` takes no `Changed` and walks every node to give
    /// it an absolute position (`docs/results-damage-precision.md`
    /// T29.1). So a probe that narrows a mark and reports one combined
    /// number is reporting a floor it cannot move as if it were residue
    /// it had not yet removed.
    pub fn timings3(&self) -> (u64, u64, u64) {
        (self.last_layout_ns, self.last_place_ns, self.last_paint_ns)
    }

    /// How many times each pass has run since the host was built —
    /// M53/T53.0 (`docs/plan-frame-cost.md`, rule 3: counts gate, clocks
    /// record). Read it before and after, and subtract with
    /// [`frame_cost::PassCounts::since`].
    pub fn pass_counts(&self) -> frame_cost::PassCounts {
        self.passes
    }

    /// The last pump, stage by stage and whole — M53/T53.1.
    ///
    /// **Prefer this to [`Host::timings3`] for "what a frame costs".**
    /// `timings3` is three of the six stages; the arena cascade, the
    /// input-and-bindings stage and `finish` are outside it, and a stage
    /// sum published as the frame overstated a narrowed click's saving
    /// as a share three times (`docs/results-damage-precision.md`,
    /// T53.1). `pump` is measured around the whole call and
    /// [`frame_cost::StageTimes::gap`] is what no stage covers.
    pub fn stage_timings(&self) -> frame_cost::StageTimes {
        self.stages
    }

    /// Physical pixels per logical pixel: what this host lays out,
    /// hit-tests and paints at. 1.0 until a shell says otherwise.
    ///
    /// **The monitor's scale times the application's zoom** since
    /// M104/T104.9 ([`Host::monitor_scale`], [`Host::zoom`]).
    pub fn scale(&self) -> f32 {
        self.scale
    }

    /// The display's scale, as [`Host::set_scale`] last set it — without
    /// the application's zoom (M104/T104.9).
    pub fn monitor_scale(&self) -> f32 {
        self.monitor
    }

    /// The application's zoom, as [`program::Program::scale_factor`]'s
    /// function last answered it, clamped to 0.25–8 ([`zoom_of`]) —
    /// M104/T104.9. 1.0 for a program that names none.
    pub fn zoom(&self) -> f32 {
        self.zoom
    }

    /// Tell the host what the **display's** scale factor is — from
    /// `winit`'s `Window::scale_factor`, and again on
    /// `ScaleFactorChanged`.
    ///
    /// The host lays out at this times the application's zoom
    /// ([`Host::zoom`], M104/T104.9), so a monitor change keeps a zoom
    /// the application chose. Pass the monitor's scale, never
    /// [`Host::scale`]: that already carries the zoom.
    ///
    /// Resets retention: every laid-out position changes, so nothing
    /// kept from the previous frame describes the next one.
    pub fn set_scale(&mut self, scale: f32) {
        self.set_scale_deferred(scale);
        self.settle_view();
    }

    /// **Install [`program::Program::scale_factor`]'s function** —
    /// M104/T104.9. Asked once here, so the zoom a boot state names is in
    /// force on the first frame; then after every pump
    /// ([`Host::pump_with`]) and after `adopt`, `restore` and `reload`.
    pub fn set_zoom_key(&mut self, key: fn(&A) -> f32) {
        self.zoom_key = Some(key);
        self.rezoom();
    }

    /// **Apply a change of zoom the state now asks for** — M104/T104.9:
    /// whether the scale moved, in which case retention is reset and the
    /// caller should pump again, so the frame that lands the change is
    /// drawn at it. [`Host::pump_with`] does both; a caller that keeps a
    /// measurer per scale (a session) pumps with [`Host::pump_frame`],
    /// calls this, and re-pumps with a measurer for the new
    /// [`Host::scale`].
    pub fn rezoom(&mut self) -> bool {
        let Some(key) = self.zoom_key else { return false };
        let zoom = zoom_of(key(&self.app));
        if zoom == self.zoom {
            return false;
        }
        self.zoom = zoom;
        let was = self.scale;
        self.apply_scale();
        self.settle_view();
        self.scale != was
    }

    /// **[`Host::set_scale`], with the media queries left owed** —
    /// M98/T98.4 (R-m-shell-1), as [`Host::resize_deferred`] is.
    pub fn set_scale_deferred(&mut self, scale: f32) {
        self.monitor = if scale.is_finite() && scale > 0.0 { scale } else { 1.0 };
        self.apply_scale();
    }

    /// The scale is the monitor's times the zoom (M104/T104.9).
    fn apply_scale(&mut self) {
        let scale = self.monitor * self.zoom;
        if self.scale == scale {
            return;
        }
        self.scale = scale;
        self.driver.reset();
        // Every position moved under the pointer (M97/T97.2,
        // R-k-core-frame-4).
        self.driver.owe_rehover();
        self.view_moved();
    }

    /// **What the platform covers at each edge** — M92/T92.53
    /// (R-g-mob-5): `[left, top, right, bottom]` in physical pixels, the
    /// parts of the surface under a status bar, a cutout, a home
    /// indicator or a soft keyboard. The root is laid out in the rest and
    /// placed at its top-left corner, so a pointer, a caret, the agent's
    /// bounds and a screen reader's all read positions that already
    /// include the offset; a popup is kept inside the rest too. The page
    /// colour fills what the insets cover. `[0; 4]` by default.
    ///
    /// Resets retention, as a resize does: every position moves.
    pub fn set_insets(&mut self, insets: [u32; 4]) {
        if self.insets == insets {
            return;
        }
        self.insets = insets;
        self.driver.reset();
        // Every position moved under the pointer (M97/T97.2,
        // R-k-core-frame-4).
        self.driver.owe_rehover();
    }

    /// The insets [`Host::set_insets`] last set.
    pub fn insets(&self) -> [u32; 4] {
        self.insets
    }

    /// **Lay interactive rows out `density` times their desktop size** —
    /// M92/T92.56 (R-g-widgets-7). A tree's rows, an option list's and a
    /// menu's, a picker's cells and arrows and a grid's header are fixed
    /// metrics under a finger's 44 px; at
    /// [`TOUCH_DENSITY`](fulgurite::cx::TOUCH_DENSITY) every one is over
    /// it. `1.0` by default, at which every frame is the one it was before
    /// T92.56. `Program::density` sets it for every host a program builds.
    ///
    /// Resets retention, as a resize does: every row moves.
    pub fn set_density(&mut self, density: f32) {
        if self.driver.set_density(density) {
            self.driver.reset();
            // Every row moved under the pointer (M97/T97.2,
            // R-k-core-frame-4).
            self.driver.owe_rehover();
        }
    }

    /// The density [`Host::set_density`] last set.
    pub fn density(&self) -> f32 {
        self.driver.density()
    }

    /// Whether the last frame's drain hit its cap and more deferred
    /// results may be waiting — M28/T28.2.
    ///
    /// A shell that sees `true` asks for another frame. The alternative,
    /// raising the cap until the queue empties, is what turns a burst of
    /// completions into one long frame.
    ///
    /// **And an answer applied since the last pump** (M88/T88.3): the
    /// window answers a request after its frame, so the frame that shows
    /// the answer is one it must ask for.
    pub fn more_deferred(&self) -> bool {
        self.driver.more() || self.answer_changed
    }

    /// Install the spawner deferred work runs on — M28/T28.3.
    ///
    /// A shell calls this once. [`Threads`](fulgurite::spawn::Threads)
    /// is the default a windowed shell installs; a test installs
    /// [`Immediate`](fulgurite::spawn::Immediate) or
    /// [`Queued`](fulgurite::spawn::Queued) to control *when*.
    ///
    /// **A subscription declared before it starts on the next frame**
    /// (M94/T94.24, R-h-close-41): its start was refused for want of a
    /// spawner and reported once (`NotStarted`), and it is taken off the
    /// running list here so the next diff spawns it. One whose kind has
    /// no job stays where it is: asking again would answer the same.
    pub fn set_spawner(&mut self, s: Box<dyn fulgurite::spawn::Spawner<A::Msg>>) {
        self.spawner = Some(s);
        let mut k = 0;
        while k < self.unstarted.len() {
            let d = self.unstarted[k];
            if A::job_for(fulgurite::deferred::Descriptor { kind: d.0, step: 0, payload: d.1 }).is_none() {
                k += 1;
                continue;
            }
            self.unstarted.swap_remove(k);
            self.running.retain(|r| *r != d);
        }
        // take: once, when a spawner is installed, not on a frame; `spawn`
        // needs `&mut self`, so the list cannot be drained in place.
        for job in std::mem::take(&mut self.held) {
            self.spawn(job);
        }
    }

    /// Whether a spawner is installed — M92/T92.32. A session asks
    /// before installing the thread pool, so a spawner the program chose
    /// ([`program::Program::spawner`]) is not replaced by it.
    pub fn has_spawner(&self) -> bool {
        self.spawner.is_some()
    }

    /// Start one job. Its result comes back through the inbox and is
    /// applied by a later [`Host::pump`].
    ///
    /// Returns whether it started. **A spawn with no spawner installed
    /// is refused, not queued**: queueing it would mean work that runs
    /// at an unpredictable later moment — when a shell happens to
    /// install one — and a host that never installs one would
    /// accumulate jobs forever. The refusal is counted
    /// ([`Host::unspawned`]) rather than logged, because "how many did
    /// we drop" is a number.
    pub fn spawn(&mut self, job: fulgurite::spawn::Job<A::Msg>) -> bool {
        spawn_on(&mut self.spawner, &mut self.inbox, &mut self.ledger, &mut self.unspawned, job, false)
    }

    /// Subscriptions started and stopped since this host was made. A
    /// start is a job handed to a spawner, so one with no job or no
    /// spawner counts neither a start nor, when un-declared, a stop
    /// (R-h-close-41). **One the spawner then refuses counts both**
    /// ([`Threads`](fulgurite::spawn::Threads) at its `long_cap`): the
    /// host hears that refusal only through the application's `failed`,
    /// as `NotStarted`, so this counts what was handed, not what ran.
    /// What delivers is [`Host::subscriptions_running`] (R-h-close-40).
    pub fn subscription_counts(&self) -> (usize, usize) {
        (self.sub_started, self.sub_stopped)
    }

    /// Results dropped at the drain because the job that sent them had
    /// been stopped — M84/T84.7: a subscription no longer declared, whose
    /// job was told through its `JobTrack` and whose unapplied messages
    /// are discarded rather than applied. Monotonic; a test reads it as a
    /// difference. Counted apart from the epoch's drops ([`Inbox::stale`](fulgurite::inbox::Inbox::stale)).
    pub fn stopped_dropped(&self) -> usize {
        self.inbox.stopped_dropped()
    }

    /// Descriptors dropped because the loaded build does not recognise
    /// their `(kind, step)`.
    pub fn unknown_kind(&self) -> usize {
        self.unknown_kind
    }

    /// Run whatever the installed spawner is holding, and say how many.
    ///
    /// Only [`Queued`](fulgurite::spawn::Queued) holds anything; every
    /// other spawner answers zero. A test drives it through the host
    /// rather than keeping its own handle, because the spawner lives
    /// behind `dyn` here and a test that kept a handle would be
    /// asserting against a different object than the host uses.
    pub fn run_pending_jobs(&mut self) -> usize {
        self.spawner.as_mut().map_or(0, |s| s.run_pending())
    }

    /// How many spawned jobs are in flight — M47/T47.3: spawned, and not
    /// yet both finished and drained. **The ledger's length**, pruned
    /// first, so the answer is as of this call and not of the last frame.
    ///
    /// Jobs held for a spawner that is not installed yet are not in
    /// flight; [`Host::held_jobs`] counts those.
    pub fn in_flight(&mut self) -> usize {
        self.ledger.prune();
        self.ledger.len()
    }

    /// Subscriptions running now — what `ui.waitSettled` reports as
    /// `subscriptions` rather than counting against settling (M48/T48.2).
    ///
    /// **Every one counted here delivers** (M94/T94.0, R-h-shell-2): its
    /// sender is minted at [`fulgurite::inbox::Inbox::LIVE`], which no
    /// application cancel makes stale. It said 1 while every message the
    /// subscription sent after a cancel was dropped.
    ///
    /// **And none counted here lacks a job** (M94/T94.24, R-h-close-41):
    /// a declared subscription whose kind `job_for` does not know, or
    /// that no spawner started, is declared and not running.
    ///
    /// **Nor one whose job cannot deliver** (R-h-close-40): a spawner
    /// that refused it ([`Threads`](fulgurite::spawn::Threads) at its
    /// `long_cap`, reported to the application as `NotStarted`), or a
    /// body that returned. Such a subscription is not restarted while it
    /// stays declared -- the diff starts what *appears* -- so an
    /// application that wants it again un-declares it for a frame. Read
    /// from the ledger ([`fulgurite::spawn::Ledger::is_running`]), so it
    /// holds under any spawner.
    pub fn subscriptions_running(&self) -> usize {
        self.running
            .iter()
            .filter(|r| self.ledger.is_running(fulgurite::deferred::Descriptor { kind: r.0, step: 0, payload: r.1 }))
            .count()
    }

    /// **What `ui.waitSettled` waits on** — M48/T48.2: [`Host::in_flight`]
    /// less the jobs of running subscriptions. From the one ledger
    /// (`docs/plan-agent-truth.md` rule 2): a subscription's job is listed
    /// for as long as it runs, which would keep a subscribed application
    /// from ever settling, so it is counted apart
    /// ([`Host::subscriptions_running`]). A subscription's job is its
    /// declared `(kind, key)` at step 0.
    pub fn in_flight_unsubscribed(&mut self) -> usize {
        self.ledger.prune();
        let running = &self.running;
        self.ledger.descriptors().filter(|d| !is_subscription_job(running, d)).count()
    }

    /// The ledger itself: what [`Host::in_flight`] counts. As of the last
    /// prune; [`Host::reissuable`] is what a reload re-issues.
    pub fn ledger(&self) -> &fulgurite::spawn::Ledger<A::Msg> {
        &self.ledger
    }

    /// **What a hot swap hands the new build** — M49/T49.10 (R4-F3): every
    /// job in flight, oldest first, less the jobs of running
    /// subscriptions.
    ///
    /// In flight is the ledger's definition — spawned, and not yet both
    /// returned and drained ([`Ledger::unsettled`](fulgurite::spawn::Ledger::unsettled),
    /// read without a prune because a session saves through `&self`), so
    /// a result still sitting in this host's inbox is included: the inbox
    /// goes with this host, and the job must run again to be delivered.
    /// A subscription's job is left out for the reason
    /// [`Host::in_flight_unsubscribed`] leaves it out: the new build
    /// starts what its application declares, and re-issuing it too would
    /// run the stream twice. A **stopped** subscription's job, still
    /// unsettled, is left out too (M84/T84.7, by
    /// [`Ledger::unsettled`](fulgurite::spawn::Ledger::unsettled)): the
    /// application ended it, and re-issuing it would restart it. So is a
    /// job spawned before the application's last cancel (M91/T91.36):
    /// its results are dropped as stale here, and re-issued they would
    /// be applied by the new build.
    ///
    /// **Delivery is at least once** across the swap: the old build's
    /// worker cannot be stopped from outside (a thread cannot be). The
    /// old host's drop tells it to stop (R-h-close-39), but a job past
    /// its last `is_stopped` still finishes there — into an inbox nobody
    /// drains — and runs again under the new build. A job with a side effect may
    /// perform it twice. `book/src/events.md` says so beside the chains.
    pub fn reissuable(&self) -> Vec<fulgurite::deferred::Descriptor> {
        let running = &self.running;
        self.ledger.unsettled(self.inbox.epoch()).filter(|d| !is_subscription_job(running, d)).collect()
    }

    /// Spawn what an old build had in flight, through **this** build's
    /// `App::job_for` — M49/T49.10. The other half of
    /// [`Host::reissuable`], called by a hot library's boot after the
    /// restore.
    ///
    /// A descriptor already in flight here is **not spawned twice**: the
    /// new build's boot has already started its own boot jobs, and an old
    /// build's copy of the same job, still running at the swap, is that
    /// job. Matched one for one, so two identical requests from the old
    /// build and one boot job spawn one more. A descriptor this build has
    /// no job for is dropped and counted in [`Host::unknown_kind`], as
    /// `drain_outbox` drops one — never guessed at.
    pub fn reissue(&mut self, descs: &[fulgurite::deferred::Descriptor]) -> Reissued {
        self.ledger.prune();
        let mut here: Vec<fulgurite::deferred::Descriptor> = self.ledger.descriptors().collect();
        let mut out = Reissued::default();
        for d in descs {
            if let Some(i) = here.iter().position(|h| h == d) {
                here.swap_remove(i);
                out.already += 1;
                continue;
            }
            match A::job_for(*d) {
                Some(job) => {
                    // Asked again in this build (M104/T104.17, #21).
                    if self.spawn(fulgurite::spawn::Job { desc: *d, job, on_fail: Some(A::failed), long: A::long_job(*d) }) {
                        out.spawned += 1;
                    } else {
                        out.refused += 1;
                    }
                }
                None => {
                    self.unknown_kind += 1;
                    out.unknown += 1;
                }
            }
        }
        out
    }

    /// Timer firings that came due with no room in the outbox and were
    /// counted rather than pushed — M47/T47.2, R7-F4. Monotonic.
    ///
    /// Delivered plus this is every period that elapsed. Per timer, the
    /// same figure is `Timers::coalesced`.
    pub fn timer_coalesced(&self) -> u64 {
        self.timer_coalesced
    }

    /// How many spawns were refused for want of a spawner.
    pub fn unspawned(&self) -> usize {
        self.unspawned
    }

    /// **What the application's own tables have refused**, as of the
    /// last pump — M92/T92.36.
    ///
    /// The outbox, the timers and the subscription set are sized by the
    /// application (`Outbox<N>` and its siblings), and a full one
    /// refuses and counts. These are those counts, so a capacity chosen
    /// too small is a number a host, a test or an agent can read
    /// (`app.diagnostics`, the `deferred` block) rather than work that
    /// silently never ran.
    pub fn refusals(&self) -> fulgurite::deferred::Refusals {
        self.refusals
    }

    /// Say how many threads [`Host::pool`] may start. `Program::workers`
    /// calls this; unset, the pool is sized for the machine.
    pub fn set_workers(&mut self, workers: Workers) {
        self.workers = Some(workers);
    }

    /// **The thread pool a window installs for this host** —
    /// M92/T92.36.
    ///
    /// At the caps [`Host::set_workers`] gave, or else
    /// [`Workers::for_machine`] with this application's own subscription
    /// capacity: the pool is sized from the application and the program,
    /// and `fulgurite::spawn::Threads` holds no number of its own. It
    /// starts no thread until the first job.
    pub fn pool(&mut self) -> fulgurite::spawn::Threads {
        let w = self.workers();
        fulgurite::spawn::Threads::new(w.pool, w.long)
    }

    /// The caps this host's deferred work runs under: what
    /// [`Host::set_workers`] gave, or else [`Workers::for_machine`] with
    /// this application's own subscription capacity. [`Host::pool`] is
    /// built at them, and a program's own spawner is handed them
    /// ([`program::Program::spawner`], M92/T92.32).
    pub fn workers(&mut self) -> Workers {
        let subscriptions = self.app.subscriptions().map_or(0, |s| s.capacity());
        self.workers.unwrap_or_else(|| Workers::for_machine(subscriptions))
    }

    /// Job failures no application message reported — M47/T47.0, R7-F9.
    ///
    /// `FailFn`'s `None` means "this application does not model that
    /// failure", and this is where such a drop is counted (M47/T47.6): a
    /// panicking job in an application that leaves `App::failed` at its
    /// default used to leave a trace on stderr only. Read from the inbox's
    /// shared counter, because the failure is seen on a worker.
    pub fn unmodelled_failures(&self) -> usize {
        self.inbox.unmodelled()
    }

    /// **Take this application's platform requests** — M88/T88.3
    /// (`fulgurite::request`, seam S1).
    ///
    /// Drains [`App::requests`] to empty. A clipboard write's payload is
    /// asked of [`App::clip_for`] here, synchronously and in the build
    /// loaded now, and copied; a `None` is answered
    /// [`Refused(Empty)`](fulgurite::request::Refusal::Empty) at once,
    /// through [`Host::answer`], and not returned. The caller answers
    /// every request it is handed before it returns ([`Host::answer`]);
    /// a headless host answers nothing by itself.
    ///
    /// An application with no queue, or an empty one, gets `Vec::new()`,
    /// which does not allocate (`tests/alloc_gate.rs`).
    pub fn take_requests(&mut self) -> Vec<request::Outgoing> {
        use fulgurite::request::{Answer, Refusal, Request};
        let mut out = match self.app.requests() {
            Some(q) if !q.is_empty() => {
                // The queue's capacity is the application's, so the take
                // goes straight into the answer: one allocation, of what
                // was queued.
                let mut out = Vec::with_capacity(q.len());
                q.drain(|r| out.push(request::Outgoing { request: r, payload: request::Payload::None }));
                out
            }
            _ => return Vec::new(),
        };
        out.retain_mut(|o| match o.request {
            Request::ClipboardWrite { tag, .. } => match self.app.clip_for(tag).map(request::Payload::from) {
                Some(p) => {
                    o.payload = p;
                    true
                }
                None => {
                    self.answer(tag, Answer::Refused(Refusal::Empty));
                    false
                }
            },
            _ => true,
        });
        out
    }

    /// **Answer request `tag`, and apply what it means now** — M88/T88.3.
    ///
    /// [`App::answered`] turns the answer into a message **in the build
    /// loaded at this call**, and the message is applied here, with
    /// [`App::apply`] on the state — not parked for the next pump, which
    /// a swap landing first would replace with a message `hot::save`
    /// cannot carry (`docs/plan-platform-requests.md`, second review A1),
    /// and not posted to the inbox, whose refusal at capacity would drop
    /// an answer the platform has already acted on. What it changed is
    /// ordinary state: kept across a swap exactly when its field is
    /// `#[reload(keep)]`. A change sets `answer_changed`, which the next
    /// pump honours as the drains' own change flag and
    /// [`Host::more_deferred`] reports. `None` from `answered` is counted
    /// ([`Host::unmodelled_answers`]).
    ///
    /// Application code, unguarded here: `Local::answer` runs it inside
    /// the session's guard (M36).
    pub fn answer(&mut self, tag: u64, a: fulgurite::request::Answer<'_>) {
        match A::answered(tag, a) {
            Some(m) => {
                if A::apply(self.app.state_mut(), m) {
                    self.answer_changed = true;
                }
            }
            None => self.unmodelled_answers += 1,
        }
    }

    /// Answers [`App::answered`] answered `None` for — M88/T88.3.
    pub fn unmodelled_answers(&self) -> usize {
        self.unmodelled_answers
    }

    /// Whether an answer applied since the last pump changed something
    /// (M88/T88.3); the next pump takes it.
    pub fn answer_changed(&self) -> bool {
        self.answer_changed
    }

    /// A sender for deferred work, already carrying this host's waker.
    ///
    /// The one way an application gets one, so a sender minted before
    /// the waker was installed — which `inbox.rs` documents and
    /// `tests/inbox_wake.rs` pins — cannot happen by accident here.
    ///
    /// **A cancel does not silence it** (`Inbox::sender`; D6 in
    /// `docs/plan-review-fixes-282f4ac4.md`, pending the owner): the
    /// application holds it, so it is neither a job a cancel ends nor a
    /// subscription a declaration ends.
    pub fn sender(&self) -> fulgurite::inbox::Sender<A::Msg> {
        self.inbox.sender()
    }

    /// A physical point (what an OS reports) in the logical coordinates
    /// everything above the renderer uses.
    ///
    /// A shell must convert before `post`ing a pointer event, or clicks
    /// land at twice their coordinates on a 2x display.
    pub fn to_logical(&self, x: f32, y: f32) -> (f32, f32) {
        (x / self.scale, y / self.scale)
    }

    /// One frame: drain input, lay out, paint. Returns whether any event
    /// was consumed, which a real shell uses to decide whether to
    /// redraw.
    ///
    /// **A pump with nothing to do does nothing** (M53/T53.3): under a
    /// strategy that can skip, a frame with nothing marked, handled,
    /// applied or owed keeps the list it has and reports
    /// [`Retention::still`]'s
    /// damage — `None` for a tracking strategy. So a write to the tree
    /// must be marked (`Host::invalidate`) to be drawn at all.
    pub fn pump(&mut self) -> bool {
        self.pump_with(&mut BlockMetrics)
    }

    /// Same, with a caller-supplied text stack.
    ///
    /// **The order is [`fulgurite::driver::Driver::pump`]'s** since
    /// M92/T92.34 (`docs/seams-decision.md` §1): this lends the driver
    /// the application, the arrays and the input state, hands it the
    /// frame list as its sink and this host's own points in the order
    /// as its hooks (`hooks.rs`), and keeps the counters. A firmware's
    /// loop and a window's are that one sequence.
    pub fn pump_with(&mut self, metrics: &mut dyn TextMeasure) -> bool {
        let handled = self.pump_frame(metrics);
        // A zoom the state now asks for (M104/T104.9): drawn on this
        // call's frame, not the next input's.
        if self.rezoom() {
            return self.pump_frame(metrics) || handled;
        }
        handled
    }

    /// **One pump, without [`Host::rezoom`]** — M104/T104.9:
    /// [`Host::pump_with`]'s frame, for a caller that keeps a measurer per
    /// scale and so re-pumps itself after a zoom (a session's frame).
    pub fn pump_frame(&mut self, metrics: &mut dyn TextMeasure) -> bool {
        let t_pump = std::time::Instant::now();
        self.stages = frame_cost::StageTimes::default();
        let told = self.tell_view();
        let f = self.driver.pump(parts!(self), &mut hooks!(self, t_pump), metrics, &mut self.list);
        // A page keyed on state (M92/T92.94): the frame above was painted
        // from the state as `update` left it, and its damage is the
        // nodes'. A changed page owes every pixel no node covers.
        self.ask_page();
        self.frame += 1;
        self.passes.pumps += 1;
        self.stages.pump = t_pump.elapsed().as_nanos() as u64;
        (self.last_layout_ns, self.last_place_ns, self.last_paint_ns) =
            (self.stages.layout, self.stages.place, self.stages.paint);
        f.handled || told
    }

    /// How many nodes this host watches for visibility — M85/T85.3: the
    /// nodes whose table entry carries `NodeDesc::WATCHES_VIEW`, listed
    /// once at construction. `0` for a tree that watches nothing.
    pub fn watched_views(&self) -> usize {
        self.view_watch.len()
    }

    /// How many visibility changes wait for the next pump — M85/T85.3.
    /// While this is non-zero [`Host::next_deadline_ms`] answers
    /// `Some(0.0)`.
    pub fn views_pending(&self) -> usize {
        self.view_pending.len()
    }

    /// Advance animations by `dt` milliseconds; returns whether
    /// anything moved (T15.4).
    ///
    /// A host calls this once a frame with the interval it measured,
    /// and asks for another frame while it keeps returning `true`.
    /// Costs nothing for an application that animates nothing: the
    /// default `App::tick` returns `false` and inlines away.
    ///
    /// The host's own clocks advance here too: a wheel gesture's end
    /// (`Event::ScrollEnd`), hover intent (`Event::Linger`), and since
    /// M90/T90.3 the primary touch held still, which asks for a context
    /// menu at the touch point (`Event::ContextRequest`) and spends the
    /// touch so its lift is a cancel.
    ///
    /// [`fulgurite::driver::Driver::tick`] since M92/T92.34: the timers
    /// fire straight into the application's outbox
    /// ([`fulgurite::deferred::fire`], M47/T47.2), each firing answered
    /// at the drain by `App::now` or spawned as one job, and no timer
    /// thread exists. What it coalesced for want of outbox room is
    /// counted here ([`Host::timer_coalesced`]).
    pub fn tick(&mut self, dt_ms: f32) -> bool {
        let (done, moved) = self.driver.tick(&mut parts!(self), dt_ms);
        self.timer_coalesced += done.coalesced;
        moved
    }

    /// **How often the window should poll this host**, in ms — a live
    /// `.lss`'s key, M91/T91.43 (R-lss-3, D10). Not a deadline: a deadline
    /// is a frame, and a poll is a wake that asks [`Host::sheet_stale`] and
    /// draws only when it answers `true`, so a still window with a live
    /// sheet costs one loop-thread wake a poll and no frame
    /// (`docs/results-frame-cost.md`, the live `.lss` section). `None`
    /// without a live sheet.
    pub fn poll_ms(&self) -> Option<f32> {
        self.sheet_key.as_ref().and_then(|k| k.poll_ms())
    }

    /// Whether the next pump would re-read the sheet — the poll's
    /// question, asked without recording an answer, so the frame it asks
    /// for still sees the change (`SheetKey::stale`).
    pub fn sheet_stale(&self) -> bool {
        self.sheet_key.as_ref().is_some_and(|k| k.stale())
    }

    /// How long until this host's soonest timer is due, in milliseconds
    /// — M28/T28.11.
    ///
    /// **This is what a windowed loop waits on.** `ControlFlow::Wait`
    /// sleeps until input arrives, and an idle window produces no
    /// frames, so a deadline with nothing to check it on never fires.
    /// A shell reads this and waits *until* that instant instead;
    /// `None` means nothing is pending and the loop may wait
    /// indefinitely, which is today's behaviour.
    ///
    /// **Waiting is half of it** (M47/T47.1, R7-F1): the timers are
    /// checked by [`Host::tick`], so a shell that wakes at the instant
    /// must also draw a frame there, or the deadline passes unchecked.
    /// The figure is measured from the last tick, so the instant is that
    /// frame's start plus this, not "now" plus this.
    ///
    /// **The application's own wake is folded in** — M84/T84.3
    /// (`docs/results-images.md`): [`App::wake_in_ms`], which an animated
    /// image answers with its `Playback`'s next change. This asks it
    /// unguarded, for headless callers; a session asks it guarded and
    /// hands the answer to [`Host::next_deadline_with`].
    pub fn next_deadline_ms(&mut self) -> Option<f32> {
        let wake = self.app.wake_in_ms();
        self.next_deadline_with(wake)
    }

    /// [`Host::next_deadline_ms`] with the application's wake already
    /// asked — M84/T84.3. `wake` is what `App::wake_in_ms` answered,
    /// which `Local::next_deadline_ms` asks inside the session's guard so
    /// that a panic there raises M36's screen; this asks the application
    /// nothing else but its timers' accessor (`App::timers`). A wake that
    /// is not finite is ignored, and a negative one is due now.
    pub fn next_deadline_with(&mut self, wake: Option<f32>) -> Option<f32> {
        // The host's own entries: a visibility change waiting to be
        // delivered is due now (M85/T85.3) -- the pump that delivers it
        // is the frame its handler's write is drawn in -- and the
        // application's wake. The driver folds its clocks in: the
        // timers, a wheel gesture waiting to end (M57/B40), hover intent
        // (M57/B35) and the primary touch being held (M90/T90.3).
        let wake = wake.filter(|w| w.is_finite()).map(|w| w.max(0.0));
        let mine = if self.view_pending.is_empty() { wake } else { Some(0.0) };
        self.driver.deadline_ms(&mut self.app, mine)
    }

    /// Route one composition step to the focused node — T14.8.
    ///
    /// Returns whether anything changed, so a host knows whether to
    /// redraw. `false` when nothing is focused, the focused node is
    /// disabled or gone (`Host::live_focus`, M91/T91.9), or it does not
    /// edit text, which are the same answer from a caller's side.
    ///
    /// **A change marks the focused node's subtree** — M41/T41.1
    /// (`docs/plan-boundaries-repair.md` §1.1, R1-F2). The window routes
    /// `Ime::Preedit`, `Ime::Commit` and `Ime::Disabled` here and then
    /// pumps an empty queue, so none of the pump's own mark sites sees
    /// the edit. Until this mark, `Boundaries` skipped the field's
    /// `layout` — its scroll, its box and its clusters — and painted the
    /// commit against last frame's; `Everything` hid it. The same
    /// precise mark the pointer-state block uses, plus the arena flag the
    /// consumed path sets. `false` marks nothing.
    ///
    /// **Input queued before it is applied first** — M91/T91.9
    /// (R-core-event-4). The step is applied at once and `post` queues, so
    /// without that drain a commit landed ahead of typing queued
    /// before it ("ba" for `a` then `b`), and after a queued Tab in the
    /// field the Tab was leaving. The answer is also `true` when that
    /// drain handled something.
    ///
    /// Not an `Event`: a composition step carries a string, and `Event`
    /// is `Copy` and 16 bytes. Same reason `paste` is a method.
    pub fn compose(&mut self, c: fulgurite::event::Composition<'_>) -> bool {
        // Input queued before this step goes first (M91/T91.9,
        // R-core-event-4): `intake_now`.
        let drained = self.driver.intake_now(parts!(self), &mut hooks!(self, std::time::Instant::now()));
        let Some(i) = self.live_focus() else { return drained };
        let table = <A::Tree as fulgurite::Widget>::SUB_TABLE;
        let changed = self.app.tree_mut().node_mut(i).compose(c);
        if changed {
            mark_node(&mut self.driver.invalidation, table, Some(i as u32));
            self.driver.owe_arenas();
            self.reveal_edited(i);
        }
        changed || drained
    }

    /// **An edit with no dispatch owes the reveal dispatch would make** —
    /// M97/T97.2, R-k-core-frame-3 (`docs/reveal-decision.md` §2 item 2).
    /// [`Host::compose`] and the paste hook of [`Host::paste_taken_with`]
    /// change the focused node directly, so the pass's `reveal_owed`
    /// never sees them: a field scrolled out of its page took a whole
    /// composition unseen. The same request the pass makes, and its
    /// consumers marked, as the pass marks them.
    fn reveal_edited(&mut self, i: usize) {
        self.reveal(i, None);
    }

    /// **Show node `i`, or `rect` from it, in every scroller around it**
    /// — the framework's reveal request (`pass::reveal`, M95/T95.8),
    /// computed as the pass computes it: not out of an open modal
    /// (M98/T98.1, R-m-close-1), its consumers marked, and a re-hover owed,
    /// since the page moved under a still pointer (R-k-core-frame-4). The
    /// next frame lays the scrollers out. Answers whether any moved.
    ///
    /// Public for the agent's `input.scrollIntoView` (M99/T99.5,
    /// R-n-agent-5), which scrolled by synthesized vertical wheels and so
    /// never moved a horizontal scroller. `rect` names a repeater's row:
    /// `i` is then the repeater and `rect` the row's bounds, in logical
    /// window coordinates. Application code runs (each scroller's
    /// `on_event`), so a session calls it guarded.
    pub fn reveal(&mut self, i: usize, rect: Option<[f32; 4]>) -> bool {
        let mut consumed = pass::Consumed::default();
        let trap = pass::modal_span(&self.app, &self.states, &self.driver.overlays);
        let moved = pass::reveal(&mut self.app, &self.states, i as u32, rect, self.input.mods, trap, &mut consumed);
        if moved {
            self.driver.mark_handled::<A>(&consumed);
            self.driver.owe_rehover();
        }
        moved
    }

    /// The pointer shape for whatever the pointer is currently over —
    /// `docs/plan-desktop.md` T14.6.
    ///
    /// Read from the *resolved style*, not from `NodeState`: `Style` had
    /// room for a `Cursor` in its tail padding and `NodeState` did not,
    /// and `fixtures/embedded` asserts `NodeState`'s size (96 B since
    /// M63/T63.6; 76 when this was written) against the RAM budget in
    /// `docs/results-embedded.md`. The host
    /// has both arrays, so nothing needed to grow.
    ///
    /// The node the last pointer move **hit** wins, which is the deepest
    /// one — an ancestor's cursor must not override the leaf the pointer
    /// is actually on.
    ///
    /// **Read from the hit, not by scanning the hovered bits** — M44/T44.8.
    /// The scan walked the main table only, so a `Button` inside a
    /// `Repeat` row read as the repeater's own cursor, `Default` — the
    /// case T14.6 names (R15-F7). Dispatch records the hit's row part in
    /// `InputState::hover_inner`, and a virtualizer answers for its rows
    /// through `Node::inner_cursor`. It is also O(1) now, and the window
    /// calls this per event.
    pub fn cursor(&self) -> fulgurite::style::Cursor {
        let Some(i) = self.input.hovered.map(|i| i as usize) else {
            return fulgurite::style::Cursor::Default;
        };
        if i >= self.styles.len() {
            return fulgurite::style::Cursor::Default;
        }
        if let Some(inner) = self.input.hover_inner {
            if let Some(c) = self.app.tree().node(i).inner_cursor(inner) {
                return c;
            }
        }
        // The node's own answer for this point (M57/B48): a pane grid's
        // two kinds of divider.
        if let (Some(p), Some(st)) = (self.input.pointer, self.states.get(i)) {
            let local = fulgurite::Point { x: p.x - st.pos.x, y: p.y - st.pos.y };
            if let Some(c) = self.app.tree().node(i).cursor_at(local) {
                return c;
            }
        }
        self.styles[i].cursor
    }

    /// The focused node's selected text — what a copy sends to the
    /// clipboard (`docs/plan-desktop.md` T14.5).
    ///
    /// Borrowed, so this allocates nothing. `None` when nothing is
    /// focused, the focused node is disabled or gone (M91/T91.9), or it
    /// has no selection: there is nothing
    /// to copy either way, and a caller does not need to tell them
    /// apart.
    ///
    /// The *clipboard* is the windowing layer's business. A clipboard is
    /// a platform, and neither this crate nor the core has one.
    pub fn copy(&self) -> Option<&str> {
        let i = self.live_focus()?;
        self.app.tree().node(i).selection()
    }

    /// The focused node, if it can still take input — M91/T91.9
    /// (R-core-event-5). Inside the table, not [`pass::gone`] (styled
    /// away or laid out with no area) and not [`pass::disabled_at`]:
    /// dispatch's own test (C5, M57/A16), which drops such a focus on the
    /// next event. [`Host::compose`], [`Host::paste_taken_with`],
    /// [`Host::copy`] and [`Host::caret_rect`] (M97/T97.3) reach the
    /// focused node with no dispatch in between
    /// -- a window's IME and Ctrl+V -- and checked only the table bound,
    /// so a field disabled while it held focus still took "XY".
    fn live_focus(&self) -> Option<usize> {
        let i = self.input.focus? as usize;
        let table = <A::Tree as fulgurite::Widget>::SUB_TABLE;
        let live = i < table.len()
            && i < self.states.len()
            && i < self.styles.len()
            && !pass::gone(table.len(), &self.styles, &self.states, i)
            && !pass::disabled_at(table, &self.states, i);
        live.then_some(i)
    }

    /// The focused node's caret, in **physical** pixels (`[x0, y0, x1,
    /// y1]`) — M80/T80.5 (`docs/plan-text-fit.md`). What a window passes
    /// to `set_ime_cursor_area`, so an input method's candidate window
    /// opens beside the caret rather than at the window's origin.
    ///
    /// [`fulgurite::Node::caret_rect`] answers in logical pixels; this
    /// scales by [`Host::scale`] (M40), because the platform call takes
    /// the surface's pixels. `None` when nothing is focused, the focused
    /// node is disabled or gone (`Host::live_focus`, M97/T97.3,
    /// R-k-shell-1: a disabled field placed a candidate window at a caret
    /// that [`Host::compose`] refuses), or it has no caret.
    ///
    /// **Application code**: the answer comes from a widget. A window's
    /// session asks it guarded (`Session::caret_rect`).
    pub fn caret_rect(&self) -> Option<fulgurite::display::Rect> {
        let i = self.live_focus()?;
        let r = self.app.tree().node(i).caret_rect(&self.states, i)?;
        let k = self.scale;
        Some([r[0] * k, r[1] * k, r[2] * k, r[3] * k])
    }

    /// Paste `text` into the focused node **as one edit** — M45/T45.7.
    ///
    /// The focused node's [`fulgurite::Node::paste`] takes
    /// the whole string and answers how many characters it **kept**: a
    /// `TextArea` normalises line endings and keeps them, a `TextInput`
    /// strips them, a `NumberInput` keeps what its number rule allows.
    /// That count is what this returns. A node with no paste of its own
    /// gets the string as typing instead, one event per character with
    /// each line ending (`\r\n`, `\r`, `\n`) as an Enter press and
    /// release and other control characters dropped, dispatched straight
    /// away rather than queued; the count is then the events a node took.
    /// A line ending is delivered only to a node with a caret or one that
    /// has taken a character of the paste already, and dropped otherwise
    /// (M94/T94.7), so a pasted line does not activate a focused button. Nothing focused,
    /// or a focus that is disabled or gone (M91/T91.9), keeps nothing, and
    /// answers 0.
    ///
    /// **One pump, whatever the length.** This used to post one
    /// `Event::Text` per character and pump every 64 of them, each pump
    /// linear in the text — a 256 KB paste was 4,096 frames and quadratic
    /// (R8-F5) — and a `TextArea`, which takes a newline only as Enter,
    /// dropped every pasted line break while the count said it was
    /// delivered (R8-F4, R10-F5; `docs/results-text.md` T45.0 item 7).
    ///
    /// **The paste is marked**, the focused node's subtree, as
    /// [`Host::compose`] marks: the edit happens outside dispatch, so no
    /// pump mark site sees it. It is still an edit of the node that owns
    /// it, by the method typing uses, so a selection is replaced and the
    /// caret moves exactly as typing would.
    ///
    /// **Pumps with the `BlockMetrics` stand-in**, so it is for a headless
    /// caller whose frames use the stand-in too. A caller that lays out
    /// with a real text stack uses [`Host::paste_with`] and passes it —
    /// a window's session does.
    pub fn paste(&mut self, text: &str) -> usize {
        self.paste_with(text, &mut BlockMetrics)
    }

    /// [`Host::paste`], pumping with the caller's text stack — M41/T41.5.
    ///
    /// The one pump a paste makes lays the field out, and it must measure
    /// with the stack every other frame uses. `paste` pumped with
    /// `BlockMetrics` while the window that called it owned the real
    /// measurer, and the next real frame was served the stand-in's box
    /// and clusters: eight pasted `m`s 80 px wide against 131.2 typed,
    /// and a click after a paste landing on the wrong byte
    /// (`tests/paste_measurer.rs`; R2-F1, R10-F4). And since M45/T45.2
    /// the memo keys on the measurer as well (`TextMeasure::generation`),
    /// so a stand-in's box is not served to a real frame even from a
    /// caller that pumps with the wrong one.
    pub fn paste_with(&mut self, text: &str, metrics: &mut dyn TextMeasure) -> usize {
        self.paste_taken_with(text, metrics).unwrap_or(0)
    }

    /// [`Host::paste_with`], answering **whether the focused node took the
    /// paste** — M90/T90.5 (`docs/plan-desktop-integration.md`, X3).
    /// `None` when nothing took it: no live focus (none, or disabled or
    /// gone since it was focused, M91/T91.9), or a focused node whose own
    /// [`Node::paste`] answered `None` and which consumed none of the
    /// characters typed in its place — a `Button`, a `MenuBar` title. Then
    /// the window lets Ctrl+V go on as a key, so an Edit menu's Paste
    /// accelerator can answer it. `Some(kept)` otherwise, `Some(0)` for a
    /// node that took the paste and kept nothing. Pumps either way.
    ///
    /// Input queued before the paste is dispatched first, in order, as
    /// [`Host::compose`] does (M91/T91.9, R-core-event-4).
    pub fn paste_taken_with(&mut self, text: &str, metrics: &mut dyn TextMeasure) -> Option<usize> {
        // Input queued before the paste goes first (M91/T91.9,
        // R-core-event-4): `intake_now`. Its marks are paid by the pump
        // below.
        self.driver.intake_now(parts!(self), &mut hooks!(self, std::time::Instant::now()));
        let table = <A::Tree as fulgurite::Widget>::SUB_TABLE;
        let focus = self.live_focus();
        let hooked = focus.and_then(|i| self.app.tree_mut().node_mut(i).paste(text).map(|n| (i, n)));
        let kept = match hooked {
            Some((i, n)) => {
                if n > 0 {
                    mark_node(&mut self.driver.invalidation, table, Some(i as u32));
                    self.driver.owe_arenas();
                    self.reveal_edited(i);
                }
                Some(n)
            }
            None if focus.is_some() => self.paste_as_typing(text),
            None => None,
        };
        self.pump_with(metrics);
        kept
    }

    /// A paste into a node with no paste of its own: typing, dispatched
    /// now rather than queued, so no pump happens mid-paste. `None` when
    /// no character was consumed — the node did not take the paste.
    ///
    /// **A newline is a line break only for a node that takes text**
    /// (M94/T94.7, R-h-shell-1) — a newline being every character
    /// [`fulgurite::text::ends_line`] names, `\r\n` once (M100/T100.8:
    /// it was `\r` and `\n`, so a pasted U+2028 was typed as a character
    /// and a VT dropped as a control): an Enter press *and its release*, as
    /// typing it would be, for a node with a caret (`Node::caret_rect`
    /// answers, the question `hooks::focus_owns` and the IME area ask) or
    /// one that has taken a character of this paste already; dropped as
    /// a control character otherwise. It was a press alone, for any node:
    /// a focused `Button` was activated by a pasted line ending, so
    /// Ctrl+V answered `Some(1)` and no Paste accelerator ran, and the
    /// press left Enter held (M57/A10), so the next real Enter read as a
    /// repeat and was swallowed.
    fn paste_as_typing(&mut self, text: &str) -> Option<usize> {
        let mut consumed = pass::Consumed::default();
        let (mut handled, mut kept) = (false, 0);
        let mut breaks = self.live_focus().is_some_and(|f| {
            fulgurite::widget::Node::node(self.app.tree(), f).caret_rect(&self.states, f).is_some()
        });
        let mut chars = text.chars().peekable();
        // line-break: the predicate decides the break (M100/T100.8); `'\r'` only pairs a CRLF into one Enter.
        while let Some(c) = chars.next() {
            let ev = match c {
                c if fulgurite::text::ends_line(c) && !breaks => continue,
                c if fulgurite::text::ends_line(c) => {
                    if c == '\r' && chars.peek() == Some(&'\n') {
                        chars.next();
                    }
                    Event::Key { key: fulgurite::Key::Enter, down: true }
                }
                c if c.is_control() => continue,
                ch => Event::Text { ch },
            };
            let took = self.driver.dispatch_now(&mut parts!(self), &ev, &mut consumed);
            handled |= took;
            kept += took as usize;
            breaks |= took && matches!(ev, Event::Text { .. });
            // The press's release, so no key is left held: what a key
            // typed does, and what keeps the next real Enter a press. Not
            // a character, so not counted.
            if let Event::Key { key, down: true } = ev {
                // Discarded on purpose (M97/T97.9; the dispatch-answers scan's
                // ALLOW, M98/T98.10): the release goes to the field that took the press,
                // and `mark_handled` below marks the whole set.
                #[allow(clippy::let_underscore_must_use)]
                let _ = self.driver.dispatch_now(&mut parts!(self), &Event::Key { key, down: false }, &mut consumed);
            }
        }
        if handled {
            self.driver.mark_handled::<A>(&consumed);
        }
        handled.then_some(kept)
    }

    /// What the frame just pumped changed, against the frame before it,
    /// in **physical** pixels — the surface's space, not layout's.
    /// Retention observes the paint stream after `Scaled` has multiplied
    /// it (M40/T40.1), so a region here is what a rasteriser must redraw
    /// as it stands; nothing downstream converts it.
    pub fn damage(&self) -> Damage {
        self.driver.damage()
    }

    /// What a surface buffer `age` frames old needs redrawn, and bank
    /// the accumulated damage as presented. In **physical** pixels, like
    /// [`Host::damage`].
    ///
    /// The question a shell presenting into a multi-buffered surface
    /// must ask instead of [`Host::damage`]: `age` comes from the
    /// surface — softbuffer reports it per buffer — 0 meaning its contents are
    /// unspecified. Call it once per presented frame — it counts
    /// presents, and a shell that pumps twice for one frame (a
    /// stylesheet swap between passes) must not call it twice.
    pub fn take_damage_for_age(&mut self, age: u8) -> Damage {
        self.driver.retain.take_damage_for_age(age)
    }

    /// Hand the frame to a renderer. The renderer is chosen by the
    /// caller and never appears in a widget signature.
    ///
    /// The list is already in physical pixels — `pump` painted it
    /// through `Scaled` — so a renderer needs to know nothing about the
    /// scale factor.
    pub fn render(&self, r: &mut dyn Renderer) {
        r.render_scene(Scene::whole(&self.list, self.size.0, self.size.1));
    }

    /// Convenience: click at a point, as two ordinary queued events.
    pub fn click(&mut self, x: f32, y: f32) {
        self.post(Event::down(x, y));
        self.post(Event::up(x, y));
    }

    /// The node under a point, for tests and tooling.
    pub fn probe(&self, x: f32, y: f32) -> Option<fulgurite::Hit> {
        pass::hit_test(self.app.tree(), &self.states, x, y)
    }
}

/// The pointer events the **primary touch** stands for — M44/T44.4.
///
/// `Begin` of a finger when none is primary makes it primary and is a
/// move and a left press at its point; the primary's `Move` is a move,
/// its `End` a release and its `Cancel` a `PointerCancel`, and either of
/// the last two ends it. Every other finger, and every other event,
/// stands for nothing. On X11 winit also synthesises a `CursorMoved` for
/// the first touch; that arrives as one more move and never as a second
/// press (`tests/touch_as_pointer.rs`).
/// Whether `d` is the job of a running subscription: its declared
/// `(kind, key)` at step 0 (M48/T48.2). One predicate for the two readers
/// that leave such jobs out — settling, and a swap's re-issue.
/// [`Host::spawn`], over the fields it uses, so the outbox drain can
/// call it while the application is borrowed (M92/T92.31).
fn spawn_on<M: Send + 'static>(
    spawner: &mut Option<Box<dyn fulgurite::spawn::Spawner<M>>>,
    inbox: &mut fulgurite::inbox::Inbox<M>,
    ledger: &mut fulgurite::spawn::Ledger<M>,
    unspawned: &mut usize,
    job: fulgurite::spawn::Job<M>,
    subscription: bool,
) -> bool {
    match spawner.as_mut() {
        Some(s) => {
            // **Listed before it can land** — M47/T47.3. The sender
            // is the job's own, so the drain can say which job each
            // result came from, and its drop says the body returned.
            //
            // **A subscription's sender outlives a cancel** — M94/T94.0,
            // R-h-shell-2 (D1): a cancel ends jobs, and a subscription
            // still declared is never restarted, so a sender at the old
            // epoch would go silent for good while the host reported it
            // running. Named by the caller rather than read from
            // `job.long`, which any spawner of its own may set.
            let (tx, track) = if subscription { inbox.subscription_sender() } else { inbox.tracked_sender() };
            ledger.record(job.desc, track);
            s.spawn(job, tx);
            true
        }
        None => {
            // **The refusal is reported as a failure too**, not only
            // counted — M28/T28.9. A chain whose next step was never
            // spawned stalls exactly as one whose job panicked does,
            // and the application cannot tell the difference from
            // the outside unless it is told.
            *unspawned += 1;
            if let Some(f) = job.on_fail {
                if let Some(m) = f(job.desc, fulgurite::spawn::Failure::NotStarted) {
                    inbox.post(m);
                }
            }
            false
        }
    }
}

/// How many threads a window's spawner may start — M92/T92.36.
///
/// `Program::workers` sets it. Until T92.36 both were constants in the
/// core's pool (4 and 32), which no application could change.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Workers {
    /// The most pool workers. Started lazily, one when a job arrives and
    /// none is free; at least one is always allowed.
    pub pool: usize,
    /// The most threads for subscriptions' jobs alive at once. Past it a
    /// subscription is not started and its failure is reported.
    pub long: usize,
}

impl Workers {
    /// What a program that does not say gets: a pool of the machine's
    /// parallelism, held between 2 and 4, and room for twice
    /// `subscriptions` long threads.
    ///
    /// At least two workers so one slow job cannot hold a timer's job
    /// back; at most four because a UI's deferred work is short and
    /// rare. Twice the subscription capacity because a body that
    /// ignores its stop flag keeps its thread a while after it is
    /// stopped (M91/T91.35). `subscriptions` is the application's own
    /// table size, so an application that declares none starts none.
    pub fn for_machine(subscriptions: usize) -> Workers {
        let n = std::thread::available_parallelism().map_or(2, |n| n.get());
        Workers { pool: n.clamp(2, 4), long: 2 * subscriptions }
    }
}

fn is_subscription_job(running: &[(u64, u64)], d: &fulgurite::deferred::Descriptor) -> bool {
    d.step == 0 && running.contains(&(d.kind, d.payload))
}

/// What [`Host::reissue`] did with an old build's work in flight —
/// M49/T49.10. Plain counts, so it can cross a library seam as integers.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Reissued {
    /// Spawned under this build's `App::job_for`.
    pub spawned: usize,
    /// Already in flight here (a boot job this build started itself), so
    /// not spawned again.
    pub already: usize,
    /// This build has no job for its `(kind, step)`: dropped, and counted
    /// in [`Host::unknown_kind`] too.
    pub unknown: usize,
    /// Refused for want of a spawner ([`Host::unspawned`]).
    pub refused: usize,
}

/// Background colour a shell clears to before rendering.
pub const CLEAR: Color = Color(255, 255, 255, 255);

/// **An application's zoom, as the host applies it** — M104/T104.9
/// (issue #13; the owner's bounds, 2026-12-21): a value that is not
/// finite or not above zero is 1.0, and the rest is clamped to 0.25–8.
pub fn zoom_of(zoom: f32) -> f32 {
    if zoom.is_finite() && zoom > 0.0 { zoom.clamp(0.25, 8.0) } else { 1.0 }
}

/// Everything a command list needs to be drawn, for renderers that want
/// to walk it without matching on `Cmd` themselves.
/// The features this shell was compiled with that change what a live
/// drive observes — M42/T42.1, `process.features` in `app.diagnostics`.
///
/// `lint` (the stylesheet lint), `agent` (the endpoint),
/// `shadow-oracle`, `reload`, and since M81/T81.1 `shaping` (whether the
/// window can paint shaped text at all). **Not the strategy** — it was, as the
/// `everything` feature, until M55/T55.4; it is the session's type
/// parameter now, reported as `process.strategy`. A drive leg declares which of these it
/// expects, and `scripts/live/launch.py` refuses a process that reports
/// otherwise: `shadow-oracle` and `reload` decide whether `app.shadow` and
/// `app.failure` can say anything at all, and "cannot say" must not be
/// read as "no" (`docs/plan-drive-identity.md` §0).
pub fn process_features() -> Vec<&'static str> {
    let mut f = Vec::new();
    for (on, name) in [
        (cfg!(feature = "lint"), "lint"),
        (cfg!(feature = "agent"), "agent"),
        (cfg!(feature = "shadow-oracle"), "shadow-oracle"),
        (cfg!(feature = "reload"), "reload"),
        (cfg!(feature = "shaping"), "shaping"),
    ] {
        if on {
            f.push(name);
        }
    }
    f
}

pub fn for_each_rect(list: &DisplayList, mut f: impl FnMut([f32; 4], Color)) {
    for c in &list.cmds {
        if let Cmd::Rect { rect, color } = c {
            f(*rect, *color);
        }
    }
}
