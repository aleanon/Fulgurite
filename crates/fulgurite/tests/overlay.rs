//! T15.0: the overlay phase.
//!
//! The property the whole design exists for is the first test: **a
//! popup inside a `ScrollView` paints outside the scroller's clip**. A
//! widget cannot do that — it paints between the scroller's `push_clip`
//! and `pop_clip` — which is why overlays are a phase.

use fulgurite_widgets::ops::{Fixed, Label};
use fulgurite::overlay::OverlaySink;
use fulgurite::{pass, Cmd, Constraints, DisplayList, NoOverlays, NodeState, Overlays, StaticTree, Widget};
use fulgurite_widgets::{Popup, ScrollView};

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct Menu {
    a: Label,
    b: Label,
}

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct Inner {
    #[widget_id("row")]
    row: Fixed,
    #[widget_id("pop")]
    pop: Popup<Menu>,
    #[widget_id("after")]
    after: Fixed,
}

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct Ui {
    sc: ScrollView<Inner>,
}

const VIEW: Constraints = Constraints { min_w: 0.0, max_w: 200.0, min_h: 0.0, max_h: 80.0 };

fn build(open: bool) -> (Ui, Vec<fulgurite::Style>, [NodeState; Ui::NODE_COUNT]) {
    let mut ui = Ui::default();
    ui.sc.content.row.w = 100.0;
    ui.sc.content.row.h = 40.0;
    ui.sc.content.after.w = 100.0;
    ui.sc.content.after.h = 40.0;
    ui.sc.content.pop.open = open;
    ui.sc.content.pop.content.a.set("one");
    ui.sc.content.pop.content.b.set("two");
    let sty = pass::default_styles(&ui);
    let mut st = [NodeState::default(); Ui::NODE_COUNT];
    pass::layout(&mut ui, &sty, &mut st, VIEW);
    (ui, sty, st)
}

/// Commands, as `(kind, rect)`, so a test can say where things landed.
fn cmds(list: &DisplayList) -> Vec<(&'static str, [f32; 4])> {
    list.cmds
        .iter()
        .map(|c| match c {
            Cmd::Rect { rect, .. } => ("rect", *rect),
            Cmd::RoundedRect { rect, .. } => ("rrect", *rect),
            Cmd::StrokedRect { rect, .. } => ("stroke", *rect),
            Cmd::Text { rect, .. } => ("text", *rect),
            Cmd::Shadow { rect, .. } => ("shadow", *rect),
            Cmd::Image { rect, .. } => ("image", *rect),
            Cmd::Gradient { rect, .. } => ("grad", *rect),
            Cmd::Line { a, b, .. } => ("line", [a.x, a.y, b.x, b.y]),
            Cmd::PushClip { rect } => ("push", *rect),
            Cmd::Glass { rect, .. } => ("glass", *rect),
            Cmd::PopClip => ("pop", [0.0; 4]),
            Cmd::Path { rect, .. } => ("path", *rect),
            // M83/T83.3: the core's own feature, since an integration test
            // is compiled with its package's features.
            #[cfg(feature = "shader")]
            Cmd::Shader { rect, .. } => ("shader", *rect),
            #[cfg(feature = "shader")]
            Cmd::ShaderEnd => ("shader-end", [0.0; 4]),
        })
        .collect()
}

/// **The property the phase exists for.**
#[test]
fn a_popup_inside_a_scroller_paints_after_the_clip_is_popped() {
    let (ui, _, st) = build(true);
    let mut list = DisplayList::new();
    let mut ov: Overlays<4> = Overlays::default();
    pass::paint_overlaid(&ui, &st, &mut list, &mut ov);

    assert_eq!(ov.len(), 1, "the popup deferred itself");
    let c = cmds(&list);
    let last_pop = c.iter().rposition(|(k, _)| *k == "pop").expect("the scroller clipped");
    let popup_text =
        c.iter().rposition(|(k, _)| *k == "text").expect("the popup's labels painted");
    assert!(
        popup_text > last_pop,
        "the popup must paint AFTER the scroller's clip is popped, or it is clipped by it: {c:?}"
    );
}

#[test]
fn without_a_sink_it_paints_inline_rather_than_vanishing() {
    // Degraded, not broken: a host that has not opted into an overlay
    // sink still gets a working application, with the popup clipped the
    // way it would have been before overlays existed.
    let (ui, _, st) = build(true);
    let mut list = DisplayList::new();
    let mut ov = NoOverlays;
    pass::paint_overlaid(&ui, &st, &mut list, &mut ov);

    let c = cmds(&list);
    assert_eq!(ov.len(), 0, "nothing was deferred");
    let last_pop = c.iter().rposition(|(k, _)| *k == "pop").unwrap();
    let popup_text = c.iter().rposition(|(k, _)| *k == "text").expect("still painted");
    assert!(popup_text < last_pop, "inline, so inside the clip");
}

#[test]
fn a_closed_popup_paints_nothing_and_costs_no_space() {
    let (closed, _, st_closed) = build(false);
    let (_, _, st_open) = build(true);

    // Out of flow: the sibling after the popup sits in the same place
    // whether it is open or shut. This is what stops a dropdown pushing
    // the rest of a form down the screen.
    let after = 3 + Popup::<Menu>::NODE_COUNT; // sc, inner, row, popup..., after
    let _ = after;
    let after_closed = st_closed.iter().rposition(|s| s.size.h == 40.0).unwrap();
    let after_open = st_open.iter().rposition(|s| s.size.h == 40.0).unwrap();
    assert_eq!(
        st_closed[after_closed].pos.y, st_open[after_open].pos.y,
        "opening the popup moved its sibling"
    );

    let mut list = DisplayList::new();
    let mut ov: Overlays<4> = Overlays::default();
    pass::paint_overlaid(&closed, &st_closed, &mut list, &mut ov);
    assert_eq!(ov.len(), 0);
    assert!(
        !cmds(&list).iter().any(|(k, _)| *k == "text"),
        "a closed popup paints no content"
    );
}

/// **The case the reverse-order rule exists for.**
///
/// A popup declared *after* what it covers. The ordinary walk visits
/// children in declaration order and returns the first hit, so it finds
/// the thing *underneath*; only the overlay phase, which tests deferred
/// subtrees first, returns the popup. With the popup declared *before*
/// its neighbour the two agree — which is why this fixture puts it
/// last, and why the earlier one did not catch anything.
#[test]
fn an_overlay_is_hit_before_the_content_under_it() {
    #[derive(StaticTree, Default)]
    #[widget(column, spacing = 0.0)]
    struct Covered {
        #[widget_id("under")]
        under: Fixed,
        #[widget_id("pop")]
        pop: Popup<Menu>,
    }

    let mut ui = Covered::default();
    ui.under.w = 100.0;
    ui.under.h = 40.0;
    ui.pop.open = true;
    // Above: the content is drawn back over `under`, which sits before
    // it in the flow and before it in the table.
    ui.pop.anchor = fulgurite_widgets::Anchor::Above;
    ui.pop.content.a.set("one");
    ui.pop.content.b.set("two");

    let sty = pass::default_styles(&ui);
    let mut st = [NodeState::default(); Covered::NODE_COUNT];
    pass::layout(&mut ui, &sty, &mut st, VIEW);

    let mut list = DisplayList::new();
    let mut ov: Overlays<4> = Overlays::default();
    pass::paint_overlaid(&ui, &st, &mut list, &mut ov);
    assert_eq!(ov.len(), 1, "the popup deferred");

    // A point inside the popup's first label, which lies over `under`.
    let label = st[ov.at(0) as usize + 1];
    let (x, y) = (label.pos.x + 1.0, label.pos.y + 1.0);
    assert!(
        fulgurite::hit::contains(&st[1], x, y),
        "the fixture must actually overlap, or it proves nothing"
    );

    let under = pass::hit_test(&ui, &st, x, y).map(|h| h.node);
    let over = pass::hit_test_overlaid(&ui, &st, &ov, x, y).map(|h| h.node);
    assert_eq!(under, Some(1), "the ordinary walk finds what is underneath");
    assert_ne!(over, under, "the overlay phase must win, or a click goes under the popup");
}

#[test]
fn a_full_sink_refuses_and_counts_rather_than_dropping_silently() {
    let (ui, _, st) = build(true);
    let mut list = DisplayList::new();
    let mut ov: Overlays<0> = Overlays::default();
    pass::paint_overlaid(&ui, &st, &mut list, &mut ov);
    assert_eq!(ov.len(), 0);
    assert_eq!(ov.refused(), 1, "the refusal is counted, not silent");
    // And the content still painted, inline.
    assert!(cmds(&list).iter().any(|(k, _)| *k == "text"));
}

#[test]
fn no_overlays_is_a_zst() {
    // The gating policy's second mechanism: a tree that declares no
    // overlay pays nothing, and the type says so.
    assert_eq!(core::mem::size_of::<NoOverlays>(), 0);
    // 16 B a deferral since M85/T85.6: the node, and the row and node
    // inside an arena it was deferred from (`overlay::Deferred`). 24 where
    // the build honours an opacity (M63/T63.4), whose slot keeps the fade
    // the deferral was made under; 16 on a firmware.
    let slot = if fulgurite::ops::HONOURS_OPACITY { 24 } else { 16 };
    println!("Overlays<8> {} B ({slot} B a slot)", core::mem::size_of::<Overlays<8>>());
    assert_eq!(core::mem::size_of::<Overlays<8>>(), 8 * slot + 2 * core::mem::size_of::<usize>());
    // The deferral itself does not grow: the fade is a byte in its padding.
    assert_eq!(core::mem::size_of::<fulgurite::Deferred>(), 32);
}

// ---- T15.1: dismissal ------------------------------------------------

mod dismissal {
    use super::*;
    use fulgurite::event::InputState;
    use fulgurite::{Event, EventCtx, Key, Mods};

    #[derive(StaticTree, Default)]
    #[widget(column, spacing = 0.0)]
    struct Ui {
        #[widget_id("btn")]
        btn: fulgurite_widgets::ops::Button<App>,
        #[widget_id("pop")]
        pop: Popup<Menu>,
    }

    #[derive(fulgurite::App, Default)]
    struct App {
        #[tree]
        ui: Ui,
        pressed: u32,
    }

    fn app() -> (App, Vec<fulgurite::Style>, [NodeState; Ui::NODE_COUNT], Overlays<4>) {
        let mut a = App::default();
        a.ui.btn.label = "open";
        a.ui.btn.on_click = Some(|s: &mut App, _: &EventCtx| s.pressed += 1);
        a.ui.pop.open = true;
        a.ui.pop.anchor = fulgurite_widgets::Anchor::Over;
        a.ui.pop.content.a.set("one");
        a.ui.pop.content.b.set("two");
        let sty = pass::default_styles(&a.ui);
        let mut st = [NodeState::default(); Ui::NODE_COUNT];
        pass::layout(&mut a.ui, &sty, &mut st, VIEW);
        let mut list = DisplayList::new();
        let mut ov: Overlays<4> = Overlays::default();
        pass::paint_overlaid(&a.ui, &st, &mut list, &mut ov);
        (a, sty, st, ov)
    }

    #[test]
    fn a_press_outside_closes_it_and_is_consumed() {
        let (mut a, sty, mut st, ov) = app();
        let mut input = InputState::default();
        // Far from the popup, and on the button — which must NOT fire:
        // the click that closes a menu should not also press what is
        // underneath it.
        let b = st[1];
        let (x, y) = (b.pos.x + 2.0, b.pos.y + 2.0);
        let handled =
            pass::dispatch_overlaid(&mut a, &sty, &mut st, &mut input, &ov, &Event::down(x, y));
        assert!(handled, "the dismissing press is consumed");
        assert!(!a.ui.pop.open, "and it closed");
        assert_eq!(a.pressed, 0, "the button underneath did not fire");
    }

    #[test]
    fn escape_closes_the_topmost() {
        let (mut a, sty, mut st, ov) = app();
        let mut input = InputState::default();
        let handled = pass::dispatch_overlaid(
            &mut a,
            &sty,
            &mut st,
            &mut input,
            &ov,
            &Event::Key { key: Key::Escape, down: true },
        );
        assert!(handled);
        assert!(!a.ui.pop.open);
    }

    #[test]
    fn a_press_inside_does_not_close_it() {
        let (mut a, sty, mut st, ov) = app();
        let mut input = InputState::default();
        let label = st[ov.at(0) as usize + 1];
        let (x, y) = (label.pos.x + 1.0, label.pos.y + 1.0);
        pass::dispatch_overlaid(&mut a, &sty, &mut st, &mut input, &ov, &Event::down(x, y));
        assert!(a.ui.pop.open, "clicking the popup's own content keeps it open");
    }

    #[test]
    fn with_nothing_open_it_is_ordinary_dispatch() {
        let (mut a, sty, mut st, _) = app();
        a.ui.pop.open = false;
        let empty: Overlays<4> = Overlays::default();
        let mut input = InputState::default();
        let b = st[1];
        let (x, y) = (b.pos.x + 2.0, b.pos.y + 2.0);
        pass::dispatch_overlaid(&mut a, &sty, &mut st, &mut input, &empty, &Event::down(x, y));
        pass::dispatch_overlaid(&mut a, &sty, &mut st, &mut input, &empty, &Event::up(x, y));
        assert_eq!(a.pressed, 1, "the button works normally when no overlay is open");
    }

    #[test]
    fn escape_with_nothing_open_falls_through() {
        let (mut a, sty, mut st, _) = app();
        a.ui.pop.open = false;
        let empty: Overlays<4> = Overlays::default();
        let mut input = InputState::default();
        let handled = pass::dispatch_overlaid(
            &mut a,
            &sty,
            &mut st,
            &mut input,
            &empty,
            &Event::Key { key: Key::Escape, down: true },
        );
        assert!(!handled, "Escape is the application's when no overlay wants it");
        let _ = Mods::NONE;
    }
}

// ---- T15.1: the focus trap -------------------------------------------

mod focus_trap {
    use super::*;
    use fulgurite::event::InputState;
    use fulgurite::{Event, Key};
use fulgurite_widgets::{TextInput};

    #[derive(StaticTree, Default)]
    #[widget(column, spacing = 0.0)]
    struct Dialog {
        #[widget_id("in1")]
        in1: TextInput,
        #[widget_id("in2")]
        in2: TextInput,
    }

    #[derive(StaticTree, Default)]
    #[widget(column, spacing = 0.0)]
    struct Ui {
        #[widget_id("outside")]
        outside: TextInput,
        #[widget_id("modal")]
        modal: Popup<Dialog>,
    }

    #[derive(fulgurite::App, Default)]
    struct App {
        #[tree]
        ui: Ui,
    }

    /// **The half of "modal" that is not painting.** Tab must cycle
    /// inside the dialog and never reach the field behind it.
    #[test]
    fn tab_cycles_inside_the_modal_and_never_leaves() {
        let mut a = App::default();
        a.ui.modal.open = true;
        a.ui.modal.anchor = fulgurite_widgets::Anchor::Over;
        // **Modal, said so** (M44/T44.9). Only a modal traps Tab now; a
        // `Popup` is also a menu's and a tooltip's primitive, so it traps
        // only when asked. Without this line the dialog is a menu, and
        // Tab dismisses it instead.
        a.ui.modal.modal = true;
        let sty = pass::default_styles(&a.ui);
        let mut st = [NodeState::default(); Ui::NODE_COUNT];
        pass::layout(&mut a.ui, &sty, &mut st, VIEW);
        let mut list = DisplayList::new();
        let mut ov: Overlays<4> = Overlays::default();
        pass::paint_overlaid(&a.ui, &st, &mut list, &mut ov);
        assert_eq!(ov.len(), 1);

        // The dialog's own nodes: the popup at `top`, its two fields
        // after it.
        let top = ov.at(0) as usize;
        let inside = top..top + Popup::<Dialog>::NODE_COUNT;

        let mut input = InputState::default();
        let tab = Event::Key { key: Key::Tab, down: true };
        let mut seen = Vec::new();
        for _ in 0..6 {
            pass::dispatch_overlaid(&mut a, &sty, &mut st, &mut input, &ov, &tab);
            let f = input.focus.expect("Tab focused something") as usize;
            assert!(inside.contains(&f), "Tab escaped the modal to node {f}");
            seen.push(f);
        }
        assert!(seen.iter().any(|&f| f != seen[0]), "and it actually moved between fields");
    }

    #[test]
    fn with_no_overlay_tab_walks_the_whole_tree_as_before() {
        let mut a = App::default();
        a.ui.modal.open = false;
        let sty = pass::default_styles(&a.ui);
        let mut st = [NodeState::default(); Ui::NODE_COUNT];
        pass::layout(&mut a.ui, &sty, &mut st, VIEW);
        let empty: Overlays<4> = Overlays::default();

        let mut input = InputState::default();
        pass::dispatch_overlaid(
            &mut a,
            &sty,
            &mut st,
            &mut input,
            &empty,
            &Event::Key { key: Key::Tab, down: true },
        );
        assert_eq!(input.focus, Some(1), "the field outside is reachable again");
    }
}

/// **A deferred node's fill paints in phase 2** — M82/T82.3. The fill
/// table reaches `ops::fill` through `Painter::fills`, and a deferred
/// subtree is repainted through `Deferring`, so a `Deferring` that
/// answered `&[]` (or an inherited default, were `fills` provided) would
/// drop every fill inside a popup while the inline frame kept them.
#[test]
fn a_deferred_nodes_fill_paints_in_phase_two() {
    use fulgurite::display::{Color, GradShape, Stops};
    use fulgurite::style::Fill;
    let (ui, _, mut st) = build(true);
    let menu = fulgurite::style::index_of_wid(Ui::SUB_TABLE, "pop").expect("the popup") + 1;
    st[menu].fill = 1;
    println!("menu node {menu}: size {:?}, fill {}", st[menu].size, st[menu].fill);
    assert!(st[menu].size.w > 0.0 && st[menu].size.h > 0.0, "setup: the popup's content is laid out");
    let mut list = DisplayList::new();
    list.set_fills(&[Fill::new(
        Stops::two(Color(200, 0, 0, 255), Color(0, 0, 200, 255)),
        GradShape::Linear { angle: 0.0 },
    )]);
    let mut ov: Overlays<4> = Overlays::default();
    pass::paint_overlaid(&ui, &st, &mut list, &mut ov);
    assert_eq!(ov.len(), 1, "setup: the popup deferred itself");
    let c = cmds(&list);
    let last_pop = c.iter().rposition(|(k, _)| *k == "pop").expect("the scroller clipped");
    let grads: Vec<usize> = c.iter().enumerate().filter(|(_, (k, _))| *k == "grad").map(|(n, _)| n).collect();
    println!("gradients at {grads:?} (want 1, after the scroller's last pop at {last_pop})");
    assert_eq!(grads.len(), 1, "the deferred node's fill did not paint in phase 2");
    assert!(grads[0] > last_pop, "the fill painted inline, not in the overlay phase");
}

/// **`Deferring` must forward every `Painter` method, including the
/// provided ones** — found 2026-09-10 by the M18 spec review.
///
/// `Painter`'s provided bodies exist for *leaf* painters that cannot
/// draw a thing: `line` and `image` are no-ops, `gradient` is a flat
/// fill of its first stop, `clip_bounds` is "cull nothing". For a
/// *wrapper* every one of those is wrong, because the default acts on
/// the wrapper instead of forwarding — so a wrapper that inherits them
/// silently rewrites the frame.
///
/// `Deferring` inherited four. Measured before the fix, on the list
/// below: **four commands in, two out** — `Line` and `Image` dropped,
/// `Gradient` flattened to `Rect`. `Scaled` and `Recording` override all
/// eleven; this one overrode the seven that existed when it was written
/// and never gained T15.2's image, T15.3's line and gradient, or
/// T16.12's `clip_bounds`.
///
/// Compares against the *unwrapped* stream rather than a hard-coded
/// list, so a future command is covered the day it is added — which is
/// the failure mode this test is about.
#[test]
fn deferring_forwards_every_command() {
    use fulgurite::display::{Color, ImageId, Painter, Stops};
    use fulgurite::Point;
    use fulgurite::overlay::Deferring;

    fn paint(p: &mut dyn Painter) {
        p.rect([0.0, 0.0, 10.0, 10.0], Color(1, 2, 3, 255));
        p.line(Point { x: 0.0, y: 0.0 }, Point { x: 9.0, y: 9.0 }, 1.0, Color(9, 9, 9, 255));
        // M82/T82.2: a radial, rounded gradient, so a forward that
        // rebuilt the shape (as `Linear`) or dropped the corner changes
        // the stream.
        p.gradient(
            [0.0, 0.0, 10.0, 10.0],
            Stops::two(Color(10, 0, 0, 255), Color(0, 0, 10, 255)),
            fulgurite::display::GradShape::Radial { center: [0.25, 0.75], radius: 0.5 },
            3.0,
        );
        // M84/T84.2: a frame that is not 0, so a forward that dropped it
        // (`frame: 0`, a still) changes the stream.
        p.image([0.0, 0.0, 10.0, 10.0], ImageId(1), Color(255, 255, 255, 255), 3);
        p.glass(
            [0.0, 0.0, 10.0, 10.0],
            4.0,
            fulgurite::display::Material::FROSTED,
        );
        // M80/T80.1: the required text body, with a line pitch a wrong
        // forward (through `inner.text_weighted`) would drop — and an
        // alignment that is not `Start` (M63/T63.3), which it would drop too.
        p.text_spaced([0.0, 0.0, 40.0, 30.0], "two\nlines", 12.0, 400.0, 24, fulgurite::style::TextAlign::End, Color(4, 5, 6, 255));
        // M63/T63.6: a required method whose colour and offset are its
        // own parameters, so a forward that dropped either (the old
        // hard-coded 30% black, or the drop) changes the stream.
        p.shadow([2.0, 2.0, 30.0, 20.0], 4.0, 6.0, Some(Point { x: -3.0, y: 5.0 }), Color(200, 10, 10, 120));
        // M82/T82.5: a required method, with a transform that is not the
        // identity, so a forward that dropped the path or rebuilt `xf`
        // changes the stream.
        use fulgurite::display::{PathEl, PathPaint};
        p.path(
            &[
                PathEl::Move(Point { x: 1.0, y: 1.0 }),
                PathEl::Quad(Point { x: 5.0, y: 0.0 }, Point { x: 9.0, y: 9.0 }),
                PathEl::Close,
            ],
            [0.5, 0.25, -0.25, 0.5, 3.0, 4.0],
            PathPaint { fill: Color(7, 7, 7, 255), stroke: Color(8, 8, 8, 255), width: 2.0 },
        );
    }

    let mut direct = DisplayList::new();
    paint(&mut direct);

    let mut wrapped = DisplayList::new();
    {
        let mut sink = NoOverlays;
        let mut d = Deferring::new(&mut wrapped, &mut sink);
        paint(&mut d);
    }

    // Assert the setup happened before comparing: two empty lists are
    // equal, and that is the vacuous shape `AGENT.md` names.
    println!("deferring: {} commands in, {} out (want 8)", direct.cmds.len(), wrapped.cmds.len());
    assert_eq!(direct.cmds.len(), 8, "the unwrapped painter dropped something itself");
    // The first command that differs, named, so a forward that keeps the
    // count and drops a field (the line pitch through `text_weighted`)
    // says which command it changed.
    let first = direct.cmds.iter().zip(&wrapped.cmds).position(|(a, b)| a != b);
    assert!(
        direct.cmds == wrapped.cmds,
        "Deferring changed the command stream: {} in, {} out; first difference at {first:?}: {:?} became {:?}",
        direct.cmds.len(),
        wrapped.cmds.len(),
        first.map(|i| direct.cmds[i]),
        first.map(|i| wrapped.cmds[i]),
    );
    // The path's elements live beside the commands (M82/T82.5): equal
    // commands over different elements would be a different picture.
    assert_eq!(direct.paths, wrapped.paths, "Deferring changed the path elements");

    // `clip_bounds` is invisible to the comparison above -- a
    // `DisplayList` has no surface and answers `None` either way, so
    // wrapping one could not show the difference. It needs a painter
    // that answers `Some`, or the fourth missing method stays untested
    // while the test looks thorough.
    struct Surfaced(Option<fulgurite::display::Rect>);
    impl Painter for Surfaced {
        // M82/T82.3: a leaf with no fill table.
        fn fills(&self) -> &[fulgurite::style::Fill] {
            &[]
        }
        fn rect(&mut self, _: fulgurite::display::Rect, _: Color) {}
        fn text_spaced(
            &mut self,
            _: fulgurite::display::Rect,
            _: &str,
            _: f32,
            _: f32,
            _: u8,
            _: fulgurite::style::TextAlign,
            _: Color,
        ) {
        }
        fn rounded_rect(&mut self, _: fulgurite::display::Rect, _: Color, _: f32) {}
        fn shadow(&mut self, _: fulgurite::display::Rect, _: f32, _: f32, _: Option<fulgurite::desc::Point>, _: fulgurite::display::Color) {}
        fn stroked_rect(
            &mut self,
            _: fulgurite::display::Rect,
            _: Color,
            _: f32,
            _: f32,
        ) {
        }
        fn push_clip(&mut self, _: fulgurite::display::Rect) {}
        fn pop_clip(&mut self) {}
        fn path(&mut self, _: &[fulgurite::display::PathEl], _: fulgurite::display::Affine, _: fulgurite::display::PathPaint) {}
        fn clip_bounds(&self) -> Option<fulgurite::display::Rect> {
            self.0
        }
    }

    let want = Some([0.0, 0.0, 800.0, 600.0]);
    let mut surf = Surfaced(want);
    let mut sink = NoOverlays;
    let d = Deferring::new(&mut surf, &mut sink);
    assert_eq!(
        d.clip_bounds(),
        want,
        "Deferring hid the surface bounds, so culling turns off under an overlay pass"
    );
}

/// **`Faded` changes every command's alpha and nothing else** — M63/T63.4,
/// `deferring_forwards_every_command`'s shape for the opacity wrapper
/// (`docs/plan-style-capabilities.md` T63.4's design record).
///
/// Compared **command by command, kind and geometry equal and only the
/// alpha changed**, not on alpha alone, because each of `Painter`'s
/// provided methods inherited is wrong in its own way: an inherited `line`
/// or `image` drops the command, `gradient` becomes a `RoundedRect` at the
/// right alpha, `glass` a `RoundedRect` at `GLASS_FALLBACK_ALPHA`, `shader`
/// a clip. Two commands pass **unchanged** by design (the backdrop filter,
/// and the shader bracket), and are held to that.
#[test]
fn faded_changes_only_the_alpha_of_every_command() {
    use fulgurite::display::{mul_alpha, Color, Faded, ImageId, Material, PathEl, PathPaint, Painter, Stops};
    use fulgurite::Point;

    fn paint(p: &mut dyn Painter) {
        p.rect([0.0, 0.0, 10.0, 10.0], Color(1, 2, 3, 255));
        p.rounded_rect([1.0, 1.0, 11.0, 11.0], Color(4, 5, 6, 200), 3.0);
        p.stroked_rect([2.0, 2.0, 12.0, 12.0], Color(7, 8, 9, 255), 2.0, 1.5);
        p.text_spaced([0.0, 0.0, 40.0, 30.0], "two\nlines", 12.0, 400.0, 24, fulgurite::style::TextAlign::End, Color(4, 5, 6, 255));
        // The two provided text bodies, which reach `text_spaced`.
        p.text([0.0, 0.0, 40.0, 30.0], "plain", 12.0, Color(10, 11, 12, 255));
        p.text_weighted([0.0, 0.0, 40.0, 30.0], "bold", 12.0, 700.0, Color(13, 14, 15, 99));
        p.shadow([2.0, 2.0, 30.0, 20.0], 4.0, 6.0, Some(Point { x: -3.0, y: 5.0 }), Color(200, 10, 10, 120));
        p.line(Point { x: 0.0, y: 0.0 }, Point { x: 9.0, y: 9.0 }, 1.0, Color(9, 9, 9, 255));
        p.gradient(
            [0.0, 0.0, 10.0, 10.0],
            Stops::two(Color(10, 0, 0, 255), Color(0, 0, 10, 77)),
            fulgurite::display::GradShape::Radial { center: [0.25, 0.75], radius: 0.5 },
            3.0,
        );
        p.image([0.0, 0.0, 10.0, 10.0], ImageId(1), Color(255, 255, 255, 255), 3);
        p.path(
            &[
                PathEl::Move(Point { x: 1.0, y: 1.0 }),
                PathEl::Quad(Point { x: 5.0, y: 0.0 }, Point { x: 9.0, y: 9.0 }),
                PathEl::Close,
            ],
            [0.5, 0.25, -0.25, 0.5, 3.0, 4.0],
            PathPaint { fill: Color(7, 7, 7, 255), stroke: Color(8, 8, 8, 180), width: 2.0 },
        );
        p.push_clip([0.0, 0.0, 5.0, 5.0]);
        p.glass([0.0, 0.0, 10.0, 10.0], 4.0, Material::FROSTED);
        p.pop_clip();
        #[cfg(feature = "shader")]
        {
            p.shader([0.0, 0.0, 10.0, 10.0], fulgurite::ShaderId(2), &[1, 2, 3, 4]);
            p.rect([0.0, 0.0, 10.0, 10.0], Color(20, 21, 22, 255));
            p.shader_end();
        }
    }

    /// The command's kind, and every alpha it carries, in order.
    fn alphas(c: &Cmd) -> (&'static str, Vec<u8>) {
        match c {
            Cmd::Rect { color, .. } => ("rect", vec![color.3]),
            Cmd::RoundedRect { color, .. } => ("rounded_rect", vec![color.3]),
            Cmd::StrokedRect { color, .. } => ("stroked_rect", vec![color.3]),
            Cmd::Text { color, .. } => ("text", vec![color.3]),
            Cmd::Shadow { color, .. } => ("shadow", vec![color.3]),
            Cmd::Line { color, .. } => ("line", vec![color.3]),
            Cmd::Gradient { stops, .. } => ("gradient", stops.color[..stops.len as usize].iter().map(|c| c.3).collect()),
            Cmd::Image { tint, .. } => ("image", vec![tint.3]),
            Cmd::Path { fill, stroke, .. } => ("path", vec![fill.3, stroke.3]),
            Cmd::Glass { .. } => ("glass", vec![]),
            Cmd::PushClip { .. } => ("push_clip", vec![]),
            Cmd::PopClip => ("pop_clip", vec![]),
            #[cfg(feature = "shader")]
            Cmd::Shader { .. } => ("shader", vec![]),
            #[cfg(feature = "shader")]
            Cmd::ShaderEnd => ("shader_end", vec![]),
        }
    }
    /// The command with every alpha set to 0: what must not change.
    fn without_alpha(c: &Cmd) -> Cmd {
        let z = |c: Color| Color(c.0, c.1, c.2, 0);
        let mut c = *c;
        match &mut c {
            Cmd::Rect { color, .. }
            | Cmd::RoundedRect { color, .. }
            | Cmd::StrokedRect { color, .. }
            | Cmd::Text { color, .. }
            | Cmd::Shadow { color, .. }
            | Cmd::Line { color, .. } => *color = z(*color),
            Cmd::Gradient { stops, .. } => stops.color.iter_mut().for_each(|c| *c = z(*c)),
            Cmd::Image { tint, .. } => *tint = z(*tint),
            Cmd::Path { fill, stroke, .. } => {
                *fill = z(*fill);
                *stroke = z(*stroke);
            }
            _ => {}
        }
        c
    }

    let mut direct = DisplayList::new();
    paint(&mut direct);
    // Fade 127 is alpha 128, `opacity: 0.5` (`style::fade_of_ratio`).
    let fade = fulgurite::style::fade_of_ratio(0.5);
    let mut faded = DisplayList::new();
    paint(&mut Faded::new(&mut faded, fade));

    let want = 14 + if cfg!(feature = "shader") { 3 } else { 0 };
    println!("faded at {fade}: {} commands in, {} out (want {want})", direct.cmds.len(), faded.cmds.len());
    assert_eq!(direct.cmds.len(), want, "setup: the unwrapped painter dropped something itself");
    let kinds = |l: &DisplayList| l.cmds.iter().map(|c| alphas(c).0).collect::<Vec<_>>();
    assert_eq!(kinds(&direct), kinds(&faded), "Faded changed which commands were painted");
    let mut moved = 0;
    for (k, (a, b)) in direct.cmds.iter().zip(&faded.cmds).enumerate() {
        let (kind, before) = alphas(a);
        assert_eq!(
            without_alpha(a),
            without_alpha(b),
            "command {k} ({kind}): Faded changed more than its alpha: {a:?} became {b:?}"
        );
        let after = alphas(b).1;
        let expect: Vec<u8> = before.iter().map(|&x| mul_alpha(x, 255 - fade)).collect();
        println!("  {kind:<13} alpha {before:?} -> {after:?} (want {expect:?})");
        assert_eq!(after, expect, "command {k} ({kind}) was not faded to {expect:?}");
        moved += before.len();
    }
    assert_eq!(direct.paths, faded.paths, "Faded changed the path elements");
    #[cfg(feature = "shader")]
    assert_eq!(direct.uniforms, faded.uniforms, "Faded changed the shader's uniforms");
    // The gate must be able to see a fade at all: every colour in the stream.
    println!("{moved} alphas checked");
    assert!(moved >= 13, "setup: only {moved} alphas were compared (bound 13)");

    // Nested, the alphas multiply: 0.5 inside 0.5 is 64 (±1/255), the
    // design record's figure.
    let mut nested = DisplayList::new();
    {
        let mut outer = Faded::new(&mut nested, fade);
        let mut inner = Faded::new(&mut outer, fade);
        inner.rect([0.0, 0.0, 1.0, 1.0], Color(1, 2, 3, 255));
    }
    let Cmd::Rect { color, .. } = nested.cmds[0] else { panic!("no rect") };
    println!("0.5 inside 0.5: alpha {} (want 64 ± 1)", color.3);
    assert!(color.3.abs_diff(64) <= 1, "nested fades did not multiply: alpha {}", color.3);
}

/// **`Faded` forwards what is not a colour** — M63/T63.4: the surface
/// bounds a container culls against, a deferral (with its fade composed),
/// and the arena origin a deferral is recorded with. A `DisplayList` and a
/// command stream cannot show any of the three, so each is asked of a
/// painter that answers. Each one inherited is a gate of its own here:
/// `clip_bounds` answers `None` and a viewport culls nothing; `defer`
/// refuses and the overlay list stays empty; `in_arena` is lost and an
/// item's deferral is recorded with no arena origin.
#[test]
fn faded_forwards_bounds_deferral_and_arena_origin() {
    use fulgurite::display::{compose_fades, Faded, Painter};
    use fulgurite::overlay::Deferring;

    let bounds = Some([0.0, 0.0, 800.0, 600.0]);
    let mut list = DisplayList::new();
    list.set_bounds(bounds);
    assert_eq!(Faded::new(&mut list, 127).clip_bounds(), bounds, "Faded hid the surface bounds, so culling turns off under an opacity");

    let mut sink: Overlays<4> = Overlays::default();
    {
        let mut d = Deferring::new(&mut list, &mut sink);
        let mut f = Faded::new(&mut d, 127);
        assert!(f.defer(7, 0), "Faded refused a deferral, so a popup in a faded subtree paints inline");
        f.in_arena(Some((3, 11)));
        assert!(f.defer(1, 64), "Faded refused an arena item's deferral");
        f.in_arena(None);
    }
    println!("deferred: {:?} and {:?}", sink.entry(0), sink.entry(1));
    assert_eq!(sink.len(), 2);
    let (a, b) = (sink.entry(0), sink.entry(1));
    assert_eq!((a.node, a.inner), (7, None));
    // The fade is kept only where the build applies one (the opt-in
    // `opacity`); elsewhere the overlay phase must not fade at all.
    let (want_a, want_b) =
        if fulgurite::ops::HONOURS_OPACITY { (127, compose_fades(127, 64)) } else { (0, 0) };
    println!("fades kept: {} and {} (want {want_a} and {want_b}, opacity applied: {})", a.fade, b.fade, fulgurite::ops::HONOURS_OPACITY);
    assert_eq!(a.fade, want_a, "the deferral lost the fade it was made under");
    assert_eq!(b.fade, want_b, "the deferral's fade was not composed with the wrapper's");
    assert_eq!(
        (b.node, b.inner),
        (3, Some(fulgurite::Inner { row: 11, node: 1 })),
        "Faded lost the arena origin, so an item's popup is recorded with an item-local index"
    );
}

/// **The other two wrappers forward the line pitch** — M80/T80.1,
/// `docs/plan-iced-roadmap.md` §2.2's "same shape of check".
///
/// `Scaled` and `Recording` each hold the one text body now
/// (`text_spaced`); `text_weighted` reaches it through `Painter`'s
/// provided forward. A body that forwarded `0`, or forwarded through
/// `inner.text_weighted`, would compile and paint every run at the face's
/// spacing; this reads the byte off the inner list. **And the alignment**
/// (M63/T63.3), the second byte of the same body: *injection*, either
/// forwarding `Start`: "Scaled did not forward the alignment", "Recording
/// did not forward the alignment".
#[test]
fn scaled_and_recording_forward_the_line_height() {
    use fulgurite::display::{Cmd, Color, Painter, Scaled};
    use fulgurite::retain::{Incremental, Recording};

    fn pitch_of(list: &DisplayList) -> (usize, u8, fulgurite::style::TextAlign) {
        let (lh, align) = list
            .cmds
            .iter()
            .find_map(|c| match c {
                Cmd::Text { line_height, align, .. } => Some((*line_height, *align)),
                _ => None,
            })
            .expect("no text command reached the inner list");
        (list.cmds.len(), lh, align)
    }
    let run = |p: &mut dyn Painter| {
        p.text_spaced([1.0, 2.0, 41.0, 32.0], "two\nlines", 12.0, 400.0, 24, fulgurite::style::TextAlign::End, Color(4, 5, 6, 255));
    };

    let mut list = DisplayList::new();
    run(&mut Scaled::new(&mut list, 2.0));
    let (n, lh, align) = pitch_of(&list);
    let size = match list.cmds[0] {
        Cmd::Text { size, .. } => size,
        _ => unreachable!(),
    };
    println!("Scaled at 2.0: {n} command(s), line_height {lh} (want 24), size {size} (want 24)");
    assert_eq!(n, 1, "Scaled dropped or split the run");
    assert_eq!(size, 24.0, "Scaled did not scale the size, so the setup is not a scaled run");
    assert_eq!(lh, 24, "Scaled did not forward the line pitch (a ratio: unscaled)");
    // M63/T63.3: the alignment, which the placer applies in the scaled rect.
    println!("Scaled at 2.0: align {align:?} (want End)");
    assert_eq!(align, fulgurite::style::TextAlign::End, "Scaled did not forward the alignment");

    let mut list = DisplayList::new();
    let mut ret = Incremental::default();
    run(&mut Recording::new(&mut list, &mut ret));
    let (n, lh, align) = pitch_of(&list);
    println!("Recording: {n} command(s), line_height {lh} (want 24), align {align:?} (want End)");
    assert_eq!(n, 1, "Recording dropped or split the run");
    assert_eq!(lh, 24, "Recording did not forward the line pitch");
    assert_eq!(align, fulgurite::style::TextAlign::End, "Recording did not forward the alignment");
}

/// **`Scaled` and `Recording` forward a shadow's colour and offset** —
/// M63/T63.6, the same shape of check as the line pitch above.
/// `Painter::shadow` is required, so a wrapper that drops either compiles
/// only by passing something else: the drop (`None`) or the old 30% black.
/// This reads both off the inner list, and that `Scaled` scales the offset
/// with the rect while leaving the drop to the list it wraps.
#[test]
fn scaled_and_recording_forward_the_shadows_colour_and_offset() {
    use fulgurite::display::{shadow_drop, Cmd, Color, Painter, Scaled, SHADOW_COLOR};
    use fulgurite::retain::{Incremental, Recording};
    use fulgurite::Point;

    const RED: Color = Color(200, 10, 10, 120);
    fn shadow_of(list: &DisplayList) -> ([f32; 4], Color, f32) {
        assert_eq!(list.cmds.len(), 1, "the wrapper dropped or split the shadow");
        match list.cmds[0] {
            Cmd::Shadow { rect, color, spread, .. } => (rect, color, spread),
            ref c => panic!("not a shadow: {c:?}"),
        }
    }
    let rect = [10.0, 20.0, 50.0, 60.0];
    let off = Some(Point { x: -3.0, y: 5.0 });
    let run = |p: &mut dyn Painter, offset: Option<Point>| p.shadow(rect, 4.0, 6.0, offset, RED);

    let mut list = DisplayList::new();
    run(&mut Scaled::new(&mut list, 2.0), off);
    let (r, c, spread) = shadow_of(&list);
    println!("Scaled at 2.0: rect {r:?} (want [14, 50, 94, 130]), colour {c:?}, spread {spread}");
    assert_eq!(spread, 12.0, "setup: Scaled did not scale the spread, so this is not a scaled shadow");
    assert_eq!(c, RED, "Scaled did not forward the shadow's colour");
    assert_eq!(r, [14.0, 50.0, 94.0, 130.0], "Scaled did not move the shadow by its offset, scaled");
    // **The drop is the list's, from the spread it was handed.** A spread
    // of 7 at 1.5x is a case where dropping the logical spread and then
    // scaling (`7 × 0.35 × 1.5`) is not the same `f32` as dropping the
    // scaled one (`10.5 × 0.35`), which is what every shadow did before
    // the offset existed: at 2x the two agree and the check could not tell.
    let mut list = DisplayList::new();
    // At y = 0, so the top edge is the drop itself and no addition
    // rounds the difference away.
    Scaled::new(&mut list, 1.5).shadow([10.0, 0.0, 50.0, 40.0], 4.0, 7.0, None, RED);
    let (r, _, _) = shadow_of(&list);
    let want = shadow_drop([15.0, 0.0, 75.0, 60.0], 10.5, None);
    let before = 7.0f32 * 0.35 * 1.5;
    println!("Scaled at 1.5, the drop: rect {r:?} (want {want:?}; dropped before scaling, the top would be {before:?})");
    assert_ne!(before, want[1], "setup: the two ways of dropping agree here, so this cannot tell them apart");
    assert_eq!(r, want, "Scaled did not leave the drop to the list, from the scaled spread");

    let mut list = DisplayList::new();
    let mut ret = Incremental::default();
    run(&mut Recording::new(&mut list, &mut ret), off);
    let (r, c, _) = shadow_of(&list);
    println!("Recording: rect {r:?} (want [7, 25, 47, 65]), colour {c:?}");
    assert_eq!(c, RED, "Recording did not forward the shadow's colour");
    assert_ne!(c, SHADOW_COLOR);
    assert_eq!(r, [7.0, 25.0, 47.0, 65.0], "Recording did not forward the shadow's offset");
}

// ---- M24/T24.2: activation inside an overlay -------------------------

/// A click on a widget *inside* an open overlay must reach the
/// application.
///
/// It could not until 2026-09-14, and the dismissal tests above did not
/// see it because they asserted the popup **stayed open**, never that
/// anything inside it fired. `dispatch_overlaid` hit-tested with the
/// overlays on top, offered the result to `on_event`, and then fell
/// through to `dispatch` — which hit-tests *plainly*, and the ordinary
/// walk cannot reach an out-of-flow child: a container rejects a point
/// outside its own rect long before it gets there. So the hit that had
/// just been found was thrown away and recomputed as `None`.
///
/// The comment at that fall-through read "fall through to activation on
/// the overlay's node", which is what it was for and not what it did.
mod overlay_activation {
    use super::*;
    use fulgurite::event::InputState;
    use fulgurite::{Event, EventCtx};

    #[derive(StaticTree, Default)]
    #[widget(column, spacing = 0.0)]
    struct Panel {
        #[widget_id("row")]
        row: fulgurite_widgets::ops::Button<App>,
    }

    #[derive(StaticTree, Default)]
    #[widget(column, spacing = 0.0)]
    struct Ui {
        #[widget_id("head")]
        head: fulgurite_widgets::ops::Fixed,
        #[widget_id("pop")]
        pop: Popup<Panel>,
    }

    #[derive(fulgurite::App, Default)]
    struct App {
        #[tree]
        ui: Ui,
        popped: u32,
    }

    #[test]
    fn a_click_inside_an_open_overlay_reaches_the_handler() {
        let mut a = App::default();
        a.ui.pop.open = true;
        a.ui.pop.anchor = fulgurite_widgets::Anchor::Below;
        a.ui.pop.content.row.label = "pick";
        a.ui.pop.content.row.on_click = Some(|s: &mut App, _: &EventCtx| s.popped += 1);

        let sheet = [
            fulgurite::style::Rule::new(
                fulgurite::style::Selector::Id("head"),
                fulgurite::style::Patch::new()
                    .width(fulgurite::style::Length::Fixed(80.0))
                    .height(fulgurite::style::Length::Fixed(20.0)),
            ),
            fulgurite::style::Rule::new(
                fulgurite::style::Selector::Id("row"),
                fulgurite::style::Patch::new()
                    .width(fulgurite::style::Length::Fixed(80.0))
                    .height(fulgurite::style::Length::Fixed(20.0)),
            ),
        ];
        let mut sty = vec![fulgurite::Style::default(); Ui::NODE_COUNT];
        fulgurite::style::cascade_deep(&mut a.ui, fulgurite::style::Stylesheet::new(&sheet), &mut sty);
        let mut st = [NodeState::default(); Ui::NODE_COUNT];
        pass::layout(&mut a.ui, &sty, &mut st, VIEW);
        let mut list = DisplayList::new();
        let mut ov: Overlays<4> = Overlays::default();
        pass::paint_overlaid(&a.ui, &st, &mut list, &mut ov);

        assert!(!ov.is_empty(), "setup: paint registered no overlay");
        // The *button* inside the panel inside the popup — the node a
        // person clicks, two levels below the overlay's root.
        let row = fulgurite::style::index_of_wid(<Ui as Widget>::SUB_TABLE, "row")
            .expect("the row node");
        let c = st[row];
        assert!(c.size.w > 0.0 && c.size.h > 0.0, "setup: the overlay content has no area");
        let (x, y) = (c.pos.x + c.size.w / 2.0, c.pos.y + c.size.h / 2.0);
        // **The premise.** If the ordinary walk can already find this
        // point then the overlay path is not being exercised and a pass
        // means nothing — the shape `docs/plan-select.md` and AGENT.md
        // both call "the setup silently did not happen".
        assert!(
            pass::hit_test(&a.ui, &st, x, y).is_none(),
            "setup: the plain walk finds ({x}, {y}) on its own, so this test \
             would pass with the overlay routing removed"
        );
        assert!(
            pass::hit_test_overlaid(&a.ui, &st, &ov, x, y).is_some(),
            "setup: not even the overlay walk finds the content"
        );

        let mut input = InputState::default();
        pass::dispatch_overlaid(&mut a, &sty, &mut st, &mut input, &ov, &Event::down(x, y));
        let handled =
            pass::dispatch_overlaid(&mut a, &sty, &mut st, &mut input, &ov, &Event::up(x, y));
        assert!(handled, "the release was not handled");
        assert_eq!(a.popped, 1, "the overlay content's handler never ran");
    }
}
