//! **The audit leaves every widget as the frame laid it out** — M57/A3
//! (`docs/plan-widget-fixes.md`).
//!
//! The agent's per-frame audit asks each leaf for its natural size by
//! laying it out again inside million-pixel boxes. A widget that caches
//! what layout computed kept *those* results, and painted from them on
//! every frame that did not lay it out again — which, under
//! `Boundaries`, is every frame nothing marked it. So in a live window
//! with the agent attached, `RichText` drew its paragraph on one line,
//! a text field's click always put the caret at the end, and a tab strip
//! drew its labels into the wrong widths (`docs/widget-audit.md` X1).
//!
//! Headless, with no agent, everything was right, which is why nothing
//! caught it. So this compares exactly those two: the paint of a frame,
//! and the paint of the same frame after the audit has run over it.

use fulgurite::event::{Event, EventCtx};
use fulgurite::style::{Length, Patch, Rule, Selector, Stylesheet};
use fulgurite::{
    Cluster, Constraints, DisplayList, GlyphSink, LayoutCx, Node, NodeState, Size, StaticTree, TextMeasure, Widget,
};
use fulgurite_agent::{Agent, TreeMut};
use fulgurite_widgets::{RichText, TextInput};

// The capacities are the application's (M92/T92.92): this file's own.
type Tabs = fulgurite_widgets::Tabs<3>;

#[derive(StaticTree, Default)]
#[widget(column, spacing = 12.0)]
struct Page {
    #[widget_id("rich")]
    rich: RichText,
    #[widget_id("field")]
    field: TextInput,
    #[widget_id("tabs")]
    tabs: Tabs,
}

/// The host's face, standing in: one cluster per character, 8 px apart.
///
/// **Not `BlockMetrics`**, which reports no clusters at all — a field
/// laid out with it puts every click at the end whatever the audit does,
/// so the first draft of the caret test below could not fail. The live
/// window lays out with a real face, and a real face shapes.
struct Monospace;

const ADVANCE: f32 = 8.0;

impl TextMeasure for Monospace {
    fn measure(&mut self, text: &str, size: f32, max_w: f32) -> Size {
        let w = text.chars().count() as f32 * ADVANCE;
        // Wrap like a real face: whole lines of `max_w`.
        if w > max_w && max_w > 0.0 {
            let lines = (w / max_w).ceil();
            return Size { w: max_w, h: size * 1.2 * lines };
        }
        Size { w, h: size * 1.2 }
    }
    fn shape(&mut self, text: &str, size: f32, _weight: f32, max_w: f32, sink: &mut dyn GlyphSink) -> Size {
        for (i, (b, _)) in text.char_indices().enumerate() {
            sink.cluster(Cluster { byte: b as u32, x: i as f32 * ADVANCE, line: 0, rtl: false });
        }
        sink.cluster(Cluster { byte: text.len() as u32, x: text.chars().count() as f32 * ADVANCE, line: 0, rtl: false });
        self.measure(text, size, max_w)
    }
}

const VIEW: Constraints = Constraints { min_w: 0.0, max_w: 800.0, min_h: 0.0, max_h: 600.0 };

struct F {
    page: Page,
    styles: Vec<fulgurite::Style>,
    st: Vec<NodeState>,
}

fn fixture() -> F {
    let mut page = Page {
        rich: RichText::new(
            "A span here, a bold word there, and enough words after them that the paragraph \
             has to wrap across three lines inside its box.",
        ),
        field: TextInput::new("type here"),
        tabs: Tabs::new(["Overview", "Activity", "Settings"]),
    };
    let mut styles = vec![fulgurite::Style::default(); Page::NODE_COUNT];
    let sheet = [
        Rule::new(Selector::Id("rich"), Patch::new().width(Length::Fixed(300.0))),
        Rule::new(Selector::Id("field"), Patch::new().width(Length::Fixed(240.0))),
        Rule::new(Selector::Id("tabs"), Patch::new().width(Length::Fixed(360.0))),
    ];
    fulgurite::style::cascade_deep(&mut page, Stylesheet::new(&sheet), &mut styles);
    let mut st = vec![NodeState::default(); Page::NODE_COUNT];
    let mut m = Monospace;
    let mut cx = LayoutCx::new(&mut m);
    fulgurite::pass::layout_with(&mut page, &mut cx, &styles, &mut st, VIEW);
    F { page, styles, st }
}

fn paint(f: &F) -> DisplayList {
    let mut list = DisplayList::new();
    fulgurite::pass::paint(&f.page, &f.st, &mut list);
    list
}

fn index(wid: &str) -> usize {
    fulgurite::style::index_of_wid(Page::SUB_TABLE, wid).unwrap()
}

#[test]
fn the_audit_changes_nothing_the_next_paint_draws() {
    let mut f = fixture();
    let before = paint(&f);
    let mut agent = Agent::new();
    {
        let mut tree = TreeMut::of_root(&mut f.page, &f.styles, &f.st, None);
        agent.frame_done_measured(&mut tree, fulgurite_agent::FrameTiming::default(), &mut Monospace, 1.0);
    }
    // No layout here: this is the frame `Boundaries` skips.
    let after = paint(&f);
    let (a, b) = (before.hash_from(0), after.hash_from(0));
    println!("paint before the audit: {} cmds, after: {} cmds", before.len(), after.len());
    assert_eq!(
        (before.len(), a),
        (after.len(), b),
        "the audit changed what the next frame paints (commands {} -> {})",
        before.len(),
        after.len()
    );
}

/// The symptom a user met, asked directly: a press inside the text puts
/// the caret there, not at the end.
#[test]
fn a_press_inside_the_text_places_the_caret_after_the_audit() {
    let mut f = fixture();
    let mut agent = Agent::new();
    {
        let mut tree = TreeMut::of_root(&mut f.page, &f.styles, &f.st, None);
        agent.frame_done_measured(&mut tree, fulgurite_agent::FrameTiming::default(), &mut Monospace, 1.0);
    }
    let i = index("field");
    let s = f.st[i];
    // A third of the way in: past "ty", well before the end.
    let (x, y) = (s.pos.x + s.pad.0 + 24.0, s.pos.y + s.size.h / 2.0);
    let ev = Event::PointerDown { x, y, button: fulgurite::PointerButton::Left, clicks: 1 };
    let mut ctx = EventCtx::for_event(i as u32, ev);
    ctx.pos = fulgurite::Point { x, y };
    ctx.local = fulgurite::Point { x: x - s.pos.x, y: y - s.pos.y };
    assert!(f.page.field.on_event(&ev, &ctx), "setup: the press did not reach the field");
    let len = "type here".len();
    println!("caret after a press 24 px in: {} of {len}", f.page.field.caret());
    assert!(f.page.field.caret() < len, "the caret went to the end: the field's clusters were the audit's");
}

#[derive(StaticTree, Default)]
#[widget(column)]
struct Rows {
    #[widget_id("tree")]
    tree: fulgurite_widgets::Tree<4>,
}

/// **The audit lays out at the frame's row density** — M92/T92.56. A tree
/// keeps its row extent from layout for its hit test, and the probe lays
/// a leaf out again to put back what it disturbed: at density 1.0 that
/// would leave desktop rows behind it under a touch frame, so the next
/// paint draws 26 px rows where the frame laid out 45.5 px ones.
///
/// *Injection:* the audit's re-layout without `with_density` -- the
/// paint after the audit differs from the frame's.
#[test]
fn the_audit_keeps_a_touch_frames_rows() {
    use fulgurite_widgets::Branch;
    let mut rows = Rows { tree: fulgurite_widgets::Tree::new([Branch::new("a", 0), Branch::new("b", 0), Branch::new("c", 0)]) };
    let styles = fulgurite::pass::default_styles(&rows);
    let mut st = vec![NodeState::default(); Rows::NODE_COUNT];
    let mut m = Monospace;
    {
        let mut cx = LayoutCx::new(&mut m).with_density(fulgurite::cx::TOUCH_DENSITY);
        fulgurite::pass::layout_with(&mut rows, &mut cx, &styles, &mut st, VIEW);
    }
    let paint = |rows: &Rows, st: &[NodeState]| {
        let mut list = DisplayList::new();
        fulgurite::pass::paint(rows, st, &mut list);
        list
    };
    rows.tree.selected = Some(2);
    let before = paint(&rows, &st);
    let mut agent = Agent::new();
    agent.set_density(fulgurite::cx::TOUCH_DENSITY);
    {
        let mut tree = TreeMut::of_root(&mut rows, &styles, &st, None);
        agent.frame_done_measured(&mut tree, fulgurite_agent::FrameTiming::default(), &mut Monospace, 1.0);
    }
    let after = paint(&rows, &st);
    let sel = |l: &DisplayList| {
        l.cmds.iter().find_map(|c| match c {
            fulgurite::display::Cmd::RoundedRect { rect, .. } if rect[1] > 0.0 => Some(rect[1]),
            _ => None,
        })
    };
    println!("the selected row's fill at y {:?} before the audit, {:?} after", sel(&before), sel(&after));
    assert_eq!(before.hash_from(0), after.hash_from(0), "the audit left the tree's rows at another density");
}

#[derive(StaticTree, Default)]
#[widget(column)]
struct Picked {
    #[widget_id("sel")]
    sel: fulgurite_widgets::Selectable,
}

/// **The audit lays out under the frame's palette** — M64/T64.12 made
/// `Selectable`'s default highlight the palette's `selection` role, read
/// at layout because paint has no palette. The probe lays the leaf out
/// again, and at `LayoutCx::new`'s light palette it left the light role
/// behind it: a dark window painted a light highlight on every frame that
/// did not lay the leaf out again, which under `Boundaries` is every frame
/// nothing marked it. Found by the shadow oracle in `just ci` at
/// `9d35289c` (frame 167, `#d_selectable_a`, field `paint`).
///
/// *Injection:* the audit's re-layout without `with_palette` -- the
/// paint after the audit differs from the frame's.
#[test]
fn the_audit_keeps_a_dark_frames_selection() {
    let mut page = Picked { sel: fulgurite_widgets::Selectable::new("pick these words") };
    let styles = fulgurite::pass::default_styles(&page);
    let mut st = vec![NodeState::default(); Picked::NODE_COUNT];
    let dark = fulgurite::style::Palette::DARK;
    assert_ne!(dark.selection, fulgurite::style::Palette::LIGHT.selection, "setup: the two palettes share a selection role");
    let mut m = Monospace;
    {
        let mut cx = LayoutCx::new(&mut m).with_palette(&dark);
        fulgurite::pass::layout_with(&mut page, &mut cx, &styles, &mut st, VIEW);
    }
    assert!(page.sel.select_all(), "setup: nothing to select");
    let paint = |page: &Picked, st: &[NodeState]| {
        let mut list = DisplayList::new();
        fulgurite::pass::paint(page, st, &mut list);
        list
    };
    let tint = |l: &DisplayList| {
        l.cmds.iter().find_map(|c| match c {
            fulgurite::display::Cmd::Rect { color, .. } => Some(*color),
            _ => None,
        })
    };
    let before = paint(&page, &st);
    assert_eq!(tint(&before), Some(dark.selection), "setup: the frame did not paint the dark role");
    let mut agent = Agent::new();
    agent.set_palette(dark);
    {
        let mut tree = TreeMut::of_root(&mut page, &styles, &st, None);
        agent.frame_done_measured(&mut tree, fulgurite_agent::FrameTiming::default(), &mut Monospace, 1.0);
    }
    let after = paint(&page, &st);
    println!("the highlight {:?} before the audit, {:?} after", tint(&before), tint(&after));
    assert_eq!(before.hash_from(0), after.hash_from(0), "the audit left the highlight in another palette's role");
}
