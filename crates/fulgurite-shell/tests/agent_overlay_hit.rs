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
