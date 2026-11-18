//! M40/T40.0, R1-F7: the display scale reaches the text memo through a
//! `Host`, not only through a hand-built `LayoutCx`.
//!
//! `crates/fulgurite/tests/measure_scale.rs` proves the memo keys on
//! the scale *if it is given one*. What gives it one in an application is
//! a single line in `Host::pump_with` — `.with_scale(self.scale)` — and
//! deleting that line left every test binary green (69 binaries, 345
//! tests, in the re-triage), because `BlockMetrics` is linear in the
//! scale and no host test could tell whether the scale arrived.
//!
//! So this drives the ordering that reaches it — winit's
//! `ScaleFactorChanged`, which delivers a new scale *and* a new physical
//! size, holding the logical size constant: the ordinary drag from a 1×
//! monitor to a 2× one — through a real `Host`, with the non-linear
//! measurer, and compares the label's box with a fresh host's at 2×.

use fulgurite::{App as DeriveApp, StaticTree};
use fulgurite_shell::Host;
use fulgurite_widgets::ops::Label;

#[path = "../../fulgurite/tests/support/hinted.rs"]
mod hinted;
use hinted::Hinted;

/// Logical size; physical is this times the scale.
const LW: u32 = 300;
const LH: u32 = 100;

#[derive(StaticTree, Default)]
#[widget(row, spacing = 0.0)]
struct Ui {
    #[widget_id("label")]
    label: Label<String>,
}

#[derive(DeriveApp, Default)]
struct Page {
    #[tree]
    ui: Ui,
}

fn index() -> usize {
    let table = <Ui as fulgurite::Widget>::SUB_TABLE;
    fulgurite::style::index_of_wid(table, "label").expect("id exists")
}

/// A host at `scale`, pumped once with a measurer at the same scale —
/// the two move together in the shell, from one `ScaleFactorChanged`.
fn fresh(scale: f32) -> Host<Page> {
    let mut app = Page::default();
    app.ui.label.set("POSITIVE".to_owned());
    let k = scale as u32;
    let mut h = Host::new(app, LW * k, LH * k);
    h.set_scale(scale);
    h.set_stylesheet(&[]);
    h.pump_with(&mut Hinted::at(scale));
    h
}

fn width(h: &Host<Page>) -> f32 {
    h.states[index()].size.w
}

#[test]
fn a_host_dragged_to_a_2x_display_re_measures_its_labels() {
    let at_1x = fresh(1.0);
    let at_2x = fresh(2.0);
    let (w1, w2) = (width(&at_1x), width(&at_2x));
    println!("setup: fresh 1x width {w1}, fresh 2x width {w2} (must differ under Hinted)");
    assert_ne!(w1, w2, "setup: Hinted must answer differently at 1x and 2x, or nothing here can fail");

    // The drag: scale doubles, physical size doubles, logical size holds.
    let mut dragged = fresh(1.0);
    dragged.set_scale(2.0);
    dragged.resize(LW * 2, LH * 2);
    let mut m = Hinted::at(2.0);
    dragged.pump_with(&mut m);
    let got = width(&dragged);
    println!(
        "dragged 1x -> 2x: width {got}; fresh 2x: {w2} (bound: equal); measurer calls on the drag frame {}",
        m.calls.get()
    );
    assert_eq!(
        got, w2,
        "the label kept its 1x box after the drag: the host did not hand its scale to the memo"
    );
}

#[test]
fn a_host_that_stays_at_1x_keeps_its_box() {
    // The control: with no scale change the dragged host and a fresh one
    // agree whether or not the scale reaches the memo, so a red here is a
    // fault in the fixture, not in the line under test.
    let mut stay = fresh(1.0);
    stay.resize(LW, LH);
    stay.pump_with(&mut Hinted::at(1.0));
    let (got, want) = (width(&stay), width(&fresh(1.0)));
    println!("no drag: width {got}; fresh 1x: {want} (bound: equal)");
    assert_eq!(got, want);
}

/// **The drag through a `Complex` session** — M81/T81.4 (review T8,
/// `docs/plan-shaped-paint.md`). `FontMetrics` stays concrete under
/// `Complex`, so `Local`'s `Session::set_scale` still reaches
/// `FontMetrics::set_scale`: after the drag, a Hebrew label's box must be
/// the shaped run's physical measure over 2, not its 1× box. 14 px is
/// where the two differ on the system face (the shaped widths are whole
/// physical pixels, so 1× and 2×/2 part by half a pixel at most since
/// M81/T81.8 took a glyph's bearing fraction out of its ink extent; they
/// parted by 1.5 px before, while the fraction was counted twice); the
/// setup asserts they part by more than a quarter pixel, and the box after
/// the drag must equal the 2× measure to within 0.01 px, which half a
/// pixel cannot pass. Skips without a system face unless
/// `FULGURITE_REQUIRE_FONTS=1`.
#[cfg(all(feature = "truetype", feature = "shaping"))]
#[test]
fn a_complex_session_dragged_to_2x_re_measures_its_shaped_labels() {
    use fulgurite::style::{Patch, Rule, Selector};
    use fulgurite::TextMeasure;
    use fulgurite_shell::program::application;
    use fulgurite_shell::session::{Crashing, Local, Session};
    use fulgurite_shell::fonts::Shaping;
    use fulgurite_shell::text::{FontMetrics, FontStack};

    const HEBREW: &str = "שלום עולם";
    const SIZE: f32 = 14.0;
    let Some(stack) = FontStack::system().map(|f| f.with_shaping(Shaping::Complex)) else {
        assert!(std::env::var("FULGURITE_REQUIRE_FONTS").as_deref() != Ok("1"), "FULGURITE_REQUIRE_FONTS=1 but no system face");
        println!("no system face -- skipped");
        return;
    };
    let at_1x = FontMetrics::with_scale(stack.clone(), 1.0).measure(HEBREW, SIZE, f32::INFINITY);
    let physical_over_2 = FontMetrics::with_scale(stack, 2.0).measure(HEBREW, SIZE, f32::INFINITY);
    println!(
        "setup: {HEBREW:?} at {SIZE} px, Complex: 1x box {}x{}, physical measure / 2 {}x{} (must part by > 0.25)",
        at_1x.w, at_1x.h, physical_over_2.w, physical_over_2.h
    );
    assert!((at_1x.w - physical_over_2.w).abs() > 0.25, "setup: 1x and 2x agree, so a stale box could not be seen");

    let program = application(|| {
        let mut p = Page::default();
        p.ui.label.set(HEBREW.to_owned());
        p
    })
    .size(LW, LH)
    .style(|_: &Page| vec![Rule::new(Selector::Id("label"), Patch::new().font_size(SIZE))])
    .shaping(Shaping::Complex);
    let mut s = Local::from_program(program, Crashing);
    fulgurite_shell::fonts::lend(&mut s);
    s.frame(0.0, LW, LH);
    let before = s.host.states[index()].size;
    // The drag: scale doubles, physical size doubles, logical size holds.
    s.set_scale(2.0);
    s.resize(LW * 2, LH * 2);
    s.frame(0.0, LW * 2, LH * 2);
    let after = s.host.states[index()].size;
    println!(
        "Session::font_source().shaping {:?}; label box at 1x {}x{}; after set_scale(2.0) {}x{}, physical / 2 {}x{} (bound 0.01 px)",
        s.font_source().shaping,
        before.w,
        before.h,
        after.w,
        after.h,
        physical_over_2.w,
        physical_over_2.h
    );
    assert_eq!(s.font_source().shaping, Shaping::Complex, "setup: the session is not Complex");
    assert!((before.w - at_1x.w).abs() <= 0.01, "setup: the 1x box is not the shaped run's 1x measure");
    assert!(
        (after.w - physical_over_2.w).abs() <= 0.01 && (after.h - physical_over_2.h).abs() <= 0.01,
        "the label kept a stale box after the drag: {}x{} where the 2x measure is {}x{}",
        after.w,
        after.h,
        physical_over_2.w,
        physical_over_2.h
    );
}
