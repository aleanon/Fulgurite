//! **The window's size reaches the application** — M104/T104.11 (#16).
//!
//! `Host::viewport` (the logical size, the scale, the scheme) fed the
//! `@media` queries and nothing else, so an application that wanted to
//! decide from the space it has — a menu that starts a new column only
//! when the next section would run past the bottom — had to guess a fixed
//! budget. `Program::on_resize` tells the state the viewport at the start
//! of the first pump after it changes, once per change, so a sheet, a
//! page or a zoom keyed on what it writes follows in that pump.
//!
//! Every quantity is printed beside what it is compared with. The
//! injections, recorded in the commit: no call at the start of the pump;
//! a call every pump whatever changed; `Host::reasked` without forgetting
//! what was told.

use fulgurite::style::{Length, Patch, Rule, Selector, Viewport};
use fulgurite::{App as DeriveApp, StaticTree, Widget};
use fulgurite_shell::program::{application, DefaultInval, DefaultRetain, KeyOutcome, Program};
use fulgurite_widgets::ops::Label;

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct Ui {
    #[widget_id("head")]
    head: Label,
}

#[derive(DeriveApp, Default)]
struct App {
    #[tree]
    ui: Ui,
    /// Every viewport the hook was told, in order.
    told: Vec<(f32, f32, f32)>,
    /// What the hook decided from the size: the sheet keys on it.
    wide: bool,
    /// The zoom `scale_factor` reads.
    zoom: f32,
    /// When set, the hook zooms to 2 in a window wider than 250 logical px.
    zoom_when_wide: bool,
}

fn told(s: &mut App, v: Viewport) -> KeyOutcome {
    s.told.push((v.width, v.height, v.scale));
    s.wide = v.width >= 400.0;
    if s.zoom_when_wide && v.width > 250.0 {
        s.zoom = 2.0;
    }
    KeyOutcome::Handled
}

/// The head's width follows `wide`, so the frame shows what the hook
/// decided.
fn sheet(wide: bool) -> Vec<Rule> {
    let w = if wide { 300.0 } else { 100.0 };
    vec![Rule::new(Selector::Id("head"), Patch::new().width(Length::Fixed(w)))]
}

fn boot() -> App {
    App { zoom: 1.0, ..App::default() }
}

fn boot_zooming() -> App {
    App { zoom: 1.0, zoom_when_wide: true, ..App::default() }
}

fn program(boot: fn() -> App) -> Program<App> {
    application(boot).size(300, 200).style_by(|a: &App| a.wide, sheet).scale_factor(|a: &App| a.zoom).on_resize(told)
}

fn head_w(h: &fulgurite_shell::Host<App>) -> f32 {
    h.states[fulgurite::style::index_of_wid(<Ui as Widget>::SUB_TABLE, "head").unwrap()].size.w
}

/// A resize is told to the state at the start of the next pump, and the
/// sheet keyed on what the hook wrote is in force on that pump's frame.
/// Told once: a pump with nothing changed tells nothing.
///
/// *Injections:* no `tell_view` at the start of the pump — red at the
/// first assertion (nothing told); `tell_view` without its comparison
/// — red at the last (told every pump).
#[test]
fn a_resize_is_told_once_and_its_frame_follows() {
    let mut h = program(boot).host::<DefaultRetain, DefaultInval>();
    h.pump();
    println!("first pump: told {:?}, head {} px", h.app.told, head_w(&h));
    assert_eq!(h.app.told, vec![(300.0, 200.0, 1.0)], "the first frame's viewport was not told");
    assert_eq!(head_w(&h), 100.0, "setup: a 300 px window is not narrow");

    h.resize(500, 200);
    h.pump();
    println!("after a resize to 500: told {:?}, head {} px (want 300 on this pump)", h.app.told, head_w(&h));
    assert_eq!(h.app.told.last(), Some(&(500.0, 200.0, 1.0)), "the new size was not told");
    assert_eq!(head_w(&h), 300.0, "the sheet keyed on what the hook wrote did not follow in the same pump");

    let n = h.app.told.len();
    h.pump();
    h.pump();
    println!("two more pumps with nothing changed: told {} times (want {n})", h.app.told.len());
    assert_eq!(h.app.told.len(), n, "the hook was told a viewport that had not changed");
}

/// The window keeps its size under a zoom (T104.9), so a zoom changes the
/// logical size, and the hook is told it — the monitor's scale too.
#[test]
fn a_zoom_and_a_monitor_change_are_told_as_the_logical_size_they_give() {
    let mut h = program(boot).host::<DefaultRetain, DefaultInval>();
    h.pump();
    h.app.zoom = 2.0;
    h.pump();
    println!("zoom 2 in a 300 x 200 window: told {:?}", h.app.told);
    assert_eq!(h.app.told.last(), Some(&(150.0, 100.0, 2.0)), "a zoom's logical size was not told");
    h.set_scale(1.5);
    h.pump();
    println!("monitor 1.5 under zoom 2: told {:?}", h.app.told);
    assert_eq!(h.app.told.last(), Some(&(100.0, 200.0 / 3.0, 3.0)), "a monitor change was not told");
}

/// **A hook that zooms from the size does not loop.** Told 300 px wide,
/// it zooms to 2; the pump lays out again at the new scale and tells it
/// the 150 px that gives, in the same pump; and nothing more after that.
///
/// *Injection:* a call every pump — red (told on every later pump).
#[test]
fn a_hook_that_zooms_from_the_size_is_told_once_per_change_and_settles() {
    let mut h = program(boot_zooming).host::<DefaultRetain, DefaultInval>();
    h.pump();
    println!("one pump: told {:?}, scale {}", h.app.told, h.scale());
    assert_eq!(h.scale(), 2.0, "setup: the hook's zoom was not applied");
    assert_eq!(h.app.told, vec![(300.0, 200.0, 1.0), (150.0, 100.0, 2.0)], "the zoomed size was not told in the same pump");
    for _ in 0..3 {
        h.pump();
    }
    println!("three more pumps: told {} times (want 2)", h.app.told.len());
    assert_eq!(h.app.told.len(), 2, "a settled size was told again");
}

/// An adopted application has not been told the window's size: its state
/// is told at the next pump, though the viewport did not change.
///
/// *Injection:* `Host::reasked` without forgetting `told_view` — red.
#[test]
fn an_adopted_application_is_told_the_size_it_runs_in() {
    let mut h = program(boot).host::<DefaultRetain, DefaultInval>();
    h.pump();
    h.adopt(boot());
    h.pump();
    println!("the adopted state was told {:?}", h.app.told);
    assert_eq!(h.app.told, vec![(300.0, 200.0, 1.0)], "the adopted state was not told the window's size");
}
