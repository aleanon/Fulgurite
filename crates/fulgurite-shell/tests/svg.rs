//! T15.12: that `Renderer` admits a second implementation.
//!
//! The architectural claim M10a made and nothing had tested from the
//! other side: a renderer is a consumer of the command list, not the
//! definition of one. This is the first non-rasterising one, which is a
//! stronger test than a second rasteriser would have been.
//!
//! Since M51/T51.6 the vocabulary test is exhaustive **by construction**:
//! `kind` matches every `Cmd` variant with no wildcard, so a new command
//! does not compile here until it is placed, and each command must emit
//! its own element.

use fulgurite::display::{Cmd, Color, GradKind, GradShape, ImageId, Material, Renderer, Stops, Scene};
use fulgurite::{DisplayList, Point};
use fulgurite_shell::svg::Svg;

const RED: Color = Color(255, 0, 0, 255);

fn render(f: impl FnOnce(&mut DisplayList)) -> String {
    let mut l = DisplayList::new();
    f(&mut l);
    let mut s = Svg::new();
    s.render_scene(Scene::whole(&l, 100, 50));
    s.finish()
}

#[test]
fn it_produces_a_document_with_the_right_viewport() {
    let out = render(|l| l.rect([0.0, 0.0, 10.0, 10.0], RED));
    assert!(out.starts_with("<svg xmlns="));
    assert!(out.contains(r#"viewBox="0 0 100 50""#));
    assert!(out.ends_with("</svg>"));
}

/// How many `Cmd` variants there are. Bumped by hand, which is the point:
/// a new variant does not compile in [`kind`] until it has an index, and
/// once it has one [`the_whole_command_vocabulary_renders`] refuses to
/// pass until [`one_of_each`] draws it.
#[cfg(not(fulgurite_shader))]
const KINDS: usize = 12;
/// M83/T83.3: the shader bracket's two variants, in a `fulgurite_shader` build.
#[cfg(fulgurite_shader)]
const KINDS: usize = 14;

/// A stable index per command kind, from an **exhaustive** match with no
/// wildcard arm — M51/T51.6. "The whole vocabulary" is made true by the
/// compiler rather than by a sentence that goes stale: the first version
/// of this test drew seven kinds and said "every", and missed the border
/// and glass.
fn kind(c: &Cmd) -> (usize, &'static str) {
    match c {
        Cmd::Rect { .. } => (0, "Rect"),
        Cmd::RoundedRect { .. } => (1, "RoundedRect"),
        Cmd::StrokedRect { .. } => (2, "StrokedRect"),
        Cmd::Shadow { .. } => (3, "Shadow"),
        Cmd::Text { .. } => (4, "Text"),
        Cmd::Line { .. } => (5, "Line"),
        Cmd::Gradient { .. } => (6, "Gradient"),
        Cmd::Image { .. } => (7, "Image"),
        Cmd::Glass { .. } => (8, "Glass"),
        Cmd::PushClip { .. } => (9, "PushClip"),
        Cmd::PopClip => (10, "PopClip"),
        Cmd::Path { .. } => (11, "Path"),
        #[cfg(fulgurite_shader)]
        Cmd::Shader { .. } => (12, "Shader"),
        #[cfg(fulgurite_shader)]
        Cmd::ShaderEnd => (13, "ShaderEnd"),
    }
}

/// One of every command: the list to render, the index of the command
/// being judged in it, and the element its SVG must contain.
///
/// `PopClip` is judged in context: a pop with nothing open emits nothing
/// by design, so its sample opens a clip first and its evidence is that
/// the group closes *before* the rect drawn after it — a pop that
/// emitted nothing would leave the rect inside the group, closed only at
/// the end of the document.
#[cfg(fulgurite_shader)]
fn shader(rect: [f32; 4]) -> Cmd {
    Cmd::Shader { rect, id: fulgurite::display::ShaderId(0), uniforms: (0, 0) }
}

fn one_of_each() -> Vec<(Vec<Cmd>, usize, &'static str)> {
    let r = [0.0, 0.0, 10.0, 10.0];
    let clip = Cmd::PushClip { rect: r };
    vec![
        (vec![Cmd::Rect { rect: r, color: RED }], 0, r#"<rect x="0.00" y="0.00" width="10.00" height="10.00" fill="#),
        (vec![Cmd::RoundedRect { rect: r, color: RED, radius: 4.0 }], 0, r#"rx="4.00" fill="#),
        (vec![Cmd::StrokedRect { rect: r, color: RED, radius: 4.0, width: 2.0 }], 0, r#"stroke-width="2.00""#),
        (vec![Cmd::Shadow { rect: r, color: RED, radius: 4.0, spread: 3.0, offset: Default::default() }], 0, r#"opacity="0.35""#),
        (vec![Cmd::Text { rect: [0.0, 0.0, 50.0, 16.0], text: (0, 2), size: 12.0, weight: 400.0, line_height: 0, look: fulgurite::style::TextLook::START, color: RED }], 0, ">hi</text>"),
        (vec![Cmd::Line { a: Point { x: 0.0, y: 0.0 }, b: Point { x: 9.0, y: 9.0 }, width: 2.0, color: RED }], 0, "<line"),
        (vec![Cmd::Gradient { rect: r, stops: Stops::two(RED, Color(0, 0, 255, 255)), kind: GradKind::Linear, geom: [0.0; 3], corner: 0.0 }], 0, "<linearGradient"),
        (vec![Cmd::Image { rect: r, id: ImageId(3), tint: RED, frame: 2 }], 0, r#"data-image="3" data-frame="2""#),
        (vec![Cmd::Glass { rect: r, radius: 4.0, material: Material::FROSTED }], 0, r#"data-blur="12.00""#),
        (vec![clip], 0, r#"<g clip-path="url(#c0)">"#),
        (vec![clip, Cmd::PopClip, Cmd::Rect { rect: r, color: RED }], 1, r#"</g><rect"#),
        // M82/T82.5: its two elements are the `Move` and `Line` the test
        // puts in the list's store.
        (
            vec![Cmd::Path { rect: r, els: (0, 2), fill: RED, stroke: Color(0, 0, 0, 0), width: 0.0 }],
            0,
            r#"<path d="M0.00 0.00 L9.00 9.00" fill="rgba(255,0,0,1.000)" fill-rule="nonzero" stroke="none""#,
        ),
        // M83/T83.3: a bracket is a `clipPath` group around its fallback,
        // and its end closes the group, judged in context like `PopClip`.
        #[cfg(fulgurite_shader)]
        (vec![shader(r)], 0, r#"<g clip-path="url(#c0)">"#),
        #[cfg(fulgurite_shader)]
        (vec![shader(r), Cmd::ShaderEnd, Cmd::Rect { rect: r, color: RED }], 1, r#"</g><rect"#),
    ]
}

/// **Every command in the vocabulary emits its element** — M51/T51.6
/// (R9-F10).
///
/// The test this replaces drew seven kinds and matched six substrings
/// against the whole document; it had no border and no glass, so with
/// both SVG arms emitting nothing (scratch commit c75d6c4) the suite was
/// green. Each command is now rendered on its own and must produce its
/// own element, and the kinds drawn must be all of them.
#[test]
fn the_whole_command_vocabulary_renders() {
    let mut covered = [false; KINDS];
    let mut missing = Vec::new();
    for (cmds, judged, marker) in one_of_each() {
        let (k, name) = kind(&cmds[judged]);
        covered[k] = true;
        let mut l = DisplayList::new();
        l.text.push_str("hi");
        l.paths.extend([
            fulgurite::display::PathEl::Move(Point { x: 0.0, y: 0.0 }),
            fulgurite::display::PathEl::Line(Point { x: 9.0, y: 9.0 }),
        ]);
        l.cmds.extend(cmds.iter().copied());
        let mut s = Svg::new();
        s.render_scene(Scene::whole(&l, 100, 50));
        let out = s.finish();
        if !out.contains(marker) {
            missing.push(name);
            println!("{name}: {marker} missing from: {out}");
        }
    }
    let undrawn: Vec<usize> = (0..KINDS).filter(|k| !covered[*k]).collect();
    println!("{KINDS} command kinds, {} drawn; missing elements: {missing:?}", KINDS - undrawn.len());
    assert!(undrawn.is_empty(), "command kinds with no sample in one_of_each: {undrawn:?}");
    assert!(missing.is_empty(), "commands whose SVG element is missing: {missing:?}");
}

/// The failure that shows up in someone else's tool, days later.
#[test]
fn text_is_xml_escaped() {
    let out = render(|l| l.text([0.0, 0.0, 50.0, 16.0], "a < b & \"c\"", 12.0, RED));
    assert!(out.contains("a &lt; b &amp; &quot;c&quot;"), "{out}");
    assert!(!out.contains("a < b &"), "a raw ampersand makes the document unparseable");
}

/// XML 1.0's `Char` production: what a document may hold at all, even
/// as a character reference.
fn is_xml_char(c: char) -> bool {
    matches!(c, '\t' | '\n' | '\r' | '\u{20}'..='\u{D7FF}' | '\u{E000}'..='\u{FFFD}' | '\u{10000}'..)
}

/// **A control character in a label does not make the export
/// unparseable** -- M94d, R-h-close-54. XML 1.0 forbids C0 controls but
/// tab, LF and CR, and U+FFFE/U+FFFF, even escaped, so a pasted vertical
/// tab used to give a document no parser opens (expat: "not well-formed
/// (invalid token)"). The other direction: tab, LF and CR are XML and are
/// kept, and the text around a dropped control is written whole.
#[test]
fn a_label_holding_a_control_character_still_parses() {
    let mut label: String = (0u32..0x20).filter_map(char::from_u32).collect();
    label.push_str("tab\u{b}here\u{FFFE}\u{FFFF}\u{7f}");
    let out = render(|l| l.text([0.0, 0.0, 50.0, 16.0], &label, 12.0, RED));
    let bad: Vec<String> = out.chars().filter(|c| !is_xml_char(*c)).map(|c| format!("U+{:04X}", c as u32)).collect();
    println!("{} characters outside XML's Char production (bound 0): {bad:?}", bad.len());
    assert!(bad.is_empty(), "the export holds characters XML forbids: {bad:?}");
    assert!(out.contains("\t\n\r"), "tab, LF and CR are XML and are kept: {out}");
    assert!(out.contains("tabhere"), "the text around a dropped control is written: {out}");
    assert!(out.contains('\u{7f}'), "DEL is an XML Char and is kept: {out}");
}

/// **A decoration is SVG's `text-decoration`** — M64/T64.12; none writes
/// no attribute, so an export that sets nothing is what it was.
#[test]
fn a_decoration_is_written_as_text_decoration() {
    use fulgurite::style::{TextAlign, TextDecoration, TextLook};
    for (d, want) in [
        (TextDecoration::None, None),
        (TextDecoration::Underline, Some(r#" text-decoration="underline""#)),
        (TextDecoration::LineThrough, Some(r#" text-decoration="line-through""#)),
    ] {
        let out = render(|l| l.text_run([0.0, 0.0, 50.0, 16.0], "hi", 12.0, 400.0, 0, TextLook::new(TextAlign::Start, d), RED));
        println!("{d:?}: {}", out.lines().find(|l| l.contains("<text")).unwrap_or(""));
        match want {
            Some(w) => assert!(out.contains(w), "{d:?} wrote no `text-decoration`: {out}"),
            None => assert!(!out.contains("text-decoration"), "no decoration wrote one: {out}"),
        }
    }
}

#[test]
fn clips_open_and_close_as_groups() {
    let out = render(|l| {
        l.push_clip([0.0, 0.0, 10.0, 10.0]);
        l.rect([0.0, 0.0, 5.0, 5.0], RED);
        l.pop_clip();
    });
    assert_eq!(out.matches("<g clip-path=").count(), 1);
    assert_eq!(out.matches("</g>").count(), 1);
    assert!(out.contains("<clipPath"));
}

/// A renderer must not trust the list to be balanced, exactly as the
/// canvas does not — an unbalanced one must still parse.
#[test]
fn an_unbalanced_clip_still_closes() {
    let out = render(|l| {
        l.push_clip([0.0, 0.0, 10.0, 10.0]);
        l.rect([0.0, 0.0, 5.0, 5.0], RED);
        // no pop
    });
    assert_eq!(out.matches("<g clip-path=").count(), 1);
    assert_eq!(out.matches("</g>").count(), 1, "closed anyway");
    assert!(out.ends_with("</svg>"));
}

#[test]
fn rendering_twice_does_not_accumulate() {
    // `defs` and the clip depth are per-frame state; a renderer reused
    // across frames must not grow.
    let mut l = DisplayList::new();
    l.gradient([0.0, 0.0, 10.0, 10.0], Stops::two(RED, RED), GradShape::Linear { angle: 0.0 }, 0.0);
    let mut s = Svg::new();
    s.render_scene(Scene::whole(&l, 100, 50));
    let first = s.finish();
    let mut s = Svg::new();
    s.render_scene(Scene::whole(&l, 100, 50));
    s.render_scene(Scene::whole(&l, 100, 50));
    assert_eq!(s.finish().len(), first.len(), "a second frame is the same size");
}

/// M82/T82.1: **a stop's offset is written as a fraction, not its
/// byte.** `Stops::at` is in 1/255 steps; `{:.3}` ignores precision on an
/// integer, so writing the raw byte compiles and emits `offset="51"`.
#[test]
fn a_stop_offset_is_written_as_a_fraction() {
    let stops = Stops {
        at: [0, 51, 255, 0],
        color: [RED, Color(0, 255, 0, 255), Color(0, 0, 255, 255), RED],
        len: 3,
    };
    let out = render(|l| l.gradient([0.0, 0.0, 10.0, 10.0], stops, GradShape::Linear { angle: 0.0 }, 0.0));
    let offsets: Vec<&str> = out.match_indices("offset=\"").map(|(i, m)| {
        let rest = &out[i + m.len()..];
        &rest[..rest.find('"').unwrap()]
    }).collect();
    println!("stop offsets written: {offsets:?} (want the middle one 0.200)");
    assert_eq!(offsets.len(), 3, "setup: three stops must be written");
    assert_eq!(offsets[1], "0.200", "the middle stop at 51/255 was not written as 0.200");
}

/// M82/T82.2: **a radial, rounded gradient writes a `<radialGradient>`
/// in user space and the corner as `rx`.** A radial written as the
/// linear arm would still render something, so the element is asserted
/// by name, with its resolved centre and radius printed.
#[test]
fn a_radial_rounded_gradient_writes_radial_gradient_and_rx() {
    let out = render(|l| {
        l.gradient(
            [0.0, 0.0, 40.0, 20.0],
            Stops::two(RED, Color(0, 0, 255, 255)),
            GradShape::Radial { center: [0.25, 0.5], radius: 1.0 },
            6.0,
        )
    });
    let radial = out.find("<radialGradient").map(|i| &out[i..i + out[i..].find('>').unwrap() + 1]);
    println!("radial: {radial:?}; linear present: {}; rx=\"6.00\" present: {}", out.contains("<linearGradient"), out.contains(r#"rx="6.00""#));
    // Centre (10, 10); the farthest corner is (40, 0) or (40, 20), at
    // sqrt(30² + 10²) = 31.62.
    assert_eq!(
        radial,
        Some(r#"<radialGradient id="g0" gradientUnits="userSpaceOnUse" cx="10.00" cy="10.00" r="31.62">"#),
        "a radial gradient was not written as a <radialGradient> at its resolved centre and radius"
    );
    assert!(!out.contains("<linearGradient"), "a radial also wrote a linear gradient");
    assert!(out.contains(r#"rx="6.00""#), "the gradient's corner was not written as rx");
}

/// Every value of `attr="…"` in `out`, in document order.
fn attr_values<'a>(out: &'a str, attr: &str) -> Vec<&'a str> {
    let key = format!("{attr}=\"");
    out.match_indices(&key)
        .map(|(i, m)| {
            let rest = &out[i + m.len()..];
            &rest[..rest.find('"').unwrap()]
        })
        .collect()
}

/// M91/R-l-8: **sibling clips get distinct ids.** The id was the open
/// depth, so the second clip at depth 0 wrote a second `id="c0"`, and
/// every renderer resolves `url(#c0)` to the first definition: the red
/// rect at 50..100 was clipped to [0,0,10,10] and vanished from the
/// export. `clips_open_and_close_as_groups` opens one clip, so it could
/// not see this.
#[test]
fn sibling_clips_get_distinct_ids() {
    let out = render(|l| {
        l.push_clip([0.0, 0.0, 10.0, 10.0]);
        l.rect([0.0, 0.0, 10.0, 10.0], RED);
        l.pop_clip();
        l.push_clip([50.0, 50.0, 100.0, 100.0]);
        l.rect([50.0, 50.0, 100.0, 100.0], RED);
        l.pop_clip();
        // A nested pair, so the depth and the id are visibly different
        // things: depth 1 under the third depth-0 clip.
        l.push_clip([0.0, 0.0, 40.0, 40.0]);
        l.push_clip([0.0, 0.0, 20.0, 20.0]);
        l.rect([0.0, 0.0, 20.0, 20.0], RED);
        l.pop_clip();
        l.pop_clip();
    });
    let defs: Vec<&str> = out
        .match_indices("<clipPath id=\"")
        .map(|(i, m)| {
            let rest = &out[i + m.len()..];
            &rest[..rest.find('"').unwrap()]
        })
        .collect();
    let uses: Vec<&str> = attr_values(&out, "clip-path");
    println!("clipPath ids: {defs:?}; clip-path uses: {uses:?}");
    assert_eq!(defs.len(), 4, "setup: four clips must be written");
    let mut sorted = defs.clone();
    sorted.sort();
    sorted.dedup();
    assert_eq!(sorted.len(), defs.len(), "two <clipPath> elements share an id: {defs:?}");
    // Each group references its own definition, in order.
    let want: Vec<String> = defs.iter().map(|d| format!("url(#{d})")).collect();
    assert_eq!(uses, want, "a group does not reference the clipPath written for it");
    // The second group's definition is the 50..100 rect, not the first's.
    let second = &out[out.find(&format!("<clipPath id=\"{}\"", defs[1])).unwrap()..];
    assert!(
        second.starts_with(&format!(r#"<clipPath id="{}"><rect x="50.00" y="50.00" width="50.00" height="50.00"/>"#, defs[1])),
        "the second clip's definition is not its own rect"
    );
}

/// M91/R-l-9: **a linear gradient's endpoints are the canvas's.** The
/// canvas puts t = 0 and t = 1 on the box's extreme corners along the
/// axis (`GradAxis`); the writer put them on the inscribed unit
/// diameter in bounding-box units, which compresses a diagonal and skews
/// a non-square box. Every earlier linear test used angle 0, where the
/// two agree. Each endpoint is mapped back through the canvas's own
/// `GradAxis::t` and must land on 0 and 1.
#[test]
fn a_linear_gradient_spans_the_canvas_axis() {
    use fulgurite::display::GradAxis;
    use std::f32::consts::FRAC_PI_4;
    for (rect, angle) in [
        ([0.0f32, 0.0, 100.0, 100.0], FRAC_PI_4),
        ([10.0, 20.0, 210.0, 120.0], FRAC_PI_4),
        ([10.0, 20.0, 210.0, 120.0], 2.0),
        ([0.0, 0.0, 100.0, 40.0], 0.0),
    ] {
        let out = render(|l| l.gradient(rect, Stops::two(RED, Color(0, 0, 255, 255)), GradShape::Linear { angle }, 0.0));
        let lin = out.find("<linearGradient").map(|i| &out[i..i + out[i..].find('>').unwrap() + 1]).expect("setup: a <linearGradient>");
        let num = |a: &str| attr_values(lin, a)[0].parse::<f32>().unwrap();
        let user = attr_values(lin, "gradientUnits").first() == Some(&"userSpaceOnUse");
        // In objectBoundingBox units (the default) a coordinate is a
        // fraction of the box; map it to user space to compare.
        let map = |x: f32, y: f32| {
            if user {
                (x, y)
            } else {
                (rect[0] + x * (rect[2] - rect[0]), rect[1] + y * (rect[3] - rect[1]))
            }
        };
        let (x1, y1) = map(num("x1"), num("y1"));
        let (x2, y2) = map(num("x2"), num("y2"));
        let axis = GradAxis::new(rect, GradKind::Linear, [angle, 0.0, 0.0]);
        let (t1, t2) = (axis.t(x1, y1), axis.t(x2, y2));
        println!("rect {rect:?} angle {angle}: {lin}\n  canvas t at start {t1:.4} (want 0), at end {t2:.4} (want 1), bound 0.01");
        assert!(t1.abs() < 0.01, "the SVG start point is at canvas t = {t1}, not 0");
        assert!((t2 - 1.0).abs() < 0.01, "the SVG end point is at canvas t = {t2}, not 1");
        // The direction: in user space the vector must be parallel to
        // the canvas's axis, or a non-square box skews the isolines.
        let (dx, dy) = (x2 - x1, y2 - y1);
        let cross = dx * angle.sin() - dy * angle.cos();
        println!("  direction cross product {cross:.4} (want 0), bound 0.05");
        assert!(cross.abs() < 0.05, "the SVG gradient vector is not along the canvas's axis (cross {cross})");
    }
}

/// The first element named `tag` in `out`, up to its closing `>`.
fn element<'a>(out: &'a str, tag: &str) -> Option<&'a str> {
    let body = &out[out.find("</defs>")?..];
    let i = body.find(&format!("<{tag} "))?;
    Some(&body[i..i + body[i..].find('>')? + 1])
}

/// M91/R-l-36: **a border as wide as its box is a filled box, as both
/// rasterisers draw it.** The writer inset the path by half the width
/// and sized it `side - width`, so a width reaching the smaller side
/// wrote `width="0.00" height="0.00"`, and SVG does not render a rect
/// with a zero side at all. `software.rs` and `shader.wgsl` clamp the
/// border to half the smaller side and fill (R-close-6). The vocabulary
/// test's sample is a 2 px border on a 10 px box, far from the clamp.
#[test]
fn a_border_as_wide_as_its_box_is_a_filled_rect() {
    for (rect, width) in [([0.0f32, 0.0, 10.0, 10.0], 10.0f32), ([0.0, 0.0, 30.0, 10.0], 5.0), ([0.0, 0.0, 30.0, 10.0], 255.0)] {
        let out = render(|l| l.stroked_rect(rect, RED, 0.0, width));
        let el = element(&out, "rect").expect("setup: the border must write a <rect>");
        let num = |a: &str| attr_values(el, a)[0].parse::<f32>().unwrap();
        let (w, h) = (num("width"), num("height"));
        println!("rect {rect:?} border {width}: {el}\n  written width {w} height {h} (want {} x {}, both > 0)", rect[2] - rect[0], rect[3] - rect[1]);
        assert!(w > 0.0 && h > 0.0, "a border filling its box wrote a zero-size rect, which SVG does not render: {el}");
        assert_eq!((w, h), (rect[2] - rect[0], rect[3] - rect[1]), "a border filling its box is not the whole box");
        assert!(el.contains(r#"fill="rgba(255,0,0,1.000)""#), "the filled box is not filled with the border's colour: {el}");
        assert!(!el.contains("stroke-width"), "a filled box still carries a stroke, which would paint outside it: {el}");
    }
    // The other direction: a border that leaves a hole is still a stroke,
    // inset by half its width.
    let out = render(|l| l.stroked_rect([0.0, 0.0, 30.0, 10.0], RED, 0.0, 2.0));
    let el = element(&out, "rect").unwrap();
    println!("hollow: {el}");
    assert_eq!(el, r#"<rect x="1.00" y="1.00" width="28.00" height="8.00" rx="0.00" fill="none" stroke="rgba(255,0,0,1.000)" stroke-width="2.00"/>"#);
}

/// M91/R-l-40: **a text run is clipped to its rect**, which is
/// `Cmd::Text`'s contract for a renderer since D11 (R-close-2): the
/// canvas and the GPU cut ink at the rect's edges, and the export showed
/// a long label in a narrow box whole. The `<text>` must sit in a group
/// whose `clipPath` is the run's own rect, and the group must close
/// before the next command.
#[test]
fn a_text_run_is_clipped_to_its_rect() {
    let out = render(|l| {
        l.text([5.0, 4.0, 25.0, 20.0], "a long label", 12.0, RED);
        l.rect([0.0, 30.0, 10.0, 40.0], RED);
    });
    let body = &out[out.find("</defs>").unwrap()..];
    let uses = attr_values(body, "clip-path");
    println!("clip-path uses: {uses:?}\ndocument: {out}");
    assert_eq!(uses.len(), 1, "the text run is not inside a clipped group");
    let id = uses[0].trim_start_matches("url(#").trim_end_matches(')');
    let def = format!(r#"<clipPath id="{id}"><rect x="5.00" y="4.00" width="20.00" height="16.00"/></clipPath>"#);
    assert!(out.contains(&def), "the group's clipPath is not the run's rect; want {def}");
    // The text is inside the group and the rect after it is not.
    let (g, t, end, r) = (body.find("<g clip-path").unwrap(), body.find("<text").unwrap(), body.find("</g>").unwrap(), body.find("<rect").unwrap());
    println!("offsets: group {g} < text {t} < close {end} < next rect {r}");
    assert!(g < t && t < end && end < r, "the clip group does not wrap the text alone");
}
