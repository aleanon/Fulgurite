//! **A passive overlay never takes focus** — M95/T95.2 (R-i-frame-1).
//!
//! Two mechanisms move focus into an overlay that opens:
//! `pass::settle_overlays` (M44/T44.10) and the driver's
//! `settle_overlay_focus`, owed by step 13's `opened` test (M57/A12).
//! The first refused a passive overlay — a toast that must not take
//! focus from the field the user is typing into — and the second never
//! asked, so a passive `Popup` with a button, opened by the application,
//! moved focus onto the button and the next keystroke went there. One
//! rule now (`pass::overlay_takes_focus`), asked by all three.
//!
//! Through a `Host`, under both strategies, with every setup step
//! asserted: the field is focused and typed into, the toast is open and
//! its Undo button is focusable, and only then is 'c' typed.

use fulgurite::event::EventCtx;
use fulgurite::invalidate::{Boundaries, Everything, Invalidation};
use fulgurite::prelude::*;
use fulgurite::retain::Incremental;
use fulgurite::Event;
use fulgurite_shell::Host;
use fulgurite_widgets::popup::{Anchor, Popup};
use fulgurite_widgets::prelude::*;

#[derive(StaticTree, Default)]
#[widget(row, spacing = 4.0)]
struct Bar {
    #[widget_id("msg")]
    msg: Label,
    #[widget_id("undo")]
    undo: Button<A>,
}

#[derive(StaticTree, Default)]
#[widget(column, spacing = 4.0)]
struct Ui {
    #[widget_id("field")]
    field: TextInput,
    #[widget_id("toast")]
    toast: Popup<Bar>,
}

#[derive(DeriveApp, Default)]
struct A {
    #[tree]
    ui: Ui,
    undone: u32,
}

fn idx(wid: &str) -> u32 {
    fulgurite::style::index_of_wid(<Ui as Widget>::SUB_TABLE, wid).unwrap() as u32
}

/// Type 'a' into the field, open the toast from code (`passive` as
/// given), type 'c'. Returns the focus after the toast opened and the
/// field's text.
fn run<I: Invalidation>(passive: bool) -> (Option<u32>, String) {
    let mut a = A::default();
    a.ui.toast = Popup::new(Bar::default());
    a.ui.toast.passive = passive;
    a.ui.toast.anchor = Anchor::WindowBottom;
    a.ui.toast.content.msg.set("Saved");
    a.ui.toast.content.undo.label = "Undo";
    a.ui.toast.content.undo.on_click = Some(|a: &mut A, _: &EventCtx| a.undone += 1);
    let mut h: Host<A, Incremental, I> = Host::new(a, 400, 300);
    h.pump();
    let field = idx("field");
    let s = h.states[field as usize];
    let (x, y) = (s.pos.x + 5.0, s.pos.y + 5.0);
    h.post(Event::PointerMove { x, y });
    h.post(Event::down(x, y));
    h.post(Event::PointerUp { x, y, button: fulgurite::event::PointerButton::Left });
    h.pump();
    assert_eq!(h.input.focus, Some(field), "setup: the field was not focused");
    h.post(Event::Text { ch: 'a' });
    h.pump();
    assert_eq!(h.app.ui.field.as_str(), "a", "setup: 'a' did not land");
    // The application shows its toast (code, not input).
    h.app.ui.toast.open = true;
    h.invalidate_all();
    for _ in 0..4 {
        h.pump();
    }
    let undo = idx("undo");
    let u = h.states[undo as usize];
    assert!(u.size.w > 0.0 && u.size.h > 0.0, "setup: the toast's Undo button was not laid out: {:?}", u.size);
    let after_open = h.input.focus;
    h.post(Event::Text { ch: 'c' });
    h.pump();
    (after_open, h.app.ui.field.as_str().to_string())
}

fn check<I: Invalidation>(name: &str) {
    let (field, undo) = (idx("field"), idx("undo"));
    let (focus, text) = run::<I>(true);
    println!("{name}, passive: focus {focus:?} after the toast opened (field {field}, undo {undo}); text {text:?} (want \"ac\")");
    assert_eq!(focus, Some(field), "{name}: a passive overlay took focus from the field being typed into");
    assert_eq!(text, "ac", "{name}: the keystroke after a passive overlay opened was lost");
    // The other direction: the same popup, not passive, takes focus
    // (M44/T44.10), so the rule refuses only what it should.
    let (focus, text) = run::<I>(false);
    println!("{name}, not passive: focus {focus:?} (want undo {undo}); text {text:?} (want \"a\")");
    assert_eq!(focus, Some(undo), "{name}: an ordinary popup did not take focus when it opened");
    assert_eq!(text, "a", "{name}: a key reached the field behind an ordinary popup");
}

#[test]
fn a_passive_overlay_leaves_focus_under_boundaries() {
    check::<Boundaries<256>>("boundaries");
}

#[test]
fn a_passive_overlay_leaves_focus_under_everything() {
    check::<Everything>("everything");
}
