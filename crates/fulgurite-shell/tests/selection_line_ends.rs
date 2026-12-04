//! **Every selected character is tinted to its trailing edge, at every
//! line's end** — M96/T96.15 (R-j-text-2, `docs/plan-review-fixes-c2108d4e.md`).
//!
//! `caret::spans` gives a selected cluster its trailing edge from the
//! cluster after it on its line, and from the caller's `ends` when there
//! is none: a cluster ending a soft-wrapped line (its successor is on the
//! next line) or the last one a full `InlineClusters<N>` kept (the end
//! cluster was refused). M91's R-l-4 gave `TextInput` an end and
//! `Selectable` had `line_ends`; `TextArea` passed `&[]`, so the last
//! letter of every soft-wrapped line and of a full inline area was never
//! tinted, nor underlined while composing.
//!
//! **The family is enumerated, not listed** (M96 §1 item 1):
//! `every_caller_of_caret_spans_has_a_case` reads every `caret::spans(`
//! call in the widgets crate, refuses one that passes no ends, and
//! requires a behaviour case below for the widget it is in.
//!
//! The measurer is `Wrap`: a cluster per character, 8 px apart, wrapping
//! mid-word at the width it is offered, with the end reported as a real
//! shaper reports it.

use fulgurite::display::{Cmd, Color, DisplayList};
use fulgurite::style::{Length, Patch, Rule, Selector};
use fulgurite::widget::Node;
use fulgurite::{App as DeriveApp, Cluster, GlyphSink, InlineText, LineIx, Size, StaticTree, TextMeasure};
use fulgurite_shell::Host;
use fulgurite_widgets::prelude::*;

const ADV: f32 = 8.0;
const TINT: Color = Color(1, 2, 3, 255);

/// A cluster per character, `ADV` apart, wrapping mid-word at `max_w`.
struct Wrap;

impl TextMeasure for Wrap {
    fn measure(&mut self, t: &str, size: f32, max_w: f32) -> Size {
        self.shape(t, size, 400.0, max_w, &mut fulgurite::NoSink)
    }
    fn shape(&mut self, t: &str, size: f32, _w: f32, max_w: f32, sink: &mut dyn GlyphSink) -> Size {
        let (mut x, mut line, mut w) = (0.0f32, 0 as LineIx, 0.0f32);
        for (b, c) in t.char_indices() {
            if c != '\n' && max_w.is_finite() && x + ADV > max_w && x > 0.0 {
                x = 0.0;
                line += 1;
            }
            if !sink.is_full() {
                sink.cluster(Cluster { byte: b as u32, x, line, rtl: false });
            }
            if c == '\n' {
                x = 0.0;
                line += 1;
            } else {
                x += ADV;
                w = w.max(x);
            }
        }
        if !sink.is_full() {
            sink.cluster(Cluster { byte: t.len() as u32, x, line, rtl: false });
        }
        Size { w, h: size * (line as f32 + 1.0) }
    }
    fn line_height(&mut self, size: f32) -> f32 {
        size
    }
}

/// The rects of colour `c` a node paints.
fn rects_of(n: &dyn Node, st: &[fulgurite::NodeState], i: usize, c: Color) -> Vec<[f32; 4]> {
    let mut dl = DisplayList::new();
    n.paint(st, i, &mut dl);
    dl.cmds
        .iter()
        .filter_map(|cmd| match cmd {
            Cmd::Rect { rect, color } if *color == c => Some(*rect),
            _ => None,
        })
        .collect()
}

/// The tint's total width: what it covers, in characters, is this over
/// `ADV`.
fn covered(r: &[[f32; 4]]) -> f32 {
    r.iter().map(|r| r[2] - r[0]).sum()
}

// ---- a full inline buffer: the end cluster refused -----------------------

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct FullUi {
    #[widget_id("a")]
    a: TextArea<InlineText<8>>,
    #[widget_id("f")]
    f: TextInput<InlineText<8>>,
}
#[derive(DeriveApp, Default)]
struct FullApp {
    #[tree]
    ui: FullUi,
}

/// `TextArea<InlineText<8>>` and `TextInput<InlineText<8>>` holding eight
/// bytes: every leading edge fits and the end does not.
#[test]
fn a_full_inline_buffer_tints_its_last_character() {
    let mut app = FullApp::default();
    app.ui.a = TextArea::new("abcdefgh");
    app.ui.f = TextInput::new("abcdefgh");
    app.ui.a.selection_color = Some(TINT);
    app.ui.f.selection_color = Some(TINT);
    let mut h: Host<FullApp> = Host::new(app, 400, 400);
    h.pump_with(&mut Wrap);
    assert_eq!(h.app.ui.a.as_str().len(), 8, "setup: the area is not full");
    assert!(h.app.ui.a.select_all() && h.app.ui.f.select_all(), "setup: nothing to select");
    h.pump_with(&mut Wrap);
    let area = rects_of(&h.app.ui.a, &h.states, 1, TINT);
    let field = rects_of(&h.app.ui.f, &h.states, 2, TINT);
    println!("full InlineText<8>: area tint {area:?} covers {} px, field tint {field:?} covers {} px (want {} each)", covered(&area), covered(&field), 8.0 * ADV);
    assert_eq!(covered(&field), 8.0 * ADV, "TextInput (R-l-4's fix) lost its last character");
    assert_eq!(covered(&area), 8.0 * ADV, "a full TextArea<InlineText<8>> does not tint its last character");
}

// ---- soft wrap inside a word ----------------------------------------------

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct WrapUi {
    #[widget_id("a")]
    a: TextArea<String>,
    #[widget_id("s")]
    s: Selectable<String>,
}
#[derive(DeriveApp, Default)]
struct WrapApp {
    #[tree]
    ui: WrapUi,
}

const LONG: &str = "abcdefghijklmnopqrstuvwxyzabcdefghijklmnopqrstuvwxyz";

fn wrapped() -> Host<WrapApp> {
    let mut app = WrapApp::default();
    app.ui.a = TextArea::new(LONG);
    app.ui.s = Selectable::new(LONG.to_string());
    app.ui.a.selection_color = Some(TINT);
    app.ui.s.selection_color = Some(TINT);
    let mut h: Host<WrapApp> = Host::new(app, 200, 400);
    let fixed = |id| Rule::new(Selector::Id(id), Patch::new().width(Length::Fixed(120.0)));
    h.set_stylesheet(&[fixed("a"), fixed("s")]);
    h.pump_with(&mut Wrap);
    h
}

/// 52 letters in a 120 px box: every wrapped line ends on a letter whose
/// successor is on the next line.
#[test]
fn a_soft_wrapped_line_tints_its_last_letter() {
    let mut h = wrapped();
    assert!(h.app.ui.a.select_all() && h.app.ui.s.select_all(), "setup: nothing to select");
    h.pump_with(&mut Wrap);
    let area = rects_of(&h.app.ui.a, &h.states, 1, TINT);
    let sel = rects_of(&h.app.ui.s, &h.states, 2, TINT);
    println!("wrapped: area tint {area:?}");
    println!("wrapped: selectable tint {sel:?}");
    println!("covered: area {} px, selectable {} px (want {} each, 52 letters)", covered(&area), covered(&sel), 52.0 * ADV);
    assert!(area.len() > 1, "setup: the area did not wrap ({} rects)", area.len());
    assert_eq!(covered(&sel), 52.0 * ADV, "Selectable lost a wrapped line's last letter");
    assert_eq!(covered(&area), 52.0 * ADV, "TextArea does not tint a soft-wrapped line's last letter");
}

/// The composition underline goes through the same spans: a preedit over
/// the whole wrapped text is underlined under every letter.
#[test]
fn a_soft_wrapped_composition_is_underlined_to_its_last_letter() {
    let mut h = wrapped();
    let fg = h.states[1].fg;
    let before = rects_of(&h.app.ui.a, &h.states, 1, fg).len();
    assert!(h.app.ui.a.select_all(), "setup: nothing to select");
    // A preedit replacing the selection with the same letters.
    assert!(h.app.ui.a.compose(fulgurite::event::Composition::Preedit(LONG)), "setup: the preedit was refused");
    assert_eq!(h.app.ui.a.preedit(), Some(0..LONG.len()), "setup: the preedit does not cover the text");
    h.pump_with(&mut Wrap);
    let under: Vec<[f32; 4]> = rects_of(&h.app.ui.a, &h.states, 1, fg).into_iter().filter(|r| r[3] - r[1] <= 1.0).collect();
    println!("underline {under:?} covers {} px (want {}; {before} fg rects before)", covered(&under), 52.0 * ADV);
    assert!(!under.is_empty(), "setup: no underline painted");
    assert_eq!(covered(&under), 52.0 * ADV, "the composition underline misses a wrapped line's last letter");
}

// ---- the family -----------------------------------------------------------

/// The widgets a behaviour case above covers, by the file their
/// `caret::spans` call is in.
const CASES: &[(&str, &str)] = &[("input.rs", "TextInput"), ("textarea.rs", "TextArea"), ("selectable.rs", "Selectable")];

/// Every `caret::spans(` call in the widgets crate passes ends and is in a
/// widget a case above covers. A new caller fails here until it has one.
#[test]
fn every_caller_of_caret_spans_has_a_case() {
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../fulgurite-widgets/src");
    let mut sites = Vec::new();
    for e in std::fs::read_dir(dir).expect("the widgets crate's src") {
        let p = e.unwrap().path();
        if p.extension().is_none_or(|x| x != "rs") || p.file_name().is_some_and(|f| f == "caret.rs") {
            continue;
        }
        let s = std::fs::read_to_string(&p).unwrap();
        for (n, line) in s.lines().enumerate() {
            let code = line.split("//").next().unwrap_or("");
            if let Some(k) = code.find("caret::spans(") {
                sites.push((p.file_name().unwrap().to_string_lossy().into_owned(), n + 1, code[k..].to_string()));
            }
        }
    }
    println!("caret::spans callers: {:?}", sites.iter().map(|s| (&s.0, s.1)).collect::<Vec<_>>());
    // A positive control: the three callers that existed when this was
    // written, so a scan that finds nothing cannot pass.
    assert!(sites.len() >= 3, "the scan found {} callers; it is broken", sites.len());
    for (file, line, code) in &sites {
        assert!(
            CASES.iter().any(|c| c.0 == file),
            "{file}:{line} calls caret::spans and no case in this file covers it; add one to CASES with a behaviour test"
        );
        // The ends argument is the third: `&[]` gives every line-final
        // cluster a zero width.
        let args: Vec<&str> = code.split(',').collect();
        assert!(
            args.get(2).is_some_and(|a| a.trim() != "&[]"),
            "{file}:{line} passes no line ends to caret::spans: `{code}`"
        );
    }
}

/// **A hidden `Selectable` paints no selection** — R-j-close-6, found when
/// R-j-close-5 gave the stand-in a tint and `style_reads`' hidden probe
/// (`hides_its_subtree`, which selects all first) inked it. The tint was
/// painted from the node's position at the row pitch whatever its size,
/// so under any measurer that reports clusters a hidden selectable with
/// a selection inked a band of tint where it would have been.
#[test]
fn a_hidden_selectable_paints_no_selection() {
    let mut h = wrapped();
    assert!(h.app.ui.s.select_all(), "setup: nothing to select");
    h.pump_with(&mut Wrap);
    let shown = covered(&rects_of(&h.app.ui.s, &h.states, 2, TINT));
    h.set_stylesheet(&[Rule::new(Selector::Id("s"), Patch::new().visible(false))]);
    h.pump_with(&mut Wrap);
    let st = h.states[2];
    let hidden = rects_of(&h.app.ui.s, &h.states, 2, TINT);
    println!("selectable tint shown {shown} px; hidden (size {:?}) {hidden:?} covers {} px (want 0)", st.size, covered(&hidden));
    assert!(shown > 0.0, "setup: the shown selectable tinted nothing");
    assert_eq!((st.size.w, st.size.h), (0.0, 0.0), "setup: the selectable was not hidden");
    assert!(hidden.is_empty(), "a hidden selectable painted its selection: {hidden:?}");
}
