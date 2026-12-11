//! **A disabled menu entry never reaches `on_menu`, from any path** —
//! M100/T100.7 (`docs/plan-review-fixes-fc924cb5.md`, R-o-platform-1).
//!
//! The tray only *drew* its mask: `ksni` calls an entry's activation for
//! any "clicked" id the session bus sends, enabled or not, and the window
//! posted `Event::Menu` for it, which reached the program's hook with no
//! check. Now the event carries the menu it came from
//! (`Event::Menu { id, from }`), and the host's one way to the hook maps
//! the id to its position in that menu and asks that menu's mask.
//!
//! Two menus may hold one id, masked differently: posted from each, the
//! id is judged by its own menu's mask, never the other's. An id its menu
//! does not hold, or from a menu the program never declared, runs
//! nothing. Each case prints what ran beside what it wants, under both
//! strategies.

use fulgurite::invalidate::{Boundaries, Everything, Invalidation};
use fulgurite::menu::{MenuEntry, MenuMask, MenuSection, MenuSource};
use fulgurite::prelude::*;
use fulgurite::Event;
use fulgurite_shell::program::{application, KeyOutcome, Program};
use fulgurite_shell::tray::TraySpec;
use fulgurite_shell::Host;
use fulgurite_widgets::prelude::*;

const W: u32 = 240;
const H: u32 = 120;

/// The tray: Open (entry 0, id 1, disabled), Quit (entry 1, id 2), Both
/// (entry 2, id 5, enabled here).
const TRAY: [MenuEntry; 3] = [MenuEntry::new("Open", 1), MenuEntry::new("Quit", 2), MenuEntry::new("Both", 5)];
/// The application's menu: Zoom (entry 0, id 9), Both (entry 1, id 5,
/// disabled here).
const VIEW: [MenuEntry; 2] = [MenuEntry::new("Zoom", 9), MenuEntry::new("Both", 5)];
const SECTIONS: [MenuSection; 1] = [MenuSection { title: "View", entries: &VIEW }];

#[derive(StaticTree, Default)]
#[widget(column)]
struct Ui {
    #[widget_id("label")]
    label: Label,
}

#[derive(Default)]
struct Ran {
    /// Every id `on_menu` was handed, in order.
    ids: Vec<u32>,
}

#[derive(DeriveApp, Default)]
struct Fx {
    #[tree]
    ui: Ui,
    #[state]
    ran: Ran,
}

fn boot() -> Fx {
    let mut f = Fx::default();
    f.ui.label.text.set("menus");
    f
}

fn on_menu(r: &mut Ran, id: u32) -> KeyOutcome {
    r.ids.push(id);
    KeyOutcome::Handled
}

fn tray_enabled(_: &Ran) -> MenuMask {
    MenuMask::ALL.with(0, false)
}

fn app_enabled(_: &Ran) -> MenuMask {
    MenuMask::ALL.with(1, false)
}

const ICON: [u8; 16] = [0x20; 16];

fn program() -> Program<Fx> {
    application(boot)
        .size(W, H)
        .on_menu(on_menu)
        .menu(&SECTIONS, app_enabled)
        .tray(TraySpec { icon: (2, 2, &ICON), tooltip: "menu-source", menu: &TRAY, enabled: tray_enabled })
}

/// What posting `id` from `from` ran: `(handled, ids heard)`.
fn post<I: Invalidation>(h: &mut Host<Fx, fulgurite::retain::Incremental, I>, id: u32, from: MenuSource) -> (bool, Vec<u32>) {
    h.app.ran.ids.clear();
    h.post(Event::Menu { id, from });
    let handled = h.pump();
    (handled, h.app.ran.ids.clone())
}

fn sources<I: Invalidation>(strategy: &str) {
    let mut h: Host<Fx, fulgurite::retain::Incremental, I> = program().host();
    h.pump();
    // (id, from, want ran): the disabled tray entry, an enabled one (the
    // accepting direction), the shared id from each menu, an id the tray
    // does not hold, an enabled application entry.
    let cases = [
        (1, MenuSource::Tray, false),
        (2, MenuSource::Tray, true),
        (5, MenuSource::Tray, true),
        (5, MenuSource::App, false),
        (9, MenuSource::Tray, false),
        (9, MenuSource::App, true),
    ];
    let mut bad = Vec::new();
    for (id, from, want) in cases {
        let (handled, ids) = post(&mut h, id, from);
        let ran = ids == vec![id];
        println!("[{strategy}] Event::Menu {{ id: {id}, from: {from:?} }}: handled {handled}, on_menu {ids:?} (want ran {want})");
        if ran != want || handled != want || (!want && !ids.is_empty()) {
            bad.push(format!("id {id} from {from:?}: on_menu {ids:?}, handled {handled}, want ran {want}"));
        }
    }
    assert!(bad.is_empty(), "[{strategy}] a menu activation was judged by the wrong mask:\n{}", bad.join("\n"));
}

/// **Each activation is judged by its own menu's mask**: a disabled tray
/// entry runs nothing, an enabled one runs once, and one id held by both
/// menus answers each menu's mask.
#[test]
fn a_menu_activation_is_judged_by_its_own_menus_mask() {
    sources::<Everything>("Everything");
    sources::<Boundaries<256>>("Boundaries");
}

/// **A menu the program never declared runs nothing**: with a hook and
/// no tray, a tray activation is refused; the same program's application
/// menu still runs.
#[test]
fn an_activation_from_an_undeclared_menu_runs_nothing() {
    let mut h: Host<Fx, fulgurite::retain::Incremental, Everything> =
        application(boot).size(W, H).on_menu(on_menu).menu(&SECTIONS, app_enabled).host();
    h.pump();
    let (handled, ids) = post(&mut h, 2, MenuSource::Tray);
    println!("no tray: Event::Menu {{ id: 2, from: Tray }}: handled {handled}, on_menu {ids:?} (want [])");
    assert!(!handled && ids.is_empty(), "an activation from an undeclared tray ran on_menu");
    let (handled, ids) = post(&mut h, 9, MenuSource::App);
    println!("no tray: Event::Menu {{ id: 9, from: App }}: handled {handled}, on_menu {ids:?} (want [9])");
    assert!(handled && ids == vec![9], "setup: the application menu's enabled entry did not run");
}
