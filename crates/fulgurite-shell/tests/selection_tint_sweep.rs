//! **Every text widget tints its last line to its last glyph, found from
//! the catalogue** — M98/T98.12 (`docs/plan-review-fixes-f0cbf519.md`,
//! R-m-widgets-text-4).
//!
//! `caret::spans` gives a line-final cluster its trailing edge from the
//! caller's `ends`; a caller that passes none leaves the last glyph of
//! every line untinted (R-j-text-2). M96's gate for the family was a scan
//! of `caret::spans(` callers by their text, and R7 planted a caller it
//! could not read (`use crate::caret::spans as tint; tint(cl, sel, &[],
//! 0, f)`): `planted.rs found: False`. The scan moved to the source index
//! (`tools/source-index/tests/caret_spans.rs`), and this is the behaviour
//! it is paired with, which no spelling reaches:
//!
//! - **Membership is independent of the tint.** Every node of the
//!   catalogue (`fulgurite-widgets/tests/catalogue`) is focused and given
//!   Ctrl+A; a node is a member when its `selection()` is then non-empty
//!   text. The members are printed and floored at the three known
//!   (`TextInput`, `TextArea`, `Selectable`), so a widget that stopped
//!   tinting altogether is still judged.
//! - **Each member is painted** at widths 40 and 90 (a `Fixed` width by
//!   its `#id`), under the pinned face (under the block stand-in a
//!   `Selectable` tints nothing, R-j-close-5 and -6), with an editable
//!   member's text replaced by a long word so the narrow width wraps it
//!   mid-word, then selected whole; focus is taken away so no caret is
//!   drawn.
//! - **The reference is the pixels**: black text, an opaque red tint
//!   (the palette's `selection`), a white page. Each line of the member's
//!   box (a band of rows holding ink or tint) must have tint reaching the
//!   rightmost ink pixel of that line, within one pixel. An untinted last
//!   glyph leaves its ink past the tint by its own width.
#![cfg(all(feature = "fonts", not(feature = "shader")))]

use fulgurite::style::{Length, Palette, Patch, Rule, Selector};
use fulgurite::{App as DeriveApp, Color, Event, Key, Mods, Node, StaticTree, Widget};
use fulgurite_shell::software::Canvas;
use fulgurite_shell::text::{FontMetrics, FontStack};
use fulgurite_shell::Host;

#[path = "fonts/pinned.rs"]
mod pinned;

/// Not with this crate's `shader`: the catalogue's `ShaderView` is behind
/// `cfg(feature = "shader")`, which here would name the shell's feature
/// (as in `disabled.rs`). The default `fonts` run builds it.
#[path = "../../fulgurite-widgets/tests/catalogue/mod.rs"]
mod catalogue;

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct Page {
    #[widget_id("cat")]
    cat: catalogue::Ui,
}

/// Split, so the catalogue's handlers (`fn(&mut CatApp, ..)`) run on `st`.
#[derive(DeriveApp, Default)]
struct PageApp {
    #[tree]
    ui: Page,
    #[state]
    st: catalogue::CatApp,
}

const TABLE: &[fulgurite::desc::NodeDesc] = <Page as Widget>::SUB_TABLE;
const W: u32 = 800;
/// Tall enough that the whole catalogue is laid out.
const H: u32 = 20_000;
const RED: Color = Color(255, 0, 0, 255);
const BLACK: Color = Color(0, 0, 0, 255);
const WHITE: Color = Color(255, 255, 255, 255);
/// A word no width here holds, so it wraps mid-word.
const LONG: &str = "abcdefghijklmnopqrstuvwxyzabcdefghijklmnopqrstuvwxyz";
/// The members known when this was written; the sweep must find each.
const FLOOR: &[&str] = &["TextInput", "TextArea", "Selectable"];

fn font() -> FontStack {
    FontStack::from_bytes(pinned::bytes(), None).expect("the pinned face parses")
}

fn host(sheet: &[Rule]) -> (Host<PageApp>, FontMetrics) {
    let app = PageApp { ui: Page { cat: catalogue::build() }, ..PageApp::default() };
    let mut h: Host<PageApp> = Host::new(app, W, H);
    h.set_palette(Palette { selection: RED, ..Palette::LIGHT });
    h.set_stylesheet(sheet);
    let mut m = FontMetrics::new(font());
    h.pump_with(&mut m);
    (h, m)
}

fn ctrl_a(h: &mut Host<PageApp>, m: &mut FontMetrics) {
    h.post(Event::Modifiers(Mods::CTRL));
    h.post(Event::Key { key: Key::Char('a'), down: true });
    h.post(Event::Key { key: Key::Char('a'), down: false });
    h.post(Event::Modifiers(Mods::NONE));
    h.pump_with(m);
}

fn selected(h: &Host<PageApp>, i: usize) -> Option<String> {
    h.app.ui.node(i).selection().filter(|s| !s.is_empty()).map(str::to_owned)
}

/// Every table node that Ctrl+A leaves holding selected text.
fn members() -> Vec<usize> {
    let (mut h, mut m) = host(&[]);
    let mut out = Vec::new();
    for i in 1..TABLE.len() {
        h.input.focus = Some(i as u32);
        ctrl_a(&mut h, &mut m);
        if selected(&h, i).is_some() {
            out.push(i);
        }
    }
    out
}

/// What member `i` painted at one width: its tint rects (one per line
/// span, from its own display list) and the rows that failed.
struct Judged {
    tints: usize,
    rows: usize,
    /// The largest of a line's ink right edge less its tint's, in px.
    worst: Option<f32>,
    bad: Vec<String>,
}

/// Node `i`'s own display list (its paint alone: a chooser's chevron is
/// its owner's, and a neighbour's ink is not this node's), and its tint
/// rects, one per line span.
fn own_paint(h: &Host<PageApp>, i: usize) -> (fulgurite::DisplayList, Vec<[f32; 4]>) {
    use fulgurite::Cmd;
    let mut dl = fulgurite::DisplayList::new();
    let mut ov = fulgurite::overlay::Overlays::<8>::default();
    {
        let mut d = fulgurite::overlay::Deferring::new(&mut dl, &mut ov);
        h.app.ui.node(i).paint(&h.states, i, &mut d);
    }
    let tints = dl.cmds.iter().filter_map(|c| match *c {
        Cmd::Rect { rect, color } if color == RED => Some(rect),
        _ => None,
    });
    let tints = tints.collect();
    (dl, tints)
}

/// Slack, in px, for a glyph's ink past its advance (DejaVu's `f` at
/// `SIZE`). A last glyph left untinted puts its ink past the tint by its
/// stem's right edge, at least 4 px for `i` at `SIZE`.
const SLACK: f32 = 2.0;
/// Large enough that the narrowest glyph's ink clears `SLACK`.
const SIZE: f32 = 24.0;

/// Member `i` at width `w`, its own paint rendered alone. For each tint
/// rect (a line span), the rows of its middle third hold only that line's
/// glyphs (a neighbour's ascender or descender does not reach them): the
/// right edge of the rightmost ink there must be inside the tint, within
/// `SLACK`. And every row with ink lies in some tint rect, or a line was
/// not tinted at all.
fn judge(i: usize, w: f32) -> Judged {
    let wid = TABLE[i].wid;
    let ink = Patch::new().width(Length::Fixed(w)).font_size(SIZE).color(BLACK).background(WHITE);
    let (mut h, mut m) = host(&[Rule::new(Selector::Id(wid), ink)]);
    h.input.focus = Some(i as u32);
    ctrl_a(&mut h, &mut m);
    // An editable member gets a word no width holds; one that refuses it
    // (a selectable, a number field) keeps what the catalogue gave it.
    let pasted = h.paste_with(LONG, &mut m);
    if pasted > 0 {
        ctrl_a(&mut h, &mut m);
    }
    let text = selected(&h, i);
    // No caret: focus leaves, the selection stays the widget's own.
    h.input.focus = None;
    h.invalidate_all();
    h.pump_with(&mut m);
    let s = h.states[i];
    let r = fulgurite::ops::rect_of(&s);
    let inner = [r[0] + s.pad.0, r[1] + s.pad.1, r[2] - s.pad.2, r[3] - s.pad.3];
    let (dl, tints) = own_paint(&h, i);
    let mut c = Canvas::with_font(W, H, &font());
    c.clear(WHITE);
    c.render_within(&dl, [0.0, 0.0, W as f32, H as f32]);
    let (x0, x1) = (inner[0].max(0.0) as u32, (inner[2].max(0.0) as u32).min(W));
    let (y0, y1) = (inner[1].max(0.0) as u32, (inner[3].max(0.0) as u32).min(H));
    let ink_to = |y: u32| {
        (x0..x1).rev().find(|&x| {
            let k = ((y * W + x) * 4) as usize;
            let p = &c.pixels[k..k + 3];
            p[0] < 100 && p[1] < 100 && p[2] < 100
        })
    };
    let mut bad = Vec::new();
    if text.is_none() {
        bad.push(format!("#{wid} (node {i}) at width {w}: setup: Ctrl+A selected nothing"));
    }
    let mut rows = 0;
    for y in y0..y1 {
        if ink_to(y).is_some() {
            rows += 1;
            let yc = y as f32 + 0.5;
            if !tints.iter().any(|t| yc >= t[1] - SLACK && yc < t[3] + SLACK) {
                bad.push(format!("#{wid} (node {i}) at width {w}: row {y} holds ink and no tint rect spans it -- a line is not tinted"));
            }
        }
    }
    let mut judged = 0;
    let mut worst: Option<f32> = None;
    for t in &tints {
        let h3 = (t[3] - t[1]) / 3.0;
        let (a, b) = ((t[1] + h3).max(inner[1]) as u32, ((t[3] - h3).min(inner[3]).max(0.0) as u32).min(H));
        let Some(k) = (a..b).filter_map(ink_to).max() else { continue };
        judged += 1;
        let past = (k + 1) as f32 - t[2];
        worst = Some(worst.map_or(past, |w| w.max(past)));
        if past > SLACK {
            bad.push(format!(
                "#{wid} (node {i}) at width {w}: the line in rows {a}..{b}: ink to x {}, tint to x {} -- its last glyph is not tinted",
                k + 1,
                t[2]
            ));
        }
    }
    if rows == 0 || judged == 0 {
        bad.push(format!("#{wid} (node {i}) at width {w}: setup: {rows} ink rows, {judged} tinted lines with ink, inside {inner:?}"));
    }
    Judged { tints: tints.len(), rows, worst, bad }
}

/// Members that hold more than one line: at width 40 each must have
/// wrapped (more than one tint rect), or the sweep judged no line end.
const WRAPS: &[&str] = &["TextArea", "Selectable"];

#[test]
fn every_member_tints_each_lines_last_glyph() {
    let found = members();
    let names: Vec<&str> = found.iter().map(|&i| TABLE[i].wid).collect();
    println!("members (Ctrl+A leaves selected text): {} of {} nodes: {names:?}", found.len(), TABLE.len() - 1);
    for f in FLOOR {
        assert!(names.contains(f), "setup: {f} is not a member -- Ctrl+A on it selected nothing, so it is not judged");
    }
    let mut bad = Vec::new();
    for &i in &found {
        let wid = TABLE[i].wid;
        assert!(!wid.is_empty(), "setup: member node {i} has no #id to size it by");
        for w in [40.0, 90.0] {
            let j = judge(i, w);
            println!(
                "#{wid} (node {i}) at {w}: {} tint rect(s), {} ink rows; ink past tint at most {:?} px (bound {SLACK}); {} failed",
                j.tints,
                j.rows,
                j.worst,
                j.bad.len()
            );
            if w == 40.0 && WRAPS.contains(&wid) && j.tints < 2 {
                bad.push(format!("#{wid} (node {i}) at width 40: setup: it did not wrap ({} tint rect)", j.tints));
            }
            bad.extend(j.bad);
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}
