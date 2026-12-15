//! A second [`Renderer`], and a useful one — `docs/plan-capabilities.md`
//! T15.12.
//!
//! # Why this exists
//!
//! It was written under T15.12 as an argument that a GPU backend was
//! not yet needed, on the ground that the software canvas renders a
//! live tally frame in 0.54 ms of a 16 ms budget
//! (`docs/results-competitive.md`).
//!
//! **That argument was wrong, and the GPU backend now exists**
//! (`fulgurite-wgpu`, `docs/results-gpu.md`). The 0.54 ms was
//! measured on a 0.23 megapixel window, and resolution is the one
//! variable a CPU rasteriser is most sensitive to: swept, it is ~2.7 ms
//! per megapixel and a 4K redraw is over budget
//! (`docs/results-raster-scaling.md`).
//!
//! What survives is the *other* thing this renderer was for, which
//! turned out to be the useful half: it proves [`Renderer`] admits a
//! second implementation — so the GPU backend was bounded work — and it
//! is useful on its own, for export, print, and documentation
//! screenshots that stay sharp. It handles the **whole** command
//! vocabulary, and since M51/T51.6 `tests/svg.rs` checks that
//! mechanically rather than by listing: its `kind` matches every `Cmd`
//! variant with no wildcard, so a new command does not compile there
//! until it has a sample, and each sample must emit its own element.
//! (Until then the test drew seven kinds, no border and no glass, and
//! both arms could emit nothing with the suite green — R9-F10.)
//!
//! It is also the first renderer here that is not a rasteriser at all,
//! which is a stronger test of the seam than a second rasteriser would
//! have been.
// Writes to a `String` and a thread-local's `try_with` answer a `Result`
// nobody can act on; this module dispatches nothing, so the crate's
// `let_underscore_must_use` deny (M97/T97.9) is not for it.
#![allow(clippy::let_underscore_must_use)]

use core::fmt::Write;

use fulgurite::display::{Cmd, Color, GradAxis, GradKind, ImageId, PathEl, Rect, Renderer, Scene, Stops};
use fulgurite::retain::Damage;

/// Renders a frame to SVG.
// bound: one document, made per render and taken by the caller
pub struct Svg {
    /// The document so far.
    out: String,
    /// How many clip scopes are open, so they can be closed.
    clips: usize,
    /// The next `<clipPath>` id, counted up and never down. It is not
    /// the depth: two sibling clips open at the same depth, and an id
    /// taken from the depth wrote both as `c0`, so the second group
    /// resolved `url(#c0)` to the first's rect (M91/R-l-8).
    clip_ids: usize,
    /// Gradient definitions, which SVG requires up front.
    defs: String,
    grads: usize,
}

impl Default for Svg {
    fn default() -> Self {
        Self::new()
    }
}

impl Svg {
    pub fn new() -> Self {
        Svg { out: String::new(), clips: 0, clip_ids: 0, defs: String::new(), grads: 0 }
    }

    /// The finished document.
    pub fn finish(self) -> String {
        self.out
    }

    fn colour(c: Color) -> String {
        // `rgba()` rather than hex plus fill-opacity: one attribute, and
        // every SVG renderer since 2016 takes it.
        format!("rgba({},{},{},{:.3})", c.0, c.1, c.2, c.3 as f32 / 255.0)
    }

    /// A `<linearGradient>` or, since M82/T82.2, a `<radialGradient>`.
    ///
    /// Both are written in **user space** from [`GradAxis`]. A linear
    /// one's endpoints are the canvas's t = 0 and t = 1, on the box's
    /// extreme corners along the axis (M91/R-l-9). A radial is written in **user space** (`cx`, `cy`, `r` in px, from
    /// [`GradAxis`], the canvas's own formula): in object-bounding-box
    /// units SVG scales `r` by the box's normalised diagonal, so a
    /// non-square rect would draw an ellipse where the canvas draws a
    /// circle reaching the farthest corner.
    fn gradient_def(&mut self, rect: Rect, stops: Stops, kind: GradKind, geom: [f32; 3]) -> String {
        let id = format!("g{}", self.grads);
        self.grads += 1;
        let close = match kind {
            GradKind::Linear => {
                // The canvas's own axis: from the rect's centre along
                // the unit direction, `span` long, so t = 0 and t = 1
                // fall on the box's extreme corners. Written in user
                // space, as the radial is: in bounding-box units the
                // vector was the inscribed unit diameter, which
                // compressed a diagonal toward the centre (t = 0.146 at
                // the start on a square at 45°) and skewed the isolines
                // of a non-square box (M91/R-l-9).
                let [ux, uy, span, _] = GradAxis::new(rect, kind, geom).uv();
                let (cx, cy) = ((rect[0] + rect[2]) / 2.0, (rect[1] + rect[3]) / 2.0);
                let (hx, hy) = (ux * span / 2.0, uy * span / 2.0);
                let (x1, y1, x2, y2) = (cx - hx, cy - hy, cx + hx, cy + hy);
                let _ = write!(
                    self.defs,
                    r#"<linearGradient id="{id}" gradientUnits="userSpaceOnUse" x1="{x1:.2}" y1="{y1:.2}" x2="{x2:.2}" y2="{y2:.2}">"#
                );
                "</linearGradient>"
            }
            GradKind::Radial => {
                let [cx, cy, r, _] = GradAxis::new(rect, kind, geom).uv();
                let _ = write!(
                    self.defs,
                    r#"<radialGradient id="{id}" gradientUnits="userSpaceOnUse" cx="{cx:.2}" cy="{cy:.2}" r="{r:.2}">"#
                );
                "</radialGradient>"
            }
        };
        for k in 0..(stops.len as usize).min(fulgurite::display::MAX_STOPS) {
            let _ = write!(
                self.defs,
                r#"<stop offset="{:.3}" stop-color="{}"/>"#,
                // The offset, not the byte: `{:.3}` ignores precision on an
                // integer, so `at[k]` here would write `offset="51"` for 0.2
                // (M82/T82.1).
                stops.offset(k),
                Self::colour(stops.color[k])
            );
        }
        self.defs.push_str(close);
        id
    }

    /// Open a `<g>` clipped to `rect`, for a `PushClip`, for a shader
    /// bracket (M83/T83.3), which draw their contents the same way here,
    /// and around each text run (M91/R-l-40).
    fn open_clip(&mut self, body: &mut String, rect: Rect) {
        let id = format!("c{}", self.clip_ids);
        self.clip_ids += 1;
        let _ = write!(
            self.defs,
            r#"<clipPath id="{id}"><rect x="{:.2}" y="{:.2}" width="{:.2}" height="{:.2}"/></clipPath>"#,
            rect[0],
            rect[1],
            rect[2] - rect[0],
            rect[3] - rect[1]
        );
        let _ = write!(body, r#"<g clip-path="url(#{id})">"#);
        self.clips += 1;
    }

    /// Close the innermost group, never below zero.
    fn close_clip(&mut self, body: &mut String) {
        if self.clips > 0 {
            body.push_str("</g>");
            self.clips -= 1;
        }
    }

    /// XML-escape text. Without this a label containing `&` or `<`
    /// produces a document no parser will open — which is the kind of
    /// failure that shows up in someone else's tool, days later.
    ///
    /// **A character XML 1.0 forbids is dropped** (M94d, R-h-close-54):
    /// the C0 controls but tab, LF and CR, and U+FFFE and U+FFFF, which no
    /// escape can carry, since a character reference to one is not
    /// well-formed either. A pasted vertical tab used to make the whole
    /// export unparseable. It is dropped rather than replaced, so the text
    /// on either side of it is written as it was typed.
    fn escape(s: &str) -> String {
        let mut out = String::with_capacity(s.len());
        // line-break: an escape writes text out; XML keeps `\t`, `\n` and `\r` as themselves, and splits nothing.
        for c in s.chars() {
            match c {
                '<' => out.push_str("&lt;"),
                '>' => out.push_str("&gt;"),
                '&' => out.push_str("&amp;"),
                '"' => out.push_str("&quot;"),
                '\t' | '\n' | '\r' => out.push(c),
                '\u{0}'..='\u{1F}' | '\u{FFFE}' | '\u{FFFF}' => {}
                _ => out.push(c),
            }
        }
        out
    }
}

/// **A document has no partial form** (M92/T92.46): any damage rewrites
/// the whole of it, which over-draws and is still the frame, and no
/// damage leaves the document as it stands. The scene's page becomes a
/// rect under everything. Its image store and its text painter are not
/// read: an image is written as a labelled placeholder and text as
/// `<text>`, for the viewer's own face.
impl Renderer for Svg {
    fn render_scene(&mut self, scene: Scene<'_>) {
        if scene.damage == Damage::None {
            return;
        }
        let (list, width, height) = (scene.list, scene.width, scene.height);
        let mut body = String::new();
        self.defs.clear();
        self.clips = 0;
        self.clip_ids = 0;
        if let Some(page) = scene.page {
            let _ = write!(body, r#"<rect width="{width}" height="{height}" fill="{}"/>"#, Self::colour(page));
        }

        for c in &list.cmds {
            match c {
                Cmd::Rect { rect, color } => {
                    let _ = write!(
                        body,
                        r#"<rect x="{:.2}" y="{:.2}" width="{:.2}" height="{:.2}" fill="{}"/>"#,
                        rect[0],
                        rect[1],
                        rect[2] - rect[0],
                        rect[3] - rect[1],
                        Self::colour(*color)
                    );
                }
                Cmd::RoundedRect { rect, color, radius } => {
                    let _ = write!(
                        body,
                        r#"<rect x="{:.2}" y="{:.2}" width="{:.2}" height="{:.2}" rx="{radius:.2}" fill="{}"/>"#,
                        rect[0],
                        rect[1],
                        rect[2] - rect[0],
                        rect[3] - rect[1],
                        Self::colour(*color)
                    );
                }
                Cmd::StrokedRect { rect, color, radius, width } => {
                    // SVG strokes are *centred* on the path and ours is
                    // inset, so the path is inset by half the width and
                    // the radius follows it. Painting the box edge at
                    // full width instead would put half the border
                    // outside the node, which is the difference between
                    // a border and a focus ring.
                    //
                    // **A border that fills its box is written as a
                    // filled rect** (M91/R-l-36). Both rasterisers clamp
                    // the border to half the box's smaller side and
                    // fill (`stroke_rounded_within` in `software.rs`, R-close-6). Sized
                    // `side - width`, the path here reached zero at a
                    // width equal to the smaller side, and SVG does not
                    // render a rect with a zero side at all.
                    let (bw_max, bh_max) = ((rect[2] - rect[0]) / 2.0, (rect[3] - rect[1]) / 2.0);
                    let bw = width.min(bw_max).min(bh_max);
                    if bw > 0.0 && (bw >= bw_max || bw >= bh_max) {
                        let _ = write!(
                            body,
                            r#"<rect x="{:.2}" y="{:.2}" width="{:.2}" height="{:.2}" rx="{:.2}" fill="{}"/>"#,
                            rect[0],
                            rect[1],
                            rect[2] - rect[0],
                            rect[3] - rect[1],
                            radius.min(bw_max).min(bh_max).max(0.0),
                            Self::colour(*color)
                        );
                        continue;
                    }
                    let h = width / 2.0;
                    let _ = write!(
                        body,
                        r#"<rect x="{:.2}" y="{:.2}" width="{:.2}" height="{:.2}" rx="{:.2}" fill="none" stroke="{}" stroke-width="{width:.2}"/>"#,
                        rect[0] + h,
                        rect[1] + h,
                        (rect[2] - rect[0] - width).max(0.0),
                        (rect[3] - rect[1] - width).max(0.0),
                        (radius - h).max(0.0),
                        Self::colour(*color)
                    );
                }
                // `offset` is the caster's place; an outset rect has no
                // skipped interior for it to decide (M102/T102.9).
                Cmd::Shadow { rect, color, radius, spread, offset: _ } => {
                    // No blur filter: a filter per shadow is expensive
                    // to render and the canvas's own shadow is one SDF
                    // pass. A soft edge as a translucent outset rect is
                    // close enough for an export and honest about being
                    // an approximation.
                    let _ = write!(
                        body,
                        r#"<rect x="{:.2}" y="{:.2}" width="{:.2}" height="{:.2}" rx="{:.2}" fill="{}" opacity="0.35"/>"#,
                        rect[0] - spread,
                        rect[1] - spread,
                        (rect[2] - rect[0]) + spread * 2.0,
                        (rect[3] - rect[1]) + spread * 2.0,
                        radius + spread,
                        Self::colour(*color)
                    );
                }
                // `line_height` is named and ignored: an SVG `<text>` is
                // one line, so there is no second line to pitch (M80/T80.1).
                //
                // **Clipped to its rect** (M91/R-l-40): `Cmd::Text`'s
                // contract since D11 is that a renderer draws the run
                // clipped to `rect`, and both rasterisers do. A bare
                // `<text>` showed a long label in a narrow box whole in
                // the export, where the screen cuts it.
                //
                // **The alignment is SVG's `text-anchor`** (M63/T63.3), from
                // the rect's left, middle or right; `Start` writes no
                // attribute, so an export that sets nothing is byte for byte
                // what it was. It anchors the run's advance, where the
                // rasterisers place its ink: an export is not a pixel copy.
                // **The decoration is SVG's `text-decoration`** (M64/T64.12);
                // none writes no attribute.
                Cmd::Text { rect, text, size, weight, line_height: _, look, color } => {
                    self.open_clip(&mut body, *rect);
                    let deco = match look.decoration() {
                        fulgurite::style::TextDecoration::None => "",
                        fulgurite::style::TextDecoration::Underline => r#" text-decoration="underline""#,
                        fulgurite::style::TextDecoration::LineThrough => r#" text-decoration="line-through""#,
                    };
                    let (x, anchor) = match look.align() {
                        fulgurite::style::TextAlign::Start => (rect[0], ""),
                        fulgurite::style::TextAlign::Center => ((rect[0] + rect[2]) / 2.0, r#" text-anchor="middle""#),
                        fulgurite::style::TextAlign::End => (rect[2], r#" text-anchor="end""#),
                    };
                    let _ = write!(
                        body,
                        r#"<text x="{:.2}" y="{:.2}" font-size="{size:.2}" font-weight="{weight:.0}" fill="{}"{anchor}{deco} xml:space="preserve">{}</text>"#,
                        x,
                        // SVG positions text on its baseline; the
                        // command's rect is its box, so the baseline is
                        // approximated at 0.8 of the size down.
                        rect[1] + size * 0.8,
                        Self::colour(*color),
                        Self::escape(list.str_of(*text))
                    );
                    self.close_clip(&mut body);
                }
                Cmd::Line { a, b, width: w, color } => {
                    let _ = write!(
                        body,
                        r#"<line x1="{:.2}" y1="{:.2}" x2="{:.2}" y2="{:.2}" stroke="{}" stroke-width="{w:.2}" stroke-linecap="round"/>"#,
                        a.x,
                        a.y,
                        b.x,
                        b.y,
                        Self::colour(*color)
                    );
                }
                Cmd::Gradient { rect, stops, kind, geom, corner } => {
                    let id = self.gradient_def(*rect, *stops, *kind, *geom);
                    // The corner as `rx`, as a `RoundedRect` writes it, and
                    // only when there is one, so a square gradient's
                    // element is what it was before M82/T82.2.
                    let rx = if *corner > 0.0 { format!(r#" rx="{corner:.2}""#) } else { String::new() };
                    let _ = write!(
                        body,
                        r#"<rect x="{:.2}" y="{:.2}" width="{:.2}" height="{:.2}"{rx} fill="url(#{id})"/>"#,
                        rect[0],
                        rect[1],
                        rect[2] - rect[0],
                        rect[3] - rect[1]
                    );
                }
                Cmd::Image { rect, id, tint, frame } => {
                    // A placeholder with the id and the frame, not the
                    // pixels: this renderer has no `ImageSource` and
                    // inventing one would embed a base64 payload nobody
                    // asked for. An exporter that wants images resolves
                    // them itself, at `data-frame` (M84/T84.2).
                    let ImageId(n) = id;
                    let _ = write!(
                        body,
                        r#"<rect x="{:.2}" y="{:.2}" width="{:.2}" height="{:.2}" fill="{}" data-image="{n}" data-frame="{frame}"/>"#,
                        rect[0],
                        rect[1],
                        rect[2] - rect[0],
                        rect[3] - rect[1],
                        Self::colour(*tint)
                    );
                }
                Cmd::Glass { rect, radius, material } => {
                    // **SVG has a real Gaussian blur and this does not
                    // use it.** `feGaussianBlur` with `BackgroundImage`
                    // as its input was removed from the spec and no
                    // browser implements it, so a faithful export would
                    // need the backdrop rasterised into the document —
                    // pixels this renderer deliberately does not have
                    // (see the image arm above). The degraded panel is
                    // the honest answer, and it carries `data-blur` so
                    // an exporter that *can* resolve a backdrop knows
                    // what was asked for.
                    let (blur, tint) = (material.blur, material.tint);
                    let a = tint.3.max(fulgurite::display::GLASS_FALLBACK_ALPHA);
                    let _ = write!(
                        body,
                        r#"<rect x="{:.2}" y="{:.2}" width="{:.2}" height="{:.2}" rx="{:.2}" fill="{}" data-blur="{:.2}"/>"#,
                        rect[0],
                        rect[1],
                        rect[2] - rect[0],
                        rect[3] - rect[1],
                        radius,
                        Self::colour(Color(tint.0, tint.1, tint.2, a)),
                        blur
                    );
                }
                Cmd::Path { els, fill, stroke, width, .. } => {
                    // The elements are already through the path's
                    // transform (`DisplayList::path`), so `d` is in user
                    // space with no transform attribute (M82/T82.5).
                    // Round joins and caps, non-zero: what both
                    // rasterisers draw.
                    let (at, n) = (els.0 as usize, els.1 as usize);
                    let Some(els) = list.paths.get(at..at + n) else { continue };
                    let mut d = String::new();
                    for e in els {
                        let (k, ps) = e.points();
                        let op = match e {
                            PathEl::Move(_) => "M",
                            PathEl::Line(_) => "L",
                            PathEl::Quad(..) => "Q",
                            PathEl::Cubic(..) => "C",
                            PathEl::Close => "Z",
                        };
                        d.push_str(op);
                        for p in &ps[..k] {
                            let _ = write!(d, "{:.2} {:.2} ", p.x, p.y);
                        }
                    }
                    let paint = |c: Color| if c.3 == 0 { "none".to_string() } else { Self::colour(c) };
                    let _ = write!(
                        body,
                        r#"<path d="{}" fill="{}" fill-rule="nonzero" stroke="{}" stroke-width="{width:.2}" stroke-linejoin="round" stroke-linecap="round"/>"#,
                        d.trim_end(),
                        paint(*fill),
                        paint(*stroke)
                    );
                }
                Cmd::PushClip { rect } => self.open_clip(&mut body, *rect),
                Cmd::PopClip => self.close_clip(&mut body),
                // **A shader bracket is a `clipPath` group** (M83/T83.3):
                // SVG runs no WGSL, so the document carries the fallback
                // recorded inside the bracket, clipped to the shader's rect,
                // as the software canvas draws it.
                #[cfg(fulgurite_shader)]
                Cmd::Shader { rect, .. } => self.open_clip(&mut body, *rect),
                #[cfg(fulgurite_shader)]
                Cmd::ShaderEnd => self.close_clip(&mut body),
            }
        }
        // An unbalanced list must still produce a parseable document —
        // `tests/paint_containment.rs` forbids one, but a renderer must
        // not trust that, exactly as the canvas does not.
        for _ in 0..self.clips {
            body.push_str("</g>");
        }
        self.clips = 0;

        // take: the document is the export's output, built whole once per render
        self.out = format!(
            r#"<svg xmlns="http://www.w3.org/2000/svg" width="{width}" height="{height}" viewBox="0 0 {width} {height}"><defs>{}</defs>{body}</svg>"#,
            self.defs
        );
    }
}
