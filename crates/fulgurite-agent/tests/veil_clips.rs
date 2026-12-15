//! **An open veil's panel past its own box is clipped, and the audit says
//! so** — M102/T102.18 (R-g-close-58).
//!
//! A `Sheet` or a `Drawer` lays its panel out `radius` px past the veil's
//! edge (`Veil::panel_rect`'s bleed) and paints it inside `push_clip` of
//! its own rect, so the rounded outer corners are cut by the window. The
//! veil did not answer [`fulgurite::widget::Node::clips_children`], so the
//! audit saw a child outside a parent that "does not clip" and filed
//! `W1003` on **every frame an open sheet or drawer was up**. The showcase's
//! drive judges a finding by whether an action *gained* it, and an open
//! sheet's baseline already held it; on a loaded machine the baseline was
//! once read before the sheet was laid out open, and the standing finding
//! counted as gained (`docs/plan-goal-fixes-d06e7bec.md`, R-g-close-58).
//!
//! Over the shared catalogue, every veil opened at once: no node carries
//! `W1003`. The setup asserts that each veil's panel does run past its
//! veil, or the clean lint would prove nothing (the catalogue's veils are
//! closed by default, which is why no headless gate saw this).

#[path = "../../fulgurite-widgets/tests/catalogue/mod.rs"]
mod catalogue;

use fulgurite::style::{Patch, Rule, Selector};
use fulgurite::widget::Widget;
use fulgurite::{App, StaticTree};
use fulgurite_widgets::prelude::{Drawer, Label, Sheet};
use fulgurite_agent::{Agent, FrameTiming, TreeMut, TreeRef};
use fulgurite_shell::Host;
use serde_json::{json, Value};

/// The panels' corner radius, which is the bleed.
const RADIUS: f32 = 12.0;

fn idx(wid: &str) -> usize {
    fulgurite::style::index_of_wid(<catalogue::Ui as Widget>::SUB_TABLE, wid)
        .unwrap_or_else(|| panic!("no #{wid} in the catalogue"))
}

/// Rounded panels: the radius is the bleed.
const RULES: [Rule; 1] = [Rule::new(Selector::Kind("label"), Patch::new().radius(RADIUS))];

/// A sheet and a drawer, each with a box of its own to bleed past. The
/// catalogue lays its veils out 0 px tall (its root's spacer takes the
/// rest), where a drawer's panel is 0 px tall too and the audit, which
/// skips a node with no area, cannot see it.
#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct Pair {
    #[widget_id("sheet")]
    sheet: Sheet<Label<String>>,
    #[widget_id("drawer")]
    drawer: Drawer<Label<String>>,
}

#[derive(fulgurite::App, Default)]
struct PairApp {
    #[tree]
    ui: Pair,
}

fn lint_after_one_frame<A: App + 'static>(h: &mut Host<A>) -> Vec<Value> {
    h.set_stylesheet(&RULES);
    h.pump();
    let mut agent = Agent::new();
    {
        let mut t = TreeMut::of_root(h.app.tree_mut(), &h.styles, &h.states, None);
        agent.frame_done(&mut t, FrameTiming::passes(1, 1));
    }
    let tree = TreeRef::of_root(h.app.tree(), &h.styles, &h.states);
    let resp = agent.dispatch(&tree, &json!({ "jsonrpc": "2.0", "id": 1, "method": "ui.lint", "params": {} }));
    assert!(resp.get("error").is_none(), "unexpected error: {resp}");
    resp["result"]["findings"].as_array().cloned().unwrap_or_default()
}

fn overflow(findings: &[Value]) -> Vec<&Value> {
    findings.iter().filter(|f| f["code"] == "W1003").collect()
}

fn rect(s: &fulgurite::NodeState) -> [f32; 4] {
    [s.pos.x, s.pos.y, s.pos.x + s.size.w, s.pos.y + s.size.h]
}

#[test]
fn an_open_sheet_or_drawer_s_bleed_is_no_overflow() {
    let mut app = PairApp::default();
    assert!(app.ui.sheet.open() && app.ui.drawer.open(), "setup: a veil was already open");
    let mut h: Host<PairApp> = Host::new(app, 400, 600);
    let findings = lint_after_one_frame(&mut h);
    let at = |wid| fulgurite::style::index_of_wid(<Pair as Widget>::SUB_TABLE, wid).unwrap();
    // Setup: each panel runs past its veil by the radius, with area.
    for (wid, side) in [("sheet", 3usize), ("drawer", 0)] {
        let (v, p) = (rect(&h.states[at(wid)]), rect(&h.states[at(wid) + 1]));
        let past = if side == 3 { p[3] - v[3] } else { v[0] - p[0] };
        let area = (p[2] - p[0]) * (p[3] - p[1]);
        println!("veil-clips: #{wid}'s panel runs {past:.1} px past its veil (want {RADIUS}), area {area:.0} px²");
        assert!((past - RADIUS).abs() < 0.5, "setup: #{wid}'s panel does not bleed: veil {v:?}, panel {p:?}");
        assert!(area > 0.0, "setup: #{wid}'s panel has no area, which the audit skips: {p:?}");
    }
    let o = overflow(&findings);
    println!("veil-clips: {} W1003 finding(s) of {} (bound 0)", o.len(), findings.len());
    assert!(o.is_empty(), "an open veil's clipped bleed reported as overflow: {o:#?}");
}

/// **The sweep**: the whole catalogue with every veil open. No kind it
/// holds may file `W1003`, so a container that clips in `paint` and does
/// not say so is found by what the audit reports, not by a list.
#[test]
fn the_catalogue_with_every_veil_open_files_no_overflow() {
    let mut app = catalogue::CatApp { ui: catalogue::build() };
    assert!(app.ui.modal.open() && app.ui.sheet.open() && app.ui.drawer.open(), "setup: a veil was already open");
    let mut h: Host<catalogue::CatApp> = Host::new(app, 400, 2600);
    let findings = lint_after_one_frame(&mut h);
    let s = rect(&h.states[idx("Sheet") + 1]);
    println!("veil-clips: catalogue's sheet panel {s:?}");
    assert!(s[3] > s[1], "setup: the catalogue's sheet panel has no height: {s:?}");
    let o = overflow(&findings);
    println!("veil-clips: catalogue {} W1003 finding(s) of {} (bound 0)", o.len(), findings.len());
    assert!(o.is_empty(), "the catalogue files overflow with its veils open: {o:#?}");
}
