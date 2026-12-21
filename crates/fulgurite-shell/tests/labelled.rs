//! **A control's words are part of it** — M57/B11, B12
//! (`docs/plan-widget-fixes.md`).
//!
//! The showcase paired each toggle with a `Label`, and clicking "I agree"
//! did nothing; and a toggle that was *on* showed no hover and no press,
//! because its body is `color` and only `background` was shaded
//! (`docs/widget-audit.md`, CheckBox, Switch). Through a `Host`, because
//! both are about which node the pass hovers and presses.

use fulgurite::{App as DeriveApp, Event, EventCtx, StaticTree, Widget};
use fulgurite_shell::Host;
use fulgurite_widgets::{CheckBox, Labelled};

#[derive(StaticTree, Default)]
#[widget(row, spacing = 30.0)]
struct Ui {
    #[widget_id("agree")]
    agree: Labelled<CheckBox<App>>,
}

#[derive(DeriveApp, Default)]
struct App {
    #[tree]
    ui: Ui,
    flips: u32,
}

fn flip(a: &mut App, _: &EventCtx) {
    a.flips += 1;
}

fn host() -> Host<App> {
    let mut app = App::default();
    let t = CheckBox::<App> { on_toggle: Some(flip), ..Default::default() };
    app.ui.agree = Labelled::new(t, "I agree to the terms");
    let mut h = Host::new(app, 500, 100);
    h.pump();
    h
}

fn at(id: &str) -> usize {
    fulgurite::style::index_of_wid(<Ui as Widget>::SUB_TABLE, id).unwrap()
}

#[test]
fn a_click_on_the_words_is_a_click_on_the_control() {
    let mut h = host();
    let (w, c) = (h.states[at("agree")], h.states[at("agree") + 1]);
    println!("labelled {:?}+{:?}, control {:?}+{:?}", w.pos, w.size, c.pos, c.size);
    assert!(w.size.w > c.size.w + 60.0, "setup: the words take no room");
    let (x, y) = (w.pos.x + w.size.w - 10.0, w.pos.y + w.size.h / 2.0);
    h.post(Event::PointerDown { x, y, button: fulgurite::PointerButton::Left, clicks: 1 });
    h.pump();
    h.post(Event::PointerUp { x, y, button: fulgurite::PointerButton::Left });
    h.pump();
    assert_eq!(h.app.flips, 1, "a click on the words did not reach the toggle");
    // Past the words is not the control.
    let x = w.pos.x + w.size.w + 10.0;
    h.post(Event::PointerDown { x, y, button: fulgurite::PointerButton::Left, clicks: 1 });
    h.pump();
    h.post(Event::PointerUp { x, y, button: fulgurite::PointerButton::Left });
    h.pump();
    assert_eq!(h.app.flips, 1, "a click past the words flipped it");
}

#[test]
fn hovering_the_words_shades_the_control_even_when_on() {
    let mut h = host();
    h.app.ui.agree.control.on = true;
    h.invalidate_all();
    h.pump();
    let i = at("agree") + 1;
    let rest = h.states[i].fg;
    let w = h.states[at("agree")];
    h.post(Event::PointerMove { x: w.pos.x + w.size.w - 10.0, y: w.pos.y + w.size.h / 2.0 });
    h.pump();
    let hover = h.states[i].fg;
    println!("on body at rest {rest:?}, hovered via the words {hover:?}; control hovered {}", h.states[i].hovered);
    assert!(h.states[i].hovered, "hovering the words did not hover the control");
    assert_ne!(rest, hover, "an on toggle shows no hover");
}

// ---------------------------------------------------------------------
// **M104/T104.10 (#17's sibling): words built at run time.** The label
// was a `&'static str`, so a count read from data meant leaking a
// `String`. `Labelled<W, String>` takes owned words; the memo keys on
// their content, so a label rewritten through the field is measured and
// painted at the next layout, as wide as the same words written in the
// source.
// ---------------------------------------------------------------------

#[derive(StaticTree, Default)]
#[widget(row, spacing = 30.0)]
struct OwnedUi {
    #[widget_id("agree")]
    agree: Labelled<CheckBox<OwnedApp>, String>,
}

#[derive(DeriveApp, Default)]
struct OwnedApp {
    #[tree]
    ui: OwnedUi,
}

#[test]
fn owned_words_are_measured_painted_and_published_like_static_ones() {
    use fulgurite::display::{Cmd, DisplayList};
    use fulgurite::widget::Node;
    let i = fulgurite::style::index_of_wid(<OwnedUi as Widget>::SUB_TABLE, "agree").unwrap();
    let mut a = OwnedApp::default();
    a.ui.agree.label = format!("{} items selected", 3);
    let mut h: Host<OwnedApp> = Host::new(a, 500, 100);
    h.pump();
    let three = h.states[i].size.w;
    h.app.ui.agree.label = format!("{} items selected", 1200);
    h.invalidate_all();
    h.pump();
    let more = h.states[i].size.w;

    // The same words as a `&'static str`, in the default `Labelled`.
    let mut s = App::default();
    s.ui.agree = Labelled::new(CheckBox::<App>::default(), "1200 items selected");
    let mut hs: Host<App> = Host::new(s, 500, 100);
    hs.pump();
    let statik = hs.states[at("agree")].size.w;

    let mut list = DisplayList::new();
    h.app.ui.agree.paint(&h.states, i, &mut list);
    let painted: Vec<String> = list
        .cmds
        .iter()
        .filter_map(|c| match c {
            Cmd::Text { text, .. } => Some(list.str_of(*text).to_string()),
            _ => None,
        })
        .collect();
    println!("\"3 items selected\" {three} px, \"1200 items selected\" {more} px, the same 'static {statik} px; painted {painted:?}");
    assert!(more > three, "owned words rewritten through the field were not measured again");
    assert_eq!(more, statik, "owned words measure differently from the same 'static ones");
    assert_eq!(painted, vec!["1200 items selected".to_string()], "the owned words were not painted");
}
