//! **A bar or line chart has a scale, labels and a hover readout** —
//! M57/B30, B31 (`docs/plan-widget-fixes.md`, `docs/widget-audit.md`
//! BarChart, LineChart). It was a shape with no scale, and nothing
//! answered "what is this one?".

use fulgurite::display::Cmd;
use fulgurite::{App as DeriveApp, Event, StaticTree, Widget};
use fulgurite_shell::Host;
use fulgurite_widgets::{fmt_num, nice_scale};

// The capacities are the application's (M92/T92.92): this file's own.
type BarChart = fulgurite_widgets::BarChart<4>;
type LineChart = fulgurite_widgets::LineChart<4>;

#[test]
fn a_nice_scale_and_its_labels() {
    let cases = [(37.0, (10.0, 4)), (8.0, (2.0, 4)), (0.9, (0.5, 2)), (1234.0, (500.0, 3))];
    for (max, want) in cases {
        let got = nice_scale(max);
        println!("max {max}: step {} x {}", got.0, got.1);
        assert_eq!(got, want, "the scale for {max}");
        assert!(got.0 * got.1 as f32 >= max, "the top tick is under the data");
    }
    let f = |v: f32, s: f32| fmt_num(v, s, &mut [0u8; 16]).to_string();
    assert_eq!((f(30.0, 10.0), f(2.5, 0.5), f(0.05, 0.01), f(0.0, 1.0), f(-3.0, 1.0)),
        ("30".into(), "2.5".into(), "0.05".into(), "0".into(), "-3".into()));

    // M91 (R-l-42): a scale under 0.01 still tells its ticks apart. The
    // decimals stopped at two, so every label of a 0.001 step read
    // "0.00", and so did the hover readout, which formats at a tenth of
    // the step.
    for max in [0.004f32, 0.0004, 0.03, 0.000_07] {
        let (step, ticks) = nice_scale(max);
        let labels: Vec<String> = (0..=ticks).map(|t| f(step * t as f32, step)).collect();
        let mut distinct = labels.clone();
        distinct.sort();
        distinct.dedup();
        println!("max {max}: step {step} x {ticks}, labels {labels:?} ({} distinct of {})", distinct.len(), labels.len());
        assert!(ticks >= 2, "setup: a scale with one tick has nothing to tell apart");
        assert_eq!(distinct.len(), labels.len(), "tick labels repeat for max {max}: {labels:?}");
    }
    // The readout of three bars on a 0.001 scale, at a tenth of the step.
    let (step, _) = nice_scale(0.004);
    let tips = [f(0.001, step / 10.0), f(0.004, step / 10.0), f(0.0025, step / 10.0)];
    println!("readouts at step {step}: {tips:?}");
    assert_eq!(tips, ["0.0010", "0.0040", "0.0025"]);
    // And nothing the buffer cannot hold: a large value on a fine step,
    // and a step finer than a label can show.
    assert_eq!(f(1234.5, 0.001), "1234.500");
    assert_eq!(f(0.0, 1e-20), "0.000000000");
}

#[derive(StaticTree, Default)]
#[widget(column, spacing = 20.0)]
struct Ui {
    #[widget_id("bar")]
    bar: BarChart,
    #[widget_id("line")]
    line: LineChart,
}

#[derive(DeriveApp, Default)]
struct App {
    #[tree]
    ui: Ui,
}

const MONTHS: &[&str] = &["Jan", "Feb", "Mar", "Apr"];

fn host() -> Host<App> {
    let mut app = App::default();
    let mut b = BarChart::new(&[12.0, 30.0, 21.0, 37.0]);
    b.axes = true;
    b.labels = MONTHS;
    // No axes on the line: its inset is then the half-stroke alone, which
    // is what keeps the peak's dot inside the box.
    let l = LineChart::new(&[12.0, 30.0, 21.0, 37.0]);
    app.ui.bar = b;
    app.ui.line = l;
    let mut h: Host<App> = Host::new(app, 400, 400);
    h.pump();
    h
}

#[test]
fn axes_label_the_scale_and_the_bars() {
    let h = host();
    let texts: Vec<String> = h.list.cmds.iter().filter_map(|c| match c {
        Cmd::Text { text, .. } => Some(h.list.str_of(*text).to_string()),
        _ => None,
    }).collect();
    println!("text runs: {texts:?}");
    for want in ["0", "10", "20", "30", "40", "Jan", "Apr"] {
        assert!(texts.iter().any(|t| t == want), "no {want:?} on the axes");
    }
}

#[test]
fn a_hover_marks_a_bar_and_shows_its_value() {
    let mut h = host();
    let i = fulgurite::style::index_of_wid(<Ui as Widget>::SUB_TABLE, "bar").unwrap();
    let s = h.states[i];
    // The last of four bars: right of the y gutter, three quarters along.
    h.post(Event::PointerMove { x: s.pos.x + s.size.w - 20.0, y: s.pos.y + s.size.h / 2.0 });
    h.pump();
    let hot = h.app.ui.bar.hot();
    let shown = h.list.cmds.iter().any(|c| matches!(c, Cmd::Text { text, .. } if h.list.str_of(*text) == "37"));
    h.post(Event::PointerMove { x: 390.0, y: 395.0 });
    h.pump();
    println!("hot {hot:?}, value shown {shown}; after leaving hot {:?}", h.app.ui.bar.hot());
    assert_eq!(hot, Some(3), "the hover did not find the last bar");
    assert!(shown, "the hovered value is not shown");
    assert_eq!(h.app.ui.bar.hot(), None, "the mark outlived the pointer");
}

/// Round joins, one dot per point, and the peak inside the box.
#[test]
fn a_line_joins_round_and_stays_inside() {
    let h = host();
    let i = fulgurite::style::index_of_wid(<Ui as Widget>::SUB_TABLE, "line").unwrap();
    let s = h.states[i];
    let dots: Vec<[f32; 4]> = h.list.cmds.iter().filter_map(|c| match c {
        Cmd::RoundedRect { rect, .. } if rect[1] >= s.pos.y - 10.0 && rect[3] <= s.pos.y + s.size.h + 10.0
            && (rect[2] - rect[0] - (rect[3] - rect[1])).abs() < 0.01 && rect[2] - rect[0] < 10.0 => Some(*rect),
        _ => None,
    }).collect();
    let top = dots.iter().map(|d| d[1]).fold(f32::INFINITY, f32::min);
    let left = dots.iter().map(|d| d[0]).fold(f32::INFINITY, f32::min);
    println!("{} dots; topmost at {top}, leftmost at {left}; box {:?}+{:?}", dots.len(), s.pos, s.size);
    // Position first: without the inset the peak's dot sits 1 px above
    // the box and the first one's left half off it -- and that one is
    // then dropped from the list entirely, so a count checked first would
    // fire for the same defect under the wrong name.
    assert!(top >= s.pos.y && left >= s.pos.x, "a dot is cut by the box");
    assert_eq!(dots.len(), 4, "not one round join per point");
}

/// **A chart narrower than its value pill hovers without panicking** —
/// M91, R-l-11. `paint_tip` kept the pill inside the box with
/// `f32::clamp(pos.x, pos.x + w_box - w_pill)`, and a pill wider than the
/// box makes min > max, which core's `clamp` asserts: a sparkline in a
/// table cell aborted the frame on an ordinary hover. The hover above
/// used a 400 px chart, where the pill always fits.
#[test]
fn a_chart_narrower_than_its_pill_hovers() {
    use fulgurite::style::{Length, Patch, Rule, Selector};
    let mut h = host();
    h.set_stylesheet(&[Rule::new(Selector::Id("line"), Patch::new().width(Length::Fixed(30.0)))]);
    h.pump();
    let i = fulgurite::style::index_of_wid(<Ui as Widget>::SUB_TABLE, "line").unwrap();
    let s = h.states[i];
    println!("line chart box {:?}+{:?} (setup: 30 px wide)", s.pos, s.size);
    assert_eq!(s.size.w, 30.0, "setup: the line chart is not 30 px wide");
    h.post(Event::PointerMove { x: s.pos.x + s.size.w / 2.0, y: s.pos.y + s.size.h / 2.0 });
    h.pump();
    let hot = h.app.ui.line.hot();
    // The pill: the rounded rect, as round as it is half tall, that the
    // tip draws in the line chart's rows behind the value's text.
    let pill = h.list.cmds.iter().find_map(|c| match c {
        Cmd::RoundedRect { rect, radius, .. }
            if rect[1] >= s.pos.y && rect[3] <= s.pos.y + s.size.h && (rect[3] - rect[1] - 2.0 * radius).abs() < 0.01
                && rect[2] - rect[0] > 10.0 =>
        {
            Some(*rect)
        }
        _ => None,
    });
    println!("hot {hot:?}; pill {pill:?} against the box {:.1}..{:.1}", s.pos.x, s.pos.x + s.size.w);
    assert!(hot.is_some(), "setup: the hover did not land on the line chart");
    let pill = pill.expect("the hovered value's pill is not drawn");
    assert!(pill[0] >= s.pos.x - 0.01, "the pill starts left of its chart: {pill:?}");
}
