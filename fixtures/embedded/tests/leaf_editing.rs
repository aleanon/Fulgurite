//! **A text field on the leaf tier keeps what a keypad needs** —
//! M92/T92.44 (R-g-emb-7; `docs/results-embedded.md`, "What a small tree
//! pays for"), and a text area too since M92/T92.45 (R-g-close-50).
//!
//! `fulgurite-widgets`' `editing` feature holds `TextInput`'s desktop
//! editing: word movement, Shift selection, Home and End, select-all,
//! multiple clicks and the clipboard. `alloc` implies it; this package
//! asks for neither, so here the field types, deletes and moves by
//! character, and the rest of the keys are not consumed: a parent, or the
//! host, may act on them. The other half, Ctrl+A selecting everything
//! with the feature on, is `crates/fulgurite-shell/tests/clipboard.rs`
//! through a `Host` (`a_search_field_copies_its_selection`, whose field is
//! a `TextInput`: with the select-all arm compiled out it copies `None`).
//!
//! Inside `cargo test --workspace` other members unify `alloc`, so
//! `editing`, into the widgets crate, and the field there is the desktop
//! one; the test says which it met and accepts that, as `bind_nostd.rs`
//! does. `just thumb` sets `FULGURITE_REQUIRE_NOSTD=1`, under which only
//! the leaf answer passes.

use embedded::{Device, DeviceUi, VIEW, DEVICE_NODES};
use fulgurite::event::{InputState, Key, Mods};
use fulgurite::prelude::*;
use fulgurite::{pass, wid_index, Event, InlineText, NodeState, Style};
use fulgurite_widgets::TextArea;

const FIELD: usize = wid_index!(DeviceUi, "field");

fn required() -> bool {
    std::env::var("FULGURITE_REQUIRE_NOSTD").is_ok_and(|v| v == "1")
}

/// Typing, Backspace and Left land; Ctrl+A, Home, End and Shift+Left's
/// selection do not.
///
/// *Red* with the feature asked for (`features = ["editing"]` on this
/// package's `fulgurite-widgets` line, the build plant
/// `text-editing-in-leaf` does the same for the firmware gate): "Ctrl+A
/// was consumed on the leaf tier".
#[test]
fn the_leaf_field_ignores_the_desktop_keys() {
    let mut dev = Device::new();
    let mut st = [NodeState::default(); DEVICE_NODES];
    let mut sty = [Style::default(); DEVICE_NODES];
    pass::default_styles_into(&dev.ui, &mut sty);
    let mut face = embedded::face::FACE;
    let mut cx = fulgurite::cx::LayoutCx::new(&mut face);
    pass::layout_with(&mut dev.ui, &mut cx, &sty, &mut st, VIEW);
    let mut input = InputState { focus: Some(FIELD as u32), ..Default::default() };
    let mut send = |dev: &mut Device, input: &mut InputState, ev: Event| pass::dispatch(dev, &sty, &mut st, input, &ev);

    // What the leaf tier keeps, and the setup the rest stands on.
    for ch in "abc".chars() {
        assert!(send(&mut dev, &mut input, Event::Text { ch }), "setup: typing {ch:?} did not land");
    }
    assert!(send(&mut dev, &mut input, Event::Key { key: Key::Backspace, down: true }), "Backspace did not land");
    assert!(send(&mut dev, &mut input, Event::Key { key: Key::Left, down: true }), "Left did not land");
    assert_eq!((dev.ui.field.as_str(), dev.ui.field.caret()), ("ab", 1), "setup: typing, Backspace and Left");

    input.mods = Mods::CTRL;
    let all = send(&mut dev, &mut input, Event::Key { key: Key::Char('a'), down: true });
    let tier = if all { "editing (unified by the workspace)" } else { "leaf" };
    println!("Ctrl+A consumed {all}, selection {:?} -- the {tier} field", dev.ui.field.selected_str());
    if all && !required() {
        // The desktop field: it selected everything, which is the other
        // half's claim, and nothing below is the leaf's to check.
        assert_eq!(dev.ui.field.selected_str(), Some("ab"), "the unified field consumed Ctrl+A and selected something else");
        return;
    }
    assert!(!all, "Ctrl+A was consumed on the leaf tier");
    assert_eq!(dev.ui.field.selected_str(), None, "Ctrl+A selected on the leaf tier");
    // The word modifier is ignored: Ctrl+Right is Right.
    assert!(send(&mut dev, &mut input, Event::Key { key: Key::Right, down: true }));
    assert_eq!(dev.ui.field.caret(), 2, "Ctrl+Right moved by more than a character");
    input.mods = Mods::NONE;
    for key in [Key::Home, Key::End] {
        let caret = dev.ui.field.caret();
        assert!(!send(&mut dev, &mut input, Event::Key { key, down: true }), "{key:?} was consumed on the leaf tier");
        assert_eq!(dev.ui.field.caret(), caret, "{key:?} moved the caret on the leaf tier");
    }
    input.mods = Mods::SHIFT;
    assert!(send(&mut dev, &mut input, Event::Key { key: Key::Left, down: true }), "Shift+Left did not move");
    assert_eq!(dev.ui.field.selected_str(), None, "Shift+Left selected on the leaf tier");
}

/// A note: one `TextArea` over inline storage, the leaf tier's.
#[derive(StaticTree, Default)]
#[widget(column)]
struct NoteUi {
    #[widget_id("note")]
    note: TextArea<InlineText<64>>,
}

#[derive(DeriveApp, Default)]
struct Note {
    #[tree]
    ui: NoteUi,
}

const NOTE: usize = wid_index!(NoteUi, "note");

/// The same for a `TextArea` (M92/T92.45, R-g-close-50): typing, Enter,
/// Backspace, Left, Up and Down land; the word modifier is ignored; Ctrl+A,
/// Home, End and a double click are not consumed or select nothing; and
/// Shift extends nothing.
///
/// *Red* on the code T92.44 left (the area's arms ungated): "Ctrl+A was
/// consumed by the leaf tier's text area".
#[test]
fn the_leaf_text_area_ignores_the_desktop_keys() {
    let mut app = Note::default();
    let mut st = [NodeState::default(); NoteUi::NODE_COUNT];
    let mut sty = [Style::default(); NoteUi::NODE_COUNT];
    pass::default_styles_into(&app.ui, &mut sty);
    // Laid out before the keys and again before Up, whose line comes
    // from the shaped clusters.
    let layout = |app: &mut Note, st: &mut [NodeState]| {
        let mut face = embedded::face::FACE;
        let mut cx = fulgurite::cx::LayoutCx::new(&mut face);
        pass::layout_with(&mut app.ui, &mut cx, &sty, st, VIEW);
    };
    layout(&mut app, &mut st);
    let mut input = InputState { focus: Some(NOTE as u32), ..Default::default() };
    let send = |app: &mut Note, st: &mut [NodeState], input: &mut InputState, ev: Event| pass::dispatch(app, &sty, st, input, &ev);

    for ch in "ab".chars() {
        assert!(send(&mut app, &mut st, &mut input, Event::Text { ch }), "setup: typing {ch:?} did not land");
    }
    assert!(send(&mut app, &mut st, &mut input, Event::Key { key: Key::Enter, down: true }), "Enter did not land");
    for ch in "cd".chars() {
        assert!(send(&mut app, &mut st, &mut input, Event::Text { ch }), "setup: typing {ch:?} did not land");
    }
    assert!(send(&mut app, &mut st, &mut input, Event::Key { key: Key::Backspace, down: true }), "Backspace did not land");
    assert!(send(&mut app, &mut st, &mut input, Event::Key { key: Key::Left, down: true }), "Left did not land");
    assert_eq!((app.ui.note.as_str(), app.ui.note.caret()), ("ab\nc", 3), "setup: typing, Enter, Backspace and Left");

    input.mods = Mods::CTRL;
    let all = send(&mut app, &mut st, &mut input, Event::Key { key: Key::Char('a'), down: true });
    let tier = if all { "editing (unified by the workspace)" } else { "leaf" };
    println!("Ctrl+A consumed {all}, selection {:?} -- the {tier} text area", app.ui.note.selected_str());
    if all && !required() {
        assert_eq!(app.ui.note.selected_str(), Some("ab\nc"), "the unified text area consumed Ctrl+A and selected something else");
        return;
    }
    assert!(!all, "Ctrl+A was consumed by the leaf tier's text area");
    assert_eq!(app.ui.note.selected_str(), None, "Ctrl+A selected on the leaf tier");
    // The word modifier is ignored: Ctrl+Left is Left.
    assert!(send(&mut app, &mut st, &mut input, Event::Key { key: Key::Left, down: true }));
    assert_eq!(app.ui.note.caret(), 2, "Ctrl+Left moved by more than a character");
    input.mods = Mods::NONE;
    assert!(send(&mut app, &mut st, &mut input, Event::Key { key: Key::Right, down: true }), "Right did not land");
    layout(&mut app, &mut st);
    assert!(send(&mut app, &mut st, &mut input, Event::Key { key: Key::Up, down: true }), "Up did not land");
    assert_eq!(app.ui.note.caret_line(), 0, "Up did not reach the first line");
    for key in [Key::Home, Key::End] {
        let caret = app.ui.note.caret();
        assert!(!send(&mut app, &mut st, &mut input, Event::Key { key, down: true }), "{key:?} was consumed on the leaf tier");
        assert_eq!(app.ui.note.caret(), caret, "{key:?} moved the caret on the leaf tier");
    }
    input.mods = Mods::SHIFT;
    assert!(send(&mut app, &mut st, &mut input, Event::Key { key: Key::Down, down: true }), "Shift+Down did not move");
    assert_eq!(app.ui.note.selected_str(), None, "Shift+Down selected on the leaf tier");
}

/// **An inline text area carries one cluster array** — M92/T92.70
/// (R-g-widgets-10). It carried two: the second, where a reline is built,
/// was the storage's own `InlineClusters<N>`, which no measurer without
/// an allocator ever fills. Its scratch is `NoClusters` now, zero bytes,
/// so the area's size over the field's is what an area adds, and on the
/// leaf tier a cluster is 12 bytes (its line index a `u16`, M92/T92.70).
#[test]
fn an_inline_text_area_carries_one_cluster_array() {
    use fulgurite::text::TextBuffer;
    let area = core::mem::size_of::<TextArea<InlineText<64>>>();
    let field = core::mem::size_of::<fulgurite_widgets::TextInput<InlineText<64>>>();
    let cluster = core::mem::size_of::<fulgurite::Cluster>();
    let scratch = core::mem::size_of::<<InlineText<64> as TextBuffer>::Scratch>();
    let array = core::mem::size_of::<<InlineText<64> as TextBuffer>::Clusters>();
    println!("TextArea<InlineText<64>> {area} B, TextInput<InlineText<64>> {field} B: the area adds {} B; its scratch {scratch} B (bound 0) beside one array of {array} B; a cluster {cluster} B", area as isize - field as isize);
    assert_eq!(scratch, 0, "an inline text area carries a second cluster array");
    if required() {
        assert_eq!(cluster, 12, "a leaf-tier cluster is not 12 bytes");
    }
}

/// A full note: eight bytes in eight, so the measurer's end cluster is
/// the one the store refuses.
#[derive(StaticTree, Default)]
#[widget(column)]
struct FullNoteUi {
    note: TextArea<InlineText<8>>,
}

/// The rects a node paints in one colour, on the leaf tier, where there
/// is no `DisplayList` to record into.
struct Tints(Vec<fulgurite::display::Rect>, fulgurite::display::Color);

impl fulgurite::display::Painter for Tints {
    fn rect(&mut self, r: fulgurite::display::Rect, c: fulgurite::display::Color) {
        if c == self.1 {
            self.0.push(r);
        }
    }
    fn text_run(&mut self, _: fulgurite::display::Rect, _: &str, _: f32, _: f32, _: u8, _: fulgurite::style::TextLook, _: fulgurite::display::Color) {}
    fn rounded_rect(&mut self, _: fulgurite::display::Rect, _: fulgurite::display::Color, _: f32) {}
    fn shadow(&mut self, _: fulgurite::display::Rect, _: f32, _: f32, _: Option<fulgurite::desc::Point>, _: fulgurite::display::Color) {}
    fn stroked_rect(&mut self, _: fulgurite::display::Rect, _: fulgurite::display::Color, _: f32, _: f32) {}
    fn line(&mut self, _: fulgurite::desc::Point, _: fulgurite::desc::Point, _: f32, _: fulgurite::display::Color) {}
    fn gradient(&mut self, _: fulgurite::display::Rect, _: fulgurite::display::Stops, _: fulgurite::display::GradShape, _: f32) {}
    fn image(&mut self, _: fulgurite::display::Rect, _: fulgurite::display::ImageId, _: fulgurite::display::Color, _: u32) {}
    fn glass(&mut self, _: fulgurite::display::Rect, _: f32, _: fulgurite::display::Material) {}
    fn push_clip(&mut self, _: fulgurite::display::Rect) {}
    fn pop_clip(&mut self) {}
    fn fills(&self) -> &[fulgurite::style::Fill] {
        &[]
    }
    fn path(&mut self, _: &[fulgurite::display::PathEl], _: fulgurite::display::Affine, _: fulgurite::display::PathPaint) {}
}

/// **A full inline text area tints its last character on the leaf tier**
/// — M96/T96.15 (R-j-text-2). With no allocator the area keeps no line
/// ends, only where the last character a full store kept ends
/// (`cut_end`); before it the select-all tint over a full
/// `TextArea<InlineText<8>>` stopped one character short.
#[test]
fn a_full_leaf_text_area_tints_its_last_character() {
    use fulgurite::widget::Node;
    const TINT: fulgurite::display::Color = fulgurite::display::Color(1, 2, 3, 255);
    let mut note = TextArea::new("abcdefgh");
    note.selection_color = Some(TINT);
    let mut ui = FullNoteUi { note };
    let mut st = [NodeState::default(); FullNoteUi::NODE_COUNT];
    let mut sty = [Style::default(); FullNoteUi::NODE_COUNT];
    pass::default_styles_into(&ui, &mut sty);
    let mut face = embedded::face::FACE;
    {
        let mut cx = fulgurite::cx::LayoutCx::new(&mut face);
        pass::layout_with(&mut ui, &mut cx, &sty, &mut st, VIEW);
    }
    assert_eq!(ui.note.as_str().len(), 8, "setup: the note is not full");
    assert!(ui.note.select_all(), "setup: nothing to select");
    let want = fulgurite::TextMeasure::measure(&mut face, "abcdefgh", st[1].font_size, f32::INFINITY).w;
    let mut p = Tints(Vec::new(), TINT);
    ui.note.paint(&st, 1, &mut p);
    let got: f32 = p.0.iter().map(|r| r[2] - r[0]).sum();
    println!("leaf TextArea<InlineText<8>> full: tint {:?} covers {got} px (want {want}, the text's width, within the 1 px a lone character measures apart from the run)", p.0);
    assert!(want > 0.0, "setup: the face measured nothing");
    assert!((got - want).abs() < 1.0, "a full leaf text area does not tint its last character: {got} of {want}");
}
