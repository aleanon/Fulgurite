//! **The tree a window hands its platform adapter** — M54/T54.2
//! (`docs/plan-a11y-platform.md` §2.2, R15-F1).
//!
//! What `Win` sends on `InitialTreeRequested` and after each frame is
//! `Session::a11y_tree` of a session booted from a `Program` — the same
//! `Local::from_program` the window builds. Two things are checked
//! without a window:
//!
//! - **every visible node of the table is in it**, under one window node
//!   named by the program's title (a root-only tree would announce an
//!   empty window);
//! - **bounds are physical**: at scale 2.0 a button's box is twice its
//!   logical one. A platform places a highlight in the window's physical
//!   pixels, so an unscaled tree puts it in the wrong place.
#![cfg(feature = "a11y")]

use fulgurite::observe::{accesskit::Role, WINDOW_NODE};
use fulgurite::prelude::*;
use fulgurite::widget::Widget;
use fulgurite_shell::program::application;
use fulgurite_shell::session::{Crashing, Local, Session};
use fulgurite_widgets::prelude::*;

#[derive(StaticTree, Default)]
#[widget(column, spacing = 8.0)]
struct Ui {
    title: Label<String>,
    #[widget_id("save")]
    save: Button<App, String>,
    #[widget_id("agree")]
    agree: CheckBox<App>,
    /// Never shown: an absent branch is hidden, not dropped.
    extra: Option<Label<String>>,
}

#[derive(fulgurite::App, Default)]
struct App {
    #[tree]
    ui: Ui,
}

fn boot() -> App {
    let mut a = App::default();
    a.ui.title.set("A form".into());
    a.ui.save.label = "Save".into();
    a
}

fn session(scale: f32) -> Local<App, Crashing> {
    let program = application(boot).title("A11y tree").size(320, 200);
    let mut s = Local::from_program(program, Crashing);
    fulgurite_shell::fonts::lend(&mut s);
    s.set_scale(scale);
    s.resize((320.0 * scale) as u32, (200.0 * scale) as u32);
    s.frame(0.0, (320.0 * scale) as u32, (200.0 * scale) as u32);
    s
}

#[test]
fn the_tree_holds_every_visible_node_under_a_named_window() {
    let s = session(1.0);
    let tree = s.a11y_tree().expect("an a11y build's session builds a tree").update;
    let table = <Ui as Widget>::SUB_TABLE.len();
    let visible = s.host.states.iter().filter(|st| st.size.w > 0.0 && st.size.h > 0.0).count();
    let emitted: Vec<_> = tree.nodes.iter().filter(|(id, _)| *id != WINDOW_NODE).collect();
    let shown = emitted.iter().filter(|(_, n)| !n.is_hidden()).count();
    println!(
        "tree: {} table nodes emitted ({shown} shown) / table {table} ({visible} visible), plus the window",
        emitted.len()
    );
    assert_eq!(emitted.len(), table, "the tree does not hold every table node");
    assert_eq!(shown, visible, "the tree shows {shown} nodes, the frame {visible}");
    let (_, window) = tree.nodes.iter().find(|(id, _)| *id == WINDOW_NODE).expect("no window node");
    println!("window: role {:?}, label {:?}, root {:?}", window.role(), window.label(), tree.tree.as_ref().map(|t| t.root));
    assert_eq!(window.role(), Role::Window);
    assert_eq!(window.label(), Some("A11y tree"));
    assert_eq!(tree.tree.map(|t| t.root), Some(WINDOW_NODE), "the window is not the tree's root");
    let buttons = emitted.iter().filter(|(_, n)| n.role() == Role::Button).count();
    assert_eq!(buttons, 1, "setup: the form's one button is not a Button");
}

#[test]
fn bounds_are_in_physical_pixels() {
    let save = fulgurite::style::index_of_wid(<Ui as Widget>::SUB_TABLE, "save").unwrap();
    // The same session's logical box: text is measured at the device
    // scale, so a 1.0 session's box is not the one to double.
    let two = session(2.0);
    let logical = two.host.states[save];
    let b = two
        .a11y_tree()
        .unwrap()
        .update
        .nodes
        .iter()
        .find(|(id, _)| id.0 == save as u64 + 1)
        .and_then(|(_, n)| n.bounds())
        .expect("the button has no bounds");
    let (w, h) = (b.x1 - b.x0, b.y1 - b.y0);
    println!(
        "button at scale 2.0: {w:.1} x {h:.1} at ({:.1}, {:.1}); logical {:.1} x {:.1} at ({:.1}, {:.1})",
        b.x0, b.y0, logical.size.w, logical.size.h, logical.pos.x, logical.pos.y
    );
    assert!(logical.size.w > 0.0, "setup: the button was not laid out");
    assert!((w - 2.0 * logical.size.w as f64).abs() < 0.5, "width {w} is not twice {}", logical.size.w);
    assert!((h - 2.0 * logical.size.h as f64).abs() < 0.5, "height {h} is not twice {}", logical.size.h);
    assert!((b.x0 - 2.0 * logical.pos.x as f64).abs() < 0.5, "x {} is not twice {}", b.x0, logical.pos.x);
}

// ---- a scroll view: M92/T92.96, R-g-close-35 -----------------------------

/// Twelve 40 px rows in a scroller a 200 px window holds five of.
#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct Rows {
    #[widget_id("r0")]
    r0: Label<String>,
    r1: Label<String>,
    r2: Label<String>,
    r3: Label<String>,
    r4: Label<String>,
    r5: Label<String>,
    r6: Label<String>,
    r7: Label<String>,
    r8: Label<String>,
    r9: Label<String>,
    r10: Label<String>,
    #[widget_id("r11")]
    r11: Label<String>,
}

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct Page {
    #[widget_id("list")]
    list: ScrollView<Rows>,
}

#[derive(fulgurite::App, Default)]
struct Scroller {
    #[tree]
    ui: Page,
}

const ROWS_40: &[fulgurite::style::Rule] = &[fulgurite::style::Rule::new(
    fulgurite::style::Selector::Kind("label"),
    fulgurite::style::Patch::new().height(fulgurite::style::Length::Fixed(40.0)),
)];

fn scroller() -> Local<Scroller, Crashing> {
    let program = application(|| {
        let mut a = Scroller::default();
        let rows = &mut a.ui.list.content;
        for (k, l) in [
            &mut rows.r0, &mut rows.r1, &mut rows.r2, &mut rows.r3, &mut rows.r4, &mut rows.r5,
            &mut rows.r6, &mut rows.r7, &mut rows.r8, &mut rows.r9, &mut rows.r10, &mut rows.r11,
        ]
        .into_iter()
        .enumerate()
        {
            l.set(format!("row {k}"));
        }
        a
    })
    .title("Scroller")
    .size(320, 200)
    .style(ROWS_40);
    let mut s = Local::from_program(program, Crashing);
    fulgurite_shell::fonts::lend(&mut s);
    s.frame(0.0, 320, 200);
    s.frame(0.0, 320, 200);
    s
}

/// **A scroll view tells a reader what it clips, where it is, and how to
/// move it** — M92/T92.96, R-g-close-35. It published a role and nothing
/// else: no clip, no offset, no scroll action, and a row scrolled out of
/// view was in the tree at bounds below the window, unhidden, so a screen
/// reader read it out and could not scroll to it.
///
/// Read through the window's own path: `Session::a11y_tree`, and the
/// request mapped by the adapter's `action_of` and routed by
/// `Session::a11y_action`.
#[test]
fn a_scroll_view_publishes_its_clip_offset_and_scroll_actions() {
    use fulgurite::observe::accesskit::{Action as Ak, ActionRequest, NodeId, TreeId};
    let table = <Page as Widget>::SUB_TABLE;
    let id = |wid: &str| fulgurite::style::index_of_wid(table, wid).unwrap() as u64 + 1;
    let (list, first, last) = (id("list"), id("r0"), id("r11"));
    let mut s = scroller();
    let read = |s: &Local<Scroller, Crashing>, n: u64| {
        let t = s.a11y_tree().unwrap().update;
        t.nodes.into_iter().find(|(k, _)| k.0 == n).map(|(_, n)| n).expect("node in the tree")
    };
    let view = read(&s, list);
    let (lo, hi) = (read(&s, first).is_hidden(), read(&s, last).is_hidden());
    println!(
        "scroll view: clips {}, scroll_y {:?} of {:?}..{:?}, ScrollDown {}, ScrollUp {}; row 0 hidden {lo}, row 11 hidden {hi}",
        view.clips_children(),
        view.scroll_y(),
        view.scroll_y_min(),
        view.scroll_y_max(),
        view.supports_action(Ak::ScrollDown),
        view.supports_action(Ak::ScrollUp)
    );
    assert!(s.host.states[list as usize - 1].size.h > 0.0, "setup: the scroll view was not laid out");
    assert!(view.clips_children(), "the scroll view does not say it clips");
    assert!(view.scroll_y_max().is_some_and(|m| m > 0.0), "the scroll view publishes no scroll range");
    assert!(view.supports_action(Ak::ScrollDown) && !view.supports_action(Ak::ScrollUp), "at the top: down, not up");
    assert!(!lo && hi, "row 0 is on screen and row 11 is scrolled out: hidden {lo} / {hi}, want false / true");

    let req = ActionRequest { action: Ak::ScrollDown, target_tree: TreeId::ROOT, target_node: NodeId(list), data: None };
    let (target, action) = fulgurite_winit::a11y::action_of(&req).expect("ScrollDown maps to an action");
    let routed = s.a11y_action(target, action);
    s.frame(0.0, 320, 200);
    let after = read(&s, list);
    println!(
        "after ScrollDown: routed {routed}, scroll_y {:?}; row 0 hidden {}, ScrollUp {}",
        after.scroll_y(),
        read(&s, first).is_hidden(),
        after.supports_action(Ak::ScrollUp)
    );
    assert!(routed, "the scroll request was not routed");
    assert!(after.scroll_y().is_some_and(|y| y > 0.0), "a reader's ScrollDown did not scroll");
    assert!(after.supports_action(Ak::ScrollUp), "scrolled down, the view does not offer ScrollUp");
}

// ---- a repeater's rows: M92/T92.96, R-g-close-36 -------------------------

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct RowsUi {
    #[widget_id("rows")]
    rows: Repeat<Slider, ()>,
    #[widget_id("buttons")]
    buttons: Repeat<Button<RowsApp, String>, ()>,
}

#[derive(fulgurite::App, Default)]
struct RowsApp {
    #[tree]
    ui: RowsUi,
    clicks: u32,
}

fn button_row(b: &mut Button<RowsApp, String>, i: usize, _: &()) {
    b.label = format!("button {i}");
    b.on_click = Some(|a: &mut RowsApp, _| a.clicks += 1);
}

fn slider_row(s: &mut Slider, i: usize, _: &()) {
    s.set_label(if i == 0 { "first" } else { "second" });
}

const ROW_SHEET: &[fulgurite::style::Rule] = &[
    fulgurite::style::Rule::new(
        fulgurite::style::Selector::Id("rows"),
        fulgurite::style::Patch::new()
            .width(fulgurite::style::Length::Fixed(200.0))
            .height(fulgurite::style::Length::Fixed(80.0)),
    ),
    fulgurite::style::Rule::new(
        fulgurite::style::Selector::Id("buttons"),
        fulgurite::style::Patch::new()
            .width(fulgurite::style::Length::Fixed(200.0))
            .height(fulgurite::style::Length::Fixed(80.0)),
    ),
];

/// **Every action a row's control advertises is routed** — M92/T92.96,
/// R-g-close-36. `Session::a11y_action` routes an id inside an arena only
/// as a click at its centre, so a slider in a repeater row advertised
/// `Increment`, `Decrement`, `SetValue` and `Focus` and the window
/// answered `false` to every one: a screen reader said the control could
/// be adjusted, and it could not. A row's control is not a table node, so
/// there is no address an action could be delivered to; what the window
/// can do for it (a click at its centre, a secondary press there for a
/// context menu) is all it may advertise.
///
/// Each advertised action of each row node is sent through the adapter's
/// mapping and `Session::a11y_action`, and must be routed. A row's button
/// keeps its click, which is routed, so the check is not vacuous.
#[test]
fn every_action_a_rows_control_advertises_is_routed() {
    use fulgurite::observe::accesskit::{Action as Ak, ActionData, ActionRequest, NodeId, TreeId};
    const ALL: [Ak; 12] = [
        Ak::Click,
        Ak::Increment,
        Ak::Decrement,
        Ak::SetValue,
        Ak::Expand,
        Ak::Collapse,
        Ak::Focus,
        Ak::ShowContextMenu,
        Ak::ScrollDown,
        Ak::ScrollUp,
        Ak::ScrollRight,
        Ak::ScrollLeft,
    ];
    let program = application(|| {
        let mut a = RowsApp::default();
        a.ui.rows = Repeat::new(2, 40.0, slider_row);
        a.ui.buttons = Repeat::new(2, 40.0, button_row);
        a
    })
    .title("Rows")
    .size(320, 200)
    .style(ROW_SHEET);
    let mut s = Local::from_program(program, Crashing);
    fulgurite_shell::fonts::lend(&mut s);
    s.frame(0.0, 320, 200);
    s.frame(0.0, 320, 200);
    let tree = s.a11y_tree().unwrap().update;
    let rows: Vec<(u64, Vec<Ak>)> = tree
        .nodes
        .iter()
        .filter(|(id, n)| {
            use fulgurite::observe::accesskit::Role;
            id.0 & (1 << 63) != 0 && matches!(n.role(), Role::Slider | Role::Button)
        })
        .map(|(id, n)| (id.0, ALL.iter().copied().filter(|a| n.supports_action(*a)).collect()))
        .collect();
    println!(
        "row controls: {} (setup: 2 sliders, 2 buttons), advertising {:?}",
        rows.len(),
        rows.iter().map(|r| &r.1).collect::<Vec<_>>()
    );
    assert_eq!(rows.len(), 4, "setup: the rows' sliders and buttons are not in the tree");
    let mut dropped = Vec::new();
    let mut routed = 0;
    for (id, actions) in &rows {
        for a in actions {
            let data = (*a == Ak::SetValue).then_some(ActionData::NumericValue(0.5));
            let req = ActionRequest { action: *a, target_tree: TreeId::ROOT, target_node: NodeId(*id), data };
            let ok = fulgurite_winit::a11y::action_of(&req).is_some_and(|(t, act)| s.a11y_action(t, act));
            s.frame(0.0, 320, 200);
            if ok {
                routed += 1;
            } else {
                dropped.push(format!("{id:#x} {a:?}"));
            }
        }
    }
    let clicks = s.host.app.clicks;
    println!(
        "advertised on rows: {} actions, routed {routed}; dropped {dropped:?} (bound: none); the row buttons' handler ran {clicks} times",
        routed + dropped.len()
    );
    assert!(routed >= 2 && clicks >= 2, "setup: a row's click was not routed, or ran no handler");
    assert!(dropped.is_empty(), "a row's control advertises what the window cannot route: {dropped:?}");
}
