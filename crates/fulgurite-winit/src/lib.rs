//! A window for a `fulgurite` application — `docs/plan-desktop.md`
//! T14.0.
//!
//! Until M14 this code lived in `examples/counter-window`, ~480 lines of
//! it, tangled with an agent socket and a profiler. A second application
//! copied it or reimplemented it, and two of the comments it carries
//! record bugs that took a debugging session each.
//!
//! # Three levels, because applications differ
//!
//! - [`run`] — a window in one call. Everything below the seam is the
//!   framework's; the application supplies a tree and a background.
//! - [`Backend`] and [`translate`] — the two halves, for an application
//!   that owns its own event loop because it has something else in it.
//!   The tally owned one until M60 (`docs/plan-tally-slim.md`), for its
//!   keys and its sign sheet; `Program::on_key` and `Program::style_by`
//!   are those two now.
//!
//! A screen reader sees a window built with the `a11y` feature, through
//! the platform adapter in `a11y` — [`run`] and every `Program` attach
//! it, and an application with its own loop calls the same module
//! (M54/T54.2). Default-off, by measurement
//! (`docs/results-a11y-platform.md`).
//! - Neither: `fulgurite-shell` still has no window dependency, and
//!   `Host` still runs headless. That is what keeps `cargo test`
//!   free of a windowing system.
//!
//! The claim `fulgurite-shell` stopped on for three milestones was
//! that a front end adds exactly two things: window events into
//! `Host::post`, and pixels put on the screen. This crate is that claim,
//! factored — [`translate`] is the first half and [`Backend`] is the
//! second.
//!
//! # Two backends, chosen at run time
//!
//! Until T15.12 the second half was written directly against softbuffer,
//! and "pixels put on the screen" meant `Canvas::pixels` blitted into a
//! surface buffer. It is now [`Backend`]: `Software` (feature `software`,
//! on by default) is that same path, and `gpu::GpuBackend` (feature
//! `gpu`) is `fulgurite-wgpu`.
//!
//! **The choice is at run time and it falls back, in a build that has
//! something to fall back to.** A machine with no
//! driver, a container with no `/dev/dri`, a remote session, or a
//! `FULGURITE_BACKEND=software` in the environment all still get a window;
//! the one difference is which line [`Backend::name`] prints. A machine
//! whose only adapter is a CPU rasteriser (Mesa's llvmpipe) counts as one
//! with no driver under `Prefer::Auto`, since M51/T51.2. See [`Prefer`]
//! and `docs/results-gpu.md` §6.
//!
//! **A build without `software` has no fallback** (M92/T92.22). It links
//! no softbuffer, and a window whose GPU does not start is not opened:
//! [`run`] and [`Run::run`] return [`RunError::NoBackend`], and the caller
//! decides what a person is told.
//!
//! # What is linked is the manifest's choice
//!
//! Which display server a window can open on, and which graphics API the
//! GPU backend can use, are cargo features of this crate (M92/T92.20,
//! T92.21): `x11` and `wayland` with their `-dlopen` forms,
//! `wayland-csd-adwaita`, `kms`, and `gpu-vulkan`, `gpu-gles`,
//! `gpu-metal` and `gpu-dx12` beside `gpu`, which is all four; and
//! `software`, the softbuffer presenter (T92.22). The default features
//! are `clipboard`, `fonts`, `software`, `x11`, `x11-dlopen`, `wayland`,
//! `wayland-dlopen` and `wayland-csd-adwaita`. The last is default since
//! the owner reversed D7 (2026-11-20), so a default window on GNOME's Wayland
//! session has a frame, and it links a second rasteriser and font stack
//! for that frame (`docs/results-desktop-integration.md`, "K90c: the
//! decorations return"); `scripts/check_default_features_doc.sh` holds
//! this sentence to the manifest (M95/T95.19). A Linux build with neither display
//! server is refused by the build script, by name. The manifest documents
//! each feature, and `docs/results-consumers.md` has what each set costs.
#![forbid(unsafe_code)]

use std::sync::Arc;
use std::time::Instant;

use fulgurite::event::App;
use fulgurite::pacing;
use fulgurite::Color;
use fulgurite_shell::Host;
use winit::application::ApplicationHandler;
use winit::event::WindowEvent;
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::window::{Window, WindowId};

/// **One diagnostic line, through the program's hook** — M92/T92.68
/// (R-g-desk-13): `Program::on_diagnostic`, carried on [`Config::diagnostic`].
/// The window printed every one of these straight to stderr.
macro_rules! say {
    ($hook:expr, $($fmt:tt)*) => {
        ($hook)(&format!($($fmt)*))
    };
}

#[cfg(feature = "agent")]
pub mod agent;
#[cfg(feature = "a11y")]
pub mod a11y;
// M90/T90.7: the Linux tray, `ksni` over D-Bus (`docs/plan-desktop-integration.md`).
#[cfg(all(feature = "tray", target_os = "linux"))]
mod tray;

/// What reaches the event loop from somewhere other than the window.
///
/// **Unconditional since M28/T28.1.** It lived in `agent.rs` and existed
/// only under that feature, which meant a build without the agent had no
/// user-event channel at all: `EventLoop::new()` rather than
/// `with_user_event()`. Since the loop runs in `ControlFlow::Wait`, an
/// idle window slept until input arrived and **a completion posted from
/// a worker could not reach a frame** — the whole premise of M28.
///
/// The agent's request is now one variant among others rather than the
/// only reason a loop has a proxy.
pub enum UserEvent {
    /// One agent request, answered on the loop's own thread.
    #[cfg(feature = "agent")]
    Agent(agent::Rpc),
    /// Somebody off the frame thread has queued work and wants a frame —
    /// see [`ProxyWaker`].
    ///
    /// Carries only **the key of the window whose session queued it**
    /// (M89/T89.1, `docs/plan-windows.md`), so a worker wakes its own
    /// window and no other. The message itself already went through the
    /// inbox's channel; duplicating it here would put a second copy in
    /// flight and reintroduce the ordering question the inbox exists to
    /// answer.
    Wake(u32),
    /// The hot-reload builder started a build (M37/T37.2).
    #[cfg(feature = "hot")]
    Building,
    /// …and finished one, staged on the builder thread: the library is
    /// read, hashed and copied there, never on the loop (M94/T94.24,
    /// R-h-close-46).
    #[cfg(feature = "hot")]
    Built(fulgurite_reload::hot::Staged),
    /// A callback from the platform accessibility adapter (M54/T54.2): the
    /// first tree was asked for, or a screen reader acted on a node.
    #[cfg(feature = "a11y")]
    A11y(accesskit_winit::Event),
    /// **A tray entry was chosen** (M90/T90.7): its id, sent from `ksni`'s
    /// thread by the entry's callback, which holds the proxy and the id and
    /// nothing of the application's. The window posts it as
    /// `Event::Menu { id, from: MenuSource::Tray }` to the program's primary
    /// session on the loop's own thread (`docs/plan-desktop-integration.md`,
    /// "The Linux tray is D-Bus, not GTK"), where the host refuses an entry
    /// the tray's mask disables (M100/T100.7).
    #[cfg(all(feature = "tray", target_os = "linux"))]
    Menu(u32),
}

#[cfg(feature = "a11y")]
impl From<accesskit_winit::Event> for UserEvent {
    fn from(e: accesskit_winit::Event) -> Self {
        UserEvent::A11y(e)
    }
}

/// A [`Waker`](fulgurite::inbox::Waker) over the event loop's proxy —
/// M28/T28.1.
///
/// This is the only place winit and the core's deferred-work seam meet.
/// The core cannot name winit, and winit cannot name the application's
/// message type, so the trait carries no payload: it says *wake up*, and
/// the queue the worker already wrote to says what happened.
///
/// **Keyed** since M89/T89.1: it wakes the window with key `key`
/// ([`UserEvent::Wake`] carries it), so a worker started by one window's
/// session asks that window for a frame.
pub struct ProxyWaker {
    proxy: winit::event_loop::EventLoopProxy<UserEvent>,
    key: u32,
}

impl ProxyWaker {
    /// Wrap a proxy for the window with key `key` (1 is the primary;
    /// `windows::PRIMARY`). `EventLoop::create_proxy` is the only source.
    pub fn new(proxy: winit::event_loop::EventLoopProxy<UserEvent>, key: u32) -> Self {
        ProxyWaker { proxy, key }
    }
}

impl fulgurite::inbox::Waker for ProxyWaker {
    /// **A closed loop is not an error here.** A worker outliving its
    /// window is ordinary — the user closed it while a download was in
    /// flight — and `send_event` answers that with `Err`. Dropping the
    /// request is the correct response: there is no loop to wake and no
    /// frame anyone will see.
    fn wake(&self) {
        let _ = self.proxy.send_event(UserEvent::Wake(self.key));
    }
}
pub mod backend;
pub mod clipboard;
pub mod dialog;
pub mod cursor;
#[cfg(feature = "gpu-core")]
pub mod gpu;

pub mod surface;
pub mod windows;
pub mod translate;
pub mod keys;
pub mod panic_screen;
pub mod hooks;
pub mod ime;

pub use backend::{
    Backend, BackendFactory, BackendTarget, Frame, GpuApis, GpuMemory, GpuOptions, GpuPower, GpuPresent, Prefer, Raster,
    RasterFactory, ShaderTable, WindowHandles,
};
#[cfg(feature = "software")]
pub use backend::Software;
#[cfg(feature = "shader")]
pub use backend::ShaderDesc;
pub use clipboard::Clipboard;
pub use dialog::Dialogs;
#[cfg(feature = "gpu-core")]
pub use gpu::GpuBackend;
pub use windows::WindowSlot;
pub use surface::{canvas, sync_size};
#[cfg(feature = "software")]
pub use surface::Surface;
pub use translate::{Cursor, Translated};

use hooks::forced_scale;

/// The scale a window lays out at: `hooks::forced_scale` if set, else the
/// monitor's.
fn scale_of(window: &Window) -> f32 {
    forced_scale().unwrap_or(window.scale_factor() as f32)
}

/// **The surface's size, to the backend and to the session — each told
/// on its own** (M91, R-close-1, `docs/results-review-26ff183.md` §8).
///
/// The session was told only when the backend's `resize` answered that
/// the size changed. A backend is built at the window's `inner_size`, so
/// on the first frame it answers `false`, and the session kept the size
/// its `Host` was built with: the program's *logical* size, read as
/// physical pixels. At scale 1 the two agree. At scale 2, with no window
/// manager resizing the window afterwards (Xephyr, and any server that
/// maps a window at the size it asked for), the host laid out at half the
/// window, its list culled to the top-left quarter, and a demo switch
/// left the old demo's ink below that edge on screen. `Host::resize` is
/// a compare when nothing changed, so asking it every frame costs that
/// compare. The window's frame sequence runs through here, which is what
/// `a_window_opened_at_a_scale_lays_out_at_its_surface` drives.
fn fit_to_surface(backend: &mut dyn Backend, session: &mut dyn Session, w: u32, h: u32) {
    backend.resize(w, h);
    session.resize(w, h);
}

/// **The edges of a `width × height` surface the platform covers** —
/// M92/T92.53 (R-g-mob-5): `content` is the part it leaves the window,
/// `[left, top, right, bottom]` in physical pixels, and the answer is the
/// rest, as `Session::set_insets` takes it. An empty or inverted
/// `content` is no insets: Android reports an all-zero rect until its
/// first layout pass has run.
pub fn insets_from(content: [i32; 4], width: u32, height: u32) -> [u32; 4] {
    let [l, t, r, b] = content;
    if r <= l || b <= t {
        return [0; 4];
    }
    let (w, h) = (width as i64, height as i64);
    let clamp = |v: i64| v.clamp(0, u32::MAX as i64) as u32;
    [clamp(l as i64), clamp(t as i64), clamp(w - r as i64), clamp(h - b as i64)]
}

/// The insets `window`'s platform reports — M92/T92.53. On Android,
/// winit's `content_rect` (winit 0.30 has no safe-area call, and drops the
/// change notification, so the window asks at open and before each frame);
/// nothing covers a desktop window's surface.
#[cfg(target_os = "android")]
fn platform_insets(window: &Window) -> [u32; 4] {
    use winit::platform::android::WindowExtAndroid;
    let r = window.content_rect();
    let size = window.inner_size();
    insets_from([r.left, r.top, r.right, r.bottom], size.width, size.height)
}
/// See the Android definition.
#[cfg(not(target_os = "android"))]
fn platform_insets(_window: &Window) -> [u32; 4] {
    [0; 4]
}

/// The backend half of `resumed`: make a backend and hand it the images —
/// extracted verbatim by M47/T47.0 so a unit test can drive it with a
/// fake backend (R15-F6) — and the program's shaders (M83/T83.4).
///
/// Taken, not cloned: `ImageSource` is a trait object and the renderer
/// is where the pixels are wanted. The shader table is the opposite: the
/// session's, borrowed for the one `Backend::set_shaders` call, so **every**
/// backend made here is handed it, the second resume's as much as the
/// first's.
///
/// **A refusal is said through the window's diagnostics hook**, one line
/// per refused shader, and the count is answered (M99/T99.18,
/// R-n-reload-5): a hot window's `app.reloads` reports it. It never raises
/// the bar, which is a reload's: there is no build to blame at an install.
/// The answer was discarded here and the backend printed to stderr, which
/// a program's own hook never saw.
fn resume_backend(
    images: &mut Option<Box<dyn fulgurite::ImageSource>>,
    shaders: ShaderTable<'_>,
    diagnostic: fn(&str),
    make: impl FnOnce() -> Box<dyn Backend>,
) -> (Box<dyn Backend>, usize) {
    let mut backend = make();
    if let Some(images) = images.take() {
        backend.set_images(images);
    }
    let refused = backend.set_shaders(shaders);
    for line in &refused {
        say!(diagnostic, "{line}");
    }
    (backend, refused.len())
}

/// One refresh of the monitor `window` is on — what [`pacing::next`]
/// paces a moving frame by. When the platform does not say (winit's
/// Android back end never does, nor Xephyr), 60 Hz on every backend:
/// [`pacing::interval`] (M92/T92.56, R-g-mob-11; R-g-close-66).
fn display_interval(window: &Window) -> std::time::Duration {
    let rate = window
        .current_monitor()
        .and_then(|m| m.refresh_rate_millihertz())
        .filter(|&mhz| mhz > 0)
        .map(|mhz| std::time::Duration::from_micros(1_000_000_000 / mhz as u64));
    pacing::interval(rate)
}

/// The backend half of `suspended`: take the images back, then drop the
/// backend — M47/T47.7 (R15-F6). What [`resume_backend`] took out of
/// `images`, this puts back, so the next resume hands it on again.
fn suspend_backend(images: &mut Option<Box<dyn fulgurite::ImageSource>>, mut backend: Box<dyn Backend>) {
    if let Some(i) = backend.take_images() {
        *images = Some(i);
    }
    drop(backend);
}

/// Open a window on the best backend available, falling back to the
/// software canvas — or `None`, in a build without the `software` feature
/// whose other constructors made nothing (M92/T92.22). `open_window`
/// turns that into [`RunError::NoBackend`].
///
/// **The fallback is the design, not a safety net.** The GPU renderer
/// is a separate crate so that nothing pays for it unasked, and it is
/// chosen at *runtime* so that nothing breaks when it is not there. A
/// machine with no driver, a container with no `/dev/dri`, a remote
/// session, an `FULGURITE_BACKEND=software` in the environment: all of them
/// get a window, and the one difference is which line
/// [`Backend::name`] prints.
///
/// **A machine whose only adapter is a CPU rasteriser is one with no
/// GPU**, under [`Prefer::Auto`] (M51/T51.2, R9-F6). Where Mesa is
/// installed and no driver works, wgpu finds llvmpipe, and until M51
/// `Auto` took it; the software canvas is faster there. [`Prefer::Gpu`]
/// still takes it, because the person asked. [`choose_backend`] is the
/// decision.
///
/// **A program's own factory is asked first** (`Program::backend_with`,
/// M83/T83.2; then `Program::renderer_with`, M92/T92.46, whose renderer
/// `Software` presents), **in both `cfg` branches**: without the `gpu` feature the
/// GPU constructor answers `None` (and says why when the GPU was asked
/// for), so a factory still runs in a build with no GPU code at all.
///
/// **The GPU shares one context between windows** (M89b/T89.10): `share`
/// is [`Win`]'s `Weak` to it, upgraded for a second window's surface and
/// set by the first. A program's own factory is not given it: a factory
/// backend makes its own device (M83/T83.2), once per window and per
/// resume.
///
/// Every constructor is handed the same [`BackendTarget`], which
/// `resumed_impl` builds from the window once (M83/T83.1); the GPU's is
/// told `accept_cpu` by [`choose_backend`].
fn pick_backend(
    target: &BackendTarget,
    prefer: Prefer,
    custom: Option<&mut BackendFactory>,
    raster: Option<&mut RasterFactory>,
    share: &mut GpuShare,
    say: fn(&str),
) -> Option<Box<dyn Backend>> {
    // A program's backend, then its renderer behind the software surface
    // (M92/T92.46). Both are the program's own, so both stand where
    // `choose_backend` asks for `custom`.
    let custom = |_accept_cpu: bool| {
        custom.and_then(|f| f(target)).or_else(|| {
            let made = raster.and_then(|f| f(target))?;
            #[cfg(feature = "software")]
            {
                match Software::with_raster(target, made) {
                    Ok(s) => Some(Box::new(s) as Box<dyn Backend>),
                    Err(e) => {
                        say!(say, "fulgurite: the program's renderer is not used: {e}");
                        None
                    }
                }
            }
            #[cfg(not(feature = "software"))]
            {
                drop(made);
                say!(say, "fulgurite: the program's renderer is not used: this binary was built without the `software` feature, which is the surface it is presented through");
                None
            }
        })
    };
    #[cfg(feature = "gpu-core")]
    let gpu = |accept_cpu: bool| {
        let g = gpu::GpuBackend::shared(&BackendTarget { accept_cpu, ..target.clone() }, share)
            .map(|g| Box::new(g) as Box<dyn Backend>);
        if g.is_none() {
            if cfg!(feature = "software") {
                say!(say, "no usable GPU adapter — falling back to the software canvas");
            } else {
                say!(say, "no usable GPU adapter, and this binary was built without the `software` feature");
            }
        }
        g
    };
    #[cfg(not(feature = "gpu-core"))]
    let _ = share;
    #[cfg(not(feature = "gpu-core"))]
    let gpu = |accept_cpu: bool| {
        // `accept_cpu` is `prefer == Prefer::Gpu`: the GPU was asked for.
        if accept_cpu {
            say!(say, "gpu requested, but this binary was built without the `gpu` feature");
        }
        None
    };
    #[cfg(feature = "software")]
    let software = || match Software::new(target) {
        Ok(s) => Some(Box::new(s) as Box<dyn Backend>),
        // M92/T92.54 (R-g-desk-9): softbuffer refused the window, which
        // was a panic; now no backend, which `open_window` reports.
        Err(e) => {
            say!(say, "fulgurite: {e}");
            None
        }
    };
    #[cfg(not(feature = "software"))]
    let software = || None;
    choose_backend(prefer, custom, gpu, software)
}

/// **Why [`run`] ended without its windows closing** — M92/T92.22.
///
/// Returned by [`run`] and [`Run::run`] in every build, so a caller's
/// code does not change shape with a feature.
///
/// **The platform's refusals are errors too** (M92/T92.54, R-g-robust-3):
/// an event loop that cannot be built (no display), a window the platform
/// will not create and a software surface it will not give were
/// `expect`s, so `examples/minimal` with no display exited 101 with a
/// panic; it answers [`RunError::Platform`] now. Not `Copy` since then,
/// because the platform's reason is text.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum RunError {
    /// No backend could be made for a window, so it was not opened and
    /// the loop ended.
    ///
    /// Neither the program's own factory (`Program::backend_with`), the
    /// GPU, nor the software canvas made one: no adapter opened, the build
    /// has no GPU feature, or `prefer` was [`Prefer::Software`], which asks
    /// neither; and the build has no `software` feature, or softbuffer
    /// refused the window (said on stderr, M92/T92.54). `prefer` is what
    /// the window asked for after `FULGURITE_BACKEND` was read.
    NoBackend {
        /// What the window asked for.
        prefer: Prefer,
    },
    /// One of the test hooks ([`hooks::VARS`]) is set in the
    /// environment, and this binary was built without the `test-hooks`
    /// feature, so it would not be read — M92/T92.25. No window was
    /// opened. The window says so on stderr before it returns this.
    TestHook {
        /// The variable, the first of them found.
        name: &'static str,
    },
    /// **Android only**: the window was asked to run without the
    /// `AndroidApp` the activity handed `android_main` — M92/T92.50
    /// (R-g-mob-1). winit cannot build an event loop on Android without
    /// one, and panicked there before the first frame; the entry that
    /// takes it is `Run::run_android`, compiled for Android. No window was
    /// opened.
    NoActivity,
    /// **The platform refused** — M92/T92.54 (R-g-robust-3): `call` is
    /// what was asked of it (`event loop`, `window`, `run`), `reason` what
    /// winit said. With no display server this is the event loop.
    Platform {
        /// What the window asked the platform for.
        call: &'static str,
        /// What the platform answered.
        reason: String,
    },
    /// **The GPU device under a window was lost and nothing could take its
    /// place** — M92/T92.80 (R-g-gpu-2): the window moves every window on a
    /// lost device to the software canvas, and a build without the
    /// `software` feature has none. `backend` is the lost one's
    /// [`Backend::name`]; the loss itself is on stderr.
    DeviceLost {
        /// The backend whose device went.
        backend: String,
    },
}

impl std::fmt::Display for RunError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            RunError::NoBackend { prefer: Prefer::Software } => f.write_str(
                "no backend for the window: the software canvas was asked for, and this binary was built without \
                 the `software` feature",
            ),
            RunError::NoBackend { prefer } => write!(
                f,
                "no backend for the window ({prefer:?} was asked for): no GPU backend started, and this binary was \
                 built without the `software` feature, so there is nothing to fall back to"
            ),
            RunError::NoActivity => f.write_str(
                "no Android activity: on Android a window runs from `android_main`, through \
                 `Run::run_android` with the `AndroidApp` it was given",
            ),
            RunError::Platform { call, reason } => write!(f, "the platform refused the {call}: {reason}"),
            RunError::DeviceLost { backend } => write!(
                f,
                "the GPU device under the window was lost ({backend}), and this binary was built without the \
                 `software` feature, so there is nothing to move the window to"
            ),
            RunError::TestHook { name } => write!(
                f,
                "`{name}` is set, and this binary was built without the window crate's `test-hooks` feature, \
                 which is what reads it: not started, because a test hook that is set and ignored reads as a pass"
            ),
        }
    }
}

impl std::error::Error for RunError {}

/// What [`Win`] keeps to share one GPU context between its windows
/// (M89b/T89.10): a `Weak` to it with the `gpu` feature, nothing without.
#[cfg(feature = "gpu-core")]
type GpuShare = std::rc::Weak<fulgurite_wgpu::GpuContext>;
#[cfg(not(feature = "gpu-core"))]
type GpuShare = ();

/// Which backend `prefer` yields — [`pick_backend`]'s decision, with the
/// three constructors passed in so it can be tested without a window.
///
/// - **`custom` first** (`Program::backend_with`, M83/T83.2), called
///   with `accept_cpu` as the GPU would be; `Some` wins.
/// - **Then `gpu`**, called with **whether a CPU adapter is acceptable**,
///   which is `true` for [`Prefer::Gpu`] only (M51/T51.2, R9-F6): under
///   [`Prefer::Auto`] a machine whose only adapter is Mesa's llvmpipe
///   keeps the software canvas, which the review measured 3.3× faster at
///   1080p and 160 MB lighter (`docs/results-gpu.md` §6).
/// - **Then `software`**, which answers `Some` in a build with the
///   `software` feature and `None` in one without (M92/T92.22). Its
///   `None` is the function's: no backend.
///
/// Neither `custom` nor `gpu` is called for [`Prefer::Software`]: the
/// escape hatch skips a program's factory too. The constructors print
/// their own line on `None`, since only they know why.
#[doc(hidden)]
pub fn choose_backend<B>(
    prefer: Prefer,
    custom: impl FnOnce(bool) -> Option<B>,
    gpu: impl FnOnce(bool) -> Option<B>,
    software: impl FnOnce() -> Option<B>,
) -> Option<B> {
    if prefer != Prefer::Software {
        let accept_cpu = prefer == Prefer::Gpu;
        if let Some(c) = custom(accept_cpu) {
            return Some(c);
        }
        if let Some(g) = gpu(accept_cpu) {
            return Some(g);
        }
    }
    software()
}

/// How a window is set up. Everything has a default except the tree.
pub struct Config {
    pub title: &'static str,
    pub width: u32,
    pub height: u32,
    /// Cleared behind every damaged region before it is redrawn.
    pub page: Color,
    /// Which renderer to try for (T15.12). `Auto` is the GPU when this
    /// crate was built with the `gpu` feature and an adapter exists,
    /// and the software canvas otherwise.
    pub backend: Prefer,
    /// How the GPU backend opens its device and configures each surface
    /// (`Program::gpu`, M92/T92.81), handed to every backend in its
    /// [`BackendTarget`].
    pub gpu: GpuOptions,
    /// The palette the stylesheet's roles resolve against (M25/T25.11),
    /// set before the sheet is applied so the first frame is already in
    /// it. `Palette::LIGHT` by default; a running window swaps it with
    /// `app.setPalette` when the agent is compiled in.
    pub palette: fulgurite::style::Palette,
    /// Where `Cmd::Image` gets its pixels.
    ///
    /// Added 2026-09-13 for `examples/glasswall`, and for the same
    /// reason the stylesheet was: without it a turnkey window cannot draw
    /// an image *at all*. Both backends can — `Canvas::images` and
    /// `Gpu::set_images` have existed since M14 and T15.12 — and there
    /// was simply no way to reach either from `run`, so every windowed
    /// application was one with no photographs in it.
    ///
    /// **Held across suspend and resume** (M47/T47.7): moved into the
    /// primary window's [`WindowSlot`] when the loop starts (M89/T89.1),
    /// handed to each backend `resumed` makes, and taken back from it by
    /// `suspended` (`Backend::take_images`) before it is dropped. It was "taken once",
    /// and a second `resumed` got none (R15-F6). A `None` here is not an
    /// error: `ImageSource` already says a missing asset draws nothing.
    pub images: Option<Box<dyn fulgurite::ImageSource>>,
    /// A program's own backend constructor (`Program::backend_with`,
    /// M83/T83.2), **asked on every `resumed`** before the built-in
    /// choice; `None` there falls through to it. Moved here once by
    /// `run_program`; a hot swap never reads it, so a hot library's is
    /// ignored. Skipped under [`Prefer::Software`].
    pub backend_with: Option<BackendFactory>,
    /// A program's own renderer constructor (`Program::renderer_with`,
    /// M92/T92.46), asked after `backend_with` and before the built-in
    /// choice, under the same rules. What it answers is presented by
    /// `Software`, so a build without the `software` feature skips it.
    pub renderer_with: Option<RasterFactory>,
    /// A program's own fonts lender (`Program::fonts_with`, M92/T92.26),
    /// asked wherever a session is lent its fonts: at launch, per window
    /// and after a hot swap. `None`: the shell's fontdue stack under this
    /// crate's `fonts`, the block stand-in without it.
    pub fonts_with: Option<fulgurite_shell::fonts::FontLender>,
    /// Where to serve the agent endpoint, with `--features agent`.
    ///
    /// `Some("127.0.0.1:7654")` opens a JSON-RPC socket that drives this
    /// window: `input.click`, `input.type`, `ui.getTree`,
    /// `ui.screenshot` and the rest of the protocol
    /// `fulgurite-agent` has carried since M15. Until M23 there was
    /// no way to reach any of it from `run`, so steering a live window
    /// meant copying a socket into your own binary — see the
    /// `agent` module, which the feature compiles in.
    ///
    /// `None` is inert **with the feature on as well** (M48/T48.12): no
    /// socket, and no journal or audit on any frame — they ran on every
    /// frame of every agent build until then. Without the feature the
    /// field is inert and nothing of the agent is linked, which is what
    /// keeps a release build free of `observe`.
    ///
    /// **One JSON object per line, or the connection ends** (M39/T39.1):
    /// the endpoint is a local line protocol and refuses HTTP by framing,
    /// so a web page open in a browser on this machine cannot drive the
    /// window. It is not authenticated: any process running as the same
    /// user can connect (`docs/00-handoff-static-tree.md` §9).
    ///
    /// **Served only for a run that sets `FULGURITE_AGENT_ADDR`**
    /// (M92/T92.95, R-g-robust-2): this field is the program's default
    /// address, which the variable's value `default` selects; any other
    /// value is the address. Without the variable there is no endpoint,
    /// so a shipped binary built with `agent` opens no port, and one
    /// stderr line says how to serve it. The window reads the variable in
    /// one place (M48/T48.11).
    ///
    /// **Loopback only** (M39/T39.2): `127.0.0.1`, `[::1]` and `localhost`
    /// bind; `0.0.0.0` or any other non-loopback address is refused, with
    /// a line on stderr naming the override, `FULGURITE_AGENT_ALLOW_REMOTE=1`.
    /// The override binds it and warns that the endpoint has no
    /// authentication.
    pub agent: Option<String>,
    /// Whether to attach the platform accessibility adapter (M54/T54.2),
    /// with the `a11y` feature. From `Program::accessible`; `true` by
    /// default wherever the feature is on.
    pub accessible: bool,
    /// The program's window table (`Program::windows`, M89/T89.3): what
    /// a `Request::OpenWindow` opens. Moved here once by `run_program`
    /// from the static binary's program — loader code, never a hot
    /// library's.
    pub windows: Option<fulgurite_shell::program::WindowTable>,
    /// The program is a daemon (`daemon`, M89/T89.6): its session runs
    /// **windowless**, as key 0, and no window is opened for it. From
    /// `Program::is_daemon`.
    pub daemon: bool,
    /// The program declares a tray (`Program::tray`, M90/T90.7). From the
    /// static binary's program, read once: **whether a tray exists is not
    /// reloadable**, so a build that adds one needs a restart
    /// (`docs/plan-window-reload.md` §2.7). What the tray shows is the
    /// session's (`Session::tray_model`) and follows every swap. Shown with
    /// the `tray` feature, on Linux; without it the window says once on
    /// stderr that it shows none.
    pub tray: bool,
    /// Where the window's diagnostics go — M92/T92.68:
    /// `Program::on_diagnostic`, stderr by default.
    pub diagnostic: fn(&str),
}

impl Default for Config {
    fn default() -> Self {
        Config {
            title: "fulgurite",
            width: 640,
            height: 480,
            page: Color(255, 255, 255, 255),
            backend: Prefer::Auto,
            gpu: GpuOptions::DEFAULT,
            palette: fulgurite::style::Palette::LIGHT,
            images: None,
            backend_with: None,
            renderer_with: None,
            fonts_with: None,
            agent: None,
            accessible: cfg!(feature = "a11y"),
            windows: None,
            daemon: false,
            tray: false,
            diagnostic: fulgurite_shell::program::stderr_diagnostic,
        }
    }
}

/// The retention a window's host uses, and the invalidation strategy it
/// runs when the program does not choose one — defined by the shell since
/// M37 (`fulgurite_shell::session`), because a hot library builds the
/// same `Host` type and links no window system.
///
/// **The strategy is a type the application chooses** — M55/T55.4
/// (R12-F5). It was a build-time switch, this crate's `everything`
/// feature, which cargo unified across the whole build graph: one crate
/// turning the diagnostic on changed the type of every public `host`
/// field for every other, and plain `Host<A>` stopped compiling. Now a
/// program says `.invalidation::<Everything>()` and a `Local` names
/// `Local<A, P, Everything>`; [`DefaultInval`] (`Boundaries<256>`, since
/// M34/T34.2) otherwise. A [`WindowSlot`] holds its session as a
/// strategy-free `Box<dyn Session>` (M89/T89.1, `tests/inval_param.rs`). `Everything` remains **a diagnostic**: if a stale frame goes
/// away under it, you have found an invalidation defect.
pub use fulgurite_shell::session::{DefaultInval, DefaultRetain};
use fulgurite_shell::session::{Local, Session};
use fulgurite::invalidate::Invalidation;
use fulgurite::retain::Retention;

/// Whether this window catches panics in application code — M36
/// (`docs/plan-panic-recovery.md` rule 3, as amended by M52/T52.7): a
/// debug build does, a release build does with the `reload` feature, and
/// never where panics abort.
///
/// **A type, not a value** ([`fulgurite_shell::session::RecoverPolicy`]).
/// Until M52 this was a constant handed to a runtime field, so a
/// release window without `reload` linked every `recover::` function
/// though none could run; `just release-window-shape` counts 0 now.
///
/// Decided **here**, in the window crate, and handed to the session:
/// the workspace's dev profile builds the shell with `debug-assertions =
/// false`, so a `cfg(debug_assertions)` evaluated there was false in
/// every debug build.
#[cfg(all(panic = "unwind", any(debug_assertions, feature = "reload")))]
pub use fulgurite_shell::session::Recovering as Policy;
#[cfg(not(all(panic = "unwind", any(debug_assertions, feature = "reload"))))]
pub use fulgurite_shell::session::Crashing as Policy;

/// [`Policy`] as a value, for a window program's session — M89/T89.3.
/// `OpenProgram::session` is called through a trait object, which cannot
/// carry the policy's type, so it takes this and instantiates both.
const CATCHES_PANICS: bool = cfg!(all(panic = "unwind", any(debug_assertions, feature = "reload")));

/// **The `.lss` reader a second window's session is made live with** —
/// M91/T91.43 (R-shell-session-3): the primary's program goes live in
/// `run_program` under this same `cfg`, and a window opened from the
/// program's table must follow its file as the primary does. `None` in a
/// release build without `reload`, where nothing names the reader, so it
/// is not linked (kill rule K3, `fulgurite_shell::lss::Reader` says why it
/// is a pointer and not a flag).
#[cfg(any(debug_assertions, feature = "reload"))]
const LIVE_LSS: Option<fulgurite_shell::lss::Reader> = Some(fulgurite_shell::lss::READER);
/// See the `debug_assertions`/`reload` definition.
#[cfg(not(any(debug_assertions, feature = "reload")))]
const LIVE_LSS: Option<fulgurite_shell::lss::Reader> = None;

/// Open a window on an already-built application, with no stylesheet.
///
/// The lower-level door, kept for an application that is not described
/// by a [`Program`]. Since M32 it cannot be styled: a stylesheet comes
/// from a program's description, and a `Config` field that could style
/// one window while the headless host was styled by something else is
/// the two-path defect `docs/plan-program.md` removed.
///
/// `Ok` when the loop ended because its windows closed or the application
/// quit; [`RunError`] when a window could not be opened (M92/T92.22).
pub fn run<A: App + 'static>(app: A, config: Config) -> Result<(), RunError> {
    let mut host: Host<A, DefaultRetain, DefaultInval> = Host::new(app, config.width, config.height);
    host.set_palette(config.palette);
    let session = Local::from_host(host, config.title, config.page, Policy);
    start(Box::new(session), config, None, Platform::default())
}

/// **What a window needs from the platform that a [`Config`] cannot
/// carry** — M92/T92.50. On Android, the activity's `AndroidApp`, which
/// winit must be given before it builds an event loop there; empty
/// elsewhere. Private: `Run::run_android` is how an application hands it
/// over.
#[derive(Default)]
struct Platform {
    #[cfg(target_os = "android")]
    app: Option<android::AndroidApp>,
}

/// **Android** — M92/T92.50 (R-g-mob-1, `docs/mobile-decision.md`).
///
/// An application is a `cdylib` whose `android_main` receives the
/// activity and hands it to [`Run::run_android`]:
///
/// ```ignore
/// #[no_mangle]
/// fn android_main(app: fulgurite_winit::android::AndroidApp) {
///     use fulgurite_winit::Run;
///     let _ = program().run_android(app);
/// }
/// ```
///
/// Which activity winit is built for is the application's choice: this
/// crate's `android-native-activity` forwards winit's, and needs no Java;
/// `examples/mobile` is built with it and driven on an emulator by
/// `just mobile-drive`. [`Run::run`] on Android answers
/// [`RunError::NoActivity`] instead of a window.
#[cfg(target_os = "android")]
pub mod android {
    /// The activity winit's Android back end runs in, as `android_main`
    /// receives it.
    pub use winit::platform::android::activity::AndroidApp;
}

/// **What a window says once at start when its rasteriser is a debug
/// build** — M92/T92.25 (R-g-feat-5, R-g-deps-6). `None` when it is not.
///
/// Cargo's dev profile compiles `fulgurite-shell` unoptimised with debug
/// assertions on, and its inner loops are then tens of times slower
/// (`docs/results-frame-cost.md`, "A consumer's dev build"). The fix is
/// four lines in the application's own top-level manifest, which no
/// library can write for it, so the window names them where the author
/// will see them. `debug` is `fulgurite_shell::DEBUG_ASSERTIONS`.
fn dev_profile_hint(debug: bool) -> Option<&'static str> {
    debug.then_some(
        "fulgurite-shell is built with debug assertions on (Cargo's dev default), so every frame is \
         rasterised many times slower than it needs to be. Add to your top-level Cargo.toml: \
         [profile.dev.package.fulgurite-shell] opt-level = 3, debug-assertions = false; \
         [profile.dev.package.fontdue] opt-level = 3. The book's first page has the block.",
    )
}

/// Run a window around a session until it closes. `hot` is the
/// application crate's directory when the window rebuilds it (M37).
fn start(
    session: Box<dyn Session>,
    config: Config,
    hot: Option<std::path::PathBuf>,
    platform: Platform,
) -> Result<(), RunError> {
    let diag = config.diagnostic;
    // **A test hook this build cannot honour is refused, not ignored** —
    // M92/T92.25. Before the loop exists, so it needs no display.
    if let Some(name) = hooks::refused() {
        let refusal = RunError::TestHook { name };
        say!(diag, "fulgurite: {refusal}");
        return Err(refusal);
    }
    if let Some(hint) = dev_profile_hint(fulgurite_shell::DEBUG_ASSERTIONS) {
        say!(diag, "fulgurite: {hint}");
    }
    // **Always a user-event loop** — M28/T28.1.
    //
    // This was `with_user_event()` under the `agent` feature and
    // `EventLoop::new()` without it. The loop's type is fixed at
    // construction, so the two could not be chosen at runtime, and the
    // consequence was that an ordinary build had no way to be woken from
    // another thread at all. `ControlFlow::Wait` then means a completion
    // posted by a worker waits for the user to move the mouse.
    #[allow(unused_mut)] // mutated on Android only
    let mut builder = EventLoop::<UserEvent>::with_user_event();
    // **On Android the loop is built in the activity** — M92/T92.50
    // (R-g-mob-1). winit's builder `expect`s an `AndroidApp` there, and
    // without one this was a panic before the first frame.
    #[cfg(target_os = "android")]
    {
        use winit::platform::android::EventLoopBuilderExtAndroid;
        let Some(app) = platform.app else {
            say!(diag, "fulgurite: {}", RunError::NoActivity);
            return Err(RunError::NoActivity);
        };
        builder.with_android_app(app);
    }
    #[cfg(not(target_os = "android"))]
    let Platform {} = platform;
    // **Refused, not a panic** (M92/T92.54, R-g-robust-3): with no display
    // server this is where a window ends, and it exited 101.
    let event_loop = match builder.build() {
        Ok(l) => l,
        Err(e) => {
            let refusal = RunError::Platform { call: "event loop", reason: e.to_string() };
            say!(diag, "fulgurite: {refusal}");
            return Err(refusal);
        }
    };
    event_loop.set_control_flow(ControlFlow::Wait);
    #[cfg(feature = "agent")]
    let config = Config { agent: agent_address(config.agent.clone(), diag), ..config };
    #[cfg(feature = "agent")]
    if let Some(addr) = config.agent.clone() {
        let proxy = event_loop.create_proxy();
        std::thread::spawn(move || agent::serve(addr, proxy));
    }
    let mut win = Win::new(session, config);
    #[cfg(feature = "a11y")]
    if win.config.accessible {
        win.proxy = Some(event_loop.create_proxy());
    }
    // M48/T48.12: no endpoint, no journal.
    win.journal = cfg!(feature = "agent") && win.config.agent.is_some();
    // **Deferred work, wired up** — M28/T28.12. The waker is the
    // window's, because the window owns the loop — **keyed to its slot**
    // since M89/T89.1, so a wake reaches the window that asked; the
    // spawner is the session's own (`Local::from_host` installs
    // `Threads`), because a job runs the application's code, which is
    // wherever the session is.
    for slot in &mut win.slots {
        let waker: std::sync::Arc<dyn fulgurite::inbox::Waker> =
            std::sync::Arc::new(ProxyWaker::new(event_loop.create_proxy(), slot.key));
        slot.set_waker(waker);
    }
    // …and every window opened later gets its own (M89/T89.3).
    win.wake_proxy = Some(event_loop.create_proxy());
    #[cfg(feature = "hot")]
    if let Some(dir) = hot {
        match hot::crate_at(&dir) {
            Ok(krate) => {
                say!(diag, 
                    "fulgurite: hot reload of `{}` (features `{}`) into {}",
                    krate.name,
                    krate.features,
                    krate.target_dir.display()
                );
                let follow = hot::Follow::default();
                let build = hot::builder(krate, event_loop.create_proxy(), follow.clone());
                if !hot::watch(&dir, build.clone(), &follow) {
                    say!(diag, "fulgurite: could not watch {} — reload by restarting", dir.display());
                }
                // The first build starts at once: the static application
                // runs until it lands (§2.1), so there is no start-up wait.
                let _ = build.send(());
                win.hot = Some(hot::Hot {
                    reloader: fulgurite_reload::hot::Reloader::new(),
                    build,
                    metrics: win.slots[0].font.as_ref().map(|f| f.measurer(1.0)),
                    _watcher: follow,
                    refusals: hot::Refusals::default(),
                });
            }
            Err(e) => say!(diag, "fulgurite: no hot reload: {e}"),
        }
    }
    #[cfg(not(feature = "hot"))]
    let _ = hot;
    if let Err(e) = event_loop.run_app(&mut win) {
        win.failed.get_or_insert(RunError::Platform { call: "run", reason: e.to_string() });
    }
    #[cfg(feature = "agent")]
    let served = win.config.agent.is_some();
    #[cfg(not(feature = "agent"))]
    let served = false;
    ended(win.failed, served, std::time::Duration::from_secs(2)).0
}

/// **What `run` does once its loop has left**, and what it answers —
/// M102/T102.11 (R-g-close-76).
///
/// **The last replies reach the wire before the process can end**
/// (M92/T92.100, R-g-close-72): `app.quit` is answered and then the loop
/// leaves, and the reply is written by the connection's thread, so a
/// `main` that returned at once could end before it -- the client read a
/// closed connection from a process that exited 0. Bounded by `within`,
/// so a client that stops reading cannot hold the exit.
///
/// A function of its own so a test can hold a reply in flight and see
/// the wait (`tests::the_exit_waits_for_a_reply_in_flight`): only a live
/// script could tell before, and only when the race was lost. `run`
/// returns this function's answer, so skipping it is not a deleted line
/// but a rewritten return. The second value is the drain's: `None` for a
/// window that served no agent, else whether every reply was written.
fn ended(failed: Option<RunError>, served: bool, within: std::time::Duration) -> (Result<(), RunError>, Option<bool>) {
    #[cfg(feature = "agent")]
    let drained = served.then(|| fulgurite_agent::transport::drain(within));
    #[cfg(not(feature = "agent"))]
    let drained = {
        let _ = (served, within);
        None
    };
    (failed.map_or(Ok(()), Err), drained)
}

/// **Where the agent endpoint is served, if anywhere** — M48/T48.11
/// (R13-F10, `docs/plan-agent-truth.md` §2.5), read in this one place;
/// and since M92/T92.95 (R-g-robust-2) **only for a run that asks**.
///
/// `FULGURITE_AGENT_ADDR` is the switch, so a binary built with the
/// `agent` feature and shipped opens no port unless the environment of
/// that run names one:
///
/// - unset or empty: **no endpoint**, whatever the program names. A
///   program that named one (`Program::agent`) says so in one stderr
///   line, with how to serve it.
/// - [`AGENT_DEFAULT`] (`default`): the program's own address, the one
///   `Program::agent` names. A program that names none serves nothing and
///   says so.
/// - anything else: that address.
///
/// On Android, where a run has no environment, the package's own property
/// ([`agent_property`]) is read in the variable's place (M92/T92.50).
///
/// There is no build-profile gate, because the live gates drive release
/// binaries. Launchers read `FULGURITE_AGENT` and the client read
/// `FULGURITE_AGENT_ADDR` until M48, so `FULGURITE_AGENT_ADDR=… showcase`
/// bound one port while the client dialled another. `FULGURITE_AGENT` is
/// honoured as the same switch, with a deprecation line on stderr.
#[cfg(feature = "agent")]
fn agent_address(program: Option<String>, diag: fn(&str)) -> Option<String> {
    let asked = std::env::var("FULGURITE_AGENT_ADDR").ok().filter(|a| !a.is_empty()).or_else(|| {
        let a = std::env::var("FULGURITE_AGENT").ok().filter(|a| !a.is_empty())?;
        say!(diag, 
            "fulgurite: FULGURITE_AGENT is deprecated and will stop working next release -- \
             set FULGURITE_AGENT_ADDR={a} instead"
        );
        Some(a)
    });
    #[cfg(target_os = "android")]
    let asked = asked.or_else(android_agent_property);
    let (addr, note) = agent_choice(asked.as_deref(), program.as_deref());
    if let Some(note) = note {
        say!(diag, "{note}");
    }
    addr
}

/// **The switch on Android, where a run has no environment** —
/// M92/T92.50. An APK is started by the system, so nothing can set
/// `FULGURITE_AGENT_ADDR` for it; the same values are read from a system
/// property **named for this package** ([`agent_property`]), which `adb
/// shell setprop` sets (a `debug.` property needs no root and does not
/// survive a reboot). Read only when the variable is unset, and the same
/// rule applies: unset or empty, no endpoint.
///
/// **Keyed on the package, not one name for the device** (R-g-close-56):
/// a single `debug.fulgurite.agent` turned the unauthenticated endpoint on
/// for every fulgurite application on the device and every launch until
/// someone cleared it, and any installed application can reach a loopback
/// port. The package is the process's own name, `/proc/self/cmdline`'s
/// first field, which is what Android names an application's process.
#[cfg(all(feature = "agent", target_os = "android"))]
fn android_agent_property() -> Option<String> {
    let cmdline = std::fs::read("/proc/self/cmdline").ok()?;
    let package = cmdline.split(|&b| b == 0).next().and_then(|p| std::str::from_utf8(p).ok())?;
    let name = agent_property(package)?;
    let out = std::process::Command::new("/system/bin/getprop").arg(&name).output().ok()?;
    let v = String::from_utf8(out.stdout).ok()?.trim().to_string();
    (!v.is_empty()).then_some(v)
}

/// The prefix of the Android system property the window reads when
/// `FULGURITE_AGENT_ADDR` is unset — M92/T92.50; the package's name
/// follows it ([`agent_property`]).
#[cfg(feature = "agent")]
pub const AGENT_PROPERTY: &str = "debug.fulgurite.agent.";

/// **The property that switches the endpoint on for `package`** —
/// M92/T92.50 (R-g-close-56): [`AGENT_PROPERTY`] followed by the package's
/// name, `debug.fulgurite.agent.dev.fulgurite.mobile` for
/// `examples/mobile`. `None` for a name that is empty or holds a character
/// a property name may not, so no process can name another's property by
/// its own name.
#[cfg(feature = "agent")]
pub fn agent_property(package: &str) -> Option<String> {
    let ok = !package.is_empty()
        && package.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'-' | b':'));
    ok.then(|| format!("{AGENT_PROPERTY}{package}"))
}

/// **Whether this run lets the agent read the system clipboard** —
/// M92/T92.95 (R-g-robust-1): `FULGURITE_AGENT_CLIPBOARD=1`. Off, `app.copy`
/// answers whether the copy reached the clipboard (`matches`) and not the
/// clipboard's text, and an application's `ClipboardRead` is refused
/// (`Refusal::Unsupported`) on every path while the endpoint is served
/// ([`Win::clipboard_reads`]). A drive that pastes, or checks the text a
/// copy left, sets it.
#[cfg(feature = "agent")]
fn agent_reads_clipboard() -> bool {
    std::env::var("FULGURITE_AGENT_CLIPBOARD").is_ok_and(|v| v == "1")
}

/// The value of `FULGURITE_AGENT_ADDR` that serves on the program's own
/// address (`Program::agent`) — M92/T92.95.
#[cfg(feature = "agent")]
pub const AGENT_DEFAULT: &str = "default";

/// [`agent_address`]'s rule with the environment read: `asked` is the
/// variable's value, `program` the program's address. Answers the address
/// to serve on, and the line to print, if any.
#[cfg(feature = "agent")]
fn agent_choice(asked: Option<&str>, program: Option<&str>) -> (Option<String>, Option<String>) {
    match (asked, program) {
        (None, None) => (None, None),
        (None, Some(p)) => (
            None,
            Some(format!(
                "agent: not served -- this program names {p}, and an endpoint opens only for a run \
                 that sets FULGURITE_AGENT_ADDR (`{AGENT_DEFAULT}` serves {p}; an address serves that)"
            )),
        ),
        (Some(a), Some(p)) if a == AGENT_DEFAULT => (Some(p.to_string()), None),
        (Some(a), None) if a == AGENT_DEFAULT => (
            None,
            Some(format!(
                "agent: not served -- FULGURITE_AGENT_ADDR={AGENT_DEFAULT}, and this program names no \
                 address (Program::agent); set an address instead"
            )),
        ),
        (Some(a), _) => (Some(a.to_string()), None),
    }
}

/// **A time from a frame's start, on this loop's clock**: what only a
/// window host can do with [`fulgurite::pacing`]'s durations
/// (M92/T92.35).
///
/// **An instant, not a remainder** (M47/T47.1). A session's deadline is
/// what its timers said after the frame ticked them by the time since
/// the previous frame's start, so it is measured from *this* frame's
/// start, and the instant is fixed there. Until T47.1 the loop re-armed
/// `now + ms` on every wake, so each wake that produced no frame pushed
/// the deadline later.
///
/// **Checked** (R7-F10): [`pacing::deadline`] already refuses a period
/// no `Duration` holds, and one no `Instant` can hold waits without a
/// time, as no deadline does.
fn at(from: Instant, d: Option<std::time::Duration>) -> Option<Instant> {
    d.and_then(|d| from.checked_add(d))
}

/// What the loop waits on for `at`: until then, or until input.
fn flow_for(at: Option<Instant>) -> ControlFlow {
    at.map_or(ControlFlow::Wait, ControlFlow::WaitUntil)
}

/// The turnkey handler behind [`run`] — **not generic over the
/// application** since M37: everything it asks of one goes through
/// [`Session`], which is what lets the same handler drive an application
/// linked into the binary and one living in a hot library.
///
/// **Shared state plus a `Vec<WindowSlot>`** since M89/T89.1
/// (`docs/plan-windows.md`; the `windows` module doc is the rationale):
/// what each window owns is in its [`WindowSlot`], and what the process
/// has one of is here.
struct Win {
    /// Every open window; `slots[0]` is the primary, key
    /// [`windows::PRIMARY`]. Found by `WindowId` or by key with a linear
    /// scan (the `windows` module doc).
    slots: Vec<WindowSlot>,
    /// The primary program's window settings. Its `images` were moved
    /// into the primary slot by [`Win::new`].
    config: Config,
    clipboard: Clipboard,
    /// **The GPU context every window's backend shares** — M89b/T89.10
    /// (`docs/plan-windows.md`, "M89b: one wgpu device, a surface per
    /// window"). A `Weak`, so the context lives exactly as long as some
    /// window's backend does: `pick_backend` adds a surface to it while one
    /// is alive and makes a new one when none is — the first window, and
    /// the first after a suspend dropped them all.
    gpu_share: GpuShare,
    /// **A window that could not be opened** — M92/T92.22: the first
    /// `open_window` whose `pick_backend` made nothing. The loop exits at
    /// once and `start` returns it.
    failed: Option<RunError>,
    /// The windows were taken away by a `suspended` and not yet given
    /// back (M92/T92.54): the next `resumed` tells the sessions so.
    suspended: bool,
    /// **A GPU device was lost under this process** — M92/T92.80: every
    /// window opened after it, a resume's included, takes the software
    /// canvas ([`Win::move_off_lost_device`]).
    gpu_lost: bool,
    /// **A test hook, debug builds only** — M47/T47.7. With
    /// `FULGURITE_TEST_RESUME=<ms>` set, the loop runs its own `suspended`
    /// and `resumed` once, `<ms>` after it starts, so a live drive can
    /// compare the window before and after a lifecycle round trip on a
    /// desktop, where the platform never sends one.
    #[cfg(debug_assertions)]
    test_resume: Option<Instant>,
    /// The reload state, when the window rebuilds its application (M37).
    #[cfg(feature = "hot")]
    hot: Option<hot::Hot>,
    /// Whether an endpoint was configured — M48/T48.12 (R14-F8). The
    /// journal and the audit run only then: an agent build with no
    /// address paid for both on every frame, for answers nothing could
    /// ask for.
    journal: bool,
    /// The loop runs on X11, the one back end whose expose a frame of our
    /// own can swallow (M92/T92.67, R-g-desk-10): set at `resumed`.
    x11: bool,
    /// `app.quit` was answered: leave the loop at the next
    /// `about_to_wait`, which has it in hand (M48/T48.13).
    quit: bool,
    /// Frames drawn and frames journaled, for `FULGURITE_FRAME_REPORT`.
    frames: (u64, u64),
    /// The key the next window opened gets (M89/T89.3): from 2, never
    /// reused in a process (`windows` module doc).
    next_key: u32,
    /// `Request::Post`s delivered, and dropped for want of an open target
    /// (M89/T89.4) — `app.windows`' `posts`.
    #[cfg_attr(not(feature = "agent"), allow(dead_code))]
    posts: (u64, u64),
    /// **A windowless frame is due** (M89/T89.6): the windowless session's
    /// deadline passed, its waker fired, an answer or a post was routed into
    /// it, or an agent call addressed it. `about_to_wait` takes the step
    /// ([`Win::step_windowless`]); one still due after it wakes the loop at
    /// once rather than waiting.
    windowless_due: bool,
    /// The windowless session's `KeyOutcome::Quit` was noted on stderr
    /// once (second review A21): `wants_quit` stays true, and the line is
    /// one line.
    quit_noted: bool,
    /// The screen the agent presents the windowless session's frames to and
    /// reads them back from (M89/T89.6, G23): a 1×1 offscreen canvas, made
    /// on the first request that needs one.
    #[cfg(feature = "agent")]
    windowless_screen: Option<fulgurite_shell::session::Offscreen>,
    /// The proxy each window's keyed [`ProxyWaker`] is built over —
    /// installed by `start`, so a window opened later wakes itself.
    wake_proxy: Option<winit::event_loop::EventLoopProxy<UserEvent>>,
    /// The proxy the accessibility adapters report through (M54/T54.2).
    #[cfg(feature = "a11y")]
    proxy: Option<winit::event_loop::EventLoopProxy<UserEvent>>,
    /// **The tray** (M90/T90.7), started at the first `resumed` when the
    /// program declares one (`Config::tray`); `None` before that, and in a
    /// program without one.
    #[cfg(all(feature = "tray", target_os = "linux"))]
    tray: Option<tray::Tray>,
    /// `FULGURITE_FRAME_REPORT=N`: after N frames, print how many were
    /// journaled and exit 0 ([`hooks::frame_report`]; a test hook, so
    /// `None` in a build without `test-hooks`).
    report_after: Option<u64>,
}

impl Win {
    fn new(session: Box<dyn Session>, mut config: Config) -> Self {
        // The primary's images are its slot's (M89/T89.1): each backend
        // that slot's `resumed` makes is handed them, and its `suspended`
        // takes them back.
        let images = config.images.take();
        // **A daemon's session is windowless** (M89/T89.6): key 0, which
        // opens no window; its table's windows take keys from 1.
        let first = if config.daemon { windows::WINDOWLESS } else { windows::PRIMARY };
        let mut primary = WindowSlot::new(first, session, images, config.fonts_with.as_mut(), config.diagnostic);
        primary.spec = (config.width, config.height, config.page, config.backend);
        Win {
            slots: vec![primary],
            config,
            clipboard: Clipboard::new(),
            gpu_share: GpuShare::default(),
            failed: None,
            suspended: false,
            gpu_lost: false,
            #[cfg(debug_assertions)]
            test_resume: std::env::var("FULGURITE_TEST_RESUME")
                .ok()
                .and_then(|v| v.parse::<u64>().ok())
                .map(|ms| Instant::now() + std::time::Duration::from_millis(ms)),
            #[cfg(feature = "hot")]
            hot: None,
            journal: false,
            x11: false,
            quit: false,
            frames: (0, 0),
            next_key: first + 1,
            posts: (0, 0),
            // **A daemon's first frame is asked for here**, as a window's
            // is by `open_window`: nothing else starts it — no deadline is
            // armed before a frame computes one — so without an agent call
            // to kick it a daemon would never tick (found by running
            // `examples/daemon` with no endpoint).
            windowless_due: first == windows::WINDOWLESS,
            quit_noted: false,
            #[cfg(feature = "agent")]
            windowless_screen: None,
            wake_proxy: None,
            report_after: hooks::frame_report(),
            #[cfg(feature = "a11y")]
            proxy: None,
            #[cfg(all(feature = "tray", target_os = "linux"))]
            tray: None,
        }
    }

    /// The slot whose winit window is `id` — a linear scan (the `windows`
    /// module doc). `None` for a window already closed.
    fn slot_of(&self, id: WindowId) -> Option<usize> {
        self.slots.iter().position(|s| s.window.as_ref().is_some_and(|w| w.id() == id))
    }

    /// The slot with key `key`. `None` for a closed window's key, and for
    /// key 0 while there is no windowless session (T89.6).
    fn slot_keyed(&self, key: u32) -> Option<usize> {
        self.slots.iter().position(|s| s.key == key)
    }

    /// Ctrl+C, Ctrl+X and Ctrl+V (Cmd on macOS) — T14.5 — in slot `i`.
    ///
    /// Handled here rather than in a widget because the *clipboard* is
    /// the platform's; what the widget owns is the selection and the
    /// typing, and both of those are session calls. Returns whether the
    /// keystroke was acted on as a clipboard shortcut, so the caller
    /// knows not to route it on. The routing is `keys::clipboard_shortcut`,
    /// a function a test can call (M90/T90.5): nothing to act on, or a
    /// paste the focused node did not take, routes the key on.
    fn clipboard_shortcut(&mut self, i: usize, event: &WindowEvent) -> bool {
        let WindowEvent::KeyboardInput { event, .. } = event else { return false };
        if event.state != winit::event::ElementState::Pressed {
            return false;
        }
        let slot = &mut self.slots[i];
        let key = translate::shortcut_key(&event.logical_key, event.physical_key, slot.input.mods);
        keys::clipboard_shortcut(slot.session.as_mut(), key, slot.input.mods, keys::Os::CURRENT, &mut self.clipboard)
    }

    /// One frame of slot `i`'s window. `event_loop` is in hand because
    /// the frame's drain may open a window (M89/T89.3).
    fn redraw(&mut self, event_loop: &ActiveEventLoop, i: usize) {
        // **The swap, between frames** (M37 rule 3), for every session at
        // once (M89/T89.7): taken at the start of any slot's frame.
        #[cfg(feature = "hot")]
        self.swap_step();
        let slot = &mut self.slots[i];
        let (Some(window), Some(backend)) = (slot.window.clone(), slot.backend.as_mut()) else {
            return;
        };
        // Whose frame this is, taken now: a request made during the
        // frame is for the next one. **The slot's own flag, cleared on
        // the slot's frame** (M89/T89.1).
        let own = pacing::take_own(&mut slot.own_redraw, &mut slot.must_present);
        // Whatever an agent request left unjournaled, this frame journals.
        slot.journal_owed = false;
        // **The size the platform last delivered** (M95/T95.24,
        // R-i-platform-4): `inner_size` here was an X roundtrip on every
        // frame, skipped ones included.
        let (w, h) = (slot.size.0.max(1), slot.size.1.max(1));
        fit_to_surface(&mut **backend, &mut *slot.session, w, h);
        // What the platform covers, before the frame it applies to
        // (M92/T92.53).
        let insets = platform_insets(&window);
        if insets != slot.insets {
            slot.insets = insets;
            slot.session.set_insets(insets);
        }
        // **A retry since the last frame** (M36, by R or by `app.retry`):
        // the store the screen did not draw may have been left mid-write,
        // and a backend that cached its pixels by `(id, frame)` must ask
        // again (M84/T84.6, second review A14).
        let failed = slot.session.failed();
        // take: a flag swapped for its new value; it owns no buffer
        if core::mem::replace(&mut slot.was_failed, failed) && !failed {
            backend.invalidate_images();
            // **The desktop's theme, if it changed under the screen**
            // (M95/T95.1, R-i-platform-1): held, since the failed session
            // refused it, and told here so a retry by R and one by
            // `app.retry` alike carry it.
            if let Some(dark) = slot.theme_held.take() {
                slot.session.post(fulgurite::Event::Theme { dark });
            }
        }

        let start = Instant::now();
        // A panic being shown runs no application code (M36), so it does
        // not advance the animation clock either.
        let dt = if slot.session.failed() {
            0.0
        } else {
            slot.last_frame.replace(start).map_or(0.0, |t| pacing::elapsed_ms(start.duration_since(t)))
        };
        // **One guarded entry for the frame's application code** (M36),
        // inside the session: both ticks and the pump, or the panic
        // screen.
        let animating = slot.session.frame(dt, w, h);
        // **The deadline, fixed at this frame** (M47/T47.1). While a panic
        // is shown, none: the timers do not run (their clock is frozen
        // above), so a deadline would only redraw the screen at the
        // timer's rate. And the clock is dropped, so the retry's first
        // frame starts from `dt` 0 whichever way the retry came.
        let deadline = if slot.session.failed() {
            slot.last_frame = None;
            None
        } else {
            let deadline = pacing::deadline(slot.session.next_deadline_ms());
            // **The deadline asks the application** (M84/T84.3): its
            // `App::wake_in_ms`, guarded inside the session. A panic there
            // raised M36's screen after this frame ran, so nothing here
            // drew it: wait for nothing, drop the clock, and ask for the
            // frame that draws the screen, as `place_ime` does for a caret
            // that panicked.
            if slot.session.failed() {
                slot.last_frame = None;
                slot.own_redraw = true;
                // redraw: M36's screen was raised after this frame ran; `own_redraw` is set above, so it is the window's own frame
                window.request_redraw();
                None
            } else {
                deadline
            }
        };
        slot.wait = at(start, deadline);
        // **The poll, apart from the deadline** (M91/T91.43, D10): a live
        // `.lss` is checked every `Session::poll_ms` from this frame's
        // start, and `new_events` asks for a frame only when the check
        // says the file changed. None while a panic is shown (the session
        // answers None).
        let poll = pacing::deadline(slot.session.poll_ms());
        slot.poll_at = at(start, poll);
        // What the error bar says, if it is up. The bar's frame itself is
        // built at the present below: it borrows the session for the
        // present, to forward the session's images (M84/T84.6), and the
        // session is still asked things between here and there.
        #[cfg(feature = "hot")]
        let bar = self.hot.as_ref().and_then(|hot| {
            let r = &hot.reloader;
            hot::bar(r.error.as_ref(), r.warning.as_ref(), &hot.refusals)
        });
        // **The bar is the window's pixels, not the session's**: on the
        // frame it goes away the session must repaint everything, in every
        // buffer, or the bar outlives its fix wherever the session's own
        // damage does not reach (found by `just hot-window-drive`). Per
        // slot since M89/T89.1: each window drew it or did not.
        #[cfg(feature = "hot")]
        {
            if bar.is_none() && slot.bar_shown {
                slot.session.repaint_all();
            }
            slot.bar_shown = bar.is_some();
        }
        // **What the frame cost is kept** (M48/T48.3): `present` fills it
        // in, and it was dropped here, so `app.perf` read 0 for every
        // stage of every turnkey window (R13-F2).
        //
        // **A frame of our own that changed nothing presents nothing**
        // (M53/T53.4, R7-F6): a pointer crossing a region it changes
        // nothing in cost one pump and one whole-surface present per
        // motion. The pump is already skipped (T53.3); this skips the
        // blit and the present. The damage is not taken, so it stays
        // pending for the next present.
        #[cfg(feature = "hot")]
        let overlay = bar.is_some();
        #[cfg(not(feature = "hot"))]
        let overlay = false;
        let skipped = !pacing::present_needed(own, slot.session.failed() || overlay, slot.session.damage(), slot.visible);
        // **Asked at every present** (M92/T92.94, R-g-close-26): a program
        // may key its page on state (`Program::page_by`). The spec's copy
        // was read once, so a theme switch left the clear colour.
        let page = slot.session.page();
        let presented = if skipped {
            slot.presents.1 += 1;
            // The pump's own figures still stand (under `Everything` it
            // laid out and painted); nothing was rendered or presented.
            let (layout_ns, paint_ns) = slot.session.timings();
            Frame { layout_ns, paint_ns, frame_ns: start.elapsed().as_nanos() as u64, ..Default::default() }
        } else {
            slot.presents.0 += 1;
            #[cfg(feature = "hot")]
            let presented = match (bar, self.hot.as_mut()) {
                (Some((head, body)), Some(hot)) => {
                    let mut b = hot::Barred::new(&mut *slot.session, head, &body, w, h, &mut hot.metrics);
                    backend.present(&mut b, page, start)
                }
                _ => backend.present(&mut *slot.session, page, start),
            };
            #[cfg(not(feature = "hot"))]
            let presented = backend.present(&mut *slot.session, page, start);
            // The first present since the window was seen again
            // (M92/T92.67): what it copied, beside the window, for
            // `app.presents`.
            if core::mem::take(&mut slot.uncovered) {
                slot.uncover_px = Some((presented.copied_px, w as u64 * h as u64));
            }
            if !presented.dropped {
                slot.last_present = Some(Instant::now());
            }
            presented
        };
        // **A dropped present asks again** (M47/T47.4): the frame was
        // rendered and did not reach the screen, and nothing else will ask
        // on an idle window. Before the failure check, so a panic screen
        // whose present was dropped is shown too.
        slot.presents.2 += presented.dropped as u64;
        let retry = pacing::present_retry(presented.dropped, &mut slot.present_drops);
        if slot.present_drops == pacing::MAX_PRESENT_RETRIES + 1 {
            say!(self.config.diagnostic, "fulgurite: {} presents dropped in a row; waiting for the next event", slot.present_drops);
        }
        if retry {
            // The pending damage went with the dropped present, so the
            // retry's own damage says nothing: it must present
            // (M53/T53.4).
            slot.must_present = true;
            // redraw: the retry of a dropped present, which must present (`must_present`)
            window.request_redraw();
        }
        // **A lost device moves every window on it** (M92/T92.80,
        // R-g-gpu-2). Asked after the present, which is where a loss shows;
        // the other windows on the device answer it too, and move with this
        // one whether or not they are drawing.
        if backend.lost() {
            self.move_off_lost_device(event_loop);
            return;
        }
        if slot.session.failed() {
            slot.ime.clear_area();
            // **The default arrow over the panic screen** (M91/R-l-17).
            // This branch returns before the frame's own `cursor::apply`
            // below, so the pointer kept the shape of whatever control it
            // sat on when the panic hit: an I-beam or a resize arrow over
            // a screen with no controls. Not asked of the session: the
            // screen is the window's, and its cursor is too.
            cursor::apply(&window, fulgurite::style::Cursor::Default, &mut slot.shown.cursor);
            // **The screen reader is told the panic screen** (M91/T91.86,
            // R-close-8): `Session::a11y_tree` answers the screen's own
            // tree while it is up, and this is the frame that put it on
            // screen. Without it the adapter kept the application's tree
            // from the last good frame until the platform asked again.
            #[cfg(feature = "a11y")]
            if let Some(a) = slot.a11y.as_mut() {
                let session = &slot.session;
                a.update(|| a11y::tree_of(&**session));
            }
            return;
        }
        // **The application's platform requests** — M88/T88.3, the
        // redraw site. On every frame, **after** the present-or-skip
        // decision, so a screenshot is the frame on screen — the one just
        // presented, or on a skipped frame the last one, still showing —
        // and a request pushed on a frame with no damage is not left
        // waiting for an unrelated present. After the `failed()` return,
        // so nothing is drained while M36's screen is up; and before
        // `pacing::next` is asked with `more_deferred`, which an applied answer
        // sets.
        let key = slot.key;
        let windows = Self::serve_requests(&mut *slot.session, Some(&mut **backend), &mut self.clipboard, Self::clipboard_reads(&self.config));
        // **Window requests, inside the same drain** (M89/T89.3): a window
        // is opened and its opener answered before this returns. A `Close`
        // from this window removes its slot, and the frame ends here.
        if !windows.is_empty() {
            let _opened = self.window_requests(event_loop, key, windows);
        }
        let Some(i) = self.slot_keyed(key) else { return };
        let slot = &mut self.slots[i];
        slot.place_ime(&window);
        let mask = slot.ask_menu_state();
        self.apply_menu_state(key, mask);
        // A title that is a function of the state is re-asked after every
        // frame and set only when it changed (`docs/plan-program.md`
        // §2.1). A constant one compares equal every time.
        if self.title_changed(i) {
            let title = self.title_now(i);
            window.set_title(&title);
            self.slots[i].shown.title = title;
        }
        let slot = &mut self.slots[i];
        // After the frame: the hover bit is set by dispatch and the
        // shape is read from the resolved style, both of which the pump
        // above has just brought up to date (T14.6). Guarded, and a panic
        // there asks for the frame that draws the screen (M98/T98.4).
        slot.show_cursor(&window);

        // The journal, fed beside the frame it describes — this is what
        // `ui.lastChange`, `ui.lastDamage` and `ui.waitSettled` read, and
        // without it an agent can drive the window but cannot tell when
        // it has finished moving.
        //
        // **Only with an endpoint** (M48/T48.12): nothing else can read it.
        // **The screen reader's view of the frame just presented**
        // (M54/T54.2), beside the journal, so the tree, the journal and
        // the pixels describe one frame. Built only while an assistive
        // technology is attached.
        #[cfg(feature = "a11y")]
        if let Some(a) = slot.a11y.as_mut() {
            let session = &slot.session;
            a.update(|| a11y::tree_of(&**session));
        }
        self.frames.0 += 1;
        if self.journal {
            slot.session.agent_frame_done(journal_times(&presented, &mut slot.input_at));
            self.frames.1 += 1;
        }
        if self.report_after.is_some_and(|n| self.frames.0 >= n) {
            say!(self.config.diagnostic, 
                "fulgurite: {} frames drawn, {} journaled (endpoint: {})",
                self.frames.0,
                self.frames.1,
                self.config.agent.as_deref().unwrap_or("none")
            );
            std::process::exit(0);
        }

        // Another frame only while something is moving, or while the
        // inbox has a backlog (M28/T28.2: the drain is capped per frame,
        // so a backlog asks for another frame instead of the cap being
        // raised), or after a dropped present (above, M47/T47.4). A still
        // UI idles, which is what keeps the idle frame numbers in
        // `docs/results-frame-cost.md` true — and since M53/T53.4 a still
        // UI under a moving pointer idles too: each motion's redraw runs
        // the skipped pump (T53.3) and presents nothing
        // (`pacing::present_needed`), 0 presents for 200 motions in that file's
        // Idle section, where it was one per motion.
        // And an animating frame waits a display interval rather than
        // asking at once ([`pacing::next`]): one that presented nothing
        // since the M56 merge, one presented on the software backend
        // since M91/T91.41, and one presented on any backend since
        // T91.85, because a GPU swapchain's FIFO is not paced on a server
        // that sends no vblank.
        let interval = display_interval(&window);
        slot.interval = interval;
        let next = pacing::next(pacing::Asked {
            moving: animating,
            deferred: slot.session.more_deferred(),
            deadline,
            poll,
            interval,
            visible: slot.visible,
        });
        slot.wait = at(start, next.frame_in);
        if next.frame_now {
            slot.ask_redraw();
        }
    }

    /// **Close slot `i`'s window** — `app.close` (M89/T89.2), and since
    /// T89.3 every other way a window closes: `CloseRequested`,
    /// `Request::CloseWindow`, `Request::Close`, and the window's own
    /// `KeyOutcome::Quit` (`Session::wants_quit`).
    ///
    /// **Closing a window and quitting are different** (X5,
    /// `docs/plan-windows.md`): the primary's window is the program's, and
    /// closing it ends the process at the next `about_to_wait`, as
    /// `app.quit` does. Any other window's slot is dropped — its window,
    /// renderer, adapter and session with it — and its opener, if still
    /// open, is told `Answer::WindowClosed` under the unsolicited tag.
    ///
    /// **A daemon's windowless session (key 0) is never closed** (M89/T89.6):
    /// it has no window, and it is the program; `Request::Quit` and
    /// `app.quit` end it. A daemon's every window is a table entry, so
    /// closing its last one ends nothing.
    fn close_window(&mut self, i: usize) {
        if self.slots[i].key == windows::WINDOWLESS {
            return;
        }
        if self.slots[i].program == 0 {
            self.quit = true;
            self.slots[i].ask_redraw();
            return;
        }
        let slot = self.slots.remove(i);
        let (key, opener) = (slot.key, slot.opener);
        drop(slot);
        if let Some((opener, _)) = opener {
            use fulgurite::request::{Answer, UNSOLICITED};
            self.answer_window(opener, UNSOLICITED, Answer::WindowClosed { window: key });
        }
    }

    /// **Answer `tag` into window `key`'s session, and ask that window for
    /// a frame** (M89/T89.3; second review A10): `Session::answer` applies
    /// the message at once, but only the window's own next frame shows it,
    /// and an idle window draws none unless asked. A closed key's answer
    /// is dropped. **Into the windowless session**, which draws no frame,
    /// it schedules a windowless step instead (M89/T89.6, second review P9),
    /// whose drain takes whatever the answer's message pushed.
    fn answer_window(&mut self, key: u32, tag: u64, a: fulgurite::request::Answer<'_>) {
        if let Some(i) = self.slot_keyed(key) {
            let slot = &mut self.slots[i];
            slot.session.answer(tag, a);
            self.ask_frame(i);
        }
    }

    /// **Ask slot `i` for a frame of its own**: a redraw of its window, or
    /// for the windowless session (key 0, M89/T89.6) a windowless step at
    /// the end of this batch of events ([`Win::step_windowless`]).
    fn ask_frame(&mut self, i: usize) {
        if self.slots[i].key == windows::WINDOWLESS {
            self.windowless_due = true;
        } else {
            self.slots[i].ask_redraw();
        }
    }

    /// **One frame of the windowless session** — a daemon's (M89/T89.6,
    /// `docs/plan-windows.md`, "A daemon is `daemon(boot)`").
    ///
    /// `Session::frame(dt, 1, 1)`: its ticks, its timers, its inbox and its
    /// pump, exactly as a window's frame runs them — **no new `Session`
    /// method** (review A14). Nothing is presented: the damage the frame
    /// left is taken and dropped, and the display list waits for the next
    /// agent call, which presents it to the 1×1 offscreen screen. Taken from
    /// `about_to_wait` when [`Win::windowless_due`] is set, which the
    /// session's deadline (`new_events`), its waker (`Wake(0)`), an answer
    /// or post routed into it and an agent call addressing it set — the
    /// two paths an idle window's frames come from (M47/T47.1), plus the
    /// two a window gets by asking for a redraw. An idle daemon takes none,
    /// and a frame with nothing to do is the `Boundaries` skip.
    ///
    /// **Then its requests are drained and answered** (second review P9):
    /// M88's two drain sites run after a window's present and after an agent
    /// call, and neither runs for a session that is never redrawn and not
    /// addressed, so without this a daemon's `OpenWindow` and `Quit` would
    /// never leave its queue. A `Screenshot` from it is
    /// `Refused(Unsupported)`: it has no renderer.
    fn step_windowless(&mut self, event_loop: &ActiveEventLoop) {
        self.windowless_due = false;
        // The swap step, at the start of a windowless step as at the start
        // of a window's frame (M89/T89.7).
        #[cfg(feature = "hot")]
        self.swap_step();
        let Some(i) = self.slot_keyed(windows::WINDOWLESS) else { return };
        let slot = &mut self.slots[i];
        let start = Instant::now();
        // As a window's frame (`redraw`): a panic being shown runs no
        // application code and does not advance the clock.
        let dt = if slot.session.failed() {
            0.0
        } else {
            slot.last_frame.replace(start).map_or(0.0, |t| pacing::elapsed_ms(start.duration_since(t)))
        };
        let animating = slot.session.frame(dt, 1, 1);
        // Nothing presents this frame: drop its damage rather than let it
        // accumulate for a present that never comes.
        let _ = slot.session.take_damage_for_age(1);
        // The tray's state after each windowless pump (M90/T90.6); a panic
        // in `enabled` is read below as the failure state it raised.
        let mask = slot.ask_menu_state();
        let deadline = if slot.session.failed() {
            slot.last_frame = None;
            None
        } else {
            let deadline = pacing::deadline(slot.session.next_deadline_ms());
            if slot.session.failed() {
                slot.last_frame = None;
                None
            } else {
                deadline
            }
        };
        slot.wait = at(start, deadline);
        self.frames.0 += 1;
        if self.journal {
            let (layout_ns, paint_ns) = slot.session.timings();
            let ran = |ns: u64| (ns > 0).then_some(ns);
            slot.session.agent_frame_done(fulgurite_shell::session::FrameTimes {
                layout_ns: ran(layout_ns),
                paint_ns: ran(paint_ns),
                frame_ns: Some(start.elapsed().as_nanos() as u64),
                ..Default::default()
            });
            self.frames.1 += 1;
        }
        // A panic in the windowless session is M36's failure state, read
        // through `app.failure` and cleared by `app.retry`; no screen shows
        // it, and nothing is drained while it stands.
        if slot.session.failed() {
            return;
        }
        let windows = Self::serve_requests(&mut *slot.session, None, &mut self.clipboard, Self::clipboard_reads(&self.config));
        self.apply_menu_state(windows::WINDOWLESS, mask);
        if !windows.is_empty() {
            let _opened = self.window_requests(event_loop, windows::WINDOWLESS, windows);
        }
        // Moving, or a deferred backlog: the next step one display interval
        // on, or at once for a backlog (`pacing::next`), as a window's.
        // It has no live sheet to poll.
        let Some(i) = self.slot_keyed(windows::WINDOWLESS) else { return };
        let slot = &mut self.slots[i];
        let next = pacing::next(pacing::Asked {
            moving: animating,
            deferred: slot.session.more_deferred(),
            deadline,
            poll: None,
            interval: std::time::Duration::from_micros(16_667),
            // A windowless session has nothing to be seen through; its
            // motion is paced as it always was.
            visible: true,
        });
        slot.wait = at(start, next.frame_in);
        if next.frame_now {
            self.windowless_due = true;
        }
    }

    /// **The window requests one drain took from window `from`** —
    /// M89/T89.3 (`docs/plan-windows.md`). Called by every drain site
    /// before it returns, with the event loop in hand, so:
    ///
    /// | request | done |
    /// |---|---|
    /// | `OpenWindow { program, tag }` | the window created **now** and `from` answered `WindowOpened` — or `NoSuchProgram` — before the drain returns, so no open is pending at a swap (second review A19, P10) |
    /// | `CloseWindow { window }` | [`Win::close_window`] on that key; a key no window has does nothing |
    /// | `Close` | [`Win::close_window`] on `from` itself |
    /// | `Quit` | the process ends at the next `about_to_wait` |
    /// | `Post { window, desc }` | `Answer::Posted { from, desc }` into `window`'s session under the unsolicited tag, and that window asked for a frame (M89/T89.4; second review A10) — or dropped and counted, when no open window has the key |
    ///
    /// **Posts are routed last**, against the windows open once this
    /// drain's opens and closes are done ([`windows::route_requests`]): a
    /// post can name only a key its sender already knows, so none names a
    /// window opened in the same drain, and one behind a `Close` of its
    /// target is dropped rather than handed to a session about to go.
    ///
    /// Answers the keys of the windows it opened, which the agent site puts
    /// on the reply of the call whose drain opened them (`"opened"`).
    fn window_requests(
        &mut self,
        event_loop: &ActiveEventLoop,
        from: u32,
        requests: Vec<fulgurite::request::Request>,
    ) -> Vec<u32> {
        use fulgurite::request::Request;
        let mut opened = Vec::new();
        let mut posts = Vec::new();
        for r in requests {
            match r {
                Request::OpenWindow { program, tag } => opened.extend(self.open_program(event_loop, from, program, tag)),
                Request::CloseWindow { window } => {
                    if let Some(i) = self.slot_keyed(window) {
                        self.close_window(i);
                    }
                }
                Request::Close => {
                    if let Some(i) = self.slot_keyed(from) {
                        self.close_window(i);
                    }
                }
                Request::Quit => self.quit = true,
                // Routed below, once the opens and closes are done.
                Request::Post { .. } => posts.push(r),
                // `serve_requests` answered every other request itself.
                _ => {}
            }
        }
        if !posts.is_empty() {
            let open: Vec<u32> = self.slots.iter().map(|s| s.key).collect();
            let routed = windows::route_requests(from, &posts, &open);
            for &(to, a) in &routed.deliver {
                self.answer_window(to, fulgurite::request::UNSOLICITED, a);
            }
            for &to in &routed.dropped {
                say!(self.config.diagnostic, "fulgurite: a post from window {from} to window {to} was dropped -- no open window has that key");
            }
            self.posts.0 += routed.deliver.len() as u64;
            self.posts.1 += routed.dropped.len() as u64;
        }
        opened
    }

    /// **Open a window on program `program` of the window table**, for
    /// window `from`'s `Request::OpenWindow` with `tag` (M89/T89.3).
    ///
    /// The table is the loader's (`Config::windows`). The new slot gets the
    /// next key, the entry's `WindowSpec` (size, page, renderer, images),
    /// its own keyed waker, a face built in its own session's shaping
    /// (second review X2) and, when the primary's is on, its own
    /// accessibility adapter. **Only the primary's agent address
    /// applies**: an entry's is ignored with one line on stderr (M15).
    /// Answers the new window's key, `None` for a program with no entry.
    ///
    /// **Program 0 is the program itself and is never opened again**
    /// (`Request::OpenWindow`'s contract): refused here, before any source
    /// of sessions is asked — M96/T96.16 (R-j-platform-2). It was filtered
    /// out of the static table only, and after a swap a hot window asks
    /// [`Reloader::open`](fulgurite_reload::hot::Reloader::open), which
    /// boots any index the loaded build has: the request opened a second
    /// primary, and closing it quit the process, since a slot with program
    /// 0 is the program's own window.
    fn open_program(&mut self, event_loop: &ActiveEventLoop, from: u32, program: u16, tag: u64) -> Option<u32> {
        use fulgurite::request::Answer;
        if program == 0 {
            self.answer_window(from, tag, Answer::NoSuchProgram { program });
            return None;
        }
        let entry = self.config.windows.and_then(|table| table(program));
        let Some((session, spec)) = self.program_session(program, entry) else {
            self.answer_window(from, tag, Answer::NoSuchProgram { program });
            return None;
        };
        if let Some(addr) = &spec.agent {
            say!(self.config.diagnostic, 
                "fulgurite: window program {program} asks for an agent endpoint on {addr}; ignored -- \
                 one port, the primary program's, addresses every window by its `window` member"
            );
        }
        let key = self.next_key;
        self.next_key += 1;
        let mut slot = WindowSlot::new(key, session, spec.images, self.config.fonts_with.as_mut(), self.config.diagnostic);
        slot.program = program;
        slot.opener = Some((from, tag));
        slot.spec = (spec.width, spec.height, spec.page, spec.backend);
        if let Some(proxy) = self.wake_proxy.clone() {
            slot.set_waker(Arc::new(ProxyWaker::new(proxy, key)));
        }
        self.slots.push(slot);
        self.open_window(event_loop, self.slots.len() - 1);
        self.answer_window(from, tag, Answer::WindowOpened { window: key });
        Some(key)
    }

    /// **The session and window settings for window program `program`** —
    /// `entry` is the loader's static table's (M89/T89.3); `None` when the
    /// program has none.
    ///
    /// **In a hot window, a session from the build that is loaded**
    /// (M89/T89.7, `docs/plan-windows.md`, hot reload): after the first
    /// swap, [`Reloader::open`](fulgurite_reload::hot::Reloader::open)
    /// boots the program from the build running, so a late window is the
    /// new build's and never one held from the build the window started
    /// with (rule 3); before it, the static table's entry through
    /// `OpenProgram::hot(None)`, never `session(recover)`, so its saver is
    /// installed and its `#[reload(keep)]` state is carried by the first
    /// swap (second review A17). **The window's settings are always the
    /// loader's** — an `ImageSource` from a library would be library code
    /// held across a swap — so a program only the loaded build knows opens
    /// at `Config::default`'s size, with a line on stderr.
    fn program_session(
        &mut self,
        program: u16,
        entry: Option<Box<dyn fulgurite_shell::program::OpenProgram>>,
    ) -> Option<(Box<dyn Session>, fulgurite_shell::program::WindowSpec)> {
        let mut entry = entry;
        let spec = entry.as_mut().map(|e| e.spec());
        #[cfg(not(feature = "hot"))]
        let _ = program;
        #[cfg(feature = "hot")]
        if let Some(hot) = self.hot.as_ref() {
            match hot.reloader.open(program) {
                Some(Ok(session)) => {
                    let spec = spec.unwrap_or_else(|| {
                        say!(self.config.diagnostic, 
                            "fulgurite: window program {program} is the loaded build's and not this binary's -- \
                             it opens at the default size; restart to give it its own"
                        );
                        let d = Config::default();
                        fulgurite_shell::program::WindowSpec {
                            width: d.width,
                            height: d.height,
                            page: d.page,
                            backend: d.backend,
                            images: None,
                            agent: None,
                        }
                    });
                    return Some((session, spec));
                }
                Some(Err(report)) => {
                    say!(self.config.diagnostic, "fulgurite: the loaded build could not open window program {program}: {report}");
                    return None;
                }
                None => return Some((entry?.hot(None), spec?)),
            }
        }
        Some((entry?.session(CATCHES_PANICS, LIVE_LSS), spec?))
    }

    /// **The swap step: every session from the new build, or none** —
    /// M89/T89.7 (`docs/plan-windows.md`, "Hot reload boots every window
    /// from the build that is loaded").
    ///
    /// Taken at the start of any slot's frame and of a windowless step,
    /// never inside a drain: the loop is single-threaded, so every session
    /// is between frames here, and no request crosses a build. A library
    /// that landed since is opened once and boots **every** session — the
    /// windowless one and each window's, by its program index — before any
    /// is replaced ([`fulgurite_reload::hot::Reloader::swap_all`]), so a
    /// window program whose boot panics leaves them all on the build they
    /// run, with the report in the bar.
    ///
    /// **Each session is adopted into its own slot** (second review A8):
    /// that slot's keyed waker and its window's state ([`WindowState`]: the
    /// scale and size, the insets, the last theme the slot saw and the
    /// modifiers held, told as an open tells them, M99/T99.16) — a
    /// windowless session keeps its own — and then, per slot, the new build's shaders
    /// to its backend, its images re-asked, its shaping compared with its
    /// own stack (`Backend::set_font` and a repaint of that slot alone),
    /// and a frame asked for.
    #[cfg(feature = "hot")]
    fn swap_step(&mut self) {
        let Some(hot) = self.hot.as_mut() else { return };
        if hot.reloader.pending().is_none() {
            return;
        }
        // What each slot's new session is adopted with, taken before the
        // sessions are lent to the reloader.
        let adopt = adoption(&self.slots, |s| s.window.as_deref().map(scale_of));
        let mut sessions: Vec<(u16, &mut Box<dyn Session>)> =
            self.slots.iter_mut().map(|s| (s.program, &mut s.session)).collect();
        let swapped = hot.reloader.swap_all(&mut sessions, |i, s| adopt_session(&adopt[i], s));
        if !swapped {
            // A refusal: the bar says why, in every window.
            for i in 0..self.slots.len() {
                self.ask_frame(i);
            }
            return;
        }
        say!(self.config.diagnostic, "fulgurite: reloaded ({}), {} session(s)", hot.reloader.reloads, self.slots.len());
        // M49/T49.10: at least once — a job with a side effect that was
        // running at the swap may perform it twice.
        let r = hot.reloader.reissued;
        if r.spawned + r.unknown > 0 {
            say!(self.config.diagnostic, 
                "fulgurite: {} task(s) in flight re-issued to the new build, {} dropped (no job for them)",
                r.spawned, r.unknown
            );
        }
        let mut metrics = None;
        let mut refused: Vec<String> = Vec::new();
        for i in 0..self.slots.len() {
            let slot = &mut self.slots[i];
            slot.last_frame = None;
            if let Some(backend) = slot.backend.as_mut() {
                // **The new build's shaders** — M83/T83.4: re-asked from
                // the new session and re-sent; the backend keys what it
                // compiles by content (T83.5), so an unchanged table costs
                // a lookup. **What it refused is the swap's to report**
                // (M99/T99.18, R-n-reload-5): below, into the bar.
                for line in backend.set_shaders(slot.session.shaders()) {
                    if !refused.contains(&line) {
                        refused.push(line);
                    }
                }
                // **The new build's images** — M84/T84.6 (second review
                // A14): a backend caching by `(id, frame)` would keep the
                // old build's pixels for an unchanged pair.
                backend.invalidate_images();
            }
            // **The new build's session is lent its stack** — M92/T92.10,
            // per slot: its `Session::font_source` is asked again, since a
            // build may name other faces or another mode (M81/T81.4, second
            // review X2). An equal source answers the stack this slot
            // already holds, and nothing is parsed (M92/T92.11); a
            // different one reaches this slot's backend, and only this
            // slot is repainted.
            let font = fulgurite_shell::fonts::lend_with(&mut *slot.session, self.config.fonts_with.as_mut(), self.config.diagnostic);
            // A build whose source resolves to no face is passed on too
            // (M92/T92.16, R-g-close-17): its session measures with the
            // block stand-in, and its backend is told to draw it.
            if relend(&mut slot.font, font, slot.backend.as_deref_mut()) {
                if slot.program == 0 {
                    metrics = Some(slot.font.as_ref().map(|f| f.measurer(1.0)));
                }
                slot.session.repaint_all();
                say!(self.config.diagnostic, 
                    "fulgurite: the new build's text is {} (window {})",
                    slot.font
                        .as_ref()
                        .map_or_else(|| String::from("block glyphs"), |f| format!("{}, {:?}", f.describe(), f.shaping())),
                    slot.key
                );
            }
            self.ask_frame(i);
        }
        if let Some(hot) = self.hot.as_mut() {
            if let Some(m) = metrics {
                hot.metrics = m;
            }
            // **A refused shader raises the bar** (M99/T99.18): the new
            // build runs, its bracket draws its fallback, and the warning
            // names each refused shader, once however many windows run the
            // program; `app.reloads.shaders_refused` counts them. The next
            // swap replaces the warning, so a valid edit clears it. The
            // swap's record is its own (`hot::Refusals`, M100/T100.34): an
            // install later never rewrites it.
            for line in &refused {
                say!(self.config.diagnostic, "{line}");
            }
            hot.refusals.swapped(&mut hot.reloader.warning, &refused);
        }
        self.refresh_tray();
    }

    /// The key of the program's **primary session**: the windowless session
    /// for a daemon, else window 1 (`docs/plan-windows.md`'s default
    /// target). The tray is this session's: its model, its mask, and where
    /// a chosen entry is posted (M90/T90.7, second review P14).
    #[cfg_attr(not(all(feature = "tray", target_os = "linux")), allow(dead_code))]
    fn primary_key(&self) -> u32 {
        if self.config.daemon {
            windows::WINDOWLESS
        } else {
            windows::PRIMARY
        }
    }

    /// **Hand the tray a mask the session answered** (M90/T90.7): only the
    /// primary session's, and only when it changed (`Session::menu_state`
    /// answers `Some` then). Without the `tray` feature there is no tray to
    /// hand it to, and the answer is dropped.
    fn apply_menu_state(&mut self, key: u32, mask: Option<fulgurite::menu::MenuMask>) {
        #[cfg(all(feature = "tray", target_os = "linux"))]
        if let Some(mask) = mask {
            if key == self.primary_key() {
                if let Some(t) = self.tray.as_mut() {
                    t.set_mask(mask);
                }
            }
        }
        #[cfg(not(all(feature = "tray", target_os = "linux")))]
        let _ = (key, mask);
    }

    /// **Start the tray, once** (M90/T90.7): at the first `resumed`, which
    /// a daemon gets at start as a window does, when the program declares
    /// one. Built from the primary session's model; its mask arrives with
    /// the next frame's `menu_state`. Without the `tray` feature (or off
    /// Linux) a program that declares one is told once, through the
    /// program's diagnostic hook, that the window shows none.
    fn start_tray(&mut self) {
        if !self.config.tray {
            return;
        }
        #[cfg(all(feature = "tray", target_os = "linux"))]
        {
            if self.tray.is_some() {
                return;
            }
            let Some(i) = self.slot_keyed(self.primary_key()) else { return };
            let Some(model) = self.slots[i].session.tray_model() else { return };
            let Some(proxy) = self.wake_proxy.clone() else { return };
            let id = std::env::current_exe()
                .ok()
                .and_then(|p| p.file_stem().map(|s| s.to_string_lossy().into_owned()))
                .unwrap_or_else(|| "fulgurite".into());
            // take: the tray starts once
            self.tray = Some(tray::Tray::start(model, proxy, id, self.config.diagnostic));
        }
        #[cfg(not(all(feature = "tray", target_os = "linux")))]
        {
            // Once per process: `resumed` may come again after a suspend.
            static NOTED: std::sync::Once = std::sync::Once::new();
            NOTED.call_once(|| {
                say!(self.config.diagnostic, 
                    "fulgurite: the program declares a tray, and this window was built without \
                     fulgurite-winit's `tray` feature (Linux only) -- no tray is shown"
                )
            });
        }
    }

    /// **A new build's tray** (M90/T90.7): after a swap, the primary
    /// session's model is asked again and the tray rebuilt only when its
    /// hash differs (`Session::tray_model`).
    #[cfg(feature = "hot")]
    fn refresh_tray(&mut self) {
        #[cfg(all(feature = "tray", target_os = "linux"))]
        {
            let Some(i) = self.slot_keyed(self.primary_key()) else { return };
            let model = self.slots[i].session.tray_model();
            if let (Some(model), Some(t)) = (model, self.tray.as_mut()) {
                if t.rebuild(model) {
                    say!(self.config.diagnostic, "fulgurite: the new build's tray differs; rebuilt");
                }
            }
        }
    }

    /// The soonest of every slot's times (M47/T47.1, per slot since
    /// M89/T89.1): each slot's deadline and its poll (M91/T91.43), or
    /// `None` when no slot has either. Folding the windows is the host's
    /// half of the pacing (M92/T92.35); the rule is [`pacing::sooner`].
    fn soonest_wait(&self) -> Option<Instant> {
        self.slots.iter().fold(None, |acc, s| pacing::sooner(pacing::sooner(acc, s.wait), s.poll_at))
    }
}

/// What a slot's new session is adopted with at a swap (M89/T89.7): the
/// slot's keyed waker, and its window's scale and physical size — `None`
/// for the windowless session, which keeps its own.
#[cfg(feature = "hot")]
type Adopt = (Option<Arc<dyn fulgurite::inbox::Waker>>, Option<WindowState>);

/// **What a session is told of the window it runs in** — M99/T99.16
/// (R-i-platform-3): its scale, its size, what the platform covers, the
/// last desktop theme the slot saw, and the modifiers held. A window's
/// open and a swap's adopt both tell a session this, through
/// [`tell_window_state`], so a swapped-in session is told what a newly
/// opened one is. Until T99.16 the adopt re-told the scale, size and
/// insets only: a program following the theme (`Program::on_theme`) with
/// its theme in a fresh field drew the light page again after the first
/// swap, and a Ctrl held through a swap was not held for the new session.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct WindowState {
    pub(crate) scale: f32,
    /// Physical, as kept by the slot (M95/T95.24).
    pub(crate) size: (u32, u32),
    pub(crate) insets: [u32; 4],
    /// `None` when the platform never said (X11); `true` is dark.
    pub(crate) theme: Option<bool>,
    pub(crate) mods: fulgurite::event::Mods,
}

/// What the platform says of a window as it opens (M99/T99.16): read from
/// the window by `open_window`, and handed in by a test in its place.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Opened {
    pub(crate) scale: f32,
    pub(crate) size: (u32, u32),
    pub(crate) insets: [u32; 4],
    pub(crate) theme: Option<bool>,
}

/// A slot's window state, at the window's `scale` (M99/T99.16).
fn window_state(slot: &windows::WindowSlot, scale: f32) -> WindowState {
    WindowState { scale, size: slot.size, insets: slot.insets, theme: slot.theme, mods: slot.input.mods }
}

/// **Tell a session the window it runs in** — M99/T99.16: the one
/// function a window's open ([`Win::tell_opened`]) and a swap's adopt
/// ([`adopt_session`]) call. Before the first frame, since layout is
/// logical, the surface physical, and the size the surface's (R-close-1);
/// the theme so a program that follows it never draws one in the other
/// (M92/T92.94); the modifiers only when some are held, since a new
/// session holds none.
fn tell_window_state(s: &mut dyn Session, st: &WindowState) {
    s.set_scale(st.scale);
    s.resize(st.size.0.max(1), st.size.1.max(1));
    s.set_insets(st.insets);
    if let Some(dark) = st.theme {
        s.post(fulgurite::Event::Theme { dark });
    }
    if st.mods != fulgurite::event::Mods::NONE {
        s.post(fulgurite::Event::Modifiers(st.mods));
    }
}

/// **What each slot's new session is adopted with** (M89/T89.7, second
/// review A8): its keyed waker, and its window's state where it has a
/// window — `scale` answers that, `None` for a slot with none (a
/// windowless session keeps its own). `swap_step` reads the scale from
/// the window; a test hands one in.
#[cfg(feature = "hot")]
fn adoption(slots: &[windows::WindowSlot], scale: impl Fn(&windows::WindowSlot) -> Option<f32>) -> Vec<Adopt> {
    slots.iter().map(|s| (s.waker.clone(), scale(s).map(|k| window_state(s, k)))).collect()
}

/// **Adopt a swapped-in session** — what `swap_step` hands
/// `Reloader::swap_all` for each slot.
#[cfg(feature = "hot")]
fn adopt_session(a: &Adopt, s: &mut dyn Session) {
    let (waker, state) = a;
    if let Some(waker) = waker.clone() {
        s.set_waker(waker);
    }
    if let Some(st) = state {
        tell_window_state(s, st);
    }
}

impl WindowSlot {
    /// **The candidate window goes beside the caret** — M80/T80.5
    /// (`docs/plan-text-fit.md`), **and the input method follows focus** —
    /// M92/T92.52 ([`ime::Ime::place`]). After each frame, the focused
    /// node's caret in physical pixels (`Session::caret_rect`, guarded)
    /// decides whether the input method is allowed, and is passed to this
    /// window's `set_ime_cursor_area` if it changed, and kept for
    /// `app.imeArea`. Called after the window's own frames and after an
    /// agent request, which pumps a frame of its own, so a drive that
    /// focuses a field over the agent reads the area that frame placed.
    ///
    /// A caret that panicked raised M36's screen inside the session; this
    /// asks for the frame that draws it.
    fn place_ime(&mut self, window: &Window) {
        if self.ime.place(&mut *self.session, window) {
            self.ask_redraw();
        }
    }

    /// **The tray's enabled entries, asked after a frame** — M90/T90.6
    /// (`Session::menu_state`): after each of a window's frames, after an
    /// agent request that pumped one, and after each windowless pump. The
    /// session answers `None` at once for a program with no tray, so this
    /// is a field test for every other program.
    ///
    /// **Answers the mask when it changed**, which the caller hands to the
    /// tray (`Win::apply_menu_state`, M90/T90.7) — the primary session's
    /// only, since the tray is the program's. It runs the application's
    /// `enabled` function, and where a window runs application code is
    /// where M36's screen must be able to come from — `just panic-drive`
    /// site 12. An `enabled` that panicked raised the screen inside the
    /// session; this asks for the frame that draws it, as
    /// [`WindowSlot::place_ime`] does for a caret.
    fn ask_menu_state(&mut self) -> Option<fulgurite::menu::MenuMask> {
        let changed = self.session.menu_state();
        if self.session.failed() && self.window.is_some() {
            self.ime.clear_area();
            self.ask_redraw();
        }
        changed
    }

    /// **The pointer's shape, asked after a frame and shown** — T14.6,
    /// guarded since M98/T98.4 (R-m-shell-1, `just panic-drive` site 13).
    ///
    /// `Session::cursor` runs the hovered widget's `cursor_at` or
    /// `inner_cursor`, which is widget code: asked bare, a panic there
    /// killed a recovering window. The session catches it now and raises
    /// M36's screen, after the frame was presented, so this asks for the
    /// frame that draws it, as [`WindowSlot::ask_menu_state`] does.
    fn show_cursor(&mut self, window: &Window) {
        let want = self.session.cursor();
        if self.session.failed() {
            self.ime.clear_area();
            self.ask_redraw();
            // The screen's own arrow (M91/R-l-17), as the failed branch of
            // the redraw shows it.
            cursor::apply(window, fulgurite::style::Cursor::Default, &mut self.shown.cursor);
            return;
        }
        cursor::apply(window, want, &mut self.shown.cursor);
    }
}

impl ApplicationHandler<UserEvent> for Win {
    fn resumed(&mut self, e: &ActiveEventLoop) {
        Win::resumed_impl(self, e);
    }

    /// **The images come back before the backend goes** — M47/T47.7.
    ///
    /// `resumed` makes a new window and backend on every call, so a
    /// suspend must drop both — and take the image source back into the
    /// slot first, or the next backend is handed none and every image
    /// vanishes (R15-F6). Every slot, since M89/T89.1. This is the desktop
    /// half of a lifecycle; surface recreation on Android stays with
    /// `docs/mobile-decision.md`.
    fn suspended(&mut self, _e: &ActiveEventLoop) {
        self.suspend_slots();
    }

    /// **A memory warning reaches the application** — M92/T92.54
    /// (R-g-mob-9): Android's onLowMemory and iOS's warning, which winit
    /// sends and this handler dropped (the trait's default).
    fn memory_warning(&mut self, _e: &ActiveEventLoop) {
        self.tell_lifecycle(fulgurite_shell::program::Lifecycle::LowMemory);
    }
    fn window_event(&mut self, e: &ActiveEventLoop, id: WindowId, event: WindowEvent) {
        Win::window_event_impl(self, e, id, event);
    }

    /// **What the loop waits on** — M28/T28.11, made true by M47/T47.1.
    ///
    /// `ControlFlow::Wait` sleeps until input arrives, so a timer on an
    /// idle window would never be checked: a deadline needs a frame, and
    /// an idle window produces none. `WaitUntil` wakes the loop at the
    /// deadline, and **waking is not a frame**: until T47.1 nothing asked
    /// for one at that instant, so an idle window's 120 ms timer ticked
    /// once in three seconds (R7-F1, `docs/results-tasks.md` T28.12).
    /// [`new_events`](Self::new_events) is what turns the wake into a
    /// frame, and the instant is fixed after each frame rather than
    /// re-armed from now on every wake. With several windows the loop
    /// waits on the soonest slot's instant.
    ///
    /// Nothing pending falls back to `Wait`, which is today's behaviour
    /// and what keeps the idle frame numbers in
    /// `docs/results-frame-cost.md` true — this changes when a still
    /// window wakes, never how often a busy one draws.
    fn about_to_wait(&mut self, event_loop: &ActiveEventLoop) {
        // **The windowless step** (M89/T89.6), when one is due: after every
        // batch of events, so a deadline, a wake, an answer and an agent
        // call each reach it, and before the quit check, so a daemon's
        // `Request::Quit` ends the loop in the same pass.
        if self.windowless_due {
            self.step_windowless(event_loop);
        }
        // `app.quit`, or the application's key hook answering `Quit`
        // (M60/T60.1) — asked of the session after every batch of
        // events, so a key the window posted and one the agent's
        // `input.key` pumped both close the window the same way.
        //
        // **`wants_quit` closes the window it came from** (M89/T89.3, X5):
        // only the primary's ends the process ([`Win::close_window`]).
        //
        // **A windowless `wants_quit` closes nothing and ends nothing**
        // (M89/T89.6, second review A21): key 0 has no window, and a daemon
        // ends only by `Request::Quit`. It is ignored, with one line on
        // stderr naming that request.
        let quitting: Vec<u32> = self.slots.iter().filter(|s| s.session.wants_quit()).map(|s| s.key).collect();
        for key in quitting {
            if key == windows::WINDOWLESS {
                if !self.quit_noted {
                    self.quit_noted = true;
                    say!(self.config.diagnostic, 
                        "fulgurite: the daemon's key or menu hook answered KeyOutcome::Quit; ignored -- its session has \
                         no window to close, and a daemon ends with Request::Quit"
                    );
                }
                continue;
            }
            if let Some(i) = self.slot_keyed(key) {
                self.close_window(i);
            }
        }
        if self.quit {
            event_loop.exit();
            return;
        }
        // A windowless step still due after the one above (an answer its
        // own drain routed back into it) is taken at once: wake now.
        let wait = if self.windowless_due { Some(Instant::now()) } else { self.soonest_wait() };
        #[cfg(debug_assertions)]
        if let Some(at) = self.test_resume {
            if Instant::now() >= at {
                self.test_resume = None;
                say!(self.config.diagnostic, "fulgurite: FULGURITE_TEST_RESUME: suspend and resume");
                self.suspended(event_loop);
                self.resumed_impl(event_loop);
            } else {
                // Wake for the hook as well as for the timers.
                event_loop.set_control_flow(flow_for(pacing::sooner(wait, Some(at))));
                return;
            }
        }
        event_loop.set_control_flow(flow_for(wait));
    }

    /// **A deadline that has passed asks for a frame** — M47/T47.1.
    ///
    /// On `ResumeTimeReached`, and on any wake at or after the instant
    /// (an event that arrived just as the timer came due), request a
    /// redraw of **that slot's** window: the frame is where the timers
    /// are ticked, so this is the only thing between a deadline and the
    /// timer it belongs to.
    fn new_events(&mut self, _e: &ActiveEventLoop, cause: winit::event::StartCause) {
        let now = Instant::now();
        let resumed = matches!(cause, winit::event::StartCause::ResumeTimeReached { .. });
        // `ResumeTimeReached` is the soonest slot's instant, so that one
        // has been reached whatever the clock reads; any other is due only
        // once its own instant has passed. The soonest is the least of
        // them, so reading the clock as no earlier than it says both.
        let reached = match self.soonest_wait() {
            Some(soonest) if resumed => now.max(soonest),
            _ => now,
        };
        for slot in &mut self.slots {
            let poll_due = slot.poll_at.is_some_and(|t| reached >= t);
            // **Which wake is this slot's** ([`pacing::woke`], the rule a
            // second host shares since M92/T92.35).
            match pacing::woke(slot.wait, slot.poll_at, reached) {
                Some(pacing::Wake::Frame) => {
                    // The deadline's frame is coming and re-arms the poll;
                    // a past instant left armed would spin the loop
                    // wherever the platform holds that frame back, as
                    // `wait`'s would.
                    if poll_due {
                        slot.poll_at = None;
                    }
                    // Consumed: the frame this asks for fixes the next
                    // instant. A past one left armed would spin the loop
                    // wherever the platform holds the redraw back (a
                    // hidden window).
                    slot.wait = None;
                    // The windowless session's deadline is a windowless
                    // step (M89/T89.6), taken in `about_to_wait`.
                    if slot.key == windows::WINDOWLESS {
                        self.windowless_due = true;
                    } else {
                        slot.ask_redraw();
                    }
                }
                // **A poll that came due** (M91/T91.43, D10): ask the
                // session whether its live `.lss` changed -- a modification
                // time, no frame -- and ask for a frame only if it did.
                // Otherwise re-arm from now, so a still window wakes once
                // a poll and draws nothing. A frame re-arms the poll from
                // its own start.
                Some(pacing::Wake::Poll) => {
                    if slot.session.poll() {
                        slot.poll_at = None;
                        if slot.key != windows::WINDOWLESS {
                            slot.ask_redraw();
                        }
                    } else {
                        slot.poll_at = at(now, pacing::deadline(slot.session.poll_ms()));
                    }
                }
                None => {}
            }
        }
    }

    /// Anything that reached the loop from off the window's thread.
    ///
    /// **One impl since M28/T28.1**, where there were two: one over
    /// `agent::UserEvent` under that feature and one over winit's
    /// default `()` without it.
    fn user_event(&mut self, event_loop: &ActiveEventLoop, ev: UserEvent) {
        // Only the agent's requests may open a window from here.
        #[cfg(not(feature = "agent"))]
        let _ = event_loop;
        match ev {
            // A worker queued something. Ask **its own window** for a
            // frame (M89/T89.1: the key is the waker's) and let the
            // ordinary redraw path handle it — this arm deliberately does
            // **not** pump, because `about_to_wait` and the redraw handler
            // already own that sequence, and a second entry point into it
            // is how two frame loops come to disagree. A closed window's
            // key finds no slot and the wake is dropped.
            // Key 0's wake is the windowless session's (M89/T89.6): a step.
            UserEvent::Wake(key) => {
                if let Some(i) = self.slot_keyed(key) {
                    self.ask_frame(i);
                }
            }
            #[cfg(feature = "agent")]
            UserEvent::Agent(rpc) => self.answer_agent(event_loop, rpc),
            #[cfg(feature = "hot")]
            UserEvent::Building => {
                if let Some(h) = self.hot.as_mut() {
                    h.reloader.building = true;
                }
                // Every window redraws (the title says a build is running),
                // and the windowless session, which has none, takes a step
                // (M89/T89.7, second review P13).
                for i in 0..self.slots.len() {
                    self.ask_frame(i);
                }
            }
            #[cfg(feature = "a11y")]
            UserEvent::A11y(e) => {
                let Some(i) = self.slot_of(e.window_id) else { return };
                let slot = &mut self.slots[i];
                let Some(a) = slot.a11y.as_mut() else { return };
                let session = &slot.session;
                let req = a.event(e, || a11y::tree_of(&**session));
                // A screen reader's action, as the framework's own event
                // (M54/T54.4): dispatched from its target like a key. **It
                // is input** (M100/T100.35, R-o-platform-4): timed from
                // here for `app.perf`, and its frame is the window's own,
                // so one that changed nothing presents nothing
                // (`pacing::present_needed`), as a key's does. It asked for
                // a platform redraw, which presents whatever the damage.
                if let Some((target, action)) = req.as_ref().and_then(a11y::action_of) {
                    if slot.session.a11y_action(target, action) {
                        let now = Instant::now();
                        slot.input_at.get_or_insert(now);
                        slot.ask_input_redraw(now);
                    }
                }
            }
            // **A tray entry was chosen** (M90/T90.7): posted as
            // `Event::Menu` to the program's **primary session** — key 0 for
            // a daemon, else window 1 — which then runs (a windowless step,
            // or its window's redraw) and has its requests drained, so the
            // hook's `Request::OpenWindow` or `Request::Quit` leaves the queue
            // (second review P14). A primary that is gone drops it.
            #[cfg(all(feature = "tray", target_os = "linux"))]
            UserEvent::Menu(id) => {
                if let Some(i) = self.slot_keyed(self.primary_key()) {
                    self.slots[i].session.post(fulgurite::Event::Menu { id, from: fulgurite::menu::MenuSource::Tray });
                    self.ask_frame(i);
                }
            }
            #[cfg(feature = "hot")]
            UserEvent::Built(outcome) => {
                if let Some(h) = self.hot.as_mut() {
                    h.reloader.outcome(outcome);
                }
                // **The swap is taken at the start of a frame**, and a daemon
                // with every window closed has none to ask for: its
                // windowless session takes a step (M89/T89.7, second review
                // P13), or it would not swap until an unrelated timer fired.
                for i in 0..self.slots.len() {
                    self.ask_frame(i);
                }
            }
        }
    }
}

/// **Which window an agent request names** — M89/T89.2
/// (`docs/plan-windows.md`, "The agent addresses a window by a top-level
/// `"window"` member on one port").
///
/// The request's top-level `"window"` member, if it has one, must be the
/// key of an open window; absent, the request is the **primary's**
/// (`windows::PRIMARY`) — never the focused window, because every live
/// script opens its windows inactive (P23). Answers the key, or the
/// `-32602` message, which names `app.windows` so a drive that addressed
/// a closed window is told where to look.
///
/// `primary` is the key an absent member means: window 1, or for a daemon
/// its windowless session, 0 (M89/T89.6).
#[cfg(feature = "agent")]
fn window_named(req: &serde_json::Value, open: &[u32], primary: u32) -> Result<u32, String> {
    let key = match req.get("window") {
        None => primary,
        Some(v) => match v.as_u64().and_then(|k| u32::try_from(k).ok()) {
            Some(k) => k,
            None => return Err(format!("\"window\" must be a window key (a u32), not {v} -- app.windows lists them")),
        },
    };
    if open.contains(&key) {
        Ok(key)
    } else {
        Err(format!("no window {key} is open -- app.windows lists the open ones"))
    }
}

#[cfg(feature = "agent")]
impl Win {
    /// Answer one agent request **on the event loop's own thread**, with
    /// the tree and the backend in hand.
    ///
    /// **The target first** (M89/T89.2): the request's top-level
    /// `"window"` member names the window it is for ([`window_named`]);
    /// absent, the primary. An unknown or closed key is `-32602` naming
    /// `app.windows`, answered before anything else is looked at.
    ///
    /// **Then the window's own methods, before any backend lookup** (G23,
    /// first half): `app.windows` and `app.close` (M89/T89.2), `app.quit`,
    /// `app.reloads`, `app.presents`, `app.imeArea` and `app.copy` are the
    /// window's — what reached the platform, or what the process has one
    /// of — and need no renderer, so a window without one still answers
    /// them. Everything else goes to the target slot's session, which
    /// answers it — the tree is wherever the session is — as JSON text, so
    /// no `serde_json::Value` crosses into a hot library (M37). The slot's
    /// backend goes with it as the [`backend::AsScreen`] the agent
    /// presents to and takes screenshots from.
    ///
    /// **Every reply names the window that answered** with a top-level
    /// `"window": key` (G24, A28), so a drive prints who answered; the
    /// `-32602` for a window nobody has is the one reply without it.
    ///
    /// **A daemon's windowless session is window 0** (M89/T89.6, G23), and
    /// a daemon's default target: the window's own methods answer it as
    /// they answer any slot (`app.close` refuses, naming `app.quit` — key 0
    /// has no window), and the session's methods go to it over a 1×1
    /// offscreen screen in place of a backend, so `app.diagnostics` — the
    /// launcher's identity check — `ui.resolve` and `ui.getTree` answer a
    /// daemon with no window open. Its requests are drained here as a
    /// window's are, a `Screenshot` refused (it has no renderer), and the
    /// call schedules a windowless step where a window's asks a redraw.
    fn answer_agent(&mut self, event_loop: &ActiveEventLoop, rpc: agent::Rpc) {
        let id = rpc.req.get("id").cloned().unwrap_or(serde_json::Value::Null);
        let method = rpc.req.get("method").and_then(|m| m.as_str()).unwrap_or("").to_string();
        let open: Vec<u32> = self.slots.iter().map(|s| s.key).collect();
        // A daemon's default target is its windowless session (M89/T89.6).
        let primary = if open.contains(&windows::WINDOWLESS) { windows::WINDOWLESS } else { windows::PRIMARY };
        let key = match window_named(&rpc.req, &open, primary) {
            Ok(k) => k,
            Err(message) => {
                let _ = rpc.reply.send(serde_json::json!({
                    "jsonrpc": "2.0", "id": id, "error": {"code": -32602, "message": message}
                }));
                return;
            }
        };
        let mut i = self.slot_keyed(key).expect("window_named answered an open key");
        // **A read of the journal waits for the frame an earlier request
        // asked for** (R-g-close-57). Every request below ends by asking
        // for a frame, and that frame is what journals it; but winit
        // serves every queued user event before any redraw, so a client
        // whose next request was queued before the loop got round to the
        // redraw -- any client on a loaded machine -- read `ui.lastChange`
        // from the frame *before* its click: the reply said frame N+1,
        // the journal answered N with nothing changed, and `just
        // widget-drive` reported "the input did not reach the widget" for
        // a click that had landed. The frame is drawn here instead, and
        // the redraw still queued finds nothing to present.
        if reads_journal(&method) {
            self.catch_up_journal(event_loop, i);
            match self.slot_keyed(key) {
                Some(j) => i = j,
                None => {
                    let _ = rpc.reply.send(serde_json::json!({
                        "jsonrpc": "2.0", "id": id, "error": {"code": -32603, "message": "the window closed"}
                    }));
                    return;
                }
            }
        }
        // The reply, with the answering window named on it.
        let send = |mut v: serde_json::Value| {
            if let Some(o) = v.as_object_mut() {
                o.insert("window".into(), key.into());
            }
            let _ = rpc.reply.send(v);
        };
        let result = |r: serde_json::Value| serde_json::json!({"jsonrpc": "2.0", "id": id, "result": r});
        match method.as_str() {
            // **`app.windows`** — M89/T89.2: every open window, by key,
            // with the program it runs (0 is the program itself, 1 and up
            // its window table's entries, T89.3), its title, and whether it
            // is a daemon's windowless session (key 0, T89.6).
            "app.windows" => {
                let list: Vec<serde_json::Value> = (0..self.slots.len())
                    .map(|j| {
                        let s = &self.slots[j];
                        serde_json::json!({
                            "key": s.key,
                            "program": s.program,
                            "title": self.title_now(j),
                            "windowless": s.key == 0,
                        })
                    })
                    .collect();
                // `posts`: `Request::Post`s delivered, and dropped because
                // no open window had the key (M89/T89.4).
                send(result(serde_json::json!({
                    "windows": list,
                    "posts": {"delivered": self.posts.0, "dropped": self.posts.1},
                })));
                return;
            }
            // **`app.tray`** — M90/T90.7: what reached the tray, answered by
            // the window before any backend lookup, so a daemon with every
            // window closed is observed (G23). `declared`: the program has a
            // tray (`Config::tray`); `supported`: this build can show one
            // (the `tray` feature, on Linux); `registered`: the desktop's
            // StatusNotifierWatcher holds the item; `labels`, `enabled` (one
            // per entry, from the mask last applied), `mask` and `hash`: the
            // model and state the item was built from; `error`: why the
            // service did not start. Every field but `declared` and
            // `supported` is empty or `null` without a running tray.
            "app.tray" => {
                #[cfg(all(feature = "tray", target_os = "linux"))]
                let body = match self.tray.as_ref() {
                    Some(t) => serde_json::json!({
                        "declared": self.config.tray,
                        "supported": true,
                        "registered": t.registered(),
                        "labels": t.model.entries.iter().map(|e| e.label.clone()).collect::<Vec<_>>(),
                        "ids": t.model.entries.iter().map(|e| e.id).collect::<Vec<_>>(),
                        "enabled": (0..t.model.entries.len()).map(|n| t.mask.enabled(n)).collect::<Vec<_>>(),
                        "mask": format!("{:#x}", t.mask.0),
                        "hash": format!("{:#018x}", t.model.hash),
                        "error": t.error,
                    }),
                    None => serde_json::json!({
                        "declared": self.config.tray, "supported": true, "registered": false,
                        "labels": [], "ids": [], "enabled": [], "mask": null, "hash": null, "error": null,
                    }),
                };
                #[cfg(not(all(feature = "tray", target_os = "linux")))]
                let body = serde_json::json!({
                    "declared": self.config.tray, "supported": false, "registered": false,
                    "labels": [], "ids": [], "enabled": [], "mask": null, "hash": null, "error": null,
                });
                send(result(body));
                return;
            }
            // **`app.close`** — M89/T89.2: closes the window the request
            // names. Not `app.quit` with a field: a method whose meaning
            // flipped on an optional member would let a stale script close
            // a window where it meant to exit (`docs/plan-windows.md`,
            // "Changed from X5's fix"). The reply goes first; the window
            // closes as `close_window` says.
            //
            // The windowless session (key 0, M89/T89.6) has no window to
            // close: `-32602`, naming `app.quit`.
            "app.close" if key == windows::WINDOWLESS => {
                send(serde_json::json!({
                    "jsonrpc": "2.0", "id": id, "error": {"code": -32602, "message":
                        "window 0 is the daemon's windowless session and has no window to close -- app.quit ends the process"}
                }));
                return;
            }
            "app.close" => {
                send(result(serde_json::json!({"ok": true})));
                self.close_window(i);
                return;
            }
            // **`app.quit` is the process's** — M48/T48.13 (R13-F9). The
            // skill listed it and only counter-window had it; every
            // turnkey window answered -32601, which `agent_client.py quit`
            // reported as success. The reply goes first, then the loop
            // exits at its next `about_to_wait`. Answered whatever the
            // session's state, so a window showing a panic can still be
            // closed by a drive. Unchanged by M89: it ends the process
            // whichever window it names.
            "app.quit" => {
                send(result(serde_json::json!({"ok": true})));
                self.quit = true;
                self.slots[i].ask_redraw();
                return;
            }
            // `app.reloads` is the process's, not the session's: the count
            // outlives every session it counts (M37/T37.4 waits on it).
            #[cfg(feature = "hot")]
            "app.reloads" => {
                let r = self.hot.as_ref().map(|h| &h.reloader);
                send(result(serde_json::json!({
                    "supported": r.is_some(),
                    "reloads": r.map_or(0, |r| r.reloads),
                    "building": r.is_some_and(|r| r.building),
                    "pending": r.is_some_and(|r| r.pending().is_some()),
                    "error": r.and_then(|r| r.error.clone()),
                    "warning": r.and_then(|r| r.warning.clone()),
                    // M49/T49.11: node indices from before the last swap
                    // address other nodes; resolve by author id again.
                    "shape_changed": r.is_some_and(|r| r.shape_changed),
                    // M49/T49.10: the old build's work in flight, handed on.
                    "reissued": r.map_or(0, |r| r.reissued.spawned),
                    "reissue_dropped": r.map_or(0, |r| r.reissued.unknown),
                    // M99/T99.18: the shaders the last swap refused; and,
                    // since M100/T100.34, every install's, apart.
                    "shaders_refused": self.hot.as_ref().map_or(0, |h| h.refusals.swap()),
                    "installs_refused": self.hot.as_ref().map_or(0, |h| h.refusals.installs()),
                })));
                return;
            }
            // `app.presents` is the window's too (M53/T53.4): frames
            // presented, and redraws that presented nothing because nothing
            // changed. Answered without a frame, so asking does not move it.
            // Since M91/T91.41 it also names the backend and the interval
            // the window paces by, so `scripts/present_rate.sh` can say
            // what it measured.
            //
            // **`presents` is the loop's; `in_requests` the agent's**
            // (M93/T93.0, R-g-close-74): an `input.*` presents its frame
            // inside the request, and the redraw after it is a `skipped`.
            // A drive that bounds what it saw on screen adds the two.
            "app.presents" => {
                let s = &self.slots[i];
                send(result(serde_json::json!({
                    "presents": s.presents.0,
                    "in_requests": s.request_presents,
                    "skipped": s.presents.1,
                    // M92/T92.54: presents the surface dropped, on either
                    // backend (the software one dropped none: it panicked).
                    "dropped": s.presents.2,
                    "backend": s.backend.as_ref().map(|b| b.name().to_string()),
                    "interval_ms": s.interval.as_secs_f64() * 1000.0,
                    // M92/T92.67: whether the platform says the window can
                    // be seen, how many times it said it could not, and
                    // what the first present after the last uncover
                    // copied, beside the window's pixels.
                    "visible": s.visible,
                    "occlusions": s.occlusions,
                    "uncover_copied_px": s.uncover_px.map(|p| p.0),
                    "window_px": s.uncover_px.map(|p| p.1),
                })));
                return;
            }
            // **`app.fonts` is the window's** — M92/T92.11: the stack this
            // window's renderer draws with, every face this process has
            // parsed and how many times, and how many windows hold this
            // one's stack. The parse counts are the **loader's**: in a hot
            // window the session is the library's and can only say what
            // the library parsed (`process.fonts.parsed_here`, which is 0
            // there), so only the window can say the face was parsed once
            // however many builds were swapped in. Answered without a
            // frame.
            "app.fonts" => {
                let s = &self.slots[i];
                let holders = self
                    .slots
                    .iter()
                    .filter(|o| s.font.is_some() && fulgurite_shell::fonts::same(o.font.as_ref(), s.font.as_ref()))
                    .count();
                send(result(serde_json::json!({
                    "face": s.font.as_ref().map(|f| f.describe()),
                    "parsed": parsed_faces(),
                    "windows_sharing": holders,
                })));
                return;
            }
            // **`app.imeArea` is the window's** — M80/T80.5: the IME cursor
            // area this window last passed to `set_ime_cursor_area`, in
            // physical pixels (`[x0, y0, x1, y1]`), or `null`. The call is
            // made outside the session the agent talks to, so only the
            // window can say what reached the platform. Answered without a
            // frame, from the slot the request names (second review G24).
            "app.imeArea" => {
                send(result(serde_json::json!({"area": self.slots[i].ime.area()})));
                return;
            }
            // **`app.copy` is the window's** — M80/T80.4. A drive's Ctrl+C
            // reaches the session as an `input.key`, and only a real
            // `KeyboardInput` goes through `clipboard_shortcut`, so a drive
            // could never copy. This is the copy that shortcut makes: the
            // session's selection onto the system clipboard, then read
            // back, so the reply says what reached the clipboard and not
            // only what was asked for. `copied` is `null` with nothing
            // selected (the clipboard is then left alone); `error` names a
            // clipboard that did not read back what was set.
            //
            // **The clipboard's text is not in the reply** (M92/T92.95,
            // R-g-robust-1): the endpoint has no authentication, and the
            // desktop's clipboard is not the window's to hand out. `matches`
            // says whether the read-back equals what was copied (`null`
            // with nothing copied, when nothing is read); `clipboard`, the
            // text itself, is added only for a run that set
            // FULGURITE_AGENT_CLIPBOARD=1 ([`agent_reads_clipboard`]).
            "app.copy" => {
                let copied = self.slots[i].session.copy();
                let set = copied.as_deref().is_some_and(|t| self.clipboard.set(t));
                let reads = agent_reads_clipboard();
                let clipboard = if copied.is_some() || reads { self.clipboard.get() } else { None };
                let matches = copied.as_deref().map(|t| clipboard.as_deref() == Some(t));
                let error = match &copied {
                    Some(t) if clipboard.as_deref() != Some(t.as_str()) => Some(format!(
                        "the system clipboard did not read back what was set (set: {set}, read: {})",
                        if clipboard.is_some() { "other text" } else { "nothing" }
                    )),
                    _ => None,
                };
                let mut r = serde_json::json!({"copied": copied, "matches": matches, "set": set, "error": error});
                if reads {
                    r["clipboard"] = serde_json::json!(clipboard);
                }
                send(result(r));
                return;
            }
            _ => {}
        }
        // **The session's methods, over its screen**: the window's backend,
        // or for the windowless session (M89/T89.6, G23) a 1×1 offscreen
        // canvas, so `ui.resolve`, `ui.getTree` and `app.diagnostics` — the
        // launcher's identity check — answer a daemon with no window open.
        let reads = Self::clipboard_reads(&self.config);
        let Win { slots, clipboard, windowless_screen, .. } = self;
        let slot = &mut slots[i];
        let mut menu_mask = None;
        // An input's latency runs from its arrival to the frame that
        // shows it (M60/T60.3): the present inside this request, and the
        // redraw asked for below, which journals it.
        if method.starts_with("input.") {
            slot.input_at.get_or_insert_with(Instant::now);
        }
        let (text, windows) = match slot.backend.as_deref_mut() {
            Some(backend) => {
                // What the request presents is counted (M93/T93.0,
                // R-g-close-74): `app.presents`' `in_requests`, and its
                // dropped presents with the loop's.
                let mut counted = (0, 0);
                let text = slot.session.agent(&rpc.req.to_string(), &mut backend::AsScreen(backend, &mut counted));
                slot.request_presents += counted.0;
                slot.presents.2 += counted.1;
                // **The requests the call left** — M88/T88.3, the agent
                // site: an `input.*` pumps and presents inside the request,
                // so a handler's request is answered here, from the frame
                // that call presented.
                (text, Self::serve_requests(&mut *slot.session, Some(backend), clipboard, reads))
            }
            None if key == windows::WINDOWLESS => {
                // Over the fonts the slot lent its session (M92/T92.26: by
                // the program's lender, or the shell's stack), so the
                // screen draws with what the session measures with.
                let font = slot.font.clone();
                let screen = windowless_screen
                    .get_or_insert_with(|| fulgurite_shell::session::Offscreen::new(1, 1, font.as_deref()));
                let text = slot.session.agent(&rpc.req.to_string(), screen);
                (text, Self::serve_requests(&mut *slot.session, None, clipboard, reads))
            }
            None => {
                send(serde_json::json!({
                    "jsonrpc": "2.0", "id": id, "error": {"code": -32603, "message": "no window yet"}
                }));
                return;
            }
        };
        let resp = serde_json::from_str(&text).unwrap_or_else(|e| {
            serde_json::json!({
                "jsonrpc": "2.0", "id": id,
                "error": {"code": -32603, "message": format!("the session answered malformed JSON: {e}")}
            })
        });
        // The request may have pumped a frame (an input does): place the
        // IME area it left before the reply goes, so the drive's next
        // `app.imeArea` reads it (M80/T80.5).
        if let Some(window) = slot.window.clone() {
            if slot.session.failed() {
                slot.ime.clear_area();
            } else {
                slot.place_ime(&window);
                menu_mask = slot.ask_menu_state();
            }
        }
        // **Window requests, before the reply** (M89/T89.3, second review
        // A19): a click that opened a window is answered `WindowOpened`
        // inside this drain, and **the reply says so**: `"opened"` lists
        // the keys this call's drain opened. It is the one observation
        // that can tell "inside the drain" from "later" — every read after
        // the reply converges: a read of the tree or the pixels because
        // this request already pumped, and a read of the journal because
        // it first takes the frame asked for below (R-g-close-57). The
        // loop does not idle between the two: a request queued behind
        // this one is served before any redraw.
        let mut resp = resp;
        // **The window's own feature, beside the shell's** — M92/T92.25:
        // `process.features` is the session's list (the shell's `cfg!`
        // set, perhaps a hot library's), and whether this binary reads the
        // test hooks is the window crate's to say. The launcher
        // requires it of every process it places (`scripts/live/launch.py`).
        if method == "app.diagnostics" && cfg!(feature = "test-hooks") {
            if let Some(f) = resp.pointer_mut("/result/process/features").and_then(|f| f.as_array_mut()) {
                f.push("test-hooks".into());
            }
        }
        // **What the window last told its input method** — M92/T92.52:
        // `ime_allowed`, `null` before the window opened (and for a
        // daemon's windowless session). The call is the window's, made
        // outside the session, so only the window can say what reached the
        // platform.
        if method == "app.diagnostics" {
            if let Some(r) = resp.get_mut("result").and_then(|r| r.as_object_mut()) {
                r.insert("ime_allowed".into(), serde_json::json!(self.slots[i].ime.allowed()));
                // M92/T92.53: the insets the window last set, physical px.
                r.insert("insets".into(), serde_json::json!(self.slots[i].insets));
            }
        }
        self.apply_menu_state(key, menu_mask);
        if !windows.is_empty() {
            let opened = self.window_requests(event_loop, key, windows);
            if let (false, Some(o)) = (opened.is_empty(), resp.as_object_mut()) {
                o.insert("opened".into(), opened.into());
            }
        }
        send(resp);
        if let Some(i) = self.slot_keyed(key) {
            self.ask_frame(i);
            self.slots[i].journal_owed = self.journal;
        }
    }

    /// **Draw now the frame an agent request asked for** and has not had
    /// (R-g-close-57): slot `i`'s redraw, or the windowless step, taken
    /// before a request that reads the journal ([`reads_journal`]).
    /// The redraw that was asked for is still queued, so it is marked as
    /// this window's own again: with nothing changed it presents nothing
    /// (M53/T53.4), as it would have had it come first.
    fn catch_up_journal(&mut self, event_loop: &ActiveEventLoop, i: usize) {
        if self.slots[i].key == windows::WINDOWLESS {
            if self.windowless_due {
                self.step_windowless(event_loop);
            }
            return;
        }
        if !self.slots[i].journal_owed {
            return;
        }
        let key = self.slots[i].key;
        self.redraw(event_loop, i);
        if let Some(j) = self.slot_keyed(key) {
            self.slots[j].own_redraw = true;
        }
    }
}

/// **The agent methods answered from the journal** -- what the frames
/// did, as opposed to what the tree or the screen holds now
/// (R-g-close-57). `ui.lastChange` and `ui.lastDamage` read the changes
/// and damage the journal recorded, `ui.waitSettled` whether the last
/// frame was still moving, and `app.perf` the frames' timings: each is
/// stale until the frame an earlier request asked for has been drawn.
/// Everything else reads the tree or the presented pixels, which a
/// request's own pump has already brought up to date.
#[cfg(feature = "agent")]
fn reads_journal(method: &str) -> bool {
    matches!(method, "ui.lastChange" | "ui.lastDamage" | "ui.waitSettled" | "app.perf")
}

impl Win {
    /// **Whether this window answers an application's clipboard read** —
    /// M92/T92.95 (R-g-robust-1, R-g-close-47): always, unless it serves
    /// an agent endpoint, and then only for a run that set
    /// `FULGURITE_AGENT_CLIPBOARD=1`.
    ///
    /// It follows whether an agent can observe the answer, not which call
    /// site drains the queue. The first form refused only the requests an
    /// agent's call left, and an application that reads on the frame
    /// after the press (a `tick`, a job's result) raised its read on a
    /// frame the window pumps, so the read was answered and the text
    /// reached the agent through the tree. Where the read came from cannot
    /// be told at the drain, so while an endpoint is served every
    /// application read is refused. A person's own Ctrl+V does not come
    /// through here (`keys::clipboard_shortcut` reads the clipboard
    /// itself), and a run without the variable has no endpoint.
    fn clipboard_reads(config: &Config) -> bool {
        #[cfg(feature = "agent")]
        {
            config.agent.is_none() || agent_reads_clipboard()
        }
        #[cfg(not(feature = "agent"))]
        {
            let _ = config;
            true
        }
    }

    /// **Answer every request the session holds** — M88/T88.3, seam S1
    /// (`docs/plan-platform-requests.md`). Called in two places: in
    /// `redraw` after the present-or-skip decision, and after every
    /// `Session::agent` call. Every request is answered before this
    /// returns, so none is pending at a swap.
    ///
    /// | request | answered from |
    /// |---|---|
    /// | `Screenshot` | `Backend::frame_rgba` — what the renderer drew, the frame on screen; `Refused(Unsupported)` from a backend that cannot read back |
    /// | `ClipboardWrite` | the payload `App::clip_for` gave, onto `kind` ([`Clipboard`]): `Written`, or `Refused(Failed)` when the platform did not take it (M88/T88.4) |
    /// | `ClipboardRead` | `kind` read as `format`: `Text`, `Html`, or (M88/T88.5) `Image` with scale 1, or `Refused(Empty)` when it holds nothing in that format (M88/T88.4) |
    ///
    /// **`Refused(Unsupported)`** for what this build or platform cannot
    /// do at all: any clipboard request without the `clipboard` feature
    /// ([`Clipboard::BUILT`]), an image without `clipboard-image`
    /// ([`Clipboard::HAS_IMAGE`]), and the primary selection where there
    /// is none ([`Clipboard::HAS_PRIMARY`]). **The primary selection
    /// carries text only**: HTML or an image written to or read from it
    /// is `Unsupported` — it is the select-to-copy buffer, which a reader
    /// pastes as text.
    /// A clipboard the build has but the machine did not give it
    /// ([`Clipboard::is_open`] false) answers `Refused(Failed)`.
    ///
    /// **The answers go to the same session that drained them, from that
    /// window's own renderer** (M89/T89.5): both drain sites pass the
    /// slot's session with the slot's backend, so a screenshot asked by a
    /// detail window is the detail's frame, never the primary's
    /// (`just windows-drive` phase 4). The clipboard is the process's one.
    ///
    /// **The window requests are returned, not answered** (M89/T89.3):
    /// `OpenWindow`, `CloseWindow`, `Close`, `Quit` and (T89.4) `Post` act
    /// on `Win` or another window's session, which
    /// this function does not hold, so the caller hands them to
    /// [`Win::window_requests`] before its own drain returns. Empty —
    /// no allocation — when there are none.
    ///
    /// **`backend` is `None` for the windowless session** (M89/T89.6): it
    /// has no renderer, so its `Screenshot` is `Refused(Unsupported)`.
    ///
    /// `reads` is whether a `ClipboardRead` may be answered:
    /// [`Win::clipboard_reads`], at every site that drains the queue
    /// (M92/T92.95, R-g-robust-1, R-g-close-47). An input the agent sent
    /// must not paste the desktop's clipboard into a field the agent then
    /// reads back, unless the run opted in.
    fn serve_requests(
        session: &mut dyn Session,
        mut backend: Option<&mut dyn Backend>,
        clipboard: &mut Clipboard,
        reads: bool,
    ) -> Vec<fulgurite::request::Request> {
        use fulgurite::request::{Answer, ClipFormat, ClipKind, Refusal, Request};
        use fulgurite_shell::request::Payload;
        let mut windows = Vec::new();
        for out in session.take_requests() {
            match out.request {
                r @ (Request::OpenWindow { .. }
                | Request::CloseWindow { .. }
                | Request::Close
                | Request::Quit
                | Request::Post { .. }) => {
                    windows.push(r);
                }
                Request::Screenshot { tag } => {
                    let scale = session.scale();
                    match backend.as_deref_mut().and_then(|b| b.frame_rgba()) {
                        Some((width, height, rgba)) => session.answer(tag, Answer::Image { width, height, scale, rgba }),
                        None => session.answer(tag, Answer::Refused(Refusal::Unsupported)),
                    }
                }
                Request::ClipboardWrite { tag, kind } => {
                    let primary = kind == ClipKind::Primary;
                    let landed = match (&out.payload, primary) {
                        _ if !Clipboard::BUILT || (primary && !Clipboard::HAS_PRIMARY) => Err(Refusal::Unsupported),
                        (Payload::Text(t), false) => Ok(clipboard.set(t)),
                        (Payload::Text(t), true) => Ok(clipboard.set_primary(t)),
                        (Payload::Html { html, alt }, false) => Ok(clipboard.set_html(html, alt)),
                        (Payload::Image { width, height, rgba }, false) if Clipboard::HAS_IMAGE => {
                            Ok(clipboard.set_image(*width, *height, rgba))
                        }
                        (Payload::Html { .. } | Payload::Image { .. }, _) => Err(Refusal::Unsupported),
                        // `Host::take_requests` answers a write with no
                        // payload itself; nothing reaches here without one.
                        (Payload::None, _) => Err(Refusal::Empty),
                    };
                    let a = match landed {
                        Ok(true) => Answer::Written,
                        Ok(false) => Answer::Refused(Refusal::Failed),
                        Err(why) => Answer::Refused(why),
                    };
                    session.answer(tag, a);
                }
                Request::ClipboardRead { tag, kind, format } => {
                    if !reads {
                        // An agent's input, and the run did not set
                        // FULGURITE_AGENT_CLIPBOARD=1: the clipboard is not
                        // this endpoint's to read.
                        session.answer(tag, Answer::Refused(Refusal::Unsupported));
                        continue;
                    }
                    let primary = kind == ClipKind::Primary;
                    let unsupported = !Clipboard::BUILT
                        || (format == ClipFormat::Image && !Clipboard::HAS_IMAGE)
                        || (primary && (!Clipboard::HAS_PRIMARY || format != ClipFormat::Text));
                    if unsupported {
                        session.answer(tag, Answer::Refused(Refusal::Unsupported));
                        continue;
                    }
                    if !clipboard.is_open() {
                        session.answer(tag, Answer::Refused(Refusal::Failed));
                        continue;
                    }
                    if format == ClipFormat::Image {
                        match clipboard.get_image() {
                            Some((width, height, rgba)) => {
                                session.answer(tag, Answer::Image { width, height, scale: 1.0, rgba: &rgba })
                            }
                            None => session.answer(tag, Answer::Refused(Refusal::Empty)),
                        }
                        continue;
                    }
                    let got = match (format, primary) {
                        (ClipFormat::Text, false) => clipboard.get(),
                        (ClipFormat::Text, true) => clipboard.get_primary(),
                        (_, _) => clipboard.get_html(),
                    };
                    match (got.as_deref(), format) {
                        (Some(t), ClipFormat::Text) => session.answer(tag, Answer::Text(t)),
                        (Some(h), _) => session.answer(tag, Answer::Html(h)),
                        (None, _) => session.answer(tag, Answer::Refused(Refusal::Empty)),
                    }
                }
                // `Request` is `#[non_exhaustive]` (M92/T92.23,
                // R-g-trait-8): a request the core gained and this host
                // has no arm for is **refused, not dropped**, when it
                // carries a tag to answer.
                other => {
                    if let Some(tag) = other.tag() {
                        session.answer(tag, Answer::Refused(Refusal::Unsupported));
                    }
                }
            }
        }
        windows
    }

    fn title_now(&self, i: usize) -> String {
        let t = self.slots[i].session.title();
        let t: &str = if t.is_empty() { self.config.title } else { &t };
        match self.title_prefix() {
            "" => t.to_string(),
            pre => format!("{pre}{t}"),
        }
    }

    /// What goes before the session's title: hot_ice's convention, the
    /// title says a build is running.
    fn title_prefix(&self) -> &'static str {
        #[cfg(feature = "hot")]
        if self.hot.as_ref().is_some_and(|h| h.reloader.building) {
            return "Reloading… ";
        }
        ""
    }

    /// **Whether slot `i`'s title changed**, asked after every frame without
    /// building it (M92/T92.68, R-g-desk-13): the session's title is
    /// borrowed when it is a constant, and compared in place with what the
    /// window shows. Only a change allocates, in [`Win::title_now`].
    fn title_changed(&self, i: usize) -> bool {
        let t = self.slots[i].session.title();
        let t: &str = if t.is_empty() { self.config.title } else { &t };
        let shown = &self.slots[i].shown.title;
        shown.strip_prefix(self.title_prefix()) != Some(t)
    }

    /// **`suspended`, without the event loop** (M92/T92.54), so a unit
    /// test drives what the platform's suspend does: each session is told
    /// [`Lifecycle::Suspended`](fulgurite_shell::program::Lifecycle) while
    /// its window is still there, then every slot's backend and window go.
    fn suspend_slots(&mut self) {
        self.tell_lifecycle(fulgurite_shell::program::Lifecycle::Suspended);
        self.suspended = true;
        for slot in &mut self.slots {
            if let Some(backend) = slot.backend.take() {
                suspend_backend(&mut slot.images, backend);
            }
            slot.window = None;
            // **And what it showed** (M98/T98.5, R-m-platform-5): the
            // window `open_window` makes next shows the default arrow and
            // no title, so a kept mirror would never tell it the I-beam
            // over the field the pointer rests on. Replaced whole.
            slot.shown = windows::Shown::default();
            #[cfg(feature = "a11y")]
            {
                slot.a11y = None;
            }
        }
    }

    /// **Every window whose backend's device is lost, onto the software
    /// canvas** — M92/T92.80 (R-g-gpu-2). Each such backend gives its images
    /// back and is dropped, which drops the shared context once the last
    /// one goes; the window keeps its winit window and its session, and is
    /// given a software backend for the same target (`Prefer::Software`, so
    /// neither a program's factory nor the GPU is asked) and a forced
    /// present, which the new surface draws whole. Windows opened later
    /// take the software canvas too ([`Win::gpu_lost`]).
    ///
    /// **Without the `software` feature there is nothing to move to**: the
    /// loop ends and `run` answers [`RunError::DeviceLost`].
    fn move_off_lost_device(&mut self, event_loop: &ActiveEventLoop) {
        self.gpu_lost = true;
        for slot in self.slots.iter_mut() {
            if !slot.backend.as_ref().is_some_and(|b| b.lost()) {
                continue;
            }
            let Some(old) = slot.backend.take() else { continue };
            let was = old.name().to_string();
            suspend_backend(&mut slot.images, old);
            let Some(window) = slot.window.clone() else { continue };
            let size = window.inner_size();
            let target = BackendTarget {
                window,
                width: size.width,
                height: size.height,
                font: slot.font.clone(),
                accept_cpu: false,
                gpu: self.config.gpu,
                diagnostic: self.config.diagnostic,
            };
            match pick_backend(&target, Prefer::Software, None, None, &mut self.gpu_share, self.config.diagnostic) {
                Some(b) => {
                    let (b, refused) = resume_backend(&mut slot.images, slot.session.shaders(), self.config.diagnostic, || b);
                    #[cfg(feature = "hot")]
                    if let Some(hot) = self.hot.as_mut() {
                        hot.refusals.installed(refused);
                    }
                    #[cfg(not(feature = "hot"))]
                    let _ = refused;
                    say!(self.config.diagnostic, "fulgurite: the GPU device was lost under {was}; the window moves to:");
                    say!(self.config.diagnostic, "fulgurite: {}", b.name());
                    slot.backend = Some(b);
                    slot.must_present = true;
                    slot.ask_redraw();
                }
                None => {
                    let e = RunError::DeviceLost { backend: was };
                    say!(self.config.diagnostic, "fulgurite: {e}");
                    self.failed.get_or_insert(e);
                    event_loop.exit();
                    return;
                }
            }
        }
    }

    /// **Tell every session a lifecycle step** — M92/T92.54 (R-g-mob-9):
    /// `Session::lifecycle`, which runs the program's hook at once; a hook
    /// that changed something asks its window for a frame. The windowless
    /// session is told too, and steps.
    fn tell_lifecycle(&mut self, l: fulgurite_shell::program::Lifecycle) {
        for i in 0..self.slots.len() {
            if self.slots[i].session.lifecycle(l) {
                if self.slots[i].key == windows::WINDOWLESS {
                    self.windowless_due = true;
                } else {
                    self.slots[i].ask_redraw();
                }
            }
        }
    }

    /// The sessions are told [`Lifecycle::Resumed`](fulgurite_shell::program::Lifecycle)
    /// once after a suspend, and never at launch (M92/T92.54).
    fn after_resume(&mut self) {
        if core::mem::take(&mut self.suspended) {
            self.tell_lifecycle(fulgurite_shell::program::Lifecycle::Resumed);
        }
    }

    /// Open every slot's window that is not open — the first `resumed`,
    /// and every one after a `suspended` (M47/T47.7).
    /// The windowless session (key 0, M89/T89.6) never gets one.
    ///
    /// **After a suspend, the sessions are told** (M92/T92.54): once the
    /// windows are back, so a hook that asks for a frame gets one. Not at
    /// launch, which is not a resume.
    fn resumed_impl(&mut self, event_loop: &ActiveEventLoop) {
        self.x11 = on_x11(event_loop);
        for i in 0..self.slots.len() {
            if self.slots[i].window.is_none() && self.slots[i].key != windows::WINDOWLESS {
                self.open_window(event_loop, i);
            }
        }
        self.after_resume();
        // M90/T90.7: the tray, once, at the first resume.
        self.start_tray();
    }

    /// **What an opened window says, kept by the slot and told to its
    /// session** — M99/T99.16. The size and insets are kept for every frame
    /// after (M95/T95.24, M92/T92.53), the theme for a swap (X11 answers
    /// `None` later), and the session is told through
    /// [`tell_window_state`], as a swapped-in one is.
    fn tell_opened(&mut self, i: usize, seen: Opened) {
        let slot = &mut self.slots[i];
        slot.size = seen.size;
        slot.insets = seen.insets;
        if seen.theme.is_some() {
            slot.theme = seen.theme;
        }
        let st = window_state(slot, seen.scale);
        tell_window_state(&mut *slot.session, &st);
    }

    /// Create slot `i`'s window and its backend, at the slot's size and
    /// on its preferred renderer: the program's `Config` for the primary,
    /// a window program's `WindowSpec` for the others (M89/T89.3).
    fn open_window(&mut self, event_loop: &ActiveEventLoop, i: usize) {
        let (width, height, _, backend) = self.slots[i].spec;
        let mut attrs = Window::default_attributes().with_title(self.title_now(i));
        // Under a forced scale the size is asked for in physical pixels,
        // so the logical size the program asked for is what it gets.
        attrs = match forced_scale() {
            Some(k) => attrs.with_inner_size(winit::dpi::PhysicalSize::new(
                (width as f64 * k as f64).round(),
                (height as f64 * k as f64).round(),
            )),
            None => attrs.with_inner_size(winit::dpi::LogicalSize::new(width as f64, height as f64)),
        };
        // Where it opens and whether it takes focus, for the live drives
        // (`hooks::place`; nothing in a build without `test-hooks`).
        // **Each later key opens 40 px further right and down**
        // (M89/T89.3), so a second window does not land exactly on the first.
        let attrs = hooks::place(attrs, 40 * self.slots[i].key.saturating_sub(windows::PRIMARY) as i32);
        // **Invisible until the adapter exists** (M54/T54.2): the
        // platform adapter must be built before the window is first shown.
        #[cfg(feature = "a11y")]
        let attrs = a11y::attributes(attrs, self.proxy.is_some());
        // **Refused, not a panic** (M92/T92.54): the loop ends and `run`
        // answers why.
        let window = match event_loop.create_window(attrs) {
            Ok(w) => Arc::new(w),
            Err(e) => {
                let refusal = RunError::Platform { call: "window", reason: e.to_string() };
                say!(self.config.diagnostic, "fulgurite: {refusal}");
                self.failed.get_or_insert(refusal);
                event_loop.exit();
                return;
            }
        };
        #[cfg(feature = "a11y")]
        if let Some(proxy) = self.proxy.clone() {
            self.slots[i].a11y = Some(a11y::Accessible::attach(event_loop, &window, proxy));
        }

        // What the window says of itself, told to the session before the
        // first frame (`Win::tell_opened`).
        let size = window.inner_size();
        let seen = Opened {
            scale: scale_of(&window),
            size: (size.width, size.height),
            insets: platform_insets(&window),
            theme: window.theme().map(|t| t == winit::window::Theme::Dark),
        };
        self.tell_opened(i, seen);
        let slot = &mut self.slots[i];

        // After a lost device every window takes the software canvas
        // (M92/T92.80), a resume's and a new one's alike.
        let prefer = if self.gpu_lost { Prefer::Software } else { Prefer::from_env(backend) };
        // **The target, built once from the window** (M83/T83.1): its raw
        // handles, its physical size and the slot's face. Every
        // constructor reads it and nothing else of the window.
        let size = window.inner_size();
        let target = BackendTarget {
            window: window.clone(),
            width: size.width,
            height: size.height,
            font: slot.font.clone(),
            accept_cpu: prefer == Prefer::Gpu,
            gpu: self.config.gpu,
            diagnostic: self.config.diagnostic,
        };
        let custom = self.config.backend_with.as_mut();
        let raster = self.config.renderer_with.as_mut();
        let share = &mut self.gpu_share;
        // **No backend, no window** (M92/T92.22): only a build without the
        // `software` feature can get here. The window just made is dropped
        // unshown, the loop ends, and `start` hands the error to `run`'s
        // caller. Before `resume_backend`, so the images stay in the slot.
        let Some(backend) = pick_backend(&target, prefer, custom, raster, share, self.config.diagnostic) else {
            let e = RunError::NoBackend { prefer };
            say!(self.config.diagnostic, "fulgurite: {e}");
            self.failed.get_or_insert(e);
            event_loop.exit();
            return;
        };
        let (backend, refused) = resume_backend(&mut slot.images, slot.session.shaders(), self.config.diagnostic, || backend);
        // Counted for `app.reloads` where a reloader exists; never the bar
        // (`hot::Refusals::installed`, M100/T100.34).
        #[cfg(feature = "hot")]
        if let Some(hot) = self.hot.as_mut() {
            hot.refusals.installed(refused);
        }
        #[cfg(not(feature = "hot"))]
        let _ = refused;
        say!(self.config.diagnostic, "fulgurite: {}", backend.name());
        slot.backend = Some(backend);
        // **Nothing is focused yet, so no input method** — M92/T92.52
        // (R-g-desk-4, R-g-mob-4). This was `set_ime_allowed(true)` for
        // the window's whole life (T14.8), which let an active engine
        // compose over a focused button and, on Android and iOS, asked for
        // the soft keyboard at launch. `place_ime` allows it while a node
        // with a caret has focus.
        slot.ime.open(&*window);
        // Ask for the first frame explicitly: nothing else will.
        // redraw: the window's first frame, which nothing else asks for
        window.request_redraw();
        slot.window = Some(window);
    }

    /// One window event, **routed to its slot by `WindowId`** (M89/T89.1;
    /// a linear scan, the `windows` module doc). An id no slot owns — a
    /// window already closed — is dropped.
    fn window_event_impl(&mut self, event_loop: &ActiveEventLoop, id: WindowId, event: WindowEvent) {
        let Some(i) = self.slot_of(id) else { return };
        // The adapter sees every event first: it tracks focus and
        // geometry, and consumes nothing (M54/T54.2).
        #[cfg(feature = "a11y")]
        {
            let slot = &mut self.slots[i];
            if let (Some(a), Some(w)) = (slot.a11y.as_mut(), slot.window.as_ref()) {
                a.process_event(w, &event);
            }
        }
        // **The surface's size, kept before anything else answers the
        // event** (M95/T95.24): the panic screen's branch below redraws a
        // resize without reaching `window_event_unfailed`, and a size kept
        // only there left the screen, and the application after a retry,
        // at the old size (R-i-close-17).
        if let WindowEvent::Resized(size) = &event {
            self.slots[i].size = (size.width, size.height);
        }
        // **While a panic is shown** (M36 §2.2): close, resize and redraw
        // as ever; **R retries**; everything else is swallowed, so nothing
        // piles up in the queue to replay into the application on retry.
        // The decision is `panic_screen::while_failed`, tested per event
        // kind without a window (M91/T91.37).
        if self.slots[i].session.failed() {
            use panic_screen::WhileFailed;
            match panic_screen::while_failed(panic_screen::seen(&event)) {
                WhileFailed::Close => self.close_window(i),
                WhileFailed::Redraw => self.redraw(event_loop, i),
                WhileFailed::Retry => {
                    let slot = &mut self.slots[i];
                    slot.session.retry();
                    // The retry emptied the queue, and a failed session
                    // refused every post: hand the host the modifiers
                    // held now, which the screen kept current
                    // (M91/T91.37). `Host::retry` hands over the last
                    // ones the session refused as well (M95/T95.5,
                    // R-i-close-6), which is what carries them through
                    // `app.retry`; this re-post stays for R, and agrees.
                    slot.session.post(fulgurite::Event::Modifiers(slot.input.mods));
                    slot.ask_redraw();
                }
                WhileFailed::Swallow => {}
                // Where the pointer is, kept for the press after R
                // (M97/T97.8); the events are the session's, which a
                // failed one refuses, so none is posted.
                WhileFailed::Track => {
                    let slot = &mut self.slots[i];
                    let session = &slot.session;
                    let mut clicks = slot.clicks;
                    let _ = translate::window_input(&event, &mut slot.input, &mut clicks, |x, y| session.to_logical(x, y));
                }
                WhileFailed::Hold => {
                    if let panic_screen::Seen::ThemeChanged { dark } = panic_screen::seen(&event) {
                        self.slots[i].theme_held = Some(dark);
                        // The last seen, for a swap (M99/T99.16).
                        self.slots[i].theme = Some(dark);
                    }
                }
                // The window's own state — modifiers, scale, whether it
                // is seen — is kept current under the screen (M91/T91.37,
                // M95/T95.1): handled below as ever, and none of them
                // queues anything for the application.
                WhileFailed::Pass => return self.window_event_unfailed(event_loop, i, event),
            }
            return;
        }
        self.window_event_unfailed(event_loop, i, event)
    }

    /// A window event for a window that is not showing M36's screen —
    /// or one the screen passes through ([`panic_screen::WhileFailed::Pass`]).
    fn window_event_unfailed(&mut self, event_loop: &ActiveEventLoop, i: usize, event: WindowEvent) {
        match event {
            // **Closes this window** (M89/T89.3): the process ends only
            // when it is the primary ([`Win::close_window`]).
            WindowEvent::CloseRequested => self.close_window(i),

            WindowEvent::ScaleFactorChanged { scale_factor, .. } => {
                // A window can be dragged between monitors. A forced scale
                // (`FULGURITE_SCALE`) holds whatever the monitor says.
                let slot = &mut self.slots[i];
                slot.session.set_scale(forced_scale().unwrap_or(scale_factor as f32));
                // The size, once per change of scale (M95/T95.24): a
                // platform that changes the size with it sends `Resized`
                // as well, and one that does not has the old size right.
                if let Some(w) = &slot.window {
                    let size = w.inner_size();
                    slot.size = (size.width, size.height);
                }
                slot.ask_redraw();
            }

            // Input-method composition (T14.8). Not routed through
            // `translate`, because a composition step carries a string
            // and `Event` is `Copy` and 16 bytes — it reaches the
            // focused node through `Session::compose` instead.
            WindowEvent::Ime(ref ime) => {
                let slot = &mut self.slots[i];
                let changed = crate::ime::composition_of(ime).is_some_and(|c| slot.session.compose(c));
                if changed {
                    slot.input_at.get_or_insert_with(Instant::now);
                    slot.ask_redraw();
                }
            }

            // **Covered, or seen again** (M92/T92.67, R-g-desk-6). While
            // the platform says the window is fully covered, pacing stops
            // its animation (its timers still wake it) and no frame is
            // presented (`pacing::next`, `present_needed`): until then an
            // animating window presented at the display's rate for
            // nobody. Seen again, the whole surface is repainted and
            // presented, since what was presented last may be what the
            // server cleared. X11 reports it for a mapped window another
            // covers entirely, macOS for one occluded or minimised; an X11
            // window minimised is unmapped and told nothing, and winit
            // 0.30 reports nothing at all on Wayland or Windows. Those
            // windows still pace and present for nobody: an open limit
            // (M94/T94.22, R-h-platform-4, D5), not fixed.
            WindowEvent::Occluded(covered) => {
                let slot = &mut self.slots[i];
                slot.visible = !covered;
                if covered {
                    slot.occlusions += 1;
                } else {
                    slot.session.repaint_all();
                    slot.must_present = true;
                    slot.uncovered = true;
                    if let Some(w) = &slot.window {
                        // redraw: an uncover, which must present (`must_present`, M92/T92.67)
                        w.request_redraw();
                    }
                }
            }

            // A resize is the platform's: the surface was reallocated and
            // must be presented whatever the damage says (M53/T53.4).
            // The size was kept by `window_event_impl` (M95/T95.24).
            //
            // **Asked for, not drawn here** (M95/T95.23, R-i-platform-2):
            // the arm drew and presented at once, and the platform then
            // delivered its own `RedrawRequested` for the same resize (X11
            // asks for one with the Expose a resize brings, Wayland after a
            // configure), which is not the window's own, so it presented
            // the whole surface again. A request here folds into the
            // platform's: one frame, presented because of `must_present`.
            // An Expose the server sends in a read of its own still
            // presents once more, since winit 0.30 cannot tell it from a
            // real one; `just resize-cost` allows one present for each
            // (the owner's Q12, `docs/results-costs-m95d.md` T95.23).
            WindowEvent::Resized(_) => {
                let slot = &mut self.slots[i];
                slot.must_present = true;
                if let Some(w) = &slot.window {
                    // redraw: a resize, which must present (`must_present`, M95/T95.23)
                    w.request_redraw();
                }
            }
            WindowEvent::RedrawRequested => self.redraw(event_loop, i),

            // **A key X11 says is still held, as focus arrives**, is not
            // pressed again here (M94/T94.22, R-h-platform-3).
            ref event if translate::is_synthetic_press(event) => {}

            ref event if self.clipboard_shortcut(i, event) => {
                self.slots[i].ask_redraw();
            }

            // A key press, through the same function a test drives
            // (`keys::deliver_key`, M45/T45.0 item 10).
            WindowEvent::KeyboardInput { event: ref k, .. } => {
                let slot = &mut self.slots[i];
                let down = k.state == winit::event::ElementState::Pressed;
                if keys::deliver_key(&mut *slot.session, &k.logical_key, k.physical_key, k.text.as_deref(), down, slot.input.mods) {
                    slot.input_at.get_or_insert_with(Instant::now);
                    slot.ask_redraw();
                }
            }

            ref event => {
                let slot = &mut self.slots[i];
                // **An event that goes with a change of stacking presents**
                // (M53/T53.4). A window uncovered under the pointer gets
                // its EnterNotify and its Expose together, and winit
                // folds the expose's redraw into the one the enter asks
                // for — so without this, the frame the enter asked for
                // changed nothing, skipped its present, and left the
                // uncovered area as the server cleared it
                // (`just motion-present`'s expose case, first run).
                //
                // **Only on X11, and only the two that ask a frame
                // themselves** (M92/T92.67, R-g-desk-10). It forced a
                // whole-window present on every move, focus change and
                // crossing on every platform. A compositor (Wayland,
                // macOS, Windows) loses no window's pixels, and on X11 an
                // expose that comes alone is the platform's own redraw,
                // which presents (`pacing::present_needed`): only an event
                // that asks a frame of its own can fold the expose into it.
                // A move asks none (it posts nothing), nor does an
                // occlusion, and a pointer leaving goes with a cover, not
                // an uncover. `just motion-present` moves the window ten
                // times and asks for no present.
                if self.x11
                    && matches!(event, WindowEvent::CursorEntered { .. } | WindowEvent::Focused(_))
                {
                    slot.must_present = true;
                    if let Some(w) = &slot.window {
                        // redraw: an X11 change of stacking, which must present (`must_present`, M53/T53.4)
                        w.request_redraw();
                    }
                }
                if let WindowEvent::Focused(focused) = event {
                    keys::window_focus(&mut *slot.session, *focused);
                }
                // Kept for a swap (M99/T99.16): X11 answers `None` later.
                if let WindowEvent::ThemeChanged(t) = event {
                    slot.theme = Some(*t == winit::window::Theme::Dark);
                }
                let session = &slot.session;
                let t = translate::window_input(event, &mut slot.input, &mut slot.clicks, |x, y| session.to_logical(x, y));
                let any = t.events[0].is_some();
                if t.is_input {
                    slot.input_at.get_or_insert_with(Instant::now);
                }
                for ev in t.iter() {
                    slot.session.post(ev);
                }
                // **Paced like an animation** (M92/T92.67, R-g-desk-7): a
                // pointer's frame within an interval of the last present
                // waits for the rest of it, so a 1 kHz drag presents at the
                // display's rate and an isolated click at once.
                if any {
                    slot.ask_input_redraw(Instant::now());
                }
            }
        }
    }
}

/// **Whether the loop is on X11** (M92/T92.67): winit's own answer where
/// it is built with X11, and false everywhere else.
fn on_x11(event_loop: &ActiveEventLoop) -> bool {
    #[cfg(all(feature = "x11", unix, not(any(target_os = "macos", target_os = "ios", target_os = "android", target_os = "redox"))))]
    {
        use winit::platform::x11::ActiveEventLoopExtX11;
        event_loop.is_x11()
    }
    #[cfg(not(all(feature = "x11", unix, not(any(target_os = "macos", target_os = "ios", target_os = "android", target_os = "redox")))))]
    {
        let _ = event_loop;
        false
    }
}

/// A journal frame's cost: [`frame_times`], and the latency of the oldest
/// input it shows — taken from `input_at`, so the next frame measures
/// the next input (M60/T60.3).
pub(crate) fn journal_times(f: &Frame, input_at: &mut Option<Instant>) -> fulgurite_shell::session::FrameTimes {
    let mut t = frame_times(f);
    t.input_latency_ns = input_at.take().map(|at| at.elapsed().as_nanos() as u64);
    t
}

/// A presented frame's cost as the session's agent wants it — M48/T48.3.
///
/// A frame that presented nothing (a zero-sized surface) measured
/// nothing, so every stage is `None` rather than the zeros `Frame`'s
/// default holds: `app.perf` reports `null` for it, never `0`. Input
/// latency is not the frame's to know: [`journal_times`] adds it.
pub(crate) fn frame_times(f: &Frame) -> fulgurite_shell::session::FrameTimes {
    if f.frame_ns == 0 {
        return Default::default();
    }
    // **0 is "this frame ran no such pass", not a measurement** —
    // M53/T53.3–T53.4: a pump the idle fast path skipped lays out and
    // paints nothing, and `app.perf` reads a 0 as a stage nobody timed
    // (M48/T48.3). So it is `None`, and the percentiles are over frames
    // that ran the pass.
    let ran = |ns: u64| (ns > 0).then_some(ns);
    fulgurite_shell::session::FrameTimes {
        layout_ns: ran(f.layout_ns),
        paint_ns: ran(f.paint_ns),
        render_ns: Some(f.render_ns),
        present_ns: Some(f.present_ns),
        frame_ns: Some(f.frame_ns),
        damaged_px: Some(f.damaged_px),
        input_latency_ns: None,
        atlas_give_ups: f.atlas_give_ups,
    }
}

/// The damage regions a frame hands the backend, clamped to the
/// surface.
///
/// **A named function because it is the seam the gate asserts.**
/// `just test` excludes the wgpu crate and `just gpu-parity` is in
/// neither `test` nor `check`, so a gate written only there runs on
/// nobody's commit (M26/T26.12). This is where the shell decides what
/// the backend is given, it is in a crate `just test` builds, and
/// `tests/gpu_regions.rs` asserts it.
pub fn regions_for(
    d: fulgurite::retain::Damage,
    viewport: fulgurite::display::Rect,
) -> Vec<fulgurite::display::Rect> {
    d.regions(viewport).collect()
}

// ---- M32: running a described program ------------------------------

pub use fulgurite_shell::program::{application, daemon, KeyOutcome, Program};
/// A program's tray, declared as data (`Program::tray`) — M90/T90.6; shown
/// by this crate's `tray` feature, on Linux (M90/T90.7).
pub use fulgurite_shell::tray::TraySpec;

/// Open a window on a described program and run until it closes — M32.
///
/// An extension trait because the description lives in the shell
/// (`docs/plan-program.md` §2.4): a hot library must be able to build
/// one without linking a window system, and a shell test must be able to
/// call [`Program::host`] without one either.
pub trait Run {
    /// `Ok` when the windows closed or the application quit;
    /// [`RunError`] when a window could not be opened (M92/T92.22).
    ///
    /// On Android it opens nothing and answers [`RunError::NoActivity`]:
    /// a window there runs through `run_android`, which is compiled for
    /// Android only.
    fn run(self) -> Result<(), RunError>;

    /// **Run in an Android activity** — M92/T92.50 (R-g-mob-1): what
    /// `android_main` calls with the [`android::AndroidApp`] it received.
    /// Otherwise [`Run::run`]. See [`android`].
    #[cfg(target_os = "android")]
    fn run_android(self, app: android::AndroidApp) -> Result<(), RunError>;
}

#[cfg(not(feature = "hot"))]
impl<A: App + 'static, I: Invalidation + 'static, R: Retention + 'static> Run for Program<A, I, R> {
    fn run(self) -> Result<(), RunError> {
        run_program(self, |p| Box::new(Local::from_program(p, Policy)), None, Platform::default())
    }

    #[cfg(target_os = "android")]
    fn run_android(self, app: android::AndroidApp) -> Result<(), RunError> {
        run_program(self, |p| Box::new(Local::from_program(p, Policy)), None, Platform { app: Some(app) })
    }
}

/// With `hot`, a program's application must be `Reloadable`: the static
/// application runs at once and its kept state carries into the first
/// hot build when it lands (`docs/plan-window-reload.md` §2.1).
#[cfg(feature = "hot")]
impl<A: App + fulgurite::reload::Reloadable + 'static, I: Invalidation + 'static, R: Retention + 'static> Run
    for Program<A, I, R>
{
    fn run(self) -> Result<(), RunError> {
        let dir = self.source_root().and_then(hot::locate);
        if dir.is_none() {
            say!(self.diagnostic, "fulgurite: cannot find the application's crate — running without hot reload");
        }
        run_program(
            self,
            |p| {
                Box::new(
                    Local::from_program(p, Policy).with_saver(fulgurite_reload::hot::save::<A, I, R>),
                )
            },
            dir,
            Platform::default(),
        )
    }

    /// A phone has no compiler to rebuild with, so this runs the static
    /// application: hot reload is a desktop's.
    #[cfg(target_os = "android")]
    fn run_android(self, app: android::AndroidApp) -> Result<(), RunError> {
        run_program(
            self,
            |p| {
                Box::new(
                    Local::from_program(p, Policy).with_saver(fulgurite_reload::hot::save::<A, I, R>),
                )
            },
            None,
            Platform { app: Some(app) },
        )
    }
}

fn run_program<A: App + 'static, I: Invalidation + 'static, R: Retention + 'static>(
    program: Program<A, I, R>,
    session: impl FnOnce(Program<A, I, R>) -> Box<dyn Session>,
    hot: Option<std::path::PathBuf>,
    platform: Platform,
) -> Result<(), RunError> {
    // M61/T61.5: a `.lss` sheet is read from its file, and re-read when it
    // changes, in debug and `reload` builds — decided HERE, because the
    // shell is built without debug assertions in the dev profile
    // (`Program::live_lss`). A release window without `reload` never
    // calls it, so it links no `.lss` reader (kill rule K3,
    // `scripts/check_lss_release.sh`). Before `FULGURITE_SHOT`, so a shot is
    // the frame the window would draw.
    #[cfg(any(debug_assertions, feature = "reload"))]
    let program = program.live_lss();
    let mut program = program;
    // `FULGURITE_SHOT=frame.ppm`: one headless frame from the same `host()`
    // the window would drive, then exit. Every program gets it without
    // writing a `--shot` of its own, which is what let M32/T32.1 compare
    // an example's frame before and after its migration.
    //
    // **Behind `test-hooks` since M92/T92.25** (R-g-api-14), which narrows
    // M32's "every program": a build without the feature links no shot and
    // no profiler, and `start` refuses to run with the variable set.
    #[cfg(feature = "test-hooks")]
    if let Ok(path) = std::env::var("FULGURITE_SHOT") {
        let (w, h, page) = (program.width, program.height, program.page);
        let mut renderer = program.renderer_with.take();
        let font = fulgurite_shell::fonts::fonts_for(&program.font_source(), program.fonts_with.as_mut(), program.diagnostic);
        hooks::shot(program.host::<R, I>(), w, h, page, font, renderer.as_mut(), &path);
        return Ok(());
    }
    // **The same `host()` a `--shot` calls** — `Local::from_program` boots
    // through it — so the window and every headless frame are built by
    // one function, the property M32 exists for.
    let config = Config {
        title: "",
        width: program.width,
        height: program.height,
        page: program.page,
        backend: program.backend,
        gpu: program.gpu,
        palette: program.palette,
        images: program.images.take(),
        // M83/T83.2: taken once, here, from the static binary's program;
        // called on every `resumed` (`pick_backend`).
        backend_with: program.backend_with.take(),
        // M92/T92.46: the same, for a program's own renderer.
        renderer_with: program.renderer_with.take(),
        // M92/T92.26: the same, for a program's own fonts lender.
        fonts_with: program.fonts_with.take(),
        // take: once per run, before the loop; the address moves to the window
        agent: program.agent.take(),
        accessible: program.accessible,
        windows: program.window_table(),
        daemon: program.is_daemon(),
        // M90/T90.7: whether a tray exists is the static binary's, once.
        tray: program.has_tray(),
        diagnostic: program.diagnostic,
    };
    start(session(program), config, hot, platform)
}

/// The faces this process has parsed, for `app.fonts` — the shell's
/// fontdue stack's count, and nothing in a build without `fonts`, which
/// parses no face (M92/T92.26).
#[cfg(feature = "agent")]
fn parsed_faces() -> serde_json::Value {
    #[cfg(feature = "fonts")]
    {
        serde_json::json!(fulgurite_shell::text::faces_parsed())
    }
    #[cfg(not(feature = "fonts"))]
    {
        serde_json::json!([])
    }
}

/// **A slot takes the fonts its session was just lent** — after a hot
/// swap, when the new build's `Session::font_source` may name other faces,
/// another mode, or none this machine has. Whether they changed: the
/// caller then repaints all.
///
/// The backend is told whatever was lent, **`None` included** (M92/T92.16,
/// R-g-close-17). `Backend::set_font` took a stack, so this could pass on
/// a face and never its absence: a build that resolved to nothing left the
/// backend drawing the old face's glyphs into boxes its session had
/// measured with the block stand-in.
#[cfg(any(feature = "hot", test))]
fn relend(
    held: &mut Option<Arc<dyn fulgurite_shell::fonts::Fonts>>,
    lent: Option<Arc<dyn fulgurite_shell::fonts::Fonts>>,
    backend: Option<&mut (dyn Backend + '_)>,
) -> bool {
    if fulgurite_shell::fonts::same(held.as_ref(), lent.as_ref()) {
        return false;
    }
    if let Some(backend) = backend {
        backend.set_font(lent.clone());
    }
    *held = lent;
    true
}

// ---- M37: hot reload inside the window ------------------------------

/// **A window that rebuilds its application and swaps to it** — M37/T37.2
/// (`docs/plan-window-reload.md` §2.6).
///
/// A builder thread runs `cargo rustc --lib --crate-type cdylib` for the
/// application's crate whenever a watcher sees one of its sources change;
/// its outcome reaches the loop as a [`UserEvent`]; and the swap happens
/// at the next frame boundary, through [`fulgurite_reload::hot::Reloader`],
/// which keeps the running library when a build fails, is refused, or
/// panics while booting — and shows why, in a bar over the application.
#[cfg(feature = "hot")]
pub mod hot {
    use std::path::{Path, PathBuf};
    use std::sync::mpsc;

    use fulgurite::display::{Color, DisplayList};
    use fulgurite::retain::Damage;
    use fulgurite_reload::hot::{Crate, Reloader};
    use fulgurite_shell::session::{FrameSource, Session};

    use crate::UserEvent;

    /// The bar's colours: a dark red that no application page is, and
    /// text on it that reads (contrast ≥ 7:1 on `BAR`).
    pub const BAR: Color = Color(0x5c, 0x10, 0x14, 0xf0);
    pub const BAR_TEXT: Color = Color(0xff, 0xe4, 0xe1, 0xff);

    /// The bar's first line when a build or swap did not take.
    pub const FAILED: &str = "reload failed — the last good build is still running";
    /// …and when a swap took, but reset kept state that no longer fits
    /// (§2.4).
    pub const RESET: &str = "reloaded — kept state that no longer fits has its boot value";
    /// …and when a swap took, but the backend refused a shader of the new
    /// build's, whose brackets draw their fallback (M99/T99.18).
    pub const WARNED: &str = "reloaded — with warnings; the new build is running";

    /// Find the application's crate from the program's `source_root` —
    /// the compiler's spelling of its directory, relative to where cargo
    /// ran — by looking under the current directory and above the
    /// running binary.
    pub fn locate(source_root: &str) -> Option<PathBuf> {
        let root = Path::new(source_root);
        if root.is_absolute() {
            return root.join("Cargo.toml").exists().then(|| root.to_path_buf());
        }
        let mut bases: Vec<PathBuf> = Vec::new();
        if let Ok(d) = std::env::current_dir() {
            bases.push(d);
        }
        if let Ok(exe) = std::env::current_exe() {
            bases.extend(exe.ancestors().map(Path::to_path_buf));
        }
        bases.into_iter().map(|b| b.join(root)).find(|d| d.join("Cargo.toml").exists())
    }

    /// The crate to rebuild: features from `FULGURITE_HOT_FEATURES` (default
    /// `hot`), the profile this binary was built with ([`profile_of`]),
    /// and a target directory of its own beside the binary's
    /// (`target/reload`), so a library build never invalidates the running
    /// binary's artifacts.
    pub fn crate_at(dir: &Path) -> Result<Crate, String> {
        let features = std::env::var("FULGURITE_HOT_FEATURES").unwrap_or_else(|_| "hot".into());
        let exe = std::env::current_exe().ok();
        let target = exe
            .as_deref()
            .and_then(|e| e.parent().and_then(Path::parent).map(|t| t.join("reload")))
            .unwrap_or_else(|| dir.join("target").join("reload"));
        let profile = profile_of(exe.as_deref(), cfg!(debug_assertions));
        Crate::at(dir, &features, &profile, target)
    }

    /// **The cargo profile a binary at `exe` was built in** — M102/T102.16
    /// (`docs/plan-reload-hardening.md` T49.12): the directory cargo wrote
    /// it to, `debug` for `dev` and `release` for `release`, and a custom
    /// profile's own name when that directory sits in a cargo target
    /// directory (its parent holds `CACHEDIR.TAG`) — so a window built
    /// `--profile hot` rebuilds its library in `[profile.hot]`. Anywhere
    /// else (a binary copied out of `target/`), `dev` or `release` by
    /// `debug_assertions`, which is what this answered for every binary
    /// before T102.16, and a custom profile's window rebuilt its library
    /// in plain `release`.
    pub fn profile_of(exe: Option<&Path>, debug_assertions: bool) -> String {
        let fallback = if debug_assertions { "dev" } else { "release" };
        let Some(dir) = exe.and_then(Path::parent) else { return fallback.into() };
        // `cargo build --example` writes to `<profile>/examples/`.
        let dir = if dir.file_name().is_some_and(|n| n == "examples") { dir.parent().unwrap_or(dir) } else { dir };
        match dir.file_name().and_then(|n| n.to_str()) {
            Some("debug") => "dev".into(),
            Some("release") => "release".into(),
            Some(name) if dir.parent().is_some_and(|t| t.join("CACHEDIR.TAG").is_file()) => name.into(),
            _ => fallback.into(),
        }
    }

    /// Start the builder thread. Each message on the returned sender asks
    /// for a build; **messages that arrive during a build coalesce into
    /// exactly one more**, because the thread drains the queue before it
    /// starts the next. **After each build the watch follows its
    /// dep-info** (M99/T99.17, [`Follow::dep_info`]), so a file the build
    /// read from outside the crate's directories is watched from then on.
    pub fn builder(krate: Crate, proxy: winit::event_loop::EventLoopProxy<UserEvent>, follow: Follow) -> mpsc::Sender<()> {
        let (tx, rx) = mpsc::channel::<()>();
        std::thread::spawn(move || {
            while rx.recv().is_ok() {
                while rx.try_recv().is_ok() {}
                if proxy.send_event(UserEvent::Building).is_err() {
                    return;
                }
                // Staged here, on this thread: reading, hashing and
                // copying a debug cdylib of over 100 MB froze the window
                // about 360 ms per build when the loop did it
                // (M94/T94.24, R-h-close-46).
                let staged = fulgurite_reload::hot::stage(krate.build());
                follow.dep_info(&dep_info_of(&krate), &krate.target_dir);
                if proxy.send_event(UserEvent::Built(staged)).is_err() {
                    return;
                }
            }
        });
        tx
    }

    /// Where cargo writes the dep-info of `krate`'s library: beside the
    /// library, with `.d` for its suffix.
    pub fn dep_info_of(krate: &Crate) -> PathBuf {
        krate.output().with_extension("d")
    }

    /// **What the hot watcher follows** — M99/T99.17 (R-n-reload-2, Q5
    /// (a)+(b)). Until T99.17 it watched `src/` and built only for a
    /// `.rs` file, so a shader read through `include_str!`, `build.rs`,
    /// `Cargo.toml` and a sibling crate never reached a running window.
    ///
    /// - **The crate's directory, child by child**: the root itself
    ///   non-recursively (its `Cargo.toml`, `build.rs`, a new top-level
    ///   directory), and each child directory recursively **but `target/`
    ///   and every dot-directory**, which get no watch at all. A recursive
    ///   watch on the root would put an inotify watch on every directory
    ///   under `target/`, where the fallback build directory is. A
    ///   top-level directory made later is registered when it appears.
    /// - **The crate's path dependencies**, from `cargo metadata` once at
    ///   start, watched the same way. For a crate of this workspace that
    ///   includes the framework's own crates: a build after editing one
    ///   is refused by the ABI stamp, which is intended (the window must
    ///   restart to take a framework edit).
    /// - **Every file the last build's dep-info names outside those**
    ///   (an `include_str!` of a file beside the crate), added after each
    ///   build. Nothing under the build's target directory is followed,
    ///   since a build script's output changes with every build.
    ///
    /// Any change to a watched file asks for a build, whatever its
    /// extension but `.lss`, which every hot session reads live (see
    /// `excluded`): cargo's fingerprint decides whether anything changed,
    /// and an unchanged library is dropped by its hash
    /// ([`Reloader::outcome`]). Editor temporaries (a name starting with
    /// `.` or ending in `~`) ask for none.
    #[derive(Clone, Default)]
    pub struct Follow {
        /// What the callback reads: locked briefly, never across a call
        /// into the watcher (whose own thread runs the callback).
        set: Shared<WatchSet>,
        /// The watcher, for registering more; only ever locked off the
        /// watcher's thread.
        /// The callback holds it weakly, so the watcher (which owns the
        /// callback) is dropped with the last `Follow`.
        watcher: Shared<Option<notify::RecommendedWatcher>>,
    }

    /// The directories and files a [`Follow`] watches.
    #[derive(Default, Debug)]
    struct WatchSet {
        /// The crate's directory and its path dependencies'.
        roots: Vec<PathBuf>,
        /// Files from dep-info, outside every root.
        files: std::collections::HashSet<PathBuf>,
        /// Directories watched, non-recursively, for those files.
        file_dirs: std::collections::HashSet<PathBuf>,
        /// Every directory registered, for a test to ask.
        registered: Vec<PathBuf>,
    }

    /// Whether `p`, under `root`, is in `target/` or a dot-directory at
    /// the root's top level, is itself an editor temporary, or is a
    /// `.lss` sheet.
    ///
    /// **A `.lss` asks for no build**: every hot session reads its sheet
    /// live (`Session::from_program` turns `Program::live_lss` on), so the
    /// running window already shows the edit, and a build would swap in a
    /// second copy of the same sheet -- which `just hot-window-drive`'s
    /// `lss` leg refuses, since it could not tell the live read from the
    /// new boot's. A later build compiles the edited sheet in anyway.
    fn excluded(root: &Path, p: &Path) -> bool {
        let temp = p
            .file_name()
            .and_then(|n| n.to_str())
            .is_some_and(|n| n.starts_with('.') || n.ends_with('~'));
        if temp || p.extension().is_some_and(|e| e == "lss") {
            return true;
        }
        let Ok(rel) = p.strip_prefix(root) else { return false };
        match rel.components().next() {
            Some(std::path::Component::Normal(first)) => {
                let first = first.to_string_lossy();
                first == "target" || first.starts_with('.')
            }
            _ => false,
        }
    }

    /// What one event asks: a build, and top-level directories to register.
    fn decide(set: &WatchSet, kind: &notify::EventKind, paths: &[PathBuf]) -> (Option<PathBuf>, Vec<PathBuf>) {
        use notify::EventKind;
        if !matches!(kind, EventKind::Modify(_) | EventKind::Create(_) | EventKind::Remove(_)) {
            return (None, Vec::new());
        }
        let mut build = None;
        let mut new_dirs = Vec::new();
        for p in paths {
            if set.files.contains(p) {
                build.get_or_insert_with(|| p.clone());
                continue;
            }
            let Some(root) = set.roots.iter().find(|r| p.starts_with(r)) else { continue };
            if excluded(root, p) {
                continue;
            }
            if matches!(kind, EventKind::Create(_)) && p.parent() == Some(root.as_path()) && p.is_dir() {
                new_dirs.push(p.clone());
            }
            build.get_or_insert_with(|| p.clone());
        }
        (build, new_dirs)
    }

    type Shared<T> = std::sync::Arc<std::sync::Mutex<T>>;

    /// Register `dir` with `watcher`, off the watcher's own thread, and
    /// note it in `set`.
    fn register(watcher: &std::sync::Mutex<Option<notify::RecommendedWatcher>>, set: &std::sync::Mutex<WatchSet>, dir: &Path, mode: notify::RecursiveMode) -> bool {
        use notify::Watcher;
        let ok = match watcher.lock() {
            Ok(mut w) => w.as_mut().is_some_and(|w| w.watch(dir, mode).is_ok()),
            Err(_) => false,
        };
        if ok {
            if let Ok(mut set) = set.lock() {
                set.registered.push(dir.to_path_buf());
            }
        }
        ok
    }

    impl Follow {
        fn register(&self, dir: &Path, mode: notify::RecursiveMode) -> bool {
            register(&self.watcher, &self.set, dir, mode)
        }

        /// Watch `root` as the type's rustdoc says: itself, and each child
        /// directory but the excluded ones. Whether the root is watched.
        fn add_root(&self, root: &Path) -> bool {
            if let Ok(mut set) = self.set.lock() {
                set.roots.push(root.to_path_buf());
            }
            if !self.register(root, notify::RecursiveMode::NonRecursive) {
                return false;
            }
            if let Ok(entries) = std::fs::read_dir(root) {
                for e in entries.flatten() {
                    let p = e.path();
                    if p.is_dir() && !excluded(root, &p) {
                        self.register(&p, notify::RecursiveMode::Recursive);
                    }
                }
            }
            true
        }

        /// **Follow a build's dep-info**: every file it names outside the
        /// roots and outside `target_dir` is watched from now on, through
        /// a non-recursive watch on its directory. A missing or unreadable
        /// file adds nothing.
        pub fn dep_info(&self, dep_info: &Path, target_dir: &Path) {
            let Ok(text) = std::fs::read_to_string(dep_info) else { return };
            let mut dirs = Vec::new();
            if let Ok(mut set) = self.set.lock() {
                for p in dep_info_paths(&text) {
                    let outside = !set.roots.iter().any(|r| p.starts_with(r)) && !p.starts_with(target_dir);
                    if !outside || set.files.contains(&p) {
                        continue;
                    }
                    if let Some(d) = p.parent() {
                        if set.file_dirs.insert(d.to_path_buf()) {
                            dirs.push(d.to_path_buf());
                        }
                    }
                    set.files.insert(p);
                }
            }
            for d in dirs {
                self.register(&d, notify::RecursiveMode::NonRecursive);
            }
        }

        /// The directories registered so far — for a test, which waits on
        /// a late registration with this rather than a sleep.
        pub fn registered(&self) -> Vec<PathBuf> {
            self.set.lock().map(|s| s.registered.clone()).unwrap_or_default()
        }
    }

    /// The paths a cargo dep-info file names: the right of the first `:`
    /// on each rule line, split at whitespace not escaped with `\`.
    /// Comment lines (`# env-dep:`) are skipped.
    fn dep_info_paths(text: &str) -> Vec<PathBuf> {
        let mut out = Vec::new();
        // line-break: a dep-info file is make rules cargo writes, one per `\n`.
        for line in text.lines() {
            if line.starts_with('#') {
                continue;
            }
            // The target is the left of the first `: ` (a Windows drive's
            // colon is followed by a separator, not a space).
            let Some(at) = line.find(": ").or_else(|| line.strip_suffix(':').map(|l| l.len())) else { continue };
            let rest = line.get(at + 1..).unwrap_or("");
            let mut cur = String::new();
            let mut chars = rest.chars().peekable();
            while let Some(c) = chars.next() {
                match c {
                    '\\' if chars.peek() == Some(&' ') => {
                        cur.push(' ');
                        chars.next();
                    }
                    c if c.is_whitespace() => {
                        if !cur.is_empty() {
                            out.push(PathBuf::from(std::mem::take(&mut cur)));
                        }
                    }
                    c => cur.push(c),
                }
            }
            if !cur.is_empty() {
                out.push(PathBuf::from(cur));
            }
        }
        out
    }

    /// The directories of `dir`'s crate's path dependencies, from `cargo
    /// metadata` (the dependency closure from the crate's own package, the
    /// crate itself left out). Empty when cargo cannot answer.
    fn path_dependencies(dir: &Path) -> Vec<PathBuf> {
        use fulgurite::reload::Value;
        let manifest = dir.join("Cargo.toml");
        let out = std::process::Command::new(std::env::var("CARGO").unwrap_or_else(|_| "cargo".into()))
            .args(["metadata", "--format-version", "1", "--manifest-path"])
            .arg(&manifest)
            .output();
        let Ok(out) = out else { return Vec::new() };
        if !out.status.success() {
            return Vec::new();
        }
        let Some(v) = fulgurite::reload::from_slice(&out.stdout) else { return Vec::new() };
        let empty = Vec::new();
        let packages = v.get("packages").and_then(Value::as_array).unwrap_or(&empty);
        let canon = |p: &Path| std::fs::canonicalize(p).unwrap_or_else(|_| p.to_path_buf());
        let own = canon(&manifest);
        // id -> (local, directory)
        let mut dirs = std::collections::HashMap::new();
        let mut me = None;
        for p in packages {
            let (Some(id), Some(m)) = (p.get("id").and_then(Value::as_str), p.get("manifest_path").and_then(Value::as_str)) else { continue };
            let m = canon(Path::new(m));
            if m == own {
                me = Some(id.to_string());
            }
            let local = p.get("source").is_none_or(Value::is_null);
            dirs.insert(id.to_string(), (local, m.parent().map(Path::to_path_buf)));
        }
        let Some(me) = me else { return Vec::new() };
        let nodes = v.get("resolve").and_then(|r| r.get("nodes")).and_then(Value::as_array).unwrap_or(&empty);
        let deps_of = |id: &str| -> Vec<String> {
            nodes
                .iter()
                .find(|n| n.get("id").and_then(Value::as_str) == Some(id))
                .and_then(|n| n.get("dependencies").and_then(Value::as_array))
                .map(|d| d.iter().filter_map(|x| x.as_str().map(str::to_string)).collect())
                .unwrap_or_default()
        };
        let mut seen = std::collections::HashSet::new();
        let mut queue = vec![me.clone()];
        let mut out = Vec::new();
        while let Some(id) = queue.pop() {
            for d in deps_of(&id) {
                if !seen.insert(d.clone()) {
                    continue;
                }
                // Only a path package's dependencies can be path packages.
                if let Some((true, Some(dir))) = dirs.get(&d) {
                    out.push(dir.clone());
                    queue.push(d);
                }
            }
        }
        out.retain(|d| *d != canon(dir));
        out
    }

    /// **Watch the crate, its path dependencies, and what its builds
    /// read** ([`Follow`]), and ask for a build on any change. The watcher
    /// lives in `follow`; dropping every clone of it stops the watch.
    /// Whether the crate's own directory is watched.
    pub fn watch(dir: &Path, build: mpsc::Sender<()>, follow: &Follow) -> bool {
        watch_with(dir, follow, move |_| {
            let _ = build.send(());
        })
    }

    /// [`watch`], with what asks for a build handed in: it is told the path
    /// that asked, which a test records.
    pub fn watch_with(dir: &Path, follow: &Follow, on_build: impl Fn(&Path) + Send + 'static) -> bool {
        let canon = |p: &Path| std::fs::canonicalize(p).unwrap_or_else(|_| p.to_path_buf());
        let dir = canon(dir);
        // Asked before any watch exists: `cargo metadata` may write the
        // crate's lock file.
        let deps = path_dependencies(&dir);
        let set = std::sync::Arc::clone(&follow.set);
        let weak = std::sync::Arc::downgrade(&follow.watcher);
        let w = notify::recommended_watcher(move |res: notify::Result<notify::Event>| {
            let Ok(ev) = res else { return };
            let (build, new_dirs) = match set.lock() {
                Ok(s) => decide(&s, &ev.kind, &ev.paths),
                Err(_) => return,
            };
            // Registered off this thread: the watcher answers a `watch`
            // call on the thread that runs this callback.
            for d in new_dirs {
                let (weak, set) = (weak.clone(), std::sync::Arc::clone(&set));
                std::thread::spawn(move || {
                    if let Some(w) = weak.upgrade() {
                        register(&w, &set, &d, notify::RecursiveMode::Recursive);
                    }
                });
            }
            if let Some(p) = build {
                on_build(&p);
            }
        });
        let Ok(w) = w else { return false };
        if let Ok(mut slot) = follow.watcher.lock() {
            *slot = Some(w);
        }
        if !follow.add_root(&dir) {
            return false;
        }
        for d in deps {
            follow.add_root(&d);
        }
        true
    }
    /// The window's reload state.
    pub struct Hot {
        pub reloader: Reloader,
        pub build: mpsc::Sender<()>,
        /// The error bar's measurer, from the first window's fonts
        /// (`Fonts::measurer`); `None` wraps by the block stand-in.
        pub metrics: Option<Box<dyn fulgurite::TextMeasure>>,
        /// The watch ([`Follow`]): the watcher lives in it, and the
        /// builder keeps a clone to follow each build's dep-info.
        pub _watcher: Follow,
        /// The shaders a swap and an install refused ([`Refusals`]).
        pub refusals: Refusals,
    }

    /// **What the shaders refused say, and who wrote it** — M100/T100.34
    /// (R-o-platform-3). The swap's record decides the bar's header
    /// ([`bar`]); a backend made at open, resume or a device-loss move adds
    /// to the installs' count, which `app.reloads` reports beside it and
    /// which never reaches the bar, since the warning the bar shows is the
    /// swap's. The fields are private to this module, so the swap
    /// ([`Refusals::swapped`]) and an install ([`Refusals::installed`]) are
    /// the only writes the compiler lets the loop make.
    #[derive(Debug, Default)]
    pub struct Refusals {
        swap: usize,
        installs: usize,
    }

    impl Refusals {
        /// A swap took: `refused` is every line its windows' backends
        /// answered (one per shader, once however many windows run the
        /// program). The count is the swap's, and the lines join the
        /// swap's warning, so the next swap replaces both.
        pub fn swapped(&mut self, warning: &mut Option<String>, refused: &[String]) {
            self.swap = refused.len();
            if !refused.is_empty() {
                let lines = refused.join("\n");
                // take: the swap's warning is rebuilt once per swap, not per frame
                *warning = Some(match warning.take() {
                    Some(kept) => format!("{kept}\n{lines}"),
                    None => lines,
                });
            }
        }

        /// A backend made at open, resume or a device-loss move refused
        /// `refused` shaders of the running build's (their lines went
        /// through the diagnostics hook).
        pub fn installed(&mut self, refused: usize) {
            self.installs += refused;
        }

        /// The last swap's refused shaders.
        pub fn swap(&self) -> usize {
            self.swap
        }

        /// Every install's refused shaders, added up.
        pub fn installs(&self) -> usize {
            self.installs
        }
    }

    /// **The bar's header and body**, or `None` when it is down: a failed
    /// build or swap, else the swap's warning, headed [`WARNED`] when that
    /// swap refused a shader and [`RESET`] when it reset kept state.
    pub fn bar(error: Option<&String>, warning: Option<&String>, refusals: &Refusals) -> Option<(&'static str, String)> {
        match (error, warning) {
            (Some(e), _) => Some((FAILED, e.clone())),
            (None, Some(w)) if refusals.swap > 0 => Some((WARNED, w.clone())),
            (None, Some(w)) => Some((RESET, w.clone())),
            _ => None,
        }
    }

    /// The session's frame with the error bar drawn over its foot — the
    /// last good build keeps running under it (rule 2). Copies the list,
    /// which is only while a failure is being shown.
    ///
    /// **It keeps the session it was built from** (M84/T84.6, A13/P2):
    /// it is not a separate screen but the running session's frame, so
    /// its images are that session's (`FrameSource::images` forwards).
    /// Answering `None` would blank every application-store image while
    /// the bar is up, and the bar's whole-surface damage repaints them
    /// all. `just hot-window-drive`'s failed-build step holds an
    /// application image's `ui.regionHash` under the bar.
    pub struct Barred<'a> {
        list: DisplayList,
        session: &'a mut dyn Session,
    }

    impl<'a> Barred<'a> {
        pub fn new(
            session: &'a mut dyn Session,
            head: &str,
            error: &str,
            w: u32,
            h: u32,
            metrics: &mut Option<Box<dyn fulgurite::TextMeasure>>,
        ) -> Barred<'a> {
            let src = session.list();
            // **A clone, never a field-by-field literal** (M82/T82.5,
            // adopting M83/T83.3's design): a literal written before a
            // store existed — `paths`, or the next one — compiles with
            // `..Default::default()` and leaves that store empty while the
            // commands still index into it, and the loader has no
            // `catch_unwind`. `just hot-window-drive`'s failed-build step
            // holds a path region's `ui.regionHash` under the bar.
            let mut list = src.clone();
            // The bar's own damage is the whole surface: the session's
            // damage was computed without it.
            let _ = session.take_damage_for_age(1);
            let (wf, hf) = (w as f32, h as f32);
            let px = 14.0 * session.scale();
            let lh = px * 1.4;
            let pad = 10.0 * session.scale();
            let avail = (wf - 2.0 * pad).max(1.0);
            let mut lines = Vec::new();
            lines.push(head.to_string());
            // line-break: cargo's output, one diagnostic line per `\n`; each is wrapped by `recover::wrap`, which breaks at the predicate.
            for l in error.lines().filter(|l| !l.trim().is_empty()).take(8) {
                let wrapped = match metrics.as_mut() {
                    Some(m) => fulgurite_shell::recover::wrap(l, avail, px, &mut **m),
                    None => fulgurite_shell::recover::wrap(l, avail, px, &mut fulgurite::cx::BlockMetrics),
                };
                lines.extend(wrapped);
            }
            lines.truncate(10);
            let bar_h = pad * 2.0 + lh * lines.len() as f32;
            let top = (hf - bar_h).max(0.0);
            list.rect([0.0, top, wf, hf], BAR);
            let mut y = top + pad;
            for (i, l) in lines.iter().enumerate() {
                let weight = if i == 0 { 700.0 } else { 400.0 };
                list.text_weighted([pad, y, pad + avail, y + lh], l, px, weight, BAR_TEXT);
                y += lh;
            }
            Barred { list, session }
        }
    }

    impl FrameSource for Barred<'_> {
        fn list(&self) -> &DisplayList {
            &self.list
        }
        fn take_damage_for_age(&mut self, _age: u8) -> Damage {
            Damage::All
        }
        fn timings(&self) -> (u64, u64) {
            (0, 0)
        }
        /// The session's own: the last good build runs under the bar.
        fn images(&self) -> Option<&dyn fulgurite::ImageSource> {
            self.session.images()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// **The exit waits for a reply in flight** — M102/T102.11
    /// (R-g-close-76). A request held inside its handler, on the
    /// transport's own thread, is a reply not yet written: [`ended`]
    /// asked to wait no time must say so, and once the handler returns and
    /// its reply is read, must say every reply was written. Ordered by
    /// channels, not timed: the handler says when it holds the request and
    /// returns only when told. A window that served no agent waits for
    /// nothing. Injection (recorded in the commit): the drain removed from
    /// `ended`.
    #[cfg(feature = "agent")]
    #[test]
    fn the_exit_waits_for_a_reply_in_flight() {
        use std::io::{BufRead, Write};
        use std::sync::{mpsc, Arc, Mutex};
        let (entered, held) = (mpsc::channel::<()>(), mpsc::channel::<()>());
        let (tell, release) = (entered.0, Arc::new(Mutex::new(held.1)));
        let listener = fulgurite_agent::transport::bind("127.0.0.1:0").expect("bind");
        let addr = listener.local_addr().expect("addr");
        let handler = move |req: serde_json::Value| {
            let _ = tell.send(());
            let _ = release.lock().map(|r| r.recv());
            Some(serde_json::json!({ "jsonrpc": "2.0", "id": req["id"], "result": "held" }))
        };
        std::thread::spawn(move || fulgurite_agent::transport::serve(listener, handler));
        let mut s = std::net::TcpStream::connect(addr).expect("connect");
        s.write_all(b"{\"jsonrpc\":\"2.0\",\"id\":7,\"method\":\"app.quit\"}\n").expect("send");
        entered.1.recv().expect("the handler never ran");

        let (ok, held_now) = ended(None, true, std::time::Duration::ZERO);
        println!("a reply held in its handler: ended -> {ok:?}, drained {held_now:?} (want Some(false))");
        assert!(ok.is_ok());
        assert_eq!(held_now, Some(false), "the exit did not wait for the reply in flight");

        held.0.send(()).expect("release");
        let mut line = String::new();
        std::io::BufReader::new(&s).read_line(&mut line).expect("read the reply");
        let (_, written) = ended(None, true, std::time::Duration::from_secs(60));
        println!("reply read ({} B): drained {written:?} (want Some(true)); no agent: {:?} (want None)", line.len(), ended(None, false, std::time::Duration::ZERO).1);
        assert!(line.contains("held"), "the reply was not the held one: {line:?}");
        assert_eq!(written, Some(true), "every reply was written and the exit still reports one in flight");
        assert_eq!(ended(None, false, std::time::Duration::ZERO).1, None, "a window without an agent waited for one");
    }

    /// **The lifecycle reaches the application** — M92/T92.54
    /// (R-g-mob-9). A program with `on_lifecycle`, in the window's handler
    /// with no event loop: a launch tells it nothing, a suspend tells it
    /// `Suspended`, the resume after it `Resumed` once (a second resume
    /// with no suspend between says nothing), and the memory warning
    /// `LowMemory`. The counts are the hook's own, kept outside the
    /// application because a hook is a `fn`. Injection (recorded in the
    /// commit): `suspended` handing nothing to the sessions, as before
    /// T92.54.
    #[test]
    fn the_lifecycle_reaches_the_program_hook() {
        use fulgurite::prelude::*;
        use fulgurite_shell::program::{application, KeyOutcome, Lifecycle};
        use std::sync::atomic::{AtomicU32, Ordering};
        static SEEN: [AtomicU32; 3] = [AtomicU32::new(0), AtomicU32::new(0), AtomicU32::new(0)];

        #[derive(StaticTree, Default)]
        #[widget(column)]
        struct Ui {
            first: fulgurite_widgets::Label,
        }
        #[derive(DeriveApp, Default)]
        struct App {
            #[tree]
            ui: Ui,
        }
        fn hook(_: &mut App, l: Lifecycle) -> KeyOutcome {
            let k = match l {
                Lifecycle::Suspended => 0,
                Lifecycle::Resumed => 1,
                Lifecycle::LowMemory => 2,
            };
            SEEN[k].fetch_add(1, Ordering::SeqCst);
            KeyOutcome::Handled
        }
        let seen = || SEEN.each_ref().map(|a| a.load(Ordering::SeqCst));
        let program = application(App::default).on_lifecycle(hook);
        let mut win = Win::new(Box::new(Local::from_program(program, Policy)), Config::default());
        win.after_resume();
        let launch = seen();
        win.suspend_slots();
        let suspended = seen();
        win.after_resume();
        win.after_resume();
        let resumed = seen();
        win.tell_lifecycle(Lifecycle::LowMemory);
        let low = seen();
        println!(
            "[suspended, resumed, low memory] at launch {launch:?} (want [0, 0, 0]), after a suspend {suspended:?} \
             (want [1, 0, 0]), after two resumes {resumed:?} (want [1, 1, 0]), after a memory warning {low:?} \
             (want [1, 1, 1])"
        );
        assert_eq!(launch, [0, 0, 0], "a launch was told as a resume");
        assert_eq!(suspended, [1, 0, 0], "a suspend did not reach the program's hook");
        assert_eq!(resumed, [1, 1, 0], "the resume after a suspend was not told once");
        assert_eq!(low, [1, 1, 1], "a memory warning did not reach the program's hook");
    }

    /// **A suspend forgets what the dropped window showed** — M98/T98.5
    /// (R-m-platform-5). `suspend_slots` drops each slot's platform window
    /// and `open_window` makes a new one, which shows the default arrow
    /// and no title; a slot that kept its mirrors would never tell the new
    /// window an I-beam it already "showed". Every field of [`Shown`] is
    /// set first and asserted set, by its `Debug` text, so a field added
    /// to it fails here until this test gives it a value.
    #[test]
    fn a_suspend_forgets_what_the_dropped_window_showed() {
        use fulgurite::prelude::*;
        use fulgurite_shell::program::application;

        #[derive(StaticTree, Default)]
        #[widget(column)]
        struct Ui {
            first: fulgurite_widgets::Label,
        }
        #[derive(DeriveApp, Default)]
        struct App {
            #[tree]
            ui: Ui,
        }
        let mut win = Win::new(Box::new(Local::from_program(application(App::default), Policy)), Config::default());
        win.after_resume();
        let fresh = format!("{:?}", windows::Shown::default());
        let slot = &mut win.slots[0];
        slot.shown = windows::Shown { cursor: fulgurite::style::Cursor::Text, title: "shown".into() };
        let set = format!("{:?}", slot.shown);
        let fields = |t: &str| -> Vec<String> {
            let body = t.trim_start_matches("Shown { ").trim_end_matches(" }");
            body.split(", ").map(str::to_owned).collect()
        };
        let unset: Vec<_> = fields(&set).into_iter().zip(fields(&fresh)).filter(|(a, b)| a == b).map(|(a, _)| a).collect();
        assert!(unset.is_empty(), "setup: these mirrors hold a new window's value before the suspend: {unset:?}");
        win.suspend_slots();
        let after = format!("{:?}", win.slots[0].shown);
        println!("shown before the suspend {set}; after it {after} (want {fresh})");
        let kept: Vec<_> = fields(&after).into_iter().zip(fields(&fresh)).filter(|(a, b)| a != b).map(|(a, _)| a).collect();
        assert!(kept.is_empty(), "the slot kept what its dropped window showed: {kept:?}");
    }

    /// M92/T92.50 (R-g-close-56): the Android switch is one property per
    /// package, so a property set for one application turns no other's
    /// endpoint on, and a name that could reach outside the `debug.`
    /// namespace or name nothing has no property at all.
    #[cfg(feature = "agent")]
    #[test]
    fn the_android_switch_is_named_for_the_package() {
        let mine = agent_property("dev.fulgurite.mobile");
        let other = agent_property("dev.fulgurite.other");
        println!("dev.fulgurite.mobile -> {mine:?}; dev.fulgurite.other -> {other:?}");
        assert_eq!(mine.as_deref(), Some("debug.fulgurite.agent.dev.fulgurite.mobile"));
        assert_ne!(mine, other, "two packages share one switch");
        for bad in ["", "a b", "a/b", "a\n", "x=y"] {
            assert_eq!(agent_property(bad), None, "{bad:?} names a property");
        }
    }

    /// M92/T92.95 (R-g-robust-2): the program's address is a default, not
    /// a switch. A run with no `FULGURITE_AGENT_ADDR` serves nothing and
    /// says why; `default` serves the program's; an address serves that.
    #[cfg(feature = "agent")]
    #[test]
    fn an_endpoint_opens_only_for_a_run_that_asks() {
        let cases = [
            (None, None, None),
            (None, Some("127.0.0.1:9230"), None),
            (Some("default"), Some("127.0.0.1:9230"), Some("127.0.0.1:9230")),
            (Some("default"), None, None),
            (Some("127.0.0.1:7001"), Some("127.0.0.1:9230"), Some("127.0.0.1:7001")),
            (Some("127.0.0.1:7001"), None, Some("127.0.0.1:7001")),
        ];
        for (asked, program, want) in cases {
            let (got, note) = agent_choice(asked, program);
            println!("FULGURITE_AGENT_ADDR {asked:?}, Program::agent {program:?} -> {got:?}; {note:?}");
            assert_eq!(got.as_deref(), want, "asked {asked:?}, program {program:?}");
            // Whatever is not served, where something was named, is said.
            let named = asked.is_some() || program.is_some();
            assert_eq!(note.is_some(), got.is_none() && named, "asked {asked:?}, program {program:?}: {note:?}");
        }
    }

    /// M92/T92.95 (R-g-close-47): a window answers an application's
    /// clipboard read unless it serves an agent endpoint, and then only
    /// with the opt-in; the decision does not depend on the drain site.
    #[cfg(feature = "agent")]
    #[test]
    fn a_served_endpoint_refuses_every_application_read_without_the_opt_in() {
        let no_endpoint = Config { agent: None, ..Default::default() };
        let endpoint = Config { agent: Some("127.0.0.1:7001".into()), ..Default::default() };
        // FULGURITE_AGENT_CLIPBOARD is read from the environment; this
        // process must not have it.
        assert!(!agent_reads_clipboard(), "setup: FULGURITE_AGENT_CLIPBOARD=1 is set for the test");
        let (a, b) = (Win::clipboard_reads(&no_endpoint), Win::clipboard_reads(&endpoint));
        println!("no endpoint: reads {a} (want true, a person's paste); endpoint served: reads {b} (want false)");
        assert!(a, "a window with no endpoint refused an application's clipboard read");
        assert!(!b, "a window serving an endpoint answered an application's clipboard read without the opt-in");
    }

    /// A backend over a headless canvas: what `Software` does, minus the
    /// window. It is built at the surface's size, as `resumed` builds a
    /// real one from `window.inner_size()`, so its `resize` answers
    /// `false` until the surface changes.
    struct OffBackend(fulgurite_shell::session::Offscreen);
    impl Backend for OffBackend {
        fn resize(&mut self, w: u32, h: u32) -> bool {
            crate::surface::sync_size(&mut self.0.canvas, w, h)
        }
        fn present(&mut self, s: &mut dyn fulgurite_shell::session::FrameSource, p: Color, _t: Instant) -> Frame {
            use fulgurite_shell::session::Screen;
            self.0.present(s, p);
            Frame::default()
        }
        fn set_images(&mut self, _images: Box<dyn fulgurite::ImageSource>) {}
        fn take_images(&mut self) -> Option<Box<dyn fulgurite::ImageSource>> {
            None
        }
        fn invalidate_images(&mut self) {}
        fn set_font(&mut self, _fonts: Option<std::sync::Arc<dyn fulgurite_shell::fonts::Fonts>>) {}
        fn set_shaders(&mut self, _table: ShaderTable<'_>) -> Vec<String> {
            Vec::new()
        }
        fn fetch_rgba(&mut self) -> Option<(u32, u32, Vec<u8>)> {
            None
        }
        fn frame_rgba(&mut self) -> Option<(u32, u32, &[u8])> {
            Some((self.0.canvas.width, self.0.canvas.height, &self.0.canvas.pixels))
        }
        fn name(&self) -> &str {
            "offscreen"
        }
        fn lost(&self) -> bool {
            false
        }
    }

    /// **A build whose fonts resolve to nothing reaches the backend** —
    /// M92/T92.16, R-g-close-17.
    ///
    /// The swap's own step, minus the window: a slot holds the fonts its
    /// running session was lent, a new build's session is lent what its
    /// source resolves to, and [`relend`] passes that on. Three swaps: to a
    /// source naming a file that does not exist (no face), to an equal
    /// source (nothing to say), and back to a face.
    ///
    /// The backend records what it is told. Until T92.16
    /// `Backend::set_font` took a stack, so the first swap could not be
    /// passed on at all: the backend kept the old face while the session
    /// measured blocks, 0 calls where 1 is wanted.
    #[test]
    fn a_swap_to_a_source_with_no_face_tells_the_backend() {
        use fulgurite::{App as DeriveApp, StaticTree};
        use fulgurite_shell::fonts::{FaceRef, FontSource, Fonts};
        use fulgurite_shell::session::{Crashing, Local, Session};
        use fulgurite_widgets::ops::Label;

        #[derive(StaticTree, Default)]
        #[widget(column, spacing = 0.0)]
        struct Ui {
            #[widget_id("label")]
            label: Label<String>,
        }
        #[derive(DeriveApp, Default)]
        struct Demo {
            #[tree]
            ui: Ui,
        }
        fn boot() -> Demo {
            let mut a = Demo::default();
            a.ui.label.set("measured and drawn by one face, or by none".to_owned());
            a
        }
        /// Told `Some` (true) or `None` (false), in order.
        struct Told(Vec<bool>, OffBackend);
        impl Backend for Told {
            fn resize(&mut self, w: u32, h: u32) -> bool {
                self.1.resize(w, h)
            }
            fn present(&mut self, s: &mut dyn fulgurite_shell::session::FrameSource, p: Color, t: Instant) -> Frame {
                self.1.present(s, p, t)
            }
            fn set_images(&mut self, _images: Box<dyn fulgurite::ImageSource>) {}
            fn take_images(&mut self) -> Option<Box<dyn fulgurite::ImageSource>> {
                None
            }
            fn invalidate_images(&mut self) {}
            fn set_font(&mut self, fonts: Option<Arc<dyn Fonts>>) {
                self.0.push(fonts.is_some());
                self.1 .0.canvas.set_font(fonts.as_deref());
            }
            fn set_shaders(&mut self, _table: ShaderTable<'_>) -> Vec<String> {
                Vec::new()
            }
            fn fetch_rgba(&mut self) -> Option<(u32, u32, Vec<u8>)> {
                None
            }
            fn frame_rgba(&mut self) -> Option<(u32, u32, &[u8])> {
                self.1.frame_rgba()
            }
            fn name(&self) -> &str {
                "told"
            }
            fn lost(&self) -> bool {
                false
            }
        }

        let face = concat!(env!("CARGO_MANIFEST_DIR"), "/../fulgurite-shell/tests/fonts/DejaVuSans.ttf");
        assert!(std::path::Path::new(face).exists(), "setup: the committed face is not at {face}");
        let with_face = FontSource::listed(FaceRef::file(face), None);
        let no_face = FontSource::listed(FaceRef::file("/nonexistent/fulgurite-t92-16.ttf"), None);
        let session = |source: &FontSource| {
            Local::from_program(fulgurite_shell::program::application(boot).size(320, 60).fonts(source.clone()), Crashing)
        };
        let (w, h, page) = (320u32, 60u32, Color(255, 255, 255, 255));
        let label_w = |s: &Local<Demo, Crashing>| s.host.states[1].size.w;
        let ink = |b: &mut Told, s: &mut Local<Demo, Crashing>| {
            s.repaint_all();
            s.frame(16.0, w, h);
            b.present(s, page, Instant::now());
            b.1 .0.canvas.pixels.chunks_exact(4).filter(|p| p[..3] != [255, 255, 255]).count()
        };

        // The running build: a face, lent, and a backend drawing with it.
        let mut running = session(&with_face);
        let mut held = fulgurite_shell::fonts::lend(&mut running);
        assert!(held.is_some(), "setup: the committed face did not resolve");
        let mut backend = Told(Vec::new(), OffBackend(fulgurite_shell::session::Offscreen::new(w, h, held.as_deref())));
        assert!(backend.1 .0.canvas.has_font(), "setup: the backend starts without a face");
        let faced_ink = ink(&mut backend, &mut running);
        let faced_w = label_w(&running);

        // Swap 1: the new build's source resolves to no face.
        let mut next = session(&no_face);
        let lent = fulgurite_shell::fonts::lend(&mut next);
        assert!(lent.is_none(), "setup: a source naming a missing file resolved to a face");
        let changed = relend(&mut held, lent, Some(&mut backend));
        let block_ink = ink(&mut backend, &mut next);
        let block_w = label_w(&next);
        println!(
            "swap to no face: backend told {:?} (want [false], one call saying none); the label measures {block_w} px \
             (the face's {faced_w}); the canvas has a face: {} (want false); ink {block_ink} px (the face's {faced_ink})",
            backend.0,
            backend.1 .0.canvas.has_font()
        );
        assert!((block_w - faced_w).abs() > 4.0, "setup: the session measures the same with and without the face");
        assert!(changed, "a swap from a face to none was reported as no change");
        assert_eq!(backend.0, [false], "the backend was not told that the new build has no face");
        assert!(!backend.1 .0.canvas.has_font(), "the backend still draws the old face into boxes measured for blocks");
        assert!(held.is_none(), "the slot still holds the old build's fonts");

        // Swap 2: an equal source. Nothing is said, and nothing changes.
        let mut again = session(&no_face);
        let lent = fulgurite_shell::fonts::lend(&mut again);
        assert!(!relend(&mut held, lent, Some(&mut backend)), "an equal source was reported as a change");
        assert_eq!(backend.0, [false], "an equal source told the backend again");

        // Swap 3: back to a face.
        let mut back = session(&with_face);
        let lent = fulgurite_shell::fonts::lend(&mut back);
        assert!(relend(&mut held, lent, Some(&mut backend)), "a swap from none to a face was reported as no change");
        assert_eq!(backend.0, [false, true], "the backend was not told the face came back");
        let back_ink = ink(&mut backend, &mut back);
        println!("swap back to the face: backend told {:?}; ink {back_ink} px (the face's first frame {faced_ink})", backend.0);
        assert_eq!(back_ink, faced_ink, "the face's frame after two swaps is not its first frame");
        assert_ne!(block_ink, faced_ink, "setup: the block frame and the face's frame have the same ink");
    }

    /// The window's own sequence, minus the window, shared by the R-close-1
    /// and R-close-2 gates below: a session built from the program (whose
    /// `Host` starts at the program's *logical* size), `set_scale` as
    /// `open_window` does, a backend built at the surface's physical size
    /// as `resumed` does, then each redraw's [`fit_to_surface`], `frame`
    /// and `present`. A demo switch follows: a long, wrapping body becomes
    /// a short one, and the damaged frame is compared with a fresh canvas
    /// the same list is fully rendered into.
    ///
    /// `body_h` fixes the body's height by a sheet rule, shorter than its
    /// text (R-close-2). Answers the root's laid-out logical size, the
    /// pixels that differ from the full repaint, and their physical box.
    fn switch_against_a_full_repaint(k: f32, body_h: Option<f32>) -> (fulgurite::Size, usize, [u32; 4]) {
        use fulgurite::{App as DeriveApp, StaticTree};
        use fulgurite_shell::session::{Crashing, Local, Offscreen};
        use fulgurite_shell::software::Canvas;
        use fulgurite_widgets::ops::Label;

        #[derive(StaticTree, Default)]
        #[widget(column, spacing = 4.0)]
        struct Ui {
            #[widget_id("head")]
            head: Label<String>,
            #[widget_id("body")]
            body: Label<String>,
        }
        #[derive(DeriveApp, Default)]
        struct Demo {
            #[tree]
            ui: Ui,
        }
        const LONG: &str = "a long body that wraps over many lines and runs past the \
                            bottom of a window laid out at half its size, as the \
                            showcase's Label demo did, so its last lines are drawn \
                            where nothing will damage them again";
        fn boot() -> Demo {
            let mut a = Demo::default();
            a.ui.head.set("Label".to_owned());
            a.ui.body.set(LONG.to_owned());
            a
        }

        let (w, h) = (160u32, 120u32);
        let (pw, ph) = ((w as f32 * k) as u32, (h as f32 * k) as u32);
        let program = application(boot).size(w, h);
        let page = program.page;
        let mut s: Local<Demo, Crashing> = Local::from_program(program, Crashing);
        s.set_scale(k);
        if let Some(bh) = body_h {
            s.host.set_stylesheet(&[fulgurite::style::Rule::new(
                fulgurite::style::Selector::Id("body"),
                fulgurite::style::Patch::new().height(fulgurite::style::Length::Fixed(bh)),
            )]);
        }
        // The session's stack, lent to it and drawn with (M92/T92.10).
        let stack = fulgurite_shell::fonts::lend(&mut s);
        let mut backend = OffBackend(Offscreen::new(pw, ph, stack.as_deref()));
        let redraw = |s: &mut Local<Demo, Crashing>, b: &mut OffBackend| {
            fit_to_surface(b, s, pw, ph);
            s.frame(16.0, pw, ph);
            b.present(s, page, Instant::now());
        };
        redraw(&mut s, &mut backend);
        redraw(&mut s, &mut backend);

        // The quantity first: the root's laid-out size against the
        // surface's logical size.
        let root = s.host.states[0].size;
        println!(
            "root laid out {}x{} logical; surface {pw}x{ph} at scale {k} is {}x{} logical",
            root.w,
            root.h,
            pw as f32 / k,
            ph as f32 / k
        );
        if let Some(bh) = body_h {
            let body = fulgurite::style::index_of_wid(<Ui as fulgurite::Widget>::SUB_TABLE, "body").expect("#body");
            let full = fulgurite::TextMeasure::measure_weighted(
                &mut *stack.as_ref().expect("setup: a system face").measurer(1.0),
                LONG,
                16.0,
                400.0,
                s.host.states[body].size.w,
            );
            println!("#body is {} px tall; its text needs {} px", s.host.states[body].size.h, full.h);
            assert_eq!(s.host.states[body].size.h, bh, "setup: the sheet did not fix #body's height");
            assert!(full.h > bh * 2.0, "setup: the body's text fits its box, so nothing can overflow");
        }

        // The switch: the body becomes short, its node marked as a
        // handler's write would be.
        let before = backend.0.canvas.pixels.clone();
        s.host.app.ui.body.set("short".to_owned());
        assert!(s.host.invalidate("body"), "setup: #body was not marked");
        redraw(&mut s, &mut backend);
        let switched = before.chunks_exact(4).zip(backend.0.canvas.pixels.chunks_exact(4)).filter(|(a, b)| a != b).count();
        println!("the switch repainted {switched} px");
        assert!(switched > 0, "setup: the switch changed no pixel, so there is nothing to compare");

        // The same stack the `Offscreen` draws with, so only staleness
        // can differ.
        let mut full = match stack.as_deref() {
            Some(f) => Canvas::with_font(pw, ph, f),
            None => Canvas::new(pw, ph),
        };
        full.clear(page);
        s.host.render(&mut full);
        let damaged = &backend.0.canvas.pixels;
        let (mut n, mut bbox) = (0usize, [u32::MAX, u32::MAX, 0, 0]);
        for (i, (a, b)) in damaged.chunks_exact(4).zip(full.pixels.chunks_exact(4)).enumerate() {
            if a != b {
                let (x, y) = (i as u32 % pw, i as u32 / pw);
                n += 1;
                bbox = [bbox[0].min(x), bbox[1].min(y), bbox[2].max(x + 1), bbox[3].max(y + 1)];
            }
        }
        println!("damaged frame vs full repaint: {n} px differ (bound 0), physical box {bbox:?}");
        (root, n, bbox)
    }

    /// **R-close-1: a window opened at a scale lays out at its surface,
    /// and a frame it damages equals a full repaint**
    /// (`docs/results-review-26ff183.md` §8).
    ///
    /// Until R-close-1 the session was told the surface's size only when
    /// the backend's `resize` said it changed, and a backend built at that
    /// size never says so: the host laid out at half the window at scale
    /// 2, its list culled to the top-left quarter, and the overflowing
    /// body's ink below it was never redrawn. Every other scale test builds
    /// its `Host` at the physical size directly, so none could see it.
    #[test]
    fn a_window_opened_at_a_scale_lays_out_at_its_surface() {
        const K: f32 = 2.0;
        let (root, n, bbox) = switch_against_a_full_repaint(K, None);
        assert_eq!(n, 0, "the damaged frame differs from a full repaint by {n} px over {bbox:?}");
        assert_eq!(
            (root.w, root.h),
            (160.0, 120.0),
            "the session laid out at {}x{}, not at its surface's logical size",
            root.w,
            root.h
        );
    }

    /// **R-close-2: text in a box shorter than it leaves nothing stale**
    /// (`docs/results-review-26ff183.md` §8, D11).
    ///
    /// R-close-1's gate at scale 1, with the body fixed at 20 px: its
    /// wrapped lines ran past its box, retention damages only the box, so
    /// changing the text left the old lines below it on screen. A run is
    /// clipped to its rect now, which is what `Recording::text_run`'s
    /// damage assumes.
    #[test]
    fn text_in_a_box_shorter_than_it_leaves_nothing_stale() {
        let (_, n, bbox) = switch_against_a_full_repaint(1.0, Some(20.0));
        assert_eq!(n, 0, "the damaged frame differs from a full repaint by {n} px over {bbox:?}");
    }

    /// M92/T92.25: the dev-profile hint is given for a debug build of the
    /// rasteriser and for no other, and names both packages.
    #[test]
    fn the_dev_profile_hint_is_for_a_debug_rasteriser_only() {
        let (on, off) = (dev_profile_hint(true), dev_profile_hint(false));
        println!("debug rasteriser -> {on:?}; optimised -> {off:?}");
        assert_eq!(off, None, "a window whose rasteriser is optimised was told to fix its profile");
        let on = on.expect("a debug rasteriser gets no hint");
        assert!(on.contains("profile.dev.package.fulgurite-shell") && on.contains("profile.dev.package.fontdue"), "{on}");
    }

    /// M51/T51.1: the GPU backend's atlas give-up count survives the
    /// window's hand-off to the session, which is what `app.perf` reports.
    #[test]
    fn frame_times_carries_the_atlas_give_up_count() {
        let f = Frame { frame_ns: 1, atlas_give_ups: Some(7), ..Default::default() };
        let t = frame_times(&f);
        println!("Frame.atlas_give_ups {:?} -> FrameTimes.atlas_give_ups {:?}", f.atlas_give_ups, t.atlas_give_ups);
        assert_eq!(t.atlas_give_ups, Some(7));
        let sw = Frame { frame_ns: 1, ..Default::default() };
        assert_eq!(frame_times(&sw).atlas_give_ups, None, "the software canvas has no atlas");
    }

    /// M60/T60.3: a journal frame carries the latency of the input it
    /// shows, once — the next frame, with no input since, carries none.
    #[test]
    fn a_journal_frame_carries_its_inputs_latency_once() {
        let f = Frame { frame_ns: 1, ..Default::default() };
        let mut at = Some(Instant::now() - std::time::Duration::from_millis(5));
        let first = journal_times(&f, &mut at).input_latency_ns;
        let second = journal_times(&f, &mut at).input_latency_ns;
        println!("input 5 ms ago -> {first:?} ns (bound >= 5e6); the next frame -> {second:?} (want None)");
        assert!(first.is_some_and(|ns| ns >= 5_000_000), "the frame did not carry the input's latency");
        assert_eq!(second, None, "a frame with no new input reported one");
    }

    /// R7-F10: every period `Timers::every` accepts must give a control
    /// flow, not a panic, and an ordinary one must give its instant. The
    /// conversion is [`pacing::deadline`]'s; adding it to this loop's
    /// clock is the window's half (M92/T92.35).
    #[test]
    fn every_accepted_deadline_gives_a_control_flow() {
        let now = Instant::now();
        for ms in [f32::MAX, 1e30, 1e22, 1e20] {
            let flow = flow_for(at(now, pacing::deadline(Some(ms))));
            println!("deadline {ms:e} ms -> {flow:?}");
        }
        match flow_for(at(now, pacing::deadline(Some(120.0)))) {
            ControlFlow::WaitUntil(t) => {
                let got = t.duration_since(now).as_secs_f64() * 1000.0;
                println!("120 ms -> WaitUntil(now + {got:.3} ms) (bound 120 +- 1)");
                assert!((got - 120.0).abs() <= 1.0, "120 ms armed {got:.3} ms");
            }
            other => panic!("120 ms gave {other:?}, not WaitUntil"),
        }
        assert_eq!(flow_for(at(now, pacing::deadline(None))), ControlFlow::Wait, "no timer must wait without a deadline");
        assert_eq!(at(now, Some(std::time::Duration::MAX)), None, "a time no Instant holds must wait without one");
    }

    /// **M89/T89.2: which window a request names.** Absent is the
    /// primary; an open key is itself; a closed key, a non-key and a key
    /// past `u32` are `-32602` naming `app.windows`.
    #[cfg(feature = "agent")]
    #[test]
    fn a_request_names_its_window_or_is_refused_naming_app_windows() {
        let open = [windows::PRIMARY];
        let req = |w: Option<serde_json::Value>| {
            let mut r = serde_json::json!({"jsonrpc": "2.0", "id": 1, "method": "ui.getTree"});
            if let Some(w) = w {
                r["window"] = w;
            }
            r
        };
        let absent = window_named(&req(None), &open, windows::PRIMARY);
        let one = window_named(&req(Some(1.into())), &open, windows::PRIMARY);
        println!("absent -> {absent:?} (want Ok(1)); 1 -> {one:?} (want Ok(1))");
        assert_eq!(absent, Ok(windows::PRIMARY), "a request with no window member is the primary's");
        assert_eq!(one, Ok(1));
        for w in [serde_json::json!(7), serde_json::json!(0), serde_json::json!("1"), serde_json::json!(1u64 << 33)] {
            let got = window_named(&req(Some(w.clone())), &open, windows::PRIMARY);
            println!("window {w} -> {got:?} (want Err naming app.windows)");
            assert!(got.as_ref().is_err_and(|m| m.contains("app.windows")), "window {w} answered {got:?}");
        }
        assert_eq!(window_named(&req(Some(2.into())), &[1, 2], windows::PRIMARY), Ok(2), "an open second window is itself");
        // M89/T89.6: a daemon's absent member is its windowless session, 0.
        let daemon = window_named(&req(None), &[0, 1], windows::WINDOWLESS);
        println!("daemon, absent -> {daemon:?} (want Ok(0))");
        assert_eq!(daemon, Ok(windows::WINDOWLESS), "a daemon's default target is its windowless session");
    }

    // The present decision, the forced-present flags, the moving frame's
    // interval and the retry bound are `fulgurite::pacing`'s tests since
    // M92/T92.35, where the functions are.

    /// One pixel's worth of image source, so a backend's `set_images`
    /// can be seen to receive *something*.
    struct OnePixel;
    impl fulgurite::ImageSource for OnePixel {
        fn image(&self, _id: fulgurite::ImageId, _frame: u32) -> Option<(u32, u32, &[u8])> {
            Some((1, 1, &[255, 0, 0, 255]))
        }
    }

    /// A backend that records, in a log shared with the test, which
    /// backend was handed images; and keeps them. And, in a second log,
    /// which was handed the shader table (M83/T83.4).
    struct Fake {
        id: usize,
        log: std::rc::Rc<std::cell::RefCell<Vec<usize>>>,
        shaders: std::rc::Rc<std::cell::RefCell<Vec<usize>>>,
        images: Option<Box<dyn fulgurite::ImageSource>>,
    }
    impl Backend for Fake {
        fn resize(&mut self, _w: u32, _h: u32) -> bool {
            false
        }
        fn present(&mut self, _s: &mut dyn fulgurite_shell::session::FrameSource, _p: Color, _t: Instant) -> Frame {
            Frame::default()
        }
        fn set_images(&mut self, images: Box<dyn fulgurite::ImageSource>) {
            // Only a source that answers counts as images.
            if images.image(fulgurite::ImageId(0), 0).is_some() {
                self.log.borrow_mut().push(self.id);
            }
            self.images = Some(images);
        }
        fn take_images(&mut self) -> Option<Box<dyn fulgurite::ImageSource>> {
            self.images.take()
        }
        // Required since M84/T84.6; a fake caches nothing.
        fn invalidate_images(&mut self) {}
        fn set_font(&mut self, _fonts: Option<std::sync::Arc<dyn fulgurite_shell::fonts::Fonts>>) {}
        // Required since M83/T83.4. Every call is recorded: a build
        // without `shader` hands an empty table, and being handed it is
        // what this fake is for.
        // A fake numbered 100 or more refuses one shader (M99/T99.18).
        fn set_shaders(&mut self, _table: ShaderTable<'_>) -> Vec<String> {
            self.shaders.borrow_mut().push(self.id);
            if self.id >= 100 {
                vec![format!("fulgurite: shader \"fake{}\" refused; its brackets draw their fallback", self.id)]
            } else {
                Vec::new()
            }
        }
        // Required since M83/T83.1; a fake reads nothing back.
        fn fetch_rgba(&mut self) -> Option<(u32, u32, Vec<u8>)> {
            None
        }
        fn frame_rgba(&mut self) -> Option<(u32, u32, &[u8])> {
            None
        }
        fn name(&self) -> &str {
            "fake"
        }
        fn lost(&self) -> bool {
            false
        }
    }

    /// **R15-F6: a second `resumed` must still have the images.**
    ///
    /// `resumed` makes a new backend every time and hands it
    /// `config.images.take()`; there is no suspend handler, so the
    /// first backend's images go down with it and the second gets none.
    /// Driven here as resume, suspend, resume, printing what each backend
    /// was given. Until T47.7 the suspend was a bare drop, and backend #2
    /// printed `None`.
    ///
    /// **And every backend is handed the shader table** (M83/T83.4):
    /// `resume_backend` calls `Backend::set_shaders` on each one it makes,
    /// so the second resume's backend compiles the program's shaders as the
    /// first did. Printed as the backends that were handed it.
    /// **M88/T88.3: what `Win::serve_requests` answers, and to whom.**
    /// A screenshot from the backend's `frame_rgba` (its size, the
    /// session's scale), or `Refused(Unsupported)` from a backend that
    /// cannot read back; and the queue empty after one call. Setup
    /// landed: four requests were queued.
    ///
    /// **M88/T88.4 flipped the clipboard half** (T88.3 pinned both
    /// clipboard requests at `Refused(Unsupported)`): the clipboard is
    /// *asked* now. A platform clipboard cannot be exercised headless, so
    /// this hands `serve_requests` a [`Clipboard::closed`] one — a build
    /// that has a clipboard on a machine that gave it none — and the
    /// write and the text read answer `Refused(Failed)`, the platform
    /// failing, not `Unsupported`; HTML on the primary selection stays
    /// `Unsupported` (it carries text only). What reaches a real
    /// clipboard is `just tasks-drive`'s clipboard phase. **M88/T88.5**:
    /// an image read is `Refused(Failed)` from the closed clipboard with
    /// `clipboard-image` and `Unsupported` without it (`just gpu` runs this
    /// file's clippy with the feature; `just test` runs it without).
    #[test]
    fn serve_requests_answers_screenshots_and_asks_the_clipboard() {
        use fulgurite::prelude::*;
        use fulgurite::request::{Answer, Clip, ClipFormat, ClipKind, Refusal, Request, AnyRequests, Requests};
        use fulgurite_widgets::prelude::*;

        #[derive(StaticTree, Default)]
        #[widget(column, spacing = 0.0)]
        struct AskUi {
            a: Fixed,
        }
        #[derive(Default)]
        struct Ask {
            ui: AskUi,
            requests: Requests<8>,
            got: Vec<(u64, String)>,
        }
        impl App for Ask {
            type State = Self;
            fn state_mut(&mut self) -> &mut Self {
                self
            }
            type Tree = AskUi;
            type Msg = (u64, String);
            fn tree(&self) -> &AskUi {
                &self.ui
            }
            fn tree_mut(&mut self) -> &mut AskUi {
                &mut self.ui
            }
            fn requests(&mut self) -> Option<&mut AnyRequests> {
                Some(&mut self.requests)
            }
            fn clip_for(&mut self, _tag: u64) -> Option<Clip<'_>> {
                Some(Clip::Text("A"))
            }
            fn answered(tag: u64, a: Answer<'_>) -> Option<(u64, String)> {
                Some((
                    tag,
                    match a {
                        Answer::Image { width, height, scale, rgba } => format!("image {width}x{height} @{scale} {}", rgba.len()),
                        other => format!("{other:?}"),
                    },
                ))
            }
            fn apply(this: &mut Self, m: (u64, String)) -> bool {
                this.got.push(m);
                true
            }
        }
        struct Drawn([u8; 16]);
        impl Backend for Drawn {
            fn resize(&mut self, _w: u32, _h: u32) -> bool {
                false
            }
            fn present(&mut self, _s: &mut dyn fulgurite_shell::session::FrameSource, _p: Color, _t: Instant) -> Frame {
                Frame::default()
            }
            fn set_images(&mut self, _images: Box<dyn fulgurite::ImageSource>) {}
            fn take_images(&mut self) -> Option<Box<dyn fulgurite::ImageSource>> {
                None
            }
            fn invalidate_images(&mut self) {}
            fn set_font(&mut self, _fonts: Option<std::sync::Arc<dyn fulgurite_shell::fonts::Fonts>>) {}
            fn set_shaders(&mut self, _table: ShaderTable<'_>) -> Vec<String> {
                Vec::new()
            }
            fn fetch_rgba(&mut self) -> Option<(u32, u32, Vec<u8>)> {
                None
            }
            fn frame_rgba(&mut self) -> Option<(u32, u32, &[u8])> {
                Some((2, 2, &self.0))
            }
            fn name(&self) -> &str {
                "drawn"
            }
            fn lost(&self) -> bool {
                false
            }
        }

        let ask_with = |backend: &mut dyn Backend, reads: bool| {
            let host: Host<Ask, DefaultRetain> = Host::new(Ask::default(), 40, 40);
            let mut s = Local::from_host(host, "ask", Color(255, 255, 255, 255), Policy);
            for r in [
                Request::Screenshot { tag: 1 },
                Request::ClipboardWrite { tag: 2, kind: ClipKind::Clipboard },
                Request::ClipboardRead { tag: 3, kind: ClipKind::Primary, format: ClipFormat::Text },
                Request::ClipboardRead { tag: 4, kind: ClipKind::Primary, format: ClipFormat::Html },
                Request::ClipboardRead { tag: 5, kind: ClipKind::Clipboard, format: ClipFormat::Image },
            ] {
                assert!(s.host.app.requests.push(r), "setup: a request was refused");
            }
            Win::serve_requests(&mut s, Some(backend), &mut Clipboard::closed(), reads);
            let left = s.host.app.requests.len();
            // take: a test reads what the requests answered, once
            (std::mem::take(&mut s.host.app.got), left)
        };
        let ask = |backend: &mut dyn Backend| ask_with(backend, true);
        let unsupported = format!("{:?}", Answer::Refused(Refusal::Unsupported));
        let failed = format!("{:?}", Answer::Refused(Refusal::Failed));
        let (got, left) = ask(&mut Drawn([7; 16]));
        println!("drawn backend, closed clipboard: {got:?}; left on the queue {left} (want 0)");
        // Without the `clipboard` feature, or off X11, the build cannot do
        // it at all: Unsupported is then the right answer.
        let write = if Clipboard::BUILT { failed.clone() } else { unsupported.clone() };
        let primary = if Clipboard::HAS_PRIMARY { failed.clone() } else { unsupported.clone() };
        // M88/T88.5: an image read is asked of the clipboard only with
        // `clipboard-image`; without it the build cannot, Unsupported.
        let image = if Clipboard::HAS_IMAGE { failed.clone() } else { unsupported.clone() };
        assert_eq!(
            got,
            vec![(1, "image 2x2 @1 16".to_string()), (2, write), (3, primary), (4, unsupported.clone()), (5, image)],
            "a screenshot from frame_rgba; the clipboard asked (a closed one fails the write and the \
             read), and HTML on the primary selection Unsupported"
        );
        assert_eq!(left, 0, "serve_requests left a request on the queue");
        // M92/T92.95 (R-g-robust-1): the requests an agent's input left, in
        // a run without FULGURITE_AGENT_CLIPBOARD=1. Every read is refused
        // before the clipboard is asked (Unsupported, where a closed
        // clipboard asked answers Failed); the write still goes.
        let (got, _) = ask_with(&mut Drawn([7; 16]), false);
        println!("an agent's requests, no clipboard opt-in: {got:?}");
        let write = if Clipboard::BUILT { failed.clone() } else { unsupported.clone() };
        assert_eq!(
            got,
            vec![
                (1, "image 2x2 @1 16".to_string()),
                (2, write),
                (3, unsupported.clone()),
                (4, unsupported.clone()),
                (5, unsupported.clone())
            ],
            "a read an agent's input caused reached the clipboard"
        );
        let shaders = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
        let mut blind = Fake { id: 0, log: std::rc::Rc::default(), shaders, images: None };
        let (got, _) = ask(&mut blind);
        println!("backend that cannot read back: {:?}", got.first());
        assert_eq!(got.first(), Some(&(1, unsupported)), "a screenshot from a blind backend must be refused, not dropped");
    }

    #[test]
    fn a_second_resume_still_has_the_images() {
        let mut images: Option<Box<dyn fulgurite::ImageSource>> = Some(Box::new(OnePixel));
        let log = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
        let shaders = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
        let mut made = 0;
        for round in 1..=2 {
            let (backend, _) = resume_backend(&mut images, ShaderTable::EMPTY, |_| {}, || {
                made += 1;
                Box::new(Fake { id: round, log: log.clone(), shaders: shaders.clone(), images: None })
            });
            let given = log.borrow().contains(&round);
            println!("backend #{round} images: {}", if given { "Some" } else { "None" });
            // What `suspended` does with it.
            suspend_backend(&mut images, backend);
        }
        println!("backends handed the shader table: {:?} (of {made} made)", shaders.borrow());
        assert_eq!(made, 2, "setup: two backends were made");
        assert_eq!(*log.borrow(), vec![1, 2], "backend #2 was given no images");
        assert_eq!(*shaders.borrow(), vec![1, 2], "a backend resume made was not handed the shader table");
    }

    /// **M99/T99.18 (R-n-reload-5): a refusal at install reaches the
    /// hook.** A backend made at open or resume that refuses a shader:
    /// `resume_backend` says its line through the window's diagnostics
    /// hook and answers the count (`app.reloads` reports it in a hot
    /// window). It discarded the answer, and only the GPU's own stderr
    /// line, which a program's hook never sees, said anything. Setup: a
    /// backend that refuses nothing says nothing.
    #[test]
    fn a_refusal_at_install_reaches_the_hook() {
        static HEARD: std::sync::Mutex<Vec<String>> = std::sync::Mutex::new(Vec::new());
        fn hook(line: &str) {
            HEARD.lock().unwrap().push(line.to_string());
        }
        let shaders = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
        let mut counts = Vec::new();
        for id in [1, 100] {
            let (_, refused) = resume_backend(&mut None, ShaderTable::EMPTY, hook, || {
                Box::new(Fake { id, log: std::rc::Rc::default(), shaders: shaders.clone(), images: None })
            });
            counts.push(refused);
        }
        let heard = HEARD.lock().unwrap().clone();
        println!("refused per backend {counts:?} (want [0, 1]); the hook heard {heard:?}");
        assert_eq!(*shaders.borrow(), vec![1, 100], "setup: both backends were handed the table");
        assert_eq!(counts, vec![0, 1], "resume_backend did not answer what the backend refused");
        assert!(
            heard.len() == 1 && heard[0].contains("shader \"fake100\" refused"),
            "a refusal at install did not reach the diagnostics hook, naming the shader"
        );
    }

    /// **M89/T89.4: a post reaches its target, from its sender.** Window 1
    /// posts to window 2 (open) and to window 7 (never opened), with an
    /// `OpenWindow` between them that routing must ignore. Window 2 gets
    /// `Posted` with `from` 1 — the sender, so it can answer with a post of
    /// its own — and the post to 7 is dropped and counted. Setup: one
    /// delivery and one drop, both printed.
    #[test]
    fn route_requests_delivers_a_post_from_its_sender_and_drops_one_to_a_closed_key() {
        use fulgurite::request::{Answer, Request};
        use fulgurite::deferred::Descriptor;
        let desc = Descriptor::new(4, 2);
        let requests = [
            Request::Post { window: 2, desc },
            Request::OpenWindow { program: 1, tag: 5 },
            Request::Post { window: 7, desc: Descriptor::new(4, 3) },
        ];
        let r = windows::route_requests(1, &requests, &[1, 2]);
        println!("route_requests(from 1, open [1, 2]): deliver {:?}, dropped {:?}", r.deliver, r.dropped);
        assert_eq!(r.deliver.len(), 1, "setup: one post was to an open key");
        let (to, a) = r.deliver[0];
        assert_eq!(to, 2, "the post went to window {to}, not its target 2");
        assert_eq!(
            a,
            Answer::Posted { from: 1, desc },
            "the post reached window 2 with the wrong sender: want `from` 1, the window it was drained from"
        );
        assert_eq!(r.dropped, vec![7], "a post to a key no open window has was not dropped and counted");
        // The accept direction for the drop: once 7 is open, it is delivered.
        let r = windows::route_requests(1, &requests, &[1, 2, 7]);
        println!("route_requests(from 1, open [1, 2, 7]): deliver {:?}, dropped {:?}", r.deliver, r.dropped);
        assert_eq!(r.deliver.iter().map(|d| d.0).collect::<Vec<_>>(), vec![2, 7]);
        assert!(r.dropped.is_empty());
    }
}


/// **What a swap tells a session against what an open tells it** —
/// M99/T99.16 (R-i-platform-3). The loop's own handlers, driven without a
/// window: [`Win::tell_opened`], which `open_window` calls with what the
/// window says, and [`adoption`] and [`adopt_session`], which `swap_step`
/// hands `Reloader::swap_all`, with a scale handed in where `swap_step`
/// reads the window's. Each session is a real `Local` inside a recording
/// wrapper that forwards every `Session` and `FrameSource` method, from the
/// shell's one list (`tests/support/session_entries.rs`, M98/T98.4), and
/// logs the window-state calls with their arguments.
#[cfg(all(test, feature = "hot"))]
mod hot_tests {
    use super::*;
    use fulgurite::event::Mods;
    use fulgurite::prelude::*;
    use fulgurite::style::Palette;
    use fulgurite_shell::program::{application, KeyOutcome, Program};
    use fulgurite_shell::session::FrameSource;
    use std::sync::atomic::{AtomicU8, Ordering};
    use std::sync::{Arc, Mutex};

    include!("../../fulgurite-shell/tests/support/session_entries.rs");

    /// A session that logs the window-state calls it receives and forwards
    /// every call.
    struct Rec(Box<dyn Session>, Arc<Mutex<Vec<String>>>);

    impl Rec {
        fn note(&self, line: String) {
            self.1.lock().unwrap().push(line);
        }
    }

    macro_rules! rec_method {
        (post [mut] (ev: $t:ty) -> $r:ty) => {
            fn post(&mut self, ev: $t) -> $r {
                self.note(format!("post({ev:?})"));
                self.0.post(ev)
            }
        };
        (set_scale [mut] (scale: $t:ty) -> $r:ty) => {
            fn set_scale(&mut self, scale: $t) -> $r {
                self.note(format!("set_scale({scale})"));
                self.0.set_scale(scale)
            }
        };
        (resize [mut] (width: $t:ty, height: $u:ty) -> $r:ty) => {
            fn resize(&mut self, width: $t, height: $u) -> $r {
                self.note(format!("resize({width}, {height})"));
                self.0.resize(width, height)
            }
        };
        (set_insets [mut] (insets: $t:ty) -> $r:ty) => {
            fn set_insets(&mut self, insets: $t) -> $r {
                self.note(format!("set_insets({insets:?})"));
                self.0.set_insets(insets)
            }
        };
        (set_waker [mut] (waker: $t:ty) -> $r:ty) => {
            fn set_waker(&mut self, waker: $t) -> $r {
                self.note("set_waker".into());
                self.0.set_waker(waker)
            }
        };
        ($n:ident [ref] ( $($a:ident : $t:ty),* ) -> $r:ty) => {
            fn $n(&self, $($a: $t),*) -> $r {
                self.0.$n($($a),*)
            }
        };
        ($n:ident [mut] ( $($a:ident : $t:ty),* ) -> $r:ty) => {
            fn $n(&mut self, $($a: $t),*) -> $r {
                self.0.$n($($a),*)
            }
        };
    }

    macro_rules! rec_impl {
        (
            frame_source { $( $f:ident [$fk:ident] ( $($fa:ident : $ft:ty),* ) -> $fr:ty ; )* }
            session { $( $s:ident [$sk:ident] ( $($sa:ident : $st:ty),* ) -> $sr:ty ; )* }
        ) => {
            impl FrameSource for Rec {
                $( rec_method!($f [$fk] ( $($fa : $ft),* ) -> $fr); )*
            }
            impl Session for Rec {
                $( rec_method!($s [$sk] ( $($sa : $st),* ) -> $sr); )*
            }
        };
    }

    session_entries!(rec_impl);

    #[derive(StaticTree, Default)]
    #[widget(column)]
    struct Ui {
        first: fulgurite_widgets::Label,
    }
    /// The theme in a fresh field, as the book recommends for a theme
    /// constant: a swap boots it light.
    #[derive(DeriveApp, Default)]
    struct App {
        #[tree]
        ui: Ui,
        dark: bool,
    }

    /// The modifiers the last key reached the program's hook with, `+ 1`;
    /// 0 before any.
    static KEY_MODS: AtomicU8 = AtomicU8::new(0);

    fn on_theme(a: &mut App, dark: bool) -> KeyOutcome {
        a.dark = dark;
        KeyOutcome::Handled
    }

    fn on_key(_: &mut App, _: fulgurite::event::Key, mods: Mods) -> KeyOutcome {
        KEY_MODS.store(mods.0 + 1, Ordering::SeqCst);
        KeyOutcome::Handled
    }

    fn program() -> Program<App> {
        application(App::default)
            .size(200, 100)
            .page_from_palette()
            .palette_by(|a: &App| a.dark, |dark| if dark { Palette::DARK } else { Palette::LIGHT })
            .on_theme(on_theme)
            .on_key(on_key)
    }

    fn recorded() -> (Box<dyn Session>, Arc<Mutex<Vec<String>>>) {
        let log = Arc::new(Mutex::new(Vec::new()));
        (Box::new(Rec(Box::new(Local::from_program(program(), Policy)), log.clone())), log)
    }

    fn taken(log: &Arc<Mutex<Vec<String>>>) -> Vec<String> {
        std::mem::take(&mut *log.lock().unwrap())
    }

    /// **A window rebuilds its library in the profile it was built in**
    /// (M102/T102.16, `hot::profile_of`): `debug` is `dev`, `release` is
    /// `release`, `examples/` is its profile's, a custom profile's
    /// directory in a cargo target directory is that profile, and a binary
    /// outside one falls back on its debug assertions. The crate `crate_at`
    /// would build for `hot` writes to `<target>/hot/`.
    #[test]
    fn a_window_rebuilds_its_library_in_the_profile_it_was_built_in() {
        let root = std::env::temp_dir().join(format!("fulgurite-profile-of-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let target = root.join("target");
        for d in ["debug", "release/examples", "hot"] {
            std::fs::create_dir_all(target.join(d)).unwrap();
        }
        std::fs::write(target.join("CACHEDIR.TAG"), "Signature: 8a477f597d28d172789f06886806bc55\n").unwrap();
        std::fs::create_dir_all(root.join("elsewhere")).unwrap();
        let cases: [(&str, bool, &str); 6] = [
            ("target/debug/app", true, "dev"),
            ("target/release/app", false, "release"),
            ("target/release/examples/app", false, "release"),
            ("target/hot/app", false, "hot"),
            // Not a target directory: the debug assertions decide.
            ("elsewhere/app", false, "release"),
            ("elsewhere/app", true, "dev"),
        ];
        let mut wrong = Vec::new();
        for (exe, da, want) in cases {
            let got = hot::profile_of(Some(root.join(exe).as_path()), da);
            println!("profile_of({exe}, debug_assertions {da}) = {got} (want {want})");
            wrong.extend((got != want).then(|| format!("{exe}: {got}, not {want}")));
        }
        std::fs::create_dir_all(root.join("app")).unwrap();
        std::fs::write(root.join("app/Cargo.toml"), "[package]\nname = \"app\"\n").unwrap();
        let k = fulgurite_reload::hot::Crate::at(&root.join("app"), "", "hot", target.join("reload")).unwrap();
        println!("the `hot` crate's library: {}", k.output().display());
        let _ = std::fs::remove_dir_all(&root);
        assert!(wrong.is_empty(), "profiles read wrong: {wrong:?}");
        assert!(k.output().starts_with(target.join("reload").join("hot")), "the library is not under reload/hot: {}", k.output().display());
    }

    /// **A swapped-in session is told what an opened one is**: the same
    /// window-state calls, a dark page after a dark desktop, and a held
    /// Ctrl. The open: scale 2, 400x300 physical, a 10 px top inset, a
    /// dark theme, Ctrl held. The swap: the slot as the open left it, a
    /// fresh session booted light (its theme field is fresh) adopted into
    /// it. Each path's calls are logged and compared, the waker set aside
    /// (a headless slot has none, so the swap sets none).
    #[test]
    fn a_swap_tells_the_session_what_an_open_tells_it() {
        let (session, open_log) = recorded();
        let mut win = Win::new(session, Config::default());
        taken(&open_log);
        let page = |s: &mut dyn Session| {
            s.frame(0.0, 400, 300);
            s.page()
        };
        let light = Palette::LIGHT.page;
        let dark = Palette::DARK.page;
        assert_ne!(light, dark, "setup: the palettes' pages are one colour");
        win.slots[0].input.mods = Mods::CTRL;
        win.tell_opened(0, Opened { scale: 2.0, size: (400, 300), insets: [0, 10, 0, 0], theme: Some(true) });
        let opened = taken(&open_log);
        let opened_page = page(&mut *win.slots[0].session);

        // The swap: what `swap_step` hands `swap_all`.
        let adopt = adoption(&win.slots, |_| Some(2.0));
        let (mut swapped, swap_log) = recorded();
        assert_eq!(page(&mut *swapped), light, "setup: a fresh session does not boot light");
        taken(&swap_log);
        adopt_session(&adopt[0], &mut *swapped);
        let told: Vec<String> = taken(&swap_log).into_iter().filter(|c| c != "set_waker").collect();
        let swapped_page = page(&mut *swapped);
        KEY_MODS.store(0, Ordering::SeqCst);
        swapped.post(fulgurite::Event::Key { key: fulgurite::event::Key::Char('s'), down: true });
        swapped.frame(16.0, 400, 300);
        let key_mods = KEY_MODS.load(Ordering::SeqCst);
        println!("open told {opened:?}");
        println!("swap told {told:?}");
        println!(
            "page: open {opened_page:?}, after the swap {swapped_page:?} (dark {dark:?}, light {light:?}); \
             a key after the swap reached the hook with mods {:?} (want {:?})",
            key_mods.checked_sub(1).map(Mods),
            Mods::CTRL
        );
        assert_eq!(opened_page, dark, "setup: the open's dark theme did not reach the page");
        assert!(key_mods > 0, "setup: the key after the swap never reached the program's hook");
        for want in &opened {
            assert!(told.contains(want), "the swap's adopt did not tell the new session `{want}`: told {told:?}");
        }
        assert_eq!(told, opened, "the swap's adopt told the new session other calls than the open");
        assert_eq!(swapped_page, dark, "after the swap the page is {swapped_page:?}, not the dark desktop's");
        assert_eq!(key_mods - 1, Mods::CTRL.0, "a Ctrl held through the swap did not reach the new session");
    }

    /// **The bar's header comes from the swap that wrote its warning** —
    /// M100/T100.34 (R-o-platform-3). The sequences R9 names, through the
    /// calls the loop makes: `swap_step` hands a swap's refused lines to
    /// [`hot::Refusals::swapped`] with the reloader's warning, and
    /// `open_window` and `move_off_lost_device` hand an install's count to
    /// [`hot::Refusals::installed`]; [`hot::bar`] is what the frame draws.
    /// (a) A swap refuses `swatch`, then an open's backend compiles every
    /// shader: the header stays WARNED. (b) A swap resets kept state, then
    /// an open's backend refuses a shader: the header stays RESET and the
    /// body silent of it. Before T100.34 an install overwrote the swap's
    /// count, so (a) read RESET and (b) WARNED.
    #[test]
    fn the_bars_header_comes_from_the_swap_that_wrote_it() {
        let swatch = String::from("fulgurite: shader \"swatch\" refused; its brackets draw their fallback");
        let header = |w: &Option<String>, r: &hot::Refusals| hot::bar(None, w.as_ref(), r);
        // (a)
        let (mut warning, mut r) = (None, hot::Refusals::default());
        r.swapped(&mut warning, std::slice::from_ref(&swatch));
        let swapped = header(&warning, &r);
        r.installed(0);
        let opened = header(&warning, &r);
        println!(
            "(a) after the swap {:?}; after an open refusing 0: {:?}; app.reloads swap {} installs {}",
            swapped.as_ref().map(|b| b.0), opened.as_ref().map(|b| b.0), r.swap(), r.installs()
        );
        assert_eq!(swapped.as_ref().map(|b| b.0), Some(hot::WARNED), "setup: the refusing swap did not head the bar WARNED");
        assert!(swapped.as_ref().is_some_and(|b| b.1.contains("swatch")), "setup: the swap's warning does not name `swatch`");
        assert_eq!(
            opened.as_ref().map(|b| b.0), Some(hot::WARNED),
            "(a) an open whose backend refused nothing re-headed the swap's refusal: the body names `swatch`"
        );
        assert_eq!(r.swap(), 1, "(a) an install rewrote the swap's count");
        // (b)
        let reset = String::from("kept state that no longer fits: `count` has its boot value");
        let (mut warning, mut r) = (Some(reset.clone()), hot::Refusals::default());
        r.swapped(&mut warning, &[]);
        let swapped = header(&warning, &r);
        r.installed(1);
        let opened = header(&warning, &r);
        println!(
            "(b) after the swap {:?}; after an open refusing 1: {:?}; app.reloads swap {} installs {}",
            swapped.as_ref().map(|b| b.0), opened.as_ref().map(|b| b.0), r.swap(), r.installs()
        );
        assert_eq!(swapped, Some((hot::RESET, reset.clone())), "setup: the resetting swap did not head the bar RESET");
        assert_eq!(
            opened, Some((hot::RESET, reset)),
            "(b) an open's refusal headed a kept-state warning WARNED, with no shader in its body"
        );
        assert_eq!((r.swap(), r.installs()), (0, 1), "(b) the install's refusal is not counted apart from the swap's");
        // The accept direction: a later refusing swap still heads it WARNED.
        r.swapped(&mut warning, std::slice::from_ref(&swatch));
        assert_eq!(header(&warning, &r).map(|b| b.0), Some(hot::WARNED), "a refusing swap after an install is not WARNED");
    }

    /// **The slot keeps the last theme it saw**, which X11 does not answer
    /// again: an open that says nothing (X11) keeps the one a
    /// `ThemeChanged` told it, and the next swap carries it.
    #[test]
    fn a_slot_keeps_the_last_theme_it_saw() {
        let (session, _log) = recorded();
        let mut win = Win::new(session, Config::default());
        win.slots[0].theme = Some(true);
        win.tell_opened(0, Opened { scale: 1.0, size: (200, 100), insets: [0; 4], theme: None });
        let adopt = adoption(&win.slots, |_| Some(1.0));
        let theme = adopt[0].1.map(|st| st.theme);
        println!("an open on X11 after a dark ThemeChanged: the swap carries theme {theme:?} (want Some(Some(true)))");
        assert_eq!(theme, Some(Some(true)), "an open that said nothing forgot the theme the slot saw");
        // A windowless slot is told nothing of a window.
        let none = adoption(&win.slots, |_| None);
        assert!(none[0].1.is_none(), "a slot with no window was given a window's state");
    }
    /// **The watcher follows what the build reads** — M99/T99.17
    /// (R-n-reload-2, Q5 (a)+(b)). A temporary crate outside any
    /// workspace, `app`, with a path dependency `dep` beside it and a file
    /// `outside/shader.wgsl` its dep-info names: every write below must ask
    /// for at least one build (one write may raise several events), each
    /// waited for under a hang ceiling. Then `target/` and `.git/` are
    /// written, and a watched sentinel after them: inotify keeps order, so
    /// no request may arrive before the sentinel's. The paths that asked
    /// are recorded, which is how the sentinel's is told from another's.
    #[test]
    fn the_watcher_follows_what_the_build_reads() {
        use std::sync::mpsc;
        use std::time::Duration;
        let base = std::env::temp_dir().join(format!("fulgurite-watch-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        let app = base.join("app");
        let write = |p: &std::path::Path, text: &str| {
            std::fs::create_dir_all(p.parent().unwrap()).unwrap();
            std::fs::write(p, text).unwrap();
        };
        write(
            &app.join("Cargo.toml"),
            "[package]\nname = \"app\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\n[dependencies]\ndep = { path = \"../dep\" }\n\n[workspace]\n",
        );
        write(&app.join("build.rs"), "fn main() {}\n");
        write(&app.join("src/lib.rs"), "pub const S: &str = include_str!(\"shader.wgsl\");\n");
        write(&app.join("src/shader.wgsl"), "// v1\n");
        write(&app.join("target/x"), "0");
        write(&app.join(".git/x"), "0");
        write(&base.join("dep/Cargo.toml"), "[package]\nname = \"dep\"\nversion = \"0.1.0\"\nedition = \"2021\"\n");
        write(&base.join("dep/src/lib.rs"), "\n");
        write(&base.join("outside/shader.wgsl"), "// v1\n");
        let canon = |p: &std::path::Path| std::fs::canonicalize(p).unwrap();
        let (app_c, outside) = (canon(&app), canon(&base.join("outside/shader.wgsl")));
        let (tx, rx) = mpsc::channel::<std::path::PathBuf>();
        let follow = hot::Follow::default();
        let watching = hot::watch_with(&app, &follow, move |p| {
            let _ = tx.send(p.to_path_buf());
        });
        assert!(watching, "setup: the crate's directory could not be watched");
        let registered = follow.registered();
        println!("registered: {registered:?}");
        assert!(
            registered.iter().any(|d| d.ends_with("dep")),
            "setup: `cargo metadata` gave no path dependency, so `dep` is not watched: {registered:?}"
        );
        assert!(
            !registered.iter().any(|d| d.starts_with(app_c.join("target")) || d.starts_with(app_c.join(".git"))),
            "an excluded directory was registered: {registered:?}"
        );
        // The dep-info a build of `app` would write, naming the outside file.
        let d = app_c.join("target/reload/debug/libapp.d");
        write(&d, &format!("{}: {} {}\n", d.with_extension("so").display(), app_c.join("src/lib.rs").display(), outside.display()));
        follow.dep_info(&d, &app_c.join("target"));

        let drain = || while rx.try_recv().is_ok() {};
        // Only a request naming the file just written counts: a late event of
        // an earlier write (the control's, under load) arrives after `drain`
        // and was credited to the next case, which let a filtered
        // `src/shader.wgsl` read as asked (`just ci` at 33e30fde).
        let asked = |what: &str, p: &std::path::Path, text: &str| -> usize {
            drain();
            write(p, text);
            let want = canon(p);
            let (mut n, mut other) = (0, Vec::new());
            let until = std::time::Instant::now() + Duration::from_secs(10);
            while let Some(left) = until.checked_duration_since(std::time::Instant::now()) {
                let Ok(got) = rx.recv_timeout(left) else { break };
                if got == want {
                    n += 1;
                    while let Ok(more) = rx.try_recv() {
                        if more == want {
                            n += 1;
                        } else {
                            other.push(more);
                        }
                    }
                    break;
                }
                other.push(got);
            }
            println!("{what}: {n} build request(s) naming it (want >= 1; others {other:?})");
            n
        };
        let cases = [
            ("src/lib.rs (the control)", app.join("src/lib.rs"), "pub const S: &str = include_str!(\"shader.wgsl\");\n// 2\n"),
            ("src/shader.wgsl", app.join("src/shader.wgsl"), "// v2\n"),
            ("build.rs", app.join("build.rs"), "fn main() { }\n"),
            ("Cargo.toml", app.join("Cargo.toml"), "[package]\nname = \"app\"\nversion = \"0.1.1\"\nedition = \"2021\"\n\n[dependencies]\ndep = { path = \"../dep\" }\n\n[workspace]\n"),
            ("../dep/src/lib.rs (a path dependency)", base.join("dep/src/lib.rs"), "// 2\n"),
            ("../outside/shader.wgsl (from dep-info)", base.join("outside/shader.wgsl"), "// v2\n"),
        ];
        let mut missed = Vec::new();
        for (what, p, text) in &cases {
            if asked(what, p, text) == 0 {
                missed.push(*what);
            }
        }
        // A top-level directory made later: its creation asks, and it is
        // registered, so a file in it asks too.
        drain();
        std::fs::create_dir(app.join("assets")).unwrap();
        let assets = app_c.join("assets");
        let mut made = false;
        let until = std::time::Instant::now() + Duration::from_secs(10);
        while let Some(left) = until.checked_duration_since(std::time::Instant::now()) {
            match rx.recv_timeout(left) {
                Ok(got) if got == assets => {
                    made = true;
                    break;
                }
                Ok(_) => {}
                Err(_) => break,
            }
        }
        let until = std::time::Instant::now() + Duration::from_secs(10);
        while !follow.registered().iter().any(|d| d.ends_with("assets")) && std::time::Instant::now() < until {
            std::thread::sleep(Duration::from_millis(1));
        }
        let new_dir = asked("assets/image.png (a directory made later)", &app.join("assets/image.png"), "png");
        println!("assets/ made: asked {made}");
        if !made || new_dir == 0 {
            missed.push("assets/");
        }
        // Excluded: written first, then the sentinel.
        drain();
        write(&app.join("target/x"), "1");
        write(&app.join(".git/x"), "1");
        // A sheet the window reads live (see `excluded`).
        write(&app.join("src/app.lss"), "#a { width: 1; }\n");
        write(&app.join("src/lib.rs"), "pub const S: &str = include_str!(\"shader.wgsl\");\n// 3\n");
        let sentinel = app_c.join("src/lib.rs");
        let mut before = Vec::new();
        let mut seen = false;
        while let Ok(p) = rx.recv_timeout(Duration::from_secs(10)) {
            if p == sentinel {
                seen = true;
                break;
            }
            before.push(p);
        }
        // A late event of an earlier write may land here too; what may not
        // is one from an excluded directory.
        let excluded: Vec<_> =
            before
                .iter()
                .filter(|p| {
                    p.starts_with(app_c.join("target")) || p.starts_with(app_c.join(".git")) || p.extension().is_some_and(|e| e == "lss")
                })
                .collect();
        println!(
            "excluded: asked before the sentinel from target/, .git/ or a .lss {excluded:?} (want none; all before it {before:?}), \
             sentinel seen {seen}"
        );
        let _ = std::fs::remove_dir_all(&base);
        assert!(seen, "setup: the sentinel's write never asked for a build");
        assert!(missed.is_empty(), "these writes asked for no build: {missed:?}");
        assert!(excluded.is_empty(), "an excluded directory or a .lss asked for a build: {excluded:?}");
    }
}
