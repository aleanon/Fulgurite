//! **Every path that dispatches marks what it consumed** — M96/T96.1
//! (`docs/plan-review-fixes-c2108d4e.md`, R-j-frame-1, R-j-frame-4).
//!
//! A node that consumes an event may have changed what its layout
//! resolves, so a bounded host must lay it out again; one whose consumer
//! goes unmarked paints last frame's look under `Boundaries` and is right
//! under `Everything`. Two paths did not mark:
//!
//! - M95/T95.10's re-hover, the move a still pointer owes content that
//!   scrolled under it, discarded `dispatch_now`'s answer, so a
//!   repeater's `:hovered` row look stayed on the row that scrolled away
//!   (R-j-frame-1, a regression from T95.10).
//! - the visibility delivery marked the nodes *appended* since it began,
//!   and the consumed set is de-duplicated and holds eight: a ninth
//!   watched node that flipped in the same frame was never marked
//!   (R-j-frame-4).
//!
//! The parsed source index (`tools/source-index/tests/dispatch_answers.rs`,
//! in `just scans`, M98/T98.10) holds the family mechanically: every call
//! that dispatches consumes its answer in a listed shape, and nothing
//! outside the pass reads the set's length as a mark. This file shows
//! each path's consequence, the look by its colour under both strategies
//! and, with `--features shadow-oracle` (`just dev-shape`), through the
//! shadow oracle under `Boundaries`.

use fulgurite::desc::{NodeDesc, NO_PARENT};
use fulgurite::display::{Cmd, Color};
use fulgurite::event::{EventCtx, Handlers, NodeSel};
use fulgurite::invalidate::{Boundaries, Everything, Invalidation};
use fulgurite::repeat::Repeat;
use fulgurite::retain::Incremental;
use fulgurite::style::{Complex, Length, Patch, Rule, Selector, Simple, StateSet, Stylesheet};
use fulgurite::widget::Node;
use fulgurite::{App as DeriveApp, Event, StaticTree, Widget};
use fulgurite::{Constraints, LayoutCx, NodeState, Size, Style};
use fulgurite_shell::Host;
use fulgurite_widgets::ops::{Label, Spacer};
use fulgurite_widgets::ScrollView;

// ---- the re-hover (R-j-frame-1) ---------------------------------------

#[derive(StaticTree, Default)]
#[widget(row, spacing = 0.0)]
#[widget_class("row")]
struct Row {
    cell: Label<String>,
}

fn bind(r: &mut Row, i: usize, _: &()) {
    fulgurite::bind::format_into(&mut r.cell, format_args!("{i}"));
}

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct ListUi {
    #[widget_id("list")]
    list: Repeat<Row, ()>,
}

#[derive(DeriveApp, Default)]
struct ListApp {
    #[tree]
    ui: ListUi,
}

const EXTENT: f32 = 20.0;
const REST: Color = Color(250, 250, 250, 255);
const HOT: Color = Color(200, 30, 30, 255);

fn list_sheet() -> &'static [Rule] {
    const ROW: Selector = Selector::Class("row");
    const ROW_HOVERED: Selector =
        Selector::Complex(&Complex::new(&[Simple::Class("row"), Simple::State(StateSet::HOVERED)], &[]));
    let mut s = vec![
        Rule::new(ROW, Patch::new().background(REST).height(Length::Fixed(EXTENT))),
        Rule::new(ROW_HOVERED, Patch::new().background(HOT)),
    ];
    Stylesheet::sort(&mut s);
    Box::leak(s.into_boxed_slice())
}

fn list_at() -> usize {
    fulgurite::style::index_of_wid(<ListUi as Widget>::SUB_TABLE, "list").unwrap()
}

fn row_box<I: Invalidation>(h: &Host<ListApp, Incremental, I>, r: usize) -> [f32; 4] {
    let l = h.states[list_at()];
    let off = Node::scroll_offset(&h.app.ui.list).unwrap_or(0.0);
    let y = l.pos.y + r as f32 * EXTENT - off;
    [l.pos.x, y, l.pos.x + l.size.w, y + EXTENT]
}

/// The data rows drawn in `c`, matched by geometry.
fn rows_in<I: Invalidation>(h: &Host<ListApp, Incremental, I>, c: Color) -> Vec<Option<usize>> {
    let first = h.app.ui.list.first_row();
    let len = h.app.ui.list.window_len();
    h.list
        .cmds
        .iter()
        .filter_map(|cmd| match cmd {
            Cmd::RoundedRect { rect, color, .. } if *color == c => Some(*rect),
            _ => None,
        })
        .map(|rect| (first..first + len).find(|&r| row_box(h, r).iter().zip(rect).all(|(a, b)| (a - b).abs() < 0.01)))
        .collect()
}

/// Hover data row 2, wheel one row down under the still pointer, pump
/// until settled. Answers the rows drawn hot after the re-hover's pump.
fn rehover<I: Invalidation + Default>(name: &str) -> (Host<ListApp, Incremental, I>, Vec<Option<usize>>) {
    let mut app = ListApp::default();
    app.ui.list = Repeat::new(100, EXTENT, bind);
    let mut h: Host<ListApp, Incremental, I> = Host::new(app, 200, 120);
    h.set_stylesheet(list_sheet());
    h.pump();
    h.pump();
    let b = row_box(&h, 2);
    let (x, y) = (b[2] - 4.0, (b[1] + b[3]) / 2.0);
    h.post(Event::PointerMove { x, y });
    h.pump();
    assert_eq!(h.app.ui.list.hot(), Some(2), "{name}: setup: the move did not light row 2");
    assert_eq!(rows_in(&h, HOT), vec![Some(2)], "{name}: setup: row 2 is not drawn hot");
    h.post(Event::Scroll { x, y, dx: fulgurite::Pan::ZERO, dy: -EXTENT });
    let wheel = h.pump();
    assert!(wheel, "{name}: setup: the wheel was not handled");
    assert!(Node::scroll_offset(&h.app.ui.list).unwrap_or(0.0) > 0.0, "{name}: setup: the wheel did not scroll");
    let again = h.pump();
    let drawn = rows_in(&h, HOT);
    println!(
        "{name}: re-hover pump handled {again}: hot {:?}, drawn hot {drawn:?} (want [Some(3)])",
        h.app.ui.list.hot()
    );
    assert_eq!(h.app.ui.list.hot(), Some(3), "{name}: setup: the re-hover did not move the hot row");
    // `Frame::handled` answers whether input landed; a still pointer's
    // move is not input.
    assert!(!again, "{name}: the re-hover reported input as handled");
    h.pump();
    (h, drawn)
}

#[test]
fn a_rehover_moves_the_drawn_hover_under_boundaries() {
    let (h, drawn) = rehover::<Boundaries<256>>("boundaries");
    assert_eq!(drawn, vec![Some(3)], "boundaries: the row that scrolled away kept its :hovered look (R-j-frame-1)");
    assert_eq!(rows_in(&h, HOT), vec![Some(3)], "boundaries: settled, the hover look is not on row 3");
}

#[test]
fn a_rehover_moves_the_drawn_hover_under_everything() {
    let (h, drawn) = rehover::<Everything>("everything");
    assert_eq!(drawn, vec![Some(3)], "everything: the hover look is not on row 3");
    assert_eq!(rows_in(&h, HOT), vec![Some(3)], "everything: settled, the hover look is not on row 3");
}

// ---- the visibility delivery (R-j-frame-4) -----------------------------

/// A test-only leaf that watches the view and resolves its colour from it
/// **in layout**, as a widget's look is resolved: so a delivery that goes
/// unmarked leaves last frame's colour under `Boundaries`.
#[derive(Default)]
struct Seen {
    visible: bool,
}

const SHOWN: Color = Color(30, 160, 60, 255);
const UNSEEN: Color = Color(90, 90, 90, 255);

fn seen_defaults() -> Style {
    Style { width: Length::Fixed(20.0), height: Length::Fixed(10.0), ..Style::default() }
}

impl Widget for Seen {
    const ARENA_NAMES: fulgurite::widget::ArenaNames = fulgurite::widget::ArenaNames::NONE;
    const NODE_COUNT: usize = 1;
    const DEPTH: usize = 1;
    const STACK: usize = ::fulgurite::desc::LEAF_STACK_BYTES;
    const IS_RIGID: bool = true;
    const SUB_TABLE: &'static [NodeDesc] = &[NodeDesc::new(0, NO_PARENT, 0, 0, NodeDesc::WATCHES_VIEW)];
    const KIND: &'static str = "seen";
    const SEEDS: &'static [fulgurite::style::Seed] = &[fulgurite::style::Seed::unlinted("seen", seen_defaults)];

    fn type_defaults() -> Style {
        seen_defaults()
    }
}

impl Node for Seen {
    fn layout(&mut self, _cx: &mut LayoutCx, limits: Constraints, style: &[Style], st: &mut [NodeState], i: usize) -> Size {
        let s = fulgurite::ops::resolve_self(limits, &style[i], Size { w: 20.0, h: 10.0 });
        let out = fulgurite::ops::record_painted(st, i, limits, s, &style[i]);
        st[i].bg = if self.visible { SHOWN } else { UNSEEN };
        out
    }

    fn paint(&self, st: &[NodeState], i: usize, out: &mut dyn fulgurite::Painter) {
        out.rect(fulgurite::ops::rect_of(&st[i]), st[i].bg);
    }

    // on_event only: the visibility pass delivers this event itself, and
    // these cases go through the host's pump.
    fn on_event(&mut self, ev: &Event, _cx: &EventCtx) -> bool {
        if let Event::Visibility { visible } = *ev {
            self.visible = visible;
            return true;
        }
        false
    }

    fulgurite::leaf_common!(Seen, NodeDesc::WATCHES_VIEW);
}

impl<S> Handlers<S> for Seen {
    fn handler(&self, _sel: NodeSel) -> Option<fn(&mut S, &EventCtx)> {
        None
    }
}

/// The ninth leaf in a container of its own. **Not a bare leaf beside
/// the other eight**: a leaf is laid out whenever its parent is, and the
/// column holding the eight is dirty when they are marked, so a ninth
/// sibling was re-laid anyway and the case stayed green with the defect
/// in place. A clean container is what `Boundaries` skips.
#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct Ninth {
    #[widget_id("ninth")]
    s9: Seen,
}

/// Nine watched leaves under a filler: one more than the consumed set
/// holds, all entering the viewport on one frame.
#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct Content {
    #[widget_id("filler")]
    filler: Spacer,
    s1: Seen,
    s2: Seen,
    s3: Seen,
    s4: Seen,
    s5: Seen,
    s6: Seen,
    s7: Seen,
    s8: Seen,
    ninth: Ninth,
    #[widget_id("tail")]
    tail: Spacer,
}

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct ViewUi {
    #[widget_id("scroll")]
    scroll: ScrollView<Content>,
}

#[derive(DeriveApp, Default)]
struct ViewApp {
    #[tree]
    ui: ViewUi,
}

const VIEWPORT_H: f32 = 100.0;
const FILLER_H: f32 = 200.0;

fn view_sheet() -> Vec<Rule> {
    let fixed = |id: &'static str, w: f32, h: f32| {
        Rule::new(Selector::Id(id), Patch::new().width(Length::Fixed(w)).height(Length::Fixed(h)))
    };
    vec![fixed("scroll", 200.0, VIEWPORT_H), fixed("filler", 200.0, FILLER_H), fixed("tail", 20.0, 400.0)]
}

fn seen_colours<I: Invalidation>(h: &Host<ViewApp, Incremental, I>) -> Vec<Color> {
    let first = fulgurite::style::index_of_wid(<ViewUi as Widget>::SUB_TABLE, "filler").unwrap() + 1;
    let ninth = fulgurite::style::index_of_wid(<ViewUi as Widget>::SUB_TABLE, "ninth").unwrap();
    (first..first + 8).chain([ninth]).map(|k| h.states[k].bg).collect()
}

/// Scroll the nine leaves into view from code; the pump after the one
/// that placed them delivers nine `Visibility` events and must mark all
/// nine. Answers the colours on that frame.
fn nine_flip<I: Invalidation + Default>(name: &str) -> (Host<ViewApp, Incremental, I>, Vec<Color>) {
    let mut h: Host<ViewApp, Incremental, I> = Host::new(ViewApp::default(), 300, 300);
    h.set_stylesheet(&view_sheet());
    h.pump();
    h.pump();
    assert!(seen_colours(&h).iter().all(|&c| c == UNSEEN), "{name}: setup: a leaf below the fold is shown");
    h.app.ui.scroll.scroll = FILLER_H;
    h.invalidate_all();
    h.pump();
    assert_eq!(h.views_pending(), 9, "{name}: setup: the scroll did not flip all nine leaves on one frame");
    h.pump();
    let c = &h.app.ui.scroll.content;
    let heard = [c.s1.visible, c.s2.visible, c.s3.visible, c.s4.visible, c.s5.visible, c.s6.visible, c.s7.visible, c.s8.visible, c.ninth.s9.visible];
    assert!(heard.iter().all(|&v| v), "{name}: setup: a leaf was not told it is visible: {heard:?}");
    let colours = seen_colours(&h);
    let stale = colours.iter().filter(|&&c| c != SHOWN).count();
    println!("{name}: after the delivery, {stale} of 9 leaves still resolve the unseen colour (want 0)");
    (h, colours)
}

#[test]
fn nine_visibility_flips_are_all_marked_under_boundaries() {
    let (_, colours) = nine_flip::<Boundaries<256>>("boundaries");
    assert!(colours.iter().all(|&c| c == SHOWN), "boundaries: a leaf the delivery reached was not laid out again (R-j-frame-4): {colours:?}");
}

#[test]
fn nine_visibility_flips_are_all_marked_under_everything() {
    let (_, colours) = nine_flip::<Everything>("everything");
    assert!(colours.iter().all(|&c| c == SHOWN), "everything: {colours:?}");
}

// ---- the shadow oracle, on both scripts --------------------------------
//
// Under `Boundaries` only: the oracle re-lays a bounded frame under an
// all-dirty view and compares, so `Everything` is its reference and
// compares nothing (it reported 0 frames there). Both strategies are held
// above, by the look itself.

#[cfg(feature = "shadow-oracle")]
fn quiet(name: &str, r: fulgurite_shell::Shadow) {
    println!("{name}: oracle compared {} frames, first divergence {:?}", r.compared, r.first);
    assert!(r.compared > 0, "{name}: the shadow oracle never ran");
    assert!(r.first.is_none(), "{name}: the shadow oracle found a divergence: {:?}", r.first);
}

#[cfg(feature = "shadow-oracle")]
#[test]
fn the_oracle_is_quiet_on_a_hover_under_scroll() {
    let (h, _) = rehover::<Boundaries<256>>("boundaries");
    quiet("rehover, boundaries", h.shadow_report());
}

#[cfg(feature = "shadow-oracle")]
#[test]
fn the_oracle_is_quiet_on_nine_visibility_flips() {
    let (h, _) = nine_flip::<Boundaries<256>>("boundaries");
    quiet("visibility, boundaries", h.shadow_report());
}
