//! **A keystroke in a `TextArea` costs what its text costs, not its text
//! squared** — M45/T45.0 item 13, for R16-F7
//! (`docs/plan-text-correctness.md` §1.6).
//!
//! Two quadratics in `FontStack::shape_into`: `line_of` searched every
//! line for each glyph (glyphs × lines), and when substitution ran,
//! `remap` did a `position` and an `nth` over the character indices for
//! every glyph (glyphs × chars). Reshaping the whole document per edit is
//! real too, and linear.
//!
//! A timing, so a ratio of minima: seven keystroke-plus-layout timings at
//! each size, the minimum of each, and the ratio of the two. Ten times
//! the text is about 10 when linear and about 100 when quadratic; the
//! bound is 25. **Load-independent** (`docs/results-load-independence.md`):
//! each timing is the thread's own CPU time, which preemption does not
//! move, and the two sizes are timed alternately, keystroke by keystroke,
//! so a burst of load lands on both. It failed at a load of 42 when it
//! read the wall clock and timed one size after the other. **The
//! self-ratio** — the small size against a second host of itself — is
//! printed beside it, so what noise is left is visible next to the number
//! it could spoil.
//!
//! The substituted arm is at a tenth of the size: at 200 KB its
//! quadratic runs for minutes, and a gate that takes an hour to go red
//! is not run. The same ratio of ten.
#![cfg(feature = "fonts")]

use std::time::Duration;

use fulgurite::prelude::*;
use fulgurite::{Event, Key};
use fulgurite_shell::text::{FontMetrics, FontStack};
use fulgurite_shell::Host;
use fulgurite_widgets::TextArea;

#[path = "fonts/pinned.rs"]
mod pinned;
#[path = "support/patience.rs"]
mod patience;

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct Ui {
    #[widget_id("area")]
    area: TextArea,
}

#[derive(DeriveApp, Default)]
struct App {
    #[tree]
    ui: Ui,
}

/// `bytes` of wrapping prose, with `extra` every 97 characters when given.
fn text(bytes: usize, extra: Option<char>) -> String {
    let words = "lorem ipsum dolor sit amet consectetur adipiscing elit sed do eiusmod tempor ";
    let mut s = String::with_capacity(bytes + 8);
    let mut n = 0;
    while s.len() < bytes {
        for c in words.chars() {
            s.push(c);
            n += 1;
            if let (Some(e), 0) = (extra, n % 97) {
                s.push(e);
            }
        }
    }
    s
}

/// A host whose area holds `body`, focused, ready for keystrokes.
struct Area {
    h: Host<App>,
    m: FontMetrics,
    len: usize,
    best: Duration,
}

impl Area {
    fn new(font: &FontStack, body: &str) -> Self {
        let mut a = App::default();
        a.ui.area.set_str(body);
        let mut m = FontMetrics::new(font.clone());
        let mut h: Host<App> = Host::new(a, 480, 400);
        h.pump_with(&mut m);
        h.post(Event::Key { key: Key::Tab, down: true });
        h.pump_with(&mut m);
        assert_eq!(h.input.focus, Some(1), "setup: Tab did not focus the area");
        let len = h.app.ui.area.as_str().len();
        Area { h, m, len, best: Duration::MAX }
    }

    /// One keystroke and the frame it asks for, in CPU time; the least is
    /// kept.
    fn keystroke(&mut self) {
        self.h.post(Event::Text { ch: 'x' });
        let t = patience::cpu();
        self.h.pump_with(&mut self.m);
        self.best = self.best.min(patience::cpu() - t);
    }

    fn landed(&self, n: usize) {
        assert_eq!(self.h.app.ui.area.as_str().len(), self.len + n, "setup: the keystrokes did not land");
    }
}

/// Keystrokes per size; the least of each is compared.
const KEYSTROKES: usize = 7;

fn ratio(font: &FontStack, name: &str, small: usize, extra: Option<char>) -> f64 {
    let (a, b) = (text(small, extra), text(small * 10, extra));
    let (mut self_a, mut sa, mut sb) = (Area::new(font, &a), Area::new(font, &a), Area::new(font, &b));
    // Interleaved: a burst of load lands on every arm, not on one.
    for _ in 0..KEYSTROKES {
        self_a.keystroke();
        sa.keystroke();
        sb.keystroke();
    }
    for s in [&self_a, &sa, &sb] {
        s.landed(KEYSTROKES);
    }
    let (self_a, ta, tb) = (self_a.best.as_secs_f64(), sa.best.as_secs_f64(), sb.best.as_secs_f64());
    let r = tb / ta;
    println!(
        "{name}: keystroke CPU {}KB={:.2} ms {}KB={:.2} ms ratio={r:.1} (bound 25), self-ratio {:.2}; load {}",
        small / 1024,
        ta * 1e3,
        small * 10 / 1024,
        tb * 1e3,
        ta / self_a,
        patience::load()
    );
    r
}

#[test]
fn a_keystroke_scales_linearly_with_the_document() {
    let font = FontStack::from_bytes(pinned::bytes(), None).expect("the pinned face parses");
    // Substitution must actually run in the second arm, or it measures
    // the first arm twice: count the '?'s the painter lays out.
    let (q, _) = font.place_run("?", 16.0, 400.0, f32::INFINITY);
    let (sub, _) = font.place_run(&text(2048, Some('\u{4f60}')), 16.0, 400.0, f32::INFINITY);
    let substituted = sub.iter().filter(|p| p.key == q[0].key).count();
    println!("substituted arm: {substituted} glyphs substituted in 2 KB (bound > 0)");
    assert!(substituted > 0, "setup: nothing was substituted, so the second arm cannot reach remap");

    let plain = ratio(&font, "plain", 20 * 1024, None);
    let subst = ratio(&font, "substituted", 2 * 1024, Some('\u{4f60}'));
    assert!(plain < 25.0 && subst < 25.0, "keystroke cost grows faster than the text: plain {plain:.1}, substituted {subst:.1}");
}
