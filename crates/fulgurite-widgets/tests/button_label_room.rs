//! **A button paints its label in the room it measured it in** —
//! M100/T100.2's sweep (R-o-close-8, `docs/results-review-fc924cb5.md`
//! §7).
//!
//! `Button::paint` handed the renderer a text rect reaching the button's
//! right edge (`(x + w).max(r[2])`), past its right padding, while
//! `layout` measured and wrapped the label in the padded room. A renderer
//! lays a run out in its rect, so a long label could be re-wrapped wider
//! than it was measured and inked into the padding. The rect now ends at
//! the content box's right edge at the furthest.

use fulgurite::display::{Cmd, DisplayList};
use fulgurite::prelude::*;
use fulgurite::style::{Length, Patch, Rule, Selector};
use fulgurite::widget::Node;
use fulgurite_shell::Host;
use fulgurite_widgets::ops::Button;

#[derive(StaticTree, Default)]
#[widget(column)]
struct Ui {
    #[widget_id("b")]
    b: Button<App, String>,
}

#[derive(fulgurite::App, Default)]
struct App {
    #[tree]
    ui: Ui,
}

/// The button's box, its content box's right edge, and its text rects.
fn laid(label: &str) -> ([f32; 4], f32, Vec<[f32; 4]>) {
    let mut app = App::default();
    app.ui.b.label = label.into();
    let mut h: Host<App> = Host::new(app, 400, 300);
    static SHEET: [Rule; 1] = [Rule::new(Selector::Id("b"), Patch::new().width(Length::Fixed(200.0)))];
    h.set_stylesheet(&SHEET);
    h.pump();
    let i = fulgurite::style::index_of_wid(<Ui as Widget>::SUB_TABLE, "b").expect("#b");
    let mut list = DisplayList::new();
    h.app.ui.node(i).paint(&h.states, i, &mut list);
    let s = h.states[i];
    let r = [s.pos.x, s.pos.y, s.pos.x + s.size.w, s.pos.y + s.size.h];
    let runs = list.cmds.iter().filter_map(|c| if let Cmd::Text { rect, .. } = c { Some(*rect) } else { None }).collect();
    (r, r[2] - s.pad.2, runs)
}

#[test]
fn a_long_label_is_painted_inside_the_padding() {
    let (r, right, runs) = laid("a label long enough to wrap inside a two hundred pixel button");
    println!("box {r:?}, content right {right}, text rects {runs:?}");
    assert_eq!(r[2] - r[0], 200.0, "setup: the button is not Fixed(200)");
    assert!(right < r[2], "setup: the button has no right padding");
    assert!(!runs.is_empty(), "setup: no text run");
    for t in &runs {
        assert!(t[2] <= right + 0.01, "the label's rect ends at {} past the content box's {right}", t[2]);
    }
}

/// The other direction: a short label is still centred, its rect at least
/// its measured width.
#[test]
fn a_short_label_stays_centred() {
    let (r, right, runs) = laid("OK");
    println!("box {r:?}, content right {right}, text rects {runs:?}");
    let t = runs[0];
    let mid = (r[0] + r[2]) / 2.0;
    assert!(t[0] > r[0] + 50.0 && t[0] < mid, "a short label is not centred: starts at {}", t[0]);
    assert!(t[2] <= right + 0.01, "the short label's rect ends at {} past {right}", t[2]);
}
