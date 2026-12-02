//! **An agent's audit with no face lays out at the session's scale** —
//! M95/T95.3 (R-i-shell-1).
//!
//! The audit re-runs `layout` on live leaves to restore what its probe
//! disturbed, so it must lay them out as the frame did (M57/A3). With a
//! face, `Local::agent_frame_done` handed it the frame's measurer and
//! scale; with none (the block stand-in: `default-features = false`, or
//! no face resolved) it called `Agent::frame_done`, which lays out at
//! scale 1. A `Divider` caches its snap from the scale (`trim.rs`), so
//! under `Boundaries` a later frame that does not lay the divider out
//! painted it snapped for scale 1.
//!
//! The tree is the review's probe: the divider sits in a clean subtree
//! (a column beside the node the second frame marks), so nothing but
//! the audit re-lays it out. The divider's inked device rows are read
//! with the audit and without it; they must agree.

use fulgurite::style::{Length, Patch, Rule, Selector};
use fulgurite::{App as DeriveApp, Color, StaticTree};
use fulgurite_shell::session::{Crashing, Local, Session};
use fulgurite_shell::software::Canvas;
use fulgurite_shell::Host;
use fulgurite_widgets::ops::Fixed;
use fulgurite_widgets::Divider;

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct Left {
    gap: Fixed,
    #[widget_id("rule")]
    rule: Divider,
}

#[derive(StaticTree, Default)]
#[widget(row, spacing = 0.0)]
struct Ui {
    left: Left,
    #[widget_id("other")]
    other: Fixed,
}

#[derive(DeriveApp, Default)]
struct App {
    #[tree]
    ui: Ui,
}

const INK: Color = Color(0, 0, 0, 255);

/// The divider's inked rows, read down one column at x = 20 logical.
fn rows(host: &Host<App>, w: u32, h: u32, scale: f32) -> Vec<u32> {
    let mut c = Canvas::new(w, h);
    c.clear(Color(255, 255, 255, 255));
    host.render(&mut c);
    let x = (20.0 * scale) as u32;
    (0..h).filter(|&y| c.pixels[((y * w + x) * 4) as usize] < 250).collect()
}

fn run(audit: bool, scale: f32) -> Vec<u32> {
    let mut app = App::default();
    app.ui.left.gap = Fixed { w: 10.0, h: 10.4 };
    app.ui.other = Fixed { w: 10.0, h: 5.0 };
    let (w, h) = ((60.0 * scale) as u32, (40.0 * scale) as u32);
    let mut host: Host<App> = Host::new(app, w, h);
    host.set_stylesheet(&[Rule::new(
        Selector::Id("rule"),
        Patch::new().width(Length::Fixed(40.0)).height(Length::Fixed(1.0)).background(INK),
    )]);
    // `from_host` starts with no face and nothing here calls
    // `set_fonts`, so `agent_frame_done` takes the path the finding
    // names whatever features the workspace unifies on.
    let mut s = Local::from_host(host, "audit-scale", Color(255, 255, 255, 255), Crashing);
    s.set_scale(scale);
    s.resize(w, h);
    s.frame(16.0, w, h);
    if audit {
        s.agent_frame_done(Default::default());
    }
    // A later frame that lays out something else and not the divider.
    assert!(s.host.invalidate("other"), "setup: #other was not found");
    s.frame(16.0, w, h);
    let marks = s.host.last_marks();
    assert!(!marks.all, "setup: the second frame marked everything, so it re-laid the divider: {marks:?}");
    rows(&s.host, w, h, scale)
}

#[test]
fn the_audit_leaves_a_divider_as_the_frame_laid_it_out() {
    for scale in [1.25f32, 1.5, 2.0] {
        let (without, with) = (run(false, scale), run(true, scale));
        println!("scale {scale}: rows without the audit {without:?}, after it {with:?}");
        assert!(!without.is_empty(), "setup: the divider inked nothing at scale {scale}");
        assert_eq!(with, without, "the audit re-laid the divider at the wrong scale ({scale})");
    }
}
