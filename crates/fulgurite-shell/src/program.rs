//! `application(boot)`: a program described once, and built from that
//! description everywhere — M32 (`docs/plan-program.md`).
//!
//! **The shape is iced's**: a boot function, then settings that are
//! either constants or functions of the state, then `run`. It lives in
//! the shell rather than in `fulgurite-winit` for two reasons the plan
//! records in §2.4:
//!
//! - [`Program::host`](crate::program::Program::host) builds the `Host` a window then drives, and a
//!   shell test can call it without a window system. That is what makes
//!   the one-path gate (`tests/program.rs`) able to go through the same
//!   code the window does.
//! - M37's hot library builds a description of itself, and must not have
//!   to link winit to do it.
//!
//! # Why this exists
//!
//! M31 collapsed *construction* to one path and left *styling* with two:
//! `Application::style` for the headless host and a reload, and
//! `Config::stylesheet` for the window. Edit one and the other silently
//! won. A description has exactly one place for each answer, and every
//! host is built from it — the window's, every `--shot`, and a reload,
//! which re-asks [`Sheet`](crate::program::Sheet) through [`Host::adopt`](crate::Host::adopt).
//!
//! # Boot is cold
//!
//! The boot function runs when a program starts, and **it may capture**:
//! showcase opens on an entry read from argv. The prototype refused a
//! capturing closure and presented the refusal as a result; that refusal
//! was protecting a *reload* constructor, and boot is not one. A reload
//! builds through code resolved from the build that is loaded now, never
//! through a pointer held from before the swap
//! (`docs/events-decision.md` rule 3).

use std::borrow::Cow;
use std::rc::Rc;

use fulgurite::display::Color;
use fulgurite::event::App;
use fulgurite::invalidate::Invalidation;
use fulgurite::retain::Retention;
use fulgurite::spawn::{Job, Spawner};
use fulgurite::style::{Palette, Rule};
use fulgurite::{Key, Mods};

use crate::Host;

/// What an application's key hook did with a key no widget consumed —
/// M60/T60.1 (`docs/plan-tally-slim.md` §2.1).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KeyOutcome {
    /// Not the application's key. Nothing is marked, and the pump does
    /// not count it as handled.
    Ignored,
    /// The application acted on it. Counted as handled, and marked as a
    /// handled event is: a split application's bindings mark the nodes
    /// they write, an unsplit one's whole tree is marked.
    Handled,
    /// The application asks to close **the window it came from**.
    /// [`Host::quit_requested`] turns true, and the window closes at its
    /// next `about_to_wait` — which ends the process only when it is a
    /// non-daemon program's primary window (M89/T89.3,
    /// `docs/plan-windows.md`, "Closing a window and quitting are
    /// different"); ending the process from any window is
    /// `Request::Quit`. A headless host only records it. Counted as
    /// handled, and marks nothing.
    Quit,
}

/// An application's hook for a key press no widget consumed —
/// [`Program::on_key`]. It gets what a handler gets, the state, and the
/// modifiers held with the key.
pub type KeyHook<A> = fn(&mut <A as App>::State, Key, Mods) -> KeyOutcome;

/// An application's hook for a chosen menu entry — [`Program::on_menu`],
/// M90/T90.4. It gets the state and the entry's
/// [`MenuEntry::id`](fulgurite::menu::MenuEntry::id), and answers a
/// [`KeyOutcome`] read as the key hook's is.
pub type MenuHook<A> = fn(&mut <A as App>::State, u32) -> KeyOutcome;

/// An application's hook for the desktop's theme — [`Program::on_theme`],
/// M92/T92.94. It gets the state and whether the theme is dark, and
/// answers a [`KeyOutcome`] read as the key hook's is.
pub type ThemeHook<A> = fn(&mut <A as App>::State, bool) -> KeyOutcome;

/// An application's hook for going back or forward —
/// [`Program::on_navigate`], M104/T104.20 (issue #23). It gets the state
/// and whether the request is forward, and answers a [`KeyOutcome`] read
/// as the key hook's is.
pub type NavigateHook<A> = fn(&mut <A as App>::State, bool) -> KeyOutcome;

/// An application's hook for its window's size — [`Program::on_resize`],
/// M104/T104.11 (#16): the viewport the layout and the `@media` queries
/// see (logical width and height, the scale, the scheme).
pub type ResizeHook<A> = fn(&mut <A as App>::State, fulgurite::style::Viewport) -> KeyOutcome;

/// **Where the application is in its platform's lifecycle** — M92/T92.54
/// (R-g-mob-9): what the window tells the session
/// (`Session::lifecycle`) and the session tells the application's hook
/// ([`Program::on_lifecycle`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lifecycle {
    /// The window's surface was taken away: an Android activity sent to
    /// the background, an iOS application suspended, the test hook
    /// `FULGURITE_TEST_RESUME`. **The last word before the process may be
    /// killed without another**, so a hook persists what it must here.
    Suspended,
    /// A surface is back after [`Lifecycle::Suspended`]. Not sent at
    /// launch.
    Resumed,
    /// The platform asked the process to give memory back (Android's
    /// onLowMemory, iOS's memory warning).
    LowMemory,
}

/// An application's hook for [`Lifecycle`] — [`Program::on_lifecycle`],
/// M92/T92.54. It gets the state, and answers a [`KeyOutcome`] read as the
/// key hook's is: `Handled` redraws, `Quit` closes the window.
pub type LifecycleHook<A> = fn(&mut <A as App>::State, Lifecycle) -> KeyOutcome;

/// Which of a program's menu entries are enabled, from its state —
/// [`Program::menu`], M90/T90.5. Bit *n* is the *n*-th entry of the
/// sections in flattened order.
pub type MenuEnabled<A> = fn(&<A as App>::State) -> fulgurite::menu::MenuMask;

/// A program's menu: its sections and the function that says which
/// entries are enabled — what [`Program::menu`] installs into the host.
pub struct ProgramMenu<A: App> {
    pub sections: &'static [fulgurite::menu::MenuSection],
    pub enabled: MenuEnabled<A>,
}

impl<A: App> Clone for ProgramMenu<A> {
    fn clone(&self) -> Self {
        *self
    }
}
impl<A: App> Copy for ProgramMenu<A> {}

/// A stylesheet key, type-erased: whether its value changed since it was
/// last asked — [`Program::style_by`], M60/T60.2. The first call answers
/// `true`, and records the value.
pub trait SheetKey<A> {
    fn changed(&mut self, app: &A) -> bool;

    /// **How often this key wants polling on an idle window**, in ms —
    /// M91/T91.43 (R-lss-3). A key that reads only the state changes only
    /// when the state does, which wakes the window anyway: `None`. A key
    /// that reads a file changes when nothing in the process does, so it
    /// asks to be polled ([`LSS_POLL_MS`]): [`Host::poll_ms`] answers it,
    /// and the window wakes for it on a `WaitUntil` of its own.
    ///
    /// **Required, not provided**: the one key that wraps another
    /// (`MtimeKey`) must answer for both, and an inherited `None` would be
    /// the provided-method trap `Deferring` fell into.
    ///
    /// [`Host::poll_ms`]: crate::Host::poll_ms
    fn poll_ms(&self) -> Option<f32>;

    /// **Whether [`SheetKey::changed`] would answer `true`**, without
    /// recording anything — what a poll asks (M91/T91.43, D10). The poll
    /// must not consume the change: the frame it asks for is where the
    /// sheet is re-read, and that pump's `changed` has to see it. Only the
    /// file is asked; a key over the state answers `false`, because a
    /// change of state comes with its own frame.
    ///
    /// **Required**, for `poll_ms`'s reason.
    fn stale(&self) -> bool;
}

/// **How often a live `.lss` is checked on an idle window**, in ms —
/// M91/T91.43 (`docs/plan-review-fixes-26ff183.md` D10): a save shows
/// within a quarter of a second, at a cost bounded by 4 loop-thread
/// wakes a second and no frame (`docs/results-frame-cost.md`, the live
/// `.lss` section). Live sheets are
/// read only in debug and `reload` windows, so a release window without
/// `reload` never polls.
pub const LSS_POLL_MS: f32 = 250.0;

/// [`SheetKey`] over a key function and the value it last returned.
struct Keyed<A, K> {
    key: fn(&A) -> K,
    last: Option<K>,
}

impl<A, K: PartialEq + Copy> SheetKey<A> for Keyed<A, K> {
    fn changed(&mut self, app: &A) -> bool {
        let k = (self.key)(app);
        let changed = self.last != Some(k);
        self.last = Some(k);
        changed
    }

    fn poll_ms(&self) -> Option<f32> {
        None
    }

    fn stale(&self) -> bool {
        false
    }
}

/// Where a program's `.lss` sheet can be read from at run time, kept by
/// [`Program::style_lss`] and [`Program::style_lss_by`] until
/// [`Program::live_lss`] uses it — M61/T61.5. **Data only**: nothing
/// here names the reader, so a program whose window never goes live links
/// none of it (kill rule K3).
struct LssSource<A> {
    path: &'static str,
    /// The `@sheet` for this state, if any.
    block: BlockOf<A>,
    /// The sheet this build compiled in for this state — drawn with when
    /// the file cannot be read or does not lower.
    compiled: CompiledOf<A>,
}

/// Which `@sheet` a state reads, if any — [`LssSource::block`].
type BlockOf<A> = Rc<dyn Fn(&A) -> Option<&'static str>>;
/// The sheet a build compiled in, for a state — [`LssSource::compiled`].
type CompiledOf<A> = Rc<dyn Fn(&A) -> &'static [Rule]>;

/// [`SheetKey`] for a live `.lss`: the program's own key, **and the
/// file's modification time and length**, so saving the file is a change
/// of key like any other and reaches the frame through the one pump every
/// host runs.
///
/// **A second write in one timestamp tick** (M100/T100.21, R-o-shell-2).
/// A filesystem's mtime is as coarse as its tick, so a write that lands
/// just after the pump read the file can carry the same mtime: a
/// format-on-save, an editor's truncate-then-write. The length sees it when
/// the length differs. When it does not, **the first poll after any change
/// re-reads the file once and compares its content** with what the pump
/// read ([`MtimeKey::recheck`]); a re-read that finds the same bytes asks
/// for no frame (D10). No clock is compared: such a write is at most one
/// tick after the read, and the poll that re-reads is a whole
/// [`LSS_POLL_MS`] after it. A pump between the read and that poll does
/// not spend the re-read, because a pump can follow the read inside the
/// same tick. `fs::metadata` and a plain read only; the reader stays out of
/// the poll (K3).
struct MtimeKey<A> {
    inner: Option<Box<dyn SheetKey<A>>>,
    path: &'static str,
    last: Option<FileKey>,
    /// A hash of the bytes the last change read, which the re-read is
    /// compared with.
    content: u64,
    /// Whether the next poll re-reads the file: set by every change the
    /// pump records, spent by the poll that re-reads.
    recheck: std::cell::Cell<bool>,
    /// The re-read found other bytes: the next pump's change, recorded by
    /// the poll so a second poll before it still answers `true`.
    moved: std::cell::Cell<bool>,
}

/// What a file's metadata says without reading it: its modification time
/// and length, `None` when it cannot be read.
type FileKey = Option<(Option<std::time::SystemTime>, u64)>;

fn file_key(path: &str) -> FileKey {
    std::fs::metadata(path).ok().map(|m| (m.modified().ok(), m.len()))
}

/// A hash of the file's bytes, `0` when it cannot be read.
fn content_hash(path: &str) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut h = std::collections::hash_map::DefaultHasher::new();
    std::fs::read(path).ok().hash(&mut h);
    h.finish()
}

impl<A> MtimeKey<A> {
    pub(crate) fn new(inner: Option<Box<dyn SheetKey<A>>>, path: &'static str) -> Self {
        Self { inner, path, last: None, content: 0, recheck: std::cell::Cell::new(false), moved: std::cell::Cell::new(false) }
    }
}

impl<A> SheetKey<A> for MtimeKey<A> {
    fn changed(&mut self, app: &A) -> bool {
        // Both asked every time: a key that short-circuited would stop
        // recording the other's value.
        let inner = self.inner.as_mut().is_some_and(|k| k.changed(app));
        let now = file_key(self.path);
        let file = self.last != Some(now) || self.moved.take();
        self.last = Some(now);
        if file {
            // A change recorded: the bytes it read, and one re-read owed.
            self.content = content_hash(self.path);
            self.recheck.set(true);
        }
        inner || file
    }

    /// The file is polled; a key it wraps may want asking sooner.
    fn poll_ms(&self) -> Option<f32> {
        let inner = self.inner.as_ref().and_then(|k| k.poll_ms());
        Some(inner.map_or(LSS_POLL_MS, |i| i.min(LSS_POLL_MS)))
    }

    /// The file's modification time and length, against the ones last
    /// recorded; and, once after each change, its bytes against the ones
    /// that change read (the type's doc) — `fs::metadata` and `fs::read`,
    /// never the reader (K3).
    fn stale(&self) -> bool {
        if self.inner.as_ref().is_some_and(|k| k.stale()) || self.last != Some(file_key(self.path)) {
            return true;
        }
        if self.recheck.take() && content_hash(self.path) != self.content {
            self.moved.set(true);
        }
        self.moved.get()
    }
}

/// The sheet at `path`, or — when it cannot be read or does not lower —
/// the one this build compiled in, with the errors said through `say`, the
/// program's diagnostic hook (M98/T98.34, R-m-close-8). `read` is
/// the reader the window handed over ([`crate::lss::Reader`]), so nothing
/// here names it.
fn read_lss(read: crate::lss::Reader, path: &str, block: Option<&str>, compiled: &'static [Rule], say: fn(&str)) -> Vec<Rule> {
    match (read.rules)(path, block) {
        Ok(rules) => rules,
        Err(e) => {
            say(&format!("fulgurite: {e}\n  (drawing with the sheet this build compiled in)"));
            compiled.to_vec()
        }
    }
}

/// The spawner a program made and [`Program::host_unspawned`] did not
/// install (M99/T99.15).
pub(crate) type OwnSpawner<A> = Box<dyn Spawner<<A as App>::Msg>>;

/// Makes a fresh [`SheetKey`] for each host a program builds.
type SheetKeyMaker<A> = Rc<dyn Fn() -> Box<dyn SheetKey<A>>>;

/// What a boot function may return: the application, or the
/// application and the jobs it wants started before the first frame —
/// iced's `(State, Task)`.
pub trait IntoBoot<A: App> {
    fn into_boot(self) -> (A, Vec<Job<A::Msg>>);
}

impl<A: App> IntoBoot<A> for A {
    fn into_boot(self) -> (A, Vec<Job<A::Msg>>) {
        (self, Vec::new())
    }
}

impl<A: App> IntoBoot<A> for (A, Vec<Job<A::Msg>>) {
    fn into_boot(self) -> (A, Vec<Job<A::Msg>>) {
        self
    }
}

/// A window title: a constant, or a function of the state.
///
/// The two impls cannot overlap because `&'static str` is not `Fn` —
/// the trick iced's title function uses.
pub trait Title<A> {
    fn title(&self, app: &A) -> Cow<'static, str>;
}

impl<A> Title<A> for &'static str {
    fn title(&self, _: &A) -> Cow<'static, str> {
        Cow::Borrowed(self)
    }
}

impl<A, F: Fn(&A) -> String> Title<A> for F {
    fn title(&self, app: &A) -> Cow<'static, str> {
        Cow::Owned(self(app))
    }
}

/// A stylesheet: a constant, or a function of the state.
///
/// **Owned, not borrowed** (`docs/plan-program.md` §2.2). The borrowed
/// `Stylesheet<'_>` made every application with a computed sheet keep
/// it in a field, and its reason — the core trait must not need `alloc`
/// — does not apply here: this is std-only, and a sheet is asked for
/// when a host is built and when it adopts a new application, never per
/// frame.
pub trait Sheet<A> {
    fn sheet(&self, app: &A) -> Vec<Rule>;
}

impl<A> Sheet<A> for &'static [Rule] {
    fn sheet(&self, _: &A) -> Vec<Rule> {
        self.to_vec()
    }
}

impl<A, F: Fn(&A) -> Vec<Rule>> Sheet<A> for F {
    fn sheet(&self, app: &A) -> Vec<Rule> {
        self(app)
    }
}

/// `@media` blocks: a constant list, or a function of the state —
/// [`Program::media`], M64/T64.7. `'static` blocks, because they are
/// `include_lss_media!`'s `const`s; a host keeps the slice it is handed
/// and allocates nothing to evaluate it.
pub trait MediaSource<A> {
    fn media(&self, app: &A) -> &'static [fulgurite::style::Media];
}

impl<A> MediaSource<A> for &'static [fulgurite::style::Media] {
    fn media(&self, _: &A) -> &'static [fulgurite::style::Media] {
        self
    }
}

impl<A, F: Fn(&A) -> &'static [fulgurite::style::Media]> MediaSource<A> for F {
    fn media(&self, app: &A) -> &'static [fulgurite::style::Media] {
        self(app)
    }
}

/// Which renderer a window should try for.
///
/// Here rather than in `fulgurite-winit` because it is part of the
/// description, and the description must be buildable without a window
/// system; winit re-exports it unchanged.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Prefer {
    /// GPU when the window crate was built with the `gpu` feature *and*
    /// a GPU adapter exists; the software canvas otherwise. The default,
    /// because falling back is the whole point: a machine with no
    /// driver, a container with no `/dev/dri` and a remote session all
    /// have to keep working.
    ///
    /// **A CPU rasteriser is not a GPU adapter here** (M51/T51.2,
    /// R9-F6). On a machine with Mesa and no working driver, wgpu's only
    /// adapter is llvmpipe; `Auto` used to take it, and the software
    /// canvas is several times faster there (`docs/results-gpu.md` §6).
    #[default]
    Auto,
    /// The software canvas, whatever hardware is present.
    Software,
    /// The GPU, and **still fall back** if there is none. A refusal to
    /// open a window would be a worse answer than a slower one. Unlike
    /// `Auto`, this takes a CPU rasteriser such as llvmpipe when that is
    /// the only adapter, because the person asked for this one.
    ///
    /// **Falling back needs something to fall back to.** A window crate
    /// built without its `software` feature has no software canvas to
    /// present, so there every variant that does not get a GPU ends in
    /// the window crate's `RunError::NoBackend`, `Software` included
    /// (M92/T92.22).
    Gpu,
}

impl Prefer {
    /// `FULGURITE_BACKEND=software` / `=gpu`, overriding the application.
    ///
    /// An escape hatch for the person running the program rather than
    /// the person who wrote it: a driver bug on one machine should not
    /// need a rebuild to work around. An unrecognised value is ignored
    /// rather than fatal.
    pub fn from_env(default: Prefer) -> Prefer {
        match std::env::var("FULGURITE_BACKEND").as_deref() {
            Ok("software") | Ok("cpu") => Prefer::Software,
            Ok("gpu") | Ok("wgpu") => Prefer::Gpu,
            _ => default,
        }
    }
}

/// **How the GPU backend opens its device and configures each surface** —
/// M92/T92.81 (R-g-gpu-5, R-g-gpu-12), set with [`Program::gpu`].
///
/// Every wgpu choice was fixed inside the GPU crate. These are the ones a
/// consumer decides: which graphics APIs the adapter may come from, the
/// power preference, the allocator's memory hints, the present mode and
/// the frame latency. Named here without wgpu's types, because the shell
/// names no wgpu (`scripts/check_shell_headless.sh`); `fulgurite-wgpu`
/// converts them.
///
/// **Read when a device is made**: the first GPU window's, and the first
/// after a suspend dropped them all. A window opened while another holds
/// the shared context draws on that context's device, made with the
/// options it was made with; the present mode and the latency are each
/// surface's own and apply to every window.
///
/// The defaults are wgpu's, except two. The latency is **1**, not wgpu's 2
/// (D4 of `docs/plan-goal-fixes-d06e7bec.md`): a UI that redraws on input
/// wants the frame it just drew on screen, not queued behind another. The
/// memory hint is **[`GpuMemory::MemoryUsage`]**, not wgpu's `Performance`:
/// on the reference GPU it commits a small fraction of the VRAM with the
/// frame unmoved (`docs/results-gpu.md`, "The program's device and surface
/// options", which owns the figures).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GpuOptions {
    /// The graphics APIs an adapter may be taken from.
    ///
    /// **[`GpuApis::GLES`] alone finds no adapter on NVIDIA's Linux
    /// driver** with wgpu 30, so such a window draws in software: wgpu asks
    /// NVIDIA's EGL for a GL 3.3 core context, whose GLSL has no storage
    /// buffers (R-g-close-80, `docs/results-gpu.md`, "NVIDIA's GL is a
    /// known limit").
    pub apis: GpuApis,
    /// Which adapter to ask for where there is more than one.
    pub power: GpuPower,
    /// What the device's memory allocator favours.
    pub memory: GpuMemory,
    /// How a surface presents.
    pub present: GpuPresent,
    /// How many frames a surface may queue ahead of the display, 1 or
    /// more (wgpu's `desired_maximum_frame_latency`).
    pub max_frame_latency: u32,
}

impl GpuOptions {
    /// wgpu's choices, with a latency of 1 and the `MemoryUsage` hint.
    pub const DEFAULT: GpuOptions = GpuOptions {
        apis: GpuApis::ALL,
        power: GpuPower::Default,
        memory: GpuMemory::MemoryUsage,
        present: GpuPresent::AutoVsync,
        max_frame_latency: 1,
    };
}

impl Default for GpuOptions {
    fn default() -> Self {
        Self::DEFAULT
    }
}

/// A set of graphics APIs, for [`GpuOptions::apis`]. An API this build
/// did not compile in (the GPU crate's `vulkan`, `gles`, `metal`, `dx12`)
/// finds no adapter whatever the set says.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GpuApis(u8);

impl GpuApis {
    pub const VULKAN: GpuApis = GpuApis(1);
    pub const GLES: GpuApis = GpuApis(2);
    pub const METAL: GpuApis = GpuApis(4);
    pub const DX12: GpuApis = GpuApis(8);
    /// Every one of them: wgpu's default.
    pub const ALL: GpuApis = GpuApis(15);

    /// Whether `other`'s every API is in this set.
    pub const fn contains(self, other: GpuApis) -> bool {
        self.0 & other.0 == other.0
    }
}

impl core::ops::BitOr for GpuApis {
    type Output = GpuApis;
    fn bitor(self, rhs: GpuApis) -> GpuApis {
        GpuApis(self.0 | rhs.0)
    }
}

/// [`GpuOptions::power`]: wgpu's `PowerPreference`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GpuPower {
    /// wgpu's default: no preference.
    #[default]
    Default,
    /// An integrated adapter where there is one.
    LowPower,
    /// A discrete adapter where there is one.
    HighPerformance,
}

/// [`GpuOptions::memory`]: wgpu's `MemoryHints`. The default is
/// `MemoryUsage` (M92/T92.81, R-g-gpu-5): the rule was that a default
/// changes if it saves memory with the frame unmoved, and on the reference
/// GPU it does (`docs/results-gpu.md`, "The program's device and surface
/// options").
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GpuMemory {
    /// Large allocator blocks, wgpu's own default.
    Performance,
    /// Smaller blocks, less memory held: this crate's default.
    #[default]
    MemoryUsage,
}

/// [`GpuOptions::present`]: wgpu's `PresentMode`. A mode the surface does
/// not offer is answered by wgpu's own fallback for the two `Auto` modes;
/// the others are taken only where the surface lists them, and AutoVsync
/// otherwise.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GpuPresent {
    /// Vsync, the window's default since T15.12.
    #[default]
    AutoVsync,
    /// No vsync where the surface allows it.
    AutoNoVsync,
    /// First in, first out: vsync, never tearing.
    Fifo,
    /// Vsync, the newest frame replacing a queued one.
    Mailbox,
    /// No wait, and it may tear.
    Immediate,
}

/// Which invalidation strategy a window's host runs, when the
/// application does not say — the default of [`Program`]'s `I`, and of
/// the shell's `Local` and `Live` sessions, as it is [`Host`]'s.
///
/// **A type the application chooses, not a feature** — M55/T55.4
/// (R12-F5). Until then the Inval alias was this type unless the shell's
/// `everything` feature was on, and cargo unifies features across a build
/// graph: one crate turning the diagnostic on changed the type of every
/// public `host` field for every other crate, and plain `Host<A>` — the
/// most natural spelling, since `Host`'s default is also
/// `Boundaries<256>` — stopped compiling (E0308). The diagnostic is now
/// `Program::invalidation::<Everything>()`, in the application's own code.
/// 256 marks because `Boundaries<N>` stores ranges, not nodes, and
/// M26/T26.5 fixed it wrapping its length at exactly that count.
pub type DefaultInval = fulgurite::Boundaries<256>;

/// The retention a program's **window** runs when the program does not
/// say — the default of [`Program`]'s `R`, and of the shell's `Local` and
/// `Live` sessions: `Incremental`, which keeps last frame's commands and
/// answers the damage a window presents. [`Program::retention`] chooses
/// another (M92/T92.32). An alias in the session module under a
/// shorter name until then, when nothing above [`Host`] could choose.
pub type DefaultRetain = fulgurite::retain::Incremental;

/// What makes a program's spawner — [`Program::spawner`], M92/T92.32.
/// Called once per host built from the program, with the caps the host
/// would give its own pool ([`Host::workers`]).
pub type SpawnerMaker<A> = Rc<dyn Fn(crate::Workers) -> Box<dyn Spawner<<A as App>::Msg>>>;

/// A palette key, type-erased: the palette for the state, if the key's
/// value changed since it was last asked — [`Program::palette_by`],
/// M92/T92.32. The first call answers `Some`, and records the value.
///
/// One method, so there is nothing for a wrapper to leave unforwarded.
pub trait PaletteKey<A> {
    fn changed(&mut self, app: &A) -> Option<Palette>;
}

/// [`PaletteKey`] over a key function and the value it last returned.
struct KeyedPalette<A, K> {
    key: fn(&A) -> K,
    palette: fn(K) -> Palette,
    last: Option<K>,
}

impl<A, K: PartialEq + Copy> PaletteKey<A> for KeyedPalette<A, K> {
    fn changed(&mut self, app: &A) -> Option<Palette> {
        let k = (self.key)(app);
        if self.last == Some(k) {
            return None;
        }
        self.last = Some(k);
        Some((self.palette)(k))
    }
}

/// What makes a host's [`PaletteKey`]: one per host, each with its own
/// record of the last value.
type PaletteKeyMaker<A> = Rc<dyn Fn() -> Box<dyn PaletteKey<A>>>;

/// A page key, type-erased: the page for the state, if the key's value
/// changed since it was last asked — [`Program::page_by`], M92/T92.94.
/// [`PaletteKey`]'s shape, for the one colour that is not a role.
pub trait PageKey<A> {
    fn changed(&mut self, app: &A) -> Option<Color>;
}

/// [`PageKey`] over a key function and the value it last returned.
struct KeyedPage<A, K> {
    key: fn(&A) -> K,
    page: fn(K) -> Color,
    last: Option<K>,
}

impl<A, K: PartialEq + Copy> PageKey<A> for KeyedPage<A, K> {
    fn changed(&mut self, app: &A) -> Option<Color> {
        let k = (self.key)(app);
        if self.last == Some(k) {
            return None;
        }
        self.last = Some(k);
        Some((self.page)(k))
    }
}

/// What makes a host's [`PageKey`]: one per host.
type PageKeyMaker<A> = Rc<dyn Fn() -> Box<dyn PageKey<A>>>;

/// The fill table a live program re-reads from its `.lss` file, or the
/// table its build compiled in when the file does not lower — M102/T102.4
/// ([`Program::fills_lss`]).
pub type FillsSource = Rc<dyn Fn() -> Vec<fulgurite::style::Fill>>;

/// A boot function, erased: the application and the jobs to start.
///
/// Shared, because the host keeps it (M49/T49.4): `Host::reload` (behind `reload`)
/// rebuilds through it, as a window swap rebuilds through the new
/// library's `program()`, so there is one construction path.
pub type Boot<A> = Rc<dyn Fn() -> (A, Vec<Job<<A as App>::Msg>>)>;

/// A program, described: how to build it and what its window looks
/// like. Built by [`application`].
///
/// `I` is the invalidation strategy the program's **window** runs
/// (M55/T55.4, R12-F5): `Boundaries<256>` unless
/// [`Program::invalidation`] chose another. A type the application
/// chooses in its own code, never a feature, so nothing else in the build
/// graph can change it. [`Program::host`] stays generic over its own
/// strategy, so a headless frame or a test may pick either.
///
/// `R` is the retention the window runs (M92/T92.32, R-g-trait-7):
/// [`DefaultRetain`] unless [`Program::retention`] chose another. A type
/// parameter for the reason `I` is one, and because `Host` is generic
/// over it: until T92.32 the seam stopped at `Host`, and every session a
/// program booted was built over `Incremental`.
pub struct Program<A: App, I: Invalidation = DefaultInval, R: Retention = DefaultRetain> {
    boot: Boot<A>,
    title: Box<dyn Title<A>>,
    sheet: Option<Rc<dyn Sheet<A>>>,
    /// [`Program::media`]'s blocks — M64/T64.7. Re-asked wherever the
    /// sheet is.
    media: Option<Rc<dyn MediaSource<A>>>,
    /// Whether [`Program::media_lss`] and [`Program::fills_lss`] said the
    /// media blocks and the fill table came from the program's `.lss`
    /// file, so [`Program::live_lss`] re-reads them too — M102/T102.4.
    from_lss: (bool, bool),
    /// The fill table a live program re-reads — M102/T102.4; set by
    /// [`Program::live_lss`] for a program that called [`Program::fills_lss`].
    fills_source: Option<FillsSource>,
    /// The key [`Program::style_by`] re-asks the sheet on, when it was
    /// used; `None` for a sheet that changes only on `adopt`.
    sheet_key: Option<SheetKeyMaker<A>>,
    /// [`Program::palette_by`]'s key — M92/T92.32. `None` for a palette
    /// that changes only when a host is told ([`Host::set_palette`]).
    palette_key: Option<PaletteKeyMaker<A>>,
    /// [`Program::scale_factor`]'s function — M104/T104.9. `None` for a
    /// program laid out at the monitor's scale alone.
    zoom: Option<fn(&A) -> f32>,
    /// [`Program::page_by`]'s key — M92/T92.94. `None` for a page that
    /// is the constant [`Program::page`] named.
    page_key: Option<PageKeyMaker<A>>,
    /// [`Program::on_theme`]'s hook — M92/T92.94.
    on_theme: Option<ThemeHook<A>>,
    /// [`Program::on_navigate`]'s hook — M104/T104.20.
    on_navigate: Option<NavigateHook<A>>,
    /// [`Program::on_resize`]'s hook — M104/T104.11.
    on_resize: Option<ResizeHook<A>>,
    /// [`Program::on_lifecycle`]'s hook — M92/T92.54.
    on_lifecycle: Option<LifecycleHook<A>>,
    /// [`Program::spawner`]'s maker — M92/T92.32. `None`: the session
    /// installs the thread pool.
    spawner: Option<SpawnerMaker<A>>,
    /// [`Program::on_key`]'s hook.
    on_key: Option<KeyHook<A>>,
    /// [`Program::on_menu`]'s hook.
    on_menu: Option<MenuHook<A>>,
    /// [`Program::menu`]'s sections and enabled function.
    menu: Option<ProgramMenu<A>>,
    /// [`Program::tray`]'s spec — M90/T90.6.
    tray: Option<crate::tray::TraySpec<A>>,
    /// Where [`Program::live_lss`] reads the sheet from, when it came
    /// from a `.lss` (M61/T61.5).
    lss: Option<LssSource<A>>,
    /// Window size in logical pixels.
    pub width: u32,
    pub height: u32,
    /// Cleared behind every damaged region before it is redrawn.
    pub page: Color,
    /// The palette a stylesheet's roles resolve against (M25/T25.11).
    pub palette: Palette,
    /// The palettes the agent's `app.setPalette` selects by name —
    /// M62/T62.3 ([`Program::palettes`]).
    pub palettes: &'static [(&'static str, Palette)],
    /// Whether the page is the palette's `page` role — M62/T62.3
    /// ([`Program::page_from_palette`]).
    pub page_from_palette: bool,
    /// The fill table a node's `Style::background_fill` indexes —
    /// M82/T82.3 ([`Program::fills`]).
    pub fills: &'static [fulgurite::style::Fill],
    pub backend: Prefer,
    /// [`Program::gpu`]'s options — M92/T92.81. Moved into the window's
    /// `Config` by `run`, and handed to every backend it makes.
    pub gpu: GpuOptions,
    /// Where `Cmd::Image` gets its pixels. Moved into the window's
    /// `Config` by `run`, which hands it to each backend it makes and
    /// takes it back on suspend (M47/T47.7), so one source serves every
    /// resume.
    pub images: Option<Box<dyn fulgurite::ImageSource>>,
    /// [`Program::backend_with`]'s factory — M83/T83.2. Moved into the
    /// window's `Config` by `run`, once; never read by a hot swap.
    #[cfg(feature = "session")]
    pub backend_with: Option<crate::backend::BackendFactory>,
    /// [`Program::renderer_with`]'s factory — M92/T92.46. Moved into the
    /// window's `Config` by `run`, once, as `backend_with` is.
    #[cfg(feature = "session")]
    pub renderer_with: Option<crate::backend::RasterFactory>,
    /// [`Program::fonts_with`]'s lender — M92/T92.26. Moved into the
    /// window's `Config` by `run`, once, as `backend_with` is.
    #[cfg(feature = "session")]
    pub fonts_with: Option<crate::fonts::FontLender>,
    /// [`Program::shaders`]' table — M83/T83.4. Installed in every host
    /// [`Program::host`] builds.
    #[cfg(feature = "shader")]
    pub shaders: &'static [crate::shader::ShaderDesc],
    /// [`Program::density`]'s row density — M92/T92.56. Installed in every
    /// host [`Program::host`] builds.
    pub density: f32,
    /// Where to serve the agent endpoint, when the window crate was
    /// built with its `agent` feature. Inert otherwise.
    // bound: one address, set once by the builder
    pub agent: Option<String>,
    /// [`Program::workers`]' caps — M92/T92.36. `None`: sized for the
    /// machine ([`crate::Workers::for_machine`]).
    pub workers: Option<crate::Workers>,
    /// [`Program::input_queue`]'s capacity — M92/T92.99. `None`:
    /// [`Host::INPUT_QUEUE`].
    pub input_queue: Option<usize>,
    /// Whether the window hands the platform an accessibility tree — M54/T54.2.
    /// Defaults to whether the window crate was built with `a11y`, which
    /// is on by default for desktop; `false` turns the adapter off at run
    /// time without a rebuild. Inert in a build without the feature.
    pub accessible: bool,
    /// **Where the window's diagnostics go** — M92/T92.68 (R-g-desk-13):
    /// a backend that fell back, a dropped post, a present that kept
    /// failing, a reload. [`stderr_diagnostic`] by default;
    /// [`Program::on_diagnostic`] sets it.
    pub diagnostic: fn(&str),
    /// How the window, its session's measurer, the agent's audit and every
    /// headless frame of this program lay text out — M81/T81.4
    /// (`docs/plan-shaped-paint.md`, "Choosing is a `Program` setting").
    /// `Basic` unless [`Program::shaping`] chose `Complex`. Behind
    /// `session`, as [`Shaping`](crate::fonts::Shaping) is: a build with
    /// no session has no stack to choose for.
    #[cfg(feature = "session")]
    pub shaping: crate::fonts::Shaping,
    /// Which faces this program's text is measured and drawn with —
    /// M92/T92.10 ([`Program::fonts`]). The system's unless the program
    /// says otherwise. Its own `shaping` field is not read: the mode is
    /// [`Program::shaping`]'s, and [`Program::font_source`] puts the two
    /// together.
    #[cfg(feature = "session")]
    pub fonts: crate::fonts::FontSource,
    /// [`Program::windows`]' table — M89/T89.3. Behind `session`, as
    /// [`OpenProgram`] is.
    #[cfg(feature = "session")]
    windows: Option<WindowTable>,
    /// Whether this program is a **daemon** ([`daemon`], M89/T89.6): it
    /// opens no window of its own, and its session runs windowless.
    windowless: bool,
    /// The application's source directory, from `application`'s caller —
    /// M36: a panic report's application frame is found under it.
    source_root: Option<&'static str>,
    strategy: core::marker::PhantomData<fn() -> (I, R)>,
}

/// The application's crate directory from the caller's file, as the
/// compiler spelled it (`fixtures/x/src/main.rs`): everything before
/// `/src/`.
///
/// **A leading `src/` is the root `.`** (M91/T91.39, R-shell-session-2):
/// the compiler spells a file relative to the workspace root, so a
/// package that is its own workspace root (`cargo new myapp`) is spelled
/// `src/main.rs`. Until T91.39 that answered `None`, which turned hot
/// reload off ("cannot find the application's crate") and lost the panic
/// report's application frame.
fn source_root_of(file: &'static str) -> Option<&'static str> {
    if file.starts_with("src/") {
        return Some(".");
    }
    file.find("/src/").map(|i| &file[..i])
}

/// Start describing a program from the function that builds it.
///
/// ```ignore
/// application(Counter::build)            // an `fn` item
/// application(|| build(14.0))            // a closure
/// application(move || build(start, false)) // …which may capture
/// ```
#[track_caller]
pub fn application<A, F, C>(boot: F) -> Program<A>
where
    A: App,
    F: Fn() -> C + 'static,
    C: IntoBoot<A>,
{
    let source_root = source_root_of(std::panic::Location::caller().file());
    Program {
        source_root,
        boot: Rc::new(move || boot().into_boot()),
        title: Box::new("fulgurite"),
        sheet: None,
        media: None,
        from_lss: (false, false),
        fills_source: None,
        sheet_key: None,
        palette_key: None,
        zoom: None,
        page_key: None,
        on_theme: None,
        on_navigate: None,
        on_resize: None,
        on_lifecycle: None,
        spawner: None,
        on_key: None,
        on_menu: None,
        menu: None,
        tray: None,
        lss: None,
        width: 640,
        height: 480,
        page: Color(255, 255, 255, 255),
        palette: Palette::LIGHT,
        fills: &[],
        palettes: Palette::NAMED,
        page_from_palette: false,
        backend: Prefer::Auto,
        gpu: GpuOptions::DEFAULT,
        images: None,
        #[cfg(feature = "session")]
        backend_with: None,
        #[cfg(feature = "session")]
        renderer_with: None,
        #[cfg(feature = "session")]
        fonts_with: None,
        #[cfg(feature = "shader")]
        shaders: &[],
        density: 1.0,
        agent: None,
        workers: None,
        input_queue: None,
        #[cfg(feature = "session")]
        windows: None,
        windowless: false,
        strategy: core::marker::PhantomData,
        accessible: cfg!(feature = "a11y"),
        diagnostic: stderr_diagnostic,
        #[cfg(feature = "session")]
        shaping: crate::fonts::Shaping::Basic,
        #[cfg(feature = "session")]
        fonts: crate::fonts::FontSource::system(),
    }
}

/// **A program with no window of its own** — iced's `daemon`, M89/T89.6
/// (`docs/plan-windows.md`, "A daemon is `daemon(boot)`").
///
/// Described exactly as [`application`] describes one — boot, title,
/// sheet, key hook, window table — and run the same way, but the window
/// crate opens **no** window for it: its session is the *windowless*
/// session, key 0, and lives for the whole process. Its timers, its
/// [`App::wake_in_ms`] deadline and its inbox still run, through
/// `Session::frame` at a 1×1 size whose display list is never presented,
/// pumped at the session's deadline and on its waker; and the requests it
/// makes are drained after each of those frames, so a daemon opens and
/// closes its table's windows with `Request::OpenWindow` and
/// `Request::CloseWindow` and ends with `Request::Quit`.
///
/// - **Closing its last window does not end it**: a daemon's windows are
///   all table entries, and only `Request::Quit` (or `app.quit`) ends the
///   process.
/// - **Its key hook's `KeyOutcome::Quit` closes nothing** — key 0 has no
///   window — and is ignored with one line on stderr naming
///   `Request::Quit` (second review A21). So is its menu hook's, which is
///   why a tray's Quit entry pushes `Request::Quit` (M90/T90.7).
/// - **A tray application is a daemon** with a [`Program::tray`]:
///   `examples/tray` (M90/T90.7).
/// - The agent addresses it as window 0, the default for a daemon, through
///   a 1×1 offscreen screen: `ui.resolve`, `ui.getTree` and
///   `app.diagnostics` answer with no window open.
/// - Size, page and renderer settings describe a window it does not have,
///   and are ignored.
#[track_caller]
pub fn daemon<A, F, C>(boot: F) -> Program<A>
where
    A: App,
    F: Fn() -> C + 'static,
    C: IntoBoot<A>,
{
    let mut p = application(boot);
    p.windowless = true;
    p
}

impl<A: App, I: Invalidation, R: Retention> Program<A, I, R> {
    /// Run the window under the strategy `J` instead — M55/T55.4.
    ///
    /// `application(boot).invalidation::<Everything>()` is the
    /// diagnostic that the `everything` feature used to be: if a stale
    /// frame goes away under it, an invalidation defect has been found.
    /// An application that builds both keeps its own feature and makes
    /// this call under it, which changes only its own code.
    pub fn invalidation<J: Invalidation>(self) -> Program<A, J, R> {
        self.retyped()
    }

    /// Run the window on the retention `S` instead — M92/T92.32
    /// (R-g-trait-7).
    ///
    /// `Incremental` ([`DefaultRetain`]) keeps last frame's commands and
    /// answers a damage region, which is what lets a window present only
    /// what changed. `application(boot).retention::<Rebuild>()` keeps
    /// nothing and repaints every frame whole: less memory, and the
    /// diagnostic for a damage defect, as `Everything` is for an
    /// invalidation one. A retention of the application's own (one that
    /// records, or folds the stream for a test) goes here too; the type
    /// is the program's, so the session, the window and a hot library's
    /// boot are all built over it and none can substitute another.
    pub fn retention<S: Retention>(self) -> Program<A, I, S> {
        self.retyped()
    }

    /// The same description under other type parameters. Every field is
    /// named, so a setting this forgot is a compile error.
    fn retyped<J: Invalidation, S: Retention>(self) -> Program<A, J, S> {
        Program {
            boot: self.boot,
            title: self.title,
            sheet: self.sheet,
            media: self.media,
            from_lss: self.from_lss,
            fills_source: self.fills_source,
            sheet_key: self.sheet_key,
            palette_key: self.palette_key,
            zoom: self.zoom,
            page_key: self.page_key,
            on_theme: self.on_theme,
            on_navigate: self.on_navigate,
            on_resize: self.on_resize,
            on_lifecycle: self.on_lifecycle,
            spawner: self.spawner,
            on_key: self.on_key,
            on_menu: self.on_menu,
            menu: self.menu,
            tray: self.tray,
            lss: self.lss,
            width: self.width,
            height: self.height,
            page: self.page,
            palette: self.palette,
            fills: self.fills,
            palettes: self.palettes,
            page_from_palette: self.page_from_palette,
            backend: self.backend,
            gpu: self.gpu,
            images: self.images,
            #[cfg(feature = "session")]
            backend_with: self.backend_with,
            #[cfg(feature = "session")]
            renderer_with: self.renderer_with,
            #[cfg(feature = "session")]
            fonts_with: self.fonts_with,
            #[cfg(feature = "shader")]
            shaders: self.shaders,
            density: self.density,
            agent: self.agent,
            workers: self.workers,
            input_queue: self.input_queue,
            #[cfg(feature = "session")]
            windows: self.windows,
            windowless: self.windowless,
            source_root: self.source_root,
            strategy: core::marker::PhantomData,
            accessible: self.accessible,
            diagnostic: self.diagnostic,
            #[cfg(feature = "session")]
            shaping: self.shaping,
            #[cfg(feature = "session")]
            fonts: self.fonts,
        }
    }

    pub fn title(mut self, title: impl Title<A> + 'static) -> Self {
        self.title = Box::new(title);
        self
    }

    /// The program's stylesheet — the **only** place one comes from.
    pub fn style(mut self, sheet: impl Sheet<A> + 'static) -> Self {
        self.sheet = Some(Rc::new(sheet));
        self.sheet_key = None;
        self.lss = None;
        self
    }

    /// **A stylesheet that is a function of a key of the state** —
    /// M60/T60.2 (`docs/plan-tally-slim.md` §2.2).
    ///
    /// `sheet(key(app))` is the program's sheet, re-asked where
    /// [`Program::style`]'s is (`adopt`, `restore`, `reload`) — and
    /// **also whenever `key`'s value changes**: every host this program
    /// builds compares the key after `App::update` and before layout, in
    /// every pump, so the frame that lands a change of key is the frame
    /// drawn with its sheet. The window, `host()` and the agent all pump
    /// through `Host::pump_with`, so there is one path.
    ///
    /// `key` should be cheap and coarse: the tally's is the count's sign,
    /// three values for every count there is. A key that changes every
    /// frame re-cascades every frame.
    pub fn style_by<K: PartialEq + Copy + 'static>(mut self, key: fn(&A) -> K, sheet: fn(K) -> Vec<Rule>) -> Self
    where
        A: 'static,
    {
        self.sheet = Some(Rc::new(move |a: &A| sheet(key(a))));
        self.sheet_key = Some(Rc::new(move || Box::new(Keyed { key, last: None })));
        self.lss = None;
        self
    }

    /// **`@media` blocks: rules a host adds while its window matches** —
    /// M64/T64.7 (`docs/plan-lss-parity.md`).
    ///
    /// `media` is `include_lss_media!`'s output, or a function of the
    /// state answering one (for a program whose `@sheet` holds blocks of
    /// its own, the one [`Program::style_by`]'s key chose). Every host this
    /// program builds evaluates each block's query against its window — the
    /// logical width and height, the scale, and the theme the last
    /// [`Event::Theme`](fulgurite::Event::Theme) reported — and composes
    /// the rules of the blocks that match with the program's sheet into
    /// one sorted sheet. **It does so only when the set that matches
    /// changes**, on a resize, a scale change or a theme event, and then
    /// re-cascades the tree once; a resize that crosses no breakpoint
    /// cascades nothing and allocates nothing. The blocks are re-asked
    /// wherever the sheet is (a change of the sheet's key, `adopt`,
    /// `restore`, `reload`), independent of the order this and
    /// [`Program::style`] are called in.
    ///
    /// **A live window keeps these blocks**: only blocks declared with
    /// [`Program::media_lss`] are re-read from the file when it changes.
    pub fn media(mut self, media: impl MediaSource<A> + 'static) -> Self {
        self.media = Some(Rc::new(media));
        self.from_lss.0 = false;
        self
    }

    /// [`Program::media`], **from the program's `.lss` file** — M102/T102.4.
    /// `compiled` is `include_lss_media!`'s output for the file
    /// [`Program::style_lss`] or [`Program::style_lss_by`] names (and, for
    /// the latter, the same `@sheet` its block function picks), and the
    /// blocks are drawn with in every build. A live window
    /// ([`Program::live_lss`]) re-reads them from that file whenever it
    /// re-reads the rules, so an edit inside `@media` reaches the next
    /// frame without a rebuild; a file that does not lower keeps
    /// `compiled` and says why through the diagnostic hook.
    pub fn media_lss(mut self, compiled: impl MediaSource<A> + 'static) -> Self {
        self.media = Some(Rc::new(compiled));
        self.from_lss.0 = true;
        self
    }

    /// **A `.lss` sheet: compiled in, and live where the window says so**
    /// — M61/T61.5 (`docs/plan-lss.md` §2.4).
    ///
    /// `compiled` is `include_lss!`'s output and `path` the same file
    /// (`concat!(env!("CARGO_MANIFEST_DIR"), "/app.lss")`). As written it
    /// is [`Program::style`]`(compiled)` and nothing more; the path is
    /// kept for [`Program::live_lss`], which the window calls in a debug
    /// build and in a `reload` build, and which reads the file instead —
    /// again whenever it changes. A release build without `reload` never
    /// calls it, so no part of the `.lss` reader is linked (kill rule K3,
    /// `scripts/check_lss_release.sh`).
    ///
    /// **Why the compiled sheet is an argument**, when the plan's §2.4
    /// named only the path: a program must build in release, where there
    /// is no reader, so the release answer has to be in the call.
    pub fn style_lss(mut self, compiled: &'static [Rule], path: &'static str) -> Self
    where
        A: 'static,
    {
        self = self.style(compiled);
        self.lss = Some(LssSource { path, block: Rc::new(|_: &A| None), compiled: Rc::new(move |_: &A| compiled) });
        self
    }

    /// [`Program::style_lss`] keyed on the state, as [`Program::style_by`]
    /// is: `compiled(key(app))` is the sheet, and a live program reads the
    /// `@sheet` named `block(key(app))` from `path` instead. `compiled`
    /// and `block` must agree — `include_lss!(T, "app.lss", pos)` for the
    /// key `block` maps to `"pos"` — and the tally's parity test is what
    /// holds its pair to that (M61/T61.6).
    pub fn style_lss_by<K: PartialEq + Copy + 'static>(
        mut self,
        key: fn(&A) -> K,
        compiled: fn(K) -> &'static [Rule],
        path: &'static str,
        block: fn(K) -> Option<&'static str>,
    ) -> Self
    where
        A: 'static,
    {
        self.sheet = Some(Rc::new(move |a: &A| compiled(key(a)).to_vec()));
        self.sheet_key = Some(Rc::new(move || Box::new(Keyed { key, last: None })));
        self.lss = Some(LssSource {
            path,
            block: Rc::new(move |a: &A| block(key(a))),
            compiled: Rc::new(move |a: &A| compiled(key(a))),
        });
        self
    }

    /// **Read the program's `.lss` at run time, and again when it
    /// changes** — M61/T61.5. A no-op for a sheet that did not come from
    /// [`Program::style_lss`] or [`Program::style_lss_by`].
    ///
    /// The sheet becomes the file's, re-read whenever the program's key
    /// or the file's modification time or length changes, or its bytes do
    /// within one timestamp tick of a read (M100/T100.21, R-o-shell-2:
    /// the first poll after each change re-reads once) — checked where
    /// [`Program::style_by`]'s key is, in every pump, so a saved colour
    /// reaches the next frame with no rebuild. A file that cannot be read
    /// or does not lower draws with the compiled sheet and says why on
    /// stderr.
    ///
    /// **Called by the window** (`fulgurite-winit`'s `run`) in debug
    /// builds and `reload` builds — not decided here, because the
    /// workspace's dev profile builds this crate with `debug-assertions =
    /// false`, and a `cfg(debug_assertions)` in this crate is false in
    /// every debug build. `recover`'s module note records the same trap,
    /// met first by M36. A headless host a test builds stays on the
    /// compiled sheet unless the test calls this.
    ///
    /// **An idle window sees a save too** (M91/T91.43, R-lss-3): the key
    /// asks to be polled every [`LSS_POLL_MS`] ([`SheetKey::poll_ms`]).
    /// The window wakes for the poll, asks [`SheetKey::stale`] — the
    /// file's modification time and length, and once after a change its
    /// bytes, no frame — and asks for a frame only
    /// when it changed, so a still window costs one wake a poll and draws
    /// nothing (`docs/results-frame-cost.md`, the live `.lss` section).
    pub fn live_lss(self) -> Self
    where
        A: 'static,
    {
        self.live_lss_with(crate::lss::READER)
    }

    /// [`Program::live_lss`] with the reader passed in — M91/T91.43. What
    /// `OpenProgram::session` (with `session`) calls when the window hands it one, so a
    /// release window that hands `None` names no reader
    /// ([`crate::lss::Reader`] says why).
    pub fn live_lss_with(mut self, read: crate::lss::Reader) -> Self
    where
        A: 'static,
    {
        if let Some(LssSource { path, block, compiled }) = self.lss.take() {
            let say = self.diagnostic;
            // M102/T102.4: the media blocks and the fill table the program
            // said came from this file, re-read with the rules. The host
            // re-asks both wherever it re-asks the sheet.
            if self.from_lss.0 {
                if let Some(built) = self.media.take() {
                    let block = Rc::clone(&block);
                    self.media = Some(Rc::new(move |a: &A| match (read.media)(path, block(a)) {
                        Ok(blocks) => blocks,
                        Err(e) => {
                            say(&format!("fulgurite: {e}\n  (drawing with the media blocks this build compiled in)"));
                            built.media(a)
                        }
                    }));
                }
            }
            if self.from_lss.1 {
                let built = self.fills;
                self.fills_source = Some(Rc::new(move || match (read.fills)(path) {
                    Ok(table) => table,
                    Err(e) => {
                        say(&format!("fulgurite: {e}\n  (drawing with the fill table this build compiled in)"));
                        built.to_vec()
                    }
                }));
            }
            self.sheet = Some(Rc::new(move |a: &A| read_lss(read, path, block(a), compiled(a), say)));
            let inner = self.sheet_key.take();
            self.sheet_key = Some(Rc::new(move || {
                Box::new(MtimeKey::new(inner.as_ref().map(|m| m()), path)) as Box<dyn SheetKey<A>>
            }));
        }
        self
    }

    /// **A key press no widget consumed** goes to `hook` — M60/T60.1
    /// (`docs/plan-tally-slim.md` §2.1).
    ///
    /// Called from `Host::pump_with` for a key *press* that dispatch did
    /// not consume — so not Tab, not an arrow that moved focus within a
    /// group or that a focused text field owns, not an Escape that closed
    /// an overlay. The window, a headless `host()` and the agent's
    /// `input.key` all reach it through that one pump. What it returns is
    /// a [`KeyOutcome`].
    pub fn on_key(mut self, hook: KeyHook<A>) -> Self {
        self.on_key = Some(hook);
        self
    }

    /// **A chosen menu entry** goes to `hook` — M90/T90.4
    /// (`docs/plan-desktop-integration.md`, "A menu is data, and every
    /// activation is one hook"), with the entry's
    /// [`MenuEntry::id`](fulgurite::menu::MenuEntry::id).
    ///
    /// Both routes end here: a drawn menu's row (a `ContextMenu`'s
    /// `CommandList`), taken from the node that consumed the release or
    /// the Enter that chose it, and a native activation posted as
    /// [`Event::Menu`](fulgurite::Event::Menu) — the one input queue,
    /// so a recorded session replays it. The window, a headless `host()`
    /// and the agent reach it through the one pump. What it returns is a
    /// [`KeyOutcome`]: `Handled` marks as a handled event marks, and
    /// `Quit` closes the window the session runs in — **from a daemon's
    /// windowless session, key 0, it closes nothing**; a hook that means
    /// to end the process pushes `Request::Quit`.
    ///
    /// **Only for an enabled entry** (M100/T100.7): a native activation
    /// names its menu (`Event::Menu { from, .. }`), and the host runs the
    /// hook only if that menu ([`Program::menu`] or [`Program::tray`]) holds
    /// the id at a position its `enabled` mask sets, as an accelerator is
    /// judged; a drawn row is judged by its list's own mask. So the hook
    /// need not check its state again.
    ///
    /// **Installed by [`Program::host`], as `on_key` is**, so a hot
    /// swap's new session carries the new build's hook and the loader
    /// holds no `fn` of the library's. Without it no node is ever asked
    /// for a choice, so an application with no menus pays nothing per
    /// event (K90b).
    pub fn on_menu(mut self, hook: MenuHook<A>) -> Self {
        self.on_menu = Some(hook);
        self
    }

    /// **The program's menu: its sections, and which entries are enabled**
    /// — M90/T90.5 (`docs/plan-desktop-integration.md`, "Accelerators are
    /// the framework's" and "Enabled is state, not a `fn` per entry").
    ///
    /// The same `&'static [MenuSection]` a `MenuBar` draws: the menu is
    /// data, declared once, and the program and the bar read it. What it
    /// gives the program is the **accelerators**: a key press no widget
    /// consumed is matched against every entry's
    /// [`Accel`](fulgurite::menu::Accel), and an enabled match runs the
    /// [`Program::on_menu`] hook with that entry's id.
    ///
    /// **The precedence is widget, then accelerator, then `on_key`**, so a
    /// key is handled once: a focused node that takes it (a text field
    /// typing `s`) keeps it; one nobody took goes to the menu; one no
    /// enabled entry answers, or that the hook answered `Ignored`, goes on
    /// to [`Program::on_key`]. A key the focused node *owns* — an arrow, Home,
    /// End, Backspace in a field, as `on_key` exempts them — is not offered.
    /// In a window the clipboard shortcuts come first: Ctrl+V reaches the
    /// menu only when the focused node took no paste (`keys::clipboard_shortcut`
    /// in the window crate).
    ///
    /// `enabled` is called **in the host**, with the state, each time an
    /// accelerator matches: bit *n* is the *n*-th entry in flattened order
    /// (the sections one after another). A disabled entry's accelerator
    /// falls through to `on_key`. A drawn `MenuBar` gets the same mask
    /// through its `enabled` field, written from the same function.
    ///
    /// **Installed by [`Program::host`]**, as `on_menu` is, so a hot swap's
    /// new session matches the new build's accelerators and the loader
    /// holds no table of the library's (rule 3).
    ///
    /// # Panics
    ///
    /// With more than [`MAX_ENTRIES`](fulgurite::menu::MAX_ENTRIES)
    /// (64) entries across all sections, naming the count: the enabled
    /// mask has one bit per entry.
    pub fn menu(mut self, sections: &'static [fulgurite::menu::MenuSection], enabled: MenuEnabled<A>) -> Self {
        let n: usize = sections.iter().map(|s| s.entries.len()).sum();
        assert!(
            n <= fulgurite::menu::MAX_ENTRIES,
            "a program's menu holds at most {} entries (one bit each of its MenuMask); this one has {n} across {} sections",
            fulgurite::menu::MAX_ENTRIES,
            sections.len()
        );
        self.menu = Some(ProgramMenu { sections, enabled });
        self
    }

    /// **The program's tray: its icon, tooltip and entries, and which are
    /// enabled** — M90/T90.6 (`docs/plan-desktop-integration.md`, "Model
    /// and state cross by data").
    ///
    /// Data, declared once ([`TraySpec`](crate::tray::TraySpec)). A chosen
    /// entry reaches [`Program::on_menu`] as its id, posted as
    /// [`Event::Menu`](fulgurite::Event::Menu), like every other menu
    /// activation; `enabled` is called **in the host**, with the state, so
    /// no `fn` of the application's reaches the window.
    ///
    /// **Installed by [`Program::host`]**, as `menu` and `on_menu` are, so
    /// a hot swap's new session carries the new build's spec, and the
    /// window, which reads it only as `Session::tray_model`, rebuilds its
    /// tray when the model's hash changed. **Whether a tray exists at all
    /// is the window's**, decided once from the static binary: a build
    /// that adds a tray needs a restart (`docs/plan-window-reload.md`
    /// §2.7). The window shows it with `fulgurite-winit`'s default-off
    /// `tray` feature, on Linux (M90/T90.7, `docs/plan-desktop-integration.md`):
    /// a StatusNotifierItem served by `ksni` over D-Bus, no GTK. Without the
    /// feature, or off Linux, the window says once on stderr that it shows
    /// none. `examples/tray` is a daemon whose only surface is its tray.
    ///
    /// # Panics
    ///
    /// With more than [`MAX_ENTRIES`](fulgurite::menu::MAX_ENTRIES)
    /// (64) entries, or an icon whose byte count is not `width × height ×
    /// 4`, naming the numbers.
    pub fn tray(mut self, spec: crate::tray::TraySpec<A>) -> Self {
        crate::tray::check(&spec);
        self.tray = Some(spec);
        self
    }

    pub fn size(mut self, width: u32, height: u32) -> Self {
        self.width = width;
        self.height = height;
        self
    }

    /// What every damaged region is cleared to before it is redrawn.
    ///
    /// **Opaque, whatever its alpha** (R-g-raster-12; `docs/seams-decision.md`
    /// §6): the software canvas blends straight sRGB over a destination
    /// whose alpha is always 255, and presents no alpha. A page with
    /// alpha would let the last frame through, so the canvas and the GPU
    /// renderer both clear with it at full strength. A translucent or
    /// layered window is not something a renderer here can produce.
    ///
    /// A constant: clears [`Program::page_by`]'s key.
    pub fn page(mut self, page: Color) -> Self {
        self.page = page;
        self.page_key = None;
        self
    }

    /// **A page that is a function of a key of the state** — M92/T92.94
    /// (R-g-close-26), as [`Program::palette_by`] is for the palette.
    ///
    /// `page(key(app))` is what the window clears to: every host this
    /// program builds asks the key at boot, after an `adopt`, `restore`
    /// or `reload`, and in every pump once `App::update` has run. A new
    /// answer owes the whole surface, so the frame a handler flipped
    /// `state.dark` in is cleared to the dark page everywhere no node
    /// paints. Give it the key the palette has:
    ///
    /// ```
    /// # use fulgurite::Color;
    /// # struct State { dark: bool }
    /// fn dark(s: &State) -> bool { s.dark }
    /// fn page(dark: bool) -> Color { if dark { Color(15, 23, 42, 255) } else { Color(255, 255, 255, 255) } }
    /// // application(boot).palette_by(dark, theme).page_by(dark, page)
    /// # assert_ne!(page(dark(&State { dark: true })), page(false));
    /// ```
    ///
    /// Until this existed the page was a constant the window read once,
    /// and a theme keyed on state changed every role and left the clear
    /// colour. [`Program::page`]'s value is what a host answers before
    /// the key is first asked, and what a driver that never asks the
    /// host ([`Host::page`]) clears with.
    pub fn page_by<K: PartialEq + Copy + 'static>(mut self, key: fn(&A) -> K, page: fn(K) -> Color) -> Self
    where
        A: 'static,
    {
        self.page_key = Some(Rc::new(move || Box::new(KeyedPage { key, page, last: None })));
        self
    }

    /// **The application's hook for the desktop's theme** — M92/T92.94
    /// (R-g-close-26).
    ///
    /// A window posts [`Event::Theme`](fulgurite::Event::Theme) when it
    /// opens, if the platform says which theme it has, and whenever that
    /// changes; the pump hands it here, with the state, and to no node.
    /// The hook records it, and a palette and a page keyed on that state
    /// follow in the same pump:
    ///
    /// ```
    /// # use fulgurite_shell::program::KeyOutcome;
    /// # #[derive(Default)] struct State { dark: bool }
    /// fn follow(s: &mut State, dark: bool) -> KeyOutcome {
    ///     s.dark = dark;
    ///     KeyOutcome::Handled
    /// }
    /// // application(boot).on_theme(follow).palette_by(dark, theme).page_by(dark, page)
    /// # let mut s = State::default();
    /// # assert!(matches!(follow(&mut s, true), KeyOutcome::Handled) && s.dark);
    /// ```
    ///
    /// Without it the event changes nothing, so a program that names its
    /// own theme keeps it. Installed by [`Program::host`], as `on_key`
    /// is; a headless host is told a theme by posting the event.
    pub fn on_theme(mut self, hook: ThemeHook<A>) -> Self {
        self.on_theme = Some(hook);
        self
    }

    /// **The application's hook for going back and forward** —
    /// M104/T104.20 (issue #23).
    ///
    /// A window posts [`Event::Navigate`](fulgurite::Event::Navigate) on
    /// the press of a mouse's back or forward button, or of the keyboard's
    /// browser keys; the pump hands it here, with the state and whether it
    /// is forward, and to no node. A program with a history steps it:
    ///
    /// ```
    /// # use fulgurite_shell::program::KeyOutcome;
    /// # #[derive(Default)] struct State { page: usize, pages: usize }
    /// fn step(s: &mut State, forward: bool) -> KeyOutcome {
    ///     match (forward, s.page) {
    ///         (false, 0) => KeyOutcome::Ignored,
    ///         (false, p) => { s.page = p - 1; KeyOutcome::Handled }
    ///         (true, p) if p + 1 < s.pages => { s.page = p + 1; KeyOutcome::Handled }
    ///         (true, _) => KeyOutcome::Ignored,
    ///     }
    /// }
    /// // application(boot).on_navigate(step)
    /// # let mut s = State { page: 1, pages: 3 };
    /// # assert!(matches!(step(&mut s, false), KeyOutcome::Handled) && s.page == 0);
    /// # assert!(matches!(step(&mut s, false), KeyOutcome::Ignored));
    /// ```
    ///
    /// Without it the event changes nothing. An open modal does not hold
    /// it back; the program knows whether its dialog is open. Alt+Left and
    /// Alt+Right are not turned into it: they reach [`Program::on_key`]
    /// from any focus (`fulgurite::Key::to_app`), so a program answering
    /// both calls one step function from each hook. Installed by
    /// [`Program::host`], as `on_key` is; a headless host is told by
    /// posting the event.
    pub fn on_navigate(mut self, hook: NavigateHook<A>) -> Self {
        self.on_navigate = Some(hook);
        self
    }

    /// **The application's hook for its window's size** — M104/T104.11
    /// (#16). Told the viewport the frame is laid out in — the logical
    /// width and height, the scale (the monitor's times
    /// [`Program::scale_factor`]'s zoom) and the scheme — before the first
    /// frame, and again at the start of the first pump after any of the
    /// three changes: a resize, a monitor change, or a zoom (which changes
    /// the logical size, since the window keeps its own). In that pump's
    /// state, so a page, a palette, a sheet or a zoom keyed on what it
    /// writes follows in the same frame.
    ///
    /// For decisions the layout cannot make itself, such as starting a
    /// new column of a menu only when the next section would run past the
    /// window's bottom:
    ///
    /// ```
    /// # use fulgurite_shell::program::KeyOutcome;
    /// # use fulgurite::style::Viewport;
    /// # #[derive(Default)] struct State { rows: u32 }
    /// fn fit(s: &mut State, v: Viewport) -> KeyOutcome {
    ///     s.rows = (v.height / 28.0) as u32;
    ///     KeyOutcome::Handled
    /// }
    /// // application(boot).on_resize(fit)
    /// # let mut s = State::default();
    /// # let v = Viewport { width: 300.0, height: 280.0, scale: 1.0, dark: false };
    /// # assert!(matches!(fit(&mut s, v), KeyOutcome::Handled) && s.rows == 10);
    /// ```
    ///
    /// Told once per change, not once per frame. A hook that sets a zoom
    /// from the size is told the size the new zoom gives in the same pump
    /// and is not asked again until something else changes. `Handled`
    /// marks the tree as a handled event does; `Quit` closes the window.
    pub fn on_resize(mut self, hook: ResizeHook<A>) -> Self {
        self.on_resize = Some(hook);
        self
    }

    /// **The application's hook for its lifecycle** — M92/T92.54
    /// (R-g-mob-9): suspended, resumed and low memory, as the window hears
    /// them from the platform ([`Lifecycle`]). Called **synchronously**, in
    /// the window's handler and not in a later frame: on Android a
    /// suspended process may be killed with no frame to come, so a hook
    /// that must save state saves it here.
    ///
    /// ```
    /// # use fulgurite_shell::program::{KeyOutcome, Lifecycle};
    /// # #[derive(Default)] struct State { away: bool }
    /// fn lifecycle(s: &mut State, l: Lifecycle) -> KeyOutcome {
    ///     s.away = l == Lifecycle::Suspended;
    ///     KeyOutcome::Handled
    /// }
    /// // application(boot).on_lifecycle(lifecycle)
    /// # let mut s = State::default();
    /// # assert!(matches!(lifecycle(&mut s, Lifecycle::Suspended), KeyOutcome::Handled) && s.away);
    /// ```
    ///
    /// Installed by [`Program::host`], as `on_key` is; a headless host is
    /// told one with [`Host::lifecycle`].
    pub fn on_lifecycle(mut self, hook: LifecycleHook<A>) -> Self {
        self.on_lifecycle = Some(hook);
        self
    }

    /// **The palettes this program answers to by name** — M62/T62.3: the
    /// names the agent's `app.setPalette { name }` accepts, and the
    /// palette each selects. [`Palette::NAMED`] (`light`, `dark`,
    /// `high-contrast`) until a program names its own, which is how a
    /// `.lss` `@theme` reaches the agent:
    ///
    /// ```text
    /// const THEMES: &[(&str, Palette)] = &[
    ///     ("light", include_lss_theme!("../app.lss", "light")),
    ///     ("dark", include_lss_theme!("../app.lss", "dark")),
    ///     ("ocean", include_lss_theme!("../app.lss", "ocean")),
    /// ];
    /// // application(boot).palettes(THEMES)
    /// ```
    ///
    /// A name is any string, so a `.lss` theme of the program's own name
    /// (`@theme ocean extends dark`) is selectable as it is
    /// (`tests/lss_theme.rs`).
    ///
    /// It changes which palette is in force only when something selects
    /// one: the program's own palette ([`Program::palette`],
    /// [`Program::palette_by`]) is unchanged by it.
    pub fn palettes(mut self, palettes: &'static [(&'static str, Palette)]) -> Self {
        self.palettes = palettes;
        self
    }

    /// **The page is the palette's `page` role** — M62/T62.3. The window
    /// clears with [`Program::page`] (or [`Program::page_by`]'s answer),
    /// which no palette moves, so a theme that sets `page` changed the
    /// role and not one cleared pixel. With this, the page is whatever the
    /// palette in force calls `page`, however it came to be in force — the
    /// program's palette, its key, or the agent's `app.setPalette` — and a
    /// palette whose page differs repaints the whole surface. It replaces
    /// [`Program::page_by`]'s key, which it would contradict.
    pub fn page_from_palette(mut self) -> Self {
        self.page_from_palette = true;
        self.page_key = None;
        self
    }

    /// The palette a stylesheet's roles and every widget's look resolve
    /// against, as a constant. Clears [`Program::palette_by`]'s key.
    pub fn palette(mut self, palette: Palette) -> Self {
        self.palette = palette;
        self.palette_key = None;
        self
    }

    /// **A palette that is a function of a key of the state** —
    /// M92/T92.32 (R-g-api-8), as [`Program::style_by`] is for the sheet.
    ///
    /// `palette(key(app))` is the program's palette: every host this
    /// program builds asks the key at boot, after an `adopt`, `restore`
    /// or `reload`, and **in every pump after `App::update`**, before the
    /// sheet's key and before layout. So a handler that flips
    /// `state.dark` re-themes the frame its click lands in: every
    /// role-named colour in the sheet, every widget default and every
    /// role-named fill stop follows, and nothing outside the application
    /// had to call [`Host::set_palette`].
    ///
    /// ```
    /// # use fulgurite::style::Palette;
    /// # struct State { dark: bool }
    /// fn dark(s: &State) -> bool { s.dark }
    /// fn theme(dark: bool) -> Palette { if dark { Palette::DARK } else { Palette::LIGHT } }
    /// // application(boot).palette_by(dark, theme)
    /// # assert_eq!(theme(dark(&State { dark: true })), Palette::DARK);
    /// ```
    ///
    /// - `key` should be cheap and coarse, as a sheet's: it is asked every
    ///   pump. A change re-cascades the sheet and marks the whole tree,
    ///   which is one cascade on an event a user makes.
    /// - **The key wins when it changes, and only then.** A palette set
    ///   from outside (`Host::set_palette`, the agent's `app.setPalette`)
    ///   stands until the key's value next changes.
    /// - **The page is not the palette's**: it is no role. Key it on the
    ///   same value with [`Program::page_by`] (M92/T92.94), or a dark
    ///   theme keeps the page [`Program::page`] named.
    pub fn palette_by<K: PartialEq + Copy + 'static>(mut self, key: fn(&A) -> K, palette: fn(K) -> Palette) -> Self
    where
        A: 'static,
    {
        self.palette_key = Some(Rc::new(move || Box::new(KeyedPalette { key, palette, last: None })));
        self
    }

    /// **The application's zoom, a function of the state** — M104/T104.9
    /// (issue #13), iced's `Application::scale_factor`.
    ///
    /// Every host this program builds lays out at the monitor's scale
    /// times `zoom(app)`, so a "text size" setting or Ctrl+= / Ctrl+- is a
    /// field of the state and a message that changes it, and a monitor
    /// change keeps it. The function is asked when the host is built (so a
    /// zoom the boot state restores is in force on the first frame), after
    /// every pump, and after an `adopt`, `restore` or `reload`; a change
    /// is drawn on the frame of the pump that made it, which is pumped
    /// twice for it (the second at the new scale, retention reset).
    ///
    /// - **The window keeps its size** (the owner's ruling, 2026-12-21):
    ///   content reflows into it, as a browser's zoom does.
    /// - A value that is not finite or not above zero reads as 1.0, and
    ///   the rest is clamped to 0.25–8 ([`crate::zoom_of`]).
    /// - Asked every pump, so it should be a field read.
    ///
    /// ```
    /// # struct State { zoom: f32 }
    /// fn zoom(s: &State) -> f32 { s.zoom }
    /// // application(boot).scale_factor(zoom)
    /// # assert_eq!(fulgurite_shell::zoom_of(zoom(&State { zoom: 20.0 })), 8.0);
    /// ```
    pub fn scale_factor(mut self, zoom: fn(&A) -> f32) -> Self {
        self.zoom = Some(zoom);
        self
    }

    /// **Where this program's deferred work runs** — M92/T92.32
    /// (R-g-trait-7): the [`Spawner`] every host built from this program
    /// installs, in place of the thread pool.
    ///
    /// `make` is called once per host — the window's, each
    /// [`Program::host`], a hot library's after a swap — with the caps
    /// that host would have given its own pool ([`Program::workers`], or
    /// the machine's). A program that already runs an executor hands its
    /// jobs to it here; a test hands them to
    /// [`Queued`](fulgurite::spawn::Queued) and decides when they run.
    ///
    /// ```
    /// use fulgurite::spawn::{Spawner, Threads};
    /// # fn make(w: fulgurite_shell::Workers) -> Box<dyn Spawner<u32>> {
    /// // application(boot).spawner(|w| Box::new(Threads::new(w.pool, w.long)))
    /// Box::new(Threads::new(w.pool, w.long))
    /// # }
    /// # let _ = make(fulgurite_shell::Workers { pool: 1, long: 0 });
    /// ```
    ///
    /// Until T92.32 the seam stopped at [`Host::set_spawner`]: a session
    /// booted from a program installed the pool unconditionally, and a
    /// headless host installed nothing and held its boot's jobs. With
    /// this set, a headless host runs them through the program's spawner
    /// too. A boxed trait object and not a type parameter: the host
    /// already holds its spawner erased, so a parameter would name a type
    /// nothing downstream could use.
    pub fn spawner(mut self, make: impl Fn(crate::Workers) -> Box<dyn Spawner<A::Msg>> + 'static) -> Self {
        self.spawner = Some(Rc::new(make));
        self
    }

    /// **The fill table** — M82/T82.3 (`docs/plan-paint-vocabulary.md`):
    /// a node whose `Style::background_fill` is `n` paints entry `n - 1`
    /// as a gradient under its background. Role-named stops
    /// ([`Fill::role`](fulgurite::style::Fill::role)) resolve against
    /// the palette and follow `Host::set_palette`.
    ///
    /// Consumed on the host side, by [`Program::host`] through
    /// [`Host::set_fills`], so every headless frame paints it and a hot
    /// swap re-asks the new build's table; never through the window's
    /// once-read `Config`.
    pub fn fills(mut self, table: &'static [fulgurite::style::Fill]) -> Self {
        self.fills = table;
        self.from_lss.1 = false;
        self
    }

    /// [`Program::fills`], **from the program's `.lss` file** —
    /// M102/T102.4. `compiled` is `include_lss_fills!`'s output for the file
    /// [`Program::style_lss`] names; a live window ([`Program::live_lss`])
    /// re-reads the table from that file whenever it re-reads the rules,
    /// and a file that does not lower keeps `compiled`.
    pub fn fills_lss(mut self, compiled: &'static [fulgurite::style::Fill]) -> Self {
        self.fills = compiled;
        self.from_lss.1 = true;
        self
    }

    /// **Rows a finger can hit** — M92/T92.56 (R-g-widgets-7): lay every
    /// row-metric widget out `density` times its desktop size, in every
    /// host this program builds, the window's and every headless one
    /// ([`Host::set_density`]). [`TOUCH_DENSITY`](fulgurite::cx::TOUCH_DENSITY)
    /// is a touch screen's; `1.0`, the default, is a desktop's.
    pub fn density(mut self, density: f32) -> Self {
        self.density = density;
        self
    }

    pub fn backend(mut self, prefer: Prefer) -> Self {
        self.backend = prefer;
        self
    }

    /// **How the GPU backend opens its device and configures each
    /// surface** — M92/T92.81 (R-g-gpu-5): [`GpuOptions`]. Read once, into
    /// the window's `Config`, like [`Program::backend`]; the loader's
    /// across a hot swap.
    pub fn gpu(mut self, options: GpuOptions) -> Self {
        self.gpu = options;
        self
    }

    /// **The window's image store** — window-side, read **once**: `run`
    /// moves it into the window's config and hands it to each backend it
    /// makes (taken back on suspend, M47/T47.7). A renderer consults it
    /// *after* the frame's store, `App::images`, which a session hands over
    /// on every present (M84/T84.6, `crate::image::ImageChain`), so an id
    /// both hold draws the application's pixels.
    ///
    /// Because it is read once, a hot build's edits to it never reach the
    /// running window — it is the loader's. Pixels that must follow a swap,
    /// or change while the program runs, belong in the application's store.
    pub fn images(mut self, images: impl fulgurite::ImageSource + 'static) -> Self {
        self.images = Some(Box::new(images));
        self
    }

    /// **Build this program's window backend yourself** — M83/T83.2
    /// (`docs/plan-gpu-extension.md`, "The factory").
    ///
    /// `factory` is called with the window's
    /// [`BackendTarget`](crate::backend::BackendTarget) — raw handles,
    /// physical size, the session's face and `accept_cpu` — **before** the
    /// built-in choice, on every `resumed` (once per window, and again
    /// after a suspend), in a build with or without the window crate's
    /// `gpu`. `None` falls through to the GPU-then-software choice, so the
    /// software fallback stands.
    ///
    /// Where each setting is consumed:
    ///
    /// | setting | read | across a hot swap |
    /// |---|---|---|
    /// | [`Program::backend`] | once, into the window's `Config` | the loader's |
    /// | [`Program::images`] | once; handed to each backend, taken back on suspend | the loader's |
    /// | `backend_with` | once, into `Config`; called per `resumed` | the loader's; **a hot library's is ignored** |
    ///
    /// - **`Prefer::Software` skips it** — from [`Program::backend`] or
    ///   from `FULGURITE_BACKEND=software` — so the escape hatch for a driver
    ///   bug works however the application was written.
    /// - **Not reloadable.** The loader reads the static binary's program
    ///   once and a swap never re-reads the window's `Config`, so the
    ///   closure is loader code and never a pointer into a dylib. Changing
    ///   it needs a restart.
    /// - A backend it returns is a forwarding wrapper as often as not, so
    ///   every `Backend` method that acts on what it holds is required.
    ///
    /// Behind the shell's `session`, as the `backend` module is.
    #[cfg(feature = "session")]
    pub fn backend_with(
        mut self,
        factory: impl FnMut(&crate::backend::BackendTarget) -> Option<Box<dyn crate::backend::Backend>> + 'static,
    ) -> Self {
        self.backend_with = Some(Box::new(factory));
        self
    }

    /// **Draw this program's windows with your own renderer** —
    /// M92/T92.46 (R-g-trait-12).
    ///
    /// `factory` answers a [`Raster`](crate::backend::Raster): a
    /// [`Renderer`](fulgurite::Renderer) that draws into memory it owns.
    /// The window crate presents it through its `Software` backend, which
    /// hands it every frame as a [`Scene`](fulgurite::Scene) — the damage
    /// since it last drew, the page, the session's image store before
    /// [`Program::images`], and the text painter of the session's fonts —
    /// and copies the rows the buffer it is about to show lacks to the
    /// screen (M92/T92.66), so the renderer keeps its pixels. So a
    /// renderer written against the core's trait gets a window, partial
    /// redraw, images and text without implementing
    /// [`Backend`](crate::backend::Backend), which is the surface half and
    /// stays the window crate's.
    ///
    /// Asked where [`Program::backend_with`]'s factory is and under its
    /// rules: on every `resumed`, after that factory and before the
    /// built-in choice; `None` falls through; `Prefer::Software` skips it;
    /// window-side and not reloadable. A window crate built without its
    /// `software` feature has no surface to present one through, says so
    /// once on stderr, and falls through.
    ///
    /// Behind the shell's `session`, as the `backend` module is.
    #[cfg(feature = "session")]
    pub fn renderer_with(
        mut self,
        factory: impl FnMut(&crate::backend::BackendTarget) -> Option<Box<dyn crate::backend::Raster>> + 'static,
    ) -> Self {
        self.renderer_with = Some(Box::new(factory));
        self
    }

    /// **The program's custom shaders** — M83/T83.4
    /// (`docs/plan-gpu-extension.md`, "Shaders are data, delivered to the
    /// backend"). Entry `n` is `ShaderId(n)` in a `Cmd::Shader` bracket;
    /// the table is fixed for a build, as an image id is.
    ///
    /// Consumed on the host side, like [`Program::fills`]:
    ///
    /// | setting | side | read | across a hot swap |
    /// |---|---|---|---|
    /// | `shaders` | host | [`Program::host`], every build, through [`Host::set_shaders`] | re-asked through `Session::shaders` and re-sent to the backend |
    ///
    /// The window hands the table to every backend it makes and again
    /// after every successful swap (`Backend::set_shaders`); **no borrow
    /// of it survives that call** — a backend copies what it keeps
    /// ([`crate::shader`]). Behind the shell's `shader` feature.
    #[cfg(feature = "shader")]
    pub fn shaders(mut self, table: &'static [crate::shader::ShaderDesc]) -> Self {
        self.shaders = table;
        self
    }

    /// The address a window built with the `agent` feature serves its
    /// endpoint on **when a run asks for it**: only `FULGURITE_AGENT_ADDR`
    /// opens one, and its value `default` names this address; any other
    /// value is the address itself (M92/T92.95, R-g-robust-2). A run
    /// without the variable has no endpoint, so a shipped binary opens no
    /// port because this was called. The window reads the variable, alone
    /// (M48/T48.11); an application does not.
    pub fn agent(mut self, addr: impl Into<String>) -> Self {
        // take: a builder's setting, before any frame
        self.agent = Some(addr.into());
        self
    }

    /// **How many threads this program's deferred work may use** —
    /// M92/T92.36: at most `pool` workers for jobs, and at most `long`
    /// threads alive at once for subscriptions, which run until they are
    /// stopped and so never share a worker.
    ///
    /// Unset, the window sizes the pool for the machine
    /// ([`Workers::for_machine`](crate::Workers::for_machine)): 2 to 4
    /// workers, and twice the application's subscription capacity. Both
    /// were constants in the core until T92.36, so a kiosk with one
    /// timer could not ask for a single worker and an application with
    /// forty feeds could not have forty threads. No thread starts until
    /// a job needs one, whatever the caps.
    ///
    /// The window's own spawner reads this, and a spawner of the
    /// program's own is handed it ([`Program::spawner`]). Without one, a
    /// headless [`Program::host`] installs none, and its test installs
    /// whichever it wants (`Host::set_spawner`; `Host::pool` builds this
    /// one).
    pub fn workers(mut self, pool: usize, long: usize) -> Self {
        self.workers = Some(crate::Workers { pool, long });
        self
    }

    /// **How many input events may queue between two frames** —
    /// M92/T92.99 (R-g-close-20). Every host this program builds, the
    /// window's included, holds a queue of `capacity` events
    /// (`Host::set_input_capacity`). Unset, it is [`Host::INPUT_QUEUE`],
    /// 64, which was a constant of the shell until T92.99.
    ///
    /// A frame drains the queue, moves merge into one slot and a release
    /// evicts a move to find room, so 64 holds what a person produces.
    /// Raise it for input that arrives in bursts no frame separates; what
    /// does not fit is refused and counted (`Host::dropped_inputs`, the
    /// agent's `app.diagnostics`).
    pub fn input_queue(mut self, capacity: usize) -> Self {
        self.input_queue = Some(capacity);
        self
    }

    /// **Send the window's diagnostics to `hook`** instead of stderr —
    /// M92/T92.68 (R-g-desk-13). One line each, without a trailing
    /// newline, prefixed `fulgurite: ` as stderr shows them. The window
    /// crate's own lines go here, its backends' (a dropped present, the
    /// GPU's path-mask line, `BackendTarget::diagnostic`) and its tray's
    /// included; and so do the shell's window-time lines, a live `.lss`
    /// that does not read and a font source with no face (M98/T98.34,
    /// R-m-platform-3 and R-m-close-8; `tests/window_diagnostics.rs`). A
    /// live `.lss` takes the hook set before `Program::live_lss`, which
    /// the window calls after the program is built.
    /// `tools/source-index/tests/diagnostic_lines.rs` holds both crates to
    /// it: no print to stdout or stderr outside the default hook,
    /// measurement tools and tests.
    pub fn on_diagnostic(mut self, hook: fn(&str)) -> Self {
        self.diagnostic = hook;
        self
    }

    /// Whether a screen reader can see this window — M54/T54.2
    /// (`docs/plan-a11y-platform.md` §2.2). On by default wherever the
    /// window crate has `a11y`; `false` builds no adapter.
    pub fn accessible(mut self, on: bool) -> Self {
        self.accessible = on;
        self
    }

    /// **How this program's text is laid out and painted** — M81/T81.4
    /// (`docs/plan-shaped-paint.md`). `Shaping::Complex` (the shell's
    /// `shaping` feature) shapes every run that needs it — right-to-left
    /// order, joining, marks — in the measure, the agent's audit **and the
    /// paint**; `Basic`, the default, is fontdue's left-to-right layout.
    ///
    /// A window setting, so it lives here (M32's rule): it is the mode of
    /// the program's font source ([`Program::font_source`]), which whoever
    /// drives the session reads through `Session::font_source` **before
    /// its first backend is built** and again after every swap, and
    /// `FULGURITE_SHOT` and a session's `Offscreen::for_session` render
    /// with the stack built from it — so the frame a window draws, the box
    /// its host measured and every headless render agree.
    /// Chosen per program, not per widget: per-widget shaping is reopened
    /// by K81a, not built (`docs/plan-shaped-paint.md`, "Not in M81").
    #[cfg(feature = "session")]
    pub fn shaping(mut self, shaping: crate::fonts::Shaping) -> Self {
        self.shaping = shaping;
        self
    }

    /// **Which faces this program's text is measured and drawn with** —
    /// M92/T92.10 (`docs/seams-decision.md` §4): a face the application
    /// ships, a brand face, a subset, or the system's with other fallback
    /// faces. Without it, the system's
    /// ([`FontSource::system`](crate::fonts::FontSource::system)).
    ///
    /// ```
    /// use fulgurite_shell::fonts::{FaceRef, FontSource};
    /// # fn face() -> &'static [u8] { &[] }
    /// // `application(boot).fonts(source)`: the window, its session's
    /// // measurer, the agent's audit and every headless frame use it.
    /// let source = FontSource::listed(FaceRef::from_static(face()), None);
    /// # let _ = source;
    /// ```
    ///
    /// **Data, not code**: files by path or faces by bytes. A program that
    /// needs discovery of its own runs it in `main` or in boot and names
    /// what it found.
    ///
    /// | setting | side | read | across a swap |
    /// |---|---|---|---|
    /// | `Program::fonts`, `Program::shaping` | session | `Session::font_source`, by whoever drives the session, before its first frame | re-asked of the new build's session; an equal source keeps the stack, and nothing is parsed |
    ///
    /// The source's own `shaping` is replaced by [`Program::shaping`]'s
    /// when the session answers, so the mode has one setter.
    #[cfg(feature = "session")]
    pub fn fonts(mut self, source: crate::fonts::FontSource) -> Self {
        self.fonts = source;
        self
    }

    /// **Build the window's fonts object yourself** — M92/T92.26
    /// (R-g-gpu-11): `lender` is handed the program's source
    /// ([`Program::font_source`]) wherever the window lends a session its
    /// fonts (`fonts::lend_with`): at launch, for every window it opens and
    /// after a hot swap. What it answers is what the session measures with
    /// and what the backend draws with, through its painter; `None` is the
    /// block stand-in.
    ///
    /// The window crate's `fonts` feature is the shell's fontdue stack,
    /// which a program without a lender gets. **A window built without it
    /// links no font library**, and a lender over a face of its own (a
    /// baked face, a platform's text API) is then how it draws text at all
    /// (`fixtures/baked-window`).
    ///
    /// | setting | side | read | across a swap |
    /// |---|---|---|---|
    /// | `fonts_with` | window | once, into `Config`; called per lend | the loader's; a hot library's is ignored |
    #[cfg(feature = "session")]
    pub fn fonts_with(
        mut self,
        lender: impl FnMut(&crate::fonts::FontSource) -> Option<std::sync::Arc<dyn crate::fonts::Fonts>> + 'static,
    ) -> Self {
        self.fonts_with = Some(Box::new(lender));
        self
    }

    /// The program's font source, in its mode: what its session answers
    /// [`Session::font_source`](crate::session::Session::font_source) with,
    /// and what a headless frame of [`Program::host`] is built from
    /// (`text::FontStack::shared`).
    #[cfg(feature = "session")]
    pub fn font_source(&self) -> crate::fonts::FontSource {
        self.fonts.clone().with_shaping(self.shaping)
    }

    /// **The program's other windows** — M89/T89.3
    /// (`docs/plan-windows.md`, "A window program is a table the program
    /// carries"). `table(n)` answers the program window `n` runs, for
    /// `n` from 1; [`Request::OpenWindow`](fulgurite::request::Request::OpenWindow)
    /// names `n`, and the window opens it.
    ///
    /// **An ordinary `fn` the program holds, and data everywhere else**:
    /// a job, a request and the loader hold only the index, never this
    /// pointer, and the window calls only the table of the program it was
    /// started with — loader code, never swapped — for each entry's window
    /// settings. In a hot window the entry's *session* comes from the
    /// build loaded, through `export_program!`'s indexed `fulgurite_boot`
    /// (M89/T89.7), once one has been swapped in. Only the primary
    /// program's agent address and accessibility setting apply: an entry
    /// that sets an address is ignored, with one line on stderr.
    #[cfg(feature = "session")]
    pub fn windows(mut self, table: WindowTable) -> Self {
        self.windows = Some(table);
        self
    }

    /// Program window `index` of [`Program::windows`]' table, booted from
    /// nothing yet — `None` for an index the table has no entry for, for a
    /// program with no table, and for 0, which is this program itself and
    /// not a table entry.
    #[cfg(feature = "session")]
    pub fn window_program(&self, index: u16) -> Option<Box<dyn OpenProgram>> {
        if index == 0 {
            return None;
        }
        self.windows.and_then(|table| table(index))
    }

    /// The table [`Program::windows`] set, if any — what a window keeps to
    /// answer `Request::OpenWindow` (M89/T89.3).
    #[cfg(feature = "session")]
    pub fn window_table(&self) -> Option<WindowTable> {
        self.windows
    }

    /// Whether this program is a daemon ([`daemon`], M89/T89.6): the
    /// window crate runs its session windowless, as key 0, and opens no
    /// window for it.
    pub fn is_daemon(&self) -> bool {
        self.windowless
    }

    /// Whether the program declares a tray ([`Program::tray`]) — M90/T90.7.
    /// The window reads it once, from the static binary's program, because
    /// whether a tray exists is not reloadable (`docs/plan-window-reload.md`
    /// §2.7); what the tray shows is the session's.
    pub fn has_tray(&self) -> bool {
        self.tray.is_some()
    }

    /// The application's source directory as the compiler spelled it
    /// (`examples/x`, relative to where cargo ran; `.` for a package at
    /// its own workspace root, M91/T91.39) — M36 finds panic frames under
    /// it, and M37's window rebuilds the crate there.
    pub fn source_root(&self) -> Option<&'static str> {
        self.source_root
    }

    /// The window title for this state.
    pub fn title_of(&self, app: &A) -> Cow<'static, str> {
        self.title.title(app)
    }

    /// **The host a window drives, and the host every headless frame is
    /// rendered from** — the same function, so a `--shot` compares the
    /// frame the window draws (`docs/plan-program.md` rule 2).
    ///
    /// Boots the application, sets the palette, the fill table and the
    /// shader table (M83/T83.4), installs the sheet and
    /// keeps its source so [`Host::adopt`] can re-ask it, and keeps the
    /// boot so `Host::reload` can rebuild through it (M49/T49.4). Jobs the boot
    /// returned are held until a spawner is installed
    /// ([`Host::set_spawner`]): at the end of this function when the
    /// program has one of its own ([`Program::spawner`], M92/T92.32), and
    /// otherwise by whoever drives the host, because a headless host has
    /// none and a session installs the pool after this returns.
    ///
    /// **Generic over its own retention and strategy**, whatever the
    /// program's are: those are what the *window* runs, and a headless
    /// frame or a test may pick either.
    pub fn host<S: Retention, J: Invalidation>(&self) -> Host<A, S, J> {
        let (mut host, own) = self.host_unspawned();
        if let Some(spawner) = own {
            host.set_spawner(spawner);
        }
        host
    }

    /// [`Program::host`] **without installing the program's spawner** —
    /// M99/T99.15 (R-n-reload-1): the host and the spawner the program
    /// made ([`Program::spawner`]), or `None` when it has none. The boot's
    /// jobs stay held ([`Host::hold_until_spawner`]) until whoever holds the
    /// host installs one.
    ///
    /// For a **swap** boot (`session::hot::boot` with saved state), which
    /// must start nothing until every session of the swap has booted:
    /// `Session::start_carried` installs the spawner. `host` installed it
    /// here, and `Host::set_spawner` spawns the held jobs at once, so a
    /// swap a later session refused had already run them.
    pub(crate) fn host_unspawned<S: Retention, J: Invalidation>(
        &self,
    ) -> (Host<A, S, J>, Option<OwnSpawner<A>>) {
        let (app, jobs) = (self.boot)();
        let mut host = Host::new(app, self.width, self.height);
        host.set_boot(Rc::clone(&self.boot));
        host.set_palettes(self.palettes);
        host.set_page_from_palette(self.page_from_palette);
        host.set_palette(self.palette);
        host.set_density(self.density);
        // Before the sheet, which is cascaded under the palette in force.
        if let Some(make) = &self.palette_key {
            host.set_palette_key(make());
        }
        // Before the media blocks and the sheet, which query the scale
        // (M104/T104.9).
        if let Some(zoom) = self.zoom {
            host.set_zoom_key(zoom);
        }
        host.set_fills(self.fills);
        if let Some(source) = &self.fills_source {
            host.set_fills_source(Rc::clone(source));
        }
        if let Some(workers) = self.workers {
            host.set_workers(workers);
        }
        if let Some(capacity) = self.input_queue {
            host.set_input_capacity(capacity);
        }
        #[cfg(feature = "shader")]
        host.set_shaders(self.shaders);
        // The media blocks before the sheet, which is composed with them.
        if let Some(media) = &self.media {
            host.set_media_source(Rc::clone(media));
        }
        if let Some(sheet) = &self.sheet {
            host.set_sheet_source(Rc::clone(sheet));
        }
        if let Some(make) = &self.sheet_key {
            host.set_sheet_key(make());
        }
        if let Some(hook) = self.on_key {
            host.set_on_key(hook);
        }
        if let Some(hook) = self.on_menu {
            host.set_on_menu(hook);
        }
        if let Some(hook) = self.on_resize {
            host.set_on_resize(hook);
        }
        if let Some(hook) = self.on_theme {
            host.set_on_theme(hook);
        }
        if let Some(hook) = self.on_navigate {
            host.set_on_navigate(hook);
        }
        if let Some(hook) = self.on_lifecycle {
            host.set_on_lifecycle(hook);
        }
        if let Some(make) = &self.page_key {
            host.set_page_key(make());
        }
        if let Some(menu) = self.menu {
            host.set_menu(menu);
        }
        if let Some(spec) = self.tray {
            host.set_tray(spec);
        }
        if let Some(root) = self.source_root {
            host.set_source_root(root);
        }
        for job in jobs {
            host.hold_until_spawner(job);
        }
        // Made last and installed by the caller, so the boot's jobs are the
        // first thing it is given.
        let own = self.spawner.as_ref().map(|make| make(host.workers()));
        (host, own)
    }
}

/// **What a window program's window looks like** — M89/T89.3: its size
/// in logical pixels, the page cleared behind its damage, the renderer it
/// prefers and the images its backend is handed. Read by the window from
/// the **loader's** table, never a hot library's, because an
/// `ImageSource` from a library would be library code held across a swap
/// (`docs/plan-windows.md`, hot reload).
///
/// `agent` is the entry's own address, kept only so the window can say
/// it ignored it: **one agent port**, the primary program's (M15, T89.3
/// gate 5).
#[cfg(feature = "session")]
// bound: a value, made once per window opened
pub struct WindowSpec {
    pub width: u32,
    pub height: u32,
    pub page: Color,
    pub backend: Prefer,
    pub images: Option<Box<dyn fulgurite::ImageSource>>,
    pub agent: Option<String>,
}

/// **A program a window can be opened on** — M89/T89.3
/// (`docs/plan-windows.md`). Object-safe, so a window table is a list of
/// boxes of different application types.
///
/// - [`spec`](Self::spec) takes the window's settings out (the images
///   are moved, so it is asked once);
/// - [`session`](Self::session) boots the program into a session the
///   window drives. `recover` is the window's panic policy
///   (`fulgurite-winit`'s `Policy`), as a value, because the trait
///   object cannot carry its type parameter. `lss` is the window's
///   [`crate::lss::Reader`] when it reads `.lss` sheets live, so a second
///   window follows its file as the first does (M91/T91.43); `None`
///   leaves the compiled sheet and names no reader.
///
/// **Cost, recorded rather than hidden**: `session(recover)` instantiates
/// both `Local<_, Recovering>` and `Local<_, Crashing>` for each entry, so
/// a release build without `reload` that declares window programs links
/// M36's recovery code (`docs/results-windows.md`, T89.3).
///
/// - `hot` (the `reload` feature, M89/T89.7) boots it as a
///   hot library's session: recovery on, a saver installed, and `saved`
///   restored onto it — what `export_program!`'s `fulgurite_boot(n, ..)`
///   calls in the build that is loaded, and what a hot window opens a
///   table entry through **before its first swap**, so the window's
///   `#[reload(keep)]` state is carried by that swap (second review A17;
///   `session` installs no saver, and `Session::save` without one is
///   empty).
#[cfg(feature = "session")]
pub trait OpenProgram {
    fn spec(&mut self) -> WindowSpec;
    fn session(self: Box<Self>, recover: bool, lss: Option<crate::lss::Reader>) -> Box<dyn crate::session::Session>;
    #[cfg(feature = "reload")]
    fn hot(self: Box<Self>, saved: Option<&[u8]>) -> Box<dyn crate::session::Session>;
}

/// **What an application must be to be a window program** — M89/T89.7:
/// [`App`] and, with the `reload` feature, `Reloadable`, because
/// [`OpenProgram::hot`] saves and restores it across a swap. The
/// precedent is `fulgurite-winit`'s `impl Run for Program` under `hot`.
/// A blanket impl, so it is never written by hand: a table entry whose
/// application derives `Reloadable` (which expands to nothing without the
/// core's `reload`) is one in every build.
#[cfg(feature = "reload")]
pub trait WindowApp: App + fulgurite::reload::Reloadable {}
#[cfg(feature = "reload")]
impl<T: App + fulgurite::reload::Reloadable> WindowApp for T {}
/// [`App`] alone without the `reload` feature (see the `reload` build's
/// definition).
#[cfg(not(feature = "reload"))]
pub trait WindowApp: App {}
#[cfg(not(feature = "reload"))]
impl<T: App> WindowApp for T {}

#[cfg(feature = "session")]
impl<A: WindowApp + 'static, I: Invalidation + 'static, R: Retention + 'static> OpenProgram for Program<A, I, R> {
    fn spec(&mut self) -> WindowSpec {
        WindowSpec {
            width: self.width,
            height: self.height,
            page: self.page,
            backend: self.backend,
            images: self.images.take(),
            // take: once, when the window opens; the address moves to the window
            agent: self.agent.take(),
        }
    }

    fn session(self: Box<Self>, recover: bool, lss: Option<crate::lss::Reader>) -> Box<dyn crate::session::Session> {
        use crate::session::{Crashing, Local, Recovering};
        // M91/T91.43 (R-shell-session-3): live as the primary window's
        // program is, when the window says so.
        let program = match lss {
            Some(read) => (*self).live_lss_with(read),
            None => *self,
        };
        if recover {
            Box::new(Local::from_program(program, Recovering))
        } else {
            Box::new(Local::from_program(program, Crashing))
        }
    }

    #[cfg(feature = "reload")]
    fn hot(self: Box<Self>, saved: Option<&[u8]>) -> Box<dyn crate::session::Session> {
        crate::session::hot::boot(*self, saved)
    }
}

/// **A program's window table** — M89/T89.3: `table(n)` is the program
/// window `n` (from 1) runs, or `None`. Set with [`Program::windows`].
#[cfg(feature = "session")]
pub type WindowTable = fn(u16) -> Option<Box<dyn OpenProgram>>;

/// **The default for [`Program::on_diagnostic`]**: the line on stderr, as
/// the window always printed it.
pub fn stderr_diagnostic(line: &str) {
    // stderr: the default hook itself.
    eprintln!("{line}");
}

#[cfg(test)]
mod tests {
    use super::source_root_of;

    /// **M91/T91.39 (R-shell-session-2).** The compiler spells the caller's
    /// file relative to where cargo ran rustc: the workspace root. A
    /// package that *is* its workspace's root (`cargo new myapp`) is spelled
    /// `src/main.rs`, with no `/src/` in it. Every program in this
    /// repository lives in a subdirectory, so nothing tested that case.
    #[test]
    fn source_root_of_every_spelling() {
        let cases = [
            ("fixtures/panic-app/src/main.rs", Some("fixtures/panic-app")),
            ("examples/showcase/src/bin/x.rs", Some("examples/showcase")),
            ("/home/me/app/src/main.rs", Some("/home/me/app")),
            ("src/main.rs", Some(".")),
            ("src/bin/tool.rs", Some(".")),
            ("build.rs", None),
        ];
        for (file, want) in cases {
            let got = source_root_of(file);
            println!("{file:?} -> {got:?} (want {want:?})");
            assert_eq!(got, want, "the source root of {file:?}");
        }
    }
}
