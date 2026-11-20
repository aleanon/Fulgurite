//! **A text field on the leaf tier keeps what a keypad needs** —
//! M92/T92.44 (R-g-emb-7; `docs/results-embedded.md`, "What a small tree
//! pays for").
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
use fulgurite::{pass, wid_index, Event, NodeState, Style};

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
