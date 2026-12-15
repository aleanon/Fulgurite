//! **Every float a command carries, swept** — M98/T98.33 (R-m-shell-3,
//! R-m-gpu-4, Q11). Shared by `fulgurite-shell/tests/nonfinite.rs` (the
//! canvas alone), `fulgurite-wgpu/tests/parity.rs` (each backend alone, and
//! the two against each other) and `fulgurite-device/tests/parity.rs`
//! (`Band`), through `#[path]`.
//!
//! [`each_float`] is an exhaustive match whose patterns name every field
//! with no `..`: `Cmd` is not `#[non_exhaustive]`, so a new command, or a
//! new float field on one, does not compile here until it is decided. A
//! path's points and a shader's uniforms live in the list's pools, not in
//! the command, and are not swept.
#![allow(dead_code)]

use fulgurite::display::{Cmd, Color, DisplayList, GradKind, ImageId, Material, PathEl, PathPaint, Stops, AFFINE_IDENTITY};
use fulgurite::Point;

/// The values Q11 says draw nothing.
pub const NON_FINITE: [(&str, f32); 3] = [("NaN", f32::NAN), ("inf", f32::INFINITY), ("-inf", f32::NEG_INFINITY)];

/// Finite but odd: the backends are held to each other there, not to zero.
pub const ODD: [(&str, f32); 2] = [("-40", -40.0), ("1e9", 1.0e9)];

pub const INK: Color = Color(30, 40, 160, 255);

/// One list per command kind; `at` is the index of the command swept. A
/// clip and a shader bracket hold a rect over the whole surface, so what
/// the bracket admits is what inks.
pub struct Base {
    pub name: &'static str,
    pub list: DisplayList,
    pub at: usize,
}

fn star() -> Vec<PathEl> {
    let mut v = Vec::new();
    for i in 0..10 {
        let a = -core::f32::consts::FRAC_PI_2 + i as f32 * core::f32::consts::PI / 5.0;
        let r = if i % 2 == 0 { 40.0 } else { 18.0 };
        let q = Point { x: 90.0 + r * a.cos(), y: 70.0 + r * a.sin() };
        v.push(if i == 0 { PathEl::Move(q) } else { PathEl::Line(q) });
    }
    v.push(PathEl::Close);
    v
}

/// The bases, each inking on its own when finite (each caller asserts
/// that before the sweep counts). `kinds` filters by name, for a raster
/// that carries fewer commands.
pub fn bases(image: ImageId, kinds: &[&str]) -> Vec<Base> {
    let r = [40.0, 30.0, 140.0, 90.0];
    let all = [0.0, 0.0, 4000.0, 4000.0];
    let mut v = Vec::new();
    let mut one = |name: &'static str, cmd: Cmd| {
        let mut list = DisplayList::new();
        list.cmds.push(cmd);
        v.push(Base { name, list, at: 0 });
    };
    one("Rect", Cmd::Rect { rect: r, color: INK });
    one("RoundedRect", Cmd::RoundedRect { rect: r, color: INK, radius: 12.0 });
    one("StrokedRect", Cmd::StrokedRect { rect: r, color: INK, radius: 6.0, width: 4.0 });
    one("Shadow", Cmd::Shadow { rect: r, color: Color(0, 0, 0, 120), radius: 8.0, spread: 10.0, offset: Default::default() });
    one("Line", Cmd::Line { a: Point { x: 20.0, y: 100.0 }, b: Point { x: 210.0, y: 160.0 }, width: 3.0, color: INK });
    one(
        "Gradient",
        Cmd::Gradient {
            rect: r,
            stops: Stops::two(INK, Color(200, 40, 40, 255)),
            kind: GradKind::Radial,
            geom: [0.5, 0.5, 0.7],
            corner: 8.0,
        },
    );
    one("Image", Cmd::Image { rect: r, id: image, tint: Color(255, 255, 255, 255), frame: 0 });
    one(
        "Glass",
        Cmd::Glass { rect: r, radius: 10.0, material: Material { tint: Color(20, 30, 90, 140), rim: 2.0, ..Material::FROSTED } },
    );
    let mut text = DisplayList::new();
    text.text_weighted([20.0, 20.0, 220.0, 60.0], "Ab Ab", 24.0, 700.0, INK);
    v.push(Base { name: "Text", list: text, at: 0 });
    let mut path = DisplayList::new();
    path.path(&star(), AFFINE_IDENTITY, PathPaint { fill: INK, stroke: Color(200, 40, 40, 255), width: 3.0 });
    v.push(Base { name: "Path", list: path, at: 0 });
    let mut clip = DisplayList::new();
    clip.cmds.push(Cmd::PushClip { rect: all });
    clip.cmds.push(Cmd::Rect { rect: all, color: INK });
    clip.cmds.push(Cmd::PopClip);
    v.push(Base { name: "PushClip", list: clip, at: 0 });
    #[cfg(fulgurite_shader)]
    {
        // An id no backend knows: both draw the fallback inside the
        // bracket's rect, which is what the sweep moves.
        let mut sh = DisplayList::new();
        sh.cmds.push(Cmd::Shader { rect: all, id: fulgurite::display::ShaderId(0xfffe), uniforms: (0, 0) });
        sh.cmds.push(Cmd::Rect { rect: all, color: INK });
        sh.cmds.push(Cmd::ShaderEnd);
        v.push(Base { name: "Shader", list: sh, at: 0 });
    }
    v.retain(|b| kinds.is_empty() || kinds.contains(&b.name));
    v
}

/// `c` with each of its float fields set to `v` in turn, named
/// `Kind.field`. Exhaustive, every field named, no `..`.
pub fn each_float(c: Cmd, v: f32) -> Vec<(String, Cmd)> {
    let mut out = Vec::new();
    let mut put = |name: String, c: Cmd| out.push((name, c));
    let rects = |rect: [f32; 4]| -> Vec<(usize, [f32; 4])> {
        (0..4).map(|i| {
            let mut r = rect;
            r[i] = v;
            (i, r)
        })
        .collect()
    };
    match c {
        Cmd::Rect { rect, color } => {
            for (i, r) in rects(rect) {
                put(format!("Rect.rect[{i}]"), Cmd::Rect { rect: r, color });
            }
        }
        Cmd::Text { rect, text, size, weight, line_height, look, color } => {
            for (i, r) in rects(rect) {
                put(format!("Text.rect[{i}]"), Cmd::Text { rect: r, text, size, weight, line_height, look, color });
            }
            put("Text.size".into(), Cmd::Text { rect, text, size: v, weight, line_height, look, color });
            put("Text.weight".into(), Cmd::Text { rect, text, size, weight: v, line_height, look, color });
        }
        Cmd::RoundedRect { rect, color, radius } => {
            for (i, r) in rects(rect) {
                put(format!("RoundedRect.rect[{i}]"), Cmd::RoundedRect { rect: r, color, radius });
            }
            put("RoundedRect.radius".into(), Cmd::RoundedRect { rect, color, radius: v });
        }
        Cmd::StrokedRect { rect, color, radius, width } => {
            for (i, r) in rects(rect) {
                put(format!("StrokedRect.rect[{i}]"), Cmd::StrokedRect { rect: r, color, radius, width });
            }
            put("StrokedRect.radius".into(), Cmd::StrokedRect { rect, color, radius: v, width });
            put("StrokedRect.width".into(), Cmd::StrokedRect { rect, color, radius, width: v });
        }
        Cmd::Shadow { rect, color, radius, spread, offset } => {
            for (i, r) in rects(rect) {
                put(format!("Shadow.rect[{i}]"), Cmd::Shadow { rect: r, color, radius, spread, offset });
            }
            put("Shadow.radius".into(), Cmd::Shadow { rect, color, radius: v, spread, offset });
            put("Shadow.spread".into(), Cmd::Shadow { rect, color, radius, spread: v, offset });
            put("Shadow.offset.x".into(), Cmd::Shadow { rect, color, radius, spread, offset: Point { x: v, y: offset.y } });
            put("Shadow.offset.y".into(), Cmd::Shadow { rect, color, radius, spread, offset: Point { x: offset.x, y: v } });
        }
        Cmd::Line { a, b, width, color } => {
            put("Line.a.x".into(), Cmd::Line { a: Point { x: v, y: a.y }, b, width, color });
            put("Line.a.y".into(), Cmd::Line { a: Point { x: a.x, y: v }, b, width, color });
            put("Line.b.x".into(), Cmd::Line { a, b: Point { x: v, y: b.y }, width, color });
            put("Line.b.y".into(), Cmd::Line { a, b: Point { x: b.x, y: v }, width, color });
            put("Line.width".into(), Cmd::Line { a, b, width: v, color });
        }
        Cmd::Gradient { rect, stops, kind, geom, corner } => {
            for (i, r) in rects(rect) {
                put(format!("Gradient.rect[{i}]"), Cmd::Gradient { rect: r, stops, kind, geom, corner });
            }
            for i in 0..3 {
                let mut g = geom;
                g[i] = v;
                put(format!("Gradient.geom[{i}]"), Cmd::Gradient { rect, stops, kind, geom: g, corner });
            }
            put("Gradient.corner".into(), Cmd::Gradient { rect, stops, kind, geom, corner: v });
        }
        Cmd::Image { rect, id, tint, frame } => {
            for (i, r) in rects(rect) {
                put(format!("Image.rect[{i}]"), Cmd::Image { rect: r, id, tint, frame });
            }
        }
        Cmd::Glass { rect, radius, material } => {
            for (i, r) in rects(rect) {
                put(format!("Glass.rect[{i}]"), Cmd::Glass { rect: r, radius, material });
            }
            put("Glass.radius".into(), Cmd::Glass { rect, radius: v, material });
            let Material { blur, tint, rim, refraction, specular, light, shadow, morph_x, morph_y, adapt, tint_over_light, dispersion, saturation } =
                material;
            let m = |blur, rim, refraction, specular, light| Material {
                blur,
                tint,
                rim,
                refraction,
                specular,
                light,
                shadow,
                morph_x,
                morph_y,
                adapt,
                tint_over_light,
                dispersion,
                saturation,
            };
            put("Glass.material.blur".into(), Cmd::Glass { rect, radius, material: m(v, rim, refraction, specular, light) });
            put("Glass.material.rim".into(), Cmd::Glass { rect, radius, material: m(blur, v, refraction, specular, light) });
            put("Glass.material.refraction".into(), Cmd::Glass { rect, radius, material: m(blur, rim, v, specular, light) });
            put("Glass.material.specular".into(), Cmd::Glass { rect, radius, material: m(blur, rim, refraction, v, light) });
            put("Glass.material.light".into(), Cmd::Glass { rect, radius, material: m(blur, rim, refraction, specular, v) });
        }
        Cmd::PushClip { rect } => {
            for (i, r) in rects(rect) {
                put(format!("PushClip.rect[{i}]"), Cmd::PushClip { rect: r });
            }
        }
        Cmd::PopClip => {}
        Cmd::Path { rect, els, fill, stroke, width } => {
            for (i, r) in rects(rect) {
                put(format!("Path.rect[{i}]"), Cmd::Path { rect: r, els, fill, stroke, width });
            }
            put("Path.width".into(), Cmd::Path { rect, els, fill, stroke, width: v });
        }
        #[cfg(fulgurite_shader)]
        Cmd::Shader { rect, id, uniforms } => {
            for (i, r) in rects(rect) {
                put(format!("Shader.rect[{i}]"), Cmd::Shader { rect: r, id, uniforms });
            }
        }
        #[cfg(fulgurite_shader)]
        Cmd::ShaderEnd => {}
    }
    out
}

/// Every (name, list) for `values` over `bases`: the base list with its
/// swept command replaced.
pub fn cases(bases: &[Base], values: &[(&str, f32)]) -> Vec<(String, DisplayList)> {
    let mut v = Vec::new();
    for b in bases {
        for (vn, x) in values {
            for (field, c) in each_float(b.list.cmds[b.at], *x) {
                let mut l = b.list.clone();
                l.cmds[b.at] = c;
                v.push((format!("{field} = {vn}"), l));
            }
        }
    }
    v
}

/// **An edge moved from far to farther changes no pixel** — R-m-close-7.
/// For the kinds whose rect is the shape itself (not a gradient's or an
/// image's frame of reference), each edge set past the surface at 4,000 px
/// and at 1e9, outward: a raster that measures coverage from the edge in
/// `f32` loses it at 1e9 (a step of 64 px there), and both lists must
/// render to the same bytes. Answers (name, at 4,000, at 1e9).
pub fn far_cases(bases: &[Base]) -> Vec<(String, DisplayList, DisplayList)> {
    const KINDS: [&str; 5] = ["Rect", "RoundedRect", "StrokedRect", "Shadow", "PushClip"];
    let mut v = Vec::new();
    for b in bases.iter().filter(|b| KINDS.contains(&b.name)) {
        for i in 0..4 {
            let sign = if i < 2 { -1.0 } else { 1.0 };
            let set = |x: f32| {
                let mut l = b.list.clone();
                if let Some((_, c)) = each_float(b.list.cmds[b.at], sign * x).into_iter().nth(i) {
                    l.cmds[b.at] = c;
                }
                l
            };
            v.push((format!("{}.rect[{i}] = {}", b.name, if i < 2 { "-1e9" } else { "1e9" }), set(4000.0), set(1.0e9)));
        }
    }
    v
}
