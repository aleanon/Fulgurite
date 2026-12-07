//! The pixels half: canvas, damage, blit, present —
//! `docs/plan-desktop.md` T14.0.
//!
//! Everything here was inside `examples/counter-window` for three
//! milestones, which meant a second application copied it or got it
//! wrong. Two of the comments below record bugs that cost a debugging
//! session each, and both are the kind an app author would hit again.

//!
//! [`canvas`] and [`sync_size`] are in every build: a headless frame is
//! drawn on a canvas and shown to nobody. `Surface`, the softbuffer half,
//! is behind the `software` feature (M92/T92.22).

#[cfg(feature = "software")]
use std::num::NonZeroU32;
#[cfg(feature = "software")]
use std::sync::Arc;
#[cfg(feature = "software")]
use std::time::Instant;

#[cfg(feature = "software")]
use fulgurite::Color;
#[cfg(feature = "software")]
use fulgurite_shell::backend::{Frame, Raster, WindowHandles};
#[cfg(feature = "software")]
use fulgurite_shell::session::FrameSource;
use fulgurite_shell::software::Canvas;
use fulgurite_shell::fonts::Fonts;

/// A canvas of `width` x `height` that draws text through a painter of
/// `font`.
///
/// `font` must be the fonts object layout measures with, or boxes are
/// sized for one face and filled with another — the bug that made the
/// first window wrap "TALLY" to "TAL / LY".
pub fn canvas(width: u32, height: u32, font: Option<&dyn Fonts>) -> Canvas {
    match font {
        Some(f) => Canvas::with_font(width, height, f),
        None => Canvas::new(width, height),
    }
}

/// Grow or shrink `canvas` to match the window. Cheap and idempotent
/// when the size has not changed; **whether it changed**, because the
/// host must then be told too (`Host::resize`, or `Session::resize`).
pub fn sync_size(canvas: &mut Canvas, width: u32, height: u32) -> bool {
    if (canvas.width, canvas.height) == (width, height) {
        return false;
    }
    // **In place.** This was `*canvas = canvas(w, h, font)` until
    // 2026-09-13, which rebuilt the whole struct and therefore dropped
    // every field the constructor does not set — including the
    // `ImageSource` a `Config::images` had just installed. The symptom
    // was a window with no picture in it on both backends while the
    // headless render at the same size was correct, because only the
    // window resizes.
    canvas.resize(width, height);
    true
}

/// **Why a software surface could not do what it was asked** — M92/T92.54
/// (R-g-desk-9, R-g-robust-3, R-g-mob-12): softbuffer's error, as text,
/// and which call failed. softbuffer returns one from every call this
/// crate makes; until T92.54 each was an `expect`, so a surface the
/// platform took away (a suspended Android activity, a display server
/// that went) ended the process.
#[cfg(feature = "software")]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SurfaceError {
    /// The call: `context`, `surface`, `resize`, `buffer` or `present`.
    pub call: &'static str,
    /// What the platform said.
    pub reason: String,
}

#[cfg(feature = "software")]
impl std::fmt::Display for SurfaceError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "the software surface's {} failed: {}", self.call, self.reason)
    }
}

#[cfg(feature = "software")]
impl std::error::Error for SurfaceError {}

/// **What the software present path asks of a surface** — M92/T92.54.
///
/// The three per-frame calls softbuffer makes (the fourth, making the
/// surface, is [`Softbuffer::new`]'s), each answering a `Result`, so a
/// failure is a dropped frame and not a panic. [`Softbuffer`] is the
/// window's implementation; `tests/surface_drop.rs` has a second, a
/// swap chain in memory that fails when told to, which is how
/// [`Surface::present`] is tested without a window.
#[cfg(feature = "software")]
pub trait PresentSurface {
    /// One buffer, borrowed from the surface until it is presented.
    type Buffer<'a>: PresentBuffer
    where
        Self: 'a;
    /// Size the surface's buffers to `width × height` physical pixels.
    fn resize(&mut self, width: NonZeroU32, height: NonZeroU32) -> Result<(), SurfaceError>;
    /// The next buffer to draw into.
    fn buffer_mut(&mut self) -> Result<Self::Buffer<'_>, SurfaceError>;
}

/// A buffer of [`PresentSurface`]: 0RGB pixels, how many presents ago
/// they were last presented, and the present.
#[cfg(feature = "software")]
pub trait PresentBuffer: std::ops::DerefMut<Target = [u32]> {
    /// How many presents ago this buffer was presented: 0 when it holds
    /// nothing known, so the whole frame is drawn into it.
    fn age(&self) -> u8;
    /// Put it on screen.
    fn present(self) -> Result<(), SurfaceError>;
}

/// softbuffer's surface over the window's raw handles — the window's
/// [`PresentSurface`].
#[cfg(feature = "software")]
pub struct Softbuffer {
    surface: softbuffer::Surface<Arc<dyn WindowHandles>, Arc<dyn WindowHandles>>,
}

#[cfg(feature = "software")]
impl Softbuffer {
    /// softbuffer's context and surface for `window`. An error where a
    /// display handle is unusable, which was a panic (R-g-desk-9).
    pub fn new(window: Arc<dyn WindowHandles>) -> Result<Self, SurfaceError> {
        let err = |call| move |e: softbuffer::SoftBufferError| SurfaceError { call, reason: e.to_string() };
        let ctx = softbuffer::Context::new(window.clone()).map_err(err("context"))?;
        let surface = softbuffer::Surface::new(&ctx, window).map_err(err("surface"))?;
        Ok(Softbuffer { surface })
    }
}

#[cfg(feature = "software")]
impl PresentSurface for Softbuffer {
    type Buffer<'a> = softbuffer::Buffer<'a, Arc<dyn WindowHandles>, Arc<dyn WindowHandles>>;

    fn resize(&mut self, width: NonZeroU32, height: NonZeroU32) -> Result<(), SurfaceError> {
        self.surface.resize(width, height).map_err(|e| SurfaceError { call: "resize", reason: e.to_string() })
    }

    fn buffer_mut(&mut self) -> Result<Self::Buffer<'_>, SurfaceError> {
        self.surface.buffer_mut().map_err(|e| SurfaceError { call: "buffer", reason: e.to_string() })
    }
}

#[cfg(feature = "software")]
impl PresentBuffer for softbuffer::Buffer<'_, Arc<dyn WindowHandles>, Arc<dyn WindowHandles>> {
    fn age(&self) -> u8 {
        softbuffer::Buffer::age(self)
    }

    fn present(self) -> Result<(), SurfaceError> {
        softbuffer::Buffer::present(self).map_err(|e| SurfaceError { call: "present", reason: e.to_string() })
    }
}

/// The softbuffer half: what the canvas is blitted into and presented
/// through.
///
/// It does **not** own the canvas. An application may need to read the
/// canvas while the surface does not exist — an agent endpoint may
/// answer `ui.screenshot` before `resumed` has run — and a `Surface`
/// that owned it would make that a `None`.
/// The window is held in an `Arc`, not an `Rc`, and the reason is the
/// GPU backend: wgpu's *safe* surface constructor wants a `Send + Sync`
/// window handle, and `crates/*/src` may contain no `unsafe`
/// (`scripts/check_no_unsafe.sh`), so `create_surface_unsafe` is not
/// available to reach for. softbuffer is generic over the handle and
/// does not care either way. **As raw handles** since M83/T83.1
/// (`WindowHandles`), so a backend built from a `BackendTarget` never
/// names winit's `Window`; a winit window coerces to one.
///
/// **Over a [`PresentSurface`]** since M92/T92.54: softbuffer's by default,
/// and in a test any other, so the present path the window takes is the
/// one a test drives. A call that fails drops the frame instead of
/// panicking, and the frame after a drop is drawn whole.
///
/// **Two questions, two answers** (M92/T92.66, R-g-desk-1): what the
/// raster draws into the renderer's own pixels is what changed since it
/// last drew, which the host answers at age 1; what is copied into the
/// buffer softbuffer hands back is what changed since *that buffer* was
/// presented, which its age decides. The renderer's pixels are the
/// framework's retained frame, so a buffer of age 0 (every buffer on
/// Android and macOS, R-g-mob-6) costs a whole copy, not a whole raster.
#[cfg(feature = "software")]
pub struct Surface<S: PresentSurface = Softbuffer> {
    surface: S,
    /// The last present failed, so no buffer is known to hold anything:
    /// the next frame is copied whole, whatever age its buffer reports.
    lost: bool,
    /// Failures in a row, so the reason is said once per streak.
    failing: u32,
    /// Where the reason is said: the program's diagnostic hook
    /// ([`Surface::on_diagnostic`]; M98/T98.34, R-m-platform-3).
    say: fn(&str),
    /// The renderer's size when this surface last had it draw, or `None`
    /// before the first frame: a renderer this surface has not drawn
    /// through, or one resized since, holds no frame of the host's, so
    /// it is drawn whole.
    drawn: Option<(u32, u32)>,
    /// What the renderer's pixels changed by at each of the last
    /// [`COPY_AGES`] presents, newest first: a buffer `n` presents old
    /// needs this frame's damage and the `n - 1` before it copied in.
    /// `All` for a present that failed, whose buffer holds nothing known.
    copies: [Damage; COPY_AGES],
}

/// How many presents of copy damage a [`Surface`] keeps. As the core's
/// retention keeps four (`fulgurite::retain`): triple buffering is the
/// deepest in normal use, and an older buffer is copied whole.
#[cfg(feature = "software")]
const COPY_AGES: usize = 4;

#[cfg(feature = "software")]
use fulgurite::retain::Damage;

#[cfg(feature = "software")]
impl Surface<Softbuffer> {
    /// softbuffer's surface for `window` — an error, not a panic, where
    /// the platform refuses one (M92/T92.54, R-g-desk-9).
    pub fn new(window: Arc<dyn WindowHandles>) -> Result<Self, SurfaceError> {
        Ok(Surface::over(Softbuffer::new(window)?))
    }

    /// Read the presented window back from the display server, as RGBA8.
    ///
    /// `softbuffer::Surface::fetch` is unimplemented on Wayland and
    /// macOS and needs a mapped window on X11, so a failure is reported
    /// as `None` — "not checkable" — rather than guessed at. This is the
    /// one view that sees the blit *and* the present, which is how
    /// `ui.screenshot { source: "surface" }` catches a frame that was
    /// rendered and never shown.
    pub fn fetch_rgba(&mut self, width: u32, height: u32) -> Option<(u32, u32, Vec<u8>)> {
        let px = self.surface.surface.fetch().ok()?;
        let n = (width * height) as usize;
        if px.len() < n {
            return None;
        }
        // 0RGB back to RGBA8, which is what the PNG encoder wants.
        let mut rgba = Vec::with_capacity(n * 4);
        for v in &px[..n] {
            rgba.extend_from_slice(&[(v >> 16) as u8, (v >> 8) as u8, *v as u8, 255]);
        }
        Some((width, height, rgba))
    }
}

#[cfg(feature = "software")]
impl<S: PresentSurface> Surface<S> {
    /// A surface over `surface`: softbuffer's in a window
    /// ([`Surface::new`]), any other in a test.
    pub fn over(surface: S) -> Self {
        Surface {
            surface,
            lost: false,
            failing: 0,
            say: fulgurite_shell::program::stderr_diagnostic,
            drawn: None,
            copies: [Damage::All; COPY_AGES],
        }
    }

    /// **Say a failed present through `hook`** — the program's
    /// `Program::on_diagnostic` (M98/T98.34). Stderr until it is set.
    pub fn on_diagnostic(mut self, hook: fn(&str)) -> Self {
        self.say = hook;
        self
    }

    /// The surface it presents to.
    pub fn inner(&mut self) -> &mut S {
        &mut self.surface
    }

    /// Render the damaged region and put the frame on screen.
    ///
    /// The host must already have pumped: this draws what `host.list`
    /// holds and asks the host what changed.
    ///
    /// `raster` is any renderer that draws into memory (M92/T92.46): the
    /// shell's canvas, or a program's own. `window` is the window's image
    /// store, asked after the frame's, and `text` the painter the frame's
    /// runs are drawn through; both are lent to the renderer in its
    /// scene.
    pub fn present(
        &mut self,
        host: &mut dyn FrameSource,
        raster: &mut dyn Raster,
        window: Option<&dyn fulgurite::ImageSource>,
        text: Option<&mut (dyn fulgurite::text::TextPaint + Send + Sync)>,
        page: Color,
        frame_start: Instant,
    ) -> Frame {
        let (width, height, _) = raster.rgba();
        let (Some(w), Some(h)) = (NonZeroU32::new(width), NonZeroU32::new(height)) else {
            return Frame::default();
        };
        let (layout_ns, paint_ns) = host.timings();
        // **A failed call drops the frame** (M92/T92.54, R-g-desk-9,
        // R-g-mob-12): these were `expect`s, so a surface the platform took
        // away -- an Android activity suspended while events still arrive,
        // a display server gone -- ended the process. Dropped like the GPU
        // backend's lost surface: the window asks again
        // (`pacing::present_retry`), and the next frame is drawn whole.
        // The fields, not `self`: a failed `buffer_mut` still borrows the
        // surface in its arm.
        let say = self.say;
        let dropped = |lost: &mut bool, failing: &mut u32, e: SurfaceError| {
            *lost = true;
            *failing += 1;
            if *failing == 1 {
                say(&format!("fulgurite: {e}; the frame is dropped"));
            }
            Frame { layout_ns, paint_ns, frame_ns: frame_start.elapsed().as_nanos() as u64, dropped: true, ..Default::default() }
        };
        if let Err(e) = self.surface.resize(w, h) {
            return dropped(&mut self.lost, &mut self.failing, e);
        }
        let mut buf = match self.surface.buffer_mut() {
            Ok(b) => b,
            Err(e) => return dropped(&mut self.lost, &mut self.failing, e),
        };

        // **What the renderer draws, which is not what this buffer needs**
        // (M92/T92.66, R-g-desk-1). The renderer's pixels persist across
        // frames, so they need what changed since it last drew: the host's
        // age-1 answer, or everything when this surface has not drawn
        // through it at this size. Until T92.66 one answer, taken from the
        // buffer's age, sized both the raster and the copy, so a buffer of
        // age 0 -- every buffer on Android and macOS -- re-rastered the
        // whole window for a caret, and a Wayland buffer of age 2 rastered
        // two frames' damage. The buffer's age decides the copy below.
        let viewport = [0.0, 0.0, width as f32, height as f32];
        let fresh = self.drawn != Some((width, height));
        let damage = host.take_damage_for_age(if fresh { 0 } else { 1 });
        self.drawn = Some((width, height));
        // What *this buffer* needs copied, which is not `damage` either.
        // The surface is multi-buffered, and the one just handed back may
        // hold the frame from two presents ago or nothing at all. It says
        // which through `age`, and copying one frame's difference onto a
        // two-frame-old base is the classic double-buffered smear
        // (`crates/fulgurite/src/retain.rs`). After a dropped frame no
        // buffer is known to hold anything: age 0, a whole copy
        // (M92/T92.54). The union needs no dilation for glass: it copies
        // finished pixels and re-blurs nothing.
        let age = if self.lost { 0 } else { buf.age() } as usize;
        let copy = if age == 0 || age > COPY_AGES {
            Damage::All
        } else {
            self.copies[..age - 1].iter().fold(damage, |d, older| d.union(*older))
        };

        // Render only what changed — but *always* present.
        //
        // T8b.4 said "no damage, no frame", and the first implementation
        // took that literally and returned without presenting. That is
        // wrong, and it emptied the window: `RedrawRequested` is not only
        // ours. X11 sends it on **expose** — when the window is mapped,
        // uncovered or moved — and an expose means the *server* lost the
        // content, which the app's own damage knows nothing about.
        // Skipping the present left whatever was in the shared memory
        // segment on screen, which is another window's pixels.
        //
        // winit 0.30 does not say which kind of `RedrawRequested` this
        // is, and guessing wrong is invisible in every headless test, so
        // the frame is always presented. What T8b.4 actually saves is the
        // *raster*, which is the expensive half: the render and present
        // p95s are in `docs/results-frame-cost.md`, "Correction, same
        // day" (this comment restated them, and drifted -- R8-F9).
        //
        // **Every region, not their bounding box** — M18. A box union of
        // two changes in opposite corners is the whole window, which is
        // how a scrollbar plus a toolbar used to cost a full repaint.
        // Regions are disjoint (`Regions::push`, M91/T91.62): an
        // overlapped pixel is *not* written the same value twice when a
        // glass panel's blur in the later region reads the earlier one's
        // finished pixels, which is why this said so wrongly (R-wgpu-3).
        //
        // **Through `Renderer`** (M92/T92.46): the damage, the page and
        // the frame's image store (asked before the renderer's own,
        // M84/T84.6) go to it as one scene, so any renderer that can lend
        // its pixels is presented by this function, not only the canvas.
        let t = Instant::now();
        let damaged_px: u64 = damage
            .regions(viewport)
            .map(|area| ((area[2] - area[0]) as f64 * (area[3] - area[1]) as f64).max(0.0) as u64)
            .sum();
        let rendered = damage != Damage::None;
        // The frame's store first, then the window's (M84/T84.6).
        let chain = fulgurite_shell::image::ImageChain { app: host.images(), window };
        let images: Option<&dyn fulgurite::ImageSource> = if chain.is_empty() { None } else { Some(&chain) };
        // After `chain`, so the painter's borrow is no longer than it.
        let text = fulgurite::display::lend_text(text);
        if rendered {
            raster.render_scene(fulgurite::Scene {
                list: host.list(),
                width,
                height,
                damage,
                page: Some(page),
                images,
                text,
            });
        }
        let render_ns = if rendered { t.elapsed().as_nanos() as u64 } else { 0 };

        let t = Instant::now();
        // Copy only what this buffer lacks, but present all of it. The two
        // halves answer different questions: the *buffer* only needs
        // `copy` written into it, because at `age >= 1` it already holds
        // the frame presented `age` presents ago -- and at age 0 `copy`
        // is `All`, a whole copy of pixels the raster did not redraw. The
        // *present* has to be whole, because this redraw may be an expose
        // and the display server has lost everything.
        let (rw, rh, pixels) = raster.rgba();
        let copied_px: u64 = copy.regions(viewport).map(|area| ((area[2] - area[0]) as f64 * (area[3] - area[1]) as f64).max(0.0) as u64).sum();
        for area in copy.regions(viewport) {
            fulgurite_shell::software::blit_0rgb_within(pixels, rw, rh, &mut buf[..], area);
        }
        // This present's entry, newest first: the canvas's change, or
        // `All` when the present fails and the buffer holds nothing known.
        self.copies.rotate_right(1);
        self.copies[0] = damage;
        // `present`, not `present_with_damage`: the partial form would
        // tell the server to copy only the damaged rows, which is exactly
        // wrong when the redraw is an expose. (`present` is itself
        // `present_with_damage` over the full rect in every softbuffer
        // backend, so only the hint is given up.)
        if let Err(e) = buf.present() {
            self.copies[0] = Damage::All;
            return Frame { render_ns, damaged_px, copied_px, ..dropped(&mut self.lost, &mut self.failing, e) };
        }
        self.lost = false;
        self.failing = 0;
        let present_ns = t.elapsed().as_nanos() as u64;

        Frame {
            layout_ns,
            paint_ns,
            render_ns,
            present_ns,
            frame_ns: frame_start.elapsed().as_nanos() as u64,
            // The sum over regions, so an overlap is counted twice --
            // which is what it costs.
            damaged_px,
            copied_px,
            dropped: false,
            atlas_give_ups: None,
        }
    }
}
