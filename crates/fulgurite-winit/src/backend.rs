//! The window crate's backends — `docs/plan-capabilities.md` T15.12.
//!
//! The trait they implement, [`Backend`], and what a backend is built
//! from, [`BackendTarget`], moved to `fulgurite_shell::backend` in
//! M83/T83.1 (`docs/plan-gpu-extension.md`, D1 b): nothing in either
//! names a window system, and a program's description can name a trait
//! that lives in the shell. They are re-exported here, so
//! `fulgurite_winit::Backend` still resolves. What stays is what holds
//! softbuffer, wgpu or the window: `Software` (feature `software`),
//! `GpuBackend` (`crate::gpu`), [`AsScreen`] and the choice between them
//! in `pick_backend`.

use std::time::Instant;

use fulgurite::Color;
use fulgurite_shell::session::{FrameSource, FrameTimes, Screen};
#[cfg(feature = "software")]
use fulgurite_shell::software::Canvas;
#[cfg(feature = "software")]
use fulgurite_shell::fonts::Fonts;

pub use fulgurite_shell::backend::{Backend, BackendFactory, BackendTarget, Frame, Raster, RasterFactory, WindowHandles};
/// M83/T83.4: what `Backend::set_shaders` is handed, re-exported beside the
/// trait; `ShaderDesc` under this crate's `shader`.
pub use fulgurite_shell::shader::ShaderTable;
#[cfg(feature = "shader")]
pub use fulgurite_shell::shader::ShaderDesc;

/// A renderer that draws into memory, blitted through softbuffer: the
/// shell's canvas unless a program supplies its own.
///
/// **It is [`Raster`] and a surface** (M92/T92.46, R-g-trait-12). Until
/// then it held a `Canvas` and drove it by the canvas's own partial-redraw
/// methods, so the core's `Renderer` was a trait no window went through.
/// Each present hands the renderer one [`Scene`](fulgurite::Scene): the
/// damage since the renderer last drew (not the buffer's, whose age
/// decides only the copy, M92/T92.66), the page, the session's image
/// store before the window's, and a painter of the session's fonts.
/// **So the renderer must keep its pixels** between scenes: a renderer
/// that forgets them is drawn into only where the frame changed.
/// The images and the painter are **this backend's**, lent per frame, so
/// a renderer has no setter a wrapper could forget to forward.
///
/// Behind the `software` feature, on by default (M92/T92.22): a build
/// without it links no softbuffer and has no fallback from a GPU that
/// does not start.
#[cfg(feature = "software")]
pub struct Software {
    surface: crate::Surface,
    raster: Box<dyn Raster>,
    /// The window's image store (`Backend::set_images`), asked after the
    /// frame's.
    images: Option<Box<dyn fulgurite::ImageSource>>,
    /// A painter of the session's fonts (`Backend::set_font`), or `None`
    /// for the block stand-in.
    paint: Option<Box<dyn fulgurite::text::TextPaint + Send + Sync>>,
    name: String,
}

#[cfg(feature = "software")]
impl Software {
    /// The shell's canvas, built from the window's raw handles and size
    /// (M83/T83.1): `target.width × target.height`, drawing text through
    /// a painter of `target.font`, which must be the fonts object the
    /// session measures with.
    /// `accept_cpu` is the GPU's question and is not read here.
    ///
    /// **An error where the platform gives no surface** (M92/T92.54,
    /// R-g-desk-9): softbuffer's context or surface refused, which was a
    /// panic before the first frame.
    pub fn new(target: &BackendTarget) -> Result<Self, crate::surface::SurfaceError> {
        let canvas = Canvas::new(target.width.max(1), target.height.max(1));
        let mut s = Self::with_raster(target, Box::new(canvas))?;
        s.name = "software (softbuffer)".into();
        Ok(s)
    }

    /// A program's own renderer behind the same surface — M92/T92.46
    /// (`Program::renderer_with`). It is resized to the target before its
    /// first scene. An error as [`Software::new`]'s.
    pub fn with_raster(
        target: &BackendTarget,
        mut raster: Box<dyn Raster>,
    ) -> Result<Self, crate::surface::SurfaceError> {
        raster.resize(target.width.max(1), target.height.max(1));
        Ok(Software {
            surface: crate::Surface::new(target.window.clone())?.on_diagnostic(target.diagnostic),
            raster,
            images: None,
            paint: target.font.as_deref().map(|f| f.painter()),
            name: "software (softbuffer), the program's renderer".into(),
        })
    }
}

#[cfg(feature = "software")]
impl Backend for Software {
    fn resize(&mut self, width: u32, height: u32) -> bool {
        self.raster.resize(width, height)
    }

    fn set_images(&mut self, images: Box<dyn fulgurite::ImageSource>) {
        self.images = Some(images);
    }

    fn take_images(&mut self) -> Option<Box<dyn fulgurite::ImageSource>> {
        self.images.take()
    }

    /// **A no-op**: this backend caches no image pixels, and hands the
    /// stores to its renderer afresh with every scene (M84/T84.6). A
    /// renderer that caches by `(id, frame)` holds what
    /// `ImageSource::image` promises it may.
    fn invalidate_images(&mut self) {}

    /// `None` puts the renderer back on the block stand-in (M92/T92.16,
    /// R-g-close-17). A new painter answers a new generation, which is
    /// how a renderer that caches glyphs learns of it.
    fn set_font(&mut self, fonts: Option<std::sync::Arc<dyn Fonts>>) {
        self.paint = fonts.as_deref().map(|f| f.painter());
    }

    /// **A no-op that refuses nothing** — M83/T83.4. The canvas runs no
    /// shader: a `Cmd::Shader` bracket is a clip around its fallback, which
    /// the widget recorded in the list at paint time, so that fallback is
    /// this backend's whole answer and no shader is refused.
    fn set_shaders(&mut self, _table: fulgurite_shell::shader::ShaderTable<'_>) -> Vec<String> {
        Vec::new()
    }

    fn frame_rgba(&mut self) -> Option<(u32, u32, &[u8])> {
        Some(self.raster.rgba())
    }

    fn present(&mut self, src: &mut dyn FrameSource, page: Color, frame_start: Instant) -> Frame {
        let text = fulgurite::display::lend_text(self.paint.as_deref_mut());
        self.surface.present(src, &mut *self.raster, self.images.as_deref(), text, page, frame_start)
    }

    fn fetch_rgba(&mut self) -> Option<(u32, u32, Vec<u8>)> {
        let (w, h, _) = self.raster.rgba();
        self.surface.fetch_rgba(w, h)
    }

    fn name(&self) -> &str {
        &self.name
    }

    /// Memory it owns and a softbuffer surface: no device to lose.
    fn lost(&self) -> bool {
        false
    }
}

/// A backend, as the [`Screen`] a session's agent presents to and reads
/// pixels back from (M37: the agent lives with the tree, in the session).
///
/// **It counts what it presents** (M93/T93.0, R-g-close-74): the second
/// field is `(presented, dropped)`, added to on every present, which the
/// window reports as `app.presents`' `in_requests` and `dropped`. A
/// request's input is drawn here, inside the request, so the loop's own
/// count never saw it.
pub struct AsScreen<'a>(pub &'a mut dyn Backend, pub &'a mut (u64, u64));

impl Screen for AsScreen<'_> {
    fn present(&mut self, src: &mut dyn FrameSource, page: Color) -> FrameTimes {
        let f = self.0.present(src, page, Instant::now());
        self.1 .0 += 1;
        self.1 .1 += f.dropped as u64;
        crate::frame_times(&f)
    }
    fn frame_rgba(&mut self) -> Option<(u32, u32, &[u8])> {
        self.0.frame_rgba()
    }
    fn fetch_rgba(&mut self) -> Option<(u32, u32, Vec<u8>)> {
        self.0.fetch_rgba()
    }
}

/// Which backend a window should try for. Part of the program's
/// description since M32, so it lives in the shell; re-exported here.
pub use fulgurite_shell::program::Prefer;
/// M92/T92.81: the GPU backend's device and surface options, part of the
/// program's description like [`Prefer`]; re-exported here.
pub use fulgurite_shell::program::{GpuApis, GpuMemory, GpuOptions, GpuPower, GpuPresent};
