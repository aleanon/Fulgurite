//! **An opacity change is a change the journal reports** — M63/T63.4
//! (`docs/plan-style-capabilities.md` T63.4's design record, "Caches").
//!
//! The journal is the one consumer that does not paint from the root: it
//! paints each leaf at its own index and signs a container from its
//! resolved state. So a leaf's own opacity reaches its signature only if
//! the leaf is painted through `ops::paint_child`, and an ancestor's only
//! if the container's signature folds its fade. Both halves are here, each
//! on a frame where nothing but that one opacity moved.

use fulgurite::style::{Patch, Rule, Selector, Stylesheet};
use fulgurite::{Color, Constraints, NodeState, StaticTree, Widget};
use fulgurite_agent::{Agent, TreeMut, TreeRef};
use fulgurite_widgets::ops::Label;
use serde_json::{json, Value};

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct Panel {
    #[widget_id("text")]
    text: Label,
}

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct Page {
    #[widget_id("panel")]
    panel: Panel,
}

const VIEW: Constraints = Constraints { min_w: 0.0, max_w: 800.0, min_h: 0.0, max_h: 600.0 };

struct Fixture {
    app: Page,
    states: [NodeState; Page::NODE_COUNT],
    styles: Vec<fulgurite::Style>,
    agent: Agent,
}

impl Fixture {
    fn new() -> Self {
        let mut app = Page::default();
        app.panel.text.set("faded");
        let mut f = Fixture {
            app,
            states: [NodeState::default(); Page::NODE_COUNT],
            styles: vec![fulgurite::Style::default(); Page::NODE_COUNT],
            agent: Agent::new(),
        };
        f.frame(None, None); // seeds the baseline
        f
    }

    /// One frame with `panel` and `text` at the opacities given, `None`
    /// opaque. The panel is transparent: it draws nothing of its own.
    fn frame(&mut self, panel: Option<f32>, text: Option<f32>) {
        let mut sheet = vec![Rule::new(Selector::Id("text"), Patch::new().color(Color(20, 20, 20, 255)))];
        if let Some(v) = panel {
            sheet.push(Rule::new(Selector::Id("panel"), Patch::new().opacity(v)));
        }
        if let Some(v) = text {
            sheet.push(Rule::new(Selector::Id("text"), Patch::new().opacity(v)));
        }
        self.styles = fulgurite::pass::default_styles(&self.app);
        fulgurite::style::cascade_deep(&mut self.app, Stylesheet::new(&sheet), &mut self.styles);
        fulgurite::pass::layout(&mut self.app, &self.styles, &mut self.states, VIEW);
        let mut tree = TreeMut::of_root(&mut self.app, &self.styles, &self.states, None);
        self.agent.frame_done(&mut tree, fulgurite_agent::FrameTiming::passes(1000, 500));
    }

    fn result(&self, method: &str, params: Value) -> Value {
        let tree = TreeRef::of_root(&self.app, &self.styles, &self.states);
        let resp = self.agent.dispatch(
            &tree,
            &json!({ "jsonrpc": "2.0", "id": 1, "method": method, "params": params }),
        );
        assert!(resp.get("error").is_none(), "unexpected error: {resp}");
        resp["result"].clone()
    }

    /// What changed since `since`, by id, and the damage's total area.
    fn since(&self, since: u64) -> (Vec<String>, f64) {
        let changed = self.result("ui.lastChange", json!({ "since": since }))["changed"].as_array().unwrap().clone();
        let wids = changed.iter().filter_map(|c| c["wid"].as_str().map(str::to_owned)).collect();
        let dmg = self.result("ui.lastDamage", json!({ "since": since }));
        let total = dmg["regions"].as_array().unwrap().iter().map(area).sum();
        (wids, total)
    }

    fn frame_no(&self) -> u64 {
        self.result("ui.lastChange", json!({}))["frame"].as_u64().unwrap()
    }

    fn area_of(&self, sel: &str) -> f64 {
        area(&self.result("ui.resolve", json!({ "selector": sel }))["bounds"])
    }
}

/// **Without the opt-in `opacity` nothing is applied, so nothing changed**:
/// the other direction of each gate, checked in the build `cargo test`
/// runs by default. `dev-shape` runs the tests with the feature on.
fn not_applied(changed: &[String], px: f64) -> bool {
    if fulgurite::ops::HONOURS_OPACITY {
        return false;
    }
    println!("opacity is not applied in this build: changed {changed:?}, {px:.0} px² (want none)");
    assert!(changed.is_empty() && px == 0.0, "a build without `opacity` reported an opacity change");
    true
}

fn area(r: &Value) -> f64 {
    let v: Vec<f64> = r.as_array().unwrap().iter().map(|x| x.as_f64().unwrap()).collect();
    (v[2] - v[0]).max(0.0) * (v[3] - v[1]).max(0.0)
}

/// **An ancestor's opacity alone damages the ancestor's box.** The panel
/// draws nothing and its label's own state does not move, so only the
/// panel's fade folded into its signature can report the frame.
///
/// *Injection*: the container signature without the fade (and without the
/// "a faded container paints" clause) — nothing changed, 0 px² damaged.
#[test]
fn an_ancestors_opacity_alone_is_damage_over_its_box() {
    let mut f = Fixture::new();
    let since = f.frame_no();
    f.frame(None, None);
    let (still, still_px) = f.since(since);
    println!("an unchanged frame: {still:?}, {still_px:.0} px²");
    assert!(still.is_empty() && still_px == 0.0, "setup: an unchanged frame reported {still:?}");

    let since = f.frame_no();
    f.frame(Some(0.5), None);
    let (changed, px) = f.since(since);
    let (panel, text) = (f.area_of("#panel"), f.area_of("#text"));
    println!("panel at 0.5: changed {changed:?}, {px:.0} px² damaged (the panel's box {panel:.0}, the label's {text:.0})");
    assert!(text > 0.0, "setup: the label has no area");
    if not_applied(&changed, px) {
        return;
    }
    assert!(changed.iter().any(|w| w == "panel"), "the panel's opacity changed and the journal saw nothing: {changed:?}");
    assert!(px >= text, "the damage ({px:.0} px²) does not cover the faded label ({text:.0} px²)");
}

/// **A leaf's own opacity is damage over the leaf**: the journal paints it
/// through `ops::paint_child`, as its parent does.
///
/// *Injection*: the journal painting a leaf with `node(i).paint` — nothing
/// changed.
#[test]
fn a_leafs_own_opacity_is_damage_over_the_leaf() {
    let mut f = Fixture::new();
    let since = f.frame_no();
    f.frame(None, Some(0.5));
    let (changed, px) = f.since(since);
    let text = f.area_of("#text");
    println!("label at 0.5: changed {changed:?}, {px:.0} px² damaged (the label's box {text:.0})");
    if not_applied(&changed, px) {
        return;
    }
    assert!(changed.iter().any(|w| w == "text"), "the label's opacity changed and the journal saw nothing: {changed:?}");
    assert!(px >= text, "the damage ({px:.0} px²) does not cover the label ({text:.0} px²)");
}
