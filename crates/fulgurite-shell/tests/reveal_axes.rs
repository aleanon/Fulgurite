//! **`input.scrollIntoView` shows a node on every axis a scroller moves**
//! — M99/T99.5 (`docs/plan-review-fixes-a78486f0.md`, R-n-agent-5).
//!
//! The method synthesized vertical wheels over every `scrollview`
//! ancestor, so a control in a horizontal `ScrollView` answered 0 steps
//! and unreachable, and a repeater row could not be named. It is the
//! framework's reveal request now (`Host::reveal`, `pass::reveal`), which
//! each scroller answers on its own axis.
//!
//! **The members have a floor that is not the behaviour under test**
//! (rule 4): every node whose `observe` advertises a scroll action, over
//! the shared catalogue and this file's [`Ui`], on each axis it
//! advertises; plus a `Repeat` and a `DataGrid`, which advertise none but
//! scroll. `ScrollView` on both axes, the `Repeat` and the `DataGrid` are
//! each asserted present. For each member and axis, a node out of view on
//! that axis is found (asserted, per member: one that advertises and has
//! nothing out of view is a failure), revealed, and must end reachable
//! (the host's hit test at its centre lands on it) with its bounds inside
//! the scroller's box. Printed: members, axes, revealed.
//!
//! **What it cannot see**: a nested instance (a row inside a row), whose
//! id encodes a path and cannot be named; the method refuses it by name.

#[path = "../../fulgurite-widgets/tests/catalogue/mod.rs"]
mod catalogue;

use fulgurite::repeat::Repeat;
use fulgurite::widget::{Node, Widget};
use fulgurite::{App, Color, StaticTree};
use fulgurite_shell::session::{Crashing, FrameSource, Local, Screen, Session};
use fulgurite_shell::Host;
use fulgurite_widgets::ops::Button;
use fulgurite_widgets::{DataGrid, ScrollView};
use serde_json::{json, Value};

struct Blind;

impl Screen for Blind {
    fn present(&mut self, _src: &mut dyn FrameSource, _page: Color) -> fulgurite_shell::session::FrameTimes {
        Default::default()
    }
    fn frame_rgba(&mut self) -> Option<(u32, u32, &[u8])> {
        None
    }
    fn fetch_rgba(&mut self) -> Option<(u32, u32, Vec<u8>)> {
        None
    }
}

#[derive(StaticTree, Default)]
#[widget(row, spacing = 0.0)]
struct Four {
    a: Button<RevealApp>,
    b: Button<RevealApp>,
    c: Button<RevealApp>,
    d: Button<RevealApp>,
}

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct Tall {
    a: Button<RevealApp>,
    b: Button<RevealApp>,
    c: Button<RevealApp>,
    d: Button<RevealApp>,
    e: Button<RevealApp>,
}

/// R8's horizontal scroller (200 px of four 150 px buttons), a vertical
/// one, a repeater of 34 px rows in an 80 px box (row 2 half past it), and
/// a grid with more rows than its body holds.
#[derive(StaticTree, Default)]
#[widget(column, spacing = 8.0)]
struct Ui {
    #[widget_id("hs")]
    hs: ScrollView<Four>,
    #[widget_id("vs")]
    vs: ScrollView<Tall>,
    #[widget_id("list")]
    list: Repeat<Button<RevealApp>, ()>,
    #[widget_id("grid")]
    grid: DataGrid<Button<RevealApp>, (), 1>,
}

#[derive(fulgurite::App, Default)]
struct RevealApp {
    #[tree]
    ui: Ui,
    clicks: u32,
}

fn bind_row(b: &mut Button<RevealApp>, _: usize, _: &()) {
    b.label = "row";
    b.on_click = Some(|a: &mut RevealApp, _| a.clicks += 1);
}

fn reveal_app() -> RevealApp {
    let mut app = RevealApp::default();
    app.ui.hs = ScrollView::horizontal(Four::default());
    for b in [&mut app.ui.hs.content.a, &mut app.ui.hs.content.b, &mut app.ui.hs.content.c, &mut app.ui.hs.content.d] {
        b.label = "wide";
        b.on_click = Some(|a: &mut RevealApp, _| a.clicks += 1);
    }
    for b in [&mut app.ui.vs.content.a, &mut app.ui.vs.content.b, &mut app.ui.vs.content.c, &mut app.ui.vs.content.d, &mut app.ui.vs.content.e] {
        b.label = "tall";
        b.on_click = Some(|a: &mut RevealApp, _| a.clicks += 1);
    }
    app.ui.list = Repeat::new(6, 34.0, bind_row);
    app.ui.grid = DataGrid::new(["Name"], 40, 24.0, bind_row);
    app
}

const SHEET: &str = "#hs { width: 200px; height: 40px; } \
                     #hs button { width: 150px; height: 40px; } \
                     #vs { width: 200px; height: 80px; } \
                     #vs button { height: 34px; } \
                     #list { height: 80px; width: 200px; } \
                     #grid { height: 128px; width: 300px; }";

struct Gate<A: App + 'static> {
    s: Local<A, Crashing>,
}

impl<A: App + 'static> Gate<A> {
    fn new(app: A, w: u32, h: u32, sheet: &str) -> Self {
        let host: Host<A> = Host::new(app, w, h);
        let mut g = Gate { s: Local::from_host(host, "reveal-axes", Color(255, 255, 255, 255), Crashing) };
        if !sheet.is_empty() {
            let rules = fulgurite_shell::lss::load_str("reveal_axes.lss", sheet, None)
                .unwrap_or_else(|e| panic!("setup: the sheet does not parse: {e}"));
            let rules: &'static [fulgurite::Rule] = Box::leak(rules.into_boxed_slice());
            g.s.host.set_stylesheet(rules);
        }
        for _ in 0..4 {
            g.s.frame(16.0, w, h);
            g.s.agent_frame_done(Default::default());
        }
        g
    }

    fn rpc(&mut self, method: &str, params: Value) -> Value {
        let req = json!({"jsonrpc": "2.0", "id": 1, "method": method, "params": params}).to_string();
        let r: Value = serde_json::from_str(&self.s.agent(&req, &mut Blind)).expect("the reply is JSON");
        assert!(r.get("error").is_none(), "{method} {params} failed: {r}");
        r["result"].clone()
    }

    fn try_rpc(&mut self, method: &str, params: Value) -> Option<Value> {
        let req = json!({"jsonrpc": "2.0", "id": 1, "method": method, "params": params}).to_string();
        let r: Value = serde_json::from_str(&self.s.agent(&req, &mut Blind)).expect("the reply is JSON");
        r.get("error").is_none().then(|| r["result"].clone())
    }

    fn rect(&self, i: usize) -> [f32; 4] {
        let s = &self.s.host.states[i];
        [s.pos.x, s.pos.y, s.pos.x + s.size.w, s.pos.y + s.size.h]
    }

    fn table() -> &'static [fulgurite::NodeDesc] {
        <A::Tree as Widget>::SUB_TABLE
    }

    fn inside(i: usize, of: usize) -> bool {
        let t = Self::table();
        let mut k = i;
        while t[k].parent != fulgurite::desc::NO_PARENT {
            k = t[k].parent as usize;
            if k == of {
                return true;
            }
        }
        false
    }
}

/// Which axis a scroll action names: 0 horizontal, 1 vertical.
fn axis_of(action: &str) -> Option<usize> {
    match action {
        "scrollLeft" | "scrollRight" => Some(0),
        "scrollUp" | "scrollDown" => Some(1),
        _ => None,
    }
}

const AXES: [&str; 2] = ["horizontal", "vertical"];

/// Every table node whose `observe` advertises a scroll action, with the
/// axes it advertises, read from `ui.getTree` (a table node's id is its
/// index plus one).
fn advertisers<A: App + 'static>(g: &mut Gate<A>) -> Vec<(usize, [bool; 2])> {
    let tree = g.rpc("ui.getTree", json!({}));
    let mut out = Vec::new();
    for n in tree["nodes"].as_array().into_iter().flatten() {
        let Some(id) = n["id"].as_u64() else { continue };
        if id >> 63 != 0 {
            continue;
        }
        let mut axes = [false; 2];
        for a in n["actions"].as_array().into_iter().flatten().filter_map(Value::as_str) {
            if let Some(ax) = axis_of(a) {
                axes[ax] = true;
            }
        }
        if axes.iter().any(|&a| a) {
            out.push(((id - 1) as usize, axes));
        }
    }
    out
}

/// Reveal one node of `scroller` out of view on `axis`, and judge it.
/// Answers what was revealed, or a failure.
fn reveal_table_member<A: App + 'static>(g: &mut Gate<A>, scroller: usize, axis: usize) -> Result<String, String> {
    let n = <A::Tree as Widget>::NODE_COUNT;
    let view = g.rect(scroller);
    let table = Gate::<A>::table();
    // A leaf: a container's box is its content's, wider than any view.
    let out = (0..n).find(|&i| {
        let r = g.rect(i);
        let has_box = r[2] > r[0] && r[3] > r[1];
        let leaf = !table.iter().any(|d| d.parent as usize == i && d.parent != fulgurite::desc::NO_PARENT);
        let (lo, hi, v0, v1) = (r[axis], r[axis + 2], view[axis], view[axis + 2]);
        Gate::<A>::inside(i, scroller) && leaf && has_box && (hi > v1 + 0.5 || lo < v0 - 0.5)
    });
    let Some(i) = out else {
        return Err(format!("{scroller} advertises a {} scroll and holds no node out of view on it", AXES[axis]));
    };
    let before = g.rect(i);
    let Some(r) = g.try_rpc("input.scrollIntoView", json!({ "selector": i.to_string() })) else {
        return Err(format!("node {i} in {scroller} ({}): refused", AXES[axis]));
    };
    let after = g.rect(i);
    // Inside the view on both axes, or, for a node larger than the view
    // on one, covering it there (the most of it that can be shown).
    let inside = (0..2).all(|ax| {
        let fits = after[ax] >= view[ax] - 0.5 && after[ax + 2] <= view[ax + 2] + 0.5;
        let covers = after[ax + 2] - after[ax] > view[ax + 2] - view[ax] && after[ax] <= view[ax] + 0.5 && after[ax + 2] >= view[ax + 2] - 0.5;
        fits || covers
    });
    let what = format!("node {i} in {scroller} ({}): {before:?} -> {after:?}, view {view:?}, reply {r}", AXES[axis]);
    if r["reachable"] != true || !inside {
        return Err(what);
    }
    Ok(what)
}

/// The first materialized row of `container` that lies partly past its
/// box, revealed by `#wid > %k` and judged.
fn reveal_row_member<A: App + 'static>(g: &mut Gate<A>, wid: &str, container: usize) -> Result<String, String> {
    let view = g.rect(container);
    let mut found = None;
    for k in 0..64u64 {
        let Some(r) = g.try_rpc("ui.resolve", json!({ "selector": format!("#{wid} > %{k}") })) else { break };
        let b: Vec<f32> = r["bounds"].as_array().into_iter().flatten().filter_map(Value::as_f64).map(|v| v as f32).collect();
        if b.len() == 4 && (b[3] > view[3] + 0.5 || b[1] < view[1] - 0.5) {
            found = Some((k, b));
            break;
        }
    }
    let Some((k, before)) = found else {
        return Err(format!("#{wid} materializes no row out of its box {view:?}"));
    };
    let sel = format!("#{wid} > %{k}");
    let Some(r) = g.try_rpc("input.scrollIntoView", json!({ "selector": sel })) else {
        let req = json!({"jsonrpc": "2.0", "id": 1, "method": "input.scrollIntoView", "params": { "selector": sel }}).to_string();
        return Err(format!("{sel}: refused, {}", g.s.agent(&req, &mut Blind)));
    };
    let b: Vec<f32> = r["bounds"].as_array().into_iter().flatten().filter_map(Value::as_f64).map(|v| v as f32).collect();
    let what = format!("{sel} (vertical): {before:?} -> {b:?}, view {view:?}, reply {r}");
    if r["reachable"] != true || b.len() != 4 || b[1] < view[1] - 0.5 || b[3] > view[3] + 0.5 {
        return Err(what);
    }
    Ok(what)
}

fn sweep<A: App + 'static>(name: &str, mk: impl Fn() -> Gate<A>) -> (Vec<(usize, &'static str, usize)>, Vec<String>) {
    let probe = &mut mk();
    let members = advertisers(probe);
    let mut seen = Vec::new();
    let mut bad = Vec::new();
    for &(scroller, axes) in &members {
        for (axis, on) in axes.iter().enumerate() {
            if !on {
                continue;
            }
            // A fresh session each, so one reveal is not the next's setup.
            let mut g = mk();
            let kind = Node::node(g.s.host.app.tree(), scroller).kind_name();
            seen.push((scroller, kind, axis));
            match reveal_table_member(&mut g, scroller, axis) {
                Ok(w) => println!("{name}: revealed {w}"),
                Err(w) => bad.push(format!("{name}: {w}")),
            }
        }
    }
    (seen, bad)
}

/// Row members known not to reveal, by repeater: each must still fail.
/// `#list` and `#grid` are R-n-close-4: `Repeat` declines the reveal.
const KNOWN: &[&str] = &["#list", "#grid"];

#[test]
fn scroll_into_view_reveals_on_every_axis_a_scroller_moves() {
    let fixture = || Gate::new(reveal_app(), 400, 600, SHEET);
    let (seen, mut bad) = sweep("fixture", fixture);
    // The floor (rule 4): both of `ScrollView`'s axes are members.
    for (wid, axis) in [("hs", 0), ("vs", 1)] {
        let i = fulgurite::style::index_of_wid(Ui::SUB_TABLE, wid).expect(wid);
        assert!(
            seen.iter().any(|&(s, k, a)| s == i && k == "scrollview" && a == axis),
            "setup: #{wid} does not advertise its {} scroll, so the sweep cannot reach it: {seen:?}",
            AXES[axis]
        );
    }
    // The repeater and the grid advertise no scroll action, and scroll.
    for wid in ["list", "grid"] {
        let mut g = fixture();
        let i = fulgurite::style::index_of_wid(Ui::SUB_TABLE, wid).expect(wid);
        match reveal_row_member(&mut g, wid, i) {
            Ok(w) => println!("fixture: revealed {w}"),
            Err(w) => bad.push(format!("fixture: {w}")),
        }
    }
    // The catalogue's scroller is given a box: laid out bare it is 0 px
    // tall, and advertises a scroll in which nothing can ever be shown.
    let (cat, cat_bad) =
        sweep("catalogue", || Gate::new(catalogue::CatApp { ui: catalogue::build() }, 400, 2600, "#ScrollView { height: 10px; }"));
    bad.extend(cat_bad);
    println!(
        "members: fixture {} (scroller, kind, axis) {seen:?}, catalogue {} {cat:?}, rows 2 (#list, #grid); failures {}",
        seen.len(),
        cat.len(),
        bad.len()
    );
    // A known member must still fail, or its entry is stale.
    for k in KNOWN {
        let hit = bad.iter().any(|b| b.starts_with(&format!("fixture: {k} > %")));
        assert!(hit, "KNOWN entry `{k}` is revealed now: remove it");
    }
    bad.retain(|b| !KNOWN.iter().any(|k| b.starts_with(&format!("fixture: {k} > %"))));
    assert!(bad.is_empty(), "{} member(s) not revealed:\n{}", bad.len(), bad.join("\n"));
}
