//! **A caret move cannot leave an edit pointing past the text** —
//! M94/T94.2 (`docs/plan-review-fixes-282f4ac4.md`), closing R-h-text-1,
//! and below R-h-text-2 and R-h-text-3 (`docs/results-review-282f4ac4.md`).
//!
//! Every keyboard *edit* commits a composition in progress first
//! (M91/T91.9), and the caret moves did not. After `Preedit("abc")` on
//! "hello" (text "helloabc", preedit 5..8, caret 8), Shift+Home anchored
//! the selection at 8 and put the caret at 0. The next `Preedit` removed
//! 5..8, which left a five-byte text with the anchor at 8, and the insert
//! that followed deleted the selection 5..8 and panicked: "range end
//! index 8 out of range for slice of length 5". Ctrl+A is the same shape
//! through `select_all`.
//!
//! Each case runs through a `Host`, catches a panic by name, and prints
//! the text beside what it should be.

use fulgurite::event::{Composition, Key, Mods};
use fulgurite::style::{Length, Patch, Rule, Selector};
use fulgurite::{App as DeriveApp, Event, StaticTree, Widget};
use fulgurite_shell::Host;
use fulgurite_widgets::prelude::*;
use std::panic::{catch_unwind, AssertUnwindSafe};

#[derive(StaticTree, Default)]
#[widget(column, spacing = 8.0)]
struct Ui {
    #[widget_id("input")]
    input: TextInput<String>,
    #[widget_id("area")]
    area: TextArea<String>,
}

#[derive(DeriveApp, Default)]
struct App {
    #[tree]
    ui: Ui,
}

fn host() -> Host<App> {
    let mut app = App::default();
    app.ui.input = TextInput::new("hello");
    app.ui.area = TextArea::new("hello");
    let mut h = Host::new(app, 320, 300);
    h.set_stylesheet(&[
        Rule::new(Selector::Id("input"), Patch::new().width(Length::Fixed(240.0))),
        Rule::new(Selector::Id("area"), Patch::new().width(Length::Fixed(240.0))),
    ]);
    h.pump();
    h.pump();
    h
}

/// Focus `wid` with a click near its right end, so the caret is at the
/// end of "hello".
fn focus(h: &mut Host<App>, wid: &str) {
    let i = fulgurite::style::index_of_wid(<Ui as Widget>::SUB_TABLE, wid).expect(wid);
    let s = h.states[i];
    h.click(s.pos.x + s.size.w - 4.0, s.pos.y + s.size.h / 2.0);
    h.pump();
    assert_eq!(h.input.focus.map(|f| f as usize), Some(i), "setup: the click did not focus #{wid}");
}

/// The panic `f` raised, by its message, or `None`.
fn panics(f: impl FnOnce()) -> Option<String> {
    let prev = std::panic::take_hook();
    std::panic::set_hook(Box::new(|_| {}));
    let r = catch_unwind(AssertUnwindSafe(f));
    std::panic::set_hook(prev);
    r.err().map(|p| {
        p.downcast_ref::<String>().cloned().or_else(|| p.downcast_ref::<&str>().map(|s| s.to_string())).unwrap_or_default()
    })
}

fn text(h: &Host<App>, wid: &str) -> String {
    match wid {
        "input" => h.app.ui.input.as_str().into(),
        _ => h.app.ui.area.as_str().into(),
    }
}

/// Post `key` with `mods` held, then release both, and pump.
fn chord(h: &mut Host<App>, mods: Mods, key: Key) {
    h.post(Event::Modifiers(mods));
    h.post(Event::Key { key, down: true });
    h.post(Event::Key { key, down: false });
    h.post(Event::Modifiers(Mods::NONE));
    h.pump();
}

/// Compose "abc" after "hello", move the caret with `mods`+`key` while
/// it is live, then send `next`: no panic, and the text is `want` — the
/// composition kept as typed text, `next` applied at the moved caret.
fn move_while_composing(wid: &str, mods: Mods, key: Key, next: Composition<'static>, want: &str) {
    let mut h = host();
    focus(&mut h, wid);
    assert!(h.compose(Composition::Preedit("abc", None)), "setup: the preedit was not taken");
    assert_eq!(text(&h, wid), "helloabc", "setup: the preedit is not where the caret was");
    chord(&mut h, mods, key);
    let p = panics(|| {
        h.compose(next);
        h.pump();
    });
    println!("#{wid} {mods:?}+{key:?}: panic {p:?}, text {:?} (want {want:?})", text(&h, wid));
    assert_eq!(p, None, "#{wid}: a caret move during a composition left the next one past the end");
    assert_eq!(text(&h, wid), want, "#{wid}: the moved caret did not commit the composition");
}

#[test]
fn shift_home_during_a_composition_commits_it_in_a_text_input() {
    // Shift+Home selected 0..8; the next preedit replaces the selection.
    move_while_composing("input", Mods::SHIFT, Key::Home, Composition::Preedit("x", None), "x");
}

#[test]
fn shift_home_during_a_composition_commits_it_in_a_text_area() {
    move_while_composing("area", Mods::SHIFT, Key::Home, Composition::Preedit("x", None), "x");
}

/// Ctrl+A selects 0..8 over a live 5..8. A cancel that follows must
/// find nothing provisional: the user saw "abc" and selected it.
#[test]
fn ctrl_a_during_a_composition_commits_it_in_a_text_input() {
    move_while_composing("input", Mods::CTRL, Key::Char('a'), Composition::Cancel, "helloabc");
}

#[test]
fn ctrl_a_during_a_composition_commits_it_in_a_text_area() {
    move_while_composing("area", Mods::CTRL, Key::Char('a'), Composition::Cancel, "helloabc");
}

#[test]
fn a_plain_left_during_a_composition_commits_it() {
    // Not extending: the caret moves to 7, inside what was composed, and
    // the composition is kept as typed text with "x" inserted at 7.
    move_while_composing("input", Mods::NONE, Key::Left, Composition::Preedit("x", None), "helloabxc");
    move_while_composing("area", Mods::NONE, Key::Left, Composition::Preedit("x", None), "helloabxc");
}


/// One cluster per char, 8 px each, a new line after each `\n` — the
/// shape of `FontMetrics`' Basic path, which reports a cluster per
/// character (`docs/results-review-282f4ac4.md` R-h-text-3). The host's
/// stand-in measurer reports no clusters at all, so under it a press
/// lands on a column of its fixed advance (M96/T96.15), which proves
/// nothing about a shaped run's clusters.
struct PerChar;

impl fulgurite::cx::TextMeasure for PerChar {
    fn measure(&mut self, t: &str, size: f32, _w: f32) -> fulgurite::Size {
        let lines = t.split('\n').count();
        let w = t.split('\n').map(|l| l.chars().count()).max().unwrap_or(0) as f32 * 8.0;
        fulgurite::Size { w, h: lines as f32 * size * 1.2 }
    }
    fn shape(
        &mut self,
        t: &str,
        size: f32,
        weight: f32,
        w: f32,
        sink: &mut dyn fulgurite::cx::GlyphSink,
    ) -> fulgurite::Size {
        let (mut line, mut col) = (0u32, 0u32);
        for (b, ch) in t.char_indices() {
            sink.cluster(fulgurite::cx::Cluster { byte: b as u32, x: col as f32 * 8.0, line: line as _, rtl: false });
            if ch == '\n' {
                line += 1;
                col = 0;
            } else {
                col += 1;
            }
        }
        sink.cluster(fulgurite::cx::Cluster { byte: t.len() as u32, x: col as f32 * 8.0, line: line as _, rtl: false });
        self.measure_weighted(t, size, weight, w)
    }
}

/// **A press during a composition** — the pointer sibling of the keys
/// above. Shift+click near the start anchors the selection at the
/// caret, 8, past what the next step's removal of 5..8 leaves; `compose`
/// now drops the anchor whenever it removes a provisional range, so the
/// next step replaces nothing it cannot see.
#[test]
fn a_shift_click_during_a_composition_leaves_no_anchor_past_the_end() {
    for wid in ["input", "area"] {
        let mut h = host();
        h.pump_with(&mut PerChar);
        focus(&mut h, wid);
        assert!(h.compose(Composition::Preedit("abc", None)), "setup: the preedit was not taken");
        h.pump_with(&mut PerChar);
        let i = fulgurite::style::index_of_wid(<Ui as Widget>::SUB_TABLE, wid).unwrap();
        let s = h.states[i];
        h.post(Event::Modifiers(Mods::SHIFT));
        h.click(s.pos.x + 12.0, s.pos.y + 12.0);
        h.post(Event::Modifiers(Mods::NONE));
        h.pump_with(&mut PerChar);
        let (caret, sel) = match wid {
            "input" => (h.app.ui.input.caret(), h.app.ui.input.selection()),
            _ => (h.app.ui.area.caret(), h.app.ui.area.selection()),
        };
        assert!(caret < 5 && sel.is_some(), "setup: Shift+click did not select back from 8 (caret {caret}, {sel:?})");
        let p = panics(|| {
            h.compose(Composition::Preedit("x", None));
            h.pump_with(&mut PerChar);
        });
        println!("#{wid} Shift+click to {caret}, selection {sel:?}: panic {p:?}, text {:?}", text(&h, wid));
        assert_eq!(p, None, "#{wid}: a press during a composition left the next one past the end");
        assert_eq!(text(&h, wid), "x", "#{wid}: the press did not commit the composition before selecting it");
    }
}

// ---------------------------------------------------------------------
// **R-h-text-2: Up/Down between an edit and the layout that reshapes
// it.** `TextArea::move_line` picks a byte from the clusters, and only
// layout refreshes those. Input is queued and drained in one pump, so
// 'z', Down, 'q' arriving in one frame moved the caret by offsets taken
// from the text before the 'z': on "ab\né" with the caret at 0, Down
// landed on the old end, 5, which is inside the 'é' of "zab\né", and the
// 'q' panicked on `is_char_boundary`.
// ---------------------------------------------------------------------

#[derive(StaticTree, Default)]
#[widget(column)]
struct AreaUi {
    #[widget_id("area")]
    area: TextArea<String>,
}

#[derive(DeriveApp, Default)]
struct AreaApp {
    #[tree]
    ui: AreaUi,
}

fn area_host(text: &str) -> Host<AreaApp> {
    let mut app = AreaApp::default();
    app.ui.area = TextArea::new(text);
    let mut h: Host<AreaApp> = Host::new(app, 400, 300);
    h.pump_with(&mut PerChar);
    let i = fulgurite::style::index_of_wid(<AreaUi as Widget>::SUB_TABLE, "area").unwrap();
    let s = h.states[i];
    h.click(s.pos.x + 20.0, s.pos.y + 20.0);
    h.pump_with(&mut PerChar);
    assert_eq!(h.input.focus.map(|f| f as usize), Some(i), "setup: the click did not focus the area");
    h
}

#[test]
fn up_and_down_after_an_edit_in_the_same_frame_land_on_the_new_text() {
    let mut h = area_host("ab\n\u{e9}");
    h.post(Event::Modifiers(Mods::CTRL));
    h.post(Event::Key { key: Key::Home, down: true });
    h.post(Event::Key { key: Key::Home, down: false });
    h.post(Event::Modifiers(Mods::NONE));
    h.pump_with(&mut PerChar);
    assert_eq!(h.app.ui.area.caret(), 0, "setup: Ctrl+Home did not put the caret at 0");
    let p = panics(|| {
        h.post(Event::Text { ch: 'z' });
        h.post(Event::Key { key: Key::Down, down: true });
        h.post(Event::Key { key: Key::Down, down: false });
        h.post(Event::Text { ch: 'q' });
        h.pump_with(&mut PerChar);
    });
    let (t, c) = (h.app.ui.area.as_str().to_string(), h.app.ui.area.caret());
    println!("'z', Down, 'q' in one frame: panic {p:?}, text {t:?}, caret {c}");
    assert_eq!(p, None, "Down read clusters of the text before the edit");
    // "zab" has the caret at column 1 after the 'z'; Down keeps the
    // column on the next line, past "é", so the 'q' follows it.
    assert_eq!(t, "zab\n\u{e9}q", "Down did not land on the next line of the new text");
}

// ---------------------------------------------------------------------
// **R-h-text-3: Up/Down land on a grapheme boundary, as presses do.**
// A shaper reports a cluster per character, so the nearest cluster on
// the target line can sit between a letter and its combining accent.
// M91/T91.25 held every press to grapheme boundaries; `move_line` took
// the nearest cluster with no such check, and a Backspace there deleted
// the 'e' of "e\u{301}" and left the accent orphaned.
// ---------------------------------------------------------------------

#[test]
fn down_onto_a_combining_accent_lands_on_a_grapheme_boundary() {
    // "ab\ne\u{301}x": the caret after 'a' (column 1) goes Down, where
    // column 1 is the accent's own cluster, byte 4.
    let mut h = area_host("ab\ne\u{301}x");
    h.post(Event::Modifiers(Mods::CTRL));
    h.post(Event::Key { key: Key::Home, down: true });
    h.post(Event::Modifiers(Mods::NONE));
    h.post(Event::Key { key: Key::Right, down: true });
    h.pump_with(&mut PerChar);
    assert_eq!(h.app.ui.area.caret(), 1, "setup: the caret is not after 'a'");
    h.post(Event::Key { key: Key::Down, down: true });
    h.pump_with(&mut PerChar);
    let c = h.app.ui.area.caret();
    h.post(Event::Key { key: Key::Backspace, down: true });
    h.pump_with(&mut PerChar);
    let t = h.app.ui.area.as_str().to_string();
    println!("after Down: caret {c}; after Backspace: {t:?}");
    assert_ne!(c, 4, "Down put the caret between 'e' and its combining accent");
    assert!(t.contains("e\u{301}") || !t.contains('\u{301}'), "Backspace orphaned the accent: {t:?}");
}

#[test]
fn up_onto_a_combining_accent_lands_on_a_grapheme_boundary() {
    // "e\u{301}x\nab": Up from after 'a' (column 1) lands on the accent's
    // cluster, byte 1, on the line above.
    let mut h = area_host("e\u{301}x\nab");
    h.post(Event::Modifiers(Mods::CTRL));
    h.post(Event::Key { key: Key::End, down: true });
    h.post(Event::Modifiers(Mods::NONE));
    h.post(Event::Key { key: Key::Left, down: true });
    h.pump_with(&mut PerChar);
    assert_eq!(h.app.ui.area.caret(), 6, "setup: the caret is not after 'a'");
    h.post(Event::Key { key: Key::Up, down: true });
    h.pump_with(&mut PerChar);
    let c = h.app.ui.area.caret();
    println!("after Up: caret {c}");
    assert_ne!(c, 1, "Up put the caret between 'e' and its combining accent");
}


/// One cluster per char, 8 px each, wrapping when a line is full — a
/// break that can fall between a letter and its accent, as a per-char
/// shaper's forced break inside a long word can.
struct Wrapping;

impl fulgurite::cx::TextMeasure for Wrapping {
    fn measure(&mut self, t: &str, size: f32, w: f32) -> fulgurite::Size {
        let per = ((w / 8.0).floor() as usize).max(1);
        let n = t.chars().count();
        fulgurite::Size { w: (n.min(per) as f32) * 8.0, h: (n.div_ceil(per).max(1)) as f32 * size * 1.2 }
    }
    fn shape(
        &mut self,
        t: &str,
        size: f32,
        weight: f32,
        w: f32,
        sink: &mut dyn fulgurite::cx::GlyphSink,
    ) -> fulgurite::Size {
        let per = ((w / 8.0).floor() as u32).max(1);
        let (mut line, mut col) = (0u32, 0u32);
        for (b, _) in t.char_indices() {
            if col == per {
                line += 1;
                col = 0;
            }
            sink.cluster(fulgurite::cx::Cluster { byte: b as u32, x: col as f32 * 8.0, line: line as _, rtl: false });
            col += 1;
        }
        sink.cluster(fulgurite::cx::Cluster { byte: t.len() as u32, x: col as f32 * 8.0, line: line as _, rtl: false });
        self.measure_weighted(t, size, weight, w)
    }
}

/// **The sibling Home/End path**: `line_bounds` takes a wrapped visual
/// line's ends from its first and last clusters. Four columns wide,
/// "abe\u{301}xyz" wraps after the accent's own cluster, and End on the
/// first line went to that cluster, byte 3, between 'e' and the accent.
#[test]
fn end_on_a_wrapped_line_lands_on_a_grapheme_boundary() {
    let mut app = AreaApp::default();
    app.ui.area = TextArea::new("abe\u{301}xyz");
    let mut h: Host<AreaApp> = Host::new(app, 400, 300);
    // Four 8 px columns inside the default 8 px side padding.
    h.set_stylesheet(&[Rule::new(Selector::Id("area"), Patch::new().width(Length::Fixed(8.0 * 4.0 + 16.0)))]);
    h.pump_with(&mut Wrapping);
    let i = fulgurite::style::index_of_wid(<AreaUi as Widget>::SUB_TABLE, "area").unwrap();
    let s = h.states[i];
    h.click(s.pos.x + 10.0, s.pos.y + 10.0);
    h.pump_with(&mut Wrapping);
    assert_eq!(h.input.focus.map(|f| f as usize), Some(i), "setup: the click did not focus the area");
    h.post(Event::Modifiers(Mods::CTRL));
    h.post(Event::Key { key: Key::Home, down: true });
    h.post(Event::Modifiers(Mods::NONE));
    h.post(Event::Key { key: Key::End, down: true });
    h.pump_with(&mut Wrapping);
    let c = h.app.ui.area.caret();
    println!("End on the wrapped first line: caret {c}");
    assert!(c < 5, "setup: End left the first visual line (caret {c})");
    assert_ne!(c, 3, "End put the caret between 'e' and its combining accent");
}

/// And Home: four columns wide, "abce\u{301}xy" wraps with the accent
/// first on the second visual line, so its start was byte 4, between
/// 'e' and the accent.
#[test]
fn home_on_a_wrapped_line_lands_on_a_grapheme_boundary() {
    let mut app = AreaApp::default();
    app.ui.area = TextArea::new("abce\u{301}xy");
    let mut h: Host<AreaApp> = Host::new(app, 400, 300);
    h.set_stylesheet(&[Rule::new(Selector::Id("area"), Patch::new().width(Length::Fixed(8.0 * 4.0 + 16.0)))]);
    h.pump_with(&mut Wrapping);
    let i = fulgurite::style::index_of_wid(<AreaUi as Widget>::SUB_TABLE, "area").unwrap();
    let s = h.states[i];
    h.click(s.pos.x + 10.0, s.pos.y + 10.0);
    h.pump_with(&mut Wrapping);
    assert_eq!(h.input.focus.map(|f| f as usize), Some(i), "setup: the click did not focus the area");
    h.post(Event::Modifiers(Mods::CTRL));
    h.post(Event::Key { key: Key::End, down: true });
    h.post(Event::Modifiers(Mods::NONE));
    h.post(Event::Key { key: Key::Home, down: true });
    h.pump_with(&mut Wrapping);
    let c = h.app.ui.area.caret();
    println!("Home on the wrapped second line: caret {c}");
    assert!(c >= 4, "setup: Home left the second visual line (caret {c})");
    assert_ne!(c, 4, "Home put the caret between 'e' and its combining accent");
}
