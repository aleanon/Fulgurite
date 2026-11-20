//! Bake a TTF into `const` glyph data — `docs/plan-embedded.md` T13.7,
//! and M92/T92.42 (R-g-text-11) for the character set, the depth and the
//! library half.
//!
//! `FontMetrics` is `fontdue`, which needs `alloc`, is a `std` crate,
//! and lives in `fulgurite-shell`. So a device has no measurer at all
//! unless a face is baked for it: advances and coverage in flash, which
//! `fulgurite::font::BakedFace` measures, places and lends with no
//! allocation and no shaping.
//!
//! **The face is the application's**, so this is a tool an application
//! runs on its own font, sizes and characters:
//!
//! ```text
//! cargo run -p bake-font -- <font.ttf> <px> <out.rs> [--chars SPEC] [--bpp 8|4|2|1] [--name FACE]
//! ```
//!
//! or, from a build script, [`bake`] and [`Baked::to_rust`] into the
//! script's output directory. `SPEC` is a comma-separated list of code point ranges and
//! single code points in hex (`20-7E,A0-FF,20AC`); the default is
//! printable ASCII. A second size is a second run with another `--name`.
//!
//! **Depth.** `--bpp 8` writes the rasteriser's coverage bytes, which is
//! what T13.7's gate compares byte for byte. 4, 2 and 1 quantise each
//! byte to that many bits ([`quantise`]) and pack a row into whole bytes,
//! most significant bits first: a 4-bit face's blob is half the size and
//! draws sixteen levels of grey.
#![forbid(unsafe_code)]

use std::fmt::Write as _;

/// One glyph as [`Baked`] holds it: `fulgurite::font::Glyph`'s fields.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BakedGlyph {
    pub ch: char,
    pub advance: f32,
    pub off: u32,
    pub w: u8,
    pub h: u8,
    pub left: i8,
    pub top: i8,
}

/// A face, baked: what [`Baked::to_rust`] writes as a
/// `fulgurite::font::BakedFace`.
#[derive(Clone, Debug, PartialEq)]
pub struct Baked {
    pub px: f32,
    pub line_height: f32,
    pub ascent: f32,
    pub bpp: u8,
    pub glyphs: Vec<BakedGlyph>,
    pub cov: Vec<u8>,
    /// Characters asked for that the font has no glyph for. They are not
    /// baked: `BakedFace::glyph` answers `None` for them, where a baked
    /// `.notdef` box would be a glyph like any other.
    pub missing: Vec<char>,
}

/// An 8-bit coverage byte at `bpp` bits, rounded to the nearest level.
/// `BakedFace::sample` widens it back by repeating its bits, so 0 stays 0
/// and 255 stays 255 at every depth.
pub fn quantise(v: u8, bpp: u8) -> u8 {
    let levels = (1u32 << bpp) - 1;
    ((v as u32 * levels + 127) / 255) as u8
}

/// One row of 8-bit coverage, packed at `bpp` bits a pixel into whole
/// bytes, most significant bits first.
pub fn pack_row(row: &[u8], bpp: u8, out: &mut Vec<u8>) {
    if bpp == 8 {
        out.extend_from_slice(row);
        return;
    }
    let per = (8 / bpp) as usize;
    for chunk in row.chunks(per) {
        let mut b = 0u8;
        for (i, v) in chunk.iter().enumerate() {
            b |= quantise(*v, bpp) << (8 - bpp as usize * (i + 1));
        }
        out.push(b);
    }
}

/// The printable ASCII range: the default character set.
pub fn ascii() -> Vec<char> {
    (' '..='~').collect()
}

/// A character set from `spec`: comma-separated code points and
/// inclusive ranges, in hex (`20-7E,A0-FF,20AC`). Sorted and without
/// repeats, as `BakedFace`'s binary search needs.
pub fn parse_chars(spec: &str) -> Result<Vec<char>, String> {
    let point = |s: &str| {
        u32::from_str_radix(s.trim().trim_start_matches("0x").trim_start_matches("U+"), 16)
            .map_err(|_| format!("`{s}` is not a hex code point"))
    };
    let mut out = Vec::new();
    for part in spec.split(',').filter(|p| !p.trim().is_empty()) {
        let (lo, hi) = match part.split_once('-') {
            Some((a, b)) => (point(a)?, point(b)?),
            None => (point(part)?, point(part)?),
        };
        if lo > hi {
            return Err(format!("`{part}` runs backwards"));
        }
        for cp in lo..=hi {
            // A surrogate is not a character; a range may span them.
            if let Some(c) = char::from_u32(cp) {
                out.push(c);
            }
        }
    }
    out.sort_unstable();
    out.dedup();
    if out.is_empty() {
        return Err(format!("`{spec}` names no character"));
    }
    Ok(out)
}

/// Rasterise `chars` of the font in `font` at `px`, at `bpp` bits of
/// coverage a pixel.
pub fn bake(font: &[u8], px: f32, chars: &[char], bpp: u8) -> Result<Baked, String> {
    if ![8, 4, 2, 1].contains(&bpp) {
        return Err(format!("{bpp} bits a pixel is not 8, 4, 2 or 1"));
    }
    let font = fontdue::Font::from_bytes(font, fontdue::FontSettings::default()).map_err(|e| format!("parse: {e}"))?;
    let lm = font.horizontal_line_metrics(px).ok_or("the font has no horizontal line metrics")?;
    let mut chars = chars.to_vec();
    chars.sort_unstable();
    chars.dedup();

    // Coverage is one concatenated blob with per-glyph offsets rather
    // than a slice per glyph: that is how it lands in flash, and it
    // keeps the generated source to a readable size.
    let (mut cov, mut glyphs, mut missing) = (Vec::new(), Vec::new(), Vec::new());
    for c in chars {
        if font.lookup_glyph_index(c) == 0 {
            missing.push(c);
            continue;
        }
        let (m, bitmap) = font.rasterize(c, px);
        let off = cov.len() as u32;
        let narrow = |what: &str, v: i64, lo: i64, hi: i64| {
            if v < lo || v > hi {
                Err(format!("{c:?}: {what} {v} does not fit a baked glyph ({lo}..={hi})"))
            } else {
                Ok(v)
            }
        };
        let w = narrow("width", m.width as i64, 0, 255)? as u8;
        let h = narrow("height", m.height as i64, 0, 255)? as u8;
        let left = narrow("left bearing", m.xmin as i64, -128, 127)? as i8;
        // fontdue reports ymin from the baseline upward; a painter wants
        // the top edge, which is what `top` means in a baked glyph.
        let top = narrow("top edge", m.ymin as i64 + m.height as i64, -128, 127)? as i8;
        if m.width > 0 {
            for row in bitmap.chunks(m.width) {
                pack_row(row, bpp, &mut cov);
            }
        }
        glyphs.push(BakedGlyph { ch: c, advance: m.advance_width, off, w, h, left, top });
    }
    Ok(Baked { px, line_height: lm.new_line_size, ascent: lm.ascent, bpp, glyphs, cov, missing })
}

impl Baked {
    /// This face as a `fulgurite::font::BakedFace`, its tables leaked:
    /// what the generated source would be, in the process that baked it.
    /// For a test that holds a baked face against its source, or a host
    /// build that previews one. A device includes [`to_rust`](Self::to_rust)'s
    /// output instead.
    pub fn leak(&self) -> fulgurite::font::BakedFace {
        let glyphs: Vec<fulgurite::font::Glyph> = self
            .glyphs
            .iter()
            .map(|g| fulgurite::font::Glyph { ch: g.ch, advance: g.advance, off: g.off, w: g.w, h: g.h, left: g.left, top: g.top })
            .collect();
        fulgurite::font::BakedFace {
            px: self.px,
            line_height: self.line_height,
            ascent: self.ascent,
            glyphs: Vec::leak(glyphs),
            cov: Vec::leak(self.cov.clone()),
            bpp: self.bpp,
        }
    }

    /// Rust source for this face: a `pub static {name}: BakedFace` and its
    /// two tables, under `header` (lines of a module doc comment, without
    /// the `//!`).
    pub fn to_rust(&self, name: &str, header: &[String]) -> String {
        let mut s = String::new();
        for line in header {
            writeln!(s, "//! {line}").unwrap();
        }
        let (glyphs, cov) = (format!("{name}_GLYPHS"), format!("{name}_COV"));
        writeln!(s, "\nuse fulgurite::font::{{BakedFace, Glyph}};\n").unwrap();
        writeln!(s, "pub static {name}: BakedFace = BakedFace {{").unwrap();
        writeln!(s, "    px: {:?},", self.px).unwrap();
        writeln!(s, "    line_height: {:?},", self.line_height).unwrap();
        writeln!(s, "    ascent: {:?},", self.ascent).unwrap();
        writeln!(s, "    glyphs: {glyphs},").unwrap();
        writeln!(s, "    cov: {cov},").unwrap();
        writeln!(s, "    bpp: {},", self.bpp).unwrap();
        writeln!(s, "}};\n").unwrap();
        writeln!(s, "static {glyphs}: &[Glyph] = &[").unwrap();
        for g in &self.glyphs {
            writeln!(
                s,
                "    Glyph {{ ch: {:?}, advance: {:?}, off: {}, w: {}, h: {}, left: {}, top: {} }},",
                g.ch, g.advance, g.off, g.w, g.h, g.left, g.top
            )
            .unwrap();
        }
        writeln!(s, "];\n").unwrap();
        writeln!(s, "static {cov}: &[u8] = &[").unwrap();
        for chunk in self.cov.chunks(32) {
            write!(s, "   ").unwrap();
            for b in chunk {
                write!(s, " {b},").unwrap();
            }
            s.push('\n');
        }
        writeln!(s, "];").unwrap();
        s
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_character_set_is_ranges_and_points_sorted_once() {
        assert_eq!(parse_chars("41-43,20,42").unwrap(), vec![' ', 'A', 'B', 'C']);
        assert_eq!(parse_chars("0x20AC, U+E5").unwrap(), vec!['å', '€']);
        // A range across the surrogates keeps what is a character.
        assert_eq!(parse_chars("D7FF-E000").unwrap(), vec!['\u{D7FF}', '\u{E000}']);
        assert!(parse_chars("7E-20").unwrap_err().contains("backwards"));
        assert!(parse_chars("zz").unwrap_err().contains("not a hex code point"));
        assert!(parse_chars(" , ").unwrap_err().contains("names no character"));
    }

    #[test]
    fn a_row_packs_most_significant_first_and_keeps_its_ends() {
        let mut out = Vec::new();
        pack_row(&[255, 0, 128, 255, 17], 4, &mut out);
        assert_eq!(out, vec![0xF0, 0x8F, 0x10], "five 4-bit pixels are three bytes");
        out.clear();
        pack_row(&[255, 0, 0, 0, 0, 0, 0, 255, 255], 1, &mut out);
        assert_eq!(out, vec![0b1000_0001, 0b1000_0000]);
        for bpp in [1, 2, 4, 8] {
            assert_eq!((quantise(0, bpp), quantise(255, bpp) as u32), (0, (1u32 << bpp) - 1), "{bpp} bpp");
        }
    }
}
