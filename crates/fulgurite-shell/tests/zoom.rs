//! **An application's zoom** — M104/T104.9 (GitHub #13,
//! `docs/plan-issues-m104.md`).
//!
//! A window's scale came from the monitor alone (and a test hook), and a
//! `ScaleFactorChanged` set it again, so an application could not offer
//! a zoom or correct a display that reports the wrong factor.
//! [`Program::scale_factor`] makes the zoom a function of the state: the
//! host lays out at the monitor's scale times it, a monitor change keeps
//! it, and the frame a change lands in is drawn at it. The window keeps
//! its size (the owner's ruling, 2026-12-21), so the content reflows: the
//! logical viewport is the surface over the product.

use std::sync::{Arc, Mutex};

use fulgurite::cx::BlockMetrics;
use fulgurite::style::{Edges, Length, Patch, Rule, Selector, TextLook};
use fulgurite::text::{GlyphKey, Placement, TextPaint};
use fulgurite::{App as DeriveApp, Cmd, Size, StaticTree, TextMeasure};
use fulgurite_shell::fonts::{Fonts, Shaping};
use fulgurite_shell::program::{application, DefaultInval, DefaultRetain, Program};
use fulgurite_shell::session::{Crashing, Local, Session};
use fulgurite_widgets::ops::{Button, Label};

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct Ui {
    #[widget_id("head")]
    head: Label,
    #[widget_id("go")]
    go: Button<App>,
}

#[derive(DeriveApp, Default)]
struct App {
    #[tree]
    ui: Ui,
    zoom: f32,
}

const W: u32 = 300;
const H: u32 = 200;

fn sheet(_: &App) -> Vec<Rule> {
    vec![Rule::new(Selector::Id("go"), Patch::new().width(Length::Fixed(44.0)).padding(Edges::all(0.0)))]
}

fn boot_at(zoom: f32) -> App {
    let mut a = App { zoom, ..App::default() };
    a.ui.head.set("head");
    a.ui.go.label = "go";
    a
}

fn program(boot: fn() -> App) -> Program<App> {
    application(boot).size(W, H).style(sheet).scale_factor(|a: &App| a.zoom)
}

/// The physical width of the painted rect that is 44 logical px wide at
/// `scale` — the button's, in the display list the last pump drew.
fn button_px(list: &fulgurite::DisplayList, scale: f32) -> f32 {
    let want = 44.0 * scale;
    list.cmds
        .iter()
        .filter_map(|c| match c {
            Cmd::RoundedRect { rect, .. } | Cmd::Rect { rect, .. } => Some(rect[2]),
            _ => None,
        })
        .min_by(|a, b| (a - want).abs().total_cmp(&(b - want).abs()))
        .expect("something was painted")
}

/// **The frame a zoom lands in is drawn at it, and the window keeps its
/// size.** One pump after the state asks for 2: the scale is 2, the
/// button is 88 physical px in that pump's list and still 44 logical,
/// and the root is the 300 px surface over 2.
///
/// *Injection:* `Host::pump_with` without its second pump — the list
/// still holds the 44 px button drawn at 1.
#[test]
fn a_zoom_the_state_asks_for_is_drawn_on_its_own_frame() {
    let mut h = program(|| boot_at(1.0)).host::<DefaultRetain, DefaultInval>();
    h.set_scale(1.0);
    h.pump();
    assert_eq!(h.scale(), 1.0);
    let at_one = button_px(&h.list, 1.0);
    println!("zoom 1: button {at_one} px (want 44)");
    assert_eq!(at_one, 44.0, "setup: the button is not 44 px at zoom 1");

    h.app.zoom = 2.0;
    h.pump();
    let at_two = button_px(&h.list, 2.0);
    println!("zoom 2, one pump: scale {}, button {at_two} px (want 88), root {} logical px (want 150)", h.scale(), h.states[0].size.w);
    assert_eq!(h.scale(), 2.0, "the host did not take the zoom the state asks for");
    assert_eq!(at_two, 88.0, "the frame the zoom landed in was drawn at the old scale");
    assert_eq!(h.states[2].size.w, 44.0, "the button is not 44 logical px under the zoom");
    assert_eq!(h.states[0].size.w, W as f32 / 2.0, "the content did not reflow into the window's own size");
}

/// **A monitor change keeps the zoom.** The window says the display is
/// 1.5 (`ScaleFactorChanged`): the host lays out at 1.5 × 2.
///
/// *Injection:* `Host::set_scale_deferred` sets the scale to the
/// monitor's alone, as before T104.9 — red at 1.5.
#[test]
fn a_monitor_change_keeps_the_zoom() {
    let mut h = program(|| boot_at(2.0)).host::<DefaultRetain, DefaultInval>();
    h.set_scale(1.5);
    h.pump();
    println!("monitor 1.5, zoom 2: scale {} (want 3), monitor {}, zoom {}", h.scale(), h.monitor_scale(), h.zoom());
    assert_eq!(h.monitor_scale(), 1.5);
    assert_eq!(h.zoom(), 2.0);
    assert_eq!(h.scale(), 3.0, "a monitor change replaced the application's zoom");
    assert_eq!(button_px(&h.list, 3.0), 132.0, "the frame was not drawn at monitor × zoom");
}

/// **A boot state's zoom is in force on the first frame**, before any
/// pump: a persisted text size is not drawn once at 1.
///
/// *Injection:* `Program::host_unspawned` without `set_zoom_key` — red
/// at 1.
#[test]
fn a_zoom_the_boot_state_names_is_in_force_before_the_first_pump() {
    let h = program(|| boot_at(1.25)).host::<DefaultRetain, DefaultInval>();
    println!("boot zoom 1.25: scale {} before any pump", h.scale());
    assert_eq!(h.scale(), 1.25, "the boot state's zoom was not applied when the host was built");
}

/// **A zoom the application's state names after an adopt is applied**,
/// as the palette's and the sheet's keys are.
///
/// *Injection:* `Host::reasked` without `rezoom` — red at 1.
#[test]
fn an_adopted_application_brings_its_zoom() {
    let mut h = program(|| boot_at(1.0)).host::<DefaultRetain, DefaultInval>();
    h.pump();
    h.adopt(boot_at(3.0));
    println!("adopted zoom 3: scale {}", h.scale());
    assert_eq!(h.scale(), 3.0, "the adopted application's zoom was not asked");
}

/// **The owner's bounds** (2026-12-21): 0.25–8, and a value that is not
/// finite or not above zero is 1. Both directions: an in-range zoom is
/// taken as it is.
#[test]
fn a_zoom_is_clamped_and_a_nonsense_one_is_one() {
    let cases: [(f32, f32); 7] = [(1.15, 1.15), (100.0, 8.0), (0.1, 0.25), (0.0, 1.0), (-2.0, 1.0), (f32::NAN, 1.0), (f32::INFINITY, 1.0)];
    for (asked, want) in cases {
        let mut h = program(|| boot_at(1.0)).host::<DefaultRetain, DefaultInval>();
        h.app.zoom = asked;
        h.pump();
        println!("asked {asked}: zoom {} (want {want})", h.zoom());
        assert_eq!(h.zoom(), want, "zoom {asked}");
        assert_eq!(h.scale(), want, "scale for zoom {asked}");
    }
}

/// A [`Fonts`] that records the scale every measurer is asked for, and
/// measures with the block stand-in.
struct Recording(Arc<Mutex<Vec<f32>>>);

struct NoPaint;

impl TextPaint for NoPaint {
    fn place(&mut self, _: &str, _: f32, _: f32, _: u8, _: TextLook, _: f32) -> (&[Placement], Size) {
        (&[], Size { w: 0.0, h: 0.0 })
    }
    fn coverage(&self, _: GlyphKey, _: &mut dyn FnMut(u32, u32, &[u8])) {}
    fn generation(&self) -> u32 {
        0x200A
    }
}

impl Fonts for Recording {
    fn measurer(&self, scale: f32) -> Box<dyn TextMeasure> {
        self.0.lock().unwrap().push(scale);
        Box::new(BlockMetrics)
    }
    fn shaping(&self) -> Shaping {
        Shaping::Basic
    }
    fn describe(&self) -> String {
        "recording".to_owned()
    }
    fn painter(&self) -> Box<dyn TextPaint + Send + Sync> {
        Box::new(NoPaint)
    }
}

/// **A session re-measures at the zoom, on the zoom's frame.** Its
/// measurer is for one scale ([`Fonts::measurer`]), so the frame a zoom
/// lands in must be laid out again with a measurer for the new scale —
/// asked for at 2, in that frame.
///
/// *Injection:* `pump_zoomed` without `remeasure` — the last measurer
/// asked for is still 1.
#[test]
fn a_session_measures_a_zoomed_frame_at_its_scale() {
    let asked = Arc::new(Mutex::new(Vec::new()));
    let mut s = Local::from_program(program(|| boot_at(1.0)), Crashing);
    s.set_scale(1.0);
    s.set_fonts(Some(Arc::new(Recording(asked.clone()))));
    s.frame(0.0, W, H);
    let before = asked.lock().unwrap().clone();
    assert_eq!(before.last(), Some(&1.0), "setup: the session never asked for a measurer at 1: {before:?}");

    s.host.app.zoom = 2.0;
    s.frame(0.0, W, H);
    let after = asked.lock().unwrap().clone();
    println!("measurers asked for: {after:?} (want the last at 2); scale {}", s.host.scale());
    assert_eq!(s.host.scale(), 2.0, "setup: the session's host did not take the zoom");
    assert_eq!(after.last(), Some(&2.0), "the zoomed frame was measured by a measurer for the old scale");
    assert_eq!(button_px(&s.host.list, 2.0), 88.0, "the session's zoomed frame was not drawn at 2");
}
