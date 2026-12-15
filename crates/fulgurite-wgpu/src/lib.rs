//! A GPU renderer — `docs/plan-capabilities.md` T15.12.
//!
//! # Why a separate crate
//!
//! Because that is the gate. The M15 gating policy ranks a separate
//! crate above a type parameter above a cargo feature, and wgpu is the
//! most expensive dependency this workspace could acquire: nothing
//! enters the graph unless a manifest names it. The software canvas
//! stays the default on the desktop, and the embedded profile — which
//! has no GPU — never sees this code at all.
//!
//! The back ends are features of this crate too (M92/T92.21): `vulkan`,
//! `gles`, `metal` and `dx12`. The default features are `vulkan`,
//! `gles`, `metal` and `dx12`, all four, so a dependent that takes it
//! without default features links only the ones it names. With
//! none of them the crate compiles and [`Gpu::headless`] finds no adapter.
//!
//! # Why it exists at all
//!
//! It was deferred once, on the ground that the software rasteriser
//! renders a tally frame in 0.54 ms of a 16 ms budget. That number came
//! from a **0.23 megapixel** window. A CPU rasteriser's cost is per
//! *pixel*, and the sweep that was never run says ~2.7 ms per megapixel,
//! flat: 9.75 ms at 1440p and **22.88 ms at 4K, which is over budget**
//! (`docs/results-raster-scaling.md`). Damage tracking is what holds the
//! desktop together, and damage tracking is exactly what a chart
//! animating or a list scrolling does not give you.
//!
//! So this is architectural, not opportunistic — and still a choice.
//!
//! # The shape
//!
//! Two seams, not one. [`Renderer`] was the seam M10a built and the SVG
//! backend proved; the second is the *surface*, which
//! `fulgurite-winit` had wired to softbuffer. This crate owns its own
//! — [`Gpu::for_window`] takes a window handle and holds the swapchain —
//! so a windowing layer has something to plug in rather than something
//! to work around. Wiring it to a window is that crate's job and knows
//! nothing about shaders; this one knows nothing about winit.
//!
//! Everything is one pipeline and one draw call: the whole `Cmd`
//! vocabulary is signed-distance quads (`src/shader.wgsl`), which keeps
//! paint order — instances rasterise in submission order — and keeps the
//! coverage arithmetic literally the same functions the software canvas
//! uses. Text is a glyph atlas ([`atlas`]): runs are placed through the
//! same painter (`TextPaint`) the software path places with, their
//! placements kept across frames (`runs.rs`), and glyphs rasterised only
//! on a miss.
//!
//! Two things split that one pass, both in paint order: a glass panel's
//! backdrop passes (M22/T22.6), and, under this crate's `shader` feature,
//! a custom shader's scissored pass (M83/T83.5, `Gpu::set_shaders`).
//!
//! # A lost device
//!
//! A driver reset, a GPU unplugged or switched, or memory exhausted ends
//! the device under a running window (M92/T92.80, R-g-gpu-2). The context
//! installs wgpu's device-lost callback and its uncaptured-error handler,
//! and each only sets a flag: both may run on another thread, and the
//! context is shared by `Rc` between every window's surface, so **a loss
//! is the context's, and every surface on it answers it**
//! ([`Gpu::lost`]). Drawing on a lost device does nothing, a readback
//! answers no pixels, and [`Gpu::present`] answers [`DeviceLost`], which
//! is what the window crate moves every window on it to the software
//! canvas by. Before T92.80 the default handler panicked at the first
//! readback after a loss, and a window presented a dead target forever.
//!
//! # No `unsafe`
//!
//! Like the rest of `crates/*/src`, checked by `scripts/check_no_unsafe.sh`.
//! That is why [`Gpu::for_window`] wants a `Send + Sync` window handle
//! rather than reaching for `create_surface_unsafe`.
#![forbid(unsafe_code)]

pub mod atlas;
#[cfg(feature = "shader")]
mod custom;
mod runs;
/// The placed-run cache's byte budget — M96/T96.11 (R-j-gpu-2): `runs.rs`'s
/// `BUDGET`, which says where the figure comes from.
pub use runs::BUDGET as RUN_CACHE_BUDGET;
#[cfg(feature = "shader")]
pub use custom::ShaderStats;

/// Re-exported so a caller of [`accept_adapter`] can name a device type
/// without a second, possibly different, `wgpu` in its manifest.
pub use wgpu;

use std::cell::{Cell, RefCell};
use std::collections::{HashMap, HashSet};
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use fulgurite::display::{Cmd, Color, DisplayList, ImageId, ImageSource, Renderer, Scene, Stops};
use fulgurite_shell::image::{ImageChain, ImageOrigin};
use fulgurite::text::{GlyphKey, TextPaint};
use fulgurite_shell::fonts::Fonts;
use fulgurite_shell::program::{GpuApis, GpuMemory, GpuOptions, GpuPower, GpuPresent};

use atlas::{Atlas, Insert};

/// `[x0, y0, x1, y1]`, absolute — the core's [`fulgurite::display::Rect`].
type Rect = [f32; 4];

const KIND_ROUNDED: u32 = 0;
const KIND_SHADOW: u32 = 1;
const KIND_LINE: u32 = 2;
const KIND_GRADIENT: u32 = 3;
const KIND_GLYPH: u32 = 4;
const KIND_IMAGE: u32 = 5;
const KIND_BLUR: u32 = 6;
const KIND_GLASS: u32 = 7;
const KIND_STROKE: u32 = 8;
/// A path-mask tile, from the path atlas (M92/T92.82): a glyph quad on
/// another texture.
const KIND_PATH: u32 = 9;
/// The edge of one path-mask tile, in texels — M82/T82.6.
///
/// A path's mask is uploaded in tiles of at most this square, each its
/// own atlas entry, so a path as wide as the window never needs one
/// oversized slot: a 2,000 px path is eight 256 px entries in the 1024²
/// atlas the frame already has, not a 2,000 px entry that forces the
/// atlas to grow (`tests/parity.rs`, `a_wide_path_is_drawn_in_tiles_without_a_reset`).
pub const PATH_TILE: u32 = 256;

/// What one entry of the glyph atlas, or of the path atlas, holds —
/// M82/T82.6 (`docs/plan-paint-vocabulary.md`, Decisions, "The GPU draws
/// path masks, not a stencil").
///
/// **A path is an R8 coverage mask in an atlas of its own** since
/// M92/T92.82 (R-g-gpu-4), drawn by `KIND_PATH` quads, which are text's
/// glyph quads on that texture: there is no stencil attachment on this
/// backend and no new pipeline. Until T92.82 the masks shared the glyph
/// atlas, and a path whose geometry moved every frame filled it, so every
/// few frames all three atlases were reset and every glyph and image was
/// sent again: 8 resets, 192 glyphs and 8 image uploads in 60 frames of a
/// label beside a moving wave (`tests/atlas_churn.rs`). Now a full path
/// atlas resets itself only, and what it costs is this frame's tiles. The
/// coverage
/// is rasterised on a miss by the software canvas's own
/// `fulgurite_shell::software::rasterize_path`, from the same
/// device-space elements and at the same mask origin, so the two
/// backends differ only in how a coverage byte is blended
/// (`tests/parity.rs`, `paths_agree_across_backends`).
///
/// - `hash` is a content hash of the path's elements **moved to its ink
///   box's integer-floor origin**, so a path scrolled by whole pixels
///   hashes the same and is an atlas hit. A path translated by a
///   fraction is a different mask, which `frac` says too: the
///   fractional part of the ink origin, in 1/256 px.
/// - `paint` is which coverage the mask is. A `KIND_PATH` quad draws one
///   texel times one colour, so a filled and stroked path is **two
///   masks under two keys**, never one key for both.
/// - `tile` is the mask's [`PATH_TILE`] column and row.
///
/// Masks reset with the path atlas; [`Gpu::atlas_stats`] counts what was
/// rasterised ([`AtlasStats::path_masks`]), what is resident
/// ([`AtlasStats::path_texels`]) and how often the path atlas was emptied
/// ([`AtlasStats::path_resets`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum MaskKey {
    /// One glyph bitmap, as since T15.12.
    Glyph(GlyphKey),
    /// One [`PATH_TILE`] tile of a glyph whose bitmap fits no atlas the
    /// device can make (M100/T100.23, R-o-gpu-2): its column and row.
    /// Only the tiles that meet the clip are asked for, so what such a
    /// glyph holds of the atlas is what of it is on screen.
    GlyphTile { key: GlyphKey, tile: [u16; 2] },
    /// One tile of one paint of one path: which tile, and its size in
    /// texels. **The size is part of the key** (M91/T91.68, R-wgpu-13):
    /// it is `ceil` of the command's ink rect less its floor, and the ink
    /// rect is the command's own field, so the same elements under a rect
    /// whose far edge crosses a pixel hashed the same and sampled a mask
    /// one texel too small, stretched.
    Path { hash: u64, paint: MaskPaint, frac: [u8; 2], tile: [u16; 2], size: [u16; 2] },
}

/// Which of a path's two coverages a [`MaskKey::Path`] holds.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum MaskPaint {
    /// The non-zero fill.
    Fill,
    /// The stroke, at this width in device px (its `f32` bits).
    Stroke(u32),
}

/// `software::LIGHT_Z` / `LIGHT_XY`.
const LIGHT_Z: f32 = 0.62;
const LIGHT_XY: f32 = 0.784_599_3;

/// The glyph atlas's **starting** edge, in texels: 1 MB of R8, a few
/// thousand glyphs at UI sizes.
///
/// It said "far more than a screen has", and a 4K HiDPI screen of type
/// specimens was more (R9-F1): its glyphs did not fit an empty 1024²
/// atlas, and the frame was drawn with a twentieth of its text missing.
/// Since M51/T51.1 the atlas doubles when that happens, up to the
/// device's limit, and [`Gpu::atlas_stats`] counts what it did
/// (`docs/results-gpu.md` §4).
pub const GLYPH_ATLAS: u32 = 1024;
/// The image atlas's **smallest** edge. **Allocated on the first image
/// command**, so an application with no images pays nothing for the
/// capability. The blur scratch follows the same rule since M51/T51.5
/// ([`Gpu::scratch_bytes`]).
///
/// **It grows to fit one image, not a set** (M91/T91.66, R-wgpu-7): an
/// image with a side over the atlas's edge makes the atlas the next power
/// of two that holds it, up to the device's `max_texture_dimension_2d`.
/// Until T91.66 such an image was refused, so any photo over 1,024 px
/// drew the page on the GPU and the photo on the software canvas. A *set*
/// of images that does not fit together still resets and then gives up
/// (`AtlasStats`), and an image past the device's limit is still refused:
/// the software canvas, which has no limit, draws it.
///
/// **A long, thin image is cut into tiles, not given the square its long
/// side needs** (M100/T100.26, R-o-gpu-5; [`image_tiling`]): until T100.26
/// a 20000 × 64 image (5.12 MB) made the atlas 32,768² (4 GiB, 838×).
const IMAGE_ATLAS: u32 = 1024;

/// How an image of `iw` × `ih` is laid into the image atlas — M100/T100.26
/// (R-o-gpu-5). `None`: whole, in one slot, as every image was until
/// T100.26. `Some((along_x, len, count))`: cut across its long side into
/// `count` tiles of `len` texels along it (the last one shorter), each a
/// slot of its own.
///
/// **The rule is the growth one image forces**: an image is cut when the
/// square atlas its long side needs ([`image_edge`], unbounded) holds more
/// than 16 times its texels. A near-square image is never cut, and a
/// small one is not either (a 64 × 64 image against the 1,024² floor is
/// the floor, not growth). A cut image's tiles are `ceil(sqrt(iw * ih))`
/// long, so they stack into a square of about the image's area:
/// [`image_need`] is the edge that holds them. The atlas stays one
/// texture, and the shader reads a tile's texel from the **whole image's**
/// mapping (`shader.wgsl`, `KIND_IMAGE`), so a cut image draws texel for
/// texel what the canvas draws, seams included (`tests/image_frames.rs`).
fn image_tiling(iw: u32, ih: u32) -> Option<(bool, u32, u32)> {
    let (long, area) = (iw.max(ih) as u64, iw as u64 * ih as u64);
    let edge = (IMAGE_ATLAS as u64).max(long.next_power_of_two());
    if area == 0 || edge * edge <= 16 * area {
        return None;
    }
    let len = area.isqrt() + u64::from(area.isqrt() * area.isqrt() < area);
    Some((iw >= ih, len as u32, long.div_ceil(len) as u32))
}

/// The atlas edge, before rounding, that an image of `iw` × `ih` needs
/// laid as [`image_tiling`] lays it: its long side whole, or the longer of
/// a tile's length and the cut image's stacked short sides.
fn image_need(iw: u32, ih: u32) -> u32 {
    match image_tiling(iw, ih) {
        None => iw.max(ih),
        Some((_, len, count)) => len.max(count.saturating_mul(iw.min(ih))),
    }
}

/// **Draws an image atlas larger than it needs is kept for** — M95/T95.27
/// (R-i-close-18, `docs/results-costs-m95d.md`). The atlas grows to hold
/// one image and, until T95.27, never shrank: one 300 × 2100 image drawn
/// once left a 4096² RGBA texture, 64 MiB, behind every frame after it.
/// A draw whose images all fit a smaller edge is quiet; after this many
/// in a row the atlas is remade at the edge the quiet draws' largest
/// image needs ([`IMAGE_ATLAS`] at least), and the next draw uploads what
/// it draws again. A count of draws, not a time: a still window draws
/// nothing and keeps its atlas until it draws again. A draw under partial
/// damage that does not reach a large image still on screen is quiet too,
/// so the atlas re-grows (one texture, one upload) when that image's
/// region is next drawn: the memory back for one re-upload.
const IMAGE_QUIET: u32 = 120;

/// **Draws of the whole surface a glyph or path atlas larger than it
/// needs is kept for** — M98/T98.26 (R-m-gpu-2, `docs/results-costs-m98c.md`).
/// [`IMAGE_QUIET`]'s rule carried to the mask atlases, which grew to hold
/// one frame's glyphs or path tiles and until T98.26 never shrank: one
/// 4K frame of 400 px text and a full-window path left 2048² of glyphs
/// and 4096² of path masks behind every frame after it.
///
/// **Quiet is judged over what is live on screen, not what one draw
/// touched.** Only a draw of the whole surface says what the screen
/// shows: under partial damage a draw touches few glyphs, and a shrink
/// judged on it would regrow on the next full repaint. So a draw of
/// the whole surface whose glyphs (or tiles) fit a smaller edge is quiet
/// ([`Atlas::texels_drawn`], at most half the smaller edge's texels: the
/// shelves' slack); one that needs the edge ends the quiet period; a
/// partial draw does neither. After this many quiet draws in a row the
/// atlas is remade at the edge the largest of them needs, and the next
/// draw rasterises what it shows again: one refill per shrink.
const MASK_QUIET: u32 = 120;

/// A glass blur's three `(left, right)` windows
/// (`software::full_res_windows`), as [`Gpu`] keeps them per blur value
/// (M98/T98.27).
type BlurWindows = [(usize, usize); 3];

/// The target texture's format, and the readback's.
///
/// **Deliberately not sRGB.** An `*Srgb` surface blends in linear space,
/// which is the more correct thing to do and is *not* what
/// `software::Canvas` does — it blends 8-bit straight sRGB, like every
/// other UI rasteriser. Matching the software arm is worth more here
/// than being right in isolation: the two backends have to be
/// comparable, and `tests/parity.rs` is the reason.
const TARGET_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;

/// One instanced quad. Mirrors `Instance` in `shader.wgsl`.
#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct Quad {
    rect: [f32; 4],
    clip: [f32; 4],
    color: [f32; 4],
    /// (corner radius, spread or half-width, unused, gradient index);
    /// a gradient's corner since M82/T82.2.
    params: [f32; 4],
    uv: [f32; 4],
    kind: u32,
    /// An image tile's first texel, `[x, y, 0]`, subtracted from the
    /// whole image's index (`shader.wgsl`'s `KIND_IMAGE`, M100/T100.26 and
    /// R-o-close-12); zero for every other quad and every uncut image.
    tile: [u32; 3],
}

/// Four colour stops, out of line. Mirrors `Grad` in `shader.wgsl`.
#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct Grad {
    color: [[f32; 4]; 4],
    at: [f32; 4],
    len: u32,
    _pad: [u32; 3],
}

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct Globals {
    viewport: [f32; 2],
    /// The blur scratch's size, `shader.wgsl`'s `globals.scratch`
    /// (M102/T102.7).
    scratch: [f32; 2],
}

/// Straight (non-premultiplied) source over, and an alpha channel that
/// converges to opaque — what `Canvas::blend` does when it writes 255 into
/// the alpha byte unconditionally. The shapes pipeline's, and since
/// M83/T83.5 every custom shader's too.
const SHAPES_BLEND: wgpu::BlendState = wgpu::BlendState {
    color: wgpu::BlendComponent {
        src_factor: wgpu::BlendFactor::SrcAlpha,
        dst_factor: wgpu::BlendFactor::OneMinusSrcAlpha,
        operation: wgpu::BlendOperation::Add,
    },
    alpha: wgpu::BlendComponent {
        src_factor: wgpu::BlendFactor::One,
        dst_factor: wgpu::BlendFactor::OneMinusSrcAlpha,
        operation: wgpu::BlendOperation::Add,
    },
};

fn linear(c: Color) -> [f32; 4] {
    [c.0 as f32 / 255.0, c.1 as f32 / 255.0, c.2 as f32 / 255.0, c.3 as f32 / 255.0]
}

/// Intersect a rect with every clip on the stack; `None` if nothing
/// survives.
///
/// The same function as `software::clipped`, including the NaN rejection
/// on entry — `f32::max`/`min` return the non-NaN operand, so without it
/// a NaN coordinate is silently *replaced by the clip bound* and a NaN
/// rect inside a clip scope fills the whole scope solid. A second
/// renderer inherits the bug unless it inherits the guard.
fn clipped(rect: Rect, stack: &[Rect]) -> Option<Rect> {
    if !rect.iter().all(|v| v.is_finite()) || rect[0] >= rect[2] || rect[1] >= rect[3] {
        return None;
    }
    let mut r = rect;
    for c in stack {
        r = [r[0].max(c[0]), r[1].max(c[1]), r[2].min(c[2]), r[3].min(c[3])];
        if r[0] >= r[2] || r[1] >= r[3] {
            return None;
        }
    }
    Some(r)
}

/// Round a region outward to whole pixels.
///
/// Both backends follow one convention: a region covers
/// `floor(x0)..ceil(x1)`. So does every clip a quad carries, which the
/// shader rounds outward the same way before its hard test (M91/T91.60,
/// R-wgpu-1; until then it tested a fractional clip at pixel centres). The software canvas does so in every command
/// and in its clear (its module docs; the glyph blit was the one
/// exception, fixed in M40/T40.2), so its partial redraw is exact too.
/// Snapping here is what makes a partial redraw on this backend
/// **exactly** equal to a full one rather than approximately: a boundary
/// pixel is wholly inside the damage or wholly outside it, never partly
/// covered by an antialiased clear. Regions arrive in physical pixels
/// (M40/T40.1), so at a fractional scale their edges are fractional as a
/// rule, not an exception.
fn snap_out(r: Rect) -> Rect {
    [r[0].floor(), r[1].floor(), r[2].ceil(), r[3].ceil()]
}

/// A GPU device, a target texture, and everything needed to draw a
/// display list into it.
///
/// **One surface on a [`GpuContext`]** since M89b/T89.10: the device is
/// the context's, shared by `Rc` with every other window's `Gpu`
/// ([`Gpu::for_window_in`]); the surface, its configuration, the target,
/// the scratch targets, the bind groups, the instance buffers, the glyph
/// atlas and the image atlas with its `ImageSource` are this one's. A
/// headless renderer and [`Gpu::for_window`] open a context of their own.
pub struct Gpu {
    /// **The device this surface draws with, shared** — M89b/T89.10. Every
    /// handle below that names a device object (`device`, `queue`, the
    /// shapes and blit pipelines, the layouts, the samplers) is a clone of
    /// the context's — wgpu's handles are reference-counted — kept here so
    /// a frame does not reach through the `Rc` for each; this field is what
    /// keeps the context alive while the surface is.
    ctx: Rc<GpuContext>,
    device: wgpu::Device,
    queue: wgpu::Queue,
    // bound: one adapter name, set when the device is made
    adapter_name: String,

    /// The window's swapchain, when there is a window. Headless
    /// rendering leaves this `None` and reads the target back instead.
    surface: Option<wgpu::Surface<'static>>,
    config: wgpu::SurfaceConfiguration,

    /// The frame this crate owns. Never handed to a presentation
    /// engine, so it always holds exactly the previous frame — see
    /// `src/blit.wgsl` for why that matters.
    target: wgpu::Texture,
    target_view: wgpu::TextureView,
    size: (u32, u32),

    pipeline: wgpu::RenderPipeline,
    blit_pipeline: wgpu::RenderPipeline,
    bind_layout: wgpu::BindGroupLayout,
    blit_layout: wgpu::BindGroupLayout,
    bind: wgpu::BindGroup,
    blit_bind: wgpu::BindGroup,
    sampler: wgpu::Sampler,

    globals: wgpu::Buffer,
    quads: wgpu::Buffer,
    quad_cap: usize,
    grads: wgpu::Buffer,
    grad_cap: usize,
    /// Glass materials, out of line like the gradients — M22/T22.6.
    mats: wgpu::Buffer,
    mat_cap: usize,

    /// The two ping-ponged scratch targets a backdrop filter needs. A
    /// texture copy cannot happen inside a render pass, so every glass
    /// command splits the frame: the target is blurred into these and
    /// read back out.
    ///
    /// **The largest capture's size, not the target's** (M102/T102.7,
    /// R-g-gpu-8): one 240×60 panel on a 4K target held two whole targets,
    /// 66,355,200 B (`docs/results-gpu.md`); the blur passes write it at
    /// the capture's offset. **Made on the first frame with a `Cmd::Glass`
    /// in it** (M51/T51.5, R9-F9), and dropped by a resize — the image atlas's rule,
    /// for the same reason: an application with no glass pays nothing
    /// for the capability. Until M51 `build` and every `resize` made two
    /// surface-sized targets whether or not a backdrop filter was ever
    /// drawn, which is 8 bytes a pixel of committed VRAM on a discrete
    /// GPU (`docs/results-gpu.md` §5).
    scratch: Option<([wgpu::Texture; 2], [wgpu::TextureView; 2])>,
    /// A 1×1 texture group 1 names where no scratch exists yet: every
    /// pass binds group 1, and a pass that reads nothing still needs a
    /// texture there that is not the target it writes.
    placeholder: wgpu::TextureView,
    /// Group 1 for each of the three things a pass can read: the
    /// target, and the two scratch textures.
    src_binds: [wgpu::BindGroup; 3],
    src_layout: wgpu::BindGroupLayout,
    /// **Linear**, where `sampler` is `Nearest`. A refracted read lands
    /// at a fractional coordinate by definition.
    linear: wgpu::Sampler,

    glyph_tex: wgpu::Texture,
    /// Glyphs ([`MaskKey::Glyph`]). Path masks shared it from M82/T82.6
    /// until M92/T92.82.
    glyph_atlas: Atlas<MaskKey>,
    /// Path-mask tiles ([`MaskKey::Path`]), R8 — M92/T92.82. A 1×1
    /// placeholder until the first path, as the image atlas is.
    path_tex: wgpu::Texture,
    path_atlas: Atlas<MaskKey>,
    image_tex: wgpu::Texture,
    /// Images by [`ImageSlot`]: an id's own slot, and side slots for a
    /// second frame of one id within one draw.
    /// Keyed by the slot and a tile's index: 0 for an image laid whole,
    /// `0..count` for one [`image_tiling`] cuts (M100/T100.26).
    image_atlas: Atlas<(ImageSlot, u32)>,
    /// Whether a long image is cut ([`image_tiling`]); false only from
    /// [`Gpu::set_cut_images`], a test's switch.
    cut_images: bool,
    /// **The frame each id's own slot holds** — M84/T84.2. A command at
    /// another frame of the same size is written into that slot in place
    /// rather than inserted again, so an animating image costs one upload
    /// per change and never fills the atlas (K84d); a size change inserts
    /// again, and the orphaned space goes with the next reset.
    // bound: fixed-size entries, one an image slot, emptied with the image
    // atlas (`reset_images`).
    image_frames: HashMap<ImageKey, u32>,
    /// The frame each id's own slot was **written or confirmed at during
    /// this draw** (P1). Every `write_texture` lands before the frame's
    /// one `submit`, so rewriting a slot a quad of this draw already
    /// samples would leave both quads showing the last upload; a second
    /// command at another frame takes [`ImageSlot::Alt`] instead. Cleared
    /// at the head of every build of the frame.
    // bound: fixed-size entries, cleared every frame.
    image_drawn: HashMap<ImageKey, u32>,
    /// Every image-atlas entry **this build of the frame sampled**, hit
    /// or inserted (M91/T91.61, R-wgpu-9). Cleared with `image_drawn`;
    /// its capacity is kept, so a warm frame allocates nothing for it.
    // bound: fixed-size entries, cleared every frame with `image_drawn`.
    image_used: HashSet<(ImageSlot, u32)>,
    /// The last frame gave up on the image atlas, and nothing has orphaned
    /// space in it since (M91/T91.61, R-wgpu-9). With every resident entry
    /// sampled by this build ([`Gpu::image_used`]), a reset would pack the
    /// same set again and overflow again, so the frame gives up at once
    /// instead of re-uploading every image each frame.
    image_gave_up: bool,
    /// The largest side of any image the draw in progress asked the image
    /// atlas for ([`Gpu::settle_atlases`], M95/T95.27; M100/T100.25).
    image_side_seen: u32,
    /// Quiet draws in a row ([`IMAGE_QUIET`]), and the largest side any of
    /// them asked for.
    image_quiet: (u32, u32),
    /// Quiet whole-surface draws in a row ([`MASK_QUIET`]), and the most
    /// texels any of them drew, for the glyph and the path atlas
    /// (M98/T98.26).
    glyph_quiet: (u32, u64),
    path_quiet: (u32, u64),
    /// The last draw covered the whole surface: only such a draw is
    /// judged for [`MASK_QUIET`] (M98/T98.26).
    drew_whole: bool,
    /// The glyph atlas's start edge, which it never shrinks below.
    glyph_start: u32,
    /// **A glass blur's windows, kept per blur value** (M98/T98.27,
    /// R-m-gpu-3): `software::blur_plan` and `software::full_res_windows`
    /// answer from the blur alone, and `collect` asked them for every glass
    /// panel of every damage region of every frame. The last four blurs
    /// drawn, by their bits, each with its windows.
    ///
    /// Keyed by the surface's largest side too (M100/T100.22, R-o-gpu-1):
    /// the search stops at it, so a resize asks again.
    glass_plans: [Option<(u32, usize, BlurWindows)>; 4],
    /// The next of [`Gpu::glass_plans`] to replace, and the searches run
    /// ([`Gpu::glass_searches`]).
    glass_next: usize,
    glass_searches: u64,
    /// Rebuild [`Gpu::bind`] before the next draw — a texture or the
    /// gradient buffer was reallocated and the old group names a
    /// resource that no longer exists.
    bind_dirty: bool,

    /// What runs are placed and their glyphs' coverage asked through: a
    /// painter of the fonts object layout measured with (M92/T92.16, the
    /// core's `TextPaint`). A painter of any other draws glyphs into boxes
    /// sized for another face — the bug that made the first window wrap
    /// "TALLY" to "TAL / LY". This crate names no font library for it.
    paint: Option<Box<dyn TextPaint + Send + Sync>>,
    /// The painter's generation the glyph atlas was filled under
    /// (`TextPaint::generation`).
    paint_generation: u32,
    /// **Each text run's placements, kept across frames** — M92/T92.82
    /// (R-g-gpu-13, `runs.rs`), cleared with the glyph atlas whenever the
    /// painter or its generation changes; bounded by count and by bytes
    /// (M96/T96.11).
    runs: runs::Runs,
    /// Where `Cmd::Image` is resolved to pixels: **the window's store**,
    /// consulted after the frame's own since M84/T84.6
    /// ([`Gpu::draw_regions_from`]).
    images: Option<Box<dyn ImageSource>>,
    /// **A fault switch, debug builds only** — M47/T47.0 (R7-F7).
    /// `FULGURITE_GPU_DROP_FIRST=n` makes the first `n` presents answer as if
    /// the surface were Outdated, so a live gate can see what an idle
    /// window does with a dropped present.
    #[cfg(debug_assertions)]
    drop_first: u32,
    /// What the atlases have had to do since this renderer was made — M51
    /// (R9-F1). See [`AtlasStats`].
    atlas_stats: AtlasStats,
    /// **The frame's commands, recorded and not yet submitted** — M92/T92.82
    /// (R-g-gpu-10). [`Gpu::draw_regions`] leaves its encoder here, and
    /// what consumes the frame records into it and submits once:
    /// [`Gpu::present`]'s blit, [`Gpu::blit_to`], [`Gpu::read_rgba`]'s
    /// copy. A presented frame was two encoders and two submissions; it
    /// is one of each. Anything that writes the queue or reads the target
    /// outside that path submits this first ([`Gpu::flush`]), because a
    /// `queue.write_*` lands before the next submission's commands: a
    /// second draw writing its instances while the first frame's passes
    /// still waited here would draw the first frame with the second's.
    pending: Option<wgpu::CommandEncoder>,
    /// Queue submissions this renderer has made ([`Gpu::submissions`]).
    submits: u64,
    /// The largest atlas, glyph or image, this device can hold:
    /// `max_texture_dimension_2d` of its limits.
    max_atlas: u32,
    /// The frame's instance lists and shaping scratch, kept across
    /// frames — M51/T51.4, R9-F8. `draw_regions` built all five per call
    /// and shaped through the allocating `FontStack::place_run`, so a
    /// steady-state caret frame allocated in this crate on top of wgpu's
    /// own floor. Cleared per frame, so their capacity is reused. The
    /// shaping scratch is the painter's own since M92/T92.16.
    frame: FrameScratch,
    /// The program's compiled custom shaders — M83/T83.5 (`custom.rs`).
    /// No pipeline and no buffer until a table compiles one.
    #[cfg(feature = "shader")]
    shaders: custom::Shaders,
}

/// [`Gpu`]'s per-frame buffers — M51/T51.4.
#[derive(Default)]
// bound: every field is cleared at the start of each frame, so its capacity is the largest frame's
struct FrameScratch {
    quads: Vec<Quad>,
    grads: Vec<Grad>,
    mats: Vec<Mat>,
    splits: Vec<Split>,
    clip: Vec<Rect>,
    /// One run's placements, copied from the painter (M92/T92.16).
    placed: Vec<fulgurite::text::Placement>,
    /// `rasterize_path`'s buffers, for a path-mask miss (M82/T82.6).
    path: fulgurite_shell::software::PathScratch,
    /// The custom shaders' frame and uniform slots, 256-byte aligned
    /// (M83/T83.5): staged here and written to the GPU once per frame.
    #[cfg(feature = "shader")]
    slots: Vec<u8>,
}

/// How often the atlases ran out of room, and what was done about it —
/// M51 (R9-F1), read with [`Gpu::atlas_stats`].
///
/// A **reset** empties the one atlas that overflowed — glyph, path or
/// image (M92/T92.82; every atlas until then) — so the frame can be
/// built again; a path atlas's resets are counted apart, in
/// `path_resets`. A **growth** doubles the glyph or the path atlas when a
/// frame's glyphs or masks do not fit an empty one, or (since M91/T91.66)
/// makes the image atlas large enough for one image larger than it, and
/// builds the frame again. A **give-up**
/// is a frame that did not fit even so — the glyph atlas at the device's
/// texture limit, or an image set that does not fit the image atlas
/// together — and was submitted with
/// what fitted: glyphs or images missing, and every damage region built
/// (M91/T91.61; until then the regions after the one that overflowed
/// were left out). Before M51 the give-up branch
/// counted nothing and logged nothing, and three documents said it never
/// happened. It now logs once per renderer, and this counts every one.
///
/// The agent's `app.perf` reports `give_ups` as `atlas_give_ups`, through
/// the window's `Frame` (`docs/results-gpu.md` §4).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct AtlasStats {
    pub resets: u64,
    pub growths: u64,
    pub give_ups: u64,
    /// The glyph atlas's edge, in texels, now. **It shrinks** after
    /// `MASK_QUIET` (120) whole-surface draws in a row whose glyphs fit a
    /// smaller edge, never below its start (M98/T98.26, R-m-gpu-2); it
    /// never shrank until then.
    pub glyph_size: u32,
    /// Times the glyph atlas was remade smaller (M98/T98.26).
    pub glyph_shrinks: u64,
    /// Times the path atlas was remade smaller (M98/T98.26).
    pub path_shrinks: u64,
    /// The image atlas's edge, in texels, now: 0 until the first image,
    /// then 1,024 or the next power of two that holds the largest image
    /// drawn, at most the device's limit (M91/T91.66). **It shrinks** after
    /// 120 draws in a row whose images fit a smaller edge (`IMAGE_QUIET`,
    /// M95/T95.27, R-i-close-18); it never shrank until then.
    pub image_size: u32,
    /// Times the image atlas was remade smaller (M95/T95.27).
    pub image_shrinks: u64,
    /// **Every byte of texture this renderer holds for images, now** —
    /// M100/T100.26 (R-o-gpu-5): counted where an image texture is made,
    /// so a texture outside the atlas could not escape it the way it would
    /// escape `image_size`. Today the atlas is the only one: a long image
    /// is cut into its tiles (`IMAGE_ATLAS`), never given its own.
    pub image_texture_bytes: u64,
    /// Path-mask tiles rasterised since this renderer was made — one per
    /// miss, so an idle frame adds 0 and a changed path adds one per tile
    /// per paint (M82/T82.6).
    pub path_masks: u64,
    /// Texels path masks hold in the path atlas now (the glyph atlas's
    /// until M92/T92.82): what K82d measures as a share of
    /// [`GLYPH_ATLAS`] squared (`docs/plan-paint-vocabulary.md`).
    pub path_texels: u64,
    /// Image uploads since this renderer was made — M84/T84.2. One per
    /// `write_texture` into the image atlas: a first sight of an id, a
    /// new frame of it (written **in place** when the size is unchanged),
    /// or a re-insert after a reset. An idle frame adds 0, and an image
    /// animating through N frame changes adds N, not N plus a reset's
    /// worth (`docs/results-images.md` T84.2, K84d). An unchanged frame
    /// whose image set gave up adds 0 too (M91/T91.61, R-wgpu-9).
    pub image_uploads: u64,
    /// Bytes those uploads carried, `w × h × 4` each.
    pub image_upload_bytes: u64,
    /// Times the path atlas was emptied to fit a frame's path tiles —
    /// M92/T92.82. It touches no glyph and no image: [`AtlasStats::resets`]
    /// counts those atlases' resets.
    pub path_resets: u64,
    /// The path atlas's edge, in texels: 0 until the first path, then
    /// [`GLYPH_ATLAS`] or more, doubling to the device's limit, and back
    /// to the edge its tiles need, [`GLYPH_ATLAS`] at least, after
    /// `MASK_QUIET` (120) quiet draws (M98/T98.26).
    pub path_size: u32,
    /// Glyphs written into the glyph atlas since this renderer was made —
    /// M92/T92.82 (R-g-gpu-4): one per miss, so an idle frame adds 0, and
    /// a reset is paid for again by every glyph the next frame shows.
    pub glyph_rasters: u64,
    /// Text runs asked of the painter since this renderer was made —
    /// M92/T92.82 (R-g-gpu-13): one per run not placed before under the
    /// painter's generation, so an unchanged frame adds 0 and an edited run
    /// adds 1.
    pub runs_placed: u64,
    /// Bytes the placed-run cache holds now — M96/T96.11 (R-j-gpu-2): its
    /// entries' text and placements and their map slots, not the map's
    /// spare capacity. Read when [`Gpu::atlas_stats`] is asked.
    pub run_bytes: u64,
}

/// **Whose id** — the store that answered it and the id — M84/T84.6
/// (second review A14).
///
/// The application's store and the window's may both hold one id. While
/// a session shows M36's panic screen its store is not handed over, so
/// that id falls through to the window's: keyed on the id alone, the
/// atlas would hit and draw the application's pixels for it. With the
/// origin in the key it misses and asks the window's store.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
struct ImageKey {
    origin: ImageOrigin,
    id: ImageId,
}

/// Where an image sits in the image atlas — M84/T84.2.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum ImageSlot {
    /// The key's own slot, holding the frame `image_frames` records and
    /// rewritten in place when a command asks for another of that size.
    Current(ImageKey),
    /// A side slot for frame `.1` of a key this draw has already sampled
    /// at another frame (P1): one list may paint one id twice.
    Alt(ImageKey, u32),
}

/// Which texture group 1 names for a pass — M22/T22.6.
const SRC_TARGET: usize = 0;
const SRC_SCRATCH_A: usize = 1;
const SRC_SCRATCH_B: usize = 2;

/// Where the frame leaves the shapes pipeline, **in paint order**: a
/// glass command, or (M83/T83.5) a custom shader's bracket. `submit` runs
/// the shapes pipeline up to each split, the split's own passes, and
/// resumes, so a panel over a shader blurs the shader and a shader over a
/// panel covers it.
enum Split {
    /// A backdrop filter.
    Glass {
        /// Instance index of the glass quad itself.
        glass: u32,
        /// Instance indices of its blur passes, in order. Six of them:
        /// three box passes each way, at the full-resolution widths
        /// `software::full_res_windows` computes (M91/T91.65).
        blur: [u32; 6],
    },
    /// A custom shader's pass (`custom.rs`), drawn after the instances
    /// before `at` and before the instances from `at` on.
    #[cfg(feature = "shader")]
    Shader {
        at: u32,
        /// Index of the compiled pipeline.
        pipe: u32,
        /// Byte offsets of the bracket's `FulguriteFrame` and uniform slots.
        frame: u32,
        uniforms: u32,
        /// `[x, y, w, h]`, whole pixels inside the target.
        scissor: [u32; 4],
    },
}

/// Whether a renderer should open on an adapter of type `device` —
/// M51/T51.2 (R9-F6). `accept_cpu` is whether a CPU rasteriser (Mesa's
/// llvmpipe, WARP) is acceptable.
///
/// **Under `Prefer::Auto` it is not.** On a machine with no working
/// driver and Mesa installed, the only adapter wgpu finds is llvmpipe,
/// and taking it cost several times the software canvas's frame time
/// with a GPU context's memory and threads (`docs/results-deep-review.md`
/// R9-F6, measured in `docs/results-gpu.md` §6). The window keeps the
/// software canvas instead. Under `Prefer::Gpu`, or `FULGURITE_BACKEND=gpu`,
/// the person asked for it, and [`Gpu::headless`] accepts any adapter,
/// because that is what makes parity executable on such a machine.
///
/// Every other device type is accepted, `Other` and `VirtualGpu`
/// included: a virtualised GPU that reports an odd type is a GPU, and
/// the once-per-session backend line says which one was taken.
///
/// **And only a device that can run the shapes pipeline** (M92/T92.55,
/// R-g-mob-10, R-g-gpu-1): its fragment stage reads gradient stops and
/// glass materials from [`STORAGE_BUFFERS_NEEDED`] read-only storage
/// buffers, which a GLES 3.0 or WebGL2-class device does not have
/// (`max_storage_buffers_per_shader_stage` 0). Such an adapter is refused
/// here, before a device is made, so the window keeps the software canvas
/// instead of meeting a validation error in the pipeline's creation. A
/// data-texture path for them is not built.
pub fn accept_adapter(device: wgpu::DeviceType, limits: &wgpu::Limits, accept_cpu: bool) -> Result<(), &'static str> {
    if limits.max_storage_buffers_per_shader_stage < STORAGE_BUFFERS_NEEDED {
        return Err("fewer storage buffers per shader stage than the shapes pipeline reads (a GLES 3.0 or \
                    WebGL2-class device): the software canvas draws instead");
    }
    match device {
        wgpu::DeviceType::Cpu if !accept_cpu => Err(
            "a CPU rasteriser, not a GPU: under Prefer::Auto the software canvas is faster \
             (FULGURITE_BACKEND=gpu takes it anyway)",
        ),
        _ => Ok(()),
    }
}

/// **Whether a Vulkan-only look says there is no GPU to open** — M93/T93.2
/// (R-g-close-70). Asked before an instance with every back end is
/// opened for a renderer that refuses a CPU rasteriser (`Prefer::Auto`).
///
/// An instance's back ends stay loaded after it is dropped: on a machine
/// whose only adapter was llvmpipe, a window that refused it kept the
/// Vulkan and the GL back ends' memory, about half of it GL's
/// (`docs/results-gpu.md` §5). So Vulkan is asked first, alone, and when
/// every adapter it lists is one [`accept_adapter`] refuses, the other
/// back ends are not started and the caller keeps the software canvas.
///
/// **No look, or a look that finds a usable adapter, opens as before**:
/// `apis` without Vulkan or with Vulkan only (the instance itself is then
/// the look), a build without the `vulkan` back end, and a Vulkan with no
/// adapter at all (no driver: the GPU may be GL's, Metal's or DX12's).
/// What this gives up is a GPU only GL can drive on a machine that also
/// has a Vulkan CPU rasteriser, an older GPU with Mesa's lavapipe
/// installed: under `Auto` it gets the software canvas, and
/// `FULGURITE_BACKEND=gpu` still takes it.
fn only_a_cpu_on_vulkan(apis: GpuApis) -> bool {
    if apis == GpuApis::VULKAN
        || !apis.contains(GpuApis::VULKAN)
        || !wgpu::Instance::enabled_backend_features().contains(wgpu::Backends::VULKAN)
    {
        return false;
    }
    let Some(look) = instance(GpuApis::VULKAN) else { return false };
    let found: Vec<_> = pollster::block_on(look.enumerate_adapters(wgpu::Backends::VULKAN))
        .into_iter()
        .map(|a| {
            let i = a.get_info();
            (i.name, i.device_type, a.limits())
        })
        .collect();
    let refused = vulkan_shows_no_gpu(found.iter().map(|(_, t, l)| (*t, l)));
    if refused {
        let names: Vec<&str> = found.iter().map(|(n, ..)| n.as_str()).collect();
        eprintln!(
            "fulgurite: not using {} (Vulkan): a CPU rasteriser, not a GPU, and the only adapter Vulkan lists; \
             the other back ends were not started (FULGURITE_BACKEND=gpu takes it anyway)",
            names.join(", ")
        );
    }
    refused
}

/// [`only_a_cpu_on_vulkan`]'s decision, on what Vulkan listed: true when
/// it listed adapters and [`accept_adapter`] refuses every one under
/// `Prefer::Auto`.
fn vulkan_shows_no_gpu<'a>(adapters: impl Iterator<Item = (wgpu::DeviceType, &'a wgpu::Limits)>) -> bool {
    let mut any = false;
    for (device, limits) in adapters {
        any = true;
        if accept_adapter(device, limits, false).is_ok() {
            return false;
        }
    }
    any
}

/// How many read-only storage buffers the shapes pipeline's fragment stage
/// binds (`shader.wgsl`'s gradient stops and glass materials): the least an
/// adapter must offer per shader stage for [`accept_adapter`] to take it.
pub const STORAGE_BUFFERS_NEEDED: u32 = 2;

/// Whether this build has a GPU back end for the platform it runs on
/// (M92/T92.21). The back ends are this crate's `vulkan`, `gles`, `metal`
/// and `dx12` features, and a build can name none, or only ones its
/// target does not have (`metal` alone, on Linux).
#[doc(hidden)]
pub fn has_backend() -> bool {
    !wgpu::Instance::enabled_backend_features().is_empty()
}

/// The wgpu instance, or `None` where [`has_backend`] is false.
/// `wgpu::Instance::new` **panics** in such a build; every constructor
/// here answers "no adapter" instead, which is what a window falls back
/// to the software canvas on.
///
/// **One thread at a time creates an instance** ([`INSTANCE_LOCK`],
/// R-g-close-82): every instance this crate opens is made here, under it.
fn instance(apis: GpuApis) -> Option<wgpu::Instance> {
    has_backend().then(|| {
        let mut d = wgpu::InstanceDescriptor::new_without_display_handle();
        // **No shader source in the SPIR-V on Android** (M92/T92.82,
        // R-g-close-61). A debug build's `InstanceFlags::DEBUG` makes naga
        // emit an OpSource instruction with WGSL as the source language (10), which the
        // Android emulator's Vulkan translator does not know: its process
        // crashed on the first shader module. The flag's other half,
        // object labels, is a debugger's, and a phone has none attached.
        #[cfg(target_os = "android")]
        d.flags.remove(wgpu::InstanceFlags::DEBUG);
        // `ALL` keeps wgpu's own default set, byte for byte.
        if apis != GpuApis::ALL {
            d.backends = backends(apis);
        }
        count_instance(d.backends & wgpu::Instance::enabled_backend_features());
        // A poisoned lock guards nothing: the `()` it holds has no state
        // a panic could have left half-written.
        let _one_at_a_time = INSTANCE_LOCK.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        wgpu::Instance::new(d)
    })
}

/// **Held across `wgpu::Instance::new`, so no two threads create an
/// instance at once** — R-g-close-82 (2026-11-28; `docs/results-gpu.md`,
/// "Instances are created one at a time").
///
/// On NVIDIA's Linux driver (580.178.04, Vulkan loader 1.3.275) two
/// threads creating Vulkan instances together, after an earlier instance
/// in the process was destroyed, crash the process: one thread is in the
/// driver's `vk_icdNegotiateLoaderICDInterfaceVersion` (an X round trip),
/// and the other calls a null pointer inside the loader's
/// `vkCreateInstance` or `vkEnumerateInstanceExtensionProperties`. A test
/// binary whose tests each made and dropped a `Gpu` met it about once in
/// 30 runs; `tests/instance_race.rs` meets it in every child process.
/// Creation alone, on a process's first instances, never crashed, and
/// with creation serialised by this lock a destruction on another thread
/// does not either (the same test), so the lock covers creation only and
/// an instance is still freed when its last user drops it — R-g-close-70's
/// saving (M93/T93.2) is untouched.
///
/// Only instances made through this crate are covered: a caller that
/// makes its own (`GpuContext::from_device`) and creates others on several
/// threads meets the driver's race unprotected.
static INSTANCE_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

/// Instances opened in this process, by the API each was asked to start —
/// `[Vulkan, GL, Metal, DX12]`, an instance counted once under every API
/// it named and this build has. For [`instances_with`].
static INSTANCES: [std::sync::atomic::AtomicUsize; 4] = [const { std::sync::atomic::AtomicUsize::new(0) }; 4];

fn count_instance(b: wgpu::Backends) {
    for (i, api) in [wgpu::Backends::VULKAN, wgpu::Backends::GL, wgpu::Backends::METAL, wgpu::Backends::DX12]
        .into_iter()
        .enumerate()
    {
        if b.contains(api) {
            INSTANCES[i].fetch_add(1, Ordering::Relaxed);
        }
    }
}

/// **How many wgpu instances this process has opened with `api` among
/// their back ends** — M93/T93.2 (R-g-close-70), for the test that asks
/// which back ends a refusal started. `api` is one of [`GpuApis`]'
/// single flags; a set answers its first.
///
/// A count and not a reading of memory, because what an instance costs is
/// what its back ends load, and that is decided by which ones it is asked
/// to start: a refused CPU adapter cost a window 117 MB of resident memory
/// on a CPU-only machine, about half of it the GL back end's
/// (`docs/results-gpu.md` §5).
#[doc(hidden)]
pub fn instances_with(api: GpuApis) -> usize {
    let i = [GpuApis::VULKAN, GpuApis::GLES, GpuApis::METAL, GpuApis::DX12].iter().position(|&a| api.contains(a));
    i.map_or(0, |i| INSTANCES[i].load(Ordering::Relaxed))
}

/// [`GpuApis`] as wgpu's `Backends` (M92/T92.81).
fn backends(apis: GpuApis) -> wgpu::Backends {
    let mut b = wgpu::Backends::empty();
    for (ours, theirs) in [
        (GpuApis::VULKAN, wgpu::Backends::VULKAN),
        (GpuApis::GLES, wgpu::Backends::GL),
        (GpuApis::METAL, wgpu::Backends::METAL),
        (GpuApis::DX12, wgpu::Backends::DX12),
    ] {
        if apis.contains(ours) {
            b |= theirs;
        }
    }
    b
}

/// [`GpuPower`] as wgpu's `PowerPreference`.
fn power(p: GpuPower) -> wgpu::PowerPreference {
    match p {
        GpuPower::Default => wgpu::PowerPreference::default(),
        GpuPower::LowPower => wgpu::PowerPreference::LowPower,
        GpuPower::HighPerformance => wgpu::PowerPreference::HighPerformance,
    }
}

/// [`GpuMemory`] as wgpu's `MemoryHints`.
fn memory(m: GpuMemory) -> wgpu::MemoryHints {
    match m {
        GpuMemory::Performance => wgpu::MemoryHints::Performance,
        GpuMemory::MemoryUsage => wgpu::MemoryHints::MemoryUsage,
    }
}

/// [`GpuPresent`] as wgpu's `PresentMode`.
fn present_mode(p: GpuPresent) -> wgpu::PresentMode {
    match p {
        GpuPresent::AutoVsync => wgpu::PresentMode::AutoVsync,
        GpuPresent::AutoNoVsync => wgpu::PresentMode::AutoNoVsync,
        GpuPresent::Fifo => wgpu::PresentMode::Fifo,
        GpuPresent::Mailbox => wgpu::PresentMode::Mailbox,
        GpuPresent::Immediate => wgpu::PresentMode::Immediate,
    }
}

/// Every adapter this process can see, as `(name, device type)` — for a
/// test that must know whether a machine is CPU-only before it asserts
/// what `Prefer::Auto` does there.
#[doc(hidden)]
pub fn adapters() -> Vec<(String, wgpu::DeviceType)> {
    adapters_on(GpuApis::ALL)
}

/// [`adapters`] on an instance that starts only `apis`' back ends: what
/// `only_a_cpu_on_vulkan` does with `GpuApis::VULKAN`, for the test that
/// opens and drops instances on several threads (R-g-close-82).
#[doc(hidden)]
pub fn adapters_on(apis: GpuApis) -> Vec<(String, wgpu::DeviceType)> {
    let Some(instance) = instance(apis) else { return Vec::new() };
    pollster::block_on(instance.enumerate_adapters(wgpu::Backends::all()))
        .into_iter()
        .map(|a| {
            let i = a.get_info();
            (format!("{} ({:?})", i.name, i.backend), i.device_type)
        })
        .collect()
}

/// An atlas ran out of room mid-frame, and which one.
///
/// Answered by resetting **the atlas that overflowed** and building the
/// frame again (M92/T92.82); if a frame's glyphs or path masks do not fit
/// an *empty* atlas either, by growing it and building again, up to the
/// device's texture limit (M51/T51.1), and one image larger than the
/// image atlas by growing that atlas to hold it (`ImageSide`,
/// M91/T91.66). Only past that is anything dropped, and then it is
/// counted ([`AtlasStats::give_ups`]) and logged once.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Overflow {
    Glyph,
    /// The path atlas (M92/T92.82).
    Path,
    Image,
    /// One image needs an image atlas of at least this edge (M91/T91.66).
    ImageSide(u32),
}

impl Overflow {
    /// Which overflow a frame answers when it met several — M94/T94.10
    /// (R-h-gpu-1). Every kind but `Image` is answered by growing an
    /// atlas, so it outranks a set of images that does not fit; a glyph
    /// overflow outranks a path one, and a wider image a narrower one
    /// (growing for it holds both).
    fn rank(self) -> (u8, u32) {
        match self {
            Overflow::Glyph => (4, 0),
            Overflow::Path => (3, 0),
            Overflow::ImageSide(side) => (2, side),
            Overflow::Image => (1, 0),
        }
    }

    /// Keep `o` in `held` if it outranks what `held` has — the one rule,
    /// inside a region's walk and across a frame's regions alike. Until
    /// T94.10 the walk kept the *last* overflow unless the held one was a
    /// glyph's, so a set of images that did not fit erased an earlier
    /// image wider than the atlas, or an earlier path overflow: the atlas
    /// that growing would have fixed was never grown, and those images or
    /// path tiles stayed missing on every frame.
    fn keep(held: &mut Result<(), Overflow>, o: Overflow) {
        if held.as_ref().err().is_none_or(|h| o.rank() > h.rank()) {
            *held = Err(o);
        }
    }
}

/// **The device this renderer drew with is gone** — M92/T92.80
/// (R-g-gpu-2): wgpu's device-lost callback ran, or its uncaptured-error
/// handler did (an out-of-memory or validation error outside any scope,
/// after which nothing the device holds can be trusted). `reason` is
/// what wgpu said, the first time.
///
/// Answered by [`Gpu::present`] and [`Gpu::lost`]. Nothing drawn on such
/// a device reaches the target, so the caller's only way on is another
/// renderer: the window crate's is the software canvas, for every window
/// on the context.
#[derive(Clone, Debug, PartialEq, Eq)]
// bound: one reason, set once when the device is lost
pub struct DeviceLost {
    /// What wgpu reported, with which of the two hooks heard it.
    pub reason: String,
}

impl std::fmt::Display for DeviceLost {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "the GPU device was lost: {}", self.reason)
    }
}

impl std::error::Error for DeviceLost {}

/// What the two hooks write and the frame reads (M92/T92.80). `Send` and
/// `Sync`, because wgpu may call either hook on another thread; the
/// context that reads it is not.
#[derive(Default)]
// bound: one reason, set once when the device is lost
struct LostFlag {
    lost: AtomicBool,
    /// The first report, for [`DeviceLost::reason`].
    reason: Mutex<Option<String>>,
}

impl LostFlag {
    /// Mark the device lost, keeping the first reason, and say so once.
    fn set(&self, reason: String) {
        let mut first = self.reason.lock().unwrap_or_else(|e| e.into_inner());
        if first.is_none() {
            eprintln!("fulgurite: the GPU device is lost ({reason}); nothing more is drawn on it");
            *first = Some(reason);
        }
        self.lost.store(true, Ordering::Release);
    }
}

/// **One wgpu device, shared by every window's surface** — M89b/T89.10
/// (`docs/plan-windows.md`, "M89b: one wgpu device, a surface per window").
///
/// The instance, the adapter, the device and its queue, the adapter's
/// name, the pipeline and layouts that do not depend on a surface's format,
/// and the samplers. A [`Gpu`] holds it by `Rc` and adds a surface; the
/// window layer keeps a `Weak` and makes a new context when none is alive,
/// so a second window costs a surface rather than a second device:
/// +1.0 MB resident over the software canvas instead of +17.5
/// (`docs/results-windows.md` T89.10; `docs/results-gpu.md` §5).
///
/// **A pipeline built against a surface's format is not shared blindly**
/// (second review P11): each surface picks its format from its own
/// capabilities, and the blit pipeline that writes it is cached here keyed
/// by that format, so a second surface with another format builds its own.
/// The shapes pipeline writes the target, whose format is fixed
/// (`TARGET_FORMAT`), and is shared.
///
/// Not `Send`: it is shared by `Rc`, on the one thread a window loop runs.
pub struct GpuContext {
    instance: wgpu::Instance,
    adapter: wgpu::Adapter,
    device_type: wgpu::DeviceType,
    device: wgpu::Device,
    queue: wgpu::Queue,
    // bound: one adapter name, set when the device is made
    adapter_name: String,
    pipeline: wgpu::RenderPipeline,
    blit_shader: wgpu::ShaderModule,
    /// The blit pipelines made so far, by the surface format each targets.
    // bound: one pipeline per surface format a window asks for
    blits: RefCell<Vec<(wgpu::TextureFormat, wgpu::RenderPipeline)>>,
    bind_layout: wgpu::BindGroupLayout,
    blit_layout: wgpu::BindGroupLayout,
    src_layout: wgpu::BindGroupLayout,
    sampler: wgpu::Sampler,
    linear: wgpu::Sampler,
    /// The largest glyph atlas this device can hold.
    max_atlas: u32,
    /// Set by the device-lost callback and the uncaptured-error handler
    /// (M92/T92.80); every surface on the context reads it.
    lost: Arc<LostFlag>,
    /// **A fault switch** — M92/T92.80, like `FULGURITE_GPU_DROP_FIRST`:
    /// the device is destroyed after this many more presents of any
    /// surface on it, which fires the lost callback as a driver reset
    /// would. `FULGURITE_GPU_LOSE_AFTER=n` in a debug build, or
    /// [`Gpu::lose_after`].
    lose_after: Cell<Option<u32>>,
}

impl GpuContext {
    /// The adapter, the device and the shared objects, on `instance` —
    /// compatible with `surface` when there is one.
    ///
    /// `limits` is what the device is asked for: the adapter's own, except
    /// in the test that asks for a WebGL2-class device on any adapter
    /// ([`Gpu::headless_limited`]), where `check` false skips the
    /// acceptance check so that the error scope is what answers.
    fn open(
        instance: wgpu::Instance,
        surface: Option<&wgpu::Surface<'static>>,
        accept_cpu: bool,
        limits: Option<wgpu::Limits>,
        check: bool,
        options: &GpuOptions,
    ) -> Option<GpuContext> {
        // `None` here is the whole CPU-fallback story: no adapter, no
        // GPU renderer, and the caller keeps its software canvas. A
        // machine with no driver, a container with no `/dev/dri`, a
        // remote session — all of them arrive here, and none of them is
        // an error worth taking a window down for.
        //
        // **"No adapter" includes a CPU one, unless asked** (M51/T51.2,
        // R9-F6). Where Mesa is installed and no driver works, the one
        // adapter wgpu finds is llvmpipe; `request_adapter` does not say
        // so, so its device type is checked below by `accept_adapter`.
        let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: power(options.power),
            force_fallback_adapter: false,
            compatible_surface: surface,
            apply_limit_buckets: false,
        }))
        .ok()?;
        let info = adapter.get_info();
        let limits = limits.unwrap_or_else(|| adapter.limits());
        let accepted = if check { accept_adapter(info.device_type, &limits, accept_cpu) } else { Ok(()) };
        if let Err(why) = accepted {
            // Before a device is made, so a refused adapter costs no
            // context. Once per construction, which is once per window
            // (and per resume): the caller's fallback line says what it
            // chose, and this says why.
            eprintln!("fulgurite: not using {} ({:?}): {why}", info.name, info.backend);
            return None;
        }

        let (device, queue) = pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor {
            label: Some("fulgurite"),
            // The adapter's own limits, so the request cannot fail for
            // asking too much; `accept_adapter` has checked them against
            // what the pipeline below binds.
            required_limits: limits,
            // M92/T92.81 (R-g-gpu-5): the program's, `MemoryUsage`
            // by default.
            memory_hints: memory(options.memory),
            ..Default::default()
        }))
        .ok()?;
        Self::assemble(instance, adapter, device, queue, true)
    }

    /// **A context on a device the caller made** — M92/T92.81 (R-g-gpu-3).
    /// The shapes pipeline, the layouts and the samplers are built on
    /// `device`, and every [`Gpu`] made on the answer
    /// ([`Gpu::on_context`], [`Gpu::for_window_in`]) draws with it and
    /// submits to `queue`. `adapter` is what the device came from (a
    /// surface asks it for its capabilities), and `instance` what a surface
    /// is made on.
    ///
    /// `None` when the device cannot run the shapes pipeline: fewer than
    /// [`STORAGE_BUFFERS_NEEDED`] fragment storage buffers, or a creation
    /// that failed under the validation scope.
    ///
    /// **The device's lost callback and uncaptured-error handler stay the
    /// caller's**: this installs neither (each is one slot on the device,
    /// and taking it would silence the caller's), so [`GpuContext::lost`]
    /// answers `None` on it and the device's loss is the caller's to see
    /// (M92/T92.80).
    pub fn from_device(
        instance: &wgpu::Instance,
        adapter: &wgpu::Adapter,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
    ) -> Option<Rc<GpuContext>> {
        let info = adapter.get_info();
        if let Err(why) = accept_adapter(info.device_type, &device.limits(), true) {
            eprintln!("fulgurite: not using the caller's device on {} ({:?}): {why}", info.name, info.backend);
            return None;
        }
        Self::assemble(instance.clone(), adapter.clone(), device.clone(), queue.clone(), false).map(Rc::new)
    }

    /// What every context holds, built on `device`: the pipeline, the
    /// layouts, the samplers. `hooks`: install the lost callback and the
    /// uncaptured-error handler (M92/T92.80), which a caller's device keeps
    /// as its own.
    fn assemble(
        instance: wgpu::Instance,
        adapter: wgpu::Adapter,
        device: wgpu::Device,
        queue: wgpu::Queue,
        hooks: bool,
    ) -> Option<GpuContext> {
        let info = adapter.get_info();

        // **A lost device is a flag, not a panic** (M92/T92.80, R-g-gpu-2).
        // Both hooks may run on another thread and the context is not
        // `Send`, so each only marks the flag every surface reads. wgpu's
        // default uncaptured-error handler panics, and it was what a loss
        // reached first: the next readback's map of an invalid buffer.
        let lost = Arc::new(LostFlag::default());
        if hooks {
            let on_lost = lost.clone();
            device.set_device_lost_callback(move |why, msg| {
                on_lost.set(if msg.is_empty() { format!("{why:?}") } else { format!("{why:?}: {msg}") })
            });
            let on_error = lost.clone();
            device.on_uncaptured_error(Arc::new(move |e: wgpu::Error| on_error.set(format!("uncaptured error: {e}"))));
        }

        // **Every creation below is under a validation scope** (M92/T92.55,
        // R-g-gpu-1). An error in one went to wgpu's uncaptured-error
        // handler, which panics, so a device the acceptance check above
        // did not foresee ended the program instead of answering `None`,
        // which is the software canvas.
        let scope = device.push_error_scope(wgpu::ErrorFilter::Validation);

        // Name, backend **and device type** (M51 §0 rule 1): llvmpipe is
        // an adapter for parity and not evidence about a discrete GPU, so
        // every gate's first line must say which kind it ran on.
        let adapter_name = format!("{} ({:?}, {:?})", info.name, info.backend, info.device_type);

        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("fulgurite shapes"),
            source: wgpu::ShaderSource::Wgsl(include_str!("shader.wgsl").into()),
        });
        let blit_shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("fulgurite blit"),
            source: wgpu::ShaderSource::Wgsl(include_str!("blit.wgsl").into()),
        });

        let bind_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("fulgurite binds"),
            entries: &[
                uniform_entry(0),
                texture_entry(1),
                texture_entry(2),
                sampler_entry(3),
                storage_entry(4),
                storage_entry(5),
                texture_entry(6),
            ],
        });
        // **Read by the vertex stage as well** (M92/T92.82, R-g-gpu-9): a
        // glass panel's adaptive-tint mean is sampled once per vertex,
        // not once per fragment.
        let vertex_too = |mut e: wgpu::BindGroupLayoutEntry| {
            e.visibility = wgpu::ShaderStages::VERTEX_FRAGMENT;
            e
        };
        let src_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("fulgurite glass source"),
            entries: &[vertex_too(texture_entry(0)), vertex_too(sampler_entry(1))],
        });
        let blit_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("fulgurite blit binds"),
            entries: &[texture_entry(0), sampler_entry(1)],
        });

        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("fulgurite sampler"),
            // Nearest, not linear. A glyph quad is placed at integer
            // pixels and its uv rect covers whole texels, so nearest is
            // an exact lookup — the same bytes `draw_run` blits. Linear
            // would soften every glyph by a quarter pixel against the
            // software arm for nothing.
            mag_filter: wgpu::FilterMode::Nearest,
            min_filter: wgpu::FilterMode::Nearest,
            ..Default::default()
        });
        let linear = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("fulgurite linear sampler"),
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            address_mode_u: wgpu::AddressMode::ClampToEdge,
            address_mode_v: wgpu::AddressMode::ClampToEdge,
            ..Default::default()
        });

        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("fulgurite shapes"),
            layout: Some(&device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
                label: None,
                bind_group_layouts: &[Some(&bind_layout), Some(&src_layout)],
                immediate_size: 0,
            })),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vs"),
                compilation_options: Default::default(),
                buffers: &[Some(wgpu::VertexBufferLayout {
                    array_stride: core::mem::size_of::<Quad>() as u64,
                    step_mode: wgpu::VertexStepMode::Instance,
                    attributes: &wgpu::vertex_attr_array![
                        0 => Float32x4, 1 => Float32x4, 2 => Float32x4,
                        3 => Float32x4, 4 => Float32x4, 5 => Uint32, 6 => Uint32x2
                    ],
                })],
            },
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some("fs"),
                compilation_options: Default::default(),
                targets: &[Some(wgpu::ColorTargetState {
                    format: TARGET_FORMAT,
                    blend: Some(SHAPES_BLEND),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
            }),
            primitive: wgpu::PrimitiveState {
                topology: wgpu::PrimitiveTopology::TriangleStrip,
                ..Default::default()
            },
            depth_stencil: None,
            multisample: wgpu::MultisampleState::default(),
            multiview_mask: None,
            cache: None,
        });

        if let Some(e) = pollster::block_on(scope.pop()) {
            // The words are `scripts/gpu_skip.sh`'s FAULT (M96/T96.9,
            // R-j-gpu-5): a shader or layout that fails validation on a
            // working GPU is a failure, not "no adapter on this machine".
            eprintln!("fulgurite: not using {adapter_name}: its pipeline could not be made: {e}");
            return None;
        }

        #[allow(unused_mut)]
        let mut max_atlas = device.limits().max_texture_dimension_2d;
        // **A fault switch, debug builds only** — M51/T51.1, like
        // `FULGURITE_GPU_DROP_FIRST`. `FULGURITE_GPU_ATLAS_MAX=n` caps the glyph
        // atlas at `n` texels (and the image atlas, since M91/T91.66, which
        // grows to the same limit), so a live gate can make an ordinary window
        // give up and see the count reach `app.perf`. With growth to the
        // device limit, nothing on a real screen gets there.
        #[cfg(debug_assertions)]
        if let Some(n) = std::env::var("FULGURITE_GPU_ATLAS_MAX").ok().and_then(|v| v.parse::<u32>().ok()) {
            max_atlas = max_atlas.min(n.max(1));
        }

        Some(GpuContext {
            lost,
            #[cfg(debug_assertions)]
            lose_after: Cell::new(std::env::var("FULGURITE_GPU_LOSE_AFTER").ok().and_then(|v| v.parse().ok())),
            #[cfg(not(debug_assertions))]
            lose_after: Cell::new(None),
            instance,
            adapter,
            device_type: info.device_type,
            device,
            queue,
            adapter_name,
            pipeline,
            blit_shader,
            blits: RefCell::new(Vec::new()),
            bind_layout,
            blit_layout,
            src_layout,
            sampler,
            linear,
            max_atlas,
        })
    }

    /// Which device this is — the name every surface on it reports.
    pub fn adapter(&self) -> &str {
        &self.adapter_name
    }

    /// **Whether the device is gone**, and what wgpu said — M92/T92.80.
    /// One answer for every surface on the context.
    pub fn lost(&self) -> Option<DeviceLost> {
        if !self.lost.lost.load(Ordering::Acquire) {
            return None;
        }
        let reason = self.lost.reason.lock().unwrap_or_else(|e| e.into_inner()).clone();
        Some(DeviceLost { reason: reason.unwrap_or_default() })
    }

    /// The cheap half of [`GpuContext::lost`], for the frame's guards.
    fn is_lost(&self) -> bool {
        self.lost.lost.load(Ordering::Acquire)
    }

    /// One present of a surface on this context: the fault switch counts
    /// it, and destroys the device on the last (M92/T92.80).
    fn count_present(&self) {
        if let Some(n) = self.lose_after.get() {
            if n <= 1 {
                self.lose_after.set(None);
                eprintln!("fulgurite: FULGURITE_GPU_LOSE_AFTER: destroying the device");
                self.device.destroy();
                // `destroy` only marks the device; wgpu calls the lost
                // callback from the next maintenance, once the queue is
                // empty. A real loss reported by the driver calls it inside
                // the failing call instead, so the frame path polls nothing:
                // this switch does it for itself.
                let _ = self.device.poll(wgpu::PollType::wait_indefinitely());
            } else {
                self.lose_after.set(Some(n - 1));
            }
        }
    }

    /// The surface formats blit pipelines have been built for, in the order
    /// they were first asked for — one per distinct format, however many
    /// surfaces share it (second review P11).
    pub fn blit_formats(&self) -> Vec<wgpu::TextureFormat> {
        self.blits.borrow().iter().map(|(f, _)| *f).collect()
    }

    /// The blit pipeline writing `format`, built on first use.
    ///
    /// **Never an sRGB format** (M96/T96.17, R-j-gpu-1): the target holds
    /// sRGB-encoded bytes, and a pass writing an `*Srgb` attachment encodes
    /// them a second time. Every way a frame leaves the target — the
    /// window's present and [`Gpu::blit_to`] — writes through a non-sRGB
    /// view, and this assertion is what holds the next one to it.
    fn blit_for(&self, format: wgpu::TextureFormat) -> wgpu::RenderPipeline {
        assert!(
            !format.is_srgb(),
            "fulgurite: a blit into {format:?} would encode the target's sRGB bytes again; write through a {:?} view",
            format.remove_srgb_suffix()
        );
        if let Some((_, p)) = self.blits.borrow().iter().find(|(f, _)| *f == format) {
            return p.clone();
        }
        let device = &self.device;
        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("fulgurite blit"),
            layout: Some(&device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
                label: None,
                bind_group_layouts: &[Some(&self.blit_layout)],
                immediate_size: 0,
            })),
            vertex: wgpu::VertexState {
                module: &self.blit_shader,
                entry_point: Some("vs"),
                compilation_options: Default::default(),
                buffers: &[],
            },
            fragment: Some(wgpu::FragmentState {
                module: &self.blit_shader,
                entry_point: Some("fs"),
                compilation_options: Default::default(),
                targets: &[Some(format.into())],
            }),
            primitive: wgpu::PrimitiveState::default(),
            depth_stencil: None,
            multisample: wgpu::MultisampleState::default(),
            multiview_mask: None,
            cache: None,
        });
        self.blits.borrow_mut().push((format, pipeline.clone()));
        pipeline
    }
}

impl Gpu {
    /// A renderer with no window: draws into a texture, read back with
    /// [`Gpu::read_rgba`].
    ///
    /// This is what the tests use, and it is why the GPU path can be
    /// held to the software path's pixels without a display.
    ///
    /// **Any adapter, a CPU rasteriser included** (M51/T51.2): parity on
    /// a machine whose only adapter is llvmpipe is still parity, because
    /// the atlas, the quads and the damage logic are CPU-side code.
    ///
    /// `None` with no adapter, and for a size past the device's texture
    /// limit (M91/T91.67): see [`Gpu::max_texture_side`].
    pub fn headless(width: u32, height: u32) -> Option<Gpu> {
        Self::build(width, height, None, true, &GpuOptions::DEFAULT)
    }

    /// [`Gpu::headless`], its device opened with `options` (M92/T92.81):
    /// the APIs, the power preference and the memory hints. A headless
    /// renderer has no surface, so the present mode and the latency are not
    /// read.
    pub fn headless_with(width: u32, height: u32, options: &GpuOptions) -> Option<Gpu> {
        Self::build(width, height, None, true, options)
    }

    /// **A renderer with no window on a context that exists** — M92/T92.81
    /// (R-g-gpu-3): on a caller's device ([`GpuContext::from_device`]), or
    /// beside a window's surface on the window's. It draws into a target of
    /// its own, which [`Gpu::read_rgba`] reads back and [`Gpu::blit_to`]
    /// draws into a caller's texture.
    pub fn on_context(ctx: &Rc<GpuContext>, width: u32, height: u32) -> Option<Gpu> {
        Self::on(ctx.clone(), None, width, height, &GpuOptions::DEFAULT)
    }

    /// [`Gpu::headless`], refusing a CPU adapter unless `accept_cpu` —
    /// the window's rule without a window, for the test that proves it.
    #[doc(hidden)]
    pub fn headless_accepting(width: u32, height: u32, accept_cpu: bool) -> Option<Gpu> {
        Self::build(width, height, None, accept_cpu, &GpuOptions::DEFAULT)
    }

    /// [`Gpu::headless`] on a device asked for `limits` instead of the
    /// adapter's — M92/T92.55, for the test that requests a WebGL2-class
    /// device on whatever adapter the machine has. `check` false skips
    /// [`accept_adapter`], so the pipeline's error scope is what answers.
    #[doc(hidden)]
    pub fn headless_limited(width: u32, height: u32, limits: wgpu::Limits, check: bool) -> Option<Gpu> {
        let ctx = Rc::new(GpuContext::open(instance(GpuApis::ALL)?, None, true, Some(limits), check, &GpuOptions::DEFAULT)?);
        Self::on(ctx, None, width, height, &GpuOptions::DEFAULT)
    }

    /// A renderer that owns a swapchain on `window`.
    ///
    /// `window` must be `Send + Sync` and outlive the renderer, which is
    /// what wgpu's safe surface constructor asks for; `fulgurite-winit`
    /// holds its window in an `Arc` for exactly this.
    ///
    /// `accept_cpu`: whether a CPU rasteriser counts as an adapter
    /// ([`accept_adapter`]). `fulgurite-winit` passes it for
    /// `Prefer::Gpu` only, so `Prefer::Auto` on a Mesa-only machine gets
    /// `None` and keeps the software canvas. Without it, Vulkan is asked
    /// alone first, and a list of CPU rasterisers starts no other back end
    /// (`only_a_cpu_on_vulkan`, M93/T93.2).
    ///
    /// `options` (M92/T92.81, `Program::gpu`): the APIs, power preference
    /// and memory hints the device is opened with, and the present mode
    /// and frame latency the surface is configured with.
    pub fn for_window<W>(window: W, width: u32, height: u32, accept_cpu: bool, options: &GpuOptions) -> Option<Gpu>
    where
        W: wgpu::DisplayAndWindowHandle + 'static,
    {
        Self::build(width, height, Some(Box::new(window)), accept_cpu, options)
    }

    /// [`Gpu::for_window`] and [`Gpu::headless`]: a new context, then one
    /// surface on it (or none).
    fn build(
        width: u32,
        height: u32,
        window: Option<Box<dyn wgpu::DisplayAndWindowHandle>>,
        accept_cpu: bool,
        options: &GpuOptions,
    ) -> Option<Gpu> {
        if !accept_cpu && only_a_cpu_on_vulkan(options.apis) {
            return None;
        }
        let instance = instance(options.apis)?;
        // M96/T96.9 (R-j-gpu-5): a surface that cannot be made says so,
        // in words `scripts/gpu_skip.sh` files as a failure: the caller's
        // fallback line ("no usable GPU adapter") is the same for it as for
        // a machine with no GPU, and the two must not be one verdict.
        let surface = match window {
            Some(w) => match instance.create_surface(wgpu::SurfaceTarget::DisplayAndWindow(w)) {
                Ok(s) => Some(s),
                Err(e) => {
                    eprintln!("fulgurite: the surface could not be made: {e}");
                    return None;
                }
            },
            None => None,
        };
        let ctx = Rc::new(GpuContext::open(instance, surface.as_ref(), accept_cpu, None, true, options)?);
        Self::on(ctx, surface, width, height, options)
    }

    /// **A surface on a context that already exists** — M89b/T89.10. What a
    /// second window does: the device, the queue, the shapes pipeline, the
    /// layouts and the samplers are `ctx`'s; the surface, its configuration,
    /// the target, the scratch, the bind groups, the instance buffers and
    /// the atlases (glyph, path and image) are this window's own. The image atlas especially:
    /// two programs' `ImageId(0)` are different images (P25), and the atlas
    /// keys by id.
    ///
    /// **A surface `ctx`'s adapter cannot present to gets a context of its
    /// own**, with one line on stderr, which is [`Gpu::for_window`]: `window`
    /// is cloned for that, because the first surface made from it is
    /// dropped. `None` when the context's adapter is a CPU rasteriser and
    /// `accept_cpu` is false ([`accept_adapter`]), as for a new context, or
    /// when the surface cannot be made, which says so on stderr in words
    /// `scripts/gpu_skip.sh` files as a failure, not as no adapter
    /// (M96/T96.9).
    /// Of `options`, the present mode and the latency are this surface's;
    /// the device is `ctx`'s, made with the options it was made with.
    pub fn for_window_in<W>(
        ctx: &Rc<GpuContext>,
        window: W,
        width: u32,
        height: u32,
        accept_cpu: bool,
        options: &GpuOptions,
    ) -> Option<Gpu>
    where
        W: wgpu::DisplayAndWindowHandle + Clone + 'static,
    {
        if let Err(why) = accept_adapter(ctx.device_type, &ctx.device.limits(), accept_cpu) {
            eprintln!("fulgurite: not using {}: {why}", ctx.adapter_name);
            return None;
        }
        let surface = match ctx
            .instance
            .create_surface(wgpu::SurfaceTarget::DisplayAndWindow(Box::new(window.clone())))
        {
            Ok(s) => s,
            Err(e) => {
                // As in `build` (M96/T96.9): not "no adapter".
                eprintln!("fulgurite: the surface could not be made on {}: {e}", ctx.adapter_name);
                return None;
            }
        };
        if !ctx.adapter.is_surface_supported(&surface) {
            eprintln!(
                "fulgurite: {} cannot present to this window; it gets a GPU context of its own",
                ctx.adapter_name
            );
            drop(surface);
            return Self::for_window(window, width, height, accept_cpu, options);
        }
        Self::on(ctx.clone(), Some(surface), width, height, options)
    }

    /// The context this surface draws with — for a window layer that
    /// shares it with the next window (`Rc::downgrade`).
    pub fn context(&self) -> &Rc<GpuContext> {
        &self.ctx
    }

    /// The format the surface was configured with, which the blit pipeline
    /// targets — `TARGET_FORMAT`'s `Rgba8Unorm` for a headless renderer.
    pub fn surface_format(&self) -> wgpu::TextureFormat {
        self.config.format
    }

    /// The present mode and the frame latency the surface was configured
    /// with (M92/T92.81): the program's `GpuOptions`, or what the surface
    /// fell back to. For a headless renderer, the defaults, unused.
    pub fn surface_present(&self) -> (wgpu::PresentMode, u32) {
        (self.config.present_mode, self.config.desired_maximum_frame_latency)
    }

    /// One surface's state on `ctx`: its configuration (from **its own**
    /// capabilities), the blit pipeline for its format (the context's cache),
    /// and everything per window.
    ///
    /// **`None` past the device's texture limit** (M91/T91.67, R-wgpu-8):
    /// the target is a texture of the window's size, and wgpu panicked in
    /// `create_texture` past `max_texture_dimension_2d`. The limit is read
    /// from the device, with one line on stderr naming it; a window then
    /// keeps the software canvas, which has none.
    fn on(
        ctx: Rc<GpuContext>,
        surface: Option<wgpu::Surface<'static>>,
        width: u32,
        height: u32,
        options: &GpuOptions,
    ) -> Option<Gpu> {
        let (width, height) = (width.max(1), height.max(1));
        let limit = ctx.device.limits().max_texture_dimension_2d;
        if width > limit || height > limit {
            eprintln!(
                "fulgurite: not using {}: a {width}x{height} target is past its texture limit of {limit}",
                ctx.adapter_name
            );
            return None;
        }
        let device = ctx.device.clone();
        // `get_default_config` and then override the format: a
        // configuration built by hand goes stale every time wgpu adds a
        // field, and this one has to be rebuilt on every resize.
        let default = surface.as_ref().and_then(|s| s.get_default_config(&ctx.adapter, width, height));
        let mut config = match (&surface, default) {
            (Some(s), Some(mut c)) => {
                let caps = s.get_capabilities(&ctx.adapter);
                // Prefer a **non-sRGB** format, matching the target: the
                // blit is a copy, and an sRGB surface would re-encode
                // colours the software arm leaves alone.
                // **Where it offers only sRGB ones** (M96/T96.17,
                // R-j-gpu-1's sibling), the surface keeps its format and
                // every frame is written through a non-sRGB view of it,
                // which [`surface_formats`] names and the configuration
                // allows.
                let (format, view) = surface_formats(&caps.formats, c.format);
                c.format = format;
                c.view_formats = if view == format { vec![] } else { vec![view] };
                // Vsync by default. A UI that renders faster than the
                // display refreshes is spending power on frames nobody
                // sees, and the frame loop is already "redraw when
                // something changed". **The program's choice since
                // M92/T92.81** (`Program::gpu`): an `Auto` mode is wgpu's
                // to resolve, and any other is taken only where the
                // surface offers it.
                let wanted = present_mode(options.present);
                c.present_mode = match wanted {
                    wgpu::PresentMode::AutoVsync | wgpu::PresentMode::AutoNoVsync => wanted,
                    m if caps.present_modes.contains(&m) => m,
                    m => {
                        eprintln!("fulgurite: the surface does not offer {m:?}; presenting AutoVsync");
                        wgpu::PresentMode::AutoVsync
                    }
                };
                // **One frame queued, not wgpu's two** (M92/T92.81,
                // R-g-gpu-12; D4): a frame drawn for an input is shown at
                // the next refresh, not behind another.
                c.desired_maximum_frame_latency = options.max_frame_latency.max(1);
                s.configure(&device, &c);
                c
            }
            _ => {
                let mut c = default_config(width, height);
                c.format = TARGET_FORMAT;
                c
            }
        };
        config.width = width;
        config.height = height;
        // The blit pipeline is built against whatever the surface
        // accepted, which is why the configuration is settled first —
        // and **taken from the context's cache by that format** (second
        // review P11): a second surface with another format gets its own.
        let blit_pipeline = ctx.blit_for(view_format(&config));
        let max_atlas = ctx.max_atlas;
        let glyph_start = GLYPH_ATLAS.min(max_atlas);
        let (target, target_view) = make_target(&device, width, height);
        let globals = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("fulgurite globals"),
            size: core::mem::size_of::<Globals>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let quads = make_quad_buffer(&device, 256);
        let grads = make_grad_buffer(&device, 4);
        let mats = make_mat_buffer(&device, 2);
        let placeholder = make_atlas_texture(&device, 1, TARGET_FORMAT)
            .create_view(&wgpu::TextureViewDescriptor::default());
        let glyph_tex = make_atlas_texture(&device, glyph_start, wgpu::TextureFormat::R8Unorm);
        // A 1x1 placeholder until an image command asks for a real one,
        // and the path atlas's until a path does (M92/T92.82).
        let image_tex = make_atlas_texture(&device, 1, wgpu::TextureFormat::Rgba8Unorm);
        let path_tex = make_atlas_texture(&device, 1, wgpu::TextureFormat::R8Unorm);

        let bind = make_bind(
            &device, &ctx.bind_layout, &globals, &glyph_tex, &image_tex, &path_tex, &ctx.sampler, &grads, &mats,
        );
        let blit_bind = make_blit_bind(&device, &ctx.blit_layout, &target_view, &ctx.sampler);
        let src_binds =
            make_src_binds(&device, &ctx.src_layout, &target_view, [&placeholder, &placeholder], &ctx.linear);

        Some(Gpu {
            device,
            queue: ctx.queue.clone(),
            adapter_name: ctx.adapter_name.clone(),
            surface,
            config,
            target,
            target_view,
            size: (width, height),
            pipeline: ctx.pipeline.clone(),
            blit_pipeline,
            bind_layout: ctx.bind_layout.clone(),
            blit_layout: ctx.blit_layout.clone(),
            bind,
            blit_bind,
            sampler: ctx.sampler.clone(),
            globals,
            quads,
            quad_cap: 256,
            grads,
            grad_cap: 4,
            mats,
            mat_cap: 2,
            scratch: None,
            placeholder,
            src_binds,
            src_layout: ctx.src_layout.clone(),
            linear: ctx.linear.clone(),
            glyph_tex,
            glyph_atlas: Atlas::new(glyph_start, max_atlas),
            path_tex,
            path_atlas: Atlas::new(1, max_atlas),
            image_tex,
            image_atlas: Atlas::new(1, max_atlas),
            cut_images: true,
            image_frames: HashMap::new(),
            image_drawn: HashMap::new(),
            image_used: HashSet::new(),
            image_gave_up: false,
            image_side_seen: 0,
            image_quiet: (0, 0),
            glyph_quiet: (0, 0),
            path_quiet: (0, 0),
            drew_whole: false,
            glyph_start,
            glass_plans: [None; 4],
            glass_next: 0,
            glass_searches: 0,
            bind_dirty: false,
            paint: None,
            paint_generation: 0,
            runs: runs::Runs::default(),
            images: None,
            #[cfg(debug_assertions)]
            drop_first: std::env::var("FULGURITE_GPU_DROP_FIRST").ok().and_then(|v| v.parse().ok()).unwrap_or(0),
            atlas_stats: AtlasStats { glyph_size: glyph_start, ..AtlasStats::default() },
            pending: None,
            submits: 0,
            max_atlas,
            frame: FrameScratch::default(),
            #[cfg(feature = "shader")]
            shaders: custom::Shaders::default(),
            ctx,
        })
    }

    /// Which device this ended up on — for a startup line, and for a
    /// benchmark that must say what it measured.
    pub fn adapter(&self) -> &str {
        &self.adapter_name
    }

    /// **Whether the device this surface draws with is gone** — M92/T92.80
    /// (R-g-gpu-2). The context's answer ([`GpuContext::lost`]), so every
    /// window sharing the device answers it at once, whichever of them
    /// presented when it went. Once it is `Some`, drawing does nothing,
    /// [`Gpu::read_rgba`] answers no pixels and [`Gpu::present`] answers
    /// the error: the renderer cannot come back, and a caller moves to
    /// another one.
    pub fn lost(&self) -> Option<DeviceLost> {
        self.ctx.lost()
    }

    /// **Destroy the device after `n` more presents** of any surface on
    /// this context — M92/T92.80's fault switch, which a debug build also
    /// takes from `FULGURITE_GPU_LOSE_AFTER=n`. `wgpu::Device::destroy`
    /// is what a driver reset looks like to wgpu: the lost callback fires
    /// and every object on the device becomes invalid. For tests; not for
    /// applications.
    #[doc(hidden)]
    pub fn lose_after(&self, n: u32) {
        self.ctx.lose_after.set(Some(n.max(1)));
    }

    /// The limits the device was made with — for the test that asks for a
    /// WebGL2-class device on this machine's adapter (M92/T92.55).
    #[doc(hidden)]
    pub fn device_limits(&self) -> wgpu::Limits {
        self.ctx.device.limits()
    }

    pub fn size(&self) -> (u32, u32) {
        self.size
    }

    /// The largest atlas side this renderer will make, in texels: the
    /// device's `max_texture_dimension_2d`, read from its limits (in a
    /// debug build, lowered by `FULGURITE_GPU_ATLAS_MAX`). An atlas grows
    /// to it, and an image with a longer side is refused (M91/T91.66). The
    /// target is held to the device's own limit, uncapped: a renderer
    /// past it is not made, and a resize past it clamps (M91/T91.67).
    pub fn max_texture_side(&self) -> u32 {
        self.max_atlas
    }

    /// Window searches a glass blur has run since this renderer was made —
    /// M98/T98.27 (R-m-gpu-3, `docs/results-costs-m98c.md`): one per blur
    /// value drawn, kept for the next frame, where it was one per glass
    /// panel per damage region per frame. Four blurs are kept, so a page
    /// of at most four distinct blurs adds 0 a frame once each was drawn.
    pub fn glass_searches(&self) -> u64 {
        self.glass_searches
    }

    /// The last frame's blur passes, each its capture (`[x0, y0, x1, y1]`,
    /// whole pixels), its direction (`0` across, `1` down) and its window's
    /// `(left, right)` reach in taps — for `tests/glass_parity.rs`'s gate
    /// that each window is bounded by its capture (M100/T100.22,
    /// R-o-gpu-1). Not for applications.
    #[doc(hidden)]
    pub fn last_blur_passes(&self) -> Vec<([f32; 4], usize, (u32, u32))> {
        self.frame
            .quads
            .iter()
            .filter(|q| q.kind == KIND_BLUR)
            .map(|q| (q.uv, (q.params[1] != 0.0) as usize, (q.params[2] as u32, q.params[3] as u32)))
            .collect()
    }

    /// The windows a glass blur of `blur` takes (`software::full_res_windows`
    /// of `software::blur_plan`), from [`Gpu::glass_plans`] when this blur
    /// was drawn lately, else searched and kept.
    fn glass_windows(&mut self, blur: f32) -> BlurWindows {
        let key = blur.to_bits();
        let side = self.size.0.max(self.size.1) as usize;
        if let Some((_, _, w)) = self.glass_plans.iter().flatten().find(|(b, s, _)| *b == key && *s == side) {
            return *w;
        }
        let (k, d, _) = fulgurite_shell::software::blur_plan(blur);
        let w = fulgurite_shell::software::full_res_windows(k, d, side);
        self.glass_plans[self.glass_next % self.glass_plans.len()] = Some((key, side, w));
        self.glass_next = self.glass_next.wrapping_add(1);
        self.glass_searches += 1;
        w
    }

    /// The atlases' resets, growths and give-ups so far, and the glyph
    /// atlas's edge — M51/T51.1 (R9-F1). A non-zero `give_ups` means a
    /// frame was drawn with glyphs or images missing.
    pub fn atlas_stats(&self) -> AtlasStats {
        let path_texels = self.path_atlas.texels_where(|k| matches!(k, MaskKey::Path { .. }));
        AtlasStats { path_texels, run_bytes: self.runs.bytes() as u64, ..self.atlas_stats }
    }

    /// Bytes held by the backdrop filter's two scratch targets —
    /// M51/T51.0's probe (R9-F9). Arithmetic on their descriptors, four
    /// bytes a texel, not a driver query. Two of the largest capture drawn
    /// since the last resize, not two targets (M102/T102.7, R-g-gpu-8).
    #[doc(hidden)]
    pub fn scratch_bytes(&self) -> u64 {
        self.scratch
            .iter()
            .flat_map(|(t, _)| t.iter())
            .map(|t| t.width() as u64 * t.height() as u64 * 4)
            .sum()
    }

    /// The scratch targets' size, if they exist.
    fn scratch_size(&self) -> Option<(u32, u32)> {
        self.scratch.as_ref().map(|(t, _)| (t[0].width(), t[0].height()))
    }

    /// Draw text through a painter of `fonts`
    /// (`fulgurite_shell::fonts::Fonts::painter`). With `None`, runs fall
    /// back to a filled block per character at the advance `BlockMetrics`
    /// assumes — the same stand-in the software canvas uses, so what is
    /// drawn still matches what was measured.
    ///
    /// **`None` is a value** (M92/T92.16, R-g-close-17): it took a stack,
    /// so a renderer that had been given a face could not be put back on
    /// the stand-in.
    pub fn set_font(&mut self, fonts: Option<&dyn Fonts>) {
        self.set_painter(fonts.map(|f| f.painter()));
    }

    /// [`Gpu::set_font`], for a painter that comes from no fonts object.
    pub fn set_painter(&mut self, paint: Option<Box<dyn TextPaint + Send + Sync>>) {
        self.paint_generation = paint.as_ref().map_or(0, |p| p.generation());
        self.paint = paint;
        // Glyph keys are per painter, and nothing in the atlas is valid
        // for a painter it was not asked of. The layout scratch (and its
        // cap-shift table, M91/T91.29, R-shell-text-5) is the old
        // painter's and goes with it, and so do its placed runs.
        self.glyph_atlas.reset();
        self.runs.clear();
    }

    /// Where `Cmd::Image` is resolved to pixels.
    pub fn set_images(&mut self, images: Box<dyn ImageSource>) {
        self.images = Some(images);
        self.reset_images();
    }

    /// Give the image source back, so a window that drops this renderer
    /// on suspend can hand it to the next one (M47/T47.7).
    pub fn take_images(&mut self) -> Option<Box<dyn ImageSource>> {
        self.reset_images();
        self.images.take()
    }

    /// **Forget every cached image pixel** — M84/T84.6 (second review
    /// A14): the image atlas is emptied and no slot is known to hold any
    /// frame, so the next draw asks the stores again.
    ///
    /// The window calls it (through `Backend::invalidate_images`) on a
    /// successful hot swap and on an M36 retry. This renderer lives on the
    /// loader's side across a swap, and the swapped-in build boots a fresh
    /// application store that can answer an unchanged `(id, frame)` with
    /// new pixels; the atlas would hit and keep the old build's, since it
    /// asks a store only when a command's frame moves
    /// (`fulgurite::ImageSource::image`'s contract).
    pub fn invalidate_images(&mut self) {
        self.reset_images();
    }

    /// **Lay every image whole, as before M100/T100.26** (`false`), or cut
    /// a long one into tiles ([`image_tiling`], the default). A test's
    /// switch: `tests/image_frames.rs` draws one image both ways and holds
    /// the cut to drawing what the whole image draws, texel for texel. The
    /// image atlas is emptied, since a slot's key names its tile.
    #[doc(hidden)]
    pub fn set_cut_images(&mut self, on: bool) {
        self.cut_images = on;
        self.reset_images();
    }

    /// **Give back an atlas larger than the screen needs** — every atlas,
    /// judged by one rule on the last draw (M100/T100.25, R-o-gpu-4):
    /// **only a draw that covered the whole surface is evidence** (`whole`),
    /// since a partial draw touches what its regions show and leaves the
    /// rest of the screen holding what it drew. The image atlas
    /// ([`IMAGE_QUIET`], M95/T95.27, R-i-close-18) tallies that draw's
    /// largest image (`side`) against its edge; the glyph and path atlases
    /// ([`MASK_QUIET`], M98/T98.26, R-m-gpu-2) the texels it used. After
    /// the quiet run each is remade at the edge the largest of those draws
    /// needs. An atlas at its floor has nothing to give and costs no walk.
    /// Until T100.25 the image atlas was judged on every draw, so a caret
    /// blinking beside a large photo shrank the atlas after 120 blinks and
    /// regrew and re-uploaded it on the next draw that reached the photo:
    /// one 9.2 MB upload a round (`tests/atlas_shrink.rs`).
    fn settle_atlases(&mut self, whole: bool, side: u32) {
        if !whole {
            return;
        }
        let edge = self.image_atlas.size();
        if edge <= IMAGE_ATLAS || image_edge(side, self.max_atlas) >= edge {
            self.image_quiet = (0, 0);
        } else {
            let (n, widest) = self.image_quiet;
            self.image_quiet = (n + 1, widest.max(side));
            if self.image_quiet.0 >= IMAGE_QUIET {
                let to = image_edge(self.image_quiet.1, self.max_atlas);
                self.image_quiet = (0, 0);
                self.make_image_atlas(to);
                self.atlas_stats.image_shrinks += 1;
            }
        }
        let (start, max) = (self.glyph_start, self.max_atlas);
        if let Some(to) = quiet_edge(&self.glyph_atlas, start, max, &mut self.glyph_quiet) {
            self.make_glyph_atlas(to);
            self.atlas_stats.glyph_shrinks += 1;
        }
        let floor = GLYPH_ATLAS.min(max);
        if let Some(to) = quiet_edge(&self.path_atlas, floor, max, &mut self.path_quiet) {
            self.make_path_atlas(to);
            self.atlas_stats.path_shrinks += 1;
        }
    }

    /// Empty the image atlas and forget which frame any slot held: a slot
    /// that no longer exists cannot be rewritten in place.
    fn reset_images(&mut self) {
        self.image_atlas.reset();
        self.image_frames.clear();
        self.image_drawn.clear();
        self.image_used.clear();
        self.image_gave_up = false;
    }

    /// Match the target and the swapchain to a new window size.
    ///
    /// The target's contents do not survive, which is correct: every
    /// laid-out position changed, so `Host::resize` has already reset
    /// retention and the next frame is a full redraw anyway.
    ///
    /// **Clamped to the device's texture limit** (M91/T91.67, R-wgpu-8),
    /// each side to `max_texture_dimension_2d`, with one line on stderr:
    /// wgpu panicked past it. What lies beyond the limit is not drawn, and
    /// [`Gpu::size`] answers the clamped size. A window that large on an
    /// adapter limited to 8,192 or 16,384 px is a window spanning several
    /// monitors; a new renderer that large is refused instead
    /// ([`Gpu::headless`], [`Gpu::for_window`]).
    pub fn resize(&mut self, width: u32, height: u32) {
        // Nothing can be made on a lost device (M92/T92.80).
        if self.ctx.is_lost() {
            return;
        }
        let limit = self.device.limits().max_texture_dimension_2d;
        let past = width > limit || height > limit;
        let (width, height) = (width.clamp(1, limit), height.clamp(1, limit));
        if self.size == (width, height) {
            return;
        }
        // The pending frame goes to the target it was recorded against.
        self.flush();
        if past {
            eprintln!(
                "fulgurite: the GPU target is clamped to {width}x{height}, the device's texture limit of {limit}"
            );
        }
        self.size = (width, height);
        let (t, v) = make_target(&self.device, width, height);
        self.target = t;
        self.target_view = v;
        self.blit_bind =
            make_blit_bind(&self.device, &self.blit_layout, &self.target_view, &self.sampler);
        // Group 1 names the target and both scratch views, so it is made
        // again. **The scratch is dropped** (M102/T102.7): it is the
        // largest capture's size, a capture is clamped to the target, and
        // the next frame with glass makes one for the captures it draws. A
        // window with no glass never had one (M51/T51.5).
        self.scratch = None;
        self.rebuild_src_binds();
        if let Some(s) = &self.surface {
            self.config.width = width;
            self.config.height = height;
            s.configure(&self.device, &self.config);
        }
    }

    /// Fill the whole target with `c` — [`software::Canvas::clear`]'s
    /// counterpart, for a caller that wants a known ground before
    /// rendering.
    ///
    /// [`software::Canvas::clear`]: fulgurite_shell::software::Canvas::clear
    pub fn clear(&mut self, c: Color) {
        let (w, h) = self.size;
        self.draw(&DisplayList::new(), None, Some((c, [0.0, 0.0, w as f32, h as f32])));
    }

    /// Draw `list` into the target.
    ///
    /// `damage` limits every command to a region, exactly as
    /// `Canvas::render_within` does, and a `None` damage is the whole
    /// surface; `page` clears its own rect, inside the damage, first.
    /// Both in one call because both are one render pass — the clear is
    /// an opaque quad at the head of the instance stream, not a separate
    /// submission.
    ///
    /// **The damage is never the page's rect** (M98/T98.35, R-m-gpu-5,
    /// Q10 (a)): this computed `damage.or(page_rect)`, so a `None` damage
    /// with a small page clipped the whole list to the page, and a page
    /// smaller than the damage cleared all of the damage
    /// (`tests/parity.rs`).
    pub fn draw(&mut self, list: &DisplayList, damage: Option<Rect>, page: Option<(Color, Rect)>) {
        let (w, h) = self.size();
        let one = [damage.unwrap_or([0.0, 0.0, w as f32, h as f32])];
        let mut fr = std::mem::take(&mut self.frame);
        self.draw_regions_into(&mut fr, list, &one, page.map(|(c, r)| (c, Some(r))), None, None);
        self.frame = fr;
    }

    /// Draw, clipped to **each** damage region (M26/T26.12).
    ///
    /// `Prefer::Auto` picks the GPU first and this used to take one
    /// rect: the shell handed over `Damage::clip_to`, the **bounding
    /// box** of M18's region set. Two small changes at opposite corners
    /// of a window bound to the whole window, which is the merging cost
    /// M18 removed on the software path and re-introduced here.
    ///
    /// **No scissor is needed**, and that is a property of this
    /// backend: a quad carries its own `clip` in its vertex data, so a
    /// region is expressed by building the frame's quads once per
    /// region with that region's clip — **except a user shader's pass,
    /// which draws a full-target triangle and is bounded by its scissor
    /// alone** (M83/T83.5, `custom.rs`): rect ∩ open clips ∩ this region,
    /// in whole pixels, one pass per bracket per region. Regions are **disjoint by
    /// construction** — `retain::Regions` merges overlapping ones as
    /// they are added, and checks a merged one against every region again
    /// (M91/T91.62; until then a merge could grow over a region already
    /// passed, R-wgpu-3) — so nothing is drawn twice, a translucent
    /// command cannot be blended into the same pixel from two regions,
    /// and a glass panel's source lies in one region only.
    ///
    /// The page clear follows the same rule: one opaque quad per
    /// region, at the head of that region's instances, exactly as the
    /// single-rect form put one at the head of the frame.
    ///
    /// **Allocation-free in this crate once warm** (M51/T51.4): the
    /// instance lists and the shaping scratch are [`Gpu`]'s, taken for the
    /// frame and put back, and runs are placed through the painter into
    /// that scratch and kept across frames (`runs.rs`, M92/T92.82). What is left is wgpu's own
    /// encoding, which `tests/alloc.rs` subtracts as the empty frame's
    /// floor.
    pub fn draw_regions(&mut self, list: &DisplayList, regions: &[Rect], page: Option<Color>) {
        self.draw_regions_from(list, regions, page, None);
    }

    /// [`Gpu::draw_regions`], resolving each image through `app` — the
    /// frame's store (`FrameSource::images`, the application's) — before
    /// the window's ([`Gpu::set_images`]) — M84/T84.6
    /// (`fulgurite_shell::image::ImageChain`). What the window's GPU
    /// backend calls with the session's store on every present. A slot is
    /// keyed on which store answered as well as the id, so one id in both
    /// stores holds two slots and a fall-through never hits the other's.
    pub fn draw_regions_from(
        &mut self,
        list: &DisplayList,
        regions: &[Rect],
        page: Option<Color>,
        app: Option<&dyn ImageSource>,
    ) {
        if regions.is_empty() {
            return;
        }
        let mut fr = std::mem::take(&mut self.frame);
        self.draw_regions_into(&mut fr, list, regions, page.map(|c| (c, None)), app, None);
        self.frame = fr;
    }

    /// **wgpu's own floor, alone** — for `tests/alloc.rs` (M51/T51.4).
    ///
    /// One page quad over `rect`, submitted straight from the retained
    /// frame scratch: what an empty-list [`Gpu::draw_regions`] does minus
    /// everything this crate adds around the submission. The gate needs it
    /// because an allocation this crate makes on *every* frame lands in
    /// the empty frame too, so "caret minus empty" cannot see it; "empty
    /// minus this" can. Not for applications.
    #[doc(hidden)]
    pub fn submit_floor(&mut self, rect: Rect, page: Color) {
        let mut fr = std::mem::take(&mut self.frame);
        fr.quads.clear();
        fr.grads.clear();
        fr.mats.clear();
        fr.splits.clear();
        #[cfg(feature = "shader")]
        fr.slots.clear();
        let r = snap_out(rect);
        fr.quads.push(Quad {
            rect: r,
            clip: r,
            color: linear(Color(page.0, page.1, page.2, 255)),
            params: [0.0; 4],
            uv: [0.0; 4],
            kind: KIND_ROUNDED,
            tile: [0; 3],
        });
        self.submit(&fr);
        self.frame = fr;
    }

    /// **wgpu's own cost of the last frame, alone** — for `tests/alloc.rs`
    /// (M83/T83.5).
    ///
    /// Submits the retained frame scratch again, exactly as the last
    /// [`Gpu::draw_regions`] left it: the same instances, splits and slots,
    /// the same passes, nothing rebuilt. A frame with custom shaders runs a
    /// render pass per bracket and wgpu allocates per pass, so it cannot sit
    /// at the one-pass floor [`Gpu::submit_floor`] measures; what
    /// `draw_regions` adds around wgpu's submission of the same frame is
    /// "the frame minus this", and must be 0. Not for applications.
    #[doc(hidden)]
    pub fn resubmit(&mut self) {
        let fr = std::mem::take(&mut self.frame);
        self.submit(&fr);
        self.frame = fr;
    }

    /// [`Gpu::draw_regions`], into the frame scratch it lends. A page
    /// with a rect clears that rect inside each region ([`Gpu::draw`]'s
    /// form); with none, the whole region.
    fn draw_regions_into(
        &mut self,
        fr: &mut FrameScratch,
        list: &DisplayList,
        regions: &[Rect],
        page: Option<(Color, Option<Rect>)>,
        app: Option<&dyn ImageSource>,
        mut lent: Option<&mut (dyn TextPaint + Send + Sync)>,
    ) {
        // **A lost device draws nothing** (M92/T92.80): its every object
        // is invalid, and the frame is the next renderer's. Every draw,
        // `Renderer::render_scene` included, comes through here.
        if self.ctx.is_lost() {
            return;
        }
        // The last frame's commands before this one's uploads (`pending`).
        self.flush();
        self.runs.begin_frame();
        // The last draw, if it covered the whole surface, decides whether
        // each atlas is kept at its edge (M100/T100.25): settled before
        // this draw asks for anything; then this draw's own count.
        // take: a `bool` and a `u32` read and reset; neither owns a buffer
        let (whole, side) = (std::mem::take(&mut self.drew_whole), std::mem::take(&mut self.image_side_seen));
        self.settle_atlases(whole, side);
        self.glyph_atlas.begin_draw();
        self.path_atlas.begin_draw();
        let (sw, sh) = self.size;
        self.drew_whole =
            regions.iter().any(|r| r[0] <= 0.0 && r[1] <= 0.0 && r[2] >= sw as f32 && r[3] >= sh as f32);
        // An atlas that fills is reset and the frame is built again from
        // an empty one; a glyph set that does not fit an empty glyph
        // atlas grows it and is built again, once per doubling, up to the
        // device's limit (M51/T51.1). Rebuilding is what keeps the frame
        // correct — the alternative is a frame with glyphs missing, which
        // is a rendering bug rather than a slow frame.
        // Which atlases this frame has emptied: glyph, path, image.
        let mut reset = (false, false, false);
        loop {
            fr.quads.clear();
            fr.grads.clear();
            // **Cleared with the quads, not declared outside the loop.**
            // A retry rebuilds the frame from an empty atlas, and a
            // split names an *instance index*: carrying the first
            // attempt's splits into the second would blur at whatever
            // the rebuilt list happens to have at that position, which
            // on an atlas reset is a different command every time.
            fr.mats.clear();
            fr.splits.clear();
            #[cfg(feature = "shader")]
            fr.slots.clear();
            // Nothing of this build samples an image slot yet (P1).
            self.image_drawn.clear();
            self.image_used.clear();
            // **Once per region.** A quad carries its own clip, so a
            // region is expressed by building the frame's quads again
            // with that region's clip — no scissor, and no second pass.
            // The regions are disjoint (`retain::Regions` merges
            // overlapping ones as they are added), so no pixel is
            // written twice and a translucent command cannot blend into
            // the same pixel from two of them.
            let mut outcome = Ok(());
            for region in regions {
                let r = snap_out(*region);
                let clear = page.and_then(|(c, within)| match within {
                    None => Some((c, r)),
                    Some(p) => {
                        let p = snap_out(p);
                        let q = [r[0].max(p[0]), r[1].max(p[1]), r[2].min(p[2]), r[3].min(p[3])];
                        (q[2] > q[0] && q[3] > q[1]).then_some((c, q))
                    }
                });
                if let Some((c, cr)) = clear {
                    // One clear per region, at the head of that
                    // region's instances — opaque, like
                    // `Canvas::clear_within`: a page colour with alpha
                    // is a page colour that lets the last frame through.
                    fr.quads.push(Quad {
                        rect: cr,
                        clip: cr,
                        color: linear(Color(c.0, c.1, c.2, 255)),
                        params: [0.0; 4],
                        uv: [0.0; 4],
                        kind: KIND_ROUNDED,
                        tile: [0; 3],
                    });
                }
                // **Every region is built, overflow or not** (M91/T91.61,
                // R-wgpu-2). A give-up submits this build, and a region
                // left out of it was neither cleared nor drawn while its
                // damage was consumed, so the window kept its stale
                // pixels. The regions' overflows are ranked as each
                // region's are inside `collect` ([`Overflow::keep`]): what
                // growing an atlas answers outranks what it does not.
                let text = fulgurite::display::lend_text(lent.as_deref_mut());
                if let Err(o) = self.collect(list, Some(r), fr, app, text) {
                    Overflow::keep(&mut outcome, o);
                }
            }
            let overflow = match outcome {
                Ok(()) => {
                    self.image_gave_up = false;
                    self.submit(fr);
                    return;
                }
                Err(o) => o,
            };
            // One image larger than the image atlas: no reset can help,
            // and growing to hold it always can (`image_slot` refused it
            // already if the device cannot hold it). M91/T91.66.
            if let Overflow::ImageSide(side) = overflow {
                self.make_image_atlas(image_edge(side, self.max_atlas));
                self.atlas_stats.growths += 1;
                continue;
            }
            // **A set that already gave up, and that this build sampled
            // every resident slot of** (M91/T91.61, R-wgpu-9): a reset
            // could free nothing this frame does not need, so it would
            // re-upload every image only to overflow again, every frame.
            // Give up at once. A changed set leaves a slot unsampled, and
            // a size change orphans space and clears the flag, so either
            // still gets its reset.
            let futile = overflow == Overflow::Image
                && self.image_gave_up
                && self.image_atlas.len() == self.image_used.len();
            // **Only the atlas that overflowed is emptied** (M92/T92.82,
            // R-g-gpu-4), once per frame: it may be full only of what
            // earlier frames needed. Every atlas was reset on any overflow
            // until T92.82, so a path that moved every frame re-sent every
            // glyph and every image each time it filled the atlas it
            // shared with the glyphs.
            match overflow {
                Overflow::Glyph if !reset.0 => {
                    reset.0 = true;
                    self.atlas_stats.resets += 1;
                    self.glyph_atlas.reset();
                    continue;
                }
                Overflow::Path if !reset.1 => {
                    reset.1 = true;
                    self.atlas_stats.path_resets += 1;
                    self.path_atlas.reset();
                    continue;
                }
                Overflow::Image if !reset.2 && !futile => {
                    reset.2 = true;
                    self.atlas_stats.resets += 1;
                    self.reset_images();
                    continue;
                }
                _ => {}
            }
            if overflow == Overflow::Glyph && self.grow_glyph_atlas() {
                continue;
            }
            if overflow == Overflow::Path && self.grow_path_atlas() {
                continue;
            }
            // Past the device's limit, or an image set larger than the
            // image atlas. Draw what fits rather than nothing — a frame
            // missing its last glyphs is worse than one that is whole,
            // and far better than a black window — and say so.
            self.atlas_stats.give_ups += 1;
            self.image_gave_up = overflow == Overflow::Image;
            if self.atlas_stats.give_ups == 1 {
                // The limit each atlas has: the glyph atlas grows to the
                // device's, and the image atlas to its largest image's
                // (M91/T91.61, R-wgpu-9: the image line named the
                // device's; M91/T91.66: the image atlas grows).
                if overflow == Overflow::Glyph {
                    eprintln!(
                        "fulgurite: a frame did not fit the glyph atlas at {}² texels (the device's \
                         limit is {}); drawn with what fitted. Counted in Gpu::atlas_stats.",
                        self.glyph_atlas.size(),
                        self.max_atlas,
                    );
                } else if overflow == Overflow::Path {
                    eprintln!(
                        "fulgurite: a frame's path masks did not fit the path atlas at {}² texels (the \
                         device's limit is {}); drawn with what fitted. Counted in Gpu::atlas_stats.",
                        self.path_atlas.size(),
                        self.max_atlas,
                    );
                } else {
                    eprintln!(
                        "fulgurite: a frame's images did not fit the image atlas together, at {}² \
                         texels; drawn with what fitted. Counted in Gpu::atlas_stats.",
                        self.image_atlas.size(),
                    );
                }
            }
            self.submit(fr);
            return;
        }
    }

    /// Double the glyph atlas, empty, and say whether it could be: `false`
    /// at the device's `max_texture_dimension_2d`. The texture is
    /// replaced, so the bind group is rebuilt before the next draw.
    fn grow_glyph_atlas(&mut self) -> bool {
        let next = self.glyph_atlas.size().saturating_mul(2);
        if next > self.max_atlas {
            return false;
        }
        self.make_glyph_atlas(next);
        self.atlas_stats.growths += 1;
        true
    }

    /// A new, empty glyph atlas of edge `edge`: the texture is replaced and
    /// the bind group rebuilt before the next draw.
    fn make_glyph_atlas(&mut self, edge: u32) {
        self.glyph_tex = make_atlas_texture(&self.device, edge, wgpu::TextureFormat::R8Unorm);
        self.glyph_atlas = Atlas::new(edge, self.max_atlas);
        self.atlas_stats.glyph_size = edge;
        self.bind_dirty = true;
    }

    /// Double the path atlas, empty, as [`Gpu::grow_glyph_atlas`] does the
    /// glyph atlas (M92/T92.82): a frame whose path tiles do not fit an
    /// empty one.
    fn grow_path_atlas(&mut self) -> bool {
        let next = self.path_atlas.size().saturating_mul(2);
        if next > self.max_atlas {
            return false;
        }
        self.make_path_atlas(next);
        self.atlas_stats.growths += 1;
        true
    }

    /// A new, empty path atlas of edge `edge` (M92/T92.82): the texture is
    /// replaced and the bind group rebuilt before the next draw.
    fn make_path_atlas(&mut self, edge: u32) {
        self.path_tex = make_atlas_texture(&self.device, edge, wgpu::TextureFormat::R8Unorm);
        self.path_atlas = Atlas::new(edge, self.max_atlas);
        self.atlas_stats.path_size = edge;
        self.bind_dirty = true;
    }

    /// A new, empty image atlas of edge `edge`: the texture is replaced,
    /// every slot forgotten, and the bind group rebuilt before the next
    /// draw (M91/T91.66).
    fn make_image_atlas(&mut self, edge: u32) {
        self.image_tex = make_atlas_texture(&self.device, edge, wgpu::TextureFormat::Rgba8Unorm);
        self.reset_images();
        self.image_atlas = Atlas::new(edge, self.max_atlas);
        self.atlas_stats.image_size = edge;
        self.atlas_stats.image_texture_bytes = edge as u64 * edge as u64 * 4;
        self.bind_dirty = true;
    }

    /// Walk the list into instances, in paint order.
    ///
    /// The structure is `software::Canvas::render_impl`'s, arm for arm,
    /// including the clip-stack rule that the damage scope is never
    /// popped. Where they differ is only that this one emits a quad
    /// where that one writes pixels.
    fn collect(
        &mut self,
        list: &DisplayList,
        damage: Option<Rect>,
        fr: &mut FrameScratch,
        app: Option<&dyn ImageSource>,
        lent: Option<&mut (dyn TextPaint + Send + Sync)>,
    ) -> Result<(), Overflow> {
        let FrameScratch {
            quads: out,
            grads,
            mats,
            splits,
            clip,
            placed,
            path,
            #[cfg(feature = "shader")]
            slots,
        } = fr;
        // Taken for the pass and put back at the end, like the software
        // canvas does: the source is a field and the atlas needs
        // `&mut self`.
        let images = self.images.take();
        // The painter leaves `self` for the pass too: placing needs it
        // `&mut` while the atlas needs `&mut self`. A painter whose
        // generation moved has changed what its keys mean, so the atlas
        // filled under the old one is dropped first. A painter the scene
        // lends (`Scene::text`, M92/T92.46) is drawn through in place of
        // the renderer's own, under the same rule.
        let mut own = self.paint.take();
        let mut paint: Option<&mut (dyn TextPaint + Send + Sync)> = match lent {
            Some(l) => Some(l),
            None => fulgurite::display::lend_text(own.as_deref_mut()),
        };
        if let Some(p) = paint.as_deref() {
            if p.generation() != self.paint_generation {
                self.paint_generation = p.generation();
                self.glyph_atlas.reset();
                self.runs.clear();
            }
        }
        clip.clear();
        if let Some(d) = damage {
            clip.push(d);
        }
        let mut result = Ok(());
        // Depth inside a bracket a custom shader drew (M83/T83.5): its
        // fallback, and any bracket nested in it, is skipped to the
        // matching end.
        #[cfg(feature = "shader")]
        let mut skip = 0u32;

        for c in &list.cmds {
            #[cfg(feature = "shader")]
            if skip > 0 {
                match c {
                    Cmd::Shader { .. } => skip += 1,
                    Cmd::ShaderEnd => skip -= 1,
                    _ => {}
                }
                continue;
            }
            // **A non-finite value draws nothing** (M98/T98.33, R-m-gpu-4,
            // Q11), the canvas's and `Band`'s rule: a raw or decoded list
            // is not trusted to have come through the builders. A clip is
            // never refused; it is opened empty (`finite_clip`).
            if c.refused() {
                continue;
            }
            match c {
                Cmd::Rect { rect, color } => {
                    if let Some(r) = clipped(*rect, clip) {
                        out.push(shape(fulgurite::raster::near(*rect, r, 0.0), r, *color, 0.0, KIND_ROUNDED));
                    }
                }
                Cmd::RoundedRect { rect, color, radius } => {
                    if let Some(r) = clipped(*rect, clip) {
                        // The radius is clamped the way the software
                        // canvas clamps it, so a radius larger than the
                        // box gives a stadium on both backends rather
                        // than a different artefact on each.
                        let rad = radius.min((rect[2] - rect[0]) / 2.0).min((rect[3] - rect[1]) / 2.0);
                        out.push(shape(fulgurite::raster::near(*rect, r, rad.max(0.0)), r, *color, rad, KIND_ROUNDED));
                    }
                }
                Cmd::StrokedRect { rect, color, radius, width } => {
                    // **The canvas's guard, mirrored** (M91/T91.68,
                    // R-wgpu-10): `stroke_rounded_within` draws nothing for
                    // a non-finite or non-positive width or a non-finite
                    // radius. Without it `f32::min` below returns its
                    // operand that is a number, so a NaN width became half
                    // the box and the border filled it.
                    if !width.is_finite() || *width <= 0.0 || !radius.is_finite() {
                        continue;
                    }
                    if let Some(r) = clipped(*rect, clip) {
                        let half_w = (rect[2] - rect[0]) / 2.0;
                        let half_h = (rect[3] - rect[1]) / 2.0;
                        // Clamped exactly as the software canvas clamps
                        // it, so an over-wide border is a filled box on
                        // both backends rather than a different artefact
                        // on each (`just gpu-parity`).
                        let bw = width.min(half_w).min(half_h);
                        let rad = radius.min(half_w).min(half_h).max(0.0);
                        let mut q = shape(fulgurite::raster::near(*rect, r, rad + bw), r, *color, rad, KIND_STROKE);
                        q.params[1] = bw;
                        out.push(q);
                    }
                }
                Cmd::Glass { rect, radius, material } => {
                    // **The real filter, since M22/T22.6.** Until then
                    // this drew a flat rounded rect, because a texture
                    // copy cannot happen inside a render pass
                    // (`docs/plan-glass.md` §1.3). It still cannot: the
                    // frame is split instead, and the six blur
                    // instances below run in their own passes between
                    // the backdrop and the panel.
                    let Some(r) = clipped(*rect, clip) else { continue };
                    let m = *material;
                    let prim = fulgurite::display::glass_primary(*rect, &m);
                    let rad = radius
                        .min((prim[2] - prim[0]) / 2.0)
                        .min((prim[3] - prim[1]) / 2.0);
                    // The capture, from the **shared** expression the
                    // damage recorder and the software canvas both use.
                    let src = fulgurite::display::glass_source(*rect, &m);
                    let (sw, sh) = (self.size.0 as f32, self.size.1 as f32);
                    let src = [
                        src[0].floor().max(0.0),
                        src[1].floor().max(0.0),
                        src[2].ceil().min(sw),
                        src[3].ceil().min(sh),
                    ];
                    if src[2] <= src[0] || src[3] <= src[1] {
                        continue;
                    }

                    // The blur. The CPU downsamples by `k` and blurs the
                    // small image; this blurs at full resolution with
                    // `software::full_res_windows`, the windows whose
                    // total variance is the canvas's whole pipeline's
                    // (M91/T91.65, R-wgpu-6). At `k == 1`, the liquid
                    // preset's, they are `software::box_windows`, the
                    // same arithmetic. Until T91.65 they were the canvas's
                    // windows scaled by `k`, which is narrower: 0.86 of
                    // the canvas's sigma at `Material::FROSTED`.
                    let mut blur = [0u32; 6];
                    if m.blur > 0.0 {
                        // Kept per blur value (M98/T98.27): the search
                        // answers from the blur alone.
                        let win = self.glass_windows(m.blur);
                        // **Bounded by the capture** (M100/T100.22,
                        // R-o-gpu-1): a tap farther than the capture's
                        // extent less one from a pixel inside it is
                        // outside it, and the shader skips it, so each
                        // window is clamped there and no pixel moves.
                        // Until T100.22 a pass ran the blur's whole window
                        // per pixel, every tap past the capture skipped.
                        let reach = [(src[2] - src[0]) as usize - 1, (src[3] - src[1]) as usize - 1];
                        for (i, slot) in blur.iter_mut().enumerate() {
                            let (l, rgt) = win[i / 2];
                            let (l, rgt) = (l.min(reach[i % 2]), rgt.min(reach[i % 2]));
                            let dir = if i % 2 == 0 { [1.0, 0.0] } else { [0.0, 1.0] };
                            *slot = out.len() as u32;
                            out.push(Quad {
                                rect: src,
                                clip: src,
                                // Pass 0 reads the target; the rest read
                                // the scratch (`shader.wgsl`'s `tap`,
                                // M102/T102.7).
                                color: [(i > 0) as u32 as f32, 0.0, 0.0, 0.0],
                                params: [
                                    dir[0],
                                    dir[1],
                                    l as f32,
                                    rgt as f32,
                                ],
                                uv: src,
                                kind: KIND_BLUR,
                                tile: [0; 3],
                            });
                        }
                    } else {
                        // No blur: one zero-width pass still has to run,
                        // or the panel would sample a scratch nothing
                        // wrote this frame.
                        for (i, slot) in blur.iter_mut().enumerate() {
                            *slot = out.len() as u32;
                            out.push(Quad {
                                rect: src,
                                clip: src,
                                color: [(i > 0) as u32 as f32, 0.0, 0.0, 0.0],
                                params: [
                                    if i % 2 == 0 { 1.0 } else { 0.0 },
                                    if i % 2 == 0 { 0.0 } else { 1.0 },
                                    0.0,
                                    0.0,
                                ],
                                uv: src,
                                kind: KIND_BLUR,
                                tile: [0; 3],
                            });
                        }
                    }

                    let (odx, ody) = fulgurite::display::morph_offset(&m);
                    let morphing = fulgurite::display::morphing(&m);
                    let t = m.tint;
                    let t2 = m.tint_over_light;
                    let rim = m.rim.max(0.0);
                    mats.push(Mat {
                        tint: linear(t),
                        tint2: linear(t2),
                        prim,
                        p0: [rim, m.refraction, m.specular, m.shadow as f32 / 255.0],
                        p1: [
                            m.light.cos() * LIGHT_XY,
                            m.light.sin() * LIGHT_XY,
                            LIGHT_Z,
                            m.saturation as f32
                                / fulgurite::display::Material::NEUTRAL_SATURATION as f32,
                        ],
                        p2: [m.dispersion as f32 / 255.0, m.adapt as f32 / 255.0, odx, ody],
                        p3: [(rim * 3.0).max(4.0), morphing as u32 as f32, rad, 0.0],
                    });
                    let glass = out.len() as u32;
                    // **The adaptive tint's inputs for the vertex stage**
                    // (M92/T92.82, R-g-gpu-9): the primary rect in `color`,
                    // which glass does not otherwise read, and `adapt` in
                    // `params.y`, so `vs` takes the panel's mean once.
                    let adapt = m.adapt as f32 / 255.0;
                    out.push(Quad {
                        rect: *rect,
                        clip: r,
                        color: if adapt > 0.0 { prim } else { [0.0; 4] },
                        params: [rad, adapt, 0.0, (mats.len() - 1) as f32],
                        uv: src,
                        kind: KIND_GLASS,
                        tile: [0; 3],
                    });
                    splits.push(Split::Glass { glass, blur });
                }
                Cmd::Shadow { rect, color, radius, spread, offset } => {
                    let reach =
                        [rect[0] - spread, rect[1] - spread, rect[2] + spread, rect[3] + spread];
                    if let Some(r) = clipped(reach, clip) {
                        // Not `f32::clamp`: an inverted `rect` (x0 > x1,
                        // from a raw `cmds` list or `wire::decode`) makes
                        // the bound negative and `clamp` panics on
                        // `min > max` -- the software canvas's rule
                        // (M91/T91.6, R-shell-raster-4).
                        let rad =
                            radius.min((rect[2] - rect[0]).min(rect[3] - rect[1]) / 2.0).max(0.0);
                        // Edges near the pixels tested (R-m-close-7).
                        let s = fulgurite::raster::near(*rect, r, rad + spread.max(0.0));
                        out.push(Quad {
                            rect: [s[0] - spread, s[1] - spread, s[2] + spread, s[3] + spread],
                            clip: r,
                            color: linear(*color),
                            // The offset from the caster (M102/T102.9): the
                            // shader skips only what is deep in both boxes.
                            // A non-finite one is no caster, as the canvas's.
                            params: if offset.x.is_finite() && offset.y.is_finite() {
                                [rad, *spread, offset.x, offset.y]
                            } else {
                                [rad, *spread, 0.0, 0.0]
                            },
                            uv: s,
                            kind: KIND_SHADOW,
                            tile: [0; 3],
                        });
                    }
                }
                Cmd::Line { a, b, width, color } => {
                    // **`DisplayList::line`'s rule, for a raw list too**
                    // (M91/T91.68, R-wgpu-14): a width that is not
                    // positive -- NaN, zero, negative -- draws nothing.
                    // The `max(0.5)` below made it a hairline.
                    if width.is_nan() || *width <= 0.0 {
                        continue;
                    }
                    let hw = fulgurite::raster::line_half_width(*width);
                    let bounds = fulgurite::raster::line_box(*a, *b, *width);
                    if let Some(r) = clipped(bounds, clip) {
                        out.push(Quad {
                            rect: bounds,
                            clip: r,
                            color: linear(*color),
                            params: [0.0, hw, 0.0, 0.0],
                            uv: [a.x, a.y, b.x, b.y],
                            kind: KIND_LINE,
                            tile: [0; 3],
                        });
                    }
                }
                Cmd::Gradient { rect, stops, kind, geom, corner } => {
                    let Some(r) = clipped(*rect, clip) else { continue };
                    // The axis comes from `GradAxis`, the software
                    // canvas's own formula, resolved once here -- the
                    // shader gets the answer rather than the
                    // trigonometry: `(ux, uy, span, 0)` for linear,
                    // `(cx, cy, radius, 1)` for radial (M82/T82.2).
                    let uv = fulgurite::display::GradAxis::new(*rect, *kind, *geom).uv();
                    // The corner in `params.x`, which this kind left
                    // unused, clamped as `fill_gradient` clamps it.
                    let rad = corner.min((rect[2] - rect[0]) / 2.0).min((rect[3] - rect[1]) / 2.0).max(0.0);
                    let idx = grads.len() as f32;
                    grads.push(grad_of(*stops));
                    out.push(Quad {
                        rect: *rect,
                        clip: r,
                        color: [0.0; 4],
                        params: [rad, 0.0, 0.0, idx],
                        uv,
                        kind: KIND_GRADIENT,
                        tile: [0; 3],
                    });
                }
                Cmd::Text { rect, text, size, weight, line_height, look, color } => {
                    // Cull the run before shaping it — the check that
                    // took a 3000-row frame from 7.3 ms to 0.16 ms on
                    // the software path (`docs/results-competitive.md`).
                    // On the bare rect: the run is drawn clipped to it
                    // (below, M91/R-close-2), so a rect that misses the
                    // clip draws nothing. It was padded by one em while a
                    // glyph's overhang was drawn outside the rect.
                    if clipped(*rect, clip).is_none() {
                        continue;
                    }
                    let s = list.str_of(*text);
                    // **A run paints inside its own rect** (M91, R-close-2,
                    // D11), as the software canvas does: a label given less
                    // height than its text drew its later lines below its
                    // box, where `Recording` damages nothing, so changing
                    // the text left them on screen. The rect is a clip
                    // scope for the run's glyphs and nothing else.
                    clip.push(*rect);
                    match paint.as_deref_mut() {
                        Some(f) => {
                            if self
                                .glyphs(f, rect, s, *size, *weight, *line_height, *look, *color, clip, placed, out)
                                .is_err()
                            {
                                Overflow::keep(&mut result, Overflow::Glyph);
                            }
                        }
                        None => blocks(rect, s, *size, *color, clip, out),
                    }
                    clip.pop();
                }
                Cmd::Image { rect, id, tint, frame } => {
                    let Some(r) = clipped(*rect, clip) else { continue };
                    // The frame's store first, then the window's
                    // (M84/T84.6); the slot is keyed on which answered.
                    let chain = ImageChain { app, window: images.as_deref() };
                    let Some((origin, px)) = chain.resolve(*id, *frame) else { continue };
                    // A missing asset draws nothing rather than taking the
                    // frame down; an overflow is ranked, not last-wins
                    // (M94/T94.10, R-h-gpu-1): a set that does not fit
                    // must not erase an earlier image wider than the
                    // atlas, or an earlier path overflow.
                    if let Err(o) = self.image_slot(ImageKey { origin, id: *id }, *frame, px, (*rect, r, *tint), out) {
                        Overflow::keep(&mut result, o);
                    }
                }
                // **Masks in the path atlas** (M82/T82.6; the glyph
                // atlas's until M92/T92.82): each non-transparent paint is
                // its own mask, rasterised on a miss by the software
                // canvas's `rasterize_path` and drawn as `KIND_PATH` tiles
                // ([`MaskKey`]). The paints are skipped exactly as
                // `Canvas::path_within` skips them.
                Cmd::Path { rect, els, fill, stroke, width } => {
                    let Some(area) = clipped(*rect, clip) else { continue };
                    // A range outside the store draws nothing, as on the
                    // software canvas.
                    let (at, n) = (els.0 as usize, els.1 as usize);
                    let Some(els) = list.paths.get(at..at + n) else { continue };
                    use fulgurite_shell::software::PathCoverage;
                    for (paint, cover) in [(*fill, PathCoverage::Fill), (*stroke, PathCoverage::Stroke(*width))] {
                        if paint.3 == 0 || matches!(cover, PathCoverage::Stroke(v) if v.is_nan() || v <= 0.0) {
                            continue;
                        }
                        if let Err(o) = self.path_mask(els, *rect, area, paint, cover, path, out) {
                            Overflow::keep(&mut result, o);
                        }
                    }
                }
                Cmd::PushClip { rect } => clip.push(fulgurite::raster::finite_clip(*rect)),
                Cmd::PopClip => {
                    // Never pop the damage scope; an unbalanced list
                    // must not let a later command escape the region.
                    if clip.len() > damage.is_some() as usize {
                        clip.pop();
                    }
                }
                // **A shader bracket** (M83/T83.3, T83.5): with this crate's
                // `shader`, a shader the table compiled, handed uniforms of
                // its own size, is a pass split (`custom.rs`) and its
                // fallback is skipped to the matching end. Anything else --
                // no `shader` feature, an unknown id, a refused shader, a
                // uniform-length mismatch -- draws the fallback clipped to
                // the rect, as the software canvas does.
                #[cfg(fulgurite_shader)]
                Cmd::Shader { rect, id, uniforms } => {
                    // A non-finite rect runs no shader: its fallback, in an
                    // empty clip, draws nothing (M98/T98.33).
                    #[cfg(feature = "shader")]
                    if rect.iter().all(|v| v.is_finite())
                        && self.shader_split(list, *rect, *id, *uniforms, clip, out.len() as u32, splits, slots)
                    {
                        skip = 1;
                        continue;
                    }
                    #[cfg(not(feature = "shader"))]
                    let _ = (id, uniforms);
                    clip.push(fulgurite::raster::finite_clip(*rect))
                }
                #[cfg(fulgurite_shader)]
                Cmd::ShaderEnd => {
                    if clip.len() > damage.is_some() as usize {
                        clip.pop();
                    }
                }
            }
        }

        self.images = images;
        self.paint = own;
        result
    }

    /// One text run's glyphs, atlased and placed.
    #[allow(clippy::too_many_arguments)]
    fn glyphs(
        &mut self,
        paint: &mut (dyn TextPaint + Send + Sync),
        rect: &Rect,
        text: &str,
        size: f32,
        weight: f32,
        line_height: u8,
        look: fulgurite::style::TextLook,
        color: Color,
        clip: &[Rect],
        placed: &mut Vec<fulgurite::text::Placement>,
        out: &mut Vec<Quad>,
    ) -> Result<(), Overflow> {
        // The command's line pitch, so the lines land where the software
        // canvas puts them (M80/T80.1; `tests/parity.rs` sees a drop), and
        // its alignment, so each line moves where the canvas moves it: the
        // placer moves it, for both (M63/T63.3).
        // Placed through the painter (M92/T92.16). Its placements are its
        // own until its next call, so the run is copied into the frame's
        // scratch, which keeps its capacity: the copy `TextPaint::place`
        // names, and no allocation once a run this long has been seen.
        // **Asked only for a run not placed before** (M92/T92.82,
        // R-g-gpu-13): `runs.rs` keeps each run's placements.
        if self.runs.place(paint, text, size, weight, line_height, look, rect[2] - rect[0], placed) {
            self.atlas_stats.runs_placed += 1;
        }
        let col = linear(color);
        for &g in placed.iter() {
            // On whole pixels, like `draw_run`, and through the same shell
            // function (`text::pen_of`, M81/T81.8): a shaped glyph's
            // fraction becomes a phase in its id, a bitmap of its own,
            // rather than a resample of the one the rasteriser decided.
            let pen = fulgurite::text::pen_of(rect[0] + g.x, &g);
            let (gx, gy) = (pen.x, (rect[1] + g.y).round());
            let dst = [gx, gy, gx + pen.w as f32, gy + g.h as f32];
            let Some(r) = clipped(dst, clip) else { continue };
            // **A decoration is a solid rect** (M64/T64.12,
            // `text::DECORATION`): a square-cornered quad in the run's
            // colour, never a glyph the atlas is asked for.
            if g.key.face == fulgurite::text::DECORATION {
                out.push(Quad { rect: dst, clip: r, color: col, params: [0.0; 4], uv: [0.0; 4], kind: KIND_ROUNDED, tile: [0; 3] });
                continue;
            }
            // **A glyph no atlas holds is drawn in tiles** (M100/T100.23,
            // R-o-gpu-2): only those meeting the clip, each its own entry,
            // as a path is. Until T100.23 its insert read as "full", so the
            // atlas grew to the device's limit, reset and gave up on every
            // frame, and the glyph drew nothing where the canvas inks it.
            if self.glyph_atlas.never_fits(pen.w, g.h) {
                let tiles = (pen.key, (pen.w, g.h), dst, r, col);
                if glyph_tiles(&mut self.glyph_atlas, &self.queue, &self.glyph_tex, tiles, None, out)? {
                    continue;
                }
                let mut res = Ok(false);
                let (atlas, queue, tex) = (&mut self.glyph_atlas, &self.queue, &self.glyph_tex);
                paint.coverage(pen.key, &mut |w, h, cov| {
                    res = glyph_tiles(atlas, queue, tex, (pen.key, (w, h), dst, r, col), Some(cov), out);
                });
                if res? {
                    self.atlas_stats.glyph_rasters += 1;
                }
                continue;
            }
            let uv = match self.glyph_atlas.use_slot(&MaskKey::Glyph(pen.key)) {
                Some(slot) => slot.uv(self.glyph_atlas.size()),
                None => {
                    // Asked of the painter once per key; the atlas keeps
                    // what it lends. `None` inside: the atlas is full.
                    // **An empty bitmap draws nothing** (M97/T97.17,
                    // R-k-gpu-1): `TextPaint::coverage` allows `w` or `h`
                    // 0, and the atlas refuses a zero size with the same
                    // `None` as a full one, so it was read as overflow --
                    // the atlas grew to the device's limit, the run was
                    // dropped and the atlas reset every frame. Such a
                    // glyph is not cached (the atlas cannot hold it), so
                    // it is asked again on a later frame, as a key with
                    // no glyph is.
                    let mut got = None;
                    let mut tiled = None;
                    let mut empty = false;
                    paint.coverage(pen.key, &mut |w, h, cov| {
                        if w == 0 || h == 0 {
                            empty = true;
                            return;
                        }
                        let at = self.glyph_atlas.insert(MaskKey::Glyph(pen.key), w, h);
                        if let Insert::Placed(slot) = at {
                            write_texture(&self.queue, &self.glyph_tex, slot, cov, 1);
                        } else if at == Insert::NeverFits {
                            // A bitmap larger than the box it was placed
                            // in: tiled like one the box said was too big.
                            let tiles = (pen.key, (w, h), dst, r, col);
                            tiled = Some(glyph_tiles(&mut self.glyph_atlas, &self.queue, &self.glyph_tex, tiles, Some(cov), out));
                        }
                        got = Some(at);
                    });
                    if empty {
                        continue;
                    }
                    match got {
                        // A key the painter has no glyph for draws nothing.
                        None => continue,
                        Some(Insert::Full) => return Err(Overflow::Glyph),
                        Some(Insert::NeverFits) => {
                            tiled.unwrap_or(Ok(false))?;
                            self.atlas_stats.glyph_rasters += 1;
                            continue;
                        }
                        Some(Insert::Placed(slot)) => {
                            self.atlas_stats.glyph_rasters += 1;
                            slot.uv(self.glyph_atlas.size())
                        }
                    }
                }
            };
            out.push(Quad {
                rect: dst,
                clip: r,
                color: col,
                params: [0.0; 4],
                uv,
                kind: KIND_GLYPH,
                tile: [0; 3],
            });
        }
        Ok(())
    }

    /// One paint of one path, as [`PATH_TILE`] tiles of R8 coverage in
    /// the path atlas — M82/T82.6 ([`MaskKey`]); the glyph atlas held them
    /// until M92/T92.82.
    ///
    /// **The mask is the software canvas's.** Its pixel `(0, 0)` is the
    /// device pixel at the ink box's integer floor, the origin
    /// `Canvas::path_within` gives `rasterize_path` (x from the ink's
    /// left edge, y absolute), and it is rasterised from the same
    /// device-space elements, so a tile's bytes are the bytes the
    /// software canvas blends there. `area` is the ink box already
    /// clipped; only tiles that meet it are looked up, and only a miss
    /// rasterises.
    #[allow(clippy::too_many_arguments)]
    fn path_mask(
        &mut self,
        els: &[fulgurite::display::PathEl],
        ink: Rect,
        area: Rect,
        color: Color,
        cover: fulgurite_shell::software::PathCoverage,
        scratch: &mut fulgurite_shell::software::PathScratch,
        out: &mut Vec<Quad>,
    ) -> Result<(), Overflow> {
        use fulgurite_shell::software::{rasterize_path, PathCoverage};
        let (ix, iy) = (ink[0].floor(), ink[1].floor());
        let w = (ink[2].ceil() - ix).max(0.0) as u32;
        let h = (ink[3].ceil() - iy).max(0.0) as u32;
        if w == 0 || h == 0 || !(ix.is_finite() && iy.is_finite()) {
            return Ok(());
        }
        let hash = mask_hash(els, ix, iy);
        let paint = match cover {
            PathCoverage::Fill => MaskPaint::Fill,
            PathCoverage::Stroke(v) => MaskPaint::Stroke(v.to_bits()),
        };
        let frac = [((ink[0] - ix) * 256.0) as u8, ((ink[1] - iy) * 256.0) as u8];
        let col = linear(color);
        let cell = snap_out(area);
        for ty in 0..h.div_ceil(PATH_TILE) {
            for tx in 0..w.div_ceil(PATH_TILE) {
                let (x0, y0) = (tx * PATH_TILE, ty * PATH_TILE);
                let (tw, th) = (PATH_TILE.min(w - x0), PATH_TILE.min(h - y0));
                let dst = [ix + x0 as f32, iy + y0 as f32, ix + (x0 + tw) as f32, iy + (y0 + th) as f32];
                // The software canvas writes whole pixels from the floor to
                // the ceiling of the clipped ink, so the quad's hard clip is
                // that box, not the fractional one: a pixel the ink's edge
                // only grazes still has coverage to blend.
                let r = [dst[0].max(cell[0]), dst[1].max(cell[1]), dst[2].min(cell[2]), dst[3].min(cell[3])];
                if r[2] <= r[0] || r[3] <= r[1] {
                    continue;
                }
                let key = MaskKey::Path { hash, paint, frac, tile: [tx as u16, ty as u16], size: [tw as u16, th as u16] };
                let uv = match self.path_atlas.use_slot(&key) {
                    Some(slot) => slot.uv(self.path_atlas.size()),
                    None => {
                        // The first path makes the atlas (M92/T92.82).
                        if self.path_atlas.size() == 1 {
                            self.make_path_atlas(GLYPH_ATLAS.min(self.max_atlas));
                        }
                        let slot = match self.path_atlas.insert(key, tw, th) {
                            Insert::Placed(slot) => slot,
                            Insert::Full => return Err(Overflow::Path),
                            // A tile is at most `PATH_TILE` square, and no
                            // device's limit is below it (wgpu's floor is
                            // 2,048): a tile that never fits is one no
                            // device holds, drawn as nothing and counted.
                            Insert::NeverFits => {
                                self.atlas_stats.give_ups += 1;
                                continue;
                            }
                        };
                        let origin = [ix as i32 + x0 as i32, iy as i32 + y0 as i32];
                        let mask = rasterize_path(els, cover, origin, tw as usize, th as usize, scratch);
                        self.atlas_stats.path_masks += 1;
                        write_texture(&self.queue, &self.path_tex, slot, mask, 1);
                        slot.uv(self.path_atlas.size())
                    }
                };
                out.push(Quad { rect: dst, clip: r, color: col, params: [0.0; 4], uv, kind: KIND_PATH, tile: [0; 3] });
            }
        }
        Ok(())
    }

    /// The atlas uv for frame `frame` of an image, uploading it on a miss
    /// — M84/T84.2. The pixels are the store's answer, resolved by the
    /// caller through the frame's [`ImageChain`] (M84/T84.6), which says
    /// which store answered: that is the key's origin. Resolving borrows a
    /// slice and copies nothing, so asking on a hit costs a map lookup.
    ///
    /// An id's own slot ([`ImageSlot::Current`]) holds one frame
    /// (`image_frames`). A command at that frame samples it; at another
    /// frame of the same size the new pixels are written **into the same
    /// slot**, and at another size the image is inserted again. A second
    /// frame of an id this draw has already sampled at a different frame
    /// takes a side slot ([`ImageSlot::Alt`]) instead, so both quads show
    /// their own frame (P1). Side slots, and the space a size change
    /// orphans, go with the next `Overflow::Image` reset; the atlas has no
    /// per-key eviction.
    fn image_slot(
        &mut self,
        id: ImageKey,
        frame: u32,
        (iw, ih, px): (u32, u32, &[u8]),
        (rect, clip, tint): (Rect, Rect, Color),
        out: &mut Vec<Quad>,
    ) -> Result<(), Overflow> {
        if iw == 0 || ih == 0 || px.len() < iw as usize * ih as usize * 4 {
            return Ok(());
        }
        let (tiling, need) = if self.cut_images { (image_tiling(iw, ih), image_need(iw, ih)) } else { (None, iw.max(ih)) };
        // What this draw needs of the atlas's edge (M95/T95.27): the edge
        // that holds the image as it is laid (M100/T100.26).
        self.image_side_seen = self.image_side_seen.max(need);
        let key = match self.image_drawn.get(&id) {
            Some(&f) if f != frame => ImageSlot::Alt(id, frame),
            _ => ImageSlot::Current(id),
        };
        // A side slot is keyed on its frame, so holding it is holding that
        // frame; an own slot holds whichever frame was last written to it.
        let current = matches!(key, ImageSlot::Alt(..)) || self.image_frames.get(&id) == Some(&frame);
        if need > self.max_atlas {
            // Past the device's limit: refused, not scaled -- silently
            // resampling someone's asset is a worse surprise than a
            // missing one, and `ImageSource` already says a missing image
            // draws nothing (`IMAGE_ATLAS`).
            return Ok(());
        }
        let (count, along_x, len) = match tiling {
            None => (1, true, iw),
            Some((along_x, len, count)) => (count, along_x, len),
        };
        // Each tile's texels on the cut axis, `a..a + n`, and its size.
        let tile = |i: u32| {
            let long = if along_x { iw } else { ih };
            let a = i * len;
            let n = len.min(long - a);
            let (tw, th) = if tiling.is_none() { (iw, ih) } else if along_x { (n, ih) } else { (iw, n) };
            (a, tw, th)
        };
        let first = out.len();
        let mut wrote = false;
        for i in 0..count {
            let (a, tw, th) = tile(i);
            let held = self.image_atlas.get(&(key, i));
            let slot = match held {
                Some(s) if current && s.w == tw && s.h == th => s,
                _ => {
                    if self.image_atlas.size() == 1 {
                        // First image: allocate the atlas now rather than
                        // at startup, so an application with none pays
                        // nothing.
                        self.make_image_atlas(image_edge(need, self.max_atlas));
                    } else if need > self.image_atlas.size() {
                        // One image larger than the atlas: grow it
                        // (M91/T91.66) and build the frame again.
                        out.truncate(first);
                        return Err(Overflow::ImageSide(need));
                    }
                    // A rewrite in progress: the slot no longer holds the
                    // frame `image_frames` names until every tile is
                    // written (a give-up between tiles keeps the atlas).
                    if key == ImageSlot::Current(id) {
                        self.image_frames.remove(&id);
                    }
                    let held = self.image_atlas.get(&(key, i));
                    // A size change orphans the old slot's space, which a
                    // reset would reclaim (M91/T91.61, R-wgpu-9).
                    if held.is_some_and(|s| s.w != tw || s.h != th) {
                        self.image_gave_up = false;
                    }
                    let slot = match held {
                        // A new frame of the same size: in place (K84d).
                        Some(s) if s.w == tw && s.h == th => s,
                        _ => match self.image_atlas.insert((key, i), tw, th) {
                            Insert::Placed(s) => s,
                            Insert::Full => {
                                out.truncate(first);
                                return Err(Overflow::Image);
                            }
                            // Past the device's limit, which `need >
                            // max_atlas` above already refused: a missing
                            // image draws nothing.
                            Insert::NeverFits => {
                                out.truncate(first);
                                return Ok(());
                            }
                        },
                    };
                    let (ox, oy) = if along_x { (a, 0) } else { (0, a) };
                    write_covered(&self.queue, &self.image_tex, slot, px, iw, oy * iw + ox, 4);
                    self.atlas_stats.image_uploads += 1;
                    self.atlas_stats.image_upload_bytes += tw as u64 * th as u64 * 4;
                    wrote = true;
                    slot
                }
            };
            self.image_used.insert((key, i));
            let uv = slot.uv(self.image_atlas.size());
            // `params` carry the whole image's mapping, `[x0, y0, kx, ky]`
            // with `k = texels / extent` computed here, once, as the canvas
            // computes it: the shader multiplies and never divides, so its
            // texel is the one the canvas takes (R-o-close-12). A tile's
            // quad covers its share of the rect, and `tile` names its first
            // texel, subtracted from the whole image's index (M100/T100.26).
            let params = [rect[0], rect[1], iw as f32 / (rect[2] - rect[0]), ih as f32 / (rect[3] - rect[1])];
            let (q, tile) = match tiling {
                None => (rect, [0; 3]),
                Some(_) if along_x => {
                    let k = (rect[2] - rect[0]) / iw as f32;
                    let (x0, x1) = (rect[0] + a as f32 * k, rect[0] + (a + tw) as f32 * k);
                    ([x0, rect[1], x1, rect[3]], [a, 0, 0])
                }
                Some(_) => {
                    let k = (rect[3] - rect[1]) / ih as f32;
                    let (y0, y1) = (rect[1] + a as f32 * k, rect[1] + (a + th) as f32 * k);
                    ([rect[0], y0, rect[2], y1], [0, a, 0])
                }
            };
            out.push(Quad { rect: q, clip, color: linear(tint), params, uv, kind: KIND_IMAGE, tile });
        }
        if key == ImageSlot::Current(id) {
            if wrote || current {
                self.image_frames.insert(id, frame);
            }
            self.image_drawn.insert(id, frame);
        }
        Ok(())
    }

    /// Upload the instances and run the passes.
    ///
    /// **Passes, plural, since M22/T22.6.** One pass is enough while
    /// nothing reads what has already been drawn; a backdrop filter
    /// does, and a texture cannot be sampled by the same pass that is
    /// writing it. So `splits` names the instance index of each glass
    /// command, and the frame becomes: everything before the panel,
    /// then six blur passes ping-ponging between the two scratch
    /// targets, then the panel itself — repeated per panel, then the
    /// remainder. `G + 1` main passes and `6G` blur passes.
    ///
    /// **And one pass per custom shader split** (M83/T83.5): the shapes
    /// pipeline runs up to the split's instance, one `LoadOp::Load` pass
    /// draws the user pipeline's full-target triangle under the split's
    /// scissor, and the shapes pipeline resumes. Glass and shader splits
    /// are one list in paint order.
    fn submit(&mut self, fr: &FrameScratch) {
        // Before this frame writes a buffer (`pending`'s rule).
        self.flush();
        let (quads, grads, mats, splits) = (&fr.quads[..], &fr.grads[..], &fr.mats[..], &fr.splits[..]);
        #[cfg(feature = "shader")]
        let shading = splits.iter().any(|s| matches!(s, Split::Shader { .. }));
        #[cfg(not(feature = "shader"))]
        let shading = false;
        if quads.is_empty() && !shading {
            return;
        }
        // **The scratch is the largest capture's size** (M102/T102.7,
        // R-g-gpu-8): the blur passes write it at the capture's offset
        // (`shader.wgsl`), so it needs the capture's extent, not the
        // target's. It grows to the largest capture drawn and is made
        // again only when a capture outgrows it; a resize drops it.
        let need = splits
            .iter()
            .filter_map(|s| match s {
                Split::Glass { blur, .. } => quads.get(blur[0] as usize).map(|q| q.uv),
                #[cfg(feature = "shader")]
                _ => None,
            })
            .fold(None, |a: Option<(u32, u32)>, c| {
                let (w, h) = ((c[2] - c[0]) as u32, (c[3] - c[1]) as u32);
                Some(a.map_or((w, h), |(aw, ah)| (aw.max(w), ah.max(h))))
            });
        if let Some((w, h)) = need {
            let have = self.scratch_size();
            if have.is_none_or(|(hw, hh)| hw < w || hh < h) {
                let (w, h) = have.map_or((w, h), |(hw, hh)| (hw.max(w), hh.max(h)));
                self.scratch = Some(make_scratch(&self.device, w, h));
                self.rebuild_src_binds();
            }
        }
        if quads.len() > self.quad_cap {
            self.quad_cap = quads.len().next_power_of_two();
            self.quads = make_quad_buffer(&self.device, self.quad_cap);
        }
        if grads.len() > self.grad_cap {
            self.grad_cap = grads.len().next_power_of_two();
            self.grads = make_grad_buffer(&self.device, self.grad_cap);
            self.bind_dirty = true;
        }
        if mats.len() > self.mat_cap {
            self.mat_cap = mats.len().next_power_of_two();
            self.mats = make_mat_buffer(&self.device, self.mat_cap);
            self.bind_dirty = true;
        }
        if self.bind_dirty {
            self.bind = make_bind(
                &self.device,
                &self.bind_layout,
                &self.globals,
                &self.glyph_tex,
                &self.image_tex,
                &self.path_tex,
                &self.sampler,
                &self.grads,
                &self.mats,
            );
            self.bind_dirty = false;
        }

        self.queue.write_buffer(
            &self.globals,
            0,
            bytemuck::bytes_of(&Globals {
                viewport: [self.size.0 as f32, self.size.1 as f32],
                scratch: self.scratch_size().map_or([1.0; 2], |(w, h)| [w as f32, h as f32]),
            }),
        );
        if !quads.is_empty() {
            self.queue.write_buffer(&self.quads, 0, bytemuck::cast_slice(quads));
        }
        #[cfg(feature = "shader")]
        if shading {
            self.upload_shader_slots(&fr.slots);
            let n = splits.iter().filter(|s| matches!(s, Split::Shader { .. })).count();
            self.count_shader_passes(n as u64);
        }
        if !grads.is_empty() {
            self.queue.write_buffer(&self.grads, 0, bytemuck::cast_slice(grads));
        }
        if !mats.is_empty() {
            self.queue.write_buffer(&self.mats, 0, bytemuck::cast_slice(mats));
        }

        let mut enc = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("frame") });

        // One pass over `range`, reading `src` and writing `dst`.
        //
        // **Load, never clear.** The target holds the previous frame,
        // and a partial redraw is exactly the statement that most of it
        // is still correct; clearing would make damage a lie. The
        // scratch targets are fully overwritten by their blur pass, so
        // loading them costs nothing and needs no special case.
        let run = |enc: &mut wgpu::CommandEncoder,
                       dst: &wgpu::TextureView,
                       src: usize,
                       range: core::ops::Range<u32>| {
            if range.is_empty() {
                return;
            }
            let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("shapes"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: dst,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Load,
                        store: wgpu::StoreOp::Store,
                    },
                    depth_slice: None,
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
            pass.set_pipeline(&self.pipeline);
            pass.set_bind_group(0, &self.bind, &[]);
            pass.set_bind_group(1, &self.src_binds[src], &[]);
            pass.set_vertex_buffer(0, self.quads.slice(..));
            pass.draw(0..4, range);
        };

        let mut at = 0u32;
        for sp in splits {
            match sp {
                Split::Glass { glass, blur } => {
                    let Some((_, scratch_view)) = &self.scratch else { break };
                    // Everything under the panel, into the target. **Up to
                    // the first blur instance, not up to the glass**: the
                    // six blur quads are pushed immediately before the
                    // panel and belong to their own passes, so a range
                    // that ran to `glass` would draw them into the target
                    // and paint the frame with the backdrop filter's
                    // intermediates.
                    run(&mut enc, &self.target_view, SRC_SCRATCH_A, at..blur[0]);
                    // Capture and blur. The first pass reads the target
                    // itself, so no copy is needed: a render pass may
                    // sample a texture it is not writing.
                    let mut src = SRC_TARGET;
                    for (i, b) in blur.iter().enumerate() {
                        let dst = if i % 2 == 0 { 1usize } else { 0usize };
                        run(&mut enc, &scratch_view[dst], src, *b..*b + 1);
                        src = if dst == 1 { SRC_SCRATCH_B } else { SRC_SCRATCH_A };
                    }
                    // The panel, reading whichever scratch the last pass
                    // wrote.
                    run(&mut enc, &self.target_view, src, *glass..*glass + 1);
                    at = *glass + 1;
                }
                #[cfg(feature = "shader")]
                Split::Shader { at: here, pipe, frame, uniforms, scissor } => {
                    // Everything painted before the bracket, then the
                    // shader over it; what follows the bracket's end
                    // resumes from the same instance.
                    run(&mut enc, &self.target_view, SRC_SCRATCH_A, at..*here);
                    self.shader_pass(&mut enc, *pipe, *frame, *uniforms, *scissor);
                    at = *here;
                }
            }
        }
        run(&mut enc, &self.target_view, SRC_SCRATCH_A, at..quads.len() as u32);
        // Left for what consumes the frame to record into and submit
        // (`pending`, R-g-gpu-10).
        self.pending = Some(enc);
    }

    /// **Submit what is recorded and not yet submitted** — M92/T92.82
    /// (R-g-gpu-10). [`Gpu::draw_regions`] records a frame and leaves it
    /// for [`Gpu::present`], [`Gpu::blit_to`] or [`Gpu::read_rgba`] to
    /// submit with their own commands, one submission a frame. A caller
    /// that draws and then uses the device itself (its own submission
    /// reading anything this renderer drew) flushes first; [`Gpu::wait`]
    /// does. A no-op when nothing is pending.
    pub fn flush(&mut self) {
        if let Some(enc) = self.pending.take() {
            self.queue.submit([enc.finish()]);
            self.submits += 1;
        }
    }

    /// The pending frame's encoder to record into, or a new one.
    fn encoder(&mut self, label: &'static str) -> wgpu::CommandEncoder {
        self.pending.take().unwrap_or_else(|| {
            self.device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some(label) })
        })
    }

    /// **Ask the painter for every run, every frame** — the placed-run
    /// cache off (M92/T92.82, R-g-gpu-13), for `examples/gpu_costs.rs`'s
    /// other side and `tests/run_cache.rs`'s comparison. Not for
    /// applications.
    #[doc(hidden)]
    pub fn set_run_cache(&mut self, on: bool) {
        self.runs.off = !on;
        self.runs.clear();
    }

    /// **How many queue submissions this renderer has made** — M92/T92.82
    /// (R-g-gpu-10): a draw and the present, blit or readback after it are
    /// one. A count, for `tests/submissions.rs`, so the claim is not a
    /// timing.
    pub fn submissions(&self) -> u64 {
        self.submits
    }

    /// Group 1 again, from the target and whichever scratch exists.
    fn rebuild_src_binds(&mut self) {
        let views = match &self.scratch {
            Some((_, v)) => [&v[0], &v[1]],
            None => [&self.placeholder, &self.placeholder],
        };
        self.src_binds =
            make_src_binds(&self.device, &self.src_layout, &self.target_view, views, &self.linear);
    }

    /// Block until the device has finished everything submitted.
    ///
    /// **For benchmarks and readbacks, not for frames.** A frame loop
    /// that waits here has thrown away the one thing a GPU is for:
    /// `draw` returns as soon as the work is *queued*, and the CPU is
    /// meant to go and do the next frame's layout while the device
    /// draws. A benchmark that did not wait would be timing the queue
    /// submission and reporting it as a render.
    ///
    /// Submits a pending frame first ([`Gpu::flush`]): a wait is for what
    /// was drawn.
    pub fn wait(&mut self) {
        self.flush();
        let _ = self.device.poll(wgpu::PollType::wait_indefinitely());
    }

    /// Put the target on screen, and say whether it got there. A no-op
    /// answering `true` when there is no window (nothing was asked of a
    /// display).
    ///
    /// **`false` is a dropped frame the caller must ask for again**
    /// (M47/T47.4, R7-F7). The surface was Outdated or Lost — the window
    /// changed under it — or timed out. It is reconfigured here, and the
    /// target still holds the whole frame (it is never handed to the
    /// presentation engine), so the next present of an unchanged frame
    /// shows it. Until T47.4 this returned `()` and said dropping a frame
    /// "is what every other backend does here too", which was false —
    /// softbuffer panics — and an idle window, which asks for no further
    /// frame, stayed unpainted until input arrived.
    ///
    /// **[`DeviceLost`] when the device is gone** (M92/T92.80, R-g-gpu-2),
    /// headless or not: no later frame can reach a screen through this
    /// renderer, which a dropped frame's retry would keep trying.
    pub fn present(&mut self) -> Result<bool, DeviceLost> {
        if let Some(lost) = self.ctx.lost() {
            // Nothing recorded on a lost device can be submitted to use.
            self.pending = None;
            return Err(lost);
        }
        self.ctx.count_present();
        // **Every arm that puts nothing on screen still submits the frame**
        // (R-g-gpu-10): the target must hold it, which is what the
        // dropped-frame retry above relies on.
        if self.surface.is_none() {
            self.flush();
            return Ok(true);
        }
        #[cfg(debug_assertions)]
        if self.drop_first > 0 {
            // The Outdated arm below, taken on purpose (FULGURITE_GPU_DROP_FIRST).
            // One line per drop, so a live gate can count how many
            // presents the window attempted.
            self.drop_first -= 1;
            eprintln!("fulgurite: FULGURITE_GPU_DROP_FIRST: present dropped ({} left)", self.drop_first);
            self.flush();
            if let Some(surface) = &self.surface {
                surface.configure(&self.device, &self.config);
            }
            return Ok(false);
        }
        use wgpu::CurrentSurfaceTexture as Cst;
        let got = match &self.surface {
            Some(surface) => surface.get_current_texture(),
            None => unreachable!("checked above"),
        };
        let frame = match got {
            // Suboptimal is still a frame, and refusing to draw it is
            // how a window goes black after a monitor change.
            Cst::Success(f) | Cst::Suboptimal(f) => f,
            Cst::Outdated | Cst::Lost => {
                // The window changed under us. Reconfigure, and tell the
                // caller the frame did not reach the screen.
                self.flush();
                if let Some(surface) = &self.surface {
                    surface.configure(&self.device, &self.config);
                }
                return Ok(false);
            }
            // A device destroyed under the surface answers here before the
            // lost callback has necessarily run.
            _ => {
                self.flush();
                return self.ctx.lost().map_or(Ok(false), Err);
            }
        };
        // Through the non-sRGB view where the surface's own format is sRGB
        // (M96/T96.17): the target's bytes are already encoded.
        let view = frame
            .texture
            .create_view(&wgpu::TextureViewDescriptor { format: Some(view_format(&self.config)), ..Default::default() });
        // **The frame's own encoder** (R-g-gpu-10): the shapes passes
        // `draw` recorded, then the blit, then one submission.
        let mut enc = self.encoder("present");
        {
            let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("blit"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &view,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                        store: wgpu::StoreOp::Store,
                    },
                    depth_slice: None,
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
            pass.set_pipeline(&self.blit_pipeline);
            pass.set_bind_group(0, &self.blit_bind, &[]);
            pass.draw(0..3, 0..1);
        }
        self.queue.submit([enc.finish()]);
        self.submits += 1;
        self.queue.present(frame);
        Ok(true)
    }

    /// **Draw the target into a caller's texture** — M92/T92.81
    /// (R-g-gpu-3): what [`Gpu::present`] does to a swapchain image, into
    /// `target`, which was made with `RENDER_ATTACHMENT` on this
    /// renderer's device. The blit pipeline for its format is the
    /// context's, made on first use. Recorded into the frame
    /// [`Gpu::draw_regions`] left pending, and submitted with it: one
    /// submission for the draw and the blit (R-g-gpu-10); nothing waits.
    ///
    /// For a program that owns its device ([`GpuContext::from_device`]) and
    /// composes the frame into its own scene. Nothing is drawn on a lost
    /// device, and that is `Ok`.
    ///
    /// **An sRGB texture is written through its non-sRGB view** (M96/T96.17,
    /// R-j-gpu-1, decision Q8 of `docs/plan-review-fixes-c2108d4e.md`): the
    /// target already holds sRGB-encoded bytes, and writing an `*Srgb` view
    /// would encode every colour again. That view exists only if the
    /// texture was made with it in `view_formats`
    /// (`format.remove_srgb_suffix()`); otherwise this refuses with
    /// [`BlitError::SrgbWithoutLinearView`] and draws nothing.
    ///
    /// **Every texture the blit cannot write is refused before anything is
    /// recorded** (M97/T97.18, R-k-gpu-2, decision Q6 of
    /// `docs/plan-review-fixes-a24949d4.md`): the blit's shader writes a
    /// float colour into one single-sampled image, so an integer or a
    /// depth/stencil format is [`BlitError::NotFloatColor`] and a
    /// multisampled texture [`BlitError::Multisampled`]. A texture whose
    /// default view is not one 2D image (more than one mip level or layer,
    /// or 3D) is [`BlitError::NotOneImage`] (R-k-close-17). Each was a
    /// panic from the caller's device handler (`tests/own_device.rs`).
    pub fn blit_to(&mut self, target: &wgpu::Texture) -> Result<(), BlitError> {
        if !target.usage().contains(wgpu::TextureUsages::RENDER_ATTACHMENT) {
            return Err(BlitError::NotRenderTarget { format: target.format() });
        }
        if !matches!(target.format().sample_type(None, None), Some(wgpu::TextureSampleType::Float { .. })) {
            return Err(BlitError::NotFloatColor { format: target.format() });
        }
        if target.sample_count() != 1 {
            return Err(BlitError::Multisampled { format: target.format(), samples: target.sample_count() });
        }
        if target.mip_level_count() != 1 || target.depth_or_array_layers() != 1 || target.dimension() != wgpu::TextureDimension::D2 {
            return Err(BlitError::NotOneImage {
                format: target.format(),
                mips: target.mip_level_count(),
                layers: target.depth_or_array_layers(),
            });
        }
        if self.ctx.is_lost() {
            return Ok(());
        }
        let format = target.format().remove_srgb_suffix();
        let view = if format == target.format() {
            target.create_view(&wgpu::TextureViewDescriptor::default())
        } else {
            // A view format the texture was not made with is a validation
            // error, which the caller's device may answer with a panic:
            // asked under a scope, it is this refusal instead.
            let scope = self.device.push_error_scope(wgpu::ErrorFilter::Validation);
            let view = target.create_view(&wgpu::TextureViewDescriptor { format: Some(format), ..Default::default() });
            if pollster::block_on(scope.pop()).is_some() {
                return Err(BlitError::SrgbWithoutLinearView { format: target.format(), needs: format });
            }
            view
        };
        let pipeline = self.ctx.blit_for(format);
        // Into the pending frame's encoder, as `present` does (R-g-gpu-10).
        let mut enc = self.encoder("blit to a caller's view");
        {
            let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("blit to a caller's view"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &view,
                    resolve_target: None,
                    ops: wgpu::Operations { load: wgpu::LoadOp::Clear(wgpu::Color::BLACK), store: wgpu::StoreOp::Store },
                    depth_slice: None,
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
            pass.set_pipeline(&pipeline);
            pass.set_bind_group(0, &self.blit_bind, &[]);
            pass.draw(0..3, 0..1);
        }
        self.queue.submit([enc.finish()]);
        self.submits += 1;
        Ok(())
    }

    /// The target, as RGBA8 — the same layout as
    /// [`software::Canvas::pixels`], so a test can subtract one from the
    /// other.
    ///
    /// **A failed readback is an empty vector, never a short one**, and
    /// says why on stderr (M91/T91.64, R-wgpu-15). A caller must check the
    /// length against [`Gpu::size`]: `fulgurite-winit`'s `frame_rgba`
    /// answers "not checkable", and `tests/parity.rs`'s `compare` refuses
    /// a buffer of the wrong length, which it used to score as identical
    /// because it zipped the two.
    ///
    /// [`software::Canvas::pixels`]: fulgurite_shell::software::Canvas::pixels
    pub fn read_rgba(&mut self) -> Vec<u8> {
        // **A lost device has no pixels to give** (M92/T92.80): the map of a
        // buffer made on it is invalid, which wgpu's default handler
        // turned into a panic here.
        if let Some(lost) = self.ctx.lost() {
            eprintln!("fulgurite: readback: {lost}; answering no pixels");
            return Vec::new();
        }
        let (w, h) = self.size;
        // Copies out of a texture are row-aligned to 256 bytes, so the
        // staging buffer is padded and unpadded here rather than at
        // every call site.
        let unpadded = w as usize * 4;
        let align = wgpu::COPY_BYTES_PER_ROW_ALIGNMENT as usize;
        let padded = unpadded.div_ceil(align) * align;

        let staging = self.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("readback"),
            size: (padded * h as usize) as u64,
            usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });
        // After the pending frame's passes, in its encoder (R-g-gpu-10).
        let mut enc = self.encoder("readback");
        enc.copy_texture_to_buffer(
            wgpu::TexelCopyTextureInfo {
                texture: &self.target,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            wgpu::TexelCopyBufferInfo {
                buffer: &staging,
                layout: wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(padded as u32),
                    rows_per_image: Some(h),
                },
            },
            wgpu::Extent3d { width: w, height: h, depth_or_array_layers: 1 },
        );
        self.queue.submit([enc.finish()]);
        self.submits += 1;

        let slice = staging.slice(..);
        let (tx, rx) = std::sync::mpsc::channel();
        slice.map_async(wgpu::MapMode::Read, move |r| {
            let _ = tx.send(r);
        });
        // Blocking is the point: a readback is a test and a screenshot,
        // never a frame.
        if let Err(e) = self.device.poll(wgpu::PollType::wait_indefinitely()) {
            eprintln!("fulgurite: readback: the device did not finish ({e}); answering no pixels");
            return Vec::new();
        }
        match rx.try_recv() {
            Ok(Ok(())) => {}
            Ok(Err(e)) => {
                eprintln!("fulgurite: readback: the map failed ({e}); answering no pixels");
                return Vec::new();
            }
            Err(_) => {
                eprintln!("fulgurite: readback: the map never completed; answering no pixels");
                return Vec::new();
            }
        }
        let mut out = Vec::with_capacity(unpadded * h as usize);
        match slice.get_mapped_range() {
            Ok(data) => {
                for row in 0..h as usize {
                    out.extend_from_slice(&data[row * padded..row * padded + unpadded]);
                }
            }
            Err(e) => {
                eprintln!("fulgurite: readback: the mapped range is unavailable ({e}); answering no pixels");
                return Vec::new();
            }
        }
        staging.unmap();
        out
    }
}

/// The scene's damage into the target, each region cleared to its page
/// first, with its image store asked before [`Gpu::set_images`]' and its
/// text painter used in place of [`Gpu::set_painter`]'s — the same
/// contract [`software::Canvas`] gives, so the two are interchangeable at
/// a `&mut dyn Renderer`, and what the window's GPU backend presents
/// through (M92/T92.46). The target is resized to the scene's size, as
/// `render` always did.
///
/// [`software::Canvas`]: fulgurite_shell::software::Canvas
impl Renderer for Gpu {
    fn render_scene(&mut self, scene: Scene<'_>) {
        self.resize(scene.width, scene.height);
        let (w, h) = self.size();
        // At most `retain::MAX_REGIONS` of them, so no allocation.
        let mut regions = [[0.0f32; 4]; fulgurite::retain::MAX_REGIONS];
        let mut n = 0;
        for r in scene.damage.regions([0.0, 0.0, w as f32, h as f32]) {
            regions[n] = r;
            n += 1;
        }
        if n == 0 {
            return;
        }
        let mut fr = std::mem::take(&mut self.frame);
        self.draw_regions_into(&mut fr, scene.list, &regions[..n], scene.page.map(|c| (c, None)), scene.images, scene.text);
        self.frame = fr;
    }
}

/// A plain shape instance.
fn shape(rect: Rect, clip: Rect, color: Color, radius: f32, kind: u32) -> Quad {
    Quad {
        rect,
        clip,
        color: linear(color),
        params: [radius, 0.0, 0.0, 0.0],
        uv: [0.0; 4],
        kind,
        tile: [0; 3],
    }
}

/// The fontless stand-in: one filled block per glyph at the advance
/// `BlockMetrics` assumes, so what is drawn matches what was measured.
/// Transcribed from the software canvas so a fontless comparison of the
/// two backends is still a comparison — **and filled as it fills them**
/// (M96/T96.17, R-j-gpu-4): the canvas's `fill` covers whole pixels from
/// the floor of each edge to its ceiling, so each block, clipped, is
/// snapped out to whole pixels before it becomes an SDF rect. Unsnapped,
/// its half-pixel edges were half-inked here and fully inked there
/// (`tests/parity.rs`, `the_fontless_stand_in_is_the_same_on_both_backends`).
fn blocks(rect: &Rect, s: &str, size: f32, color: Color, clip: &[Rect], out: &mut Vec<Quad>) {
    let advance = size * 0.5;
    for (k, ch) in s.chars().enumerate() {
        if ch == ' ' {
            continue;
        }
        let x = rect[0] + k as f32 * advance;
        if x + advance > rect[2] {
            break; // clipped by the node's own box
        }
        let g = [x + 0.5, rect[1] + 2.0, x + advance - 0.5, rect[1] + size - 2.0];
        if let Some(r) = clipped(g, clip) {
            let whole = [r[0].floor(), r[1].floor(), r[2].ceil(), r[3].ceil()];
            out.push(shape(whole, whole, color, 0.0, KIND_ROUNDED));
        }
    }
}

/// [`MaskKey::Path`]'s `hash`: FNV-1a over the element count and, per
/// element, its tag and its points **less the integer origin
/// `(ix, iy)`** — so the same path scrolled by whole pixels hashes the
/// same (M82/T82.6). Subtracting a whole number below the point is exact
/// in `f32` wherever the point's magnitude leaves room for its fraction,
/// which is every UI coordinate; a path whose points round differently
/// after a translate is a miss, never a wrong hit.
fn mask_hash(els: &[fulgurite::display::PathEl], ix: f32, iy: f32) -> u64 {
    const PRIME: u64 = 0x0000_0100_0000_01b3;
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    let mut word = |v: u32| {
        for b in v.to_le_bytes() {
            h = (h ^ b as u64).wrapping_mul(PRIME);
        }
    };
    word(els.len() as u32);
    for e in els {
        word(e.tag() as u32);
        let (n, ps) = e.points();
        for p in &ps[..n] {
            word((p.x - ix).to_bits());
            word((p.y - iy).to_bits());
        }
    }
    h
}

fn grad_of(s: Stops) -> Grad {
    let mut color = [[0.0f32; 4]; 4];
    for (k, c) in s.color.iter().enumerate() {
        color[k] = linear(*c);
    }
    // The shader reads fractions; `Stops` holds 1/255 steps (M82/T82.1).
    let at = [s.offset(0), s.offset(1), s.offset(2), s.offset(3)];
    Grad { color, at, len: s.len as u32, _pad: [0; 3] }
}

/// One glass material, out of line. Mirrors `Mat` in `shader.wgsl`.
#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct Mat {
    tint: [f32; 4],
    tint2: [f32; 4],
    prim: [f32; 4],
    p0: [f32; 4],
    p1: [f32; 4],
    p2: [f32; 4],
    p3: [f32; 4],
}

fn make_mat_buffer(device: &wgpu::Device, cap: usize) -> wgpu::Buffer {
    device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("fulgurite materials"),
        size: (cap * core::mem::size_of::<Mat>()) as u64,
        usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    })
}

/// The edge a mask atlas is remade at, if the draw just finished was its
/// [`MASK_QUIET`]th quiet one in a row — M98/T98.26. `quiet` is the run's
/// length and the most texels any of its draws used. An atlas at `floor`
/// or below, or none yet, has nothing to give and is not walked.
fn quiet_edge<K: Eq + std::hash::Hash>(a: &Atlas<K>, floor: u32, max: u32, quiet: &mut (u32, u64)) -> Option<u32> {
    let edge = a.size();
    if edge <= floor {
        *quiet = (0, 0);
        return None;
    }
    let used = a.texels_drawn();
    if mask_edge(used, floor, max) >= edge {
        *quiet = (0, 0);
        return None;
    }
    *quiet = (quiet.0 + 1, quiet.1.max(used));
    if quiet.0 < MASK_QUIET {
        return None;
    }
    let to = mask_edge(quiet.1, floor, max);
    *quiet = (0, 0);
    Some(to)
}

/// The smallest power-of-two edge, `floor` at least and `max` at most,
/// whose texels are at least twice `texels`: the shelves' slack.
fn mask_edge(texels: u64, floor: u32, max: u32) -> u32 {
    let mut e = floor.max(1);
    while e < max && (e as u64 * e as u64) < 2 * texels {
        e = e.saturating_mul(2);
    }
    e.min(max)
}

/// The image atlas's edge for an image whose larger side is `side`:
/// [`IMAGE_ATLAS`], or the next power of two that holds it, at most
/// `max` (M91/T91.66).
fn image_edge(side: u32, max: u32) -> u32 {
    IMAGE_ATLAS.max(side.next_power_of_two()).min(max)
}

/// The two ping-ponged scratch targets the blur passes write.
fn make_scratch(
    device: &wgpu::Device,
    w: u32,
    h: u32,
) -> ([wgpu::Texture; 2], [wgpu::TextureView; 2]) {
    let mk = |n: &'static str| {
        device.create_texture(&wgpu::TextureDescriptor {
            label: Some(n),
            size: wgpu::Extent3d { width: w.max(1), height: h.max(1), depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: TARGET_FORMAT,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        })
    };
    let a = mk("fulgurite scratch a");
    let b = mk("fulgurite scratch b");
    let av = a.create_view(&wgpu::TextureViewDescriptor::default());
    let bv = b.create_view(&wgpu::TextureViewDescriptor::default());
    ([a, b], [av, bv])
}

/// Group 1, for each thing a pass can read: the target, then the two
/// scratch textures.
fn make_src_binds(
    device: &wgpu::Device,
    layout: &wgpu::BindGroupLayout,
    target: &wgpu::TextureView,
    scratch: [&wgpu::TextureView; 2],
    samp: &wgpu::Sampler,
) -> [wgpu::BindGroup; 3] {
    let one = |v: &wgpu::TextureView| {
        device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("fulgurite glass source"),
            layout,
            entries: &[
                wgpu::BindGroupEntry { binding: 0, resource: wgpu::BindingResource::TextureView(v) },
                wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::Sampler(samp) },
            ],
        })
    };
    [one(target), one(scratch[0]), one(scratch[1])]
}

fn make_target(device: &wgpu::Device, w: u32, h: u32) -> (wgpu::Texture, wgpu::TextureView) {
    let t = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("fulgurite target"),
        size: wgpu::Extent3d { width: w, height: h, depth_or_array_layers: 1 },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: TARGET_FORMAT,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT
            | wgpu::TextureUsages::TEXTURE_BINDING
            | wgpu::TextureUsages::COPY_SRC,
        view_formats: &[],
    });
    let v = t.create_view(&wgpu::TextureViewDescriptor::default());
    (t, v)
}

fn make_atlas_texture(
    device: &wgpu::Device,
    size: u32,
    format: wgpu::TextureFormat,
) -> wgpu::Texture {
    device.create_texture(&wgpu::TextureDescriptor {
        label: Some("fulgurite atlas"),
        size: wgpu::Extent3d { width: size, height: size, depth_or_array_layers: 1 },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format,
        usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
        view_formats: &[],
    })
}

/// One glyph's tiles in the glyph atlas — M100/T100.23 (R-o-gpu-2), for a
/// glyph whose bitmap (`w` x `h`, drawn at `dst`) fits no atlas the device
/// can make. Only the [`PATH_TILE`] tiles meeting `clip` are drawn. With
/// `cov` `None` it draws them only if every one is resident and answers
/// whether it did, so a frame that already holds them asks the painter for
/// nothing; with the coverage it inserts what is missing, writing each
/// tile's rows from the glyph's, and draws them all. A full atlas is
/// [`Overflow::Glyph`], answered as any glyph's is.
fn glyph_tiles(
    atlas: &mut Atlas<MaskKey>,
    queue: &wgpu::Queue,
    tex: &wgpu::Texture,
    (key, (w, h), dst, clip, col): (GlyphKey, (u32, u32), Rect, Rect, [f32; 4]),
    cov: Option<&[u8]>,
    out: &mut Vec<Quad>,
) -> Result<bool, Overflow> {
    let t = PATH_TILE as f32;
    let span = |lo: f32, hi: f32, o: f32, n: u32| {
        let a = ((lo - o) / t).floor().max(0.0) as u32;
        let b = (((hi - o) / t).ceil().max(0.0) as u32).min(n.div_ceil(PATH_TILE));
        a..b
    };
    let (cols, rows) = (span(clip[0], clip[2], dst[0], w), span(clip[1], clip[3], dst[1], h));
    let tile = |tx: u32, ty: u32| MaskKey::GlyphTile { key, tile: [tx as u16, ty as u16] };
    if cov.is_none() && !rows.clone().all(|ty| cols.clone().all(|tx| atlas.get(&tile(tx, ty)).is_some())) {
        return Ok(false);
    }
    for ty in rows {
        for tx in cols.clone() {
            let (x0, y0) = (tx * PATH_TILE, ty * PATH_TILE);
            let (tw, th) = (PATH_TILE.min(w - x0), PATH_TILE.min(h - y0));
            let slot = match (atlas.use_slot(&tile(tx, ty)), cov) {
                (Some(slot), _) => slot,
                (None, None) => unreachable!("every tile was resident"),
                (None, Some(cov)) => match atlas.insert(tile(tx, ty), tw, th) {
                    Insert::Placed(slot) => {
                        write_sub_texture(queue, tex, slot, cov, w, y0 * w + x0);
                        slot
                    }
                    Insert::Full => return Err(Overflow::Glyph),
                    // A tile is at most `PATH_TILE` square, and no device's
                    // limit is below it.
                    Insert::NeverFits => continue,
                },
            };
            let rect = [dst[0] + x0 as f32, dst[1] + y0 as f32, dst[0] + (x0 + tw) as f32, dst[1] + (y0 + th) as f32];
            let r = [rect[0].max(clip[0]), rect[1].max(clip[1]), rect[2].min(clip[2]), rect[3].min(clip[3])];
            if r[2] <= r[0] || r[3] <= r[1] {
                continue;
            }
            let uv = slot.uv(atlas.size());
            out.push(Quad { rect, clip: r, color: col, params: [0.0; 4], uv, kind: KIND_GLYPH, tile: [0; 3] });
        }
    }
    Ok(true)
}

/// [`write_texture`] of a `slot.w` x `slot.h` window of a bitmap `stride`
/// texels wide, starting `offset` texels in: the rows are read in place,
/// not copied out (M100/T100.23). One byte a texel.
fn write_sub_texture(queue: &wgpu::Queue, tex: &wgpu::Texture, slot: atlas::Slot, data: &[u8], stride: u32, offset: u32) {
    write_covered(queue, tex, slot, data, stride, offset, 1);
}

/// Upload `data`, `slot.w` x `slot.h` texels of `bpp` bytes, into `slot`.
fn write_texture(queue: &wgpu::Queue, tex: &wgpu::Texture, slot: atlas::Slot, data: &[u8], bpp: u32) {
    write_covered(queue, tex, slot, data, slot.w, 0, bpp);
}

/// **What a slice covers, and zeros past it** — M100/T100.24 (R-o-gpu-3).
/// `slot.w` x `slot.h` texels of `bpp` bytes, row `r` at
/// `offset + r * stride` texels into `data`. The rows `data` holds whole
/// are copied in place; a partial last row and every row past it are
/// written from zeros with that row's covered bytes, so a slice shorter
/// than its size draws what it holds and nothing else, as the canvas and
/// the device's `Band` draw it (`TextPaint::coverage`'s contract). Until
/// T100.24 this sliced `data[..w * h * bpp]`, and a coverage one byte
/// short panicked on the GPU. The short case allocates; a whole slice is
/// one copy, as before.
fn write_covered(queue: &wgpu::Queue, tex: &wgpu::Texture, slot: atlas::Slot, data: &[u8], stride: u32, offset: u32, bpp: u32) {
    if slot.w == 0 || slot.h == 0 {
        return;
    }
    let (row, step, at) = ((slot.w * bpp) as usize, (stride * bpp) as usize, (offset * bpp) as usize);
    // Rows `data` holds whole.
    let whole = (0..slot.h as usize).take_while(|&r| at + r * step + row <= data.len()).count() as u32;
    let put = |origin_y: u32, h: u32, bytes: &[u8], off: u64, per_row: u32| {
        queue.write_texture(
            wgpu::TexelCopyTextureInfo {
                texture: tex,
                mip_level: 0,
                origin: wgpu::Origin3d { x: slot.x, y: slot.y + origin_y, z: 0 },
                aspect: wgpu::TextureAspect::All,
            },
            bytes,
            wgpu::TexelCopyBufferLayout { offset: off, bytes_per_row: Some(per_row), rows_per_image: Some(h) },
            wgpu::Extent3d { width: slot.w, height: h, depth_or_array_layers: 1 },
        );
    };
    if whole > 0 {
        let end = at + (whole as usize - 1) * step + row;
        put(0, whole, &data[..end], at as u64, step as u32);
    }
    if whole < slot.h {
        let rest = (slot.h - whole) as usize;
        let mut pad = vec![0u8; rest * row];
        for r in 0..rest {
            let from = at + (whole as usize + r) * step;
            let have = data.get(from..).unwrap_or(&[]);
            let n = have.len().min(row);
            pad[r * row..r * row + n].copy_from_slice(&have[..n]);
        }
        put(whole, rest as u32, &pad, 0, row as u32);
    }
}

fn make_quad_buffer(device: &wgpu::Device, cap: usize) -> wgpu::Buffer {
    device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("fulgurite quads"),
        size: (cap * core::mem::size_of::<Quad>()) as u64,
        usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    })
}

fn make_grad_buffer(device: &wgpu::Device, cap: usize) -> wgpu::Buffer {
    device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("fulgurite gradients"),
        size: (cap.max(1) * core::mem::size_of::<Grad>()) as u64,
        usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    })
}

/// Why [`Gpu::blit_to`] refused a caller's texture — M96/T96.17.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum BlitError {
    /// The texture was not made with `RENDER_ATTACHMENT`, so no pass can
    /// write it.
    NotRenderTarget {
        /// The texture's format.
        format: wgpu::TextureFormat,
    },
    /// The texture is sRGB and was not made with `needs` in its
    /// `view_formats`, so there is no view that takes the target's bytes
    /// as they are (R-j-gpu-1, decision Q8).
    SrgbWithoutLinearView {
        /// The texture's format.
        format: wgpu::TextureFormat,
        /// The view format it must allow: `format.remove_srgb_suffix()`.
        needs: wgpu::TextureFormat,
    },
    /// The format is not a float colour (an integer, depth or stencil
    /// format), which the blit's shader cannot write (M97/T97.18,
    /// R-k-gpu-2).
    NotFloatColor {
        /// The texture's format.
        format: wgpu::TextureFormat,
    },
    /// The texture has more than one sample; the blit writes one
    /// single-sampled image (M97/T97.18, R-k-gpu-2).
    Multisampled {
        /// The texture's format.
        format: wgpu::TextureFormat,
        /// Its sample count.
        samples: u32,
    },
    /// The texture's default view is not one 2D image: it has more than
    /// one mip level or layer, or is 3D (M97/T97.18, R-k-close-17). Make
    /// the target a single 2D image, or blit into one and copy.
    NotOneImage {
        /// The texture's format.
        format: wgpu::TextureFormat,
        /// Its mip level count.
        mips: u32,
        /// Its depth or array layer count.
        layers: u32,
    },
}

impl core::fmt::Display for BlitError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            BlitError::NotRenderTarget { format } => {
                write!(f, "a {format:?} texture without RENDER_ATTACHMENT cannot be blitted into")
            }
            BlitError::SrgbWithoutLinearView { format, needs } => write!(
                f,
                "a {format:?} texture needs {needs:?} in its view_formats: writing the sRGB view would encode \
                 every colour twice"
            ),
            BlitError::NotFloatColor { format } => {
                write!(f, "a {format:?} texture is not a float colour format, which the blit writes")
            }
            BlitError::Multisampled { format, samples } => {
                write!(f, "a {format:?} texture with {samples} samples cannot be blitted into: the blit writes one sample")
            }
            BlitError::NotOneImage { format, mips, layers } => write!(
                f,
                "a {format:?} texture with {mips} mip levels and {layers} layers (or 3D) is not one 2D image, which the \
                 blit writes"
            ),
        }
    }
}

impl std::error::Error for BlitError {}

/// The format a surface is configured with, and the one its frames are
/// written through — M96/T96.17 (R-j-gpu-1's sibling). A non-sRGB format
/// where the surface offers one, written as it is; otherwise the surface's
/// own (sRGB) `default`, written through its non-sRGB view, because the
/// target's bytes are already encoded.
fn surface_formats(
    offered: &[wgpu::TextureFormat],
    default: wgpu::TextureFormat,
) -> (wgpu::TextureFormat, wgpu::TextureFormat) {
    match offered.iter().copied().find(|f| !f.is_srgb()) {
        Some(f) => (f, f),
        None => (default, default.remove_srgb_suffix()),
    }
}

/// The format a configuration's frames are written through: its non-sRGB
/// view format where it lists one ([`surface_formats`]), else its own.
fn view_format(config: &wgpu::SurfaceConfiguration) -> wgpu::TextureFormat {
    config.view_formats.first().copied().unwrap_or(config.format)
}

/// A configuration for the headless case, where there is no surface to
/// ask. Only its `format` is ever read (by the blit pipeline), but the
/// field exists so `present` has nothing to special-case.
fn default_config(width: u32, height: u32) -> wgpu::SurfaceConfiguration {
    wgpu::SurfaceConfiguration {
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
        format: TARGET_FORMAT,
        color_space: wgpu::SurfaceColorSpace::Auto,
        width,
        height,
        present_mode: wgpu::PresentMode::AutoVsync,
        alpha_mode: wgpu::CompositeAlphaMode::Auto,
        view_formats: vec![],
        desired_maximum_frame_latency: GpuOptions::DEFAULT.max_frame_latency,
    }
}

fn uniform_entry(binding: u32) -> wgpu::BindGroupLayoutEntry {
    wgpu::BindGroupLayoutEntry {
        binding,
        visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
        ty: wgpu::BindingType::Buffer {
            ty: wgpu::BufferBindingType::Uniform,
            has_dynamic_offset: false,
            min_binding_size: None,
        },
        count: None,
    }
}

fn storage_entry(binding: u32) -> wgpu::BindGroupLayoutEntry {
    wgpu::BindGroupLayoutEntry {
        binding,
        visibility: wgpu::ShaderStages::FRAGMENT,
        ty: wgpu::BindingType::Buffer {
            ty: wgpu::BufferBindingType::Storage { read_only: true },
            has_dynamic_offset: false,
            min_binding_size: None,
        },
        count: None,
    }
}

fn texture_entry(binding: u32) -> wgpu::BindGroupLayoutEntry {
    wgpu::BindGroupLayoutEntry {
        binding,
        visibility: wgpu::ShaderStages::FRAGMENT,
        ty: wgpu::BindingType::Texture {
            sample_type: wgpu::TextureSampleType::Float { filterable: true },
            view_dimension: wgpu::TextureViewDimension::D2,
            multisampled: false,
        },
        count: None,
    }
}

fn sampler_entry(binding: u32) -> wgpu::BindGroupLayoutEntry {
    wgpu::BindGroupLayoutEntry {
        binding,
        visibility: wgpu::ShaderStages::FRAGMENT,
        ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
        count: None,
    }
}

#[allow(clippy::too_many_arguments)]
fn make_bind(
    device: &wgpu::Device,
    layout: &wgpu::BindGroupLayout,
    globals: &wgpu::Buffer,
    glyph: &wgpu::Texture,
    image: &wgpu::Texture,
    path: &wgpu::Texture,
    sampler: &wgpu::Sampler,
    grads: &wgpu::Buffer,
    mats: &wgpu::Buffer,
) -> wgpu::BindGroup {
    let gv = glyph.create_view(&wgpu::TextureViewDescriptor::default());
    let iv = image.create_view(&wgpu::TextureViewDescriptor::default());
    let pv = path.create_view(&wgpu::TextureViewDescriptor::default());
    device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("fulgurite binds"),
        layout,
        entries: &[
            wgpu::BindGroupEntry { binding: 0, resource: globals.as_entire_binding() },
            wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::TextureView(&gv) },
            wgpu::BindGroupEntry { binding: 2, resource: wgpu::BindingResource::TextureView(&iv) },
            wgpu::BindGroupEntry { binding: 3, resource: wgpu::BindingResource::Sampler(sampler) },
            wgpu::BindGroupEntry { binding: 4, resource: grads.as_entire_binding() },
            wgpu::BindGroupEntry { binding: 5, resource: mats.as_entire_binding() },
            wgpu::BindGroupEntry { binding: 6, resource: wgpu::BindingResource::TextureView(&pv) },
        ],
    })
}

fn make_blit_bind(
    device: &wgpu::Device,
    layout: &wgpu::BindGroupLayout,
    view: &wgpu::TextureView,
    sampler: &wgpu::Sampler,
) -> wgpu::BindGroup {
    device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("fulgurite blit binds"),
        layout,
        entries: &[
            wgpu::BindGroupEntry { binding: 0, resource: wgpu::BindingResource::TextureView(view) },
            wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::Sampler(sampler) },
        ],
    })
}

#[cfg(test)]
mod tests {
    use super::{accept_adapter, surface_formats, vulkan_shows_no_gpu, STORAGE_BUFFERS_NEEDED};
    use wgpu::DeviceType as D;
    use wgpu::TextureFormat as F;

    /// **A surface's frames are written through a non-sRGB format, whatever
    /// it offers** — M96/T96.17 (R-j-gpu-1's sibling). Every offer a surface
    /// can make: a non-sRGB format is taken as it is (the accept direction);
    /// an sRGB-only offer keeps its format and writes through the non-sRGB
    /// view. Red with `None => (default, default)`, the pre-T96.17 rule.
    #[test]
    fn a_surface_writes_through_a_non_srgb_view_whatever_it_offers() {
        let offers: [(&[F], F); 4] = [
            (&[F::Bgra8UnormSrgb, F::Bgra8Unorm], F::Bgra8UnormSrgb),
            (&[F::Rgba8Unorm], F::Rgba8Unorm),
            (&[F::Bgra8UnormSrgb], F::Bgra8UnormSrgb),
            (&[F::Rgba8UnormSrgb, F::Bgra8UnormSrgb], F::Rgba8UnormSrgb),
        ];
        for (offered, default) in offers {
            let (format, view) = surface_formats(offered, default);
            println!("{offered:?}: configured {format:?}, written through {view:?}");
            assert!(offered.contains(&format), "{offered:?}: configured {format:?}, which the surface does not offer");
            assert!(!view.is_srgb(), "{offered:?}: frames written through {view:?}, an sRGB view");
            assert_eq!(view, format.remove_srgb_suffix(), "{offered:?}: {view:?} is not a view of {format:?}");
        }
    }

    #[test]
    fn an_adapter_with_no_fragment_storage_buffers_is_refused() {
        // M92/T92.55 (R-g-mob-10): GLES 3.0 and WebGL2 have none; the
        // shapes pipeline binds two. Refused for every device type, and
        // the accept direction at the default limits.
        let gles = wgpu::Limits::downlevel_webgl2_defaults();
        let one = wgpu::Limits { max_storage_buffers_per_shader_stage: 1, ..wgpu::Limits::default() };
        for device in [D::DiscreteGpu, D::IntegratedGpu, D::Cpu] {
            let none = accept_adapter(device, &gles, true);
            let short = accept_adapter(device, &one, true);
            let enough = accept_adapter(device, &wgpu::Limits::default(), true);
            println!(
                "{device:?}: {} storage buffers {none:?}, 1 {short:?}, {} {enough:?} (need {STORAGE_BUFFERS_NEEDED})",
                gles.max_storage_buffers_per_shader_stage,
                wgpu::Limits::default().max_storage_buffers_per_shader_stage
            );
            assert!(none.is_err(), "{device:?} with no fragment storage buffers was accepted");
            assert!(short.is_err(), "{device:?} with one fragment storage buffer was accepted");
            assert!(enough.is_ok(), "{device:?} at the default limits was refused");
        }
    }

    /// M51 (R9-F6): every device type wgpu defines, under `Auto` (a CPU
    /// adapter not acceptable) and under `Gpu` (acceptable), with the
    /// expected answer written down.
    #[test]
    fn a_cpu_adapter_is_not_a_gpu_under_auto() {
        let table = [
            (D::DiscreteGpu, false, true),
            (D::IntegratedGpu, false, true),
            (D::VirtualGpu, false, true),
            (D::Other, false, true),
            (D::Cpu, false, false),
            (D::DiscreteGpu, true, true),
            (D::IntegratedGpu, true, true),
            (D::VirtualGpu, true, true),
            (D::Other, true, true),
            (D::Cpu, true, true),
        ];
        let mut wrong = Vec::new();
        for (device, accept_cpu, want) in table {
            let got = accept_adapter(device, &wgpu::Limits::default(), accept_cpu);
            println!("{device:?}, accept_cpu {accept_cpu}: {got:?} (want accepted: {want})");
            if got.is_ok() != want {
                wrong.push((device, accept_cpu));
            }
        }
        assert!(wrong.is_empty(), "wrong answers: {wrong:?}");
    }

    /// **M93/T93.2 (R-g-close-70): what a Vulkan-only look decides.** Only
    /// a list of adapters every one of which `Auto` refuses stops the
    /// other back ends from starting; an empty list (no Vulkan driver) and
    /// any usable adapter open every back end as before. The live half,
    /// that the refusal on a CPU-only machine starts no GL, is
    /// `fulgurite-winit`'s `tests/cpu_adapter.rs`.
    #[test]
    fn only_a_list_of_cpu_rasterisers_starts_no_other_back_end() {
        let ok = wgpu::Limits::default();
        let gles30 = wgpu::Limits { max_storage_buffers_per_shader_stage: 0, ..wgpu::Limits::default() };
        let rows: [(&[(D, &wgpu::Limits)], bool); 6] = [
            (&[], false),
            (&[(D::Cpu, &ok)], true),
            (&[(D::Cpu, &ok), (D::Cpu, &ok)], true),
            (&[(D::Cpu, &ok), (D::DiscreteGpu, &ok)], false),
            (&[(D::IntegratedGpu, &ok)], false),
            // A GPU the shapes pipeline cannot run on is no GPU here either.
            (&[(D::Cpu, &ok), (D::IntegratedGpu, &gles30)], true),
        ];
        for (list, want) in rows {
            let got = vulkan_shows_no_gpu(list.iter().copied());
            let types: Vec<D> = list.iter().map(|(t, _)| *t).collect();
            println!("Vulkan lists {types:?}: no GPU {got} (want {want})");
            assert_eq!(got, want, "Vulkan listed {types:?}");
        }
    }
}
