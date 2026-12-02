//! **The panic screen is laid out in logical pixels** — M95/T95.1
//! (R-i-shell-2, `docs/plan-panic-recovery.md` §2.3).
//!
//! `failure_frame` writes straight into the host's display list, which
//! is in physical pixels (`Host::show`), and wrote its 22 px title, 15 px
//! body and 24 px margin there unscaled: on a 2× display the title read
//! 11 logical px and the message 7.5. Headless, on the `Local` a window
//! holds, through the frame a window runs: a tick that panics on a
//! non-zero `dt` raises the screen, and every text size and the first
//! line's position are read from the list, over the scale.

use fulgurite::display::Cmd;
use fulgurite::{App as DeriveApp, Color, StaticTree};
use fulgurite_shell::session::{Local, Recovering, Session};
use fulgurite_shell::Host;
use fulgurite_widgets::ops::Fixed;

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct Ui {
    a: Fixed,
}

#[derive(DeriveApp, Default)]
#[app(tick = boom)]
struct App {
    #[tree]
    ui: Ui,
}

fn boom(_a: &mut App, dt: f32) -> bool {
    if dt > 0.0 {
        panic!("a tick panicked on purpose (M95/T95.1)")
    }
    false
}

/// Every text command's (x, y, size), physical, of the screen at `scale`.
fn screen_at(scale: f32) -> Vec<(f32, f32, f32)> {
    let (w, h) = ((400.0 * scale) as u32, (300.0 * scale) as u32);
    let host: Host<App> = Host::new(App::default(), w, h);
    let mut s = Local::from_host(host, "p", Color(255, 255, 255, 255), Recovering);
    s.set_scale(scale);
    s.resize(w, h);
    s.frame(16.0, w, h);
    assert!(s.failed(), "setup: the tick did not panic at scale {scale}");
    s.host
        .list
        .cmds
        .iter()
        .filter_map(|c| match c {
            Cmd::Text { rect, size, .. } => Some((rect[0], rect[1], *size)),
            _ => None,
        })
        .collect()
}

#[test]
fn the_screen_keeps_its_logical_size_at_every_scale() {
    // The tick's own panic is quiet; the hook is back before any assert.
    let prev = std::panic::take_hook();
    std::panic::set_hook(Box::new(|_| {}));
    let screens: Vec<_> = [1.0f32, 1.25, 2.0].into_iter().map(|k| (k, screen_at(k))).collect();
    std::panic::set_hook(prev);
    let one = screens[0].1.clone();
    assert!(one.len() >= 4, "setup: the screen drew {} lines at scale 1", one.len());
    for (scale, at) in screens.into_iter().skip(1) {
        let (x, y, title) = at[0];
        println!(
            "scale {scale}: title {title} physical = {} logical (want {}); first line at ({x}, {y}) = ({}, {}) logical (want ({}, {}))",
            title / scale,
            one[0].2,
            x / scale,
            y / scale,
            one[0].0,
            one[0].1
        );
        println!("  lines: {} at {scale}, {} at 1", at.len(), one.len());
        assert!((title / scale - one[0].2).abs() < 1e-3, "the title is {} logical px at scale {scale}, {} at 1", title / scale, one[0].2);
        // The same lines, wrapped at the same logical width.
        assert_eq!(at.len(), one.len(), "the screen wrapped to a different number of lines at {scale}");
        for (i, (&(_, _, s), &(_, _, s1))) in at.iter().zip(&one).enumerate() {
            assert!((s / scale - s1).abs() < 1e-3, "line {i}'s text is {} logical px at scale {scale}, {s1} at 1", s / scale);
        }
        assert!((x / scale - one[0].0).abs() < 1e-3 && (y / scale - one[0].1).abs() < 1e-3, "the margin did not scale");
    }
}
