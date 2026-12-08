//! **Every line break a measurer makes is one the predicate names** —
//! M98/T98.6 (`docs/plan-review-fixes-f0cbf519.md`, R-m-widgets-text-1).
//!
//! `fulgurite::text::ends_line` is the one answer to "does this character
//! end a line". The filters and cuts of the text widgets ask it, so it is
//! only right if every measurer breaks a line at exactly its set: a
//! character a measurer breaks at and the predicate does not name reaches
//! a single-line value and lays it out on two lines (U+2028 did, until
//! this task). So the set is not trusted, it is read from the measurers:
//! **every scalar value of the Basic Multilingual Plane**, each between two
//! letters, shaped by each of the four measurers, and a character "breaks"
//! when the second letter lands on a later line than the first.
//!
//! - **Basic**: the shell's fontdue stack, which breaks by fontdue's own
//!   line breaker;
//! - **Complex**: the same stack in `Shaping::Complex`, which breaks by
//!   `unicode_linebreak`'s mandatory class through `fulgurite-text`;
//! - **Baked**: core's `BakedFace`, the firmware's;
//! - **Block**: core's `BlockMetrics` stand-in, which reports no clusters
//!   and is read by its height.
//!
//! Not circular: neither of the first two calls the predicate to decide a
//! break. And `"a\r\na"` must break once, on every measurer.

use fulgurite::font::{BakedFace, Glyph};
use fulgurite::text::ends_line;
use fulgurite::{BlockMetrics, Cluster, GlyphSink, TextMeasure};
use fulgurite_shell::fonts::Shaping;
use fulgurite_shell::text::{FontMetrics, FontStack};

#[path = "fonts/pinned.rs"]
mod pinned;

const PX: f32 = 16.0;

struct Lines(Vec<Cluster>);

impl GlyphSink for Lines {
    fn cluster(&mut self, c: Cluster) {
        self.0.push(c);
    }
}

/// How many lines `s` broke into, by the measurer's own account.
fn breaks(m: &mut dyn TextMeasure, clusters: bool, s: &str) -> u32 {
    if clusters {
        let mut k = Lines(Vec::new());
        m.shape(s, PX, 400.0, f32::INFINITY, &mut k);
        let first = k.0.iter().find(|c| c.byte == 0).map_or(0, |c| c.line);
        let last = k.0.iter().filter(|c| c.byte as usize >= s.len() - 1).map(|c| c.line).max();
        let last = last.or_else(|| k.0.iter().map(|c| c.line).max()).unwrap_or(0);
        last.saturating_sub(first)
    } else {
        let h = m.measure(s, PX, f32::INFINITY).h;
        (h / PX).round() as u32 - 1
    }
}

static GLYPHS: [Glyph; 1] = [Glyph { ch: 'a', advance: 8.0, off: 0, w: 0, h: 0, left: 0, top: 0 }];

fn baked() -> BakedFace {
    BakedFace { px: PX, line_height: 19.0, ascent: 15.0, glyphs: &GLYPHS, cov: &[], bpp: 8 }
}

#[test]
fn every_measurer_breaks_a_line_at_the_predicates_set_and_only_there() {
    sweep("");
}

/// **The same set with a right-to-left character present** — M99/T99.12
/// (`docs/plan-review-fixes-a78486f0.md`, R-n-text-5). An RTL character
/// makes the shaper build bidi levels, and bidi has its own paragraph
/// separators (class B: LF, CR, U+001C–U+001E, NEL, U+2029). Paragraphs
/// were taken from those, so `\r\n` was two paragraphs (two breaks) and
/// U+001C–U+001E broke a line no other measurer breaks. Every BMP scalar
/// again, each after a Hebrew letter, on all four measurers, held to the
/// left-to-right run's set.
#[test]
fn with_a_right_to_left_character_every_measurer_breaks_at_the_same_set() {
    sweep("\u{5d0}");
}

/// The sweep, each string `prefix`, `a`, the scalar, `a`.
fn sweep(prefix: &str) {
    let bytes = pinned::bytes();
    let mut basic = FontMetrics::new(FontStack::from_static(bytes, None).expect("the pinned face parses"));
    let mut complex =
        FontMetrics::new(FontStack::from_static(bytes, None).expect("the pinned face parses").with_shaping(Shaping::Complex));
    let mut baked = baked();
    let mut block = BlockMetrics;
    let measurers: [(&str, &mut dyn TextMeasure, bool); 4] =
        [("basic", &mut basic, true), ("complex", &mut complex, true), ("baked", &mut baked, true), ("block", &mut block, false)];
    let want: Vec<char> = (0..=0xFFFFu32).filter_map(char::from_u32).filter(|&c| ends_line(c)).collect();
    let mut wrong = Vec::new();
    for (name, m, clusters) in measurers {
        let mut broke = Vec::new();
        let mut shaped = 0u32;
        let mut buf = String::new();
        for c in (0..=0xFFFFu32).filter_map(char::from_u32) {
            buf.clear();
            buf.push_str(prefix);
            buf.push('a');
            buf.push(c);
            buf.push('a');
            shaped += 1;
            if breaks(m, clusters, &buf) > 0 {
                broke.push(c);
            }
        }
        let crlf = breaks(m, clusters, &format!("{prefix}a\r\na"));
        let extra: Vec<String> = broke.iter().filter(|c| !want.contains(c)).map(|c| format!("U+{:04X}", *c as u32)).collect();
        let missing: Vec<String> = want.iter().filter(|c| !broke.contains(c)).map(|c| format!("U+{:04X}", *c as u32)).collect();
        println!(
            "{name:<8} prefix {prefix:?} shaped {shaped} scalars; breaks at {} (want {}); not named {extra:?}; named, no break {missing:?}; \"a\\r\\na\" breaks {crlf} (want 1)",
            broke.len(),
            want.len()
        );
        if !extra.is_empty() || !missing.is_empty() {
            wrong.push(format!("{name}: breaks where the predicate does not say {extra:?}, and not where it does {missing:?}"));
        }
        if crlf != 1 {
            wrong.push(format!("{name}: \"a\\r\\na\" broke {crlf} times, want 1"));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

// ---- the widgets, on the same predicate --------------------------------
//
// R7's probes (`r7-widgets-text/fuzz/src/bin/ls.rs` and `ell.rs`), on the
// pinned face: a single-line `TextInput` kept a line or paragraph
// separator typed or pasted into it, and laid its value out on three
// lines in a one-line box; an `Ellipsis` `Label` holding U+2028, U+2029 or
// a lone `\r` laid out on two lines, uncut, since its cut ended the
// visible line only at `'\n'`.

mod widgets {
    use super::pinned;
    use fulgurite::style::{Patch, Rule, Selector, TextOverflow};
    use fulgurite::text::ends_line;
    use fulgurite::{App as DeriveApp, Event, StaticTree};
    use fulgurite_shell::text::{FontMetrics, FontStack};
    use fulgurite_shell::Host;
    use fulgurite_widgets::{Label, TextArea, TextInput};

    #[derive(StaticTree, Default)]
    #[widget(column, spacing = 4.0)]
    struct Fields {
        #[widget_id("t")]
        t: TextInput,
        #[widget_id("a")]
        a: TextArea,
    }
    #[derive(DeriveApp, Default)]
    struct FieldsApp {
        #[tree]
        ui: Fields,
    }

    fn metrics() -> FontMetrics {
        FontMetrics::new(FontStack::from_static(pinned::bytes(), None).expect("the pinned face parses"))
    }

    /// Every character the predicate names, typed and pasted, into a
    /// single-line field and a multi-line one.
    #[test]
    fn no_line_ending_reaches_a_single_line_value_and_a_multi_line_one_keeps_each_as_a_newline() {
        let mut m = metrics();
        let ends: Vec<char> = (0..=0xFFFFu32).filter_map(char::from_u32).filter(|&c| ends_line(c)).collect();
        let mut wrong = Vec::new();
        for &c in &ends {
            for (how, typed) in [("typed", true), ("pasted", false)] {
                let mut h: Host<FieldsApp> = Host::new(FieldsApp::default(), 400, 300);
                h.pump_with(&mut m);
                for (field, tabs) in [("TextInput", 1), ("TextArea", 1)] {
                    for _ in 0..tabs {
                        h.post(Event::Key { key: fulgurite::event::Key::Tab, down: true });
                        h.post(Event::Key { key: fulgurite::event::Key::Tab, down: false });
                    }
                    h.pump_with(&mut m);
                    let want = if field == "TextInput" { 1 } else { 2 };
                    assert_eq!(h.input.focus, Some(want), "setup: Tab did not focus the {field}");
                    if typed {
                        for ch in ['x', c, 'y'] {
                            h.post(Event::Text { ch });
                        }
                    } else {
                        let _ = h.paste_with(&format!("x{c}y"), &mut m);
                    }
                    h.pump_with(&mut m);
                }
                let (one, many) = (h.app.ui.t.as_str().to_owned(), h.app.ui.a.as_str().to_owned());
                if one != "xy" {
                    wrong.push(format!("U+{:04X} {how} into a TextInput left {one:?}, want \"xy\"", c as u32));
                }
                // A typed control character is never text, in either
                // field: a newline is typed as Enter, and a key's control
                // text is dropped before it is an `Event::Text`. The two
                // separators are characters, and a multi-line field takes
                // them as the newline they are.
                let want = if typed && c.is_control() { "xy" } else { "x\ny" };
                if many != want {
                    wrong.push(format!("U+{:04X} {how} into a TextArea left {many:?}, want {want:?}", c as u32));
                }
            }
        }
        println!("{} line endings, typed and pasted, into a TextInput and a TextArea: {} wrong (bound 0)", ends.len(), wrong.len());
        for w in &wrong {
            println!("  {w}");
        }
        assert!(wrong.is_empty(), "{} line endings reached a value unfiltered", wrong.len());
    }

    #[derive(StaticTree, Default)]
    #[widget(column, spacing = 4.0)]
    struct One {
        #[widget_id("l")]
        l: Label<String>,
    }
    #[derive(DeriveApp, Default)]
    struct OneApp {
        #[tree]
        ui: One,
    }

    /// An `Ellipsis` label ends its visible line at the first of the
    /// predicate's characters, as it did at `'\n'`.
    #[test]
    fn an_ellipsis_label_ends_its_line_at_every_line_ending() {
        let mut m = metrics();
        let mut wrong = Vec::new();
        let mut one_line = None;
        for s in ["Title Subtitle", "Title\nSubtitle", "Title\r\nSubtitle", "Title\rSubtitle", "Title\u{b}Subtitle",
                  "Title\u{c}Subtitle", "Title\u{85}Subtitle", "Title\u{2028}Subtitle", "Title\u{2029}Subtitle"] {
            let mut a = OneApp::default();
            a.ui.l = Label::new(s.to_string());
            let mut h: Host<OneApp> = Host::new(a, 400, 300);
            h.set_stylesheet(&[Rule::new(Selector::Id("l"), Patch::new().overflow(TextOverflow::Ellipsis))]);
            h.pump_with(&mut m);
            let (shown, cut) = h.app.ui.l.shown();
            let height = h.states[1].size.h;
            println!("{s:?}: height {height}, shown {shown:?}, cut {cut}");
            if s == "Title Subtitle" {
                assert!(!cut, "setup: the one-line control was cut");
                one_line = Some(height);
                continue;
            }
            let one = one_line.expect("the control runs first");
            if !cut || shown != "Title" || height != one {
                wrong.push(format!("{s:?}: shown {shown:?}, cut {cut}, height {height} (want \"Title\", true, {one})"));
            }
        }
        assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    }
}
