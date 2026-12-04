//! **A click by selector into an open popup lands where the host says**
//! — M95/T95.18 (R-i-agent-1's twin).
//!
//! The agent's pointer methods now answer whether the press lands on the
//! node their selector named (`reached`). They ask the host
//! (`AgentHost::hit_at`), because only the host knows which overlays its
//! last frame painted: the provided answer is the plain tree walk, which
//! tests what lies *under* an open menu. A session's `Live` answers with
//! `Host::hit_at`, overlays first, as its own dispatch does.
//!
//! The fixture: an open `Select` whose menu is drawn over the button
//! below it. A click on the menu's last row by selector must report
//! `reached: true`, and run the selection; the plain walk would put the
//! same point on `#below`.

use fulgurite::prelude::*;
use fulgurite::style::{Length, Patch, Rule, Selector};
use fulgurite::EventCtx;
use fulgurite_shell::program::{application, Program};
use fulgurite_shell::session::{Crashing, Local, Offscreen, Session};
use fulgurite_widgets::prelude::*;
use fulgurite_widgets::select::Row;
use fulgurite_widgets::Select;
use serde_json::Value;

const W: u32 = 320;
const H: u32 = 240;

/// A stack, `#below` declared after the `Select` and so on top of it in
/// the tree walk: only the overlay pass puts the open menu above it. In
/// a column the walk reaches the menu anyway (the `Select` is tested
/// before what follows it), and the injection below left that version of
/// this test green.
#[derive(StaticTree, Default)]
#[widget(stack)]
struct Ui {
    #[widget_id("sel")]
    sel: Select<St, ()>,
    #[widget_id("below")]
    below: Button<St>,
}

#[derive(Default)]
struct St {
    belows: u32,
}

#[derive(DeriveApp, Default)]
struct Pick {
    #[tree]
    ui: Ui,
    #[state]
    st: St,
}

const OPTS: [&str; 3] = ["Apple", "Banana", "Cherry"];

fn bind(r: &mut Row<St>, i: usize, _: &()) {
    r.label.clear();
    r.label.push_str(OPTS[i]);
}

static SHEET: [Rule; 2] = [
    Rule::new(Selector::Kind("button"), Patch::new().width(Length::Fixed(120.0)).height(Length::Fixed(28.0))),
    Rule::new(Selector::Id("below"), Patch::new().width(Length::Fixed(300.0)).height(Length::Fixed(200.0))),
];

fn program() -> Program<Pick> {
    application(|| {
        let mut p = Pick::default();
        p.ui.sel = Select::new(OPTS.len(), 20.0, bind);
        p.ui.sel.open();
        p.ui.below.label = "below";
        p.ui.below.on_click = Some(|s: &mut St, _: &EventCtx| s.belows += 1);
        p
    })
    .size(W, H)
    .style(&SHEET[..])
}

fn ask(s: &mut Local<Pick, Crashing>, screen: &mut Offscreen, method: &str, params: &str) -> Value {
    let req = format!(r#"{{"jsonrpc":"2.0","id":1,"method":"{method}","params":{params}}}"#);
    let r: Value = serde_json::from_str(&s.agent(&req, screen)).expect("the reply is JSON");
    assert!(r.get("error").is_none(), "{method} failed: {r}");
    r["result"].clone()
}

#[test]
fn a_click_into_an_open_menu_by_selector_reaches_its_row() {
    let mut s = Local::from_program(program(), Crashing);
    let mut screen = Offscreen::new(W, H, None);
    s.frame(0.0, W, H);
    s.frame(0.0, W, H);
    let row = ask(&mut s, &mut screen, "ui.resolve", r##"{"selector":"#sel > ~=Cherry"}"##);
    let below = ask(&mut s, &mut screen, "ui.resolve", r##"{"selector":"#below"}"##);
    let (rb, bb) = (&row["bounds"], &below["bounds"]);
    let c = |b: &Value, k: usize| b[k].as_f64().unwrap();
    let (cx, cy) = ((c(rb, 0) + c(rb, 2)) / 2.0, (c(rb, 1) + c(rb, 3)) / 2.0);
    let over = cx >= c(bb, 0) && cx < c(bb, 2) && cy >= c(bb, 1) && cy < c(bb, 3);
    println!("setup: Cherry {rb}, #below {bb}; Cherry's centre ({cx}, {cy}) over #below: {over}; open overlays {}", s.host.open_overlays());
    assert!(over, "setup: the menu row must be drawn over #below");
    assert_eq!(s.host.open_overlays(), 1, "setup: the menu is open");
    let r = ask(&mut s, &mut screen, "input.click", r##"{"selector":"#sel > ~=Cherry"}"##);
    println!("input.click #sel > ~=Cherry: reached {} hit {} handled {}; #below's clicks {}", r["reached"], r["hit"], r["handled"], s.host.app.st.belows);
    assert_eq!(s.host.app.st.belows, 0, "setup: the press reached #below, under the menu");
    assert_eq!(r["reached"], true, "a click into the open menu reads as landing elsewhere: {r}");
}

/// **`ui.probe` and `ui.explain` say what a click says** — M96/T96.16
/// (R-j-agent-1). Both hit-tested the tree alone, so at the centre of an
/// open menu's row `ui.probe` named `#below` and `ui.explain #below`
/// answered "a click at [x,y] reaches this node", while `input.click` at
/// the same point landed on the menu and `#below` counted nothing.
#[test]
fn probe_and_explain_agree_with_a_click_under_an_open_menu() {
    let mut s = Local::from_program(program(), Crashing);
    let mut screen = Offscreen::new(W, H, None);
    s.frame(0.0, W, H);
    s.frame(0.0, W, H);
    let row = ask(&mut s, &mut screen, "ui.resolve", r##"{"selector":"#sel > ~=Cherry"}"##);
    let rb = &row["bounds"];
    let c = |k: usize| rb[k].as_f64().unwrap();
    let (cx, cy) = ((c(0) + c(2)) / 2.0, (c(1) + c(3)) / 2.0);
    assert_eq!(s.host.open_overlays(), 1, "setup: the menu is open");
    let probe = ask(&mut s, &mut screen, "ui.probe", &format!(r#"{{"x":{cx},"y":{cy}}}"#));
    let explain = ask(&mut s, &mut screen, "ui.explain", &format!(r##"{{"selector":"#below","at":[{cx},{cy}]}}"##));
    let click = ask(&mut s, &mut screen, "input.click", &format!(r#"{{"x":{cx},"y":{cy}}}"#));
    println!("at ({cx}, {cy}): ui.probe {probe}");
    println!("ui.explain #below: reachable {} summary {}", explain["reachable"], explain["summary"]);
    println!("input.click: hit {}; #below's clicks {}", click["hit"], s.host.app.st.belows);
    assert_eq!(s.host.app.st.belows, 0, "setup: the click reached #below, under the menu");
    assert_eq!(probe["index"], click["hit"]["index"], "ui.probe and input.click disagree about what is under the point");
    assert_eq!(probe["row"], click["hit"]["row"], "ui.probe and input.click disagree about the row");
    assert_eq!(explain["reachable"], false, "ui.explain says a click on the menu's row reaches #below");
    // The accept direction: with the menu closed, #below is what both find.
    s.host.app.ui.sel.close();
    s.host.invalidate_all();
    s.frame(0.0, W, H);
    s.frame(0.0, W, H);
    assert_eq!(s.host.open_overlays(), 0, "setup: the menu did not close");
    let free = ask(&mut s, &mut screen, "ui.explain", r##"{"selector":"#below"}"##);
    let probe = ask(&mut s, &mut screen, "ui.probe", &format!(r#"{{"x":{cx},"y":{cy}}}"#));
    println!("menu closed: ui.explain #below {}; ui.probe at ({cx}, {cy}) {}", free["summary"], probe["wid"]);
    assert_eq!(probe["wid"], "below", "ui.probe does not find #below with nothing over it");
    assert_eq!(free["reachable"], true, "ui.explain refuses #below with nothing over it");
}

/// **Every hit test in the agent asks the host** — the sweep (M96 §1
/// item 1). Each `pass::hit_test(` in the agent's source must be one of
/// the two that have no host to ask: `AgentHost::hit_at`'s provided body
/// and the tree-only dispatch's `tree_hit`. A method that hit-tests the
/// tree itself is R-j-agent-1 again.
#[test]
fn every_agent_hit_test_asks_the_host() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../fulgurite-agent/src");
    let mut sites = Vec::new();
    for e in std::fs::read_dir(path).expect("the agent's src") {
        let p = e.unwrap().path();
        if p.extension().is_none_or(|x| x != "rs") {
            continue;
        }
        let src = std::fs::read_to_string(&p).unwrap();
        let mut owner = String::new();
        for (n, line) in src.lines().enumerate() {
            let code = line.split("//").next().unwrap_or("");
            if let Some(k) = code.find("fn ") {
                owner = code[k + 3..].split(['(', '<']).next().unwrap_or("").trim().to_string();
            }
            if code.contains("pass::hit_test(") {
                sites.push((p.file_name().unwrap().to_string_lossy().into_owned(), n + 1, owner.clone()));
            }
        }
    }
    println!("pass::hit_test in the agent: {sites:?}");
    assert!(!sites.is_empty(), "the scan found no hit test at all; it is broken");
    for (file, line, owner) in &sites {
        assert!(
            owner == "hit_at" || owner == "tree_hit",
            "{file}:{line} (`{owner}`) hit-tests the tree itself; ask `AgentHost::hit_at`, which has the overlays"
        );
    }
}
