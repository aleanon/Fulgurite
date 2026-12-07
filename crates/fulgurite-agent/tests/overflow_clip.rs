//! **`overflow: clip` on a derived container: paint, hit test, the audit
//! and the agent's damage agree** — M64/T64.11 (`docs/plan-lss-parity.md`).
//!
//! No derived container lets a child escape it any more (M56 lays content
//! out across the container's own box), so the escape is built the way a
//! real one happens: a hand-written leaf whose content cannot shrink, here
//! `Wide`, which reports 120 px whatever it is offered, inside a row styled
//! 50 px wide. Each case runs **both ways**, `overflow: visible` (the
//! default, which must still show the escape, or the clipped case proves
//! nothing) and `overflow: clip`, on a `Host` under its `Boundaries`
//! default, with the agent attached as a window attaches it.
//!
//! Each test prints the quantity beside its bound.

use fulgurite::display::Color;
use fulgurite::style::{Length, Overflow, Patch, Rule, Selector};
use fulgurite::widget::{Node, Widget};
use fulgurite::{App as DeriveApp, Constraints, LayoutCx, NodeState, Size, StaticTree, Style};
use fulgurite_agent::{Agent, FrameTiming, TreeMut, TreeRef};
use fulgurite_shell::software::Canvas;
use fulgurite_shell::Host;
use serde_json::{json, Value};

/// A leaf whose content **cannot shrink**: it is 120 x 20 px whatever it
/// is offered, and paints its background over all of it.
#[derive(Default)]
struct Wide;

impl Widget for Wide {
    const ARENA_NAMES: fulgurite::widget::ArenaNames = fulgurite::widget::ArenaNames::NONE;
    const NODE_COUNT: usize = 1;
    const DEPTH: usize = 1;
    const STACK: usize = ::fulgurite::desc::LEAF_STACK_BYTES;
    const IS_RIGID: bool = true;
    const SUB_TABLE: &'static [fulgurite::desc::NodeDesc] =
        &[fulgurite::desc::NodeDesc::new(0, fulgurite::desc::NO_PARENT, 0, 0, 0)];
    const KIND: &'static str = "wide";
    const SEEDS: &'static [fulgurite::style::Seed] =
        &[fulgurite::style::Seed::unlinted("wide", <Wide as Widget>::type_defaults)];

    fn type_defaults() -> Style {
        Style::default()
    }
}

impl Node for Wide {
    fn layout(&mut self, _: &mut LayoutCx, limits: Constraints, style: &[Style], st: &mut [NodeState], i: usize) -> Size {
        // Not clamped to `limits`: this is the escape.
        fulgurite::ops::record_painted(st, i, limits, Size { w: WIDE, h: 20.0 }, &style[i])
    }

    fn paint(&self, st: &[NodeState], i: usize, out: &mut dyn fulgurite::Painter) {
        out.rounded_rect(fulgurite::ops::rect_of(&st[i]), st[i].bg, 0.0);
    }

    fulgurite::leaf_common!(Wide, 0);
}

impl<A> fulgurite::event::Handlers<A> for Wide {
    fn handler(&self, _: fulgurite::event::NodeSel) -> Option<fn(&mut A, &fulgurite::event::EventCtx)> {
        None
    }
}

const WIDE: f32 = 120.0;
const HOLDER: f32 = 50.0;

#[derive(StaticTree, Default)]
#[widget(row, spacing = 0.0)]
struct Holder {
    #[widget_id("wide")]
    wide: Wide,
    /// Wholly past the row's edge, from x 120: what the visibility pass
    /// and the accessibility tree are asked about.
    #[widget_id("far")]
    far: Wide,
}

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct Page {
    #[widget_id("holder")]
    holder: Holder,
}

#[derive(DeriveApp, Default)]
struct App {
    #[tree]
    ui: Page,
}

const RED: Color = Color(220, 20, 20, 255);
const BLUE: Color = Color(20, 20, 220, 255);
const WHITE: Color = Color(255, 255, 255, 255);

fn sheet(o: Overflow, ink: Color) -> [Rule; 2] {
    [
        Rule::new(
            Selector::Id("holder"),
            Patch::new().width(Length::Fixed(HOLDER)).height(Length::Fixed(20.0)).box_overflow(o),
        ),
        Rule::new(Selector::Id("wide"), Patch::new().background(ink)),
    ]
}

fn idx(wid: &str) -> usize {
    fulgurite::style::index_of_wid(<Page as Widget>::SUB_TABLE, wid).unwrap()
}

/// A host with the agent attached, one frame done.
fn session(o: Overflow) -> (Host<App>, Agent) {
    let mut h: Host<App> = Host::new(App::default(), 300, 60);
    h.set_stylesheet(&sheet(o, RED));
    h.pump();
    let mut agent = Agent::new();
    frame_done(&mut h, &mut agent);
    // The setup: the leaf runs past the row's right edge.
    let (w, r) = (&h.states[idx("wide")], &h.states[idx("holder")]);
    assert!(
        w.pos.x + w.size.w > r.pos.x + r.size.w + 50.0,
        "setup: the leaf does not escape its row: leaf {:?} {:?}, row {:?} {:?}",
        w.pos,
        w.size,
        r.pos,
        r.size
    );
    (h, agent)
}

fn frame_done(h: &mut Host<App>, agent: &mut Agent) {
    let mut t = TreeMut::of_root(h.app.tree_mut(), &h.styles, &h.states, None);
    agent.frame_done(&mut t, FrameTiming::passes(1, 1));
}

fn ask(h: &Host<App>, agent: &Agent, method: &str, params: Value) -> Value {
    let tree = TreeRef::of_root(h.app.tree(), &h.styles, &h.states);
    let resp = agent.dispatch(&tree, &json!({ "jsonrpc": "2.0", "id": 1, "method": method, "params": params }));
    assert!(resp.get("error").is_none(), "unexpected error: {resp}");
    resp["result"].clone()
}

fn pixel(h: &Host<App>, x: u32, y: u32) -> Color {
    let mut c = Canvas::new(300, 60);
    c.clear(WHITE);
    h.render(&mut c);
    let p = ((y * 300 + x) * 4) as usize;
    Color(c.pixels[p], c.pixels[p + 1], c.pixels[p + 2], c.pixels[p + 3])
}

/// **Paint**: past the edge the leaf is drawn under `visible` and not
/// under `clip`; inside the edge it is drawn under both.
#[test]
fn a_clipped_childs_ink_past_the_edge_is_not_drawn() {
    for o in [Overflow::Visible, Overflow::Clip] {
        let (h, _) = session(o);
        let (inside, past) = (pixel(&h, 25, 10), pixel(&h, 80, 10));
        println!("{o:?}: pixel at x 25 {inside:?}, at x 80 (row edge {HOLDER}) {past:?}");
        assert_eq!(inside, RED, "{o:?}: the leaf is not drawn inside its row");
        match o {
            Overflow::Visible => assert_eq!(past, RED, "setup: under `visible` the escape is not drawn, so `clip` proves nothing"),
            Overflow::Clip => assert_eq!(past, WHITE, "overflow: clip drew the child past its container's edge"),
        }
    }
}

/// **Hit**: a point past the edge reaches nothing, a point inside reaches
/// the leaf — so the press that lands is asserted, not only the one that
/// does not.
#[test]
fn a_clipped_childs_box_past_the_edge_is_not_hit() {
    for o in [Overflow::Visible, Overflow::Clip] {
        let (h, _) = session(o);
        let wide = idx("wide") as u32;
        let (inside, past) = (h.probe(25.0, 10.0).map(|h| h.node), h.probe(80.0, 10.0).map(|h| h.node));
        println!("{o:?}: hit at x 25 {inside:?}, at x 80 {past:?} (the leaf is node {wide})");
        assert_eq!(inside, Some(wide), "{o:?}: setup: a press inside the row does not reach the leaf");
        assert_ne!(past, Some(wide), "{o:?}: a press past the row's edge reached the child");
    }
}

/// **The audit**: the escape is `W1003` under `visible` and nothing under
/// `clip`, because `ops::clips_at` answers from the row's bit.
#[test]
fn the_audit_reports_the_escape_only_where_nothing_clips() {
    for o in [Overflow::Visible, Overflow::Clip] {
        let (h, agent) = session(o);
        let found: Vec<Value> = ask(&h, &agent, "ui.lint", json!({}))["findings"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|f| f["code"] == "W1003")
            .cloned()
            .collect();
        let row = idx("holder");
        let answer = fulgurite::ops::clips_at(h.app.tree().node(row), &h.states[row]);
        println!("{o:?}: the row answers clips_at {answer}; W1003 findings {}: {found:?}", found.len());
        match o {
            Overflow::Visible => assert_eq!(found.len(), 2, "setup: the two escapes are not W1003 under `visible`"),
            Overflow::Clip => {
                assert!(found.is_empty(), "W1003 fired on a child its container clips: {found:?}");
                assert!(answer, "a row styled `overflow: clip` does not answer clips_at");
            }
        }
    }
}

/// **Damage**: a change of the clipped child damages the row's box and no
/// more; under `visible` the same change damages the whole leaf, which is
/// what shows the bound can be exceeded.
#[test]
fn a_clipped_childs_change_damages_inside_its_container() {
    for o in [Overflow::Visible, Overflow::Clip] {
        let (mut h, mut agent) = session(o);
        let since = ask(&h, &agent, "ui.lastChange", json!({}))["frame"].as_u64().unwrap();
        h.set_stylesheet(&sheet(o, BLUE));
        h.pump();
        frame_done(&mut h, &mut agent);
        assert_eq!(pixel(&h, 25, 10), BLUE, "{o:?}: setup: the recolour did not land");
        let d = ask(&h, &agent, "ui.lastDamage", json!({ "since": since }));
        let regions: Vec<[f64; 4]> = d["regions"]
            .as_array()
            .unwrap()
            .iter()
            .map(|r| {
                let v: Vec<f64> = r.as_array().unwrap().iter().map(|x| x.as_f64().unwrap()).collect();
                [v[0], v[1], v[2], v[3]]
            })
            .collect();
        let right = regions.iter().map(|r| r[2]).fold(f64::NEG_INFINITY, f64::max);
        println!("{o:?}: damage {regions:?}, right edge {right} (the row's edge {HOLDER}, the leaf's {WIDE})");
        assert!(!regions.is_empty(), "{o:?}: the recolour damaged nothing");
        match o {
            Overflow::Visible => assert_eq!(right, WIDE as f64, "setup: the unclipped leaf's change is not its whole box"),
            Overflow::Clip => assert!(
                right <= HOLDER as f64,
                "a clipped child's change damaged past its container: right edge {right} against {HOLDER}"
            ),
        }
    }
}

/// **The visibility pass and the accessibility tree** see the clip too: the
/// leaf wholly past the row's edge is in view, and announced, under
/// `visible`, and neither under `clip`; the leaf the row cuts stays both.
#[test]
fn a_child_wholly_past_a_clipping_edge_is_out_of_view_and_hidden() {
    for o in [Overflow::Visible, Overflow::Clip] {
        let (h, _) = session(o);
        let table = <Page as Widget>::SUB_TABLE;
        let window = [0.0, 0.0, 300.0, 60.0];
        let view = |wid: &str| fulgurite::pass::in_view(h.app.tree(), table, &h.styles, &h.states, idx(wid), window);
        let update = fulgurite::observe::snapshot(h.app.tree(), &h.states);
        let hidden = |wid: &str| {
            let id = fulgurite::observe::accesskit::NodeId(idx(wid) as u64 + 1);
            update.nodes.iter().find(|(n, _)| *n == id).map(|(_, n)| n.is_hidden()).unwrap()
        };
        let (fv, wv, fh, wh) = (view("far"), view("wide"), hidden("far"), hidden("wide"));
        println!("{o:?}: far in view {fv}, hidden {fh}; wide in view {wv}, hidden {wh}");
        assert!(wv && !wh, "{o:?}: the leaf the row cuts is not in view, or hidden");
        match o {
            Overflow::Visible => assert!(fv && !fh, "setup: the far leaf is not in view under `visible`"),
            Overflow::Clip => {
                assert!(!fv, "the visibility pass sees a child its container clips away");
                assert!(fh, "the accessibility tree announces a child its container clips away");
            }
        }
    }
}

/// **A sheet that turns the clip on and off is followed**, under the
/// host's `Boundaries` default: the bit is stamped by the container's
/// layout, so a restyle that reaches the row must re-lay it.
#[test]
fn turning_the_clip_on_and_off_is_followed() {
    let (mut h, _) = session(Overflow::Visible);
    let mut seen = Vec::new();
    for o in [Overflow::Clip, Overflow::Visible, Overflow::Clip] {
        h.set_stylesheet(&sheet(o, RED));
        h.pump();
        seen.push((o, pixel(&h, 80, 10)));
    }
    println!("pixel past the edge per sheet: {seen:?}");
    for (o, c) in seen {
        assert_eq!(c, if o == Overflow::Clip { WHITE } else { RED }, "{o:?} was not followed");
    }
}
