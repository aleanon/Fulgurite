//! **A running application with its type erased** — M37/T37.1
//! (`docs/plan-window-reload.md` §1).
//!
//! A window drives a [`Host`], and a `Host<A>` is generic over the
//! application. For a window that reloads that cannot work: the tree
//! holds code (handler `fn`s, every widget's `layout` and `paint`
//! monomorphised over the application's types), so a `Host<A>` compiled
//! into the loader would be the loader's code forever. **The `Host`
//! lives in the library**, and the window drives it through [`Session`]:
//! input in, a frame out, the title, the cursor, the agent's requests.
//!
//! The same trait carries a statically linked application — [`Local`] —
//! so the window has one path, not a static one and a hot one that can
//! drift. A hot library hands the loader a `Box<dyn Session>` it built
//! itself, behind the ABI stamp (`fulgurite_reload::abi`), because
//! the loader borrows its values in place: the boundary is pointers, not
//! bytes, by measurement (`docs/step4-hot-reload.md`, T37.0).
//!
//! **Every method that runs application code catches a panic inside the
//! library** when recovery is on (M36): a hot library has its own std,
//! and a panic must not unwind across into the loader's.

use std::borrow::Cow;
use std::sync::Arc;

use fulgurite::display::{Color, DisplayList};
use fulgurite::event::{App, Composition};
use fulgurite::retain::Damage;
use fulgurite::style::Cursor;
use fulgurite::Event;

use crate::fonts::{FontSource, Fonts};
use crate::program::Program;
use fulgurite::cx::TextMeasure;
use crate::Host;
use fulgurite::invalidate::Invalidation;
use fulgurite::retain::Retention;

/// The strategy and the retention a session runs when its program does
/// not choose one (M55/T55.4, M92/T92.32) — defined beside [`Program`],
/// which carries both choices.
pub use crate::program::{DefaultInval, DefaultRetain};

/// What a renderer reads from a frame: the list, how much of it is
/// stale for a surface of a given age, what it cost to build, and the
/// application's images.
pub trait FrameSource {
    fn list(&self) -> &DisplayList;
    fn take_damage_for_age(&mut self, age: u8) -> Damage;
    /// `(layout_ns, paint_ns)` of the last frame.
    fn timings(&self) -> (u64, u64);
    /// **The application's image store**, which a renderer resolves each
    /// `Cmd::Image` through before the window's own — M84/T84.6
    /// (`docs/plan-images-in-motion.md`, `docs/results-images.md`).
    ///
    /// Asked on every present and never held: the window re-asks the
    /// session each time, so a store the application wrote in `apply` or
    /// `tick` is the one drawn, and a hot build's store reaches the
    /// renderer across a swap (rule 3, `docs/plan-program.md`) — which the
    /// window-side `Program::images`, read once, cannot do.
    ///
    /// | setting | side | read |
    /// |---|---|---|
    /// | `Program::images` | window | once, into the window's config, moved into each backend |
    /// | [`App::images`] | session | every present, through this method |
    ///
    /// A [`Host`] answers [`App::images`], or `None` while it shows M36's
    /// panic screen; a [`Local`] the same, the application asked inside its
    /// frame's guarded entry first; the reload crate's `Hot` forwards; the
    /// window's error-bar frame forwards to the session under it.
    /// **Required**: a forwarding wrapper that inherited a `None` default
    /// would blank every application image in silence.
    fn images(&self) -> Option<&dyn fulgurite::ImageSource>;
}

impl<A: App, R: fulgurite::retain::Retention, I: fulgurite::invalidate::Invalidation> FrameSource
    for Host<A, R, I>
{
    fn list(&self) -> &DisplayList {
        &self.list
    }
    fn take_damage_for_age(&mut self, age: u8) -> Damage {
        Host::take_damage_for_age(self, age)
    }
    fn timings(&self) -> (u64, u64) {
        Host::timings(self)
    }
    /// [`App::images`], unguarded — a `Host` is not a recovering session
    /// — or `None` while a caught panic is being shown: the screen draws
    /// no application image, and the application is not asked.
    fn images(&self) -> Option<&dyn fulgurite::ImageSource> {
        #[cfg(panic = "unwind")]
        if self.failure().is_some() {
            return None;
        }
        self.app.images()
    }
}

/// What the window's renderer offers a session: presenting a frame, and
/// its pixels back — for the agent, which lives with the tree.
pub trait Screen {
    /// Present the frame, and say what it cost — `damaged_px` above all,
    /// because a frame an agent's input pumped is presented **here**,
    /// inside the request, and the redraw after it usually finds nothing
    /// left to draw (M48/T48.4). `FrameTimes::default()` from a screen
    /// that measures nothing.
    fn present(&mut self, src: &mut dyn FrameSource, page: Color) -> FrameTimes;
    /// What the renderer drew, as RGBA8. **`&mut self` because a call
    /// may read the GPU back** (M88/T88.2, `Backend::frame_rgba`): the
    /// window's screen forwards to its backend, which copies its target
    /// on each call.
    fn frame_rgba(&mut self) -> Option<(u32, u32, &[u8])>;
    /// What the display server shows, when that is checkable.
    fn fetch_rgba(&mut self) -> Option<(u32, u32, Vec<u8>)>;
}

/// **A [`Screen`] with no window behind it** — M60/T60.0: a software
/// canvas the session's frames are drawn into, for a headless drive
/// through [`Session::agent`] (`input.*` presents here, `ui.screenshot`
/// reads it back). What a window's backend does, minus the window: the
/// damaged regions are cleared and replayed, as `Surface::present` does,
/// and `source: "surface"` has nothing to read.
pub struct Offscreen {
    pub canvas: crate::software::Canvas,
    /// The age of the canvas's content, for `take_damage_for_age`: 0
    /// until the first present, then 1 — one buffer, always last frame's.
    age: u8,
}

impl Offscreen {
    /// A `width × height` canvas that draws text with `font`, or with the
    /// block stand-in when there is none.
    ///
    /// **It finds no face of its own** (M92/T92.10): until then it asked
    /// `FontStack::system()` itself, so a session given other faces was
    /// measured with one stack and drawn with another. For a session's
    /// frames use `Offscreen::for_session`, which takes the stack the
    /// session measures with.
    pub fn new(width: u32, height: u32, font: Option<&dyn Fonts>) -> Self {
        let canvas = match font {
            Some(f) => crate::software::Canvas::with_font(width, height, f),
            None => crate::software::Canvas::new(width, height),
        };
        Offscreen { canvas, age: 0 }
    }

    /// **A canvas for `session`'s frames, and the session's fonts lent to
    /// it** — M92/T92.10 (`docs/seams-decision.md` §4): the three steps of
    /// `fonts::lend` and a canvas over the stack they answer. The
    /// session then measures with the stack this canvas draws with — its
    /// program's faces (`Program::fonts`) in its program's mode
    /// (`Program::shaping`) — which is what a window's slot does for its
    /// backend.
    #[cfg(feature = "fonts")]
    pub fn for_session(width: u32, height: u32, session: &mut dyn Session) -> Self {
        Self::new(width, height, crate::fonts::lend(session).as_deref())
    }
}

impl Screen for Offscreen {
    fn present(&mut self, src: &mut dyn FrameSource, page: Color) -> FrameTimes {
        let t = std::time::Instant::now();
        let viewport = [0.0, 0.0, self.canvas.width as f32, self.canvas.height as f32];
        let damage = src.take_damage_for_age(self.age);
        self.age = 1;
        // Through `Renderer` (M92/T92.46): the damage, the page and the
        // frame's image store, which is asked before the canvas's own
        // (M84/T84.6), in one scene.
        let damaged_px = damage
            .regions(viewport)
            .map(|area| ((area[2] - area[0]) as f64 * (area[3] - area[1]) as f64).max(0.0) as u64)
            .sum();
        fulgurite::Renderer::render_scene(
            &mut self.canvas,
            fulgurite::Scene {
                list: src.list(),
                width: viewport[2] as u32,
                height: viewport[3] as u32,
                damage,
                page: Some(page),
                images: src.images(),
                text: None,
            },
        );
        let (layout_ns, paint_ns) = src.timings();
        let render_ns = t.elapsed().as_nanos() as u64;
        FrameTimes {
            layout_ns: Some(layout_ns),
            paint_ns: Some(paint_ns),
            render_ns: Some(render_ns),
            present_ns: Some(0),
            frame_ns: Some(render_ns),
            damaged_px: Some(damaged_px),
            input_latency_ns: None,
            atlas_give_ups: None,
        }
    }
    fn frame_rgba(&mut self) -> Option<(u32, u32, &[u8])> {
        Some((self.canvas.width, self.canvas.height, &self.canvas.pixels))
    }
    fn fetch_rgba(&mut self) -> Option<(u32, u32, Vec<u8>)> {
        None
    }
}

/// A running application, as a window drives it. Object-safe, and every
/// value it passes is either `Copy` or owned by the caller's side of the
/// call — except the display list, which a renderer borrows in place, and
/// the program's shader table ([`Session::shaders`], M83/T83.4), which a
/// backend borrows for one `Backend::set_shaders` call and copies from.
///
/// **Its shape is part of the ABI stamp** ([`abi_fields`]): a method
/// added here moves every slot of the vtable after it.
pub trait Session: FrameSource {
    /// Queue an input event. **Refused while a panic is shown**
    /// (M91/T91.37): it would replay into the application on retry.
    fn post(&mut self, ev: Event);
    /// The focused field's selected text. **Guarded, and so `&mut`**
    /// (M98/T98.4, R-m-close-3): the read runs the focused widget's
    /// `selection`, and a panic there raises M36's screen (`None`) rather
    /// than answering nothing and leaving the application running past
    /// it. A caller that sees `failed()` after it draws the screen.
    fn copy(&mut self) -> Option<String>;
    /// Whether any node has focus — the clipboard shortcuts route a key
    /// on when nothing does (M45/T45.9).
    fn has_focus(&self) -> bool;
    /// The focused node's index, if any — M91/T91.27. The window compares
    /// it across frames and resets the platform's input method when focus
    /// moves away from a node that had a caret: a field commits its
    /// composition on blur (D1), and the input method, which never saw a
    /// blur inside the window, would otherwise keep composing and could
    /// deliver the same text again into the next field.
    fn focus(&self) -> Option<u32>;
    /// Paste into the focused node as one edit; the characters it kept
    /// (`Host::paste_with`, M45/T45.7). **`None` when the focused node did
    /// not take the paste** (`Host::paste_taken_with`, M90/T90.5, X3): its
    /// own paste answered `None` and it consumed none of the text typed in
    /// its place — a `Button`, a menu bar's titles — or nothing is
    /// focused. The window then lets the Ctrl+V go on as a key, so a menu's
    /// Paste accelerator can answer it. `Some(0)` when a panic was caught:
    /// the node was asked, and the key is spent.
    fn paste(&mut self, text: &str) -> Option<usize>;
    /// An input-method step. Whether anything changed.
    fn compose(&mut self, c: Composition<'_>) -> bool;
    /// **Where the focused node's caret is**, in physical pixels
    /// (`Host::caret_rect`) — M80/T80.5: what the window passes to
    /// `set_ime_cursor_area` after a frame. `None` without focus, from a
    /// node with no caret, while a panic is shown, and when asking
    /// panicked.
    ///
    /// **Guarded, and `&mut`**: the answer is a widget's
    /// `Node::caret_rect`, application code, so a panic in it raises M36's
    /// screen through the host's guard instead of unwinding across the
    /// seam. The `&self` catch `copy` and `title` use answers a fallback
    /// and records nothing, so a panicking caret would have been a silent
    /// `None` (`docs/plan-text-fit.md`, "What building found", T80.5).
    fn caret_rect(&mut self) -> Option<[f32; 4]>;
    /// The display's scale. **Applied whatever state the session is in**,
    /// M36's screen included, so the screen is drawn at the scale it is
    /// shown at; the half that is widget code (the `@media` queries, which
    /// can ask a widget's state and cascade the tree) runs inside the
    /// guard, or on the first frame after a retry (M98/T98.4,
    /// R-m-shell-1: `Host::set_scale_deferred`, `Host::settle_view`).
    fn set_scale(&mut self, scale: f32);
    fn scale(&self) -> f32;
    fn to_logical(&self, x: f32, y: f32) -> (f32, f32);
    /// The surface's size, applied as [`Session::set_scale`] is: always,
    /// with its widget-code half guarded (M98/T98.4).
    fn resize(&mut self, width: u32, height: u32);
    /// **What the platform covers at each edge** — M92/T92.53
    /// (R-g-mob-5): `[left, top, right, bottom]` in physical pixels
    /// ([`Host::set_insets`]). The window reads them from the platform
    /// (`content_rect` on Android) and sets them before the frame they
    /// apply to; `[0; 4]` until it does. **Required**: `impl Session for
    /// Hot` must forward it, or a swapped-in build lays out under the
    /// status bar.
    fn set_insets(&mut self, insets: [u32; 4]);
    /// **Where the application is in its platform's lifecycle** —
    /// M92/T92.54 (R-g-mob-9): the window calls it from its own
    /// `suspended`, `resumed` (after a suspend, not at launch) and
    /// `memory_warning`, and the session hands it to the program's hook
    /// (`Program::on_lifecycle`) at once, guarded. Whether to draw again.
    /// **Required**: a `Hot` that does not forward it leaves a swapped-in
    /// build deaf to its lifecycle.
    fn lifecycle(&mut self, l: crate::program::Lifecycle) -> bool;
    /// **One frame's application code** — tick, pump, and a zero-`dt`
    /// tick that asks whether anything is still moving — or, when a
    /// panic is being shown, the panic screen at `width × height`.
    /// Whether to draw again.
    ///
    /// **A daemon's windowless session is pumped through this too**
    /// (M89/T89.6, `docs/plan-windows.md`): the window crate calls
    /// `frame(dt, 1, 1)` at the session's deadline and on its waker, drops
    /// the frame's damage, and presents nothing — so its timers, its
    /// `App::wake_in_ms` and its inbox run with no window and no new
    /// method (review A14).
    fn frame(&mut self, dt_ms: f32, width: u32, height: u32) -> bool;
    /// Whether a panic is being shown (M36).
    fn failed(&self) -> bool;
    /// Clear a shown panic so the next frame runs again, and empty the
    /// input queue (M91/T91.37). Whether this build can recover at all.
    fn retry(&mut self) -> bool;
    /// The window's title now. **Borrowed when it is a constant**
    /// (M92/T92.68, R-g-desk-13): the window asks after every frame and
    /// sets it only when it changed, and an owned `String` here was a heap
    /// allocation on every frame of every window (`tests/alloc_gate.rs`,
    /// `session_after_frame`). A title that is a function of the state is
    /// computed each time and may own its text.
    fn title(&self) -> Cow<'static, str>;
    /// **The pointer's shape over what it is on** — the hovered node's
    /// `Node::inner_cursor` or `Node::cursor_at`, else its style's.
    ///
    /// **Guarded, and `&mut`** (M98/T98.4, R-m-shell-1), as
    /// [`Session::caret_rect`] is: the answer is widget code, and asked
    /// bare it let a panicking `cursor_at` kill a recovering window instead
    /// of raising M36's screen. The window asks after a frame, so a panic
    /// here flips [`Session::failed`] after the frame was drawn; the window
    /// then asks for a redraw, or an idle window would show no screen.
    /// [`Cursor::Default`] when it panicked and while the screen is up.
    fn cursor(&mut self) -> Cursor;
    /// What the window waits on after a frame: the host's soonest
    /// deadline, the application's `App::wake_in_ms` among them, asked
    /// guarded (M84/T84.3). `None` waits for input.
    fn next_deadline_ms(&mut self) -> Option<f32>;
    /// **How often to poll this session on an idle window**, in ms, or
    /// `None` — M91/T91.43 (D10): `Host::poll_ms`, a live `.lss`. Not a
    /// deadline: at the instant the window asks [`Session::poll`], and
    /// draws a frame only when it answers `true`.
    fn poll_ms(&mut self) -> Option<f32>;
    /// Whether what the poll watches changed, so the window should draw:
    /// `Host::sheet_stale`. Asked without a frame, and without recording
    /// the answer, so the frame it asks for still sees the change.
    fn poll(&mut self) -> bool;
    fn more_deferred(&self) -> bool;
    /// Wake the window's loop from a worker (M28/T28.1).
    fn set_waker(&mut self, waker: Arc<dyn fulgurite::inbox::Waker>);
    /// The page colour the frame is cleared to, **asked at every
    /// present**: a program may key it on state ([`Program::page_by`],
    /// M92/T92.94), so it is not a constant to read once.
    fn page(&self) -> Color;
    /// Answer one agent request, as JSON text. A session built without
    /// the agent answers with an error, so the vtable does not depend on
    /// the feature.
    ///
    /// **A panic in the agent itself is a `-32603` reply** naming the
    /// method and where it happened, and the session keeps answering
    /// (M39/T39.5). **A panic in application code the agent reached is
    /// not**: it unwinds out of this call under [`Crashing`], as it
    /// would from a frame (M36 rule 3), and under [`Recovering`] it is
    /// M36's to show.
    fn agent(&mut self, req: &str, screen: &mut dyn Screen) -> String;
    /// Feed the agent's journal the frame just drawn, with what it cost
    /// as the window measured it (M48/T48.3).
    fn agent_frame_done(&mut self, timing: FrameTimes);
    /// What a swap carries, as bytes: the application's `#[reload(keep)]`
    /// state and, beside it, the host's work in flight (M49/T49.10) —
    /// whatever the installed [`Saver`] writes. Empty for a session that
    /// cannot reload.
    fn save(&self) -> Vec<u8>;
    /// What restoring saved state onto this session could not keep — one
    /// line per field that fell back to its boot value, naming it and why
    /// (M37/T37.3, `docs/plan-window-reload.md` §2.4). Drained.
    fn take_restore_log(&mut self) -> String;
    /// What [`Session::start_carried`] did with the previous build's work
    /// in flight — M49/T49.10 (`Host::reissue`). All zeros for a session
    /// that was not booted from a swap, or whose carried work has not
    /// been started.
    fn reissued(&self) -> crate::Reissued;
    /// The surface holds pixels this session did not draw — a window's
    /// own overlay, now gone: repaint all of it, in every buffer
    /// (`Host::repaint_all`).
    fn repaint_all(&mut self);
    /// What the last frame changed, in physical pixels (`Host::damage`)
    /// — M53/T53.4. A window that asked for a frame because of input
    /// presents nothing when this is `Damage::None`.
    fn damage(&self) -> Damage;
    /// **The accessibility tree of the frame last drawn** — M54/T54.2
    /// (`docs/plan-a11y-platform.md` §2.2): what the window's platform
    /// adapter sends on `InitialTreeRequested` and after every frame, in
    /// physical pixels. `None` from a build without `a11y`. **While
    /// M36's screen is up, the screen's tree** — its title, message,
    /// location and retry hint as labels, and none of the application's
    /// nodes (M91/T91.86, `recover::failure_tree`).
    ///
    /// **Unconditional, with an opaque type**, so the vtable is the same
    /// shape in every build and a wrapper (the hot session) forwards it
    /// without a `cfg` of its own; the stamp's feature list tells two
    /// builds apart ([`abi_fields`]).
    fn a11y_tree(&self) -> Option<A11yTree>;
    /// **An assistive technology's action on node `target`** (an accesskit
    /// node id) — M54/T54.4. A main-table node takes it as
    /// `Host::action`, queued. A row's synthesised node (an arena's row, a
    /// link) understands only `Default`, because a row holds no state of
    /// its own to step (`docs/plan-a11y-platform.md` §2.4): its id is
    /// decoded (`fulgurite::observe::instance_of`) and the row's own
    /// handler runs at once, guarded (`Host::activate_row`, M99/T99.7,
    /// R-n-shell-1). That was a press at the row's centre, which reached
    /// whatever lay there. Refused: a row hidden, disabled or advertising
    /// no Click in the tree the platform was sent, and a nested instance,
    /// whose id names a path and not a row. Whether anything was queued or
    /// ran; never while a panic is shown (M91/T91.37).
    fn a11y_action(&mut self, target: u64, action: fulgurite::Action) -> bool;
    /// **The tree's shape**, hashed — M49/T49.11 (R4-F7): the node count
    /// and every table entry's links, flags and author id. A node's
    /// identity is its offset in the table, so an agent holding node
    /// indices across a swap must resolve them again when this changes;
    /// the author id and a `#a > #b` path are the names that survive.
    fn shape(&self) -> u64;
    /// **The application asked to close** — M60/T60.1: its key hook
    /// answered `KeyOutcome::Quit` (`Host::quit_requested`). **The window
    /// it came from closes** at its next `about_to_wait` (M89/T89.3): the
    /// process ends only when that is a non-daemon program's primary
    /// window, as `app.close` on it does; `app.quit` and
    /// `Request::Quit` end it from anywhere.
    fn wants_quit(&self) -> bool;
    /// **Where this session's faces come from**, as owned data —
    /// M92/T92.10 (`docs/seams-decision.md` §4): its program's
    /// `Program::fonts`, with its `Program::shaping` as the mode; the
    /// system's faces, `Basic`, for a session built around a host.
    ///
    /// **Library to loader.** Whoever drives the session asks this, finds
    /// or builds the stack for the answer, and lends it back
    /// with [`Session::set_fonts`] (`fonts::lend` is the three
    /// steps): **before the first frame**, and again after every swap,
    /// since a new build may name other faces or another mode. Nothing in
    /// the answer points into the session — every path and every byte is
    /// behind an `Arc` it owns — so a hot library may be swapped out after
    /// the call returns.
    ///
    /// It replaces `Session::shaping` (M81/T81.4), which carried the mode
    /// alone: the mode is the source's `shaping` field.
    ///
    /// **Required**, like every method here: `impl Session for Hot` must
    /// forward it or not compile. Not guarded: it clones a field and runs
    /// no application code.
    fn font_source(&self) -> FontSource;
    /// **Measure with `fonts` from now on** — M92/T92.10: the stack the
    /// renderer of this session's frames draws with, lent by whoever owns
    /// that renderer. `None` is "no face": the session measures with the
    /// block stand-in, which is what a canvas without a face draws, and
    /// says so through the agent (`app.process`'s `fonts`).
    ///
    /// **Loader to library**, as [`Session::set_waker`]'s waker is: in a
    /// hot window the object is the loader's stack behind the loader's
    /// vtable, so the library's session and the loader's renderer hold one
    /// stack and a swap whose source is unchanged parses nothing
    /// (M92/T92.11).
    ///
    /// **A session nobody lent fonts measures with the block stand-in.**
    /// It builds no stack of its own — two that could disagree is the
    /// defect this seam removes — so a headless drive lends before its
    /// first frame (`Offscreen::for_session`, `fonts::lend`).
    ///
    /// Lending the stack already held changes nothing. A different one
    /// gives the session a new measurer, whose
    /// [`TextMeasure::generation`] is new, and marks everything, so every
    /// box is measured again.
    ///
    /// **Required**: a forwarding wrapper that inherited a no-op would
    /// leave the session it wraps on block metrics under a renderer
    /// drawing real glyphs, and compile (`just hot-window-drive` holds
    /// `Hot` to it).
    fn set_fonts(&mut self, fonts: Option<Arc<dyn Fonts>>);
    /// **The program's custom shaders** — M83/T83.4
    /// (`docs/plan-gpu-extension.md`, "Shaders are data"): the table
    /// `Program::shaders` registered, which `Program::host` installed in
    /// this session's host (`Host::shaders`). The window hands it to
    /// `Backend::set_shaders` on every backend it makes and after every
    /// successful swap, so a new build's WGSL reaches the backend with the
    /// new build's session.
    ///
    /// **Borrowed for that call and no longer**: a hot library's strings
    /// live in the library, and a backend copies what it keeps
    /// ([`crate::shader`]).
    ///
    /// **Unconditional, with an opaque type**, as [`Session::a11y_tree`]
    /// is: [`ShaderTable`](crate::shader::ShaderTable) is empty without the
    /// shell's `shader`, so the vtable is one shape in every build, and
    /// the stamp's `shader` entry tells the two layouts apart
    /// ([`abi_fields`]). **Required**: `impl Session for Hot` must forward
    /// it or not compile. Not guarded: it reads a field and runs no
    /// application code.
    fn shaders(&self) -> crate::shader::ShaderTable<'_>;
    /// **The application's platform requests, drained** — M88/T88.3,
    /// seam S1 (`Host::take_requests`). The window answers every one
    /// through [`Session::answer`] before the call that drained them
    /// returns: in `redraw` on every frame after the present-or-skip
    /// decision (skipped while M36's screen is up), and after every
    /// [`Session::agent`] call. `Vec::new()` — no allocation — when there
    /// are none.
    ///
    /// **Guarded**: a clipboard write asks `App::clip_for`, application
    /// code. A failed session answers empty without asking, so a request
    /// pushed before a panic waits on its queue until a retry.
    /// **Required**, like every method here: `Hot` forwards it or does not
    /// compile.
    fn take_requests(&mut self) -> Vec<crate::request::Outgoing>;
    /// **Answer request `tag`** (`Host::answer`) — M88/T88.3. The answer
    /// is turned into a message by `App::answered` in the build loaded
    /// now, and applied inside this call, so nothing converted is pending
    /// at a swap. A session's requests are answered to that same session.
    /// **Guarded**: `answered` and `apply` are application code. Borrowed
    /// for the call: the pixels or the text are copied by whoever keeps
    /// them.
    ///
    /// **Dropped while a panic is shown** (M36's policy, stated by
    /// M91/T91.37, R-shell-session-5): a failed guard runs no application
    /// code, so an answer to a request taken before the panic is neither
    /// applied nor counted in `Host::unmodelled_answers`, and does not
    /// come back after the retry. An application that needs it asks
    /// again. `tests/panic_queue.rs` pins it.
    fn answer(&mut self, tag: u64, a: fulgurite::request::Answer<'_>);
    /// **The program's tray, as owned data** — M90/T90.6
    /// (`docs/plan-desktop-integration.md`, "Model and state cross by
    /// data"): the labels, ids, tooltip and icon of the spec
    /// `Program::tray` installed in this session's host, copied out, with
    /// a content hash ([`TrayModel`](crate::tray::TrayModel)). `None` when
    /// the program declared no tray.
    ///
    /// **When the window asks**: at start and after every swap; it
    /// rebuilds its tray only when the hash differs, so a swap that
    /// changed a label or the icon reaches the tray and one that changed
    /// neither costs nothing. Nothing in the answer points into the
    /// session, so a hot library may be swapped out after the call
    /// returns.
    ///
    /// **Caught** as [`Session::copy`] is: it reads the installed spec and
    /// runs no application code, so the catch only keeps the seam's rule
    /// that nothing unwinds across it. **Required**: `Hot` forwards it or
    /// does not compile.
    fn tray_model(&self) -> Option<crate::tray::TrayModel>;
    /// **The tray's enabled entries, when they changed** — M90/T90.6:
    /// the spec's `enabled` function asked with the state now, answered
    /// `Some` only when the mask differs from the one this session last
    /// answered — so the **first** ask after a session starts (at launch,
    /// after a swap) is `Some`, and a window that applies every `Some` to
    /// its tray is always current. `None` without a tray, while a panic is
    /// shown, and when the mask is unchanged.
    ///
    /// **When the window asks**: after each frame and after each
    /// windowless pump, and after an agent request that pumped one.
    ///
    /// **Guarded**, through the host's guard and not a catch: `enabled` is
    /// application code, and a panic in it must *record* the failure so
    /// M36's screen goes up and `app.failure` names the site — a catch
    /// answers a fallback and records nothing (M80/T80.5's finding). The
    /// changed-since-last-asked compare is outside the guard, in the
    /// session. **Required**: `Hot` forwards it or does not compile.
    fn menu_state(&mut self) -> Option<fulgurite::menu::MenuMask>;
    /// **Start the work in flight a swap carried** — M91/T91.40
    /// (R-reload-1). `hot::boot` restores the saved state and keeps the
    /// descriptors the previous build had in flight; this spawns them
    /// through this build's `App::job_for` (`Host::reissue`) and records
    /// what it did for [`Session::reissued`]. Once; a second call starts
    /// nothing.
    ///
    /// **And installs a swap boot's spawner, first** (M99/T99.15,
    /// R-n-reload-1): `hot::boot` with saved state makes the program's
    /// spawner, or the pool, and does not install it, so the jobs the
    /// boot returned are held; installing it here spawns them. A session a
    /// refused swap booted is dropped without this call and ran nothing.
    ///
    /// **A loader calls it only for a session it keeps**:
    /// `Reloader::swap_all` boots every session first and calls this only
    /// once every boot has succeeded. Until T91.40 the boot re-issued as it
    /// booted, so a swap refused by a later session's boot had already
    /// started the earlier ones' jobs, in sessions nobody kept.
    ///
    /// **Guarded**: `job_for` is application code. Appended last, so no
    /// earlier slot of the vtable moved; the ABI stamp's source hash
    /// covers it either way. **Required**: `Hot` forwards it or does not
    /// compile.
    fn start_carried(&mut self);
    /// **The window lost keyboard focus: forget the activation keys held
    /// down** — M98/T98.5 (R-m-platform-1, [`Host::forget_held_keys`]).
    /// Runs no application code. Appended last, as `start_carried` was.
    fn forget_held_keys(&mut self);
}

/// An accessibility tree crossing the session seam — M54/T54.2. Holds
/// an `accesskit::TreeUpdate` with `a11y`, and nothing without it.
pub struct A11yTree {
    #[cfg(feature = "a11y")]
    pub update: fulgurite::observe::accesskit::TreeUpdate,
}

/// What one presented frame cost, as the window measured it — the
/// argument to [`Session::agent_frame_done`] (M48/T48.3).
///
/// **Plain integers, defined here**, so no agent type crosses the library
/// seam: a hot library's session is on the far side of the loader, and
/// the loader links no agent. `None` is a stage this window did not
/// measure, which `app.perf` reports as `null` — never `0`. Until T48.3
/// the session built `FrameTiming::default()` itself, so every turnkey
/// window reported 0 ns for every stage and a budget check passed on it
/// (R13-F2). Nanoseconds; `damaged_px` in physical pixels (M40/T40.1).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FrameTimes {
    pub layout_ns: Option<u64>,
    pub paint_ns: Option<u64>,
    pub render_ns: Option<u64>,
    pub present_ns: Option<u64>,
    pub frame_ns: Option<u64>,
    pub damaged_px: Option<u64>,
    pub input_latency_ns: Option<u64>,
    /// The GPU renderer's running count of frames drawn with glyphs or
    /// images missing because an atlas could not hold them (M51/T51.1,
    /// R9-F1); `None` from a renderer with no atlas.
    pub atlas_give_ups: Option<u64>,
}

/// **Whether a session catches panics in application code, as a type** —
/// M52/T52.7 (`docs/plan-embedded-footprint.md` §2.2, F-NEW-3), amending
/// M36's rule 3 (`docs/plan-panic-recovery.md`).
///
/// The window crate decides (debug builds, and release builds with
/// `fulgurite-winit/reload`), and a hot library always recovers. Until
/// M52 the decision was a `const` value handed to a runtime field, and
/// every guarded arm tested the field — so every `recover::` function,
/// the failure screen and the panic hook included, was linked into every
/// release window, 14 symbols and 13,964 B that could never run. As a
/// type, each guarded arm tests [`RecoverPolicy::ON`], a constant per
/// instantiation, and under [`Crashing`] the arms and everything they
/// reach are compiled away (`just release-window-shape`).
pub trait RecoverPolicy: Copy + Default + 'static {
    /// Whether a panic in application code is caught and shown.
    const ON: bool;
}

/// Catch a panic in application code, show it, and wait for a retry
/// (M36): what a debug window, a `reload` window and a hot library use.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Recovering;

impl RecoverPolicy for Recovering {
    const ON: bool = cfg!(panic = "unwind");
}

/// Let a panic in application code unwind, as it would without this
/// crate — a shipped release window, so a crash reaches whatever would
/// have reported it (M36 rule 3). Links no `recover::` code.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Crashing;

impl RecoverPolicy for Crashing {
    const ON: bool = false;
}

/// Run `f` on `host`, guarded when `P` recovers (M36).
fn run_guarded<A: App, P: RecoverPolicy, I: Invalidation, R: Retention, T>(
    host: &mut Host<A, R, I>,
    f: impl FnOnce(&mut Host<A, R, I>) -> T,
) -> Option<T> {
    #[cfg(panic = "unwind")]
    if P::ON {
        return host.guard(f);
    }
    Some(f(host))
}

/// Hand `agent` the frame `host` just drew — the body of
/// `Session::agent_frame_done`, and of `Live`'s
/// [`AgentHost::frame_to`](fulgurite_agent::AgentHost::frame_to)
/// (M99/T99.4), so the window's agent and a harness's agent are fed by
/// one function. Guarded: the journal walks the tree through every
/// widget's `observe` (M36).
#[cfg(feature = "agent")]
fn journal_frame<A: App, P: RecoverPolicy, I: Invalidation, R: Retention>(
    host: &mut Host<A, R, I>,
    metrics: &mut Option<Box<dyn TextMeasure>>,
    agent: &mut fulgurite_agent::Agent,
    timing: fulgurite_agent::FrameTiming,
) {
    let _ = run_guarded::<A, P, I, R, _>(host, |h| {
        let scale = h.scale();
        // The probe lays leaves out again at the frame's density
        // (M92/T92.56).
        agent.set_density(h.density());
        // And under its palette (M64/T64.12): `Selectable` reads
        // its highlight's role at layout.
        agent.set_palette(*h.palette());
        // M99/T99.2: the ring the frame drew, from the function
        // the driver drew it with, so the journal reports a change
        // of it (R-n-agent-2).
        let ring = fulgurite::driver::focus_ring_of::<A>(h.app.tree(), &h.input, &h.states, &h.driver.overlays, h.palette());
        // M82/T82.3: the journal paints leaves into its own list,
        // so it is handed the table the frame resolved.
        let mut tree = fulgurite_agent::TreeMut::of_root(h.app.tree_mut(), &h.styles, &h.states, ring)
            .with_fills(&h.list.fills);
        // The measure the host laid out with, so the audit's
        // re-layout leaves every widget as the frame did (M57/A3)
        // — **and its scale with no face too** (M95/T95.3,
        // R-i-shell-1): the host measured with the block stand-in
        // then, and `Agent::frame_done` lays out at scale 1, which
        // left a `Divider` in a clean subtree snapped for 1.
        match metrics {
            Some(m) => agent.frame_done_measured(&mut tree, timing, &mut **m, scale),
            None => agent.frame_done_measured(&mut tree, timing, &mut fulgurite::cx::BlockMetrics, scale),
        }
    });
}

/// Save a session, for a reload. A function pointer and not a bound, so
/// `Local<A>` does not require `A: Reloadable` of an application that
/// never reloads.
///
/// **It is handed the host, not the application** — M49/T49.10: what a
/// swap carries is the application's kept state *and* the host's work in
/// flight ([`Host::reissuable`]), and the second is not the
/// application's. `hot::save` (behind `reload`; re-exported as `fulgurite_reload::hot::save`)
/// is the one a window uses.
pub type Saver<A, I = DefaultInval, R = DefaultRetain> = fn(&Host<A, R, I>) -> Vec<u8>;

/// **A window's hot library, its library side** — moved here from
/// `fulgurite_reload::hot` by M89/T89.7 (`docs/plan-windows.md`, hot
/// reload), which re-exports it: [`OpenProgram::hot`](crate::program::OpenProgram::hot)
/// boots a window program through [`boot`](hot::boot), and the shell cannot
/// depend on the reload crate. Behind the shell's `reload` feature.
#[cfg(feature = "reload")]
pub mod hot {
    use fulgurite::event::App;
    use fulgurite::invalidate::Invalidation;
    use fulgurite::reload::Reloadable;
    use fulgurite::deferred::Descriptor;

    use crate::program::Program;
    use crate::session::{Local, Recovering, Session};
    use fulgurite::retain::Retention;
    use crate::Host;

    /// The key a session's saved bytes reserve for the framework — M49/T49.10.
    ///
    /// `save` writes `{"$fulgurite": {"in_flight": [[kind, step, payload], …]},
    /// "state": <the application's kept state>}`. The work in flight is the
    /// host's, not the application's, so it rides beside the state rather
    /// than inside it, and a `#[reload(keep)]` field can never collide with
    /// it. Bytes without this key are read as the state alone.
    pub const RESERVED: &str = "$fulgurite";

    /// **What a window saves for a swap**: the application's kept state and
    /// the host's work in flight ([`Host::reissuable`]), under
    /// [`RESERVED`]. The [`Saver`](crate::session::Saver) a hot
    /// window and a hot library both install.
    ///
    /// A descriptor is three `u64`s and is written as three JSON integers
    /// — data, never a framework type or a code reference
    /// (`docs/events-decision.md` rule 3).
    ///
    /// [`Host::reissuable`]: crate::Host::reissuable
    pub fn save<A: App + Reloadable, I: Invalidation, R: Retention>(h: &Host<A, R, I>) -> Vec<u8> {
        use fulgurite::reload::{json, Value};
        let in_flight: Vec<Value> = h.reissuable().iter().map(|d| json!([d.kind, d.step, d.payload])).collect();
        fulgurite::reload::to_vec(&json!({
            RESERVED: { "in_flight": in_flight },
            "state": Reloadable::save(&h.app),
        }))
    }

    /// Split saved bytes into the application's state and the work that
    /// was in flight. Bytes without [`RESERVED`] are all state, and none
    /// in flight; an entry that is not three integers is skipped.
    fn unpack(v: fulgurite::reload::Value) -> (fulgurite::reload::Value, Vec<Descriptor>) {
        let fulgurite::reload::Value::Object(mut m) = v else { return (v, Vec::new()) };
        let Some(meta) = m.remove(RESERVED) else { return (fulgurite::reload::Value::Object(m), Vec::new()) };
        let state = m.remove("state").unwrap_or(fulgurite::reload::Value::Null);
        let descs = meta
            .get("in_flight")
            .and_then(|l| l.as_array())
            .map(|l| {
                l.iter()
                    .filter_map(|e| match e.as_array().map(|a| a.as_slice()) {
                        Some([k, s, p]) => Some(Descriptor { kind: k.as_u64()?, step: s.as_u64()?, payload: p.as_u64()? }),
                        _ => None,
                    })
                    .collect()
            })
            .unwrap_or_default();
        (state, descs)
    }

    /// **The library side**: boot `program`, graft `saved` onto it, and
    /// keep the work the previous build had in flight. Recovery is
    /// always on — a hot library's panic must be caught in the library
    /// (M36/T36.4) — and the session can save, for the next swap.
    ///
    /// **Work in flight is re-issued to this build** (M49/T49.10, R4-F3):
    /// each descriptor [`save`] carried is spawned through *this* build's
    /// `App::job_for`, after the restore, so a chain started under the old
    /// build completes under the new one's step function. **Not here**
    /// since M91/T91.40: the boot keeps them, and the loader starts them
    /// with [`Session::start_carried`] once every session of the swap has
    /// booted, so a refused swap starts nothing. **Nor the boot's own jobs**
    /// (M99/T99.15, R-n-reload-1): with `saved`, the spawner is made and
    /// not installed ([`Local::from_program_held`]), and `start_carried`
    /// installs it. With `saved` absent (a fresh open) the spawner is
    /// installed here, since no loader calls `start_carried` for one. The old build's
    /// inbox is dropped with its session; what was sitting in it runs
    /// again here. Delivery across a swap is therefore **at least once**
    /// ([`Host::reissuable`](crate::Host::reissuable)).
    ///
    /// **Generic over the program's strategy** (M81/T81.4): a library
    /// whose `program()` says `.invalidation::<Everything>()` boots under
    /// it, as the static window does — the `Session` hides `I`, so the
    /// loader never sees it. Until then only `Boundaries<256>` could be
    /// exported, and `just hot-window-drive` could not run its `Everything`
    /// leg.
    pub fn boot<A: App + Reloadable + 'static, I: Invalidation + 'static, R: Retention + 'static>(
        program: Program<A, I, R>,
        saved: Option<&[u8]>,
    ) -> Box<dyn Session> {
        // **Live, always** (M91/T91.43, R-shell-session-3): a hot library
        // runs only in a `reload` build, which is a build whose window
        // reads `.lss` live (`Program::live_lss`), so its sessions do too.
        // A no-op for a program without a `.lss`.
        let program = program.live_lss();
        // **A fresh boot starts its work; a swap boot holds it**
        // (M99/T99.15, R-n-reload-1): with saved state this is one session
        // of a swap that a later session's boot may still refuse, so its
        // spawner is made and kept, and the loader's `start_carried`
        // installs it. A fresh boot (`Reloader::open`) is never handed to
        // `start_carried`, so it installs its spawner now, as before.
        let Some(bytes) = saved else {
            return Box::new(Local::from_program(program, Recovering).with_saver(save::<A, I, R>));
        };
        let mut s = Local::from_program_held(program, Recovering).with_saver(save::<A, I, R>);
        // **Per field** (§2.4): the derive restores each kept field on its
        // own, and one whose type changed keeps its boot value and is
        // logged — naming the field and serde's reason. The log is this
        // library's (a thread-local in its copy of the core), so it is
        // drained here and handed over with the session.
        let _ = fulgurite::reload::take_log();
        let in_flight = match fulgurite::reload::from_slice(bytes) {
            Some(v) => {
                let (state, in_flight) = unpack(v);
                s.host.restore(&state);
                in_flight
            }
            None => {
                fulgurite::reload::log_fallback("(all)", "(all)", "the saved state could not be read at all");
                Vec::new()
            }
        };
        s.note_restore(fulgurite::reload::take_log().join("\n"));
        // **Kept, not started** (M91/T91.40): the loader starts them with
        // `Session::start_carried` once the swap is known to go ahead —
        // after the restore, so a job's result is applied to the kept
        // state and not overwritten by it.
        s.carry(in_flight);
        Box::new(s)
    }

}

/// A statically linked — or library-resident — application behind
/// [`Session`]. `P` says whether it catches application panics
/// ([`RecoverPolicy`]); the trait object hides it, so the dylib seam does
/// not see it.
///
/// `I` is the invalidation strategy (M55/T55.4), after M52's `P`:
/// [`DefaultInval`] unless the program chose one.
///
/// `R` is the retention (M92/T92.32): [`DefaultRetain`] unless the
/// program chose one ([`Program::retention`]). The session was written
/// over `Incremental` alone until then.
pub struct Local<A: App, P: RecoverPolicy, I: Invalidation = DefaultInval, R: Retention = DefaultRetain> {
    pub host: Host<A, R, I>,
    program: Option<Program<A, I, R>>,
    title: &'static str,
    page: Color,
    /// The stack this session was lent ([`Session::set_fonts`]); `None`
    /// until someone lends one, and when the source resolved to no face.
    fonts: Option<Arc<dyn Fonts>>,
    /// The frame's measurer, from `fonts` at the host's scale. `None`
    /// measures with the block stand-in.
    metrics: Option<Box<dyn TextMeasure>>,
    /// [`Session::font_source`]'s answer when no program is held: the
    /// system's faces, `Basic` ([`Local::from_host`]).
    source: FontSource,
    /// The policy, as a type only: every guarded arm reads `P::ON`.
    recover: core::marker::PhantomData<P>,
    saver: Option<Saver<A, I, R>>,
    // bound: written once per reload and taken by the window
    restore_log: String,
    reissued: crate::Reissued,
    /// What the last [`Session::frame`] said: whether anything is still
    /// moving. `ui.waitSettled` reads it (M48/T48.2).
    animating: bool,
    /// Pixels the agent's own pumps presented since the last journal
    /// frame — M48/T48.4. Folded into the next `agent_frame_done`, so a
    /// journal frame's `damaged_px` is everything the surface presented
    /// since the previous one, and an input's damage is not lost to the
    /// present inside its request.
    unjournaled_px: Option<u64>,
    /// The tray mask [`Session::menu_state`] last answered — M90/T90.6.
    /// `None` until it is first asked, so the first answer is `Some`.
    menu_shown: Option<fulgurite::menu::MenuMask>,
    /// The previous build's work in flight, restored with the state and
    /// not yet started — [`Session::start_carried`] (M91/T91.40).
    // bound: the jobs carried over one swap, taken once by `start_carried`
    carried: Vec<fulgurite::deferred::Descriptor>,
    /// A swap boot's spawner, made and not installed — M99/T99.15
    /// ([`Local::from_program_held`]). [`Session::start_carried`] installs
    /// it; `None` for every other session, whose spawner is installed.
    owed: Option<Box<dyn fulgurite::spawn::Spawner<A::Msg>>>,
    #[cfg(feature = "agent")]
    // bound: bounded where its stores are declared (`fulgurite-agent`'s `perf` is a ring of `PERF_RING`)
    agent: fulgurite_agent::Agent,
}

impl<A: App + 'static, P: RecoverPolicy, I: Invalidation, R: Retention> Local<A, P, I, R> {
    /// A session over a described program: boots it through
    /// [`Program::host`], over the program's retention and strategy, and
    /// installs the thread pool unless the program brought a spawner
    /// ([`Program::spawner`], M92/T92.32).
    ///
    /// **With no stack** (M92/T92.10, `docs/seams-decision.md` §4): it
    /// measures with the block stand-in until whoever drives it lends the
    /// stack its [`Session::font_source`] asks for — a window's slot, or
    /// `Offscreen::for_session` and `fonts::lend` for a
    /// headless drive. Until T92.10 this built `FontStack::system()`
    /// itself, and the window built another.
    pub fn from_program(program: Program<A, I, R>, recover: P) -> Self {
        let host = program.host();
        let page = program.page;
        let mut s = Local::unlent(host, "", page, program.font_source(), recover);
        s.install_pool();
        s.program = Some(program);
        s
    }

    /// [`Local::from_program`] **with no spawner installed** — M99/T99.15
    /// (R-n-reload-1), for a swap boot: the program's own spawner, or the
    /// pool, is made here and kept, and [`Session::start_carried`] installs
    /// it, which spawns the boot's jobs. Until then the boot's jobs are held
    /// and nothing runs, so a swap a later session's boot refuses ran
    /// nothing of this one's.
    pub fn from_program_held(program: Program<A, I, R>, recover: P) -> Self {
        let (host, own) = program.host_unspawned();
        let page = program.page;
        let mut s = Local::unlent(host, "", page, program.font_source(), recover);
        s.owed = Some(own.unwrap_or_else(|| Box::new(s.host.pool())));
        s.program = Some(program);
        s
    }

    /// A session over an already-built host, whose source is the system's
    /// faces laid out `Shaping::Basic`. With no stack until it is lent
    /// one, as [`Local::from_program`] is.
    pub fn from_host(host: Host<A, R, I>, title: &'static str, page: Color, policy: P) -> Self {
        let mut s = Local::unlent(host, title, page, FontSource::system(), policy);
        s.install_pool();
        s
    }

    /// **Deferred work, wired up** — M28/T28.12. The waker comes from the
    /// window, which owns the loop ([`Session::set_waker`]). The pool is
    /// the host's to size (M92/T92.36): `Program::workers` when the
    /// program said, the machine and the application's own subscription
    /// capacity when it did not.
    ///
    /// **Unless the program installed its own** (M92/T92.32):
    /// `Program::host` has already handed the boot's jobs to it, and
    /// installing the pool over it here is what made the seam stop at
    /// `Host`.
    fn install_pool(&mut self) {
        if !self.host.has_spawner() {
            let pool = self.host.pool();
            self.host.set_spawner(Box::new(pool));
        }
    }

    fn unlent(host: Host<A, R, I>, title: &'static str, page: Color, source: FontSource, _policy: P) -> Self {
        Local {
            host,
            program: None,
            title,
            page,
            fonts: None,
            metrics: None,
            source,
            recover: core::marker::PhantomData,
            saver: None,
            restore_log: String::new(),
            reissued: crate::Reissued::default(),
            animating: false,
            unjournaled_px: None,
            menu_shown: None,
            carried: Vec::new(),
            owed: None,
            #[cfg(feature = "agent")]
            agent: fulgurite_agent::Agent::new(),
        }
    }

    /// Let [`Session::save`] answer — a hot library sets this.
    pub fn with_saver(mut self, saver: Saver<A, I, R>) -> Self {
        self.saver = Some(saver);
        self
    }

    /// Record what a restore could not keep, for
    /// [`Session::take_restore_log`].
    pub fn note_restore(&mut self, log: String) {
        // take: the restore log is replaced once per swap
        self.restore_log = log;
    }

    /// Keep the previous build's work in flight for
    /// [`Session::start_carried`] (M91/T91.40).
    pub fn carry(&mut self, in_flight: Vec<fulgurite::deferred::Descriptor>) {
        // take: the carried work is handed over once per swap
        self.carried = in_flight;
    }

    /// Record what re-issuing the previous build's work did, for
    /// [`Session::reissued`] (M49/T49.10).
    pub fn note_reissue(&mut self, r: crate::Reissued) {
        self.reissued = r;
    }

    /// The program this session was booted from.
    pub fn program(&self) -> Option<&Program<A, I, R>> {
        self.program.as_ref()
    }

    /// Run `f` guarded when recovery is on (M36).
    fn guarded<T>(
        &mut self,
        f: impl FnOnce(&mut Host<A, R, I>, &mut Option<Box<dyn TextMeasure>>) -> T,
    ) -> Option<T> {
        let metrics = &mut self.metrics;
        run_guarded::<A, P, I, R, T>(&mut self.host, |h| f(h, metrics))
    }

    /// A `&self` call into application code — the title, the save —
    /// caught when recovery is on, answering `fallback` if it panicked.
    fn caught<T>(&self, fallback: T, f: impl FnOnce(&Host<A, R, I>) -> T) -> T {
        #[cfg(panic = "unwind")]
        if P::ON {
            return std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| f(&self.host))).unwrap_or(fallback);
        }
        let _ = &fallback;
        f(&self.host)
    }

    /// Put the panic screen in the host's list, sized to the surface.
    fn show_failure(&mut self, w: u32, h: u32) {
        #[cfg(panic = "unwind")]
        if !P::ON {
            return;
        }
        #[cfg(panic = "unwind")]
        if let Some(r) = self.host.failure().cloned() {
            use crate::recover::failure_frame;
            // Physical `w`/`h`, so the screen's sizes scale (M95/T95.1).
            let scale = self.host.scale();
            let list = match self.metrics.as_mut() {
                Some(m) => failure_frame(&r, w, h, scale, &mut **m),
                None => failure_frame(&r, w, h, scale, &mut fulgurite::cx::BlockMetrics),
            };
            self.host.show(list);
        }
        #[cfg(not(panic = "unwind"))]
        let _ = (w, h);
    }

    /// The host's next deadline, with the application's wake asked
    /// **guarded** — M84/T84.3 (second review A3,
    /// `docs/plan-images-in-motion.md`).
    ///
    /// `Host::next_deadline_ms` read host state only until
    /// [`App::wake_in_ms`] folded in, which made it application code
    /// asked after every frame. Through [`Local::guarded`], not
    /// `caught`: a panicking wake must *record* the failure, so M36's
    /// screen goes up and `app.failure` reports the site; `caught`
    /// answers its fallback and records nothing, which would leave the
    /// panic invisible and the image silently still. A failed host
    /// answers `None` without asking, and the host's own deadlines still
    /// fold in ([`Host::next_deadline_with`]).
    fn deadline(&mut self) -> Option<f32> {
        let wake = self.guarded(|h, _| h.app.wake_in_ms()).flatten();
        self.host.next_deadline_with(wake)
    }

    fn pump_now(h: &mut Host<A, R, I>, m: &mut Option<Box<dyn TextMeasure>>, fonts: Option<&dyn Fonts>) -> bool {
        pump_zoomed(h, m, fonts)
    }
}

#[cfg(feature = "agent")]
impl<A: App + 'static, P: RecoverPolicy, I: Invalidation, R: Retention> Local<A, P, I, R> {
    /// **The agent's view of this session**, over `screen` — the [`Live`]
    /// that [`Session::agent`] drives, for a caller that drives it some
    /// other way: `fulgurite_agent::harness::TestApp` above all
    /// (M60/T60.4). So a harness session and an agent request go through
    /// one adapter, and `examples/counter-window --drive2` needs none of
    /// its own.
    pub fn live<'a>(&'a mut self, screen: &'a mut dyn Screen) -> Live<'a, A, P, I, R> {
        Live {
            host: &mut self.host,
            metrics: &mut self.metrics,
            fonts: self.fonts.as_deref(),
            screen,
            page: self.page,
            recover: P::default(),
            animating: self.animating,
            presented_px: &mut self.unjournaled_px,
        }
    }
}

/// The accessibility half of [`Session`] for a [`Local`] — M54/T54.2,
/// one body per build so neither has a dead branch.
impl<A: App + 'static, P: RecoverPolicy, I: Invalidation, R: Retention> Local<A, P, I, R> {
    /// Under M36's screen, the screen's own tree
    /// ([`crate::recover::failure_tree`], M91/T91.86): the application's
    /// controls are not on screen and cannot be reached, so a screen
    /// reader is told what the pixels say instead.
    #[cfg(feature = "a11y")]
    fn tree_for_platform(&self) -> Option<A11yTree> {
        let title = Session::title(self);
        #[cfg(panic = "unwind")]
        if let Some(r) = self.host.failure().filter(|_| P::ON) {
            return Some(A11yTree { update: crate::recover::failure_tree(r, &title) });
        }
        self.caught(None, |h| Some(A11yTree { update: h.accessibility_tree(&title) }))
    }

    #[cfg(not(feature = "a11y"))]
    fn tree_for_platform(&self) -> Option<A11yTree> {
        None
    }

    /// **A platform's Click on a row** — M99/T99.7 (R-n-shell-1): decoded
    /// to its owner, row and template node, checked against the tree the
    /// platform is sent (present, not hidden, not disabled, advertising
    /// Click), and run as the row's own activation (`Host::activate_row`).
    /// The tree and the handler are application code, so both run inside
    /// the guard.
    #[cfg(feature = "a11y")]
    fn act_on_row(&mut self, target: u64, action: fulgurite::Action) -> bool {
        use fulgurite::observe::accesskit::Action as Ak;
        if action != fulgurite::Action::Default {
            return false;
        }
        let Some((owner, row, template)) = fulgurite::observe::instance_of(target) else { return false };
        self.guarded(|h, _| {
            let tree = h.accessibility_tree("");
            let shown = tree
                .nodes
                .iter()
                .find(|(id, _)| id.0 == target)
                .is_some_and(|(_, n)| !n.is_hidden() && !n.is_disabled() && n.supports_action(Ak::Click));
            shown && h.activate_row(owner, row, template)
        })
        .unwrap_or(false)
    }

    #[cfg(not(feature = "a11y"))]
    fn act_on_row(&mut self, _target: u64, _action: fulgurite::Action) -> bool {
        false
    }
}

impl<A: App + 'static, P: RecoverPolicy, I: Invalidation, R: Retention> FrameSource for Local<A, P, I, R> {
    fn list(&self) -> &DisplayList {
        &self.host.list
    }
    fn take_damage_for_age(&mut self, age: u8) -> Damage {
        self.host.take_damage_for_age(age)
    }
    fn timings(&self) -> (u64, u64) {
        self.host.timings()
    }
    /// [`App::images`], or `None` while M36's screen is up — M84/T84.6.
    ///
    /// **The application was already asked under the host's guard**:
    /// [`Session::frame`] (and the agent's pump) asks `App::images` inside
    /// the frame's guarded entry, after the pump, so a panic there is
    /// *recorded*: M36's screen goes up and `app.failure` reports the site
    /// before any present asks again. This read cannot take the guard
    /// itself — it is `&self`, because a renderer holds the list beside the
    /// store, and the guard needs `&mut` — so it is caught instead, with
    /// fallback `None`, and a failed session is not asked at all. A
    /// `catch_unwind` here only answers; it records nothing, which is why
    /// it is not the first line of defence (T80.5's and T84.3's finding).
    fn images(&self) -> Option<&dyn fulgurite::ImageSource> {
        if self.failed() {
            return None;
        }
        #[cfg(panic = "unwind")]
        if P::ON {
            let host = &self.host;
            return std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| host.app.images())).unwrap_or(None);
        }
        self.host.app.images()
    }
}

impl<A: App + 'static, P: RecoverPolicy, I: Invalidation, R: Retention> Session for Local<A, P, I, R> {
    fn post(&mut self, ev: Event) {
        // **Refused while M36's screen is up** (M91/T91.37, R-winit-1 /
        // R-shell-session-4). The window swallows its own input before
        // it gets here, but a tray entry chosen arrives from outside the
        // window's event handler, and was queued and replayed on retry.
        //
        // **The modifiers are kept for the retry** (M95/T95.5,
        // R-i-close-6): they are the window's state, which it posts under
        // the screen (M91/T91.37), and `Host::retry` hands the last of
        // them over, whichever way the retry came.
        if self.failed() {
            #[cfg(panic = "unwind")]
            if let Event::Modifiers(m) = ev {
                self.host.hold_mods(m);
            }
            return;
        }
        self.host.post(ev);
    }

    fn copy(&mut self) -> Option<String> {
        self.guarded(|h, _| h.copy().map(str::to_owned)).flatten()
    }

    fn has_focus(&self) -> bool {
        self.host.input.focus.is_some()
    }

    fn focus(&self) -> Option<u32> {
        self.host.input.focus
    }

    fn paste(&mut self, text: &str) -> Option<usize> {
        // Guarded: paste runs the focused widget's editing code. With the
        // session's own measurer, which every other frame of this session
        // lays out with — M41/T41.5 (R2-F1, R10-F4). A hot library's
        // session is one of these on the far side of the loader, and the
        // reload crate's wrapper forwards to it, so it inherits this.
        // Whether the node took it decides whether the key goes on
        // (M90/T90.5); a caught panic spent it.
        let fonts = self.fonts.clone();
        self.guarded(|h, m| {
            let was = h.scale();
            let taken = match m.as_mut() {
                Some(m) => h.paste_taken_with(text, &mut **m),
                None => h.paste_taken_with(text, &mut fulgurite::cx::BlockMetrics),
            };
            remeasure(h, m, fonts.as_deref(), was);
            taken
        })
        .unwrap_or(Some(0))
    }

    fn compose(&mut self, c: Composition<'_>) -> bool {
        // Guarded: composition runs the focused widget's editing code.
        self.guarded(|h, _| h.compose(c)).unwrap_or(true)
    }

    fn caret_rect(&mut self) -> Option<[f32; 4]> {
        // Guarded (M80/T80.5): a widget's `caret_rect` is application
        // code. A failed host answers `None` without asking, so no IME
        // area is passed while M36's screen is up.
        self.guarded(|h, _| h.caret_rect()).flatten()
    }

    fn set_scale(&mut self, scale: f32) {
        let was = self.host.scale();
        // The scale always; the queries it moved guarded (M98/T98.4).
        self.host.set_scale_deferred(scale);
        let _ = self.guarded(|h, _| h.settle_view());
        // A measurer is for one scale ([`Fonts::measurer`]): a face's
        // advances are not linear in size, so the session asks for another
        // at the host's new scale. Only when it moved, so a window that
        // re-states its scale on every resume keeps its text memos.
        let now = self.host.scale();
        if now != was {
            if let Some(f) = &self.fonts {
                self.metrics = Some(f.measurer(now));
            }
        }
    }

    fn scale(&self) -> f32 {
        self.host.scale()
    }

    fn to_logical(&self, x: f32, y: f32) -> (f32, f32) {
        self.host.to_logical(x, y)
    }

    fn resize(&mut self, width: u32, height: u32) {
        // **The size always, the queries guarded** (M98/T98.4,
        // R-m-shell-1). `Host::guard` runs nothing while a failure is
        // kept, so a guarded resize under M36's screen would be dropped:
        // the screen drawn at a stale size and, after R, the application
        // laid out at its old one (R-close-1's shape). What the guard does
        // not run stays owed, and the first frame after the retry asks it.
        self.host.resize_deferred(width, height);
        let _ = self.guarded(|h, _| h.settle_view());
    }

    fn set_insets(&mut self, insets: [u32; 4]) {
        // No widget code: the insets reset retention and owe a re-hover,
        // which the next frame's guarded pump runs (M98/T98.4).
        self.host.set_insets(insets);
    }

    fn lifecycle(&mut self, l: crate::program::Lifecycle) -> bool {
        // Application code: guarded, so a hook that panics raises M36's
        // screen; nothing is told while one is shown.
        if self.failed() {
            return false;
        }
        self.guarded(|h, _| h.lifecycle(l)).unwrap_or(true)
    }

    fn frame(&mut self, dt_ms: f32, width: u32, height: u32) -> bool {
        // **A panic is being shown** (M36): the screen, and no
        // application code — running it would be an automatic retry.
        if self.failed() {
            self.show_failure(width, height);
            return false;
        }
        // **One guarded entry for the frame's application code** (M36):
        // both ticks and the pump.
        let fonts = self.fonts.clone();
        let ran = self.guarded(|h, m| {
            // Animation, before the pump: a tick changes state, and the
            // bindings the pump runs are what put that state on screen.
            h.tick(dt_ms);
            Self::pump_now(h, m, fonts.as_deref());
            // **The images the present will read, asked here first** —
            // M84/T84.6: `App::images` is application code, and this is
            // the frame's guarded entry, so a panic in it raises M36's
            // screen instead of reaching the renderer's `&self` read.
            let _ = h.app.images();
            // **Ask again, after the pump — M22/T22.4.** A press
            // dispatched during the pump starts an animation the first
            // tick could not have seen; a zero `dt` is a pure query.
            h.tick(0.0)
        });
        self.animating = ran.unwrap_or(false);
        match ran {
            Some(animating) => animating,
            None => {
                self.show_failure(width, height);
                false
            }
        }
    }

    fn failed(&self) -> bool {
        #[cfg(panic = "unwind")]
        return P::ON && self.host.failure().is_some();
        #[cfg(not(panic = "unwind"))]
        false
    }

    fn retry(&mut self) -> bool {
        #[cfg(panic = "unwind")]
        if P::ON {
            self.host.retry();
            return true;
        }
        false
    }

    fn title(&self) -> Cow<'static, str> {
        match &self.program {
            Some(p) => self.caught(Cow::Borrowed("(the title panicked)"), |h| p.title_of(&h.app)),
            None => Cow::Borrowed(self.title),
        }
    }

    fn cursor(&mut self) -> Cursor {
        // Guarded (M98/T98.4, R-m-shell-1): `cursor_at` and `inner_cursor`
        // are widget code. A failed host answers the default arrow without
        // asking.
        self.guarded(|h, _| h.cursor()).unwrap_or(Cursor::Default)
    }

    fn next_deadline_ms(&mut self) -> Option<f32> {
        self.deadline()
    }

    /// None while a panic is shown: the screen runs no application code,
    /// and a sheet re-read under it would draw nothing new.
    fn poll_ms(&mut self) -> Option<f32> {
        if self.failed() {
            return None;
        }
        self.host.poll_ms()
    }

    fn poll(&mut self) -> bool {
        !self.failed() && self.host.sheet_stale()
    }

    fn more_deferred(&self) -> bool {
        self.host.more_deferred()
    }

    fn set_waker(&mut self, waker: Arc<dyn fulgurite::inbox::Waker>) {
        self.host.inbox.set_waker(waker);
    }

    /// The host's, when its program keyed one on state
    /// ([`Program::page_by`], M92/T92.94); else the constant.
    fn page(&self) -> Color {
        self.host.page().unwrap_or(self.page)
    }

    #[cfg(feature = "agent")]
    fn agent(&mut self, req: &str, screen: &mut dyn Screen) -> String {
        let req: serde_json::Value = match serde_json::from_str(req) {
            Ok(v) => v,
            Err(e) => {
                return serde_json::json!({
                    "jsonrpc": "2.0", "id": null,
                    "error": {"code": -32700, "message": format!("parse error: {e}")}
                })
                .to_string()
            }
        };
        let page = self.page;
        let recover = P::default();
        let animating = self.animating;
        let mut live = Live {
            host: &mut self.host,
            metrics: &mut self.metrics,
            fonts: self.fonts.as_deref(),
            screen,
            page,
            recover,
            animating,
            presented_px: &mut self.unjournaled_px,
        };
        // **One call.** `dispatch_input` already falls through to
        // `dispatch` for anything that is not an `input.*` method or a
        // screenshot.
        #[cfg(not(panic = "unwind"))]
        return self.agent.dispatch_input(&mut live, &req).to_string();
        // **The agent's own panic is a reply** — M39/T39.5 (R14-F5).
        // Selector parsing, `ui.getTree`, `ui.explain` and every widget's
        // `observe` ran bare here, so a panic in any of them ended the
        // window. Caught whatever the `RecoverPolicy` says, because none of
        // it is the application's — and **the application's is re-raised**:
        // `Live::pump` marks it, so under `Crashing` a shipped
        // application still crashes where a crash reporter can see it
        // (M36 rule 3). Under `Recovering` the pump's own guard has
        // already caught it, so nothing marked arrives here. No journal
        // reset: `dispatch_input` takes `&self`.
        #[cfg(panic = "unwind")]
        {
            crate::recover::install();
            crate::recover::clear();
            let agent = &self.agent;
            match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| agent.dispatch_input(&mut live, &req))) {
                Ok(reply) => reply.to_string(),
                Err(payload) => match payload.downcast::<AppPanic>() {
                    Ok(app) => std::panic::resume_unwind(app.0),
                    Err(payload) => agent_panicked(&req, &*payload),
                },
            }
        }
    }

    #[cfg(not(feature = "agent"))]
    fn agent(&mut self, _req: &str, _screen: &mut dyn Screen) -> String {
        String::from(
            r#"{"jsonrpc":"2.0","id":null,"error":{"code":-32601,"message":"this build has no agent"}}"#,
        )
    }

    fn agent_frame_done(&mut self, mut t: FrameTimes) {
        if let Some(px) = self.unjournaled_px.take() {
            t.damaged_px = Some(t.damaged_px.unwrap_or(0) + px);
        }
        #[cfg(not(feature = "agent"))]
        let _ = t;
        // Guarded: the journal walks the tree through every widget's
        // `observe` (M36).
        #[cfg(feature = "agent")]
        {
            let timing = fulgurite_agent::FrameTiming {
                layout_ns: t.layout_ns,
                paint_ns: t.paint_ns,
                render_ns: t.render_ns,
                present_ns: t.present_ns,
                frame_ns: t.frame_ns,
                input_latency_ns: t.input_latency_ns,
                damaged_px: t.damaged_px,
                atlas_give_ups: t.atlas_give_ups,
            };
            journal_frame::<A, P, I, R>(&mut self.host, &mut self.metrics, &mut self.agent, timing);
        }
    }

    fn save(&self) -> Vec<u8> {
        match self.saver {
            Some(save) => self.caught(Vec::new(), save),
            None => Vec::new(),
        }
    }

    fn take_restore_log(&mut self) -> String {
        // take: the log is the caller's, once per reload, not per frame
        std::mem::take(&mut self.restore_log)
    }

    fn reissued(&self) -> crate::Reissued {
        self.reissued
    }

    fn repaint_all(&mut self) {
        self.host.repaint_all();
    }

    fn damage(&self) -> Damage {
        self.host.damage()
    }

    fn a11y_tree(&self) -> Option<A11yTree> {
        self.tree_for_platform()
    }

    fn a11y_action(&mut self, target: u64, action: fulgurite::Action) -> bool {
        // Refused while M36's screen is up, as `post` is (M91/T91.37).
        if self.failed() {
            return false;
        }
        let table = <A::Tree as fulgurite::widget::Widget>::SUB_TABLE.len();
        if target >= 1 && (target as usize) <= table {
            self.host.action((target - 1) as u32, action);
            return true;
        }
        self.act_on_row(target, action)
    }

    fn shape(&self) -> u64 {
        table_shape(<A::Tree as fulgurite::widget::Widget>::SUB_TABLE)
    }

    fn wants_quit(&self) -> bool {
        self.host.quit_requested()
    }

    fn font_source(&self) -> FontSource {
        match &self.program {
            Some(p) => p.font_source(),
            None => self.source.clone(),
        }
    }

    fn set_fonts(&mut self, fonts: Option<Arc<dyn Fonts>>) {
        // The stack already held: nothing to do, and the text memos stay.
        let same = match (&self.fonts, &fonts) {
            (Some(a), Some(b)) => Arc::ptr_eq(a, b),
            (None, None) => true,
            _ => false,
        };
        if same {
            return;
        }
        // **The audit measures with the face the host lays out with** —
        // M60/T60.3. Left at the block stand-in, `ui.lint` reported the
        // block's opinion of every text box (`tests/agent_audit_face.rs`).
        // From the same stack as the frame's measurer, so the two cannot
        // shape differently (M81/T81.4).
        #[cfg(feature = "agent")]
        self.agent.set_text_measure(match &fonts {
            Some(f) => f.measurer(1.0),
            None => Box::new(fulgurite::cx::BlockMetrics),
        });
        self.metrics = fonts.as_ref().map(|f| f.measurer(self.host.scale()));
        self.fonts = fonts;
        // Every box was measured by the measurer this replaces.
        self.host.invalidate_all();
    }

    fn shaders(&self) -> crate::shader::ShaderTable<'_> {
        self.host.shaders()
    }

    fn take_requests(&mut self) -> Vec<crate::request::Outgoing> {
        // Guarded (M36): `App::clip_for` runs here. A failed host answers
        // `None` without asking, and the queue keeps what it holds.
        self.guarded(|h, _| h.take_requests()).unwrap_or_default()
    }

    fn answer(&mut self, tag: u64, a: fulgurite::request::Answer<'_>) {
        // Guarded (M36): `App::answered` and `App::apply` run here, the
        // entry `frame` uses, so a panic in either raises the screen.
        // While the screen is up the guard runs nothing and the answer
        // is dropped, as the trait says (M91/T91.37).
        let _ = self.guarded(|h, _| h.answer(tag, a));
    }

    fn tray_model(&self) -> Option<crate::tray::TrayModel> {
        self.caught(None, |h| h.tray_model())
    }

    fn forget_held_keys(&mut self) {
        self.host.forget_held_keys();
    }

    fn start_carried(&mut self) {
        // **The spawner first, above the early return** (M99/T99.15,
        // R-n-reload-1): a swap boot holds its boot's jobs with no spawner
        // installed, and installing one spawns them. Guarded: a spawn asks
        // `App::failed` when the spawner refuses.
        if let Some(spawner) = self.owed.take() {
            let _ = self.guarded(|h, _| h.set_spawner(spawner));
        }
        // take: once per swap; the carried jobs leave the session
        let carried = std::mem::take(&mut self.carried);
        if carried.is_empty() {
            return;
        }
        let r = self.guarded(|h, _| h.reissue(&carried)).unwrap_or_default();
        self.note_reissue(r);
    }

    fn menu_state(&mut self) -> Option<fulgurite::menu::MenuMask> {
        // No tray: no guarded entry at all, so a program without one pays
        // a field test per frame.
        if !self.host.has_tray() {
            return None;
        }
        // Guarded (M36): `enabled` is application code. A failed host
        // answers `None` without asking.
        let now = self.guarded(|h, _| h.tray_enabled()).flatten()?;
        // The compare is the session's, outside the guard.
        if self.menu_shown == Some(now) {
            return None;
        }
        self.menu_shown = Some(now);
        Some(now)
    }
}

/// FNV-1a over a table's structure: its length, and each entry's links,
/// flags and author id — what an index means (M49/T49.11).
pub fn table_shape(table: &[fulgurite::desc::NodeDesc]) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    let mut eat = |bytes: &[u8]| {
        for b in bytes {
            h = (h ^ *b as u64).wrapping_mul(0x0000_0100_0000_01b3);
        }
    };
    eat(&(table.len() as u64).to_le_bytes());
    for d in table {
        eat(&d.first_child.to_le_bytes());
        eat(&d.parent.to_le_bytes());
        eat(&d.next_sibling.to_le_bytes());
        eat(&d.child_count.to_le_bytes());
        eat(&[d.flags]);
        eat(d.wid.as_bytes());
        eat(&[0]);
    }
    h
}

/// A panic raised by **application** code the agent reached — M39/T39.5.
/// [`Live`]'s pump wraps whatever escapes it in this, so
/// `Session::agent`'s catch can tell the application's panic (re-raised)
/// from the agent's own (answered). **Only `Session::agent` unwraps it**;
/// a caller that drives [`Live`] some other way would see the wrapper, not
/// the application's payload — T39.5's first injection showed exactly that
/// when the catch was removed.
#[cfg(all(feature = "agent", panic = "unwind"))]
struct AppPanic(Box<dyn std::any::Any + Send>);

/// The `-32603` reply to a panic in the agent itself, with the method and
/// the location M36's hook recorded.
#[cfg(all(feature = "agent", panic = "unwind"))]
fn agent_panicked(req: &serde_json::Value, payload: &(dyn std::any::Any + Send)) -> String {
    let r = crate::recover::report(payload, None);
    let method = req.get("method").and_then(|m| m.as_str()).unwrap_or("?");
    let id = match req.get("id") {
        Some(v @ (serde_json::Value::String(_) | serde_json::Value::Number(_))) => v.clone(),
        _ => serde_json::Value::Null,
    };
    let at = r.location.as_ref().map(|(f, l, c)| format!(" at {f}:{l}:{c}")).unwrap_or_default();
    serde_json::json!({
        "jsonrpc": "2.0", "id": id,
        "error": {
            "code": -32603,
            "message": format!("the agent panicked answering `{method}`{at}: {}", r.message),
            "data": {
                "location": r.location.as_ref().map(|(f, l, c)| serde_json::json!({"file": f, "line": l, "column": c})),
                "note": r.note,
            },
        },
    })
    .to_string()
}

/// **A session's frame: one pump, and a second at the new scale when
/// the state asked for a zoom** — M104/T104.9 (issue #13).
///
/// [`Host::pump_with`] re-pumps with the measurer it was handed, which
/// is right for one that does not depend on the scale. A session's does
/// ([`Fonts::measurer`] is for one scale), so the session pumps the
/// frame, asks [`Host::rezoom`], and lays the frame out again with a
/// measurer for the new scale: the frame a zoom key lands in is drawn
/// at the zoom, with text measured for it.
fn pump_zoomed<A: App, R: Retention, I: Invalidation>(
    h: &mut Host<A, R, I>,
    m: &mut Option<Box<dyn TextMeasure>>,
    fonts: Option<&dyn Fonts>,
) -> bool {
    let frame = |h: &mut Host<A, R, I>, m: &mut Option<Box<dyn TextMeasure>>| match m.as_mut() {
        Some(m) => h.pump_frame(&mut **m),
        None => h.pump_frame(&mut fulgurite::cx::BlockMetrics),
    };
    let handled = frame(h, m);
    if !h.rezoom() {
        return handled;
    }
    remeasure(h, m, fonts, f32::NAN);
    frame(h, m) || handled
}

/// A new measurer for the host's scale when it moved from `was` (`NaN`:
/// moved) — M104/T104.9: a paste's pump may land a zoom too
/// ([`Host::pump_with`] re-pumps with the measurer it was handed), and
/// the session's measurer is for one scale. Nothing without a stack.
fn remeasure<A: App, R: Retention, I: Invalidation>(
    h: &Host<A, R, I>,
    m: &mut Option<Box<dyn TextMeasure>>,
    fonts: Option<&dyn Fonts>,
    was: f32,
) {
    if h.scale() != was {
        if let Some(f) = fonts {
            *m = Some(f.measurer(h.scale()));
        }
    }
}

/// The agent's view of a session: the host and the tree, and the
/// window's renderer for pixels. Moved here from the window crate by
/// M37, because the tree now lives wherever the session does.
#[cfg(feature = "agent")]
pub struct Live<'a, A: App, P: RecoverPolicy, I: Invalidation = DefaultInval, R: Retention = DefaultRetain> {
    pub host: &'a mut Host<A, R, I>,
    pub metrics: &'a mut Option<Box<dyn TextMeasure>>,
    /// The stack the session was lent, for `app.process`'s `fonts`
    /// (M92/T92.10); `None` is the block stand-in.
    pub fonts: Option<&'a dyn Fonts>,
    pub screen: &'a mut dyn Screen,
    pub page: Color,
    pub recover: P,
    /// Whether the session's last frame was still animating — its
    /// `ui.waitSettled` term (M48/T48.2).
    pub animating: bool,
    /// Where this request's presents add their damaged pixels, for the
    /// next journal frame (M48/T48.4).
    pub presented_px: &'a mut Option<u64>,
}

/// One frame at 60 Hz, in milliseconds: a timer due sooner than this is
/// work the next frame does, so a window waiting on it is not settled.
#[cfg(feature = "agent")]
const FRAME_MS: f32 = 1000.0 / 60.0;

#[cfg(feature = "agent")]
impl<A: App, P: RecoverPolicy, I: Invalidation, R: Retention> Live<'_, A, P, I, R> {
    /// Present the host's frame, adding what it damaged to the next
    /// journal frame's `damaged_px` (M48/T48.4). **Every present inside a
    /// request goes through here**: M45's paste presented on its own and
    /// its damage was lost, which `just widget-drive` read as "the journal
    /// damaged the widget but the surface presented 0 px".
    fn present_counted(&mut self) {
        // The page as the host names it now (M92/T92.94): a request's own
        // pump may have flipped the key it is keyed on.
        let page = self.host.page().unwrap_or(self.page);
        if let Some(px) = self.screen.present(self.host, page).damaged_px {
            *self.presented_px = Some(self.presented_px.unwrap_or(0) + px);
        }
    }

    /// One pump and present — what the agent's `pump` runs, marked as
    /// application code there (M39/T39.5).
    fn pump_app(&mut self) -> (u64, bool) {
        let metrics = &mut *self.metrics;
        let fonts = self.fonts;
        let handled = run_guarded::<A, P, I, R, _>(self.host, |h| {
            let handled = pump_zoomed(h, metrics, fonts);
            // The present below reads `App::images`: asked here first,
            // guarded, as `Local`'s frame does (M84/T84.6).
            let _ = h.app.images();
            handled
        })
        .unwrap_or(false);
        self.show_failure();
        self.present_counted();
        (self.host.frame_number(), handled)
    }

    /// A paste and its present — what the agent's `paste` runs, guarded as
    /// [`Live::pump_app`] is (M91/T91.38, R-shell-session-1). It ran bare
    /// until T91.38, so under `Recovering` a panic in the paste's pump
    /// ended a debug window and unwound across a hot library's boundary.
    fn paste_app(&mut self, text: &str) -> (u64, usize) {
        let metrics = &mut *self.metrics;
        let fonts = self.fonts;
        let kept = run_guarded::<A, P, I, R, _>(self.host, |h| {
            let was = h.scale();
            let kept = match metrics.as_mut() {
                Some(m) => h.paste_with(text, &mut **m),
                None => h.paste(text),
            };
            remeasure(h, metrics, fonts, was);
            kept
        })
        .unwrap_or(0);
        self.show_failure();
        self.present_counted();
        (self.host.frame_number(), kept)
    }

    /// Put M36's screen in the host's list if the last guarded entry
    /// failed, sized to the screen's last frame.
    fn show_failure(&mut self) {
        #[cfg(panic = "unwind")]
        if let Some(r) = self.host.failure().cloned().filter(|_| P::ON) {
            let (w, h) = self.screen.frame_rgba().map_or((1, 1), |(w, h, _)| (w, h));
            let scale = self.host.scale();
            let list = match self.metrics.as_mut() {
                Some(m) => crate::recover::failure_frame(&r, w, h, scale, &mut **m),
                None => crate::recover::failure_frame(&r, w, h, scale, &mut fulgurite::cx::BlockMetrics),
            };
            self.host.show(list);
        }
    }
}

#[cfg(feature = "agent")]
impl<A: App, P: RecoverPolicy, I: Invalidation, R: Retention> fulgurite_agent::AgentHost for Live<'_, A, P, I, R> {
    fn tree(&self) -> fulgurite_agent::TreeRef<'_> {
        fulgurite_agent::TreeRef::of_root(self.host.app.tree(), &self.host.styles, &self.host.states)
            .with_sheet(self.host.stylesheet(), self.host.sheet_findings())
            // M82/T82.3: the journal paints into its own list, so it is
            // handed the table the frame resolved.
            .with_fills(self.host.fills())
    }

    fn enqueue(&mut self, ev: Event) {
        self.host.post(ev);
    }

    /// M99/T99.4: the session's own journal function, on the harness's
    /// agent. The timings are zero: the harness asks for no `app.perf`.
    fn frame_to(&mut self, agent: &mut fulgurite_agent::Agent) -> bool {
        journal_frame::<A, P, I, R>(self.host, self.metrics, agent, fulgurite_agent::FrameTiming::default());
        true
    }

    fn input_capacity(&self) -> usize {
        self.host.input_capacity()
    }

    /// Application code, guarded and marked as `pump` is: a paste runs
    /// the focused widget's editing code and pumps. Under `Recovering`
    /// the guard (`run_guarded`) catches a panic and M36's screen goes up
    /// (M91/T91.38); under `Crashing` it escapes, marked `AppPanic`, and
    /// `Session::agent` re-raises it.
    fn paste(&mut self, text: &str) -> Option<(u64, usize)> {
        #[cfg(panic = "unwind")]
        return Some(match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| self.paste_app(text))) {
            Ok(v) => v,
            Err(p) => std::panic::resume_unwind(Box::new(AppPanic(p))),
        });
        #[cfg(not(panic = "unwind"))]
        Some(self.paste_app(text))
    }

    fn dropped_inputs(&self) -> Option<u32> {
        Some(self.host.dropped_inputs())
    }

    /// M92/T92.54: [`Host::lifecycle_seen`](crate::Host::lifecycle_seen).
    fn lifecycle_seen(&self) -> Option<[u32; 3]> {
        Some(self.host.lifecycle_seen())
    }

    /// M92/T92.96: [`Host::layout_repairs`](crate::Host::layout_repairs).
    fn layout_repairs(&self) -> Option<u32> {
        Some(self.host.layout_repairs())
    }

    /// M92/T92.36: [`Host::refusals`](crate::Host::refusals).
    fn refusals(&self) -> Option<fulgurite::deferred::Refusals> {
        Some(self.host.refusals())
    }

    fn set_palette(&mut self, palette: fulgurite::style::Palette) -> bool {
        self.host.set_palette(palette);
        true
    }

    /// The host's, which its program names (`Program::palettes`,
    /// M62/T62.3).
    fn palettes(&self) -> &[(&'static str, fulgurite::style::Palette)] {
        self.host.palettes()
    }

    /// M99/T99.5: [`Host::reveal`](crate::Host::reveal), guarded, since
    /// every scroller's `on_event` is application code.
    fn reveal(&mut self, node: usize, rect: Option<[f32; 4]>) -> Option<bool> {
        Some(run_guarded::<A, P, I, R, _>(self.host, |h| h.reveal(node, rect)).unwrap_or(false))
    }

    /// The window's route for a row's Click (`Host::activate_row`,
    /// M99/T99.7), guarded: the row's handler is application code.
    fn activate_row(&mut self, owner: u32, row: u64, template: u32) -> Option<bool> {
        Some(run_guarded::<A, P, I, R, _>(self.host, |h| h.activate_row(owner, row, template)).unwrap_or(false))
    }

    /// The window's own route (`Session::compose`): `Host::compose`,
    /// guarded, with the session's measurer untouched — M48/T48.13.
    fn compose(&mut self, c: fulgurite::event::Composition<'_>) -> Option<bool> {
        Some(run_guarded::<A, P, I, R, _>(self.host, |h| h.compose(c)).unwrap_or(true))
    }

    /// **Application code**, marked as such (M39/T39.5): anything that
    /// escapes is re-raised wrapped in a private `AppPanic` marker, so `Session::agent`
    /// hands it on instead of answering it.
    fn pump(&mut self) -> (u64, bool) {
        #[cfg(panic = "unwind")]
        return match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| self.pump_app())) {
            Ok(v) => v,
            Err(p) => std::panic::resume_unwind(Box::new(AppPanic(p))),
        };
        #[cfg(not(panic = "unwind"))]
        self.pump_app()
    }

    /// Settled when nothing is animating, the inbox has no backlog, no
    /// job is in flight or undrained (M47/T47.3's ledger,
    /// `Host::in_flight_unsubscribed`), and no timer is due within a
    /// frame (`docs/plan-agent-truth.md` §2.2). Subscriptions are
    /// excluded and counted: a recurring timer would never settle.
    fn settled(&mut self) -> Option<serde_json::Value> {
        // The application's wake asked guarded, as `Local::next_deadline_ms`
        // asks it (M84/T84.3): it is application code.
        let wake = run_guarded::<A, P, I, R, _>(self.host, |h| h.app.wake_in_ms()).flatten();
        let deadline = self.host.next_deadline_with(wake);
        let more = self.host.more_deferred();
        // M47/T47.3's ledger: a job is listed from spawn until its body
        // returned and every result it sent was drained -- so a result
        // waiting in the inbox is pending too. Subscriptions apart.
        let pending = self.host.in_flight_unsubscribed();
        let due = deadline.is_some_and(|ms| ms <= FRAME_MS);
        Some(serde_json::json!({
            "settled": !self.animating && !more && pending == 0 && !due,
            "animating": self.animating,
            "more_deferred": more,
            "pending_tasks": pending,
            "next_deadline_ms": deadline,
            "subscriptions": self.host.subscriptions_running(),
        }))
    }

    fn failure(&self) -> serde_json::Value {
        #[cfg(panic = "unwind")]
        if P::ON {
            return serde_json::json!({
                "supported": true,
                "failure": self.host.failure().map(|r| serde_json::json!({
                    "message": r.message,
                    "location": r.location.as_ref().map(|(f, l, c)| serde_json::json!({"file": f, "line": l, "column": c})),
                    "app_frame": r.app_frame.as_ref().map(|(f, l)| serde_json::json!({"file": f, "line": l})),
                    "note": r.note,
                })),
            });
        }
        serde_json::json!({ "supported": false })
    }

    fn retry(&mut self) -> bool {
        #[cfg(panic = "unwind")]
        if P::ON {
            self.host.retry();
            return true;
        }
        false
    }

    fn frame(&mut self) -> Option<(u32, u32, &[u8])> {
        self.screen.frame_rgba()
    }

    fn scale(&self) -> f32 {
        self.host.scale()
    }

    fn presented(&mut self) -> Option<(u32, u32, Vec<u8>)> {
        self.screen.fetch_rgba()
    }

    /// M42/T42.1: the strategy is the host's own type parameter — the
    /// session's `I`, chosen by the application since M55/T55.4 — and the
    /// features are the shell's `cfg!` set.
    ///
    /// **And `fonts`** (M92/T92.10): what this session measures with —
    /// `{"face": "block"}` when it was lent no stack, which until T92.10
    /// was one stderr line from the window; else the primary face and the
    /// mode. A drive that expects glyphs can refuse a window on blocks.
    ///
    /// `parsed_here` (M92/T92.11) is how many faces the image answering
    /// has parsed (`text::faces_parsed`). A session in a hot
    /// library is lent the loader's stack and parses none, so it reads 0
    /// there after any number of swaps; `just hot-window-drive` holds it.
    fn process_info(&self) -> serde_json::Value {
        let mut v = fulgurite_agent::process_block(self.host.strategy(), &crate::process_features());
        // The shell's own stack counts its parses; without it (`session`
        // alone) the faces are the consumer's and nothing here parsed one.
        #[cfg(feature = "fonts")]
        let parsed: u32 = crate::text::faces_parsed().iter().map(|(_, n)| n).sum();
        #[cfg(not(feature = "fonts"))]
        let parsed: u32 = 0;
        v["fonts"] = match self.fonts {
            Some(f) => serde_json::json!({
                "face": f.describe(), "shaping": format!("{:?}", f.shaping()), "parsed_here": parsed,
            }),
            None => serde_json::json!({ "face": "block", "parsed_here": parsed }),
        };
        v
    }

    /// M90/T90.2: [`Host::open_overlays`](crate::Host::open_overlays).
    fn open_overlays(&self) -> Option<usize> {
        Some(self.host.open_overlays())
    }

    /// M95/T95.18: [`Host::hit_at`](crate::Host::hit_at), the open
    /// overlays first, as the host's dispatch tests them.
    fn hit_at(&self, x: f32, y: f32) -> Option<fulgurite::hit::Hit> {
        self.host.hit_at(x, y)
    }

    /// Guarded: delivering `Event::Linger` runs the widget's `on_event`.
    fn rest(&mut self) -> Option<bool> {
        Some(run_guarded::<A, P, I, R, _>(self.host, |h| h.rest_now()).unwrap_or(false))
    }

    /// Measured on the frame's own display list (M54/T54.5): each text
    /// run whose centre lies in `rect` against the opaque fill under it,
    /// with the page behind everything.
    ///
    /// **`rect` is logical and the list is physical** — M87/T87.2. The
    /// host paints through `Scaled`, so at scale 2 every run's rect is
    /// twice its logical one, and a selector's logical bounds held almost
    /// none of their own text: the drive's after-every-action contrast
    /// check read "no text in the widget's box" on the whole scale-2 leg
    /// and passed. The rect is scaled into the list's space here.
    fn contrast(&self, rect: Option<[f32; 4]>) -> Option<serde_json::Value> {
        let k = self.host.scale();
        let rect = rect.map(|q| [q[0] * k, q[1] * k, q[2] * k, q[3] * k]);
        let r = crate::contrast::text_contrast(&self.host.list, self.host.page().unwrap_or(self.page));
        let inside = |b: &[f32; 4]| {
            let (x, y) = ((b[0] + b[2]) / 2.0, (b[1] + b[3]) / 2.0);
            rect.is_none_or(|q| x >= q[0] && x < q[2] && y >= q[1] && y < q[3])
        };
        let runs: Vec<&crate::contrast::Run> = r.measured.iter().filter(|m| inside(&m.rect)).collect();
        let min = runs.iter().min_by(|a, b| a.ratio.total_cmp(&b.ratio));
        let run_json = |m: &crate::contrast::Run| {
            serde_json::json!({
                "text": m.text, "ratio": m.ratio,
                "fg": [m.fg.0, m.fg.1, m.fg.2], "ground": [m.ground.0, m.ground.1, m.ground.2],
            })
        };
        Some(serde_json::json!({
            "supported": true,
            "measured": runs.len(),
            "unmeasured": r
                .unmeasured
                .iter()
                .filter(|(k, _, _)| match self.host.list.cmds.get(*k) {
                    Some(fulgurite::display::Cmd::Text { rect, .. }) => inside(rect),
                    _ => false,
                })
                .count(),
            "clipped": r.clipped,
            "min": min.map(|m| run_json(m)),
        }))
    }

    /// Everything marked, every buffer's history dropped, then one frame:
    /// the whole canvas repainted from the display list (M57/D6).
    fn repaint_all(&mut self) -> bool {
        self.host.invalidate_all();
        self.host.repaint_all();
        fulgurite_agent::AgentHost::pump(self);
        true
    }

    #[cfg(feature = "shadow-oracle")]
    fn shadow(&self) -> Option<serde_json::Value> {
        let r = self.host.shadow_report();
        Some(serde_json::json!({
            "supported": true,
            "compared": r.compared,
            "skipped": r.skipped,
            "first": r.first.map(|d| serde_json::json!({
                "frame": d.frame, "node": d.node, "field": d.field,
            })),
        }))
    }
}

/// The shell's part of a hot library's ABI stamp (M37/T37.0/T37.1): its
/// version and features, and the size of the boxed [`Session`].
///
/// An edit to this crate — the `Session` trait's vtable included — is
/// caught by the source hash `fulgurite_reload`'s build script takes
/// of the whole crate (M49/T49.1), which replaced a hash of this one file.
pub fn abi_fields() -> Vec<(&'static str, String)> {
    let mut features = Vec::new();
    for (on, name) in [
        (cfg!(feature = "lint"), "lint"),
        (cfg!(feature = "agent"), "agent"),
        (cfg!(feature = "reload"), "reload"),
        (cfg!(feature = "fonts"), "fonts"),
        (cfg!(feature = "shadow-oracle"), "shadow-oracle"),
        (cfg!(feature = "simd"), "simd"),
        (cfg!(feature = "threads"), "threads"),
        (cfg!(feature = "a11y"), "a11y"),
        // M81/T81.1: from the task that adds the feature
        // (docs/plan-iced-roadmap.md §2.3). Under `shaping` a stack can be
        // Complex (T81.3), a discriminant a loader built without it cannot
        // name, so the field refuses the pair (`just abi-stamp`).
        (cfg!(feature = "shaping"), "shaping"),
        // M82/T82.7: **`vector-text` is not here, by a recorded exception**
        // (docs/plan-iced-roadmap.md §2.3, docs/plan-paint-vocabulary.md
        // "No `abi_fields` entry"). It changes `FontStack`'s fields, and no
        // concrete `FontStack` crosses the seam. Reworded by M92/T92.10
        // (docs/seams-decision.md §4): the loader's stack does cross, lent
        // to the library's session, but behind `dyn Fonts`, whose vtable
        // and whose code are the loader's own -- the library reads no field
        // of it. What the library does name -- `Fonts`' and `TextMeasure`'s
        // vtable shapes, `FontSource`, the `DisplayList` -- is the shell's
        // and the core's, under the source hash (M49). An entry would
        // refuse a swap that is safe.
        //
        // M84/T84.1: **`image` is not here either, by the same recorded
        // exception** (docs/plan-iced-roadmap.md §2.3,
        // docs/plan-images-in-motion.md, review A25). It adds the decoders
        // and `DecodedImage`; an `ImageStore` crosses the seam only as
        // `&dyn ImageSource`, a core trait under the source hash.
        //
        // M83/T83.3: **two entries for shaders** (docs/plan-iced-roadmap.md
        // §2.3, second review A7). `fulgurite_shader` is the core's variant set
        // -- `Cmd::Shader` exists when the core's `shader` is on anywhere in
        // the graph, read through `build.rs`'s `cfg(fulgurite_shader)` and not
        // this crate's feature, which can be off while the core's is on.
        // `shader` is this crate's own, which changes `ShaderTable`'s layout
        // across `Session::shaders` (T83.4). Core-on/shell-off and
        // core-on/shell-on are then told apart, and the third build (shell
        // on, core off) cannot exist.
        (cfg!(fulgurite_shader), "fulgurite_shader"),
        (cfg!(feature = "shader"), "shader"),
    ] {
        if on {
            features.push(name);
        }
    }
    vec![
        ("fulgurite-shell", String::from(env!("CARGO_PKG_VERSION"))),
        ("fulgurite-shell features", features.join(",")),
        ("Box<dyn Session>", format!("{}", core::mem::size_of::<Box<dyn Session>>())),
    ]
}
