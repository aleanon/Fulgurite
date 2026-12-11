//! **A pasted newline is a line break for a field and nothing for a
//! button** — M94/T94.7 (`docs/plan-review-fixes-282f4ac4.md`), closing
//! R-h-shell-1 (`docs/results-review-282f4ac4.md`).
//!
//! `Host::paste_as_typing`, the path for a focused node with no
//! `Node::paste` of its own, turned every newline into an Enter *press*
//! and never sent the release. On a focused `Button` the press activated
//! it, so `paste_taken_with` answered `Some(1)` where its rustdoc (and
//! M90's X3) says a button "consumed none of the characters typed in its
//! place" and answers `None`, which is what lets an Edit menu's Paste
//! accelerator answer Ctrl+V. And the activation key's held bit (M57/A10)
//! was left set, so the user's next real Enter read as a repeat and did
//! nothing.
//!
//! The other direction: a `TextArea`, which takes a line break only as
//! Enter, still keeps every pasted newline, a real Enter after the paste
//! still breaks the line; and a paste into a node that takes text through
//! `on_event` gets its line breaks as Enter and leaves no key held, so a
//! real Enter on a button clicked after it still activates the button.

use fulgurite::event::EventCtx;
use fulgurite::prelude::*;
use fulgurite::style::{Length, Patch, Rule, Selector};
use fulgurite::{Event, Key};
use fulgurite_shell::Host;
use fulgurite_widgets::prelude::*;

#[derive(StaticTree, Default)]
#[widget(column, spacing = 4.0)]
struct Ui {
    #[widget_id("ok")]
    ok: Button<Store>,
    #[widget_id("area")]
    area: TextArea,
    #[widget_id("keys")]
    keys: Keys,
}

#[derive(Default)]
struct Store {
    clicks: u32,
}

#[derive(DeriveApp, Default)]
struct App {
    #[tree]
    ui: Ui,
    #[state]
    store: Store,
}

fn at(wid: &str) -> usize {
    fulgurite::style::index_of_wid(<Ui as Widget>::SUB_TABLE, wid).expect(wid)
}

fn host() -> Host<App> {
    let mut app = App::default();
    app.ui.ok.label = "Delete";
    app.ui.ok.on_click = Some(|s: &mut Store, _: &EventCtx| s.clicks += 1);
    let mut h: Host<App> = Host::new(app, 320, 200);
    h.set_stylesheet(&[Rule::new(Selector::Id("ok"), Patch::new().width(Length::Fixed(60.0)).height(Length::Fixed(24.0)))]);
    h.pump();
    h
}

fn enter(h: &mut Host<App>) {
    h.post(Event::Key { key: Key::Enter, down: true });
    h.post(Event::Key { key: Key::Enter, down: false });
    h.pump();
}

#[test]
fn ctrl_v_on_a_clicked_button_does_not_click_it() {
    let mut h = host();
    let ok = at("ok");
    let st = h.states[ok];
    h.click(st.pos.x + 5.0, st.pos.y + 5.0);
    h.pump();
    assert_eq!((h.app.store.clicks, h.input.focus), (1, Some(ok as u32)), "setup: the click did not land and focus the button");
    let took = h.paste_taken_with("some copied line\n", &mut fulgurite::cx::BlockMetrics);
    println!("paste_taken_with(\"some copied line\\n\") = {took:?}: clicks {} (wanted None, 1)", h.app.store.clicks);
    let plain = h.paste_taken_with("no newline", &mut fulgurite::cx::BlockMetrics);
    println!("paste_taken_with(\"no newline\") = {plain:?}: clicks {} (wanted None, 1)", h.app.store.clicks);
    assert_eq!((took, h.app.store.clicks), (None, 1), "a pasted newline clicked the focused button, or it took the paste");
    assert_eq!(plain, None, "a paste with no newline was taken by a button");
}

#[test]
fn a_pasted_newline_leaves_no_key_held() {
    let mut h = host();
    h.post(Event::Key { key: Key::Tab, down: true });
    h.post(Event::Key { key: Key::Tab, down: false });
    h.pump();
    assert_eq!(h.input.focus, Some(at("ok") as u32), "setup: Tab did not focus the button");
    enter(&mut h);
    assert_eq!(h.app.store.clicks, 1, "setup: a real Enter did not activate the button");
    let kept = h.paste("\n\n");
    let after_paste = h.app.store.clicks;
    enter(&mut h);
    let after_enter = h.app.store.clicks;
    println!("paste(\"\\n\\n\") kept {kept}: clicks {after_paste} (wanted 1); a real Enter after it: clicks {after_enter} (wanted 2)");
    assert_eq!(after_paste, 1, "a paste activated the focused button");
    assert_eq!(after_enter, 2, "the real Enter after a paste was swallowed: the paste left Enter held");
}

#[test]
fn a_text_area_still_takes_pasted_newlines_and_the_next_enter() {
    let mut h = host();
    let area = at("area");
    let st = h.states[area];
    h.click(st.pos.x + 5.0, st.pos.y + 5.0);
    h.pump();
    assert_eq!(h.input.focus, Some(area as u32), "setup: the click did not focus the area");
    let took = h.paste_taken_with("ab\ncd\n", &mut fulgurite::cx::BlockMetrics);
    h.post(Event::Text { ch: 'x' });
    h.pump();
    enter(&mut h);
    h.post(Event::Text { ch: 'y' });
    h.pump();
    let text = h.app.ui.area.as_str().to_owned();
    println!("pasted \"ab\\ncd\\n\" = {took:?}, then 'x', Enter, 'y': {text:?} (wanted \"ab\\ncd\\nx\\ny\")");
    assert_eq!(took, Some(6), "the area did not take every character of the paste");
    assert_eq!(text, "ab\ncd\nx\ny", "a pasted or a later real newline was lost in the area");
    assert_eq!(h.app.store.clicks, 0, "the paste reached the button");
}

/// A focusable leaf that edits only through `on_event`, with no paste and
/// no caret of its own: `paste_widgets.rs`'s `Keys`, the node the typing
/// path exists for. Every caret widget in `fulgurite-widgets` has its own
/// `Node::paste` and never reaches that path.
#[derive(Default)]
pub struct Keys {
    got: core::cell::RefCell<String>,
}

impl Widget for Keys {
    const ARENA_NAMES: fulgurite::widget::ArenaNames = fulgurite::widget::ArenaNames::NONE;
    const NODE_COUNT: usize = 1;
    const DEPTH: usize = 1;
    const STACK: usize = ::fulgurite::desc::LEAF_STACK_BYTES;
    const IS_RIGID: bool = true;
    const SUB_TABLE: &'static [fulgurite::desc::NodeDesc] =
        &[fulgurite::desc::NodeDesc::new(0, fulgurite::desc::NO_PARENT, 0, 0, fulgurite::desc::NodeDesc::FOCUSABLE)];
    const KIND: &'static str = "paste-keys";
    const SEEDS: &'static [fulgurite::style::Seed] = &[fulgurite::style::Seed::unlinted(Self::KIND, Self::type_defaults)];
}

impl fulgurite::widget::Node for Keys {
    fn layout(
        &mut self,
        _cx: &mut fulgurite::LayoutCx,
        limits: fulgurite::Constraints,
        style: &[fulgurite::style::Style],
        st: &mut [fulgurite::desc::NodeState],
        i: usize,
    ) -> fulgurite::Size {
        let size = fulgurite::ops::resolve_self(limits, &style[i], fulgurite::Size { w: 40.0, h: 20.0 });
        fulgurite::ops::record_painted(st, i, limits, size, &style[i])
    }
    fn paint(&self, _st: &[fulgurite::desc::NodeState], _i: usize, _out: &mut dyn fulgurite::display::Painter) {}
    fn on_event(&mut self, ev: &Event, _cx: &EventCtx) -> bool {
        match ev {
            Event::Text { ch } if !ch.is_control() => self.got.borrow_mut().push(*ch),
            Event::Key { key: Key::Enter, down: true } => self.got.borrow_mut().push('\n'),
            _ => return false,
        }
        true
    }
    fulgurite::leaf_common!(Keys, fulgurite::desc::NodeDesc::FOCUSABLE);
}

impl<S> fulgurite::event::Handlers<S> for Keys {
    fn handler(&self, _sel: fulgurite::event::NodeSel) -> Option<fn(&mut S, &EventCtx)> {
        None
    }
}

/// The release. A node that takes text through `on_event` gets a pasted
/// newline as Enter, and before T94.7 the press was never released: a
/// button clicked right after the paste read the next real Enter as a
/// repeat of the pasted one, and swallowed it. A leading newline, before
/// the node has taken any character and on a node with no caret, is
/// dropped as a button's is.
#[test]
fn a_paste_into_a_typing_node_leaves_no_key_held() {
    let mut h = host();
    let (keys, ok) = (at("keys"), at("ok"));
    let st = h.states[keys];
    h.click(st.pos.x + 5.0, st.pos.y + 5.0);
    h.pump();
    assert_eq!(h.input.focus, Some(keys as u32), "setup: the click did not focus the typing node");
    let kept = h.paste("\nab\ncd\n");
    let got = h.app.ui.keys.got.borrow().clone();
    let held = h.input.held;
    let b = h.states[ok];
    h.click(b.pos.x + 5.0, b.pos.y + 5.0);
    h.pump();
    assert_eq!((h.app.store.clicks, h.input.focus), (1, Some(ok as u32)), "setup: the click did not land on the button");
    enter(&mut h);
    println!(
        "paste(\"\\nab\\ncd\\n\") kept {kept} as {got:?} (wanted 6, \"ab\\ncd\\n\"); keys held {held:#04b} (wanted 0); \
         a click and a real Enter on the button: clicks {} (wanted 2)",
        h.app.store.clicks
    );
    assert_eq!((kept, got.as_str()), (6, "ab\ncd\n"), "the typing node did not take the paste's text and line breaks");
    assert_eq!(held, 0, "the paste left a key held");
    assert_eq!(h.app.store.clicks, 2, "a real Enter after the paste was swallowed as a repeat");
}

/// **A pasted line break is every character the predicate names** —
/// M100/T100.8 (`docs/plan-review-fixes-fc924cb5.md`, the line-break scan
/// widened to the shell): `paste_as_typing` pressed Enter for `\r` and
/// `\n` only, so a pasted U+2028 reached a typing node as a character and
/// a VT, FF or NEL was dropped as a control. Into `Keys`, which takes a
/// line break only as Enter: each must arrive as one Enter, `\r\n` once.
#[test]
fn a_pasted_break_is_every_character_the_predicate_names() {
    let seps: Vec<String> = (0..=0x10ffffu32)
        .filter_map(char::from_u32)
        .filter(|&c| fulgurite::text::ends_line(c))
        .map(String::from)
        .chain(["\r\n".to_string()])
        .collect();
    let mut bad = Vec::new();
    for sep in &seps {
        let mut h = host();
        let keys = at("keys");
        let st = h.states[keys];
        h.click(st.pos.x + 5.0, st.pos.y + 5.0);
        h.pump();
        assert_eq!(h.input.focus, Some(keys as u32), "setup: the click did not focus the typing node");
        h.app.ui.keys.got.borrow_mut().clear();
        let _ = h.paste(&format!("a{sep}b"));
        let got = h.app.ui.keys.got.borrow().clone();
        println!("paste \"a{sep:?}b\" into Keys: {got:?} (want \"a\\nb\": 'a', one Enter, 'b')");
        if got != "a\nb" {
            bad.push(format!("{sep:?}: {got:?}"));
        }
    }
    assert!(bad.is_empty(), "a pasted line break did not arrive as one Enter:\n{}", bad.join("\n"));
}
