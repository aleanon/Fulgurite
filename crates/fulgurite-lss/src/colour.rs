//! The colour functions — M62/T62.2 (`docs/plan-lss-selectors.md`).
//!
//! `rgb()`, `rgba()`, `oklch()` and `color()`, **evaluated while the
//! sheet is lowered**, to the same `[r, g, b, a]` a `#rrggbbaa` gives, so
//! a sheet that writes one compiles to the bytes a hand-written
//! `Color(..)` does: nothing of this runs in the program.
//!
//! Each takes CSS Color 4's two spellings, `rgb(255 0 0 / 50%)` and
//! `rgba(255, 0, 0, 0.5)`. `%` is accepted for the channels and the alpha
//! and nowhere else: a hue is a bare number of degrees, and a length in
//! `%` is decided against (it needs layout; `docs/plan-lss-parity.md` §4).
//!
//! **A colour outside sRGB is refused, with the nearest one in it as the
//! suggestion** — not clamped in silence, and not warned about. A proc
//! macro on the pinned stable toolchain cannot emit a warning
//! (the proc-macro diagnostic API is unstable), and the stand-ins have worse
//! failure modes: a call to a `#[deprecated]` item is reported at the
//! macro's call site rather than at the sheet's `line:col`, and an
//! `#[allow(deprecated)]` anywhere above it turns it off. An error at the
//! value is what M61 does with every other value a sheet writes and the
//! framework would not apply as written (a negative padding, R-lss-5), and
//! the run-time reader refuses the same file with the same message, so
//! the two lowerings still agree. "Outside" allows half a step of the
//! 8-bit encoding either side, so a colour that rounds into range (white
//! as `oklch(1 0 0)` computes to 1.0000001) is accepted.

use crate::ast::{Unit, Value};

/// Whether `name` is one of the colour functions.
pub fn is_colour_function(name: &str) -> bool {
    matches!(name, "rgb" | "rgba" | "oklch" | "color")
}

/// `name(args)` as `[r, g, b, a]`, or the reason it is refused.
pub fn evaluate(name: &str, args: &[Value]) -> Result<[u8; 4], String> {
    let (channels, alpha) = split(name, args)?;
    let a = match alpha {
        Some(v) => alpha_of(name, v)?,
        None => 1.0,
    };
    let rgb = match name {
        "rgb" | "rgba" => {
            let [r, g, b] = three(name, &channels)?;
            let byte = |v: &Value, which: &str| -> Result<f64, String> {
                let x = match v {
                    Value::Number(n, Unit::None) => num(n)? / 255.0,
                    Value::Number(n, Unit::Percent) => num(n)? / 100.0,
                    other => return Err(format!("`{name}()`'s {which} channel is a number from 0 to 255 or a percentage, not `{other}`")),
                };
                if !(0.0..=1.0).contains(&x) {
                    return Err(format!("`{name}()`'s {which} channel `{v}` is outside 0 to 255 (0% to 100%)"));
                }
                Ok(x)
            };
            [byte(r, "red")?, byte(g, "green")?, byte(b, "blue")?]
        }
        "oklch" => {
            let [l, c, h] = three(name, &channels)?;
            let l = match l {
                Value::Number(n, Unit::None) => num(n)?,
                Value::Number(n, Unit::Percent) => num(n)? / 100.0,
                other => return Err(format!("`oklch()`'s lightness is a number from 0 to 1 or a percentage, not `{other}`")),
            };
            if !(0.0..=1.0).contains(&l) {
                return Err(format!("`oklch()`'s lightness `{l}` is outside 0 to 1 (0% to 100%)"));
            }
            // CSS Color 4: 100% chroma is 0.4.
            let c = match c {
                Value::Number(n, Unit::None) => num(n)?,
                Value::Number(n, Unit::Percent) => num(n)? / 100.0 * 0.4,
                other => return Err(format!("`oklch()`'s chroma is a number or a percentage, not `{other}`")),
            };
            if c < 0.0 {
                return Err(format!("`oklch()`'s chroma `{c}` is negative"));
            }
            let h = match h {
                Value::Number(n, Unit::None) => num(n)?,
                other => return Err(format!("`oklch()`'s hue is a bare number of degrees, like `264`, not `{other}`")),
            };
            gamut(name, args, oklch_to_linear(l, c, h))?
        }
        "color" => {
            let Some((space, rest)) = channels.split_first() else {
                return Err("`color()` takes a colour space and three channels: `color(srgb 1 0 0)`".into());
            };
            let space = match space {
                Value::Keyword(k) => k.as_str(),
                other => return Err(format!("`color()`'s first word is its colour space -- `srgb`, `srgb-linear` or `display-p3` -- not `{other}`")),
            };
            let rest: Vec<&Value> = rest.to_vec();
            let [r, g, b] = three(name, &rest)?;
            let unit = |v: &Value| -> Result<f64, String> {
                match v {
                    Value::Number(n, Unit::None) => num(n),
                    Value::Number(n, Unit::Percent) => Ok(num(n)? / 100.0),
                    other => Err(format!("`color()`'s channels are numbers from 0 to 1 or percentages, not `{other}`")),
                }
            };
            let (r, g, b) = (unit(r)?, unit(g)?, unit(b)?);
            match space {
                "srgb" => gamut(name, args, [r, g, b].map(srgb_to_linear))?,
                "srgb-linear" => gamut(name, args, [r, g, b])?,
                "display-p3" => gamut(name, args, p3_to_linear_srgb([r, g, b].map(srgb_to_linear)))?,
                other => {
                    return Err(format!(
                        "`color({other} ..)`: the colour spaces are `srgb`, `srgb-linear` and `display-p3`"
                    ))
                }
            }
        }
        _ => unreachable!("is_colour_function"),
    };
    let [r, g, b] = rgb.map(to_byte);
    Ok([r, g, b, to_byte(a)])
}

/// The channel values and the alpha, from either spelling.
fn split<'a>(name: &str, args: &'a [Value]) -> Result<(Vec<&'a Value>, Option<&'a Value>), String> {
    // `rgb(1 2 3 / 50%)` is one argument, a list; `rgba(1, 2, 3, 0.5)` is
    // four.
    let flat: Vec<&Value> = match args {
        [Value::List(items)] => items.iter().collect(),
        _ => {
            if args.iter().any(|a| matches!(a, Value::List(_))) {
                return Err(format!(
                    "`{name}()`: separate its values with spaces or with commas, not both"
                ));
            }
            args.iter().collect()
        }
    };
    let slash = |v: &&Value| matches!(v, Value::Keyword(k) if k == "/");
    match flat.iter().position(slash) {
        Some(at) => {
            let (before, after) = (&flat[..at], &flat[at + 1..]);
            match after {
                [a] if !slash(a) => Ok((before.to_vec(), Some(a))),
                _ => Err(format!("`{name}()`: one alpha after the `/`")),
            }
        }
        None => {
            // The comma form's fourth value is its alpha; `color()` has a
            // space word first, so its fourth is a channel.
            let n = if name == "color" { 4 } else { 3 };
            if flat.len() == n + 1 && args.len() > 1 {
                Ok((flat[..n].to_vec(), Some(flat[n])))
            } else {
                Ok((flat, None))
            }
        }
    }
}

fn three<'a>(name: &str, v: &[&'a Value]) -> Result<[&'a Value; 3], String> {
    match v {
        [a, b, c] => Ok([a, b, c]),
        _ => Err(format!("`{name}()` takes three channels and an optional alpha, not {}", v.len())),
    }
}

fn alpha_of(name: &str, v: &Value) -> Result<f64, String> {
    let a = match v {
        Value::Number(n, Unit::None) => num(n)?,
        Value::Number(n, Unit::Percent) => num(n)? / 100.0,
        other => return Err(format!("`{name}()`'s alpha is a number from 0 to 1 or a percentage, not `{other}`")),
    };
    if !(0.0..=1.0).contains(&a) {
        return Err(format!("`{name}()`'s alpha `{v}` is outside 0 to 1 (0% to 100%)"));
    }
    Ok(a)
}

fn num(text: &str) -> Result<f64, String> {
    text.parse::<f64>().ok().filter(|v| v.is_finite()).ok_or_else(|| format!("`{text}` is not a number"))
}

/// An encoded channel in `0.0..=1.0` as its byte, rounded half up.
fn to_byte(v: f64) -> u8 {
    (v * 255.0 + 0.5).clamp(0.0, 255.0) as u8
}

/// Linear sRGB in, encoded sRGB out — or the refusal, naming the nearest
/// colour in gamut (each channel clamped to `0..=1`, the **gamut clamp**).
fn gamut(name: &str, args: &[Value], linear: [f64; 3]) -> Result<[f64; 3], String> {
    let enc = linear.map(linear_to_srgb);
    // Half a step of the encoding either side rounds into range.
    let half = 0.5 / 255.0;
    if enc.iter().any(|v| !v.is_finite() || *v < -half || *v > 1.0 + half) {
        let near = enc.map(|v| to_byte(if v.is_finite() { v.clamp(0.0, 1.0) } else { 0.0 }));
        let written = Value::Function(name.into(), args.to_vec());
        return Err(format!(
            "`{written}` is outside sRGB (red {:.3}, green {:.3}, blue {:.3} of 0 to 1); the nearest colour \
             in it is `#{:02x}{:02x}{:02x}` -- write that, or {}",
            enc[0],
            enc[1],
            enc[2],
            near[0],
            near[1],
            near[2],
            if name == "oklch" { "lower the chroma" } else { "a colour inside sRGB" }
        ));
    }
    Ok(enc.map(|v| v.clamp(0.0, 1.0)))
}

fn srgb_to_linear(v: f64) -> f64 {
    if v <= 0.04045 {
        v / 12.92
    } else {
        ((v + 0.055) / 1.055).powf(2.4)
    }
}

fn linear_to_srgb(v: f64) -> f64 {
    if v.abs() <= 0.003_130_8 {
        v * 12.92
    } else {
        v.signum() * (1.055 * v.abs().powf(1.0 / 2.4) - 0.055)
    }
}

/// OkLCh to linear sRGB: Björn Ottosson's Oklab matrices, the ones Lumen's
/// OkLCh constructor uses (`lumen-core/src/color.rs`).
fn oklch_to_linear(l: f64, c: f64, h_deg: f64) -> [f64; 3] {
    let h = h_deg.to_radians();
    let (a, b) = (c * h.cos(), c * h.sin());
    let l_ = l + 0.396_337_78 * a + 0.215_803_76 * b;
    let m_ = l - 0.105_561_346 * a - 0.063_854_17 * b;
    let s_ = l - 0.089_484_18 * a - 1.291_485_5 * b;
    let (l, m, s) = (l_ * l_ * l_, m_ * m_ * m_, s_ * s_ * s_);
    [
        4.076_741_7 * l - 3.307_711_6 * m + 0.230_969_94 * s,
        -1.268_438 * l + 2.609_757_4 * m - 0.341_319_38 * s,
        -0.004_196_086_3 * l - 0.703_418_6 * m + 1.707_614_7 * s,
    ]
}

/// Linear Display P3 to linear sRGB (CSS Color 4's matrices, multiplied
/// through XYZ D65).
fn p3_to_linear_srgb([r, g, b]: [f64; 3]) -> [f64; 3] {
    [
        1.224_940_176_280_559_8 * r - 0.224_940_176_280_559_96 * g,
        -0.042_056_954_709_688_16 * r + 1.042_056_954_709_688 * g,
        -0.019_637_554_590_334_432 * r - 0.078_636_045_550_631_88 * g + 1.098_273_600_140_966_3 * b,
    ]
}
