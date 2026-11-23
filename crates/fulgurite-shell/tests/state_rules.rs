//! **`:state` rules in a running host** — M62/T62.7a
//! (`docs/lss-selectors-decision.md` §3.3, §3.4).
//!
//! The cascade resolves `:hovered`, `:pressed`, `:focused` and
//! `:focus-visible` against the host's interaction, and the driver
//! re-cascades and marks what a change of it reaches
//! (`style::restyle_states`). These drive a real `Host` and read what the
//! frame stamped into `NodeState` — the colour a node paints — not only the
//! style array, because a re-cascade nobody marked leaves the style right
//! and the paint stale under `Boundaries`:
//!
//! - a `:hovered` rule on a container restyles it and the descendants it
//!   describes while the pointer is anywhere inside it, and reverts when it
//!   leaves, under `Everything` and under `Boundaries`;
//! - the number of nodes re-cascaded per move: a move between two children
//!   of `#card` re-cascades nothing at or above `#card`, and entering the
//!   window with no rule naming the root re-cascades nothing at the root;
//! - a sheet set while the pointer is over a `:hovered` node keeps it
//!   hovered;
//! - `:pressed` follows the press latch and clears on release.
//!
//! `tests/shadow.rs` has the oracle's leg (M41), which names the node a
//! missing mark leaves stale.

use fulgurite::invalidate::{Boundaries, Everything, Invalidation};
use fulgurite::retain::Incremental;
use fulgurite::style::{Complex, Length, Patch, Restyled, Rule, Selector, Simple, StateSet, Step};
use fulgurite::{App as DeriveApp, Color, Event, StaticTree, Widget};
use fulgurite_shell::Host;
use fulgurite_widgets::ops::{Button, Label};

#[derive(StaticTree, Default)]
#[widget(column, spacing = 4.0)]
struct Card {
    #[widget_id("a")]
    #[widget_class("title")]
    a: Label,
    #[widget_id("b")]
    #[widget_class("title")]
    b: Label,
}

#[derive(StaticTree, Default)]
#[widget(column, spacing = 8.0)]
struct Ui {
    #[widget_id("card")]
    card: Card,
    #[widget_id("other")]
    other: Label,
    #[widget_id("go")]
    go: Button<App>,
}

#[derive(DeriveApp, Default)]
struct App {
    #[tree]
    ui: Ui,
}

const REST_BG: Color = Color(240, 240, 240, 255);
const HOVER_BG: Color = Color(200, 30, 30, 255);
const REST_FG: Color = Color(10, 10, 10, 255);
const HOVER_FG: Color = Color(250, 250, 0, 255);
const PRESS_BG: Color = Color(0, 120, 0, 255);

const CARD_HOVERED: Selector = Selector::Complex(&Complex::new(&[Simple::Id("card"), Simple::State(StateSet::HOVERED)], &[]));
const CARD_HOVERED_TITLE: Selector = Selector::Complex(&Complex::new(
    &[Simple::Class("title")],
    &[Step::descendant(&[Simple::Id("card"), Simple::State(StateSet::HOVERED)])],
));
const GO_PRESSED: Selector = Selector::Complex(&Complex::new(&[Simple::Id("go"), Simple::State(StateSet::PRESSED)], &[]));

fn sheet() -> Vec<Rule> {
    vec![
        Rule::new(Selector::Class("title"), Patch::new().width(Length::Fixed(120.0)).height(Length::Fixed(20.0)).color(REST_FG)),
        Rule::new(Selector::Id("other"), Patch::new().width(Length::Fixed(120.0)).height(Length::Fixed(20.0))),
        Rule::new(Selector::Id("card"), Patch::new().background(REST_BG)),
        Rule::new(CARD_HOVERED, Patch::new().background(HOVER_BG)),
        Rule::new(CARD_HOVERED_TITLE, Patch::new().color(HOVER_FG)),
        // No paint-time dims on `#go`, so the colour it paints is the
        // cascade's alone and `:pressed` is what moves it.
        Rule::new(
            Selector::Id("go"),
            Patch::new().width(Length::Fixed(80.0)).height(Length::Fixed(24.0)).pressed_dim(0.0).hover_dim(0.0),
        ),
        Rule::new(GO_PRESSED, Patch::new().background(PRESS_BG)),
    ]
}

fn idx(wid: &str) -> usize {
    fulgurite::style::index_of_wid(<Ui as Widget>::SUB_TABLE, wid).unwrap()
}

fn host<I: Invalidation + Default>() -> Host<App, Incremental, I> {
    let mut h: Host<App, Incremental, I> = Host::new(App::default(), 300, 200);
    h.set_stylesheet(&sheet());
    h.pump();
    h.pump();
    h
}

fn centre<I: Invalidation>(h: &Host<App, Incremental, I>, wid: &str) -> (f32, f32) {
    let s = h.states[idx(wid)];
    assert!(s.size.w > 0.0 && s.size.h > 0.0, "setup: `#{wid}` was laid out at {:?}", s.size);
    (s.pos.x + s.size.w / 2.0, s.pos.y + s.size.h / 2.0)
}

/// Move to `wid`'s centre and pump; asserts the pointer landed there.
fn move_to<I: Invalidation>(h: &mut Host<App, Incremental, I>, wid: &str) -> Restyled {
    let (x, y) = centre(h, wid);
    h.post(Event::PointerMove { x, y });
    h.pump();
    assert_eq!(h.input.hovered, Some(idx(wid) as u32), "setup: the move did not hover `#{wid}`");
    h.driver.last_restyled()
}

/// What the frame painted for the card and its two titles: the card's
/// background and each title's colour, from `NodeState`, which layout
/// stamps from the style — the paint a user sees.
fn painted<I: Invalidation>(h: &Host<App, Incremental, I>) -> (Color, Color, Color) {
    (h.states[idx("card")].bg, h.states[idx("a")].fg, h.states[idx("b")].fg)
}

fn hover_restyles_and_reverts<I: Invalidation + Default>() {
    let mut h = host::<I>();
    let strategy = h.strategy();
    assert_eq!(painted(&h), (REST_BG, REST_FG, REST_FG), "{strategy}: setup: the rest colours");
    move_to(&mut h, "a");
    println!("{strategy}: on #a, painted {:?}", painted(&h));
    assert_eq!(h.styles[idx("b")].color, HOVER_FG, "{strategy}: the cascade did not restyle `#b` under a hovered `#card`");
    assert_eq!(
        painted(&h),
        (HOVER_BG, HOVER_FG, HOVER_FG),
        "{strategy}: with the pointer on `#a`, `#card:hovered` and `#card:hovered .title` must paint the card and \
         both titles -- a re-cascade the frame did not lay out paints the old colour"
    );
    move_to(&mut h, "b");
    assert_eq!(painted(&h), (HOVER_BG, HOVER_FG, HOVER_FG), "{strategy}: on `#b`, still inside `#card`");
    move_to(&mut h, "other");
    println!("{strategy}: on #other, painted {:?}", painted(&h));
    assert_eq!(painted(&h), (REST_BG, REST_FG, REST_FG), "{strategy}: the pointer left `#card` and it kept its hover colours");
    move_to(&mut h, "b");
    h.post(Event::PointerLeft);
    h.pump();
    assert_eq!(h.input.hovered, None, "setup: the pointer left the window");
    assert_eq!(painted(&h), (REST_BG, REST_FG, REST_FG), "{strategy}: the pointer left the window and `#card` kept its hover colours");
}

#[test]
fn a_hovered_container_restyles_while_the_pointer_is_inside_it_everything() {
    hover_restyles_and_reverts::<Everything>();
}

#[test]
fn a_hovered_container_restyles_while_the_pointer_is_inside_it_boundaries() {
    hover_restyles_and_reverts::<Boundaries<16>>();
}

/// **What one move re-cascades**, counted (the owner, 2026-11-23): only
/// the named nodes whose hovered bit changed.
#[test]
fn a_move_re_cascades_only_the_named_nodes_whose_hover_changed() {
    let mut h = host::<Boundaries<16>>();
    let card = <Ui as Widget>::SUB_TABLE.len();
    let card_nodes = fulgurite::style::subtree_range(<Ui as Widget>::SUB_TABLE, idx("card")).len() as u32;
    // Entering on `#other`: the root and `#other` become hovered, and no
    // rule names either.
    let r = move_to(&mut h, "other");
    println!("entering on #other: {r:?} ({card} nodes in all)");
    assert_eq!(r, Restyled::default(), "entering the window re-cascaded {r:?}: no `:hovered` rule names the root or `#other`");
    let r = move_to(&mut h, "a");
    println!("#other -> #a: {r:?}");
    assert_eq!(r, Restyled { roots: 1, nodes: card_nodes }, "into `#card`: its subtree, and nothing above it");
    let r = move_to(&mut h, "b");
    println!("#a -> #b: {r:?}");
    assert_eq!(r, Restyled::default(), "a move between two children of `#card` re-cascaded {r:?}: nothing at or above `#card` changed");
    let r = move_to(&mut h, "go");
    println!("#b -> #go: {r:?}");
    assert_eq!(r, Restyled { roots: 1, nodes: card_nodes }, "out of `#card`: its subtree again, and not `#go`'s");
}

/// **A sheet set while the pointer is inside `#card` keeps it hovered**:
/// the host cascades under the interaction in force, not under none.
#[test]
fn a_sheet_set_mid_hover_keeps_the_hovered_style() {
    let mut h = host::<Boundaries<16>>();
    move_to(&mut h, "a");
    h.set_stylesheet(&sheet());
    assert_eq!(h.styles[idx("card")].background, HOVER_BG, "a sheet set under the pointer forgot `#card:hovered`");
    h.set_palette(fulgurite::style::Palette::DARK);
    assert_eq!(h.styles[idx("b")].color, HOVER_FG, "a palette set under the pointer forgot `#card:hovered .title`");
    h.pump();
    assert_eq!(painted(&h), (HOVER_BG, HOVER_FG, HOVER_FG));
    move_to(&mut h, "other");
    assert_eq!(painted(&h), (REST_BG, REST_FG, REST_FG), "after the sheet was set, leaving did not revert");
}

/// **`:pressed` follows the press latch** (`InputState::pressed`), and a
/// button takes no capture, so a rule reading the capture never fires on
/// one.
#[test]
fn a_pressed_rule_follows_the_press_and_clears_on_release() {
    let mut h = host::<Boundaries<16>>();
    let go = idx("go");
    let (x, y) = centre(&h, "go");
    h.post(Event::PointerMove { x, y });
    h.pump();
    let rest = h.states[go].bg;
    assert_ne!(rest, PRESS_BG, "setup: `#go` does not rest in the press colour");
    h.post(Event::down(x, y));
    h.pump();
    println!("pressed {:?}, capture {:?}, bg {:?}", h.input.pressed, h.input.capture, h.states[go].bg);
    assert_eq!(h.input.pressed, Some(go as u32), "setup: the press did not latch on `#go`");
    assert_eq!(h.states[go].bg, PRESS_BG, "`#go:pressed` did not paint while `#go` held the press");
    h.post(Event::up(x, y));
    h.pump();
    assert_eq!(h.input.pressed, None, "setup: the release did not clear the latch");
    assert_eq!(h.states[go].bg, rest, "`#go:pressed` stayed after the release");
}
