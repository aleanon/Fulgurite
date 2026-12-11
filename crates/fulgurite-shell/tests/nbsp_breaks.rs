//! **A no-break space does not break a line** — M100/T100.30
//! (R-o-widgets-text-5, `docs/plan-review-fixes-fc924cb5.md`).
//!
//! U+00A0, U+202F and U+2007 join the words beside them (UAX #14's class
//! GL). `RichText` and `Markdown` split their words at every
//! `char::is_whitespace`, which a no-break space is, so R9 read "100" at
//! (68, 0) and "km" at (0, 20.3) from "100\u{A0}km" in a 110 px window.
//!
//! **The family is the program's** (rule 22): every catalogue leaf
//! (`fulgurite-widgets/tests/catalogue`, a node with no children and no
//! arena) whose height rises when its own width shrinks from 400 to 40 px
//! breaks lines, and is a member. The members are printed and floored at
//! `RichText`; each must have a case here ([`case`]), or the test fails
//! naming it.
//!
//! **The oracle is the raster's placements.** Each case is painted
//! through the shell's `Canvas` with a recording `TextPaint` that places
//! each run as the canvas's own painter does and logs its glyphs; a row is
//! a band of glyph tops inside the node's box. **The widths judged are the
//! accepting direction's**: those (40 to 240 px) where `aaaa 100 km`, with
//! an ordinary space, leaves `km` alone on its last row after a row
//! holding `aaaa 100` whole, which shows the oracle sees a break there. At each, `aaaa 100<NB>km`'s last row must
//! hold at least the five glyphs of `100<NB>km` (the no-break character
//! draws none); a break at it leaves two. Every case is judged at one width
//! at least.
#![cfg(all(feature = "fonts", not(feature = "shader")))]

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

use fulgurite::display::{Cmd, Color, DisplayList, Renderer, Scene};
use fulgurite::style::{Length, Patch, Rule, Selector, TextLook};
use fulgurite::text::{GlyphKey, Placement, TextPaint};
use fulgurite::{App as DeriveApp, Node, Size, StaticTree, Widget};
use fulgurite_shell::software::Canvas;
use fulgurite_shell::text::{FontMetrics, FontStack, ShapeScratch};
use fulgurite_shell::Host;
use fulgurite_widgets::prelude::*;
use fulgurite_widgets::{LinkedMarkdown, Markdown, RichTextEditor};

#[path = "fonts/pinned.rs"]
mod pinned;

/// Not with this crate's `shader` (as in `selection_tint_sweep.rs`): the
/// catalogue's `ShaderView` is behind `cfg(feature = "shader")`.
#[path = "../../fulgurite-widgets/tests/catalogue/mod.rs"]
mod catalogue;

const W: u32 = 800;
const H: u32 = 20_000;
/// The three no-break characters.
const NB: [char; 3] = ['\u{A0}', '\u{202F}', '\u{2007}'];
/// The members known when this was written; the program must find each.
const FLOOR: &[&str] = &["richtext"];
/// Half a line at the default font size, px: the jump in glyph tops that
/// starts a new row.
const ROW_GAP: f32 = 8.0;

fn font() -> FontStack {
    FontStack::from_bytes(pinned::bytes(), None).expect("the pinned face parses")
}

// ---- membership: the catalogue's leaves whose height rises as they narrow

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct Page {
    #[widget_id("cat")]
    cat: catalogue::Ui,
}

#[derive(DeriveApp, Default)]
struct PageApp {
    #[tree]
    ui: Page,
    #[state]
    st: catalogue::CatApp,
}

const TABLE: &[fulgurite::desc::NodeDesc] = <Page as Widget>::SUB_TABLE;

fn leaves(h: &Host<PageApp>) -> Vec<usize> {
    let mut ui = Page { cat: catalogue::build() };
    (1..TABLE.len())
        .filter(|&i| !TABLE[i].wid.is_empty())
        .filter(|&i| !TABLE.iter().any(|d| d.parent as usize == i) && ui.node_mut(i).arena_count() == 0)
        .filter(|&i| h.states[i].size.w > 0.0)
        .collect()
}

fn catalogue_at(width: f32) -> Host<PageApp> {
    let rules: Vec<Rule> = (1..TABLE.len())
        .filter(|&i| !TABLE[i].wid.is_empty() && TABLE[i].wid != "cat")
        .map(|i| Rule::new(Selector::Id(TABLE[i].wid), Patch::new().width(Length::Fixed(width))))
        .collect();
    let app = PageApp { ui: Page { cat: catalogue::build() }, ..PageApp::default() };
    let mut h: Host<PageApp> = Host::new(app, W, H);
    h.set_stylesheet(Box::leak(rules.into_boxed_slice()));
    let mut m = FontMetrics::new(font());
    h.pump_with(&mut m);
    h
}

/// Kind names of the leaves whose height rises from 400 to 40 px.
fn members() -> Vec<&'static str> {
    let (wide, narrow) = (catalogue_at(400.0), catalogue_at(40.0));
    let mut out = Vec::new();
    for i in leaves(&wide) {
        let (a, b) = (wide.states[i].size.h, narrow.states[i].size.h);
        let kind = wide.app.ui.node(i).kind_name();
        if b > a + 0.5 && !out.contains(&kind) {
            println!("nbsp: member #{} ({kind}): {a:.1} px tall at 400, {b:.1} at 40", TABLE[i].wid);
            out.push(kind);
        }
    }
    out
}

// ---- the cases

#[derive(StaticTree, Default)]
#[widget(column, spacing = 8.0)]
struct Cases {
    #[widget_id("Label")]
    label: Label<String>,
    #[widget_id("TextArea")]
    area: TextArea<String>,
    #[widget_id("Selectable")]
    sel: Selectable<String>,
    #[widget_id("RichText")]
    rich: RichText,
    #[widget_id("Markdown")]
    md: Markdown,
    #[widget_id("LinkedMarkdown")]
    linked: LinkedMarkdown<CaseApp>,
    #[widget_id("RichTextEditor")]
    editor: RichTextEditor,
    #[widget_id("Button")]
    button: Button<CaseApp, String>,
    #[widget_id("Chip")]
    chip: Chip<String, CaseApp>,
}

#[derive(DeriveApp, Default)]
struct CaseApp {
    #[tree]
    ui: Cases,
}

/// Each case's kind name and `#id` in [`Cases`]. Every case is judged,
/// a member or not: `TextArea`, `RichTextEditor` and `LinkedMarkdown`
/// wrap inside a box whose height does not follow its lines (or that has
/// parts), so the height test does not find them, and the plan names them.
const CASES: [(&str, &str); 9] = [
    ("label", "Label"),
    ("textarea", "TextArea"),
    ("selectable", "Selectable"),
    ("richtext", "RichText"),
    ("markdown", "Markdown"),
    ("markdown", "LinkedMarkdown"),
    ("richtexteditor", "RichTextEditor"),
    ("button", "Button"),
    ("chip", "Chip"),
];

/// The `#id` in [`Cases`] that holds a member kind, or `None` when this
/// test has no case for it.
fn case(kind: &str) -> Option<&'static str> {
    CASES.iter().find(|(k, _)| *k == kind).map(|(_, w)| *w)
}

fn cases(text: &str, width: f32) -> Host<CaseApp> {
    let mut a = CaseApp::default();
    a.ui.label = Label::new(text.to_owned());
    a.ui.area = TextArea::new(text);
    a.ui.sel = Selectable::new(text.to_owned());
    a.ui.rich = RichText::new(text);
    a.ui.md = Markdown::new(text);
    a.ui.linked = LinkedMarkdown::linked(text);
    a.ui.editor = RichTextEditor::new(text);
    a.ui.button.label = text.to_owned();
    a.ui.chip = Chip::new(text.to_owned());
    let mut h: Host<CaseApp> = Host::new(a, 400, 800);
    let ink = Patch::new().color(Color(0, 0, 0, 255)).width(Length::Fixed(width));
    let rules: Vec<Rule> = <Cases as Widget>::SUB_TABLE
        .iter()
        .filter(|d| !d.wid.is_empty())
        .map(|d| Rule::new(Selector::Id(d.wid), ink))
        .collect();
    h.set_stylesheet(Box::leak(rules.into_boxed_slice()));
    let mut m = FontMetrics::new(font());
    h.pump_with(&mut m);
    h.pump_with(&mut m);
    h
}

/// The canvas's own placement, logged by run text.
struct Recorder {
    stack: FontStack,
    scratch: ShapeScratch,
    log: Arc<Mutex<BTreeMap<String, Vec<f32>>>>,
}

impl TextPaint for Recorder {
    fn place(&mut self, text: &str, px: f32, weight: f32, line_height: u8, look: TextLook, max_w: f32) -> (&[Placement], Size) {
        let size = self.stack.place_run_into(&mut self.scratch, text, px, weight, line_height, look, max_w);
        let ys = self.scratch.placed().iter().map(|p| p.y).collect();
        self.log.lock().unwrap().insert(text.to_owned(), ys);
        (self.scratch.placed(), size)
    }
    fn coverage(&self, key: GlyphKey, f: &mut dyn FnMut(u32, u32, &[u8])) {
        if let Some((w, h, cov)) = self.stack.rasterize(key) {
            f(w, h, &cov);
        }
    }
    fn generation(&self) -> u32 {
        0x0BB5
    }
}

/// Glyphs per absolute row inside each case's box, top to bottom, by
/// case: one render of the whole case tree.
fn rows(h: &Host<CaseApp>) -> Vec<Vec<usize>> {
    let log = Arc::new(Mutex::new(BTreeMap::new()));
    let rec = Recorder { stack: font(), scratch: ShapeScratch::new(), log: log.clone() };
    let mut list = DisplayList::new();
    fulgurite::widget::Node::paint(&h.app.ui, &h.states, 0, &mut list);
    let mut canvas = Canvas::with_painter(400, 800, Box::new(rec));
    canvas.clear(Color(255, 255, 255, 255));
    canvas.render_scene(Scene::whole(&list, 400, 800));
    let log = log.lock().unwrap();
    let mut out = Vec::new();
    for (_, wid) in CASES {
        let i = fulgurite::style::index_of_wid(<Cases as Widget>::SUB_TABLE, wid).expect(wid);
        let s = h.states[i];
        let mut ys = Vec::new();
        for c in &list.cmds {
            if let Cmd::Text { rect, text, .. } = c {
                let inside =
                    rect[0] >= s.pos.x - 0.5 && rect[1] >= s.pos.y - 0.5 && rect[0] < s.pos.x + s.size.w && rect[1] < s.pos.y + s.size.h;
                if inside {
                    ys.extend(log.get(list.str_of(*text)).map(Vec::as_slice).unwrap_or(&[]).iter().map(|y| rect[1] + y));
                }
            }
        }
        // A placement's y is its bitmap's top, which differs by glyph
        // within a line ("a" against "k"); a new row starts where the tops
        // jump by more than half a line.
        ys.sort_by(f32::total_cmp);
        let mut r: Vec<usize> = Vec::new();
        let mut last = f32::NEG_INFINITY;
        for y in ys {
            if y - last > ROW_GAP {
                r.push(0);
            }
            *r.last_mut().unwrap() += 1;
            last = y;
        }
        out.push(r);
    }
    out
}

/// The widths judged, px.
fn widths() -> impl Iterator<Item = f32> {
    (10..=60).map(|k| k as f32 * 4.0)
}

#[test]
fn a_no_break_space_never_breaks_a_line() {
    let found = members();
    println!("nbsp: members {found:?} (floor {FLOOR:?})");
    for f in FLOOR {
        assert!(found.contains(f), "setup: {f} is not found as a line-breaking kind");
    }
    let missing: Vec<_> = found.iter().filter(|k| case(k).is_none()).collect();
    assert!(missing.is_empty(), "line-breaking catalogue kinds with no no-break case here: {missing:?}");
    let h = cases("x", 400.0);
    for (kind, wid) in CASES {
        let i = fulgurite::style::index_of_wid(<Cases as Widget>::SUB_TABLE, wid).expect(wid);
        assert_eq!(h.app.ui.node(i).kind_name(), kind, "setup: #{wid}'s kind");
    }
    // Per width, every case's rows: the plain-space control and each
    // no-break character.
    let read = |text: &str| -> Vec<Vec<Vec<usize>>> { widths().map(|w| rows(&cases(text, w))).collect() };
    let plain = read("aaaa 100 km");
    let nbs: Vec<_> = NB.iter().map(|nb| read(&format!("aaaa 100{nb}km"))).collect();
    let mut bad = Vec::new();
    for (c, (kind, wid)) in CASES.iter().enumerate() {
        // The accepting direction, and the widths judged: where an
        // ordinary space leaves "km" alone on the last row after a row
        // holding "aaaa" and "100" whole (7 glyphs). A narrower width
        // cannot hold "100 km" on one row at all, and breaks inside it
        // whatever joins it.
        let judged: Vec<usize> = (0..plain.len()).filter(|&k| plain[k][c].ends_with(&[7, 2])).collect();
        let ws: Vec<f32> = judged.iter().map(|&k| widths().nth(k).unwrap()).collect();
        println!("nbsp: #{wid} ({kind}): a plain space leaves \"km\" alone at {} widths {ws:?}", judged.len());
        assert!(!judged.is_empty(), "setup: #{wid} never broke before \"km\" at an ordinary space");
        for (n, nb) in NB.iter().enumerate() {
            let wrong: Vec<(f32, Vec<usize>)> = judged
                .iter()
                .filter(|&&k| nbs[n][k][c].last().is_none_or(|&g| g < 5))
                .map(|&k| (widths().nth(k).unwrap(), nbs[n][k][c].clone()))
                .collect();
            println!(
                "nbsp: #{wid} U+{:04X}: last rows under 5 glyphs (\"100\" and \"km\" apart): {wrong:?} (bound [])",
                *nb as u32
            );
            if !wrong.is_empty() {
                bad.push(format!("#{wid} U+{:04X}: {wrong:?}", *nb as u32));
            }
        }
    }
    assert!(bad.is_empty(), "a no-break character broke a line (width, glyphs on the last row):\n  {}", bad.join("\n  "));
}
