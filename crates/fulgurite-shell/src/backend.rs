//! What a backend must do to put a frame on screen —
//! `docs/plan-capabilities.md` T15.12, the second seam; moved here from
//! `fulgurite-winit` by M83/T83.1 (`docs/plan-gpu-extension.md`, D1 b).
//!
//! # Why this exists
//!
//! [`Renderer`](fulgurite::Renderer) was the seam M10a built, and it
//! is the right one: a renderer consumes a display list and never
//! appears in a widget signature. But it is only half of what a GPU
//! backend needs. The other half is the **surface** — acquiring
//! something to draw into, asking it how stale it is, and presenting it
//! — and until T15.12 that half was written directly against softbuffer
//! in the window crate's `Surface::present`.
//!
//! T15.12's survey found this and said so plainly: *"the work is two
//! seams, not one, and the second does not exist yet."* This is the
//! second one.
//!
//! # Why it takes a `FrameSource` and not a `Host<A>`
//!
//! Until M37 this trait was `Backend<A>`, because `present` took the
//! host itself — it needs two things from it at once, the display list
//! and `take_damage_for_age`. A window that reloads keeps its host in
//! the library, where the loader cannot name `A`
//! (`docs/plan-window-reload.md` §1), so the two things are now a trait,
//! [`FrameSource`](crate::session::FrameSource), which a `Host` and a session both are.
//!
//! # Why it lives in the shell
//!
//! Nothing in it names a window system: it needs [`FrameSource`](crate::session::FrameSource),
//! [`Color`](fulgurite::Color), `Instant`, [`ImageSource`](fulgurite::ImageSource),
//! the fonts object ([`Fonts`](crate::fonts::Fonts)) and [`Frame`](crate::backend::Frame), all shell or core types. In the window
//! crate it could only be *implemented* by code that also linked winit,
//! and a program's description (`Program`, here) could not name it, so a
//! custom renderer had no door (M83, "custom renderer injection"). Here,
//! a backend is built from a [`BackendTarget`](crate::backend::BackendTarget) — raw window handles plus
//! a size — and the shell still depends on no window or GPU crate:
//! `scripts/check_shell_headless.sh` counts the edges in `just static`.
//! `fulgurite-winit` re-exports every item, so
//! `fulgurite_winit::Backend` still resolves; its `Software`,
//! `GpuBackend`, `AsScreen` and `pick_backend` stay there, because they
//! hold softbuffer, wgpu or the window.
//!
//! **Not merged with [`Screen`](crate::session::Screen).** `Screen` is
//! the narrow view that crosses the `Session` ABI, and `Offscreen`
//! implements it with no images, no resize and no name; merging would
//! widen what the ABI stamp covers for no user.
//!
//! Behind `session`, as the session module is, because
//! [`FrameSource`](crate::session::FrameSource) and [`Fonts`](crate::fonts::Fonts) are;
//! `raw-window-handle` is optional under the same feature, so the shell's
//! default build gains no crate (`docs/results-shader.md` T83.1).
//!
//! # It names no font library
//!
//! Until M92/T92.16 `BackendTarget::font` and [`Backend::set_font`](crate::backend::Backend::set_font) took
//! the shell's fontdue stack, so every backend linked fontdue whatever it
//! drew text with (R-g-trait-3, R-g-text-4). They take the fonts object
//! now: a backend asks it for a painter ([`Fonts::painter`](crate::fonts::Fonts::painter), the core's
//! `TextPaint`) and draws through that (`docs/seams-decision.md` §5).

use std::sync::Arc;
use std::time::Instant;

use fulgurite::Color;
use raw_window_handle::{HasDisplayHandle, HasWindowHandle};

use crate::session::FrameSource;
use crate::fonts::Fonts;

/// What one presented frame cost, in nanoseconds.
///
/// The same fields `fulgurite_agent::FrameTiming` wants, without
/// depending on the agent crate — a window should not have to link the
/// agent to time itself, and the window crate maps one to the other
/// (`frame_times` there).
#[derive(Clone, Copy, Debug, Default)]
pub struct Frame {
    pub layout_ns: u64,
    pub paint_ns: u64,
    pub render_ns: u64,
    pub present_ns: u64,
    pub frame_ns: u64,
    /// Pixels the damage regions covered, or 0 for a frame that rendered
    /// nothing and was presented anyway (the window crate's
    /// `Surface::present`). **Physical** pixels, like the regions
    /// (M40/T40.1): before that the regions were logical and this counted
    /// them as physical, so it was short by the scale squared on a HiDPI
    /// display.
    pub damaged_px: u64,
    /// Pixels copied from the renderer's own frame into the surface's
    /// buffer, which follows the buffer's age while `damaged_px` follows
    /// the frame's damage (the window crate's `Surface::present`,
    /// M92/T92.66): a buffer of age 0 is copied whole and rastered only
    /// where something changed. 0 from a backend that draws into its
    /// target directly (the GPU's), and for a frame not presented.
    pub copied_px: u64,
    /// The frame was rendered and **did not reach the screen** — the
    /// surface was outdated, lost or timed out (M47/T47.4, R7-F7). The
    /// window asks for another frame on it, a bounded number of times in
    /// a row (the window crate's `present_retry`). From softbuffer too since
    /// M92/T92.54, when a call it makes fails.
    pub dropped: bool,
    /// How many frames the GPU renderer has drawn with glyphs or images
    /// missing because an atlas could not hold them, since it was made
    /// (`fulgurite_wgpu::AtlasStats::give_ups`, M51/T51.1). A running
    /// count, not this frame's; `None` from the software canvas, which has
    /// no atlas.
    pub atlas_give_ups: Option<u64>,
}

/// A window, as a backend needs it: its raw handles, shareable across
/// threads — M83/T83.1.
///
/// Blanket-implemented, so a winit `Window` (or any other window type with
/// both handles) is one. `softbuffer::Context::new`/`Surface::new` and
/// `fulgurite_wgpu::Gpu::for_window` all accept an
/// `Arc<dyn WindowHandles>`, because `raw-window-handle` 0.6 implements
/// both handle traits for `Arc<H: ?Sized>`. `Send + Sync` because wgpu's
/// safe surface constructor wants it, and `crates/*/src` may contain no
/// `unsafe` to reach the other one.
pub trait WindowHandles: HasWindowHandle + HasDisplayHandle + Send + Sync {}

impl<T: HasWindowHandle + HasDisplayHandle + Send + Sync + ?Sized> WindowHandles for T {}

/// What a backend is built from — one path for the built-in backends and
/// a program's own (M83/T83.1, T83.2).
///
/// The size is carried because raw handles have none: it is the window's
/// physical inner size when the target was made, and a backend's
/// [`Backend::resize`] corrects it before every present anyway.
#[derive(Clone)]
pub struct BackendTarget {
    pub window: Arc<dyn WindowHandles>,
    /// Physical pixels.
    pub width: u32,
    pub height: u32,
    /// The stack the window's session measures with — the one the window
    /// lent it (`Session::set_fonts`, M92/T92.10), in its program's mode
    /// (M81/T81.4). A backend that rasterises text with any other draws
    /// glyphs into boxes sized for a different face. `None` when the
    /// session's source resolved to no face, as the block stand-in
    /// measures. The fonts object, whose painter the backend draws with
    /// ([`Fonts::painter`], M92/T92.16).
    pub font: Option<Arc<dyn Fonts>>,
    /// Whether a CPU rasteriser such as llvmpipe counts as an adapter
    /// (M51/T51.2): `true` under `Prefer::Gpu` only.
    pub accept_cpu: bool,
    /// The program's GPU options (`Program::gpu`, M92/T92.81): what the
    /// GPU backend opens its device and configures its surface with. A
    /// backend that opens no device ignores them.
    pub gpu: crate::program::GpuOptions,
    /// Where the backend's own lines go — M98/T98.34 (R-m-platform-3):
    /// the program's diagnostic hook (`Program::on_diagnostic`), so a
    /// dropped present or the GPU's path-mask line reaches the program's
    /// log and not stderr behind its back.
    pub diagnostic: fn(&str),
}

/// One way of getting a frame onto a window.
///
/// Two implementations ship in `fulgurite-winit`: `Software` there,
/// and `GpuBackend` behind its `gpu` feature. The software one is the
/// default and the fallback, and it is not a lesser path — it is the
/// only path on a machine with no GPU, and the only path in the
/// embedded profile.
///
/// **The destination is opaque** (R-g-raster-12; `docs/seams-decision.md`
/// §6). The software canvas writes alpha 255 with every pixel and blends
/// straight sRGB over it, softbuffer presents no alpha, and the GPU
/// renderer clears to the page at full strength. So no backend here can
/// serve a transparent or layered surface: a premultiplied target would
/// need alpha-carrying row kernels, a premultiplied blur, and a surface
/// that presents the result, and none of the three is built.
///
/// **Every method that acts on what the backend holds is required**
/// (M83/T83.1). Once code outside this workspace implements the trait, a
/// forwarding wrapper is the likely implementor, and a wrapper that
/// inherited a provided body would act on itself instead of what it wraps
/// — `set_images` would drop every image in silence (`AGENT.md`: a
/// provided method is right for a leaf and wrong for a wrapper).
pub trait Backend {
    /// Match the backend's buffers to the window. Cheap and idempotent
    /// when the size has not changed; **whether it changed**, because
    /// that is when the host must be told too.
    fn resize(&mut self, width: u32, height: u32) -> bool;

    /// Render the frame `src` just built, and present it.
    fn present(&mut self, src: &mut dyn FrameSource, page: Color, frame_start: Instant) -> Frame;

    /// The presented window read back from the display server, when
    /// that is possible here.
    ///
    /// `None` means "not checkable", not "nothing was drawn" — the
    /// distinction `ui.screenshot { source: "surface" }` depends on.
    /// **Required since M83/T83.1**; it was provided as `None`.
    fn fetch_rgba(&mut self) -> Option<(u32, u32, Vec<u8>)>;

    /// Hand the renderer the application's image pixels.
    ///
    /// A backend that cannot resolve `Cmd::Image` is a real configuration
    /// — the SVG writer is one — and the contract `ImageSource` already
    /// states for a missing asset is "draw nothing, do not fail"; such a
    /// backend writes the no-op itself. **Required since M83/T83.1**: it
    /// was provided as a no-op, which is exactly what a forwarding wrapper
    /// that forgot to forward would do.
    fn set_images(&mut self, images: Box<dyn fulgurite::ImageSource>);

    /// Hand the image source back — M47/T47.7 (R15-F6).
    ///
    /// A window that is suspended drops its backend and makes a new one on
    /// the next `resumed`. The source is a trait object the backend owns,
    /// not a thing that can be cloned, so it must be **taken back** before
    /// the drop, or every image vanishes on the second resume.
    ///
    /// **Required**: a backend that was handed a source and answers
    /// "nothing" here reproduces the bug exactly. `AGENT.md`'s rule — a
    /// provided method is right for a leaf and wrong for a wrapper — in
    /// its other form: a default that cannot know what the implementor
    /// holds is the defect.
    fn take_images(&mut self) -> Option<Box<dyn fulgurite::ImageSource>>;

    /// **Forget every image pixel this backend cached** — M84/T84.6
    /// (`docs/plan-images-in-motion.md`, second review A14).
    ///
    /// The window calls it on a successful hot swap and when M36's screen
    /// is retried: the backend lives on the loader's side across a swap,
    /// and the swapped-in build boots a fresh application store
    /// (`App::images`, read through `FrameSource::images`) that may answer
    /// an unchanged `(id, frame)` with new pixels. A backend that caches by
    /// that pair — the GPU atlas — would keep the old build's pixels
    /// without this; one that resolves every command afresh — the software
    /// canvas — writes the no-op itself.
    ///
    /// **Required**, for the reason every method here is: a forwarding
    /// wrapper that inherited a no-op would keep the stale pixels and
    /// compile.
    fn invalidate_images(&mut self);

    /// **Draw text with `fonts` from the next frame on, or with the block
    /// stand-in when there is none** — M81/T81.4
    /// (`docs/plan-shaped-paint.md`, "Choosing is a `Program` setting").
    /// The window calls it after a swap whose session answers a
    /// `Session::font_source` that names another stack than the one it
    /// rendered with — other faces, another mode, or no face at all —
    /// then repaints all: the new build measures with what it was lent,
    /// and a backend left on the old stack would draw `Complex` boxes with
    /// `Basic` glyphs, or one face's boxes with another's.
    ///
    /// **`None` is a value** (M92/T92.16, R-g-close-17). It took a stack,
    /// so a build whose source resolved to no face could not be passed
    /// on: its session measured with the block stand-in while the backend
    /// went on drawing the old face's glyphs into those boxes.
    ///
    /// **Required, not provided**: a default that ignored the fonts is
    /// exactly that defect, and it would compile.
    fn set_font(&mut self, fonts: Option<Arc<dyn Fonts>>);

    /// **The program's custom shaders** — M83/T83.4
    /// (`docs/plan-gpu-extension.md`, "Shaders are data, delivered to the
    /// backend"). **What it refused, one line per entry naming it**
    /// (empty when it refused none): a shader it cannot compile, or will
    /// not run at all, has its brackets draw their fallback.
    ///
    /// **The caller reports every line** (M99/T99.18, R-n-reload-5): the
    /// window says them through its diagnostics hook when it installs a
    /// backend, and after a hot swap puts them in the reload's warning,
    /// which raises the bar and is what `app.reloads.shaders_refused`
    /// counts; an install's count is `app.reloads.installs_refused`, apart
    /// from the swap's, and never heads the bar (M100/T100.34). A WGSL error builds -- it is a string to rustc -- so this
    /// answer is the only place it shows; the window discarded it until
    /// T99.18, and a swap to a broken shader drew the fallback in silence.
    /// `tools/source-index/tests/dispatch_answers.rs` refuses a call that
    /// discards it.
    ///
    /// The window calls it on every backend it makes (`resumed`, once per
    /// window and again after a suspend) and after every successful hot
    /// swap, with the session's table (`Session::shaders`):
    ///
    /// | setting | side | read | across a swap |
    /// |---|---|---|---|
    /// | `Program::shaders` | host | `Program::host()`, every build | re-asked through `Session::shaders`, re-sent here |
    ///
    /// **No borrow survives the call**: the table borrows the session, and
    /// a hot library's strings live in that library. A backend copies the
    /// sources it keeps before returning.
    ///
    /// **Required**, so a custom backend decides: a provided no-op would be
    /// right for the software canvas, whose answer is the fallback already
    /// in the list, and wrong for every forwarding wrapper, which would
    /// drop the table in silence (`AGENT.md`'s provided-method trap).
    fn set_shaders(&mut self, table: crate::shader::ShaderTable<'_>) -> Vec<String>;

    /// The last frame this backend rendered, as RGBA8.
    ///
    /// **Not the same as `fetch_rgba`**, and the difference is the whole
    /// reason both exist: this is what the renderer *drew*, that is what
    /// the display server is *showing*. A backend that cannot hand back
    /// its own pixels answers `None`, which `ui.screenshot` reports as
    /// an error rather than as a blank image. **Required since
    /// M83/T83.1**; it was provided as `None`, so a wrapper inheriting it
    /// made every screenshot of a working window an error.
    ///
    /// **A call may read the GPU back** — M88/T88.2, which made the
    /// receiver `&mut self`: the GPU backend has no CPU copy of its
    /// frame, so it copies its target into a buffer it owns on each call
    /// and lends that out (blocking; `docs/results-gpu.md`, "Readback").
    /// Nothing is read back on a frame nobody asked about, so a caller
    /// should ask once and keep the borrow, not ask per pixel.
    fn frame_rgba(&mut self) -> Option<(u32, u32, &[u8])>;

    /// What to print in a startup line. A user reporting "it is slow"
    /// should not have to guess which renderer they got.
    fn name(&self) -> &str;

    // No `vsync` since R-g-close-66 (M92): T92.56 paced a backend that
    // said its present waits for the refresh by that present, and a GPU
    // window on a server that sends no vblank presented 208.5 times a
    // second. Every backend is paced by the display's rate, or 60 Hz's
    // without one (`fulgurite::pacing::interval`).

    /// **Whether the device this backend draws with is gone** — M92/T92.80
    /// (R-g-gpu-2): a driver reset, a GPU unplugged or switched, memory
    /// exhausted. Nothing it draws reaches the screen again, so the window
    /// asks after every present and moves **every** window whose backend
    /// answers `true` to the software canvas, taking their images back
    /// first; without the window crate's `software` feature, `run` returns
    /// the loss instead. The GPU backend answers for the device all its
    /// windows share, so one window's present moves them all.
    ///
    /// **Required**: a wrapper that inherited `false` around a GPU backend
    /// would keep a window on a dead device, presenting nothing, forever.
    fn lost(&self) -> bool;
}

/// **A renderer that draws into memory it owns**, which is all a window's
/// software path needs of one — M92/T92.46 (R-g-trait-12).
///
/// The window crate's `Software` backend is this trait and a softbuffer
/// surface: it hands the renderer each frame as a
/// [`Scene`](fulgurite::Scene) (the damage since it last drew, the page,
/// the session's image store before the window's, the text painter of the
/// session's fonts) and copies the rows of [`rgba`](Self::rgba) the
/// buffer's age says it lacks to the screen (M92/T92.66). **So a renderer
/// keeps its pixels between scenes**: they are the window's retained
/// frame, and a buffer of age 0 is filled from them, not redrawn. The shell's
/// [`Canvas`](crate::software::Canvas) is one implementor and the default;
/// a program supplies another with `Program::renderer_with`
/// (`fixtures/renderer-seam` does).
///
/// **Both methods are required**, and so is the supertrait's
/// `render_scene`: a wrapper that inherited any of them would answer for
/// itself and not for what it wraps.
///
/// The destination is opaque: the alpha a renderer leaves in `rgba` is
/// not presented (`docs/seams-decision.md` §6).
pub trait Raster: fulgurite::Renderer {
    /// Match the target to the window, in physical pixels. Cheap and
    /// idempotent when the size has not changed; **whether it changed**.
    /// What the target holds afterwards is unspecified: the next scene's
    /// damage is everything.
    fn resize(&mut self, width: u32, height: u32) -> bool;

    /// The frame as it stands: `(width, height, pixels)`, RGBA8,
    /// row-major, `width * height * 4` bytes.
    fn rgba(&self) -> (u32, u32, &[u8]);
}

impl Raster for crate::software::Canvas {
    fn resize(&mut self, width: u32, height: u32) -> bool {
        if (self.width, self.height) == (width, height) {
            return false;
        }
        // In place: rebuilding the canvas dropped every field its
        // constructor does not set (the window crate's `sync_size`).
        crate::software::Canvas::resize(self, width, height);
        true
    }

    fn rgba(&self) -> (u32, u32, &[u8]) {
        (self.width, self.height, &self.pixels)
    }
}

/// A program's own renderer constructor — M92/T92.46
/// (`Program::renderer_with`). Asked where a [`BackendFactory`] is, after
/// it and before the built-in choice; the window crate presents what it
/// returns through its `Software` backend.
pub type RasterFactory = Box<dyn FnMut(&BackendTarget) -> Option<Box<dyn Raster>>>;

/// A program's own backend constructor — M83/T83.2
/// (`Program::backend_with`, `docs/plan-gpu-extension.md`, "The factory").
///
/// Asked on every `resumed`, before the built-in GPU-then-software
/// choice, with the window's [`BackendTarget`]; `None` falls through to
/// that choice, so the software fallback stands. A closure, not a `fn`,
/// so a backend that wants to share a device can capture one. **Window
/// side and never reloadable**: the window takes it once, from the static
/// binary's program, into its `Config`; a hot library's is ignored.
pub type BackendFactory = Box<dyn FnMut(&BackendTarget) -> Option<Box<dyn Backend>>>;
