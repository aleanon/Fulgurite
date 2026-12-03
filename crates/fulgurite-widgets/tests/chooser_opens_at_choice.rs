//! **A chooser opens on its current option** — M95/T95.9 (R-i-widgets-4).
//!
//! A `PickList` or `Combobox` opens two ways. A press on an already
//! focused field takes the press-count edge in `layout`, which put the
//! keyboard's row on the current option and scrolled the list to it. A
//! first click (which focuses the field) or Tab takes the `Focus`
//! arm, which set `open` and nothing else: a long list opened at scroll
//! 0 with no keyboard row, the ticked option off-screen, and a release
//! on the top row chose option 0. One gesture behaved two ways by focus
//! history.
//!
//! Driven through a `Host` under both strategies: 40 options with the
//! 36th chosen, in a 400x300 window. The other direction: a chooser on
//! its first option opens at the top.

use fulgurite::invalidate::{Boundaries, Everything, Invalidation};
use fulgurite::retain::Incremental;
use fulgurite::{App as DeriveApp, Event, Key, StaticTree, Widget};
use fulgurite_shell::Host;
use fulgurite_widgets::{Combobox, PickList};

const NAMES: [&str; 40] = [
    "o00", "o01", "o02", "o03", "o04", "o05", "o06", "o07", "o08", "o09", "o10", "o11", "o12", "o13", "o14", "o15", "o16", "o17",
    "o18", "o19", "o20", "o21", "o22", "o23", "o24", "o25", "o26", "o27", "o28", "o29", "o30", "o31", "o32", "o33", "o34", "o35",
    "o36", "o37", "o38", "o39",
];

#[derive(StaticTree, Default)]
#[widget(column, spacing = 8.0)]
struct Ui {
    #[widget_id("pick")]
    pick: PickList<40>,
    #[widget_id("combo")]
    combo: Combobox<40>,
}

#[derive(DeriveApp, Default)]
struct App {
    #[tree]
    ui: Ui,
}

fn part(owner: &str, wid: &str) -> usize {
    let t = <Ui as Widget>::SUB_TABLE;
    let o = fulgurite::style::index_of_wid(t, owner).unwrap();
    fulgurite::style::subtree_range(t, o).find(|&k| t[k].wid == wid).unwrap()
}

fn host<I: Invalidation>(chosen: Option<usize>) -> Host<App, Incremental, I> {
    let mut app = App::default();
    app.ui.pick = PickList::new(NAMES.iter().copied());
    app.ui.combo = Combobox::new(NAMES.iter().copied());
    if let Some(k) = chosen {
        app.ui.pick.select(k);
        app.ui.combo.select(k);
    }
    let mut h: Host<App, Incremental, I> = Host::new(app, 400, 300);
    h.pump();
    h
}

/// The keyboard row, and what a release on the top shown row chooses.
fn opened<I: Invalidation>(h: &mut Host<App, Incremental, I>, owner: &str) -> (Option<usize>, Option<usize>) {
    h.pump();
    let (pick, list) = (owner == "pick", part(owner, "chooser-list"));
    let (open, hl) = if pick {
        (h.app.ui.pick.is_open(), h.app.ui.pick.list.content.highlight())
    } else {
        (h.app.ui.combo.is_open(), h.app.ui.combo.list.content.highlight())
    };
    assert!(open, "setup: {owner}'s list did not open");
    let l = h.states[list];
    let (x, y) = (l.pos.x + 20.0, l.pos.y + 6.0 + 15.0);
    h.post(Event::PointerMove { x, y });
    h.post(Event::down(x, y));
    h.post(Event::up(x, y));
    h.pump();
    let chose = if pick { h.app.ui.pick.selected() } else { h.app.ui.combo.selected() };
    (hl, chose)
}

fn by_click<I: Invalidation>(name: &str, owner: &str) {
    let mut h = host::<I>(Some(35));
    let t = h.states[part(owner, "chooser-trigger")];
    let (x, y) = (t.pos.x + 20.0, t.pos.y + t.size.h / 2.0);
    h.post(Event::down(x, y));
    h.post(Event::up(x, y));
    h.pump();
    let (hl, chose) = opened(&mut h, owner);
    println!("{name}: {owner} opened by a first click: highlight {hl:?}, the top row chose {chose:?}");
    assert_eq!(hl, Some(35), "{name}: {owner} opened by a first click with its keyboard row on {hl:?}, not its choice");
    assert!(chose.is_some_and(|c| c > 0), "{name}: {owner} opened by a first click unscrolled: the top row chose {chose:?}");
}

fn by_tab<I: Invalidation>(name: &str, owner: &str) {
    let mut h = host::<I>(Some(35));
    let trig = part(owner, "chooser-trigger") as u32;
    for _ in 0..4 {
        if h.input.focus == Some(trig) {
            break;
        }
        h.post(Event::Key { key: Key::Tab, down: true });
        h.post(Event::Key { key: Key::Tab, down: false });
        h.pump();
    }
    assert_eq!(h.input.focus, Some(trig), "setup: Tab did not reach {owner}'s field");
    let (hl, chose) = opened(&mut h, owner);
    println!("{name}: {owner} opened by Tab: highlight {hl:?}, the top row chose {chose:?}");
    assert_eq!(hl, Some(35), "{name}: {owner} opened by Tab with its keyboard row on {hl:?}, not its choice");
    assert!(chose.is_some_and(|c| c > 0), "{name}: {owner} opened by Tab unscrolled: the top row chose {chose:?}");
}

#[test]
fn a_pick_list_opened_by_a_first_click_shows_its_choice() {
    by_click::<Boundaries<256>>("boundaries", "pick");
    by_click::<Everything>("everything", "pick");
}

#[test]
fn a_pick_list_opened_by_tab_shows_its_choice() {
    by_tab::<Boundaries<256>>("boundaries", "pick");
    by_tab::<Everything>("everything", "pick");
}

#[test]
fn a_combobox_opened_by_a_first_click_shows_its_choice() {
    by_click::<Boundaries<256>>("boundaries", "combo");
    by_click::<Everything>("everything", "combo");
}

#[test]
fn a_combobox_opened_by_tab_shows_its_choice() {
    by_tab::<Boundaries<256>>("boundaries", "combo");
    by_tab::<Everything>("everything", "combo");
}

/// The other direction: a chooser on its first option (what a new one
/// with options always has) opens at the top, its keyboard row there.
#[test]
fn a_chooser_on_its_first_option_opens_at_the_top() {
    let mut h = host::<Boundaries<256>>(Some(0));
    let t = h.states[part("pick", "chooser-trigger")];
    let (x, y) = (t.pos.x + 20.0, t.pos.y + t.size.h / 2.0);
    h.post(Event::down(x, y));
    h.post(Event::up(x, y));
    h.pump();
    let (hl, chose) = opened(&mut h, "pick");
    println!("first option: highlight {hl:?}, the top row chose {chose:?}");
    assert_eq!(hl, Some(0), "a chooser on its first option opened with its keyboard row on {hl:?}");
    assert_eq!(chose, Some(0), "a chooser on its first option did not open at the top");
}
