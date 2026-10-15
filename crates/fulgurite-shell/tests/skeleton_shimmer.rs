//! **A skeleton's shimmer is a soft band, and one band for a group** —
//! M57/B29 (`docs/plan-widget-fixes.md`).
//!
//! It was a hard-edged block a fraction of each skeleton's own width, so
//! stacked rows of different widths flashed separate blocks of different
//! sizes at different places (`docs/widget-audit.md`, Skeleton).

use fulgurite::display::Color;
use fulgurite::style::{Length, Patch, Rule, Selector};
use fulgurite::{App as DeriveApp, StaticTree, Widget};
use fulgurite_shell::software::Canvas;
use fulgurite_shell::Host;
use fulgurite_widgets::Skeleton;

#[derive(StaticTree, Default)]
#[widget(column, spacing = 8.0)]
struct Ui {
    #[widget_id("a")]
    a: Skeleton,
    #[widget_id("b")]
    b: Skeleton,
}

#[derive(DeriveApp, Default)]
struct App {
    #[tree]
    ui: Ui,
}

const W: u32 = 500;
const H: u32 = 60;

#[test]
fn the_band_is_soft_and_shared_by_the_group() {
    let mut app = App::default();
    // The band's centre at 0.5 of a 480 px period: x = 240.
    app.ui.a = Skeleton::new(0.5);
    app.ui.b = Skeleton::new(0.5);
    let mut h: Host<App> = Host::new(app, W, H);
    h.set_stylesheet(&[
        Rule::new(Selector::Id("a"), Patch::new().width(Length::Fixed(400.0))),
        Rule::new(Selector::Id("b"), Patch::new().width(Length::Fixed(300.0))),
    ]);
    h.pump();
    let mut c = Canvas::new(W, H);
    c.clear(Color(255, 255, 255, 255));
    h.render(&mut c);
    let table = <Ui as Widget>::SUB_TABLE;
    let mut peaks = Vec::new();
    for id in ["a", "b"] {
        let s = h.states[fulgurite::style::index_of_wid(table, id).unwrap()];
        let y = (s.pos.y + s.size.h / 2.0) as u32;
        let row: Vec<u8> = (s.pos.x as u32 + 2..(s.pos.x + s.size.w) as u32 - 2)
            .map(|x| c.pixels[((y * W + x) * 4) as usize])
            .collect();
        let mut shades: Vec<u8> = row.clone();
        shades.sort();
        shades.dedup();
        let (peak_x, _) = row.iter().enumerate().max_by_key(|(_, v)| **v).unwrap();
        let peak = s.pos.x as usize + 2 + peak_x;
        println!("#{id}: {} px wide, {} distinct shades along it, brightest at x={peak}", s.size.w, shades.len());
        assert!(shades.len() >= 12, "#{id}: {} shades — a hard-edged band, not a gradient", shades.len());
        peaks.push(peak as i32);
    }
    assert!((peaks[0] - peaks[1]).abs() <= 2, "the two rows show the band at {} and {}", peaks[0], peaks[1]);
}

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct Wide {
    #[widget_id("wide")]
    wide: Skeleton,
}

#[derive(DeriveApp, Default)]
struct WideApp {
    #[tree]
    ui: Wide,
}

/// **The band is drawn wherever it crosses a wide block** — M91, R-l-13.
/// `paint` drew a fixed three copies from the one at or left of the
/// block's start, which covers about 1020 px: a full-width row on a
/// desktop window lost its shimmer on the right for part of every cycle.
/// The test above uses 400 and 300 px rows, inside three copies.
#[test]
fn every_copy_of_the_band_that_crosses_a_wide_block_is_drawn() {
    use fulgurite::display::Cmd;
    // `indicator::SHIMMER_BAND` and `SHIMMER_PERIOD`; the module is
    // private, so the values are restated here.
    const SHIMMER_BAND: f32 = 120.0;
    const SHIMMER_PERIOD: f32 = 480.0;
    let mut app = WideApp::default();
    // Phase 0.9: the band's centre at 432, so copies at -48, 432, 912,
    // 1392 and 1872 all cross a 1920 px block.
    app.ui.wide = Skeleton::new(0.9);
    let mut h: Host<WideApp> = Host::new(app, 1920, 40);
    h.set_stylesheet(&[Rule::new(Selector::Id("wide"), Patch::new().width(Length::Fixed(1920.0)))]);
    h.pump();
    let s = h.states[fulgurite::style::index_of_wid(<Wide as Widget>::SUB_TABLE, "wide").unwrap()];
    assert_eq!((s.pos.x, s.size.w), (0.0, 1920.0), "setup: the block spans the window");
    let bands: Vec<[f32; 4]> = h
        .list
        .cmds
        .iter()
        .filter_map(|c| match c {
            Cmd::Gradient { rect, .. } => Some(*rect),
            _ => None,
        })
        .collect();
    // Every copy whose band meets the block, computed from the constants.
    let c = 0.9 * SHIMMER_PERIOD;
    let want: Vec<f32> = (-2..6)
        .map(|m| c + m as f32 * SHIMMER_PERIOD)
        .filter(|x| x + SHIMMER_BAND / 2.0 > 0.0 && x - SHIMMER_BAND / 2.0 < 1920.0)
        .collect();
    let centres: Vec<f32> = bands.iter().map(|r| (r[0] + r[2]) / 2.0).collect();
    let at_1392 = bands.iter().filter(|r| r[0] < 1452.0 && r[2] > 1332.0).count();
    println!("band centres drawn {centres:?}; expected {want:?}; bands over [1332, 1452]: {at_1392} (want 1)");
    assert_eq!(at_1392, 1, "no band is drawn over [1332, 1452], where a copy crosses the block");
    assert_eq!(centres, want, "the drawn copies are not every copy that crosses the block");
}
