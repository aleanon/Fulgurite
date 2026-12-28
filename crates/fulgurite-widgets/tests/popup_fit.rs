//! **A popup fitted to its anchor's side** — M104/T104.16 (GitHub #20).
//!
//! A `Popup` lays its content out against the whole window's height and
//! then clamps the placed box onto the window, so content taller than the
//! room under its anchor was moved up over the anchor. With `fit`, the
//! content gets the room on its side and stays below it, scrolling inside.
//!
//! A 100 px bar, a popup anchored below it, and a scroller with 1,000 px
//! of content in a 400 px window, laid out twice as a window does (the
//! room is measured from where the popup was last placed). Both
//! directions: without `fit` the panel is 400 px and covers the bar; with
//! it, 300 px at y = 100. And `Above`, which fits to the room above.

use fulgurite::widget::Widget;
use fulgurite::{pass, Constraints, NodeState, StaticTree};
use fulgurite_widgets::ops::Fixed;
use fulgurite_widgets::popup::Anchor;
use fulgurite_widgets::{Popup, ScrollView};

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct Ui {
    #[widget_id("bar")]
    bar: Fixed,
    #[widget_id("panel")]
    panel: Popup<ScrollView<Fixed>>,
}

const VIEW: Constraints = Constraints { min_w: 0.0, max_w: 300.0, min_h: 0.0, max_h: 400.0 };

/// The scroller's box after two layouts: `(y, h)`.
fn panel(fit: bool, anchor: Anchor, bar_h: f32) -> (f32, f32) {
    let mut ui = Ui { bar: Fixed { w: 300.0, h: bar_h }, panel: Popup::new(ScrollView::new(Fixed { w: 200.0, h: 1000.0 })) };
    ui.panel.anchor = anchor;
    ui.panel.fit = fit;
    ui.panel.open = true;
    let styles = pass::default_styles(&ui);
    let mut st = vec![NodeState::default(); Ui::NODE_COUNT];
    pass::layout(&mut ui, &styles, &mut st, VIEW);
    pass::layout(&mut ui, &styles, &mut st, VIEW);
    let at = fulgurite::style::index_of_wid(<Ui as Widget>::SUB_TABLE, "panel").unwrap() + 1;
    (st[at].pos.y, st[at].size.h)
}

#[test]
fn below_a_fitted_panel_takes_the_room_under_its_anchor() {
    let (y, h) = panel(false, Anchor::Below, 100.0);
    println!("Below, not fitted: y {y}, h {h} (window 400, bar 100)");
    assert!(y < 100.0, "setup: an unfitted panel did not cover the bar (y {y}), so the case shows nothing");
    let (y, h) = panel(true, Anchor::Below, 100.0);
    println!("Below, fitted: y {y}, h {h} (want y 100, h 300)");
    assert_eq!((y, h), (100.0, 300.0), "a fitted panel was not given the room under its anchor");
}

#[test]
fn above_a_fitted_panel_takes_the_room_over_its_anchor() {
    // The bar is 300 px, so the anchor is at y = 300 with 300 px above it.
    let (y, h) = panel(true, Anchor::Above, 300.0);
    println!("Above, fitted: y {y}, h {h} (want y 0, h 300)");
    assert_eq!((y, h), (0.0, 300.0), "a fitted panel was not given the room over its anchor");
}
