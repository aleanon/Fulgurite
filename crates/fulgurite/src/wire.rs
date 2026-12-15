//! **A display list as bytes whose meaning does not depend on the build**
//! — M37/T37.0 (`docs/plan-window-reload.md` §2.3).
//!
//! A hot-reloaded library and the loader that drew its frames are two
//! compilations. `repr(Rust)` promises no layout across compilations, so
//! a `Cmd` copied as memory from one would be read as garbage by the
//! other the first time either side's compiler chose differently. This
//! encoding is explicit instead: a version byte, then per command a tag
//! and each field little-endian, then the text, then (when there are any)
//! the path elements. Decoding checks every
//! length and every text range, so a truncated or foreign buffer answers
//! `None` rather than a list that points outside its own text.
//!
//! **The tags are append-only.** A new command takes the next number; a
//! removed one keeps its number unused. That is what lets two builds
//! disagree about the *set* of commands and still agree about every
//! command they share.
//!
//! **The window's reload boundary does not use it.** It was measured
//! as the byte option of `docs/plan-window-reload.md` §2.3 and lost to
//! borrowed pointers behind an ABI stamp: it costs more than the frame
//! arm's spread on three of four showcase entries
//! (`docs/step4-hot-reload.md`, T37.0). It stays because it is that
//! measurement's other arm, and because a list that must outlive or leave
//! its process (a trace, a recording) needs exactly this.

use alloc::vec::Vec;

use crate::display::{Cmd, Color, DisplayList, GradKind, ImageId, Material, PathEl, Rect, Stops, MAX_STOPS};
use crate::desc::Point;

/// The encoding's version. Bumped when a field changes meaning or a
/// command gains one, never for an appended tag.
///
/// 2 since M80/T80.1: `Cmd::Text` carries `line_height`, one byte after
/// its weight. A version-1 buffer has no such byte, so it is refused
/// rather than read one byte out of step.
///
/// 3 since M82/T82.1: a gradient stop's offset is one byte in 1/255
/// steps, not an `f32` ([`Stops`]). A version-2 gradient is 12 B longer,
/// and a version-2 buffer with no gradient at all has the same layout, so
/// only this byte refuses it.
///
/// 4 since M82/T82.2: tag 6 (`Cmd::Gradient`) carries a kind byte, a
/// three-float geometry and a corner where it carried an angle. A
/// version-3 gradient is 13 B shorter, and a version-3 buffer with no
/// gradient has the same layout, so again only this byte refuses it --
/// without it a version-3 buffer whose length happened to fit would
/// decode into wrong geometry rather than `None`.
///
/// Still 4 after M82/T82.5's `Cmd::Path`: tag 11 is appended, and its
/// elements follow the text **only when the list has any**, so a list with
/// no path encodes exactly as version 4 did and a reader from before tag
/// 11 refuses one with a path by its tag.
///
/// Still 4 after M83/T83.3's shader bracket: tags 12 (`Cmd::Shader`) and
/// 13 (`Cmd::ShaderEnd`) are appended, behind the core's `shader` feature,
/// and the uniform bytes follow the path elements **only when the list has
/// any** (the element section is then written even when empty, so the two
/// trailing sections stay in order). A decoder built without `shader`
/// meets tag 12 as unknown and refuses the buffer by its tag.
///
/// 5 since M84/T84.2: tag 7 (`Cmd::Image`) carries a `u32` frame after
/// its tint ([`Cmd::Image`]'s `frame`, which version of the surface it
/// draws). A version-4 image is 4 B shorter, and a version-4 buffer with
/// no image has the same layout, so only this byte refuses it.
///
/// 6 since M63/T63.3: tag 1 (`Cmd::Text`) carries an alignment byte after
/// its line height ([`crate::style::TextAlign`], 0 to 2; any other value
/// refuses the buffer). A version-5 run is 1 B shorter, and a version-5
/// buffer with no text has the same layout, so only this byte refuses it.
///
/// 7 since M64/T64.12: that byte is the run's whole
/// [`crate::style::TextLook`], the alignment in bits 0–1 and a decoration
/// in bits 2–3 (each 0 to 2; anything else refuses the buffer). The layout
/// is version 6's, and an undecorated run's byte is the same, but a byte a
/// version-6 reader refused now means something, so the version says so.
///
/// 8 since M100/T100.1: the byte's bits 4–5 are the paragraph's base
/// direction ([`crate::style::TextLook::base`], 0 to 2; 3, or anything in
/// bits 6–7, refuses the buffer). The layout is version 7's, and a run
/// with no direction has the same byte, but a byte a version-7 reader
/// refused now means something.
///
/// 9 since M102/T102.9: tag 4 (`Cmd::Shadow`) carries its offset from
/// the caster, two `f32`s after its spread ([`Cmd::Shadow`]'s `offset`).
/// A version-8 shadow is 8 B shorter, and a version-8 buffer with no
/// shadow has the same layout, so only this byte refuses it.
pub const VERSION: u8 = 9;

/// Append `list`'s encoding to `out`.
pub fn encode(list: &DisplayList, out: &mut Vec<u8>) {
    let mut w = W(out);
    w.u8(VERSION);
    match list.bounds {
        Some(r) => {
            w.u8(1);
            w.rect(r);
        }
        None => w.u8(0),
    }
    w.u32(list.cmds.len() as u32);
    for c in &list.cmds {
        match *c {
            Cmd::Rect { rect, color } => {
                w.u8(0);
                w.rect(rect);
                w.color(color);
            }
            Cmd::Text { rect, text, size, weight, line_height, look, color } => {
                w.u8(1);
                w.rect(rect);
                w.u32(text.0);
                w.u32(text.1);
                w.f32(size);
                w.f32(weight);
                w.u8(line_height);
                w.u8(look.bits());
                w.color(color);
            }
            Cmd::RoundedRect { rect, color, radius } => {
                w.u8(2);
                w.rect(rect);
                w.color(color);
                w.f32(radius);
            }
            Cmd::StrokedRect { rect, color, radius, width } => {
                w.u8(3);
                w.rect(rect);
                w.color(color);
                w.f32(radius);
                w.f32(width);
            }
            Cmd::Shadow { rect, color, radius, spread, offset } => {
                w.u8(4);
                w.rect(rect);
                w.color(color);
                w.f32(radius);
                w.f32(spread);
                w.f32(offset.x);
                w.f32(offset.y);
            }
            Cmd::Line { a, b, width, color } => {
                w.u8(5);
                w.f32(a.x);
                w.f32(a.y);
                w.f32(b.x);
                w.f32(b.y);
                w.f32(width);
                w.color(color);
            }
            Cmd::Gradient { rect, stops, kind, geom, corner } => {
                w.u8(6);
                w.rect(rect);
                w.u8(stops.len);
                for i in 0..MAX_STOPS {
                    w.u8(stops.at[i]);
                    w.color(stops.color[i]);
                }
                w.u8(kind as u8);
                for v in geom {
                    w.f32(v);
                }
                w.f32(corner);
            }
            Cmd::Image { rect, id, tint, frame } => {
                w.u8(7);
                w.rect(rect);
                w.u32(id.0);
                w.color(tint);
                w.u32(frame);
            }
            Cmd::Glass { rect, radius, material: m } => {
                w.u8(8);
                w.rect(rect);
                w.f32(radius);
                w.f32(m.blur);
                w.color(m.tint);
                w.f32(m.rim);
                w.f32(m.refraction);
                w.f32(m.specular);
                w.f32(m.light);
                w.u8(m.shadow);
                w.i16(m.morph_x);
                w.i16(m.morph_y);
                w.u8(m.adapt);
                w.color(m.tint_over_light);
                w.u8(m.dispersion);
                w.u8(m.saturation);
            }
            Cmd::PushClip { rect } => {
                w.u8(9);
                w.rect(rect);
            }
            Cmd::PopClip => w.u8(10),
            Cmd::Path { rect, els, fill, stroke, width } => {
                w.u8(11);
                w.rect(rect);
                w.u32(els.0);
                w.u32(els.1);
                w.color(fill);
                w.color(stroke);
                w.f32(width);
            }
            #[cfg(feature = "shader")]
            Cmd::Shader { rect, id, uniforms } => {
                w.u8(12);
                w.rect(rect);
                w.0.extend_from_slice(&id.0.to_le_bytes());
                w.u32(uniforms.0);
                w.u32(uniforms.1);
            }
            #[cfg(feature = "shader")]
            Cmd::ShaderEnd => w.u8(13),
        }
    }
    w.u32(list.text.len() as u32);
    w.0.extend_from_slice(list.text.as_bytes());
    // The path elements after the text (M82/T82.5), and **only when there
    // are any**: a list with no path encodes exactly as it did at version
    // 4, so tag 11 is an appended tag and `VERSION` does not move. A
    // reader from before it refuses a list that has one by its unknown
    // tag, before it reaches this section.
    #[cfg(feature = "shader")]
    let uniforms = !list.uniforms.is_empty();
    #[cfg(not(feature = "shader"))]
    let uniforms = false;
    // The element section is written, possibly empty, whenever the uniform
    // section follows it (M83/T83.3), so a reader always knows which
    // trailing section it is in.
    if !list.paths.is_empty() || uniforms {
        w.u32(list.paths.len() as u32);
        for e in &list.paths {
            w.u8(e.tag());
            let (n, ps) = e.points();
            for p in &ps[..n] {
                w.f32(p.x);
                w.f32(p.y);
            }
        }
    }
    // The uniform bytes after the elements (M83/T83.3), only when there are
    // any, so a list with no shader encodes exactly as version 4 did.
    #[cfg(feature = "shader")]
    if uniforms {
        w.u32(list.uniforms.len() as u32);
        w.0.extend_from_slice(&list.uniforms);
    }
}

/// Decode what [`encode`] wrote, into `list` (cleared first, so its
/// allocations are reused frame to frame). `None` for a buffer of
/// another version, a truncated one, an unknown tag, text that is not
/// UTF-8, a text range outside the text, or bytes past what `encode`
/// writes -- an empty trailing section among them, so a buffer that
/// decodes is the one `encode` writes for its result (R-h-close-38).
pub fn decode_into(bytes: &[u8], list: &mut DisplayList) -> Option<()> {
    list.cmds.clear();
    list.text.clear();
    list.paths.clear();
    #[cfg(feature = "shader")]
    list.uniforms.clear();
    let mut r = R(bytes);
    if r.u8()? != VERSION {
        return None;
    }
    list.bounds = match r.u8()? {
        0 => None,
        1 => Some(r.rect()?),
        _ => return None,
    };
    let n = r.u32()? as usize;
    // Every command is at least one byte: a count past the buffer is a
    // lie, and reserving for it would be an allocation a foreign buffer
    // chose.
    if n > r.0.len() {
        return None;
    }
    list.cmds.reserve(n);
    for _ in 0..n {
        let c = match r.u8()? {
            0 => Cmd::Rect { rect: r.rect()?, color: r.color()? },
            1 => Cmd::Text {
                rect: r.rect()?,
                text: (r.u32()?, r.u32()?),
                size: r.f32()?,
                weight: r.f32()?,
                line_height: r.u8()?,
                look: crate::style::TextLook::from_bits(r.u8()?)?,
                color: r.color()?,
            },
            2 => Cmd::RoundedRect { rect: r.rect()?, color: r.color()?, radius: r.f32()? },
            3 => Cmd::StrokedRect { rect: r.rect()?, color: r.color()?, radius: r.f32()?, width: r.f32()? },
            4 => Cmd::Shadow {
                rect: r.rect()?,
                color: r.color()?,
                radius: r.f32()?,
                spread: r.f32()?,
                offset: r.point()?,
            },
            5 => Cmd::Line {
                a: Point { x: r.f32()?, y: r.f32()? },
                b: Point { x: r.f32()?, y: r.f32()? },
                width: r.f32()?,
                color: r.color()?,
            },
            6 => {
                let rect = r.rect()?;
                let len = r.u8()?;
                if len as usize > MAX_STOPS {
                    return None;
                }
                let mut stops = Stops { at: [0; MAX_STOPS], color: [Color::TRANSPARENT; MAX_STOPS], len };
                for i in 0..MAX_STOPS {
                    stops.at[i] = r.u8()?;
                    stops.color[i] = r.color()?;
                }
                let kind = match r.u8()? {
                    0 => GradKind::Linear,
                    1 => GradKind::Radial,
                    _ => return None,
                };
                let geom = [r.f32()?, r.f32()?, r.f32()?];
                Cmd::Gradient { rect, stops, kind, geom, corner: r.f32()? }
            }
            7 => Cmd::Image { rect: r.rect()?, id: ImageId(r.u32()?), tint: r.color()?, frame: r.u32()? },
            8 => Cmd::Glass {
                rect: r.rect()?,
                radius: r.f32()?,
                material: Material {
                    blur: r.f32()?,
                    tint: r.color()?,
                    rim: r.f32()?,
                    refraction: r.f32()?,
                    specular: r.f32()?,
                    light: r.f32()?,
                    shadow: r.u8()?,
                    morph_x: r.i16()?,
                    morph_y: r.i16()?,
                    adapt: r.u8()?,
                    tint_over_light: r.color()?,
                    dispersion: r.u8()?,
                    saturation: r.u8()?,
                },
            },
            9 => Cmd::PushClip { rect: r.rect()? },
            10 => Cmd::PopClip,
            11 => Cmd::Path {
                rect: r.rect()?,
                els: (r.u32()?, r.u32()?),
                fill: r.color()?,
                stroke: r.color()?,
                width: r.f32()?,
            },
            #[cfg(feature = "shader")]
            12 => Cmd::Shader {
                rect: r.rect()?,
                id: crate::display::ShaderId({
                    let b = r.take(2)?;
                    u16::from_le_bytes([b[0], b[1]])
                }),
                uniforms: (r.u32()?, r.u32()?),
            },
            #[cfg(feature = "shader")]
            13 => Cmd::ShaderEnd,
            _ => return None,
        };
        list.cmds.push(c);
    }
    let tn = r.u32()? as usize;
    let tb = r.take(tn)?;
    list.text.push_str(core::str::from_utf8(tb).ok()?);
    // The path elements, present only when the encoder had any.
    if !r.0.is_empty() {
        let pn = r.u32()? as usize;
        // At least one byte an element, as for the command count.
        if pn > r.0.len() {
            return None;
        }
        // An empty section is written only when the uniform section
        // follows it, so an empty one with nothing after it is four
        // trailing bytes the encoder never writes (M94/T94.24,
        // R-h-close-38): refused, so a buffer that decodes is the one
        // `encode` writes for what it decoded to.
        if pn == 0 && r.0.is_empty() {
            return None;
        }
        list.paths.reserve(pn);
        for _ in 0..pn {
            let e = match r.u8()? {
                0 => PathEl::Move(r.point()?),
                1 => PathEl::Line(r.point()?),
                2 => PathEl::Quad(r.point()?, r.point()?),
                3 => PathEl::Cubic(r.point()?, r.point()?, r.point()?),
                4 => PathEl::Close,
                _ => return None,
            };
            list.paths.push(e);
        }
    }
    // The uniform bytes, present only when the encoder had any (M83/T83.3).
    #[cfg(feature = "shader")]
    if !r.0.is_empty() {
        let un = r.u32()? as usize;
        // Written only when there are uniforms (R-h-close-38).
        if un == 0 {
            return None;
        }
        let ub = r.take(un)?;
        list.uniforms.extend_from_slice(ub);
    }
    if !r.0.is_empty() {
        return None;
    }
    // Every range's end is a `checked_add`: on a 32-bit target `usize` is
    // `u32`, and `at + len` of two `u32`s overflowed -- a panic in a debug
    // build, and in release a wrap to a small end that passed the check and
    // reached the slice (M91/T91.8, R-core-data-8). The ends are also the
    // `u32` sums `str_of`, `els_of` and `uniforms_of` compute, so a range
    // that passes here cannot overflow there either.
    let end = |at: u32, len: u32| at.checked_add(len).map(|e| e as usize);
    // A text range must name text that is there, on a character boundary:
    // `DisplayList::str_of` slices with it.
    for c in &list.cmds {
        if let Cmd::Text { text: (at, len), .. } = *c {
            let (a, b) = (at as usize, end(at, len)?);
            if b > list.text.len() || !list.text.is_char_boundary(a) || !list.text.is_char_boundary(b) {
                return None;
            }
        }
        // And a path's range must name elements that are there:
        // `DisplayList::els_of` slices with it.
        if let Cmd::Path { els: (at, len), .. } = *c {
            if end(at, len)? > list.paths.len() {
                return None;
            }
        }
        // And a bracket's range must name uniform bytes that are there:
        // `DisplayList::uniforms_of` slices with it (M83/T83.3).
        #[cfg(feature = "shader")]
        if let Cmd::Shader { uniforms: (at, len), .. } = *c {
            if end(at, len)? > list.uniforms.len() {
                return None;
            }
        }
    }
    Some(())
}

/// [`decode_into`] a fresh list.
pub fn decode(bytes: &[u8]) -> Option<DisplayList> {
    let mut list = DisplayList::new();
    decode_into(bytes, &mut list)?;
    Some(list)
}

struct W<'a>(&'a mut Vec<u8>);

impl W<'_> {
    fn u8(&mut self, v: u8) {
        self.0.push(v);
    }
    fn u32(&mut self, v: u32) {
        self.0.extend_from_slice(&v.to_le_bytes());
    }
    fn i16(&mut self, v: i16) {
        self.0.extend_from_slice(&v.to_le_bytes());
    }
    fn f32(&mut self, v: f32) {
        self.0.extend_from_slice(&v.to_le_bytes());
    }
    fn rect(&mut self, r: Rect) {
        for v in r {
            self.f32(v);
        }
    }
    fn color(&mut self, c: Color) {
        self.0.extend_from_slice(&[c.0, c.1, c.2, c.3]);
    }
}

struct R<'a>(&'a [u8]);

impl<'a> R<'a> {
    fn take(&mut self, n: usize) -> Option<&'a [u8]> {
        if self.0.len() < n {
            return None;
        }
        let (a, b) = self.0.split_at(n);
        self.0 = b;
        Some(a)
    }
    fn u8(&mut self) -> Option<u8> {
        Some(self.take(1)?[0])
    }
    fn u32(&mut self) -> Option<u32> {
        Some(u32::from_le_bytes(self.take(4)?.try_into().ok()?))
    }
    fn i16(&mut self) -> Option<i16> {
        Some(i16::from_le_bytes(self.take(2)?.try_into().ok()?))
    }
    fn f32(&mut self) -> Option<f32> {
        Some(f32::from_le_bytes(self.take(4)?.try_into().ok()?))
    }
    fn rect(&mut self) -> Option<Rect> {
        Some([self.f32()?, self.f32()?, self.f32()?, self.f32()?])
    }
    fn point(&mut self) -> Option<Point> {
        Some(Point { x: self.f32()?, y: self.f32()? })
    }
    fn color(&mut self) -> Option<Color> {
        let b = self.take(4)?;
        Some(Color(b[0], b[1], b[2], b[3]))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn every_command() -> DisplayList {
        let mut l = DisplayList::new();
        l.bounds = Some([0.0, 0.0, 640.0, 480.0]);
        l.rect([1.0, 2.0, 3.0, 4.0], Color(1, 2, 3, 4));
        l.text_spaced([5.0, 6.0, 70.0, 20.0], "héllo", 15.0, 700.0, 24, crate::style::TextAlign::End, Color(9, 8, 7, 6));
        l.cmds.push(Cmd::RoundedRect { rect: [0.0; 4], color: Color::BLACK, radius: 3.5 });
        l.cmds.push(Cmd::StrokedRect { rect: [1.0; 4], color: Color::BLACK, radius: 2.0, width: 1.5 });
        l.cmds.push(Cmd::Shadow { rect: [2.0; 4], color: Color::BLACK, radius: 4.0, spread: 8.0, offset: Point { x: 1.5, y: -2.5 } });
        l.cmds.push(Cmd::Line { a: Point { x: 1.0, y: 2.0 }, b: Point { x: 3.0, y: 4.0 }, width: 1.0, color: Color::BLACK });
        let mut stops = Stops { at: [0, 128, 255, 0], color: [Color(1, 1, 1, 1); MAX_STOPS], len: 3 };
        stops.color[2] = Color(200, 100, 50, 255);
        l.cmds.push(Cmd::Gradient { rect: [3.0; 4], stops, kind: GradKind::Radial, geom: [0.25, 0.75, 0.5], corner: 6.0 });
        l.cmds.push(Cmd::Image { rect: [4.0; 4], id: ImageId(77), tint: Color::BLACK, frame: 7 });
        let mut m = Material::FROSTED;
        m.morph_x = -300;
        m.dispersion = 9;
        l.cmds.push(Cmd::Glass { rect: [5.0; 4], radius: 12.0, material: m });
        l.cmds.push(Cmd::PushClip { rect: [6.0; 4] });
        l.cmds.push(Cmd::PopClip);
        l.path(&path_fixture(), [1.0, 0.0, 0.0, 1.0, 0.5, 0.25], crate::display::PathPaint {
            fill: Color(1, 2, 3, 255),
            stroke: Color(4, 5, 6, 255),
            width: 1.5,
        });
        l
    }

    /// One of every element kind.
    fn path_fixture() -> [PathEl; 5] {
        let p = |x: f32, y: f32| Point { x, y };
        [
            PathEl::Move(p(1.0, 2.0)),
            PathEl::Line(p(30.0, 2.0)),
            PathEl::Quad(p(40.0, 10.0), p(30.0, 20.0)),
            PathEl::Cubic(p(20.0, 30.0), p(10.0, 25.0), p(1.0, 20.0)),
            PathEl::Close,
        ]
    }

    #[test]
    fn every_command_round_trips() {
        let l = every_command();
        // Every tag, so a variant added to `Cmd` without a tag here is a
        // compile error in `encode` and a count mismatch here.
        assert_eq!(l.cmds.len(), 12);
        let mut b = Vec::new();
        encode(&l, &mut b);
        let d = decode(&b).expect("decodes");
        assert_eq!(d.cmds, l.cmds);
        assert_eq!(d.text, l.text);
        assert_eq!(d.bounds, l.bounds);
        assert_eq!(d.paths, l.paths);
        assert_eq!(d.hash_from(0), l.hash_from(0));
    }

    /// M82/T82.5: a path round-trips with its elements, and tag 11 is an
    /// **appended** tag: a list with no path encodes exactly as it did at
    /// version 4 (the T82.2 literal below still decodes), so `VERSION`
    /// stays 4.
    #[test]
    fn a_path_round_trips_with_its_elements() {
        let mut l = DisplayList::new();
        l.path(&path_fixture(), [0.5, 0.25, -0.25, 0.5, 3.0, 4.0], crate::display::PathPaint {
            fill: Color(9, 8, 7, 255),
            stroke: Color::TRANSPARENT,
            width: 0.0,
        });
        assert!(matches!(l.cmds[..], [Cmd::Path { els: (0, 5), .. }]), "setup: one path of five elements");
        let mut b = Vec::new();
        encode(&l, &mut b);
        let d = decode(&b).expect("decodes");
        println!(
            "path: {} B encoded at version {VERSION}; {} elements back of {}; round trip equal: {}",
            b.len(),
            d.paths.len(),
            l.paths.len(),
            d.cmds == l.cmds && d.paths == l.paths
        );
        assert_eq!(d.paths, l.paths, "the path's elements did not survive the trip");
        assert_eq!(d.cmds, l.cmds);
        // A path whose range names elements that are not there is refused:
        // the same buffer with its element section cut off. The section is
        // the count and five elements: a tag each, and 1 + 1 + 2 + 3 + 0
        // points of 8 B.
        let at = b.len() - (4 + 5 + 8 * 7);
        assert_eq!(u32::from_le_bytes(b[at..at + 4].try_into().unwrap()), 5, "setup: the element count is where the layout says");
        assert!(decode(&b[..at]).is_none(), "a path whose elements are missing decoded");
        // An appended tag: a list with no path is the version-4 layout.
        let mut empty = Vec::new();
        encode(&DisplayList::new(), &mut empty);
        assert_eq!(empty, [VERSION, 0, 0, 0, 0, 0, 0, 0, 0, 0], "a list with no path must encode as a list with no path always did");
    }

    /// M80/T80.1: the line pitch survives the trip, and a buffer of the
    /// version before it is refused, not read a byte out of step.
    #[test]
    fn a_line_height_round_trips_and_the_old_version_is_refused() {
        let mut l = DisplayList::new();
        l.text_spaced([0.0, 0.0, 80.0, 40.0], "two\nlines", 16.0, 400.0, 24, crate::style::TextAlign::Start, Color::BLACK);
        assert_eq!(l.cmds.len(), 1, "the fixture must hold the command it round-trips");
        let mut b = Vec::new();
        encode(&l, &mut b);
        let d = decode(&b).expect("decodes");
        let got = match d.cmds[0] {
            Cmd::Text { line_height, .. } => line_height,
            c => panic!("decoded {c:?}, not a text run"),
        };
        println!("line_height: encoded 24, decoded {got} (version {VERSION})");
        assert_eq!(got, 24, "the line pitch did not survive the trip");
        assert_eq!(d.cmds, l.cmds);
        // Version 1 is the encoding without the byte: a reader of it must
        // not be handed this one, nor this reader one of those.
        assert_ne!(VERSION, 1, "Cmd::Text gained a field and VERSION was not bumped");
        let mut old = b.clone();
        old[0] = 1;
        println!("a version-{} buffer decodes: {}", old[0], decode(&old).is_some());
        assert!(decode(&old).is_none(), "a buffer of version {} decoded under {VERSION}", old[0]);
    }

    /// M63/T63.3: the alignment survives the trip, every value of it, a
    /// byte past the enum is refused, and so is a version-5 buffer (the
    /// encoding without the byte).
    #[test]
    fn an_alignment_round_trips_and_the_old_version_is_refused() {
        use crate::style::TextAlign;
        for want in [TextAlign::Start, TextAlign::Center, TextAlign::End] {
            let mut l = DisplayList::new();
            l.text_spaced([0.0, 0.0, 80.0, 40.0], "two\nlines", 16.0, 400.0, 0, want, Color::BLACK);
            assert_eq!(l.cmds.len(), 1, "setup: the fixture must hold the command it round-trips");
            let mut b = Vec::new();
            encode(&l, &mut b);
            let d = decode(&b).expect("decodes");
            let got = match d.cmds[0] {
                Cmd::Text { look, .. } => look.align(),
                c => panic!("decoded {c:?}, not a text run"),
            };
            println!("align: encoded {want:?}, decoded {got:?} (version {VERSION})");
            assert_eq!(got, want, "the alignment did not survive the trip");
            // The byte after the line height: tag, rect, range, size, weight,
            // line height.
            let at = 1 + 1 + 4 + 1 + 16 + 8 + 4 + 4 + 1;
            assert_eq!(b[at], want as u8, "setup: the alignment byte is where the layout says");
            let mut bad = b.clone();
            bad[at] = 3;
            assert!(decode(&bad).is_none(), "an alignment byte of 3 decoded");
        }
        const { assert!(VERSION >= 6, "Cmd::Text gained its alignment and VERSION was not bumped") };
        // M64/T64.12: the decoration shares the byte; every value survives,
        // and a decoration of 3 is refused as an alignment of 3 is.
        for want in crate::style::TextDecoration::ALL {
            let look = crate::style::TextLook::new(TextAlign::End, want);
            let mut l = DisplayList::new();
            l.text_run([0.0, 0.0, 80.0, 40.0], "a", 16.0, 400.0, 0, look, Color::BLACK);
            let mut b = Vec::new();
            encode(&l, &mut b);
            let got = match decode(&b).expect("decodes").cmds[0] {
                Cmd::Text { look, .. } => look,
                c => panic!("decoded {c:?}, not a text run"),
            };
            println!("decoration: encoded {look:?}, decoded {got:?} (version {VERSION})");
            assert_eq!(got, look, "the decoration did not survive the trip");
            let at = 1 + 1 + 4 + 1 + 16 + 8 + 4 + 4 + 1;
            let mut bad = b.clone();
            bad[at] = 0b1100;
            assert!(decode(&bad).is_none(), "a decoration of 3 decoded");
        }
        const { assert!(VERSION >= 7, "Cmd::Text's byte gained a decoration and VERSION was not bumped") };
        // M100/T100.1: and the base direction, in bits 4–5. Every look a
        // run can carry round-trips with every other field of the run, and
        // a direction of 3, or a bit past 5, is refused.
        use crate::i18n::Direction;
        let mut looks = 0;
        for align in [TextAlign::Start, TextAlign::Center, TextAlign::End] {
            for deco in crate::style::TextDecoration::ALL {
                for base in [None, Some(Direction::LeftToRight), Some(Direction::RightToLeft)] {
                    let look = crate::style::TextLook::new(align, deco).with_base(base);
                    assert_eq!((look.align(), look.decoration(), look.base()), (align, deco, base), "setup: the look packs");
                    let mut l = DisplayList::new();
                    l.text_run([1.0, 2.0, 81.0, 42.0], "\u{5e9} b", 15.0, 700.0, 20, look, Color(1, 2, 3, 4));
                    let mut b = Vec::new();
                    encode(&l, &mut b);
                    let d = decode(&b).expect("decodes");
                    assert_eq!(d.cmds, l.cmds, "{look:?}: the run did not survive the trip");
                    let text = |l: &DisplayList| match l.cmds[0] {
                        Cmd::Text { text, .. } => l.str_of(text).to_owned(),
                        c => panic!("decoded {c:?}, not a text run"),
                    };
                    assert_eq!(text(&d), text(&l), "{look:?}: the run's text did not survive the trip");
                    looks += 1;
                }
            }
        }
        println!("base direction: {looks} looks round-trip whole (version {VERSION})");
        let mut l = DisplayList::new();
        l.text_run([0.0, 0.0, 80.0, 40.0], "a", 16.0, 400.0, 0, crate::style::TextLook::START, Color::BLACK);
        let mut b = Vec::new();
        encode(&l, &mut b);
        let at = 1 + 1 + 4 + 1 + 16 + 8 + 4 + 4 + 1;
        for bad_byte in [0b11_0000u8, 0b100_0000, 0b1000_0000] {
            let mut bad = b.clone();
            bad[at] = bad_byte;
            assert!(decode(&bad).is_none(), "a look byte of {bad_byte:#010b} decoded");
        }
        const { assert!(VERSION >= 8, "Cmd::Text's byte gained a base direction and VERSION was not bumped") };
        let mut l = DisplayList::new();
        l.text_weighted([0.0, 0.0, 80.0, 40.0], "a", 16.0, 400.0, Color::BLACK);
        let mut b = Vec::new();
        encode(&l, &mut b);
        b[0] = 5;
        assert!(decode(&b).is_none(), "a version-5 buffer decoded under {VERSION}");
    }

    /// M82/T82.1: a three-stop gradient round-trips with its byte
    /// offsets, and a buffer from the version-2 encoder is refused.
    ///
    /// The refusal fixture is a **literal**, written by the encoder before
    /// T82.1 (version 2): a rect and no gradient, so its layout is the
    /// same under version 3 and only the version byte can refuse it. A
    /// relative `VERSION + 1`, or an old gradient buffer (12 B longer, so
    /// the trailing-bytes check refuses it whatever the version says),
    /// could not see an unbumped `VERSION`.
    #[test]
    fn byte_offsets_round_trip_and_a_version_2_buffer_is_refused() {
        let mut l = DisplayList::new();
        let stops = Stops {
            at: [0, 51, 255, 0],
            color: [Color(1, 2, 3, 255), Color(4, 5, 6, 255), Color(7, 8, 9, 255), Color::TRANSPARENT],
            len: 3,
        };
        l.gradient([0.0, 0.0, 40.0, 20.0], stops, crate::display::GradShape::Linear { angle: 0.0 }, 0.0);
        assert_eq!(l.cmds.len(), 1, "the fixture must hold the gradient it round-trips");
        let mut b = Vec::new();
        encode(&l, &mut b);
        let d = decode(&b).expect("decodes");
        println!("3-stop gradient: {} B encoded at version {VERSION}, round trip equal: {}", b.len(), d.cmds == l.cmds);
        assert_eq!(d.cmds, l.cmds, "the gradient did not survive the trip");

        // `encode` at b873ab0 (version 2) of one rect [1, 2, 30, 40] in
        // Color(10, 20, 30, 255), no bounds.
        const V2_RECT: [u8; 31] = [
            2, 0, 1, 0, 0, 0, 0, 0, 0, 128, 63, 0, 0, 0, 64, 0, 0, 240, 65, 0, 0, 32, 66, 10, 20, 30, 255, 0, 0, 0, 0,
        ];
        let mut same = V2_RECT;
        same[0] = VERSION;
        assert!(decode(&same).is_some(), "setup: the fixture's body must decode under this layout");
        let old = decode(&V2_RECT);
        println!("a version-{} buffer decodes: {}", V2_RECT[0], old.is_some());
        println!("wire::VERSION = {VERSION} (want > 2)");
        // `> 2`, not `== 3`, since M82/T82.2 bumped it again; the literal
        // pin moved to the test below.
        const { assert!(VERSION > 2, "Stops' offsets changed meaning (M82/T82.1); VERSION must be past 2") };
        assert!(old.is_none(), "a version-2 buffer decoded under version {VERSION}");
    }

    /// M82/T82.2: a radial, rounded gradient round-trips with its kind,
    /// geometry and corner, and a buffer from the version-3 encoder is
    /// refused.
    ///
    /// The fixture is a **literal**, as T82.1's is: a rect and no
    /// gradient, so its layout is the same under version 4 and only the
    /// version byte can refuse it.
    #[test]
    fn a_radial_round_trips_and_a_version_3_buffer_is_refused() {
        use crate::display::GradShape;
        let mut l = DisplayList::new();
        let stops = Stops::two(Color(1, 2, 3, 255), Color(7, 8, 9, 255));
        l.gradient([0.0, 0.0, 40.0, 20.0], stops, GradShape::Radial { center: [0.25, 0.5], radius: 0.75 }, 6.0);
        assert!(
            matches!(l.cmds[..], [Cmd::Gradient { kind: GradKind::Radial, .. }]),
            "setup: the fixture must hold exactly one radial gradient"
        );
        let mut b = Vec::new();
        encode(&l, &mut b);
        let d = decode(&b).expect("decodes");
        println!("radial gradient: {} B encoded at version {VERSION}, round trip equal: {}", b.len(), d.cmds == l.cmds);
        assert_eq!(d.cmds, l.cmds, "the radial gradient did not survive the trip");

        // A kind byte no build knows is refused, not read as some shape:
        // the kind sits after the rect (16), the stop count (1) and four
        // stops (5 each) of tag 6, which follows the 6-byte header.
        let mut bad = b.clone();
        let at = 1 + 1 + 4 + 1 + 16 + 1 + 4 * 5;
        assert_eq!(bad[at], GradKind::Radial as u8, "setup: the kind byte is where the layout says");
        bad[at] = 9;
        assert!(decode(&bad).is_none(), "an unknown gradient kind decoded");

        // `encode` at dfb72c5 (version 3) of one rect [1, 2, 30, 40] in
        // Color(10, 20, 30, 255), no bounds.
        const V3_RECT: [u8; 31] = [
            3, 0, 1, 0, 0, 0, 0, 0, 0, 128, 63, 0, 0, 0, 64, 0, 0, 240, 65, 0, 0, 32, 66, 10, 20, 30, 255, 0, 0, 0, 0,
        ];
        let mut same = V3_RECT;
        same[0] = VERSION;
        assert!(decode(&same).is_some(), "setup: the fixture's body must decode under this layout");
        let old = decode(&V3_RECT);
        println!("a version-{} buffer decodes: {}", V3_RECT[0], old.is_some());
        println!("wire::VERSION = {VERSION} (want > 3)");
        // `> 3`, not `== 4`, since M84/T84.2 bumped it again; the literal
        // pin moved to the test below.
        const { assert!(VERSION > 3, "tag 6's fields changed meaning (M82/T82.2); VERSION must be past 3") };
        assert!(old.is_none(), "a version-3 buffer decoded under version {VERSION}");
    }

    /// M84/T84.2: an image's frame round-trips, and a buffer from the
    /// version-4 encoder is refused.
    ///
    /// The refusal fixture is a **literal**, as T82.1's and T82.2's are:
    /// a rect and no image, so its layout is the same under version 5 and
    /// only the version byte can refuse it.
    #[test]
    fn an_image_frame_round_trips_and_a_version_4_buffer_is_refused() {
        let mut l = DisplayList::new();
        l.image([2.0, 3.0, 40.0, 30.0], ImageId(9), Color(10, 20, 30, 255), 7);
        assert!(
            matches!(l.cmds[..], [Cmd::Image { frame: 7, .. }]),
            "setup: the fixture must hold exactly one image at frame 7"
        );
        let mut b = Vec::new();
        encode(&l, &mut b);
        let d = decode(&b).expect("decodes");
        let got = match d.cmds[..] {
            [Cmd::Image { frame, .. }] => frame,
            ref c => panic!("decoded {c:?}, not one image"),
        };
        println!("image: {} B encoded at version {VERSION}; frame encoded 7, decoded {got}", b.len());
        assert_eq!(got, 7, "the image's frame did not survive the trip");
        assert_eq!(d.cmds, l.cmds);

        // `encode` at 9f48fd6 (version 4) of one rect [1, 2, 30, 40] in
        // Color(10, 20, 30, 255), no bounds.
        const V4_RECT: [u8; 31] = [
            4, 0, 1, 0, 0, 0, 0, 0, 0, 128, 63, 0, 0, 0, 64, 0, 0, 240, 65, 0, 0, 32, 66, 10, 20, 30, 255, 0, 0, 0, 0,
        ];
        let mut same = V4_RECT;
        same[0] = VERSION;
        assert!(decode(&same).is_some(), "setup: the fixture's body must decode under this layout");
        let old = decode(&V4_RECT);
        println!("a version-{} buffer decodes: {}", V4_RECT[0], old.is_some());
        println!("wire::VERSION = {VERSION} (want past 4)");
        const { assert!(VERSION > 4, "tag 7 gained a frame (M84/T84.2); VERSION must be past 4") };
        assert!(old.is_none(), "a version-4 buffer decoded under version {VERSION}");
    }

    /// A buffer `decode` accepts is the one `encode` writes, byte for byte
    /// (M94/T94.24, R-h-close-38): an empty trailing section -- four zero
    /// bytes for the element count, eight under `shader` for an empty
    /// uniform section too -- is a trailing byte run the encoder never
    /// writes, and is refused like any other. Every zero run from 1 to 8
    /// bytes, after a list with no paths, a list with paths, and (under
    /// `shader`) a list with uniforms.
    #[test]
    fn an_empty_trailing_section_is_refused_as_trailing_bytes() {
        let mut lists = vec![("empty", DisplayList::new()), ("every command", every_command())];
        let mut no_paths = DisplayList::new();
        no_paths.rect([1.0, 2.0, 3.0, 4.0], Color(1, 2, 3, 4));
        lists.push(("no paths", no_paths));
        for (name, l) in &lists {
            let mut b = Vec::new();
            encode(l, &mut b);
            assert!(decode(&b).is_some(), "setup: {name} decodes");
            let mut accepted = 0;
            for k in 1..=8 {
                let mut t = b.clone();
                t.extend(core::iter::repeat_n(0u8, k));
                if let Some(d) = decode(&t) {
                    let mut re = Vec::new();
                    encode(&d, &mut re);
                    println!("{name} + {k} zero bytes: decodes, re-encodes to {} bytes of {}", re.len(), t.len());
                    accepted += 1;
                }
            }
            println!("{name}: {accepted} of 8 zero runs decoded (want 0)");
            assert_eq!(accepted, 0, "{name}: a trailing zero run decoded");
        }
    }

    #[test]
    fn a_damaged_buffer_is_refused_not_misread() {
        let l = every_command();
        let mut b = Vec::new();
        encode(&l, &mut b);
        // Every truncation.
        for n in 0..b.len() {
            assert!(decode(&b[..n]).is_none(), "a buffer cut at {n} of {} decoded", b.len());
        }
        // Another version.
        let mut v = b.clone();
        v[0] = VERSION + 1;
        assert!(decode(&v).is_none());
        // Trailing bytes.
        let mut t = b.clone();
        t.push(0);
        assert!(decode(&t).is_none());
        // A text range past the text: the `Text` command's length field.
        let mut small = DisplayList::new();
        small.text_weighted([0.0, 0.0, 40.0, 12.0], "ab", 10.0, 400.0, Color::BLACK);
        assert_eq!(small.cmds.len(), 1, "the fixture must hold the command it corrupts");
        let mut s = Vec::new();
        encode(&small, &mut s);
        // version, bounds flag, count(4), tag, rect(16), at(4) -> len at 1+1+4+1+16+4.
        let at = 1 + 1 + 4 + 1 + 16 + 4;
        assert_eq!(u32::from_le_bytes(s[at..at + 4].try_into().unwrap()), 2);
        s[at] = 9;
        assert!(decode(&s).is_none(), "a text range past the text decoded");

        // **A range whose sum overflows `usize`** (M91/T91.8,
        // R-core-data-8). `at as usize + len as usize` cannot overflow on
        // a 64-bit host, so this half is green there before and after the
        // fix; it is shown under `cargo +nightly miri test -p fulgurite
        // --lib --target i686-unknown-linux-gnu`, where `usize` is 32 bits
        // and the unchecked sum panicked (debug) or wrapped past the check
        // into `els_of`'s slice (release). Each range is `(u32::MAX, 2)`,
        // which wraps to 1 on 32 bits, inside a one-element store.
        let overflow = |name: &str, s: &mut Vec<u8>, at: usize| {
            s[at..at + 4].copy_from_slice(&u32::MAX.to_le_bytes());
            s[at + 4..at + 8].copy_from_slice(&2u32.to_le_bytes());
            let got = std::panic::catch_unwind(|| decode(s).is_none());
            println!("{name}: range (u32::MAX, 2), usize {} bits -> {got:?} (want Ok(true))", usize::BITS);
            assert!(matches!(got, Ok(true)), "{name}: a range whose sum overflows was not refused: {got:?}");
        };
        // The text range: `small`'s `at` field, before the length.
        let mut t = Vec::new();
        let mut one = DisplayList::new();
        one.text_weighted([0.0, 0.0, 40.0, 12.0], "a", 10.0, 400.0, Color::BLACK);
        encode(&one, &mut t);
        assert!(decode(&t).is_some(), "setup: the one-character text decodes");
        overflow("text", &mut t, 1 + 1 + 4 + 1 + 16);
        // The path range: one `Path` over one element.
        let mut p = DisplayList::new();
        p.paths.push(PathEl::Close);
        p.cmds.push(Cmd::Path {
            rect: [0.0, 0.0, 10.0, 10.0],
            els: (0, 1),
            fill: Color::BLACK,
            stroke: Color::BLACK,
            width: 1.0,
        });
        let mut pb = Vec::new();
        encode(&p, &mut pb);
        assert!(decode(&pb).is_some(), "setup: the one-element path decodes");
        // version, bounds flag, count(4), tag, rect(16) -> els at 1+1+4+1+16.
        let els = 1 + 1 + 4 + 1 + 16;
        assert_eq!(pb[els..els + 8], [0, 0, 0, 0, 1, 0, 0, 0], "setup: the path's range is where it is written");
        overflow("path", &mut pb, els);
    }
}
