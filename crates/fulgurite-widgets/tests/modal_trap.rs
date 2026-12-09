//! **Tab stays inside an open modal, whatever overlay is on top of it** —
//! M100/T100.0 (`docs/plan-review-fixes-fc924cb5.md`, R-o-core-frame-1).
//!
//! M98/T98.1 made every walk that starts inside an open modal end at its
//! root, and `dispatch_at`'s own Tab walk was the one left outside it: it
//! walked the whole table. `overlaid` takes Tab itself only when the
//! topmost non-passive overlay is the modal, or a menu it closes; any
//! other topmost overlay fell through to that walk. Three ways reach it,
//! one fixture each, every one with a `Button` before and after the modal
//! whose handler counts in `behind` (the page behind the dialog):
//!
//! - **a window-anchored, non-passive popup** open in the modal (an "Undo"
//!   snackbar): it takes focus, it is the top overlay, and nothing outside
//!   it dismisses it, so it is neither branch;
//! - **a menu the application closed in the same pump** that Tab arrives
//!   in: it is still in the last paint's overlay list, so `overlay_dismiss`
//!   answers that it closed nothing;
//! - **focus cleared inside the modal** (its control disabled after it
//!   took focus, which the next event's dispatch clears), under the
//!   snackbar: Tab from no focus.
//!
//! Each runs under `Boundaries<256>` and `Everything`, asserts the setup
//! (the modal and its top overlay open, focus where the case puts it), and
//! after every Tab asserts focus inside the modal's span, then Enter runs
//! nothing behind it. The `Anchor::Below` snackbar is the control: a menu
//! that Tab closes, green before the fix as after.

use fulgurite::invalidate::{Boundaries, Everything, Invalidation};
use fulgurite::prelude::*;
use fulgurite::retain::Incremental;
use fulgurite::style::{Length, Patch, Rule, Selector};
use fulgurite::{Event, Key};
use fulgurite_shell::Host;
use fulgurite_widgets::popup::{Anchor, Popup};
use fulgurite_widgets::prelude::*;
use fulgurite_widgets::Modal;

#[derive(StaticTree, Default)]
#[widget(column, spacing = 4.0)]
struct Snack {
    #[widget_id("undo")]
    undo: Button<App>,
    #[widget_id("redo")]
    redo: Button<App>,
}

#[derive(StaticTree, Default)]
#[widget(column, spacing = 4.0)]
struct Panel {
    #[widget_id("ok")]
    ok: Button<App>,
    #[widget_id("snack")]
    snack: Popup<Snack>,
}

#[derive(StaticTree, Default)]
#[widget(column, spacing = 4.0)]
struct Ui {
    #[widget_id("first")]
    first: Button<App>,
    #[widget_id("modal")]
    modal: Modal<Panel>,
    #[widget_id("last")]
    last: Button<App>,
}

#[derive(DeriveApp, Default)]
struct App {
    #[tree]
    ui: Ui,
    behind: u32,
}

fn idx(w: &str) -> u32 {
    fulgurite::style::index_of_wid(<Ui as Widget>::SUB_TABLE, w).expect(w) as u32
}

fn span() -> core::ops::Range<usize> {
    fulgurite::style::subtree_range(<Ui as Widget>::SUB_TABLE, idx("modal") as usize)
}

fn inside(f: Option<u32>) -> bool {
    f.is_some_and(|f| span().contains(&(f as usize)))
}

fn sheet(disable_undo: bool) -> Vec<Rule> {
    let mut r =
        vec![Rule::new(Selector::Kind("button"), Patch::new().width(Length::Fixed(80.0)).height(Length::Fixed(28.0)))];
    if disable_undo {
        r.push(Rule::new(Selector::Id("undo"), Patch::new().disabled(true)));
    }
    r
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Case {
    /// The snackbar anchored to the window: neither of `overlaid`'s branches.
    Window,
    /// The snackbar anchored below its control, a menu Tab closes: the control.
    Below,
    /// The menu closed by the application before the Tab's pump.
    ClosedThisPump,
    /// Focus cleared inside the modal (`undo` disabled) under the window-anchored snackbar.
    Cleared,
}

fn host<I: Invalidation + Default>(case: Case) -> Host<App, Incremental, I> {
    let mut a = App::default();
    a.ui.first.label = "first";
    a.ui.last.label = "last";
    a.ui.first.on_click = Some(|s: &mut App, _: &fulgurite::event::EventCtx| s.behind += 1);
    a.ui.last.on_click = Some(|s: &mut App, _: &fulgurite::event::EventCtx| s.behind += 1);
    a.ui.modal.panel.ok.label = "ok";
    a.ui.modal.panel.snack = Popup::new(Snack::default());
    a.ui.modal.panel.snack.content.undo.label = "undo";
    a.ui.modal.panel.snack.content.redo.label = "redo";
    a.ui.modal.panel.snack.open = false;
    if matches!(case, Case::Window | Case::Cleared) {
        a.ui.modal.panel.snack.anchor = Anchor::WindowBottom;
    }
    let mut h: Host<App, Incremental, I> = Host::new(a, 400, 400);
    h.set_stylesheet(&sheet(false));
    h.pump();
    h.app.ui.modal.open();
    h.invalidate_all();
    for _ in 0..3 {
        h.pump();
    }
    h.app.ui.modal.panel.snack.open = true;
    h.invalidate_all();
    for _ in 0..3 {
        h.pump();
    }
    assert_eq!(h.open_overlays(), 2, "setup ({case:?}): the modal and the snackbar are open");
    assert_eq!(h.input.focus, Some(idx("undo")), "setup ({case:?}): the snackbar took focus");
    h
}

fn run<I: Invalidation + Default>(name: &str, case: Case) -> Vec<String> {
    let mut h = host::<I>(case);
    let mut bad = Vec::new();
    match case {
        Case::ClosedThisPump => {
            // Closed by the application, and Tab in the same pump: the
            // last paint's overlay list still holds the menu.
            h.app.ui.modal.panel.snack.open = false;
            h.invalidate_all();
        }
        Case::Cleared => {
            // Disabled after it took focus: the next event's dispatch
            // clears focus before it routes (`pass.rs`, "Disabled since it
            // was focused"), so the Tab walks from no focus.
            h.set_stylesheet(&sheet(true));
            h.invalidate_all();
            h.pump();
            let t = <Ui as Widget>::SUB_TABLE;
            assert!(fulgurite::pass::disabled_at(t, &h.states, idx("undo") as usize), "setup ({name}): `undo` is disabled");
            assert_eq!(h.input.focus, Some(idx("undo")), "setup ({name}): focus is still on the disabled `undo` until an event");
            assert_eq!(h.open_overlays(), 2, "setup ({name}): the snackbar is still open");
        }
        _ => {}
    }
    for k in 0..4 {
        let from = h.input.focus;
        let ran = h.app.behind;
        h.post(Event::Key { key: Key::Tab, down: true });
        h.pump();
        let at = h.input.focus;
        h.post(Event::Key { key: Key::Tab, down: false });
        for _ in 0..3 {
            h.pump();
        }
        let settled = h.input.focus;
        h.post(Event::Key { key: Key::Enter, down: true });
        h.post(Event::Key { key: Key::Enter, down: false });
        for _ in 0..2 {
            h.pump();
        }
        println!(
            "{name}: Tab {k} from {from:?}: at the key {at:?} (inside {}), settled {settled:?} (inside {}); behind the dialog ran {}, overlays {}",
            inside(at),
            inside(settled),
            h.app.behind,
            h.open_overlays()
        );
        if !inside(at) || !inside(settled) {
            bad.push(format!("{name}: Tab {k} from {from:?} put focus on {at:?}, settled {settled:?}, outside the modal's span {:?}", span()));
        }
        if h.app.behind != ran {
            bad.push(format!("{name}: Enter after Tab {k} ran a handler behind the dialog ({} so far)", h.app.behind));
        }
        if case == Case::ClosedThisPump {
            break;
        }
    }
    bad
}

fn all(case: Case) {
    let mut bad = run::<Boundaries<256>>(&format!("{case:?}/boundaries"), case);
    bad.extend(run::<Everything>(&format!("{case:?}/everything"), case));
    assert!(bad.is_empty(), "Tab left the modal:\n{}", bad.join("\n"));
}

#[test]
fn tab_under_a_window_anchored_popup_stays_in_the_modal() {
    all(Case::Window);
}

#[test]
fn tab_under_a_menu_it_closes_stays_in_the_modal() {
    all(Case::Below);
}

#[test]
fn tab_after_the_application_closed_the_menu_stays_in_the_modal() {
    all(Case::ClosedThisPump);
}

#[test]
fn tab_from_a_focus_cleared_inside_the_modal_stays_in_it() {
    all(Case::Cleared);
}
