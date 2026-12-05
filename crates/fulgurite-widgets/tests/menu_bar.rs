//! **A menu bar draws nothing outside its box** — M94/T94.19,
//! R-h-widgets-6 (`docs/results-review-282f4ac4.md`).
//!
//! `MenuBar::layout` measures every title at an unbounded width and
//! clamps only its own size to the offer, so in a window narrower than
//! its titles the titles past the box were painted outside the node's
//! rect, with no clip: outside its damage, over its siblings, and
//! refused by its hit test (`contains`), so they could be seen and not
//! clicked. The test walks the display list with its clip stack and asks
//! that everything the bar draws, as clipped, lies inside the bar.

use fulgurite::display::{Cmd, DisplayList};
use fulgurite::menu::{MenuEntry, MenuSection};
use fulgurite::widget::{Node, Widget};
use fulgurite::{Constraints, NodeState, Point};
use fulgurite_widgets::MenuBar;

static E: [MenuEntry; 1] = [MenuEntry::new("x", 1)];
static S: [MenuSection; 5] = [
    MenuSection { title: "File", entries: &E },
    MenuSection { title: "Edit", entries: &[] },
    MenuSection { title: "Selection", entries: &[] },
    MenuSection { title: "View", entries: &[] },
    MenuSection { title: "Help", entries: &[] },
];

/// Lay the bar out at `max_w`, paint it, and answer its rect and the
/// furthest right any drawn command reaches once its clips are applied.
fn paint_at(max_w: f32) -> ([f32; 4], f32, usize) {
    let mut b = MenuBar::new(&S);
    let styles = fulgurite::pass::default_styles(&b);
    let mut st = vec![NodeState::default(); <MenuBar as Widget>::NODE_COUNT];
    let mut m = fulgurite::cx::BlockMetrics;
    {
        let mut cx = fulgurite::LayoutCx::new(&mut m);
        let lim = Constraints { min_w: 0.0, max_w, min_h: 0.0, max_h: 300.0 };
        Node::layout(&mut b, &mut cx, lim, &styles, &mut st, 0);
    }
    Node::place(&mut b, Point { x: 0.0, y: 0.0 }, &styles, &mut st, 0);
    let mut dl = DisplayList::new();
    Node::paint(&b, &st, 0, &mut dl);
    let r = fulgurite::ops::rect_of(&st[0]);
    let mut clips: Vec<[f32; 4]> = Vec::new();
    let (mut right, mut drawn) = (r[0], 0usize);
    for c in &dl.cmds {
        let rect = match c {
            Cmd::PushClip { rect } => {
                let mut k = *rect;
                if let Some(o) = clips.last() {
                    k = [k[0].max(o[0]), k[1].max(o[1]), k[2].min(o[2]), k[3].min(o[3])];
                }
                clips.push(k);
                continue;
            }
            Cmd::PopClip => {
                clips.pop();
                continue;
            }
            Cmd::Rect { rect, .. } | Cmd::Text { rect, .. } | Cmd::RoundedRect { rect, .. } | Cmd::StrokedRect { rect, .. } => *rect,
            _ => continue,
        };
        let x1 = clips.last().map_or(rect[2], |k| rect[2].min(k[2]));
        let x0 = clips.last().map_or(rect[0], |k| rect[0].max(k[0]));
        if x1 > x0 {
            drawn += 1;
            right = right.max(x1);
        }
    }
    (r, right, drawn)
}

#[test]
fn a_narrow_menu_bar_draws_nothing_past_its_box() {
    let (r, right, drawn) = paint_at(150.0);
    println!("menubar at max_w 150: box x {}..{}; drawn reaches x {right} ({drawn} commands visible)", r[0], r[2]);
    assert!(r[2] - r[0] <= 150.0, "setup: the bar is wider than its offer");
    assert!(right <= r[2] + 0.5, "the bar drew to x {right}, past its own right edge {}", r[2]);
    // The gate accepts a bar that fits: every title drawn, nothing cut.
    let (r, right, drawn) = paint_at(600.0);
    println!("menubar at max_w 600: box x {}..{}; drawn reaches x {right} ({drawn} commands visible)", r[0], r[2]);
    assert!(right <= r[2] + 0.5, "a bar that fits drew past its box");
    assert!(drawn > S.len(), "a bar that fits drew {drawn} commands, fewer than its ground and five titles");
}

// on_event only: the bar's own arms for a reader's actions. Delivery
// through the pass, both strategies, is event_matrix.rs's reach column,
// and every_published_action_is_handled in a11y_roles.rs dispatches each
// published action. (M57/D2)
fn act(b: &mut MenuBar, a: fulgurite::Action) -> bool {
    let ev = fulgurite::Event::Action { node: 0, action: a };
    b.on_event(&ev, &fulgurite::event::EventCtx::for_event(0, ev))
}

/// **A reader does what a press on a title does** — M97/T97.7
/// (R-k-close-11): Increment and Decrement step the roving title (and
/// wrap), a click opens its menu, and Collapse closes it; Collapse on a
/// closed bar and a click on an open one are refused, so nothing is
/// announced that did not happen.
#[test]
fn a_reader_steps_the_titles_and_opens_and_closes_a_menu() {
    use fulgurite::Action::{Collapse, Decrement, Default, Increment};
    let mut b = MenuBar::new(&S);
    assert!(!act(&mut b, Collapse), "Collapse on a closed bar was handled");
    assert!(act(&mut b, Increment) && b.title() == 1, "Increment did not step to the second title: {}", b.title());
    assert!(act(&mut b, Decrement) && act(&mut b, Decrement), "Decrement was declined");
    println!("after Increment, Decrement, Decrement: title {} (want {}, wrapped)", b.title(), S.len() - 1);
    assert_eq!(b.title(), S.len() - 1, "Decrement from the first title did not wrap to the last");
    assert!(act(&mut b, Default), "a click on a closed bar was declined");
    println!("after a click: open {:?}", b.open_title());
    assert_eq!(b.open_title(), Some(S.len() - 1), "a click did not open the roving title's menu");
    assert!(!act(&mut b, Default), "a click on an open bar was handled");
    assert!(act(&mut b, Collapse) && b.open_title().is_none(), "Collapse did not close the menu");
}
