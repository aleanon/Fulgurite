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
//! - `:pressed` follows the press latch and clears on release, and a
//!   slider dragged off its track keeps both the latch and the capture
//!   until the release (the decision record said the latch dropped first;
//!   it does not);
//! - **the widget states** (M62/T62.7b): `:checked` follows a click on the
//!   toggle and a click elsewhere that flips its bound state, `:expanded`
//!   a disclosure's header and a chooser's opening and its choice, which
//!   closes it in layout, under both strategies, with the number re-cascaded counted, and a
//!   toggle inside a `Labelled` answering at its own index.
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

// ---------------------------------------------------------------------
// M62/T62.7b: widget states, `:checked` and `:expanded`.

use fulgurite::EventCtx;
use fulgurite_widgets::{CheckBox, Collapsible, Labelled};

#[derive(StaticTree, Default)]
#[widget(column, spacing = 4.0)]
struct WBody {
    #[widget_class("hint")]
    hint: Label,
}

#[derive(StaticTree, Default)]
#[widget(column, spacing = 8.0)]
struct WUi {
    #[widget_id("agree")]
    agree: CheckBox<WStore>,
    /// A button elsewhere whose handler flips what `#agree` is bound to:
    /// the toggle changes without being the node the click landed on.
    #[widget_id("flip")]
    flip: Button<WStore>,
    #[widget_id("sec")]
    sec: Collapsible<WBody>,
    #[widget_id("wrapped")]
    wrapped: Labelled<CheckBox<WStore>>,
    #[widget_id("pick")]
    pick: fulgurite_widgets::PickList<4>,
}

#[derive(Default)]
struct WStore {
    agree: bool,
    wrapped: bool,
}

#[derive(DeriveApp, Default)]
struct WApp {
    #[tree]
    ui: WUi,
    #[state]
    #[bind(ui.agree.on, agree)]
    #[bind(ui.wrapped.control.on, wrapped)]
    store: WStore,
}

const CHECKED_BG: Color = Color(0, 90, 200, 255);
const OPEN_BG: Color = Color(255, 200, 0, 255);
const OPEN_FG: Color = Color(200, 0, 200, 255);

const AGREE_CHECKED: Selector = Selector::Complex(&Complex::new(&[Simple::Id("agree"), Simple::State(StateSet::CHECKED)], &[]));
const SEC_EXPANDED: Selector = Selector::Complex(&Complex::new(&[Simple::Id("sec"), Simple::State(StateSet::EXPANDED)], &[]));
const SEC_EXPANDED_HINT: Selector = Selector::Complex(&Complex::new(
    &[Simple::Class("hint")],
    &[Step::descendant(&[Simple::Id("sec"), Simple::State(StateSet::EXPANDED)])],
));
/// The toggle inside `#wrapped`: its own node, one below the wrapper's.
const WRAPPED_CHECKED: Selector = Selector::Complex(&Complex::new(
    &[Simple::Kind("checkbox"), Simple::State(StateSet::CHECKED)],
    &[Step::child(&[Simple::Id("wrapped")])],
));
const PICK_EXPANDED: Selector = Selector::Complex(&Complex::new(&[Simple::Id("pick"), Simple::State(StateSet::EXPANDED)], &[]));

fn wsheet() -> Vec<Rule> {
    let size = |w, h| Patch::new().width(Length::Fixed(w)).height(Length::Fixed(h));
    vec![
        // No paint-time dims on a checkbox, so the colour it paints is the
        // cascade's alone.
        Rule::new(Selector::Kind("checkbox"), Patch::new().hover_dim(0.0).pressed_dim(0.0)),
        Rule::new(Selector::Id("agree"), size(24.0, 24.0)),
        Rule::new(Selector::Id("flip"), size(80.0, 24.0)),
        Rule::new(Selector::Id("sec"), Patch::new().width(Length::Fixed(200.0))),
        Rule::new(Selector::Class("hint"), size(120.0, 20.0).color(REST_FG)),
        Rule::new(AGREE_CHECKED, Patch::new().background(CHECKED_BG)),
        Rule::new(SEC_EXPANDED, Patch::new().background(OPEN_BG)),
        Rule::new(SEC_EXPANDED_HINT, Patch::new().color(OPEN_FG)),
        Rule::new(WRAPPED_CHECKED, Patch::new().background(CHECKED_BG)),
        Rule::new(PICK_EXPANDED, Patch::new().background(OPEN_BG)),
    ]
}

fn widx(wid: &str) -> usize {
    fulgurite::style::index_of_wid(<WUi as Widget>::SUB_TABLE, wid).unwrap()
}

fn whost<I: Invalidation + Default>() -> Host<WApp, Incremental, I> {
    let mut app = WApp::default();
    app.ui.agree.on_toggle = Some(|s: &mut WStore, _: &EventCtx| s.agree = !s.agree);
    app.ui.flip.on_click = Some(|s: &mut WStore, _: &EventCtx| s.agree = !s.agree);
    app.ui.wrapped.control.on_toggle = Some(|s: &mut WStore, _: &EventCtx| s.wrapped = !s.wrapped);
    app.ui.pick = fulgurite_widgets::PickList::new(["one", "two", "three"]);
    let mut h: Host<WApp, Incremental, I> = Host::new(app, 400, 400);
    h.set_stylesheet(&wsheet());
    h.pump();
    h.pump();
    h
}

/// Press and release at `i`'s centre (pumping each), at `dy` from its top
/// when given; asserts the release was handled.
fn wclick<I: Invalidation>(h: &mut Host<WApp, Incremental, I>, i: usize, dy: Option<f32>) {
    let st = h.states[i];
    assert!(st.size.w > 0.0 && st.size.h > 0.0, "setup: node {i} was laid out at {:?}", st.size);
    let (x, y) = (st.pos.x + st.size.w / 2.0, st.pos.y + dy.unwrap_or(st.size.h / 2.0));
    h.post(Event::down(x, y));
    let down = h.pump();
    h.post(Event::up(x, y));
    let up = h.pump();
    assert!(down || up, "setup: the click on node {i} was not handled");
}

fn checked_follows_a_click<I: Invalidation + Default>() {
    let mut h = whost::<I>();
    let strategy = h.strategy();
    let agree = widx("agree");
    let rest = h.states[agree].bg;
    assert_ne!(rest, CHECKED_BG, "{strategy}: setup: `#agree` does not rest checked");
    wclick(&mut h, agree, None);
    println!("{strategy}: click on #agree: on {}, bg {:?}, {:?}", h.app.ui.agree.on, h.states[agree].bg, h.driver.last_widget_restyled());
    assert!(h.app.ui.agree.on, "{strategy}: setup: the click did not check `#agree`");
    assert_eq!(
        h.states[agree].bg, CHECKED_BG,
        "{strategy}: `#agree:checked` did not paint after a click checked it -- a re-cascade the frame did not lay \
         out paints the old colour"
    );
    // A click on `#flip` unchecks it through the binding: the toggle is not
    // the node the event landed on.
    wclick(&mut h, widx("flip"), None);
    assert!(!h.app.ui.agree.on, "{strategy}: setup: `#flip` did not uncheck `#agree`");
    assert_eq!(h.states[agree].bg, rest, "{strategy}: `#agree:checked` stayed after `#flip` unchecked it");
    // The disclosure: a press on its header opens it.
    let sec = widx("sec");
    let rest_sec = h.states[sec].bg;
    wclick(&mut h, sec, Some(8.0));
    assert!(h.app.ui.sec.is_open(), "{strategy}: setup: the header press did not open `#sec`");
    let hint = fulgurite::style::subtree_range(<WUi as Widget>::SUB_TABLE, sec)
        .find(|&k| <WUi as Widget>::SUB_TABLE[k].classes == ["hint"])
        .expect("setup: a `.hint`");
    println!("{strategy}: #sec opened: bg {:?}, hint fg {:?}", h.states[sec].bg, h.states[hint].fg);
    assert_eq!(h.states[sec].bg, OPEN_BG, "{strategy}: `#sec:expanded` did not paint after the header opened it");
    assert_eq!(h.states[hint].fg, OPEN_FG, "{strategy}: `#sec:expanded .hint` did not paint the opened body");
    wclick(&mut h, sec, Some(8.0));
    assert!(!h.app.ui.sec.is_open(), "{strategy}: setup: the second press did not close `#sec`");
    assert_eq!(h.states[sec].bg, rest_sec, "{strategy}: `#sec:expanded` stayed after the header closed it");
}

#[test]
fn a_checked_rule_follows_a_click_everything() {
    checked_follows_a_click::<Everything>();
}

#[test]
fn a_checked_rule_follows_a_click_boundaries() {
    checked_follows_a_click::<Boundaries<16>>();
}

/// **What a flip re-cascades**, counted: the named node whose state
/// changed, and nothing else — not the button clicked, not the other
/// watched nodes.
#[test]
fn a_flip_re_cascades_only_the_node_whose_state_changed() {
    let mut h = whost::<Boundaries<16>>();
    let table = <WUi as Widget>::SUB_TABLE;
    let watched: Vec<u32> = h.driver.widgets.as_slice().iter().map(|w| w.node).collect();
    println!("watched {watched:?}");
    assert_eq!(watched.len(), 4, "setup: `#agree`, `#sec`, the wrapped toggle and `#pick` watched");
    wclick(&mut h, widx("flip"), None);
    // The press restyled nothing; the release's frame is the flip's.
    let r = h.driver.last_widget_restyled();
    println!("#flip clicked: {r:?}");
    assert_eq!(r, Restyled { roots: 1, nodes: 1 }, "`#flip` checked `#agree`: `#agree` alone");
    // A disclosure opens on the press, so the press's frame is the one.
    let sec = widx("sec");
    let st = h.states[sec];
    h.post(Event::down(st.pos.x + st.size.w / 2.0, st.pos.y + 8.0));
    assert!(h.pump(), "setup: the header press was not handled");
    assert!(h.app.ui.sec.is_open(), "setup: the header press did not open `#sec`");
    let r = h.driver.last_widget_restyled();
    let n = fulgurite::style::subtree_range(table, sec).len() as u32;
    println!("#sec opened: {r:?} ({n} nodes under it)");
    assert_eq!(r, Restyled { roots: 1, nodes: n }, "`#sec` opened: its subtree alone");
    h.pump();
    assert_eq!(h.driver.last_widget_restyled(), Restyled::default(), "an idle pump re-cascaded something");
}

/// **A toggle inside a wrapper answers at its own index** (protocol rule
/// 6): `Labelled` has a node of its own, and `#wrapped > checkbox:checked`
/// follows a click on the toggle it holds.
#[test]
fn a_toggle_inside_a_wrapper_reports_its_state() {
    let mut h = whost::<Boundaries<16>>();
    let inner = widx("wrapped") + 1;
    assert_eq!(<WUi as Widget>::SEEDS[inner].kind, "checkbox", "setup: the wrapped toggle is one below `#wrapped`");
    wclick(&mut h, inner, None);
    assert!(h.app.ui.wrapped.control.on, "setup: the click did not check the wrapped toggle");
    println!("wrapped toggle: bg {:?}", h.states[inner].bg);
    assert_eq!(h.states[inner].bg, CHECKED_BG, "`#wrapped > checkbox:checked` did not follow the wrapped toggle");
}

/// **A chooser is restyled as it opens and as a choice closes it, by the
/// end of each pump**. A press on a `PickList`'s field opens it before
/// layout (the field's focus gain), which the driver's check after
/// `update` sees. A choice closes it **in `layout`** (`Chooser::layout`
/// takes the picked row), which no mark records and which runs after that
/// check, so the driver asks again at the frame's end, marks what it
/// re-cascaded for the next frame, and asks for it.
fn a_chooser_is_restyled_as_it_opens_and_closes<I: Invalidation + Default>() {
    let mut h = whost::<I>();
    let strategy = h.strategy();
    let pick = widx("pick");
    let trigger = pick + 1;
    assert_eq!(<WUi as Widget>::SUB_TABLE[trigger].wid, "chooser-trigger", "setup: the trigger is one below `#pick`");
    let st = h.states[trigger];
    h.post(Event::down(st.pos.x + st.size.w / 2.0, st.pos.y + st.size.h / 2.0));
    h.pump();
    assert!(h.app.ui.pick.is_open(), "{strategy}: setup: the press did not open `#pick`");
    println!("{strategy}: the press's pump: {:?}, background {:?}", h.driver.last_widget_restyled(), h.styles[pick].background);
    assert_eq!(
        h.styles[pick].background, OPEN_BG,
        "{strategy}: `#pick:expanded` was not restyled by the end of the pump that opened it"
    );
    h.post(Event::up(st.pos.x + st.size.w / 2.0, st.pos.y + st.size.h / 2.0));
    h.pump();
    // **A choice closes it in layout** (`Chooser::layout` takes the picked
    // row and shuts the list), after the driver's first check: restyled by
    // the end of the same pump only because the driver asks again there.
    {
        let table = <WUi as Widget>::SUB_TABLE;
        let list = fulgurite::style::subtree_range(table, pick)
            .find(|&k| table[k].wid == "chooser-list")
            .expect("setup: the chooser's list");
        let l = h.states[list];
        let (x, y) = (l.pos.x + 40.0, l.pos.y + 6.0 + 30.0 + 15.0);
        h.post(Event::down(x, y));
        h.pump();
        h.post(Event::up(x, y));
        h.pump();
        assert!(!h.app.ui.pick.is_open(), "{strategy}: setup: the choice did not close `#pick`");
        assert_eq!(h.app.ui.pick.selected(), Some(1), "setup: the press did not choose the second row");
        println!("{strategy}: the choice's pump: background {:?}", h.styles[pick].background);
        assert_ne!(
            h.styles[pick].background, OPEN_BG,
            "{strategy}: `#pick:expanded` stayed after the list closed in layout, at the end of that pump"
        );
        // Reopen for what follows.
        let st = h.states[trigger];
        h.post(Event::down(st.pos.x + st.size.w / 2.0, st.pos.y + st.size.h / 2.0));
        h.pump();
        h.post(Event::up(st.pos.x + st.size.w / 2.0, st.pos.y + st.size.h / 2.0));
        h.pump();
        assert!(h.app.ui.pick.is_open(), "{strategy}: setup: the field's press did not reopen `#pick`");
    }
    println!("{strategy}: #pick open: background {:?}, stamped {:?}", h.styles[pick].background, h.states[pick].bg);
    assert_eq!(h.styles[pick].background, OPEN_BG, "{strategy}: `#pick:expanded` did not follow a list that opened in layout");
    assert_eq!(h.states[pick].bg, OPEN_BG, "{strategy}: `#pick:expanded` was cascaded and not laid out: the re-cascade was not marked");
}

#[test]
fn a_chooser_is_restyled_as_it_opens_and_closes_everything() {
    a_chooser_is_restyled_as_it_opens_and_closes::<Everything>();
}

#[test]
fn a_chooser_is_restyled_as_it_opens_and_closes_boundaries() {
    a_chooser_is_restyled_as_it_opens_and_closes::<Boundaries<16>>();
}

/// **A widget state no mark records is restyled, and laid out** — the
/// change a pass cannot see: a host writing the tree between frames, or a
/// widget changing itself in its own layout. Every shipped widget's own
/// state change comes with its subtree marked (a consumed event, a
/// binding), so only this can show that the driver asks *every* watched
/// node, not the marked ones, and marks what it re-cascades: without the
/// mark, `Boundaries` skips the pump as idle and `#sec` keeps its shut
/// colour.
fn an_unmarked_state_change_is_restyled_and_laid_out<I: Invalidation + Default>() {
    let mut h = whost::<I>();
    let strategy = h.strategy();
    let sec = widx("sec");
    let rest = h.states[sec].bg;
    assert_ne!(rest, OPEN_BG, "{strategy}: setup: `#sec` rests shut");
    assert!(h.app.ui.sec.set_open(true), "setup: the write opened `#sec`");
    h.pump();
    println!("{strategy}: #sec opened by a write: style {:?}, stamped {:?}, {:?}", h.styles[sec].background, h.states[sec].bg, h.driver.last_widget_restyled());
    assert_eq!(h.styles[sec].background, OPEN_BG, "{strategy}: `#sec:expanded` was not re-cascaded after an unmarked open");
    assert_eq!(h.states[sec].bg, OPEN_BG, "{strategy}: `#sec:expanded` was re-cascaded and not laid out: the re-cascade was not marked");
}

#[test]
fn an_unmarked_state_change_is_restyled_and_laid_out_everything() {
    an_unmarked_state_change_is_restyled_and_laid_out::<Everything>();
}

#[test]
fn an_unmarked_state_change_is_restyled_and_laid_out_boundaries() {
    an_unmarked_state_change_is_restyled_and_laid_out::<Boundaries<16>>();
}

/// **A slider dragged off its track keeps the press latch and the
/// capture, and the release ends both** — checked here because
/// `docs/lss-selectors-decision.md` §3.3 said the capture "outlives the
/// press shade on a slider dragged off its track", and T62.7a found the
/// two end together. So `:pressed` on a slider holds through the whole
/// drag; the two differ on a button, which latches the press and takes no
/// capture (`a_pressed_rule_follows_the_press_and_clears_on_release`).
#[test]
fn a_slider_dragged_off_its_track_keeps_the_press_until_the_release() {
    #[derive(StaticTree, Default)]
    #[widget(column, spacing = 8.0)]
    struct SUi {
        #[widget_id("s")]
        s: fulgurite_widgets::Slider<SApp>,
    }
    #[derive(DeriveApp, Default)]
    struct SApp {
        #[tree]
        ui: SUi,
    }
    let mut h: Host<SApp, Incremental, Boundaries<16>> = Host::new(SApp::default(), 400, 300);
    h.set_stylesheet(&[Rule::new(Selector::Id("s"), Patch::new().width(Length::Fixed(200.0)).height(Length::Fixed(24.0)))]);
    h.pump();
    let s = fulgurite::style::index_of_wid(<SUi as Widget>::SUB_TABLE, "s").unwrap() as u32;
    let st = h.states[s as usize];
    let (x, y) = (st.pos.x + st.size.w / 2.0, st.pos.y + st.size.h / 2.0);
    h.post(Event::down(x, y));
    h.pump();
    assert_eq!((h.input.pressed, h.input.capture), (Some(s), Some(s)), "setup: the press latched and captured the slider");
    // Far off the track, below it and past its end.
    h.post(Event::PointerMove { x: x + 300.0, y: y + 200.0 });
    h.pump();
    println!("off the track: hovered {:?}, pressed {:?}, capture {:?}", h.input.hovered, h.input.pressed, h.input.capture);
    let (px, py) = (x + 300.0, y + 200.0);
    assert!(
        px > st.pos.x + st.size.w || py > st.pos.y + st.size.h,
        "setup: ({px}, {py}) is off the slider's box {:?} at {:?}",
        st.size,
        st.pos
    );
    assert_eq!(h.input.pressed, Some(s), "the press latch dropped while the slider was dragged off its track");
    assert_eq!(h.input.capture, Some(s), "the capture dropped while the slider was dragged off its track");
    h.post(Event::up(x + 300.0, y + 200.0));
    h.pump();
    assert_eq!((h.input.pressed, h.input.capture), (None, None), "the release ended neither the latch nor the capture");
}
