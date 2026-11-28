//! A painter that forwards **every** `Painter` method to the one it wraps
//! — M92/T92.63's probe for R-g-frame-6, the wrapper `--bin paint_sink`
//! stacks three deep. `P` is `dyn Painter` for the stack the host builds
//! today (one indirect call per layer) and a concrete type for the
//! statically composed one the finding proposes. It does no work of its
//! own, so the two stacks differ in **the indirect calls alone**: what
//! devirtualising the three wrappers could save at most.
//!
//! **Every method, the provided ones included** (M64/T64.0). Until then
//! it overrode the nine required methods and inherited all eleven
//! provided ones — `Deferring`'s shape, which `AGENT.md` warns of: an
//! inherited `line` is a no-op on the wrapper and an inherited `gradient`
//! a flat fill. The bench paints only rects and text, so it measured what
//! it claimed, but the next arm that painted a line through it would have
//! measured a frame that drew none. `benches/tests/paint_sink.rs` holds it
//! to `crates/fulgurite/tests/support/every_command.rs`, the check
//! `Deferring` is held to.

use fulgurite::desc::Point;
use fulgurite::display::{Affine, Color, GradShape, ImageId, Material, PathEl, PathPaint, Painter, Rect, Stops};
use fulgurite::style::{Fill, TextAlign};

/// The forwarder; see the module.
pub struct Fwd<'a, P: Painter + ?Sized>(pub &'a mut P);

impl<P: Painter + ?Sized> Painter for Fwd<'_, P> {
    // ---- required -------------------------------------------------------
    fn rect(&mut self, rect: Rect, color: Color) {
        self.0.rect(rect, color)
    }
    fn text_spaced(&mut self, rect: Rect, s: &str, size: f32, weight: f32, line_height: u8, align: TextAlign, color: Color) {
        self.0.text_spaced(rect, s, size, weight, line_height, align, color)
    }
    fn rounded_rect(&mut self, rect: Rect, color: Color, radius: f32) {
        self.0.rounded_rect(rect, color, radius)
    }
    fn shadow(&mut self, rect: Rect, radius: f32, spread: f32, offset: Option<Point>, color: Color) {
        self.0.shadow(rect, radius, spread, offset, color)
    }
    fn stroked_rect(&mut self, rect: Rect, color: Color, radius: f32, width: f32) {
        self.0.stroked_rect(rect, color, radius, width)
    }
    fn push_clip(&mut self, rect: Rect) {
        self.0.push_clip(rect)
    }
    fn pop_clip(&mut self) {
        self.0.pop_clip()
    }
    fn fills(&self) -> &[Fill] {
        self.0.fills()
    }
    fn path(&mut self, els: &[PathEl], xf: Affine, paint: PathPaint) {
        self.0.path(els, xf, paint)
    }
    // ---- provided, each forwarded rather than inherited ----------------
    fn text_weighted(&mut self, rect: Rect, s: &str, size: f32, weight: f32, color: Color) {
        self.0.text_weighted(rect, s, size, weight, color)
    }
    fn text(&mut self, rect: Rect, s: &str, size: f32, color: Color) {
        self.0.text(rect, s, size, color)
    }
    fn line(&mut self, a: Point, b: Point, width: f32, color: Color) {
        self.0.line(a, b, width, color)
    }
    fn gradient(&mut self, rect: Rect, stops: Stops, shape: GradShape, corner: f32) {
        self.0.gradient(rect, stops, shape, corner)
    }
    fn image(&mut self, rect: Rect, id: ImageId, tint: Color, frame: u32) {
        self.0.image(rect, id, tint, frame)
    }
    fn glass(&mut self, rect: Rect, radius: f32, material: Material) {
        self.0.glass(rect, radius, material)
    }
    #[cfg(fulgurite_shader)]
    fn shader(&mut self, rect: Rect, id: fulgurite::display::ShaderId, uniforms: &[u8]) {
        self.0.shader(rect, id, uniforms)
    }
    #[cfg(fulgurite_shader)]
    fn shader_end(&mut self) {
        self.0.shader_end()
    }
    fn clip_bounds(&self) -> Option<Rect> {
        self.0.clip_bounds()
    }
    fn defer(&mut self, i: u32, fade: u8) -> bool {
        self.0.defer(i, fade)
    }
    fn in_arena(&mut self, at: Option<(u32, u64)>) {
        self.0.in_arena(at)
    }
}
