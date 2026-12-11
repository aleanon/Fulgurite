//! **A `TestApp` claim that a node is on screen, or can be acted on,
//! holds only where a click could reach it** — M100/T100.19
//! (`docs/plan-review-fixes-fc924cb5.md`, R-o-agent-reload-macros-3).
//!
//! `expect_visible` checked that `ui.resolve`'s bounds had area and lay
//! inside the window. A node its `ScrollView` had clipped — below the
//! scroller's box, inside the window — passed, while `ui.explain` said a
//! click at its centre reached something else and nothing of it was
//! painted: M16/T16.7's "the setup silently did not happen", moved from
//! the window's edge to a scroller's.
//!
//! The fixture has both shapes the claim must refuse, beside the ones it
//! must accept, in one 200 x 200 window:
//!
//! - **clipped by a scroller**: `#sc` fixed at 90 px holds `#s_ok` (in its
//!   box) and, below its fold, `#s_cut` (a label), `#s_go` (a button) and
//!   `#s_field` (a text field);
//! - **outside its parent**: `#box`, a column 40 px wide that does not clip,
//!   holds `#b_ok` in its box and, placed 50 px past its edge (the fixture
//!   moves them after each layout, as a container that misplaces a child
//!   would), `#b_out`, `#b_field` and `#b_go` — inside the window, and not
//!   reached, since hit testing does not enter a node whose box the point is
//!   outside.
//!
//! **Siblings: the program** (rule 22). [`CLAIMS`] classes every public
//! method of `TestApp`; `tools/source-index/tests/harness_claims.rs` holds
//! that list to the type's methods as the source declares them. Each
//! method classed as a claim is run on both out-of-reach shapes (it must
//! fail) and on the in-reach ones (it must pass).

use fulgurite::event::{Event, EventCtx, InputQueue};
use fulgurite::{pass, Constraints, Length, NodeState, StaticTree, Style, Widget};
use fulgurite_agent::harness::{Input, TestApp};
use fulgurite_agent::{AgentHost, TreeRef};
use fulgurite_widgets::input::TextInput;
use fulgurite_widgets::ops::{Button, Label};
use fulgurite_widgets::scroll::ScrollView;

/// Every public method of `TestApp`, classed: `claim` when its success
/// says the node it names is on screen or can be acted on, with the reason
/// otherwise. `tools/source-index/tests/harness_claims.rs` reads this
/// table's first column.
pub const CLAIMS: &[(&str, &str)] = &[
    ("new", "builds the driver"),
    ("trace_to", "configures where a failure's trace goes"),
    ("steps", "reads the steps taken"),
    ("click", "claim"),
    ("fill", "claim"),
    ("press", "a key goes to focus, and names no node"),
    ("expect_unhandled", "claim"),
    ("text", "reads a node's text, which a hidden node has too"),
    ("expect_text", "asserts a node's text, which a hidden node has too"),
    ("bounds", "reads a box, wherever it is"),
    ("expect_visible", "claim"),
    ("expect_absent", "asserts that nothing is named"),
];

#[derive(StaticTree, Default)]
#[widget(column, spacing = 4.0)]
struct Body {
    #[widget_id("s_ok")]
    ok: Label,
    #[widget_id("s_ok_field")]
    ok_field: TextInput,
    #[widget_id("s_ok_go")]
    ok_go: Button<App>,
    #[widget_id("s_cut")]
    cut: Label,
    #[widget_id("s_go")]
    go: Button<App>,
    #[widget_id("s_field")]
    field: TextInput,
}

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct Boxed {
    #[widget_id("b_ok")]
    ok: Label,
    #[widget_id("b_out")]
    out: Label,
    #[widget_id("b_field")]
    field: TextInput,
    #[widget_id("b_go")]
    go: Button<App>,
}

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct Ui {
    #[widget_id("sc")]
    sc: ScrollView<Body>,
    #[widget_id("box")]
    boxed: Boxed,
}

#[derive(Default)]
struct App {
    ui: Ui,
    clicks: u32,
}

impl fulgurite::event::App for App {
    type State = Self;
    fn state_mut(&mut self) -> &mut Self::State {
        self
    }
    type Msg = fulgurite::event::Never;
    fn apply(_: &mut Self, m: Self::Msg) -> bool {
        match m {}
    }
    type Tree = Ui;
    fn tree(&self) -> &Ui {
        &self.ui
    }
    fn tree_mut(&mut self) -> &mut Ui {
        &mut self.ui
    }
}

const VIEW: Constraints = Constraints { min_w: 0.0, max_w: 200.0, min_h: 0.0, max_h: 200.0 };

struct Host {
    app: App,
    states: [NodeState; Ui::NODE_COUNT],
    styles: Vec<Style>,
    input: fulgurite::event::InputState,
    queue: InputQueue<64>,
    frame: u64,
}

/// The table index of `#wid`.
fn ix(wid: &str) -> usize {
    <Ui as Widget>::SUB_TABLE.iter().position(|d| d.wid == wid).unwrap_or_else(|| panic!("#{wid} in the table"))
}

fn count(a: &mut App, _: &EventCtx) {
    a.clicks += 1;
}

impl Host {
    fn new() -> Self {
        let mut app = App::default();
        let b = &mut app.ui.sc.content;
        b.ok.set("in view");
        b.cut.set("below the fold");
        for go in [&mut b.ok_go, &mut b.go] {
            go.label = "go";
            go.on_click = Some(count);
        }
        let x = &mut app.ui.boxed;
        x.ok.set("ok");
        x.out.set("out");
        x.go.label = "go";
        x.go.on_click = Some(count);
        let mut styles = pass::default_styles(&app.ui);
        // The scroller holds 90 px of a taller body; the box is a column
        // 40 px wide that does not clip.
        styles[1].height = Length::Fixed(90.0);
        styles[ix("box")].width = Length::Fixed(40.0);
        let mut h = Host { app, states: [NodeState::default(); Ui::NODE_COUNT], styles, input: Default::default(), queue: InputQueue::new(), frame: 0 };
        h.lay();
        h
    }

    /// A layout, then `#box`'s last three children moved 50 px right, past
    /// its 40 px edge: what a hand-written container that places a child
    /// outside itself leaves (M16/T16.7's `Fixed(220)` card; the derive
    /// keeps its children inside since M56, so the fixture places them).
    fn lay(&mut self) {
        pass::layout(&mut self.app.ui, &self.styles, &mut self.states, VIEW);
        for wid in ["b_out", "b_field", "b_go"] {
            self.states[ix(wid)].pos.x += 50.0;
        }
    }

    fn at(&self, wid: &str) -> [f32; 4] {
        let s = &self.states[ix(wid)];
        [s.pos.x, s.pos.y, s.pos.x + s.size.w, s.pos.y + s.size.h]
    }
}

impl AgentHost for Host {
    fn input_capacity(&self) -> usize {
        self.queue.capacity()
    }
    fn tree(&self) -> TreeRef<'_> {
        TreeRef::of_root(&self.app.ui, &self.styles, &self.states)
    }
    fn frame_to(&mut self, agent: &mut fulgurite_agent::Agent) -> bool {
        let mut tree = fulgurite_agent::TreeMut::of_root(&mut self.app.ui, &self.styles, &self.states, None);
        agent.frame_done(&mut tree, Default::default());
        true
    }
    fn enqueue(&mut self, ev: Event) {
        self.queue.push(ev);
    }
    fn pump(&mut self) -> (u64, bool) {
        let mut handled = false;
        while let Some(ev) = self.queue.pop() {
            handled |= pass::dispatch(&mut self.app, &self.styles, &mut self.states, &mut self.input, &ev);
        }
        self.lay();
        self.frame += 1;
        (self.frame, handled)
    }
}

/// The setup, asserted: every out-of-reach node is inside the window and
/// outside the box that should hold it, and every in-reach one inside.
fn setup(h: &Host) {
    let inside = |r: [f32; 4], o: [f32; 4]| r[0] >= o[0] && r[1] >= o[1] && r[2] <= o[2] && r[3] <= o[3];
    let window = [0.0, 0.0, 200.0, 200.0];
    let (sc, bx) = (h.at("sc"), h.at("box"));
    println!("#sc {sc:?}, #box {bx:?}");
    for (wid, holder, want) in [
        ("s_ok", sc, true),
        ("s_ok_go", sc, true),
        ("s_ok_field", sc, true),
        ("s_cut", sc, false),
        ("s_go", sc, false),
        ("s_field", sc, false),
        ("b_ok", bx, true),
        ("b_out", bx, false),
        ("b_go", bx, false),
        ("b_field", bx, false),
    ] {
        let r = h.at(wid);
        println!("  #{wid} {r:?}: in its holder {} (want {want}), in the window {}", inside(r, holder), inside(r, window));
        assert!(r[2] > r[0] && r[3] > r[1], "setup: #{wid} has no area: {r:?}");
        assert!(inside(r, window), "setup: #{wid} {r:?} is outside the window, which the old check already refused");
        assert_eq!(inside(r, holder), want, "setup: #{wid} {r:?} against its holder {holder:?}");
    }
}

/// Run claim `m` on `wid`; `Ok` when the claim held.
fn run(h: &mut Host, m: &str, wid: &str) -> Result<(), String> {
    let sel = format!("#{wid}");
    let mut app = TestApp::new(h);
    let r = match m {
        "click" => app.click(&sel),
        "fill" => app.fill(&sel, "x"),
        "expect_unhandled" => app.expect_unhandled(Input::Click(&sel)),
        "expect_visible" => app.expect_visible(&sel, (200.0, 200.0)),
        _ => panic!("no runner for claim `{m}`: add one"),
    };
    r.map_err(|e| e.to_string())
}

#[test]
fn every_claim_refuses_a_node_out_of_reach_and_accepts_one_in_reach() {
    let claims: Vec<&str> = CLAIMS.iter().filter(|(_, why)| *why == "claim").map(|(m, _)| *m).collect();
    println!("claims: {claims:?}");
    assert!(claims.len() >= 4, "setup: {} claims classed", claims.len());
    // What each claim is run on: an in-reach and two out-of-reach nodes of
    // a kind it can act on. `expect_unhandled` clicks a label, which takes
    // no click, so its in-reach case is the one where nothing took it.
    let cases = |m: &str| -> (&'static [&'static str], &'static [&'static str]) {
        match m {
            "click" => (&["s_ok_go"], &["s_go", "b_go"]),
            "fill" => (&["s_ok_field"], &["s_field", "b_field"]),
            _ => (&["s_ok", "b_ok"], &["s_cut", "b_out"]),
        }
    };
    let mut bad = Vec::new();
    for m in &claims {
        let (good, gone) = cases(m);
        for wid in good {
            let mut h = Host::new();
            setup(&h);
            let r = run(&mut h, m, wid);
            println!("{m} #{wid} (in reach): {:?}", r.as_ref().map_err(|e| e.lines().next().unwrap_or("").to_owned()));
            if let Err(e) = r {
                bad.push(format!("{m} #{wid} is in reach and was refused: {}", e.lines().next().unwrap_or("")));
            }
        }
        for wid in gone {
            let mut h = Host::new();
            let r = run(&mut h, m, wid);
            println!("{m} #{wid} (out of reach): {:?}, clicks {}", r.as_ref().map_err(|e| e.lines().next().unwrap_or("").to_owned()), h.app.clicks);
            if r.is_ok() {
                bad.push(format!("{m} #{wid} is out of reach and the claim passed"));
            }
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

/// R9's probe, as a test: `#s_cut` sits below the scroller's 90 px.
#[test]
fn expect_visible_refuses_a_node_below_its_scroller() {
    let mut h = Host::new();
    setup(&h);
    let b = h.at("s_cut");
    let r = TestApp::new(&mut h).expect_visible("#s_cut", (200.0, 200.0));
    println!("#s_cut {b:?} below #sc {:?}: {:?}", h.at("sc"), r.as_ref().map_err(|e| e.to_string()));
    let e = r.expect_err("a node below its scroller's box is not visible").to_string();
    assert!(e.contains("cannot be reached"), "the refusal says why: {e}");
}
