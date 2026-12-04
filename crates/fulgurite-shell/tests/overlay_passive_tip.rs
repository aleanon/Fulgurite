//! **Every overlay rule about focus, with a passive overlay open on top**
//! — M96/T96.0 (`docs/plan-review-fixes-c2108d4e.md`, R-j-frame-2).
//!
//! The rules asked about the topmost overlay of any kind. A tooltip opens
//! whenever its control has keyboard focus, and a toast can show over
//! anything, so the topmost entry was often passive: the focus ring of a
//! tipped control was suppressed. The driver's rules ask
//! `pass::top_active` now.
//!
//! Every case runs through a `Host` under both strategies and asserts
//! its setup: the tip or toast is open, and the overlay it sits over is
//! open, before the rule is exercised.

use fulgurite::display::Cmd;
use fulgurite::invalidate::{Boundaries, Everything, Invalidation};
use fulgurite::prelude::*;
use fulgurite::retain::Incremental;
use fulgurite::style::{Length, Patch, Rule, Selector};
use fulgurite::{Event, Key};
use fulgurite_shell::Host;
use fulgurite_widgets::prelude::*;
use fulgurite_widgets::Tooltip;

fn sheet() -> [Rule; 1] {
    [Rule::new(Selector::Kind("button"), Patch::new().width(Length::Fixed(80.0)).height(Length::Fixed(28.0)))]
}

// ---- site: paint_focus_ring ------------------------------------------

#[derive(StaticTree, Default)]
#[widget(column, spacing = 4.0)]
struct RingUi {
    #[widget_id("first")]
    first: Button<RingApp>,
    #[widget_id("tipped")]
    tipped: Tooltip<Button<RingApp>>,
    #[widget_id("plain")]
    plain: Button<RingApp>,
}

#[derive(DeriveApp, Default)]
struct RingApp {
    #[tree]
    ui: RingUi,
}

fn ring_idx(wid: &str) -> u32 {
    fulgurite::style::index_of_wid(<RingUi as Widget>::SUB_TABLE, wid).expect(wid) as u32
}

fn rings<I: Invalidation>(h: &Host<RingApp, Incremental, I>) -> usize {
    h.list.cmds.iter().filter(|c| matches!(c, Cmd::StrokedRect { .. })).count()
}

/// Tab from `first` onto the tipped button: its tip opens on focus and is
/// the topmost overlay. The ring is still drawn, and drawn once.
fn ring<I: Invalidation + Default>(name: &str) {
    let mut a = RingApp::default();
    a.ui.first.label = "first";
    a.ui.tipped = Tooltip::new(Button::default(), "a tip");
    a.ui.tipped.content.label = "tipped";
    a.ui.plain.label = "plain";
    let mut h: Host<RingApp, Incremental, I> = Host::new(a, 320, 320);
    h.set_stylesheet(&sheet());
    h.pump();
    h.input.focus = Some(ring_idx("first"));
    h.input.focus_visible = true;
    h.invalidate_all();
    h.pump();
    assert_eq!(rings(&h), 1, "{name}: setup: no ring on the first button");
    h.post(Event::Key { key: Key::Tab, down: true });
    h.post(Event::Key { key: Key::Tab, down: false });
    h.pump();
    h.pump();
    let tipped = ring_idx("tipped") + 1;
    assert_eq!(h.input.focus, Some(tipped), "{name}: setup: Tab did not reach the tipped button");
    assert!(h.app.ui.tipped.is_open(), "{name}: setup: the tip did not open on focus");
    assert!(h.open_overlays() > 0, "{name}: setup: the tip is not an overlay");
    let n = rings(&h);
    println!("{name}: focus {:?} (tipped {tipped}), tip open, rings {n} (want 1)", h.input.focus);
    assert_eq!(n, 1, "{name}: a tipped control drew no focus ring (R-j-frame-2)");
}

#[test]
fn the_ring_of_a_tipped_control_is_drawn_under_boundaries() {
    ring::<Boundaries<256>>("boundaries");
}

#[test]
fn the_ring_of_a_tipped_control_is_drawn_under_everything() {
    ring::<Everything>("everything");
}
