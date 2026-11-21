//! **The agent reads a hover the frame skipped** — M92/T92.62 (a),
//! R-g-frame-3's fourth accepting leg.
//!
//! A hover between two nodes that cannot show it marks nothing since
//! T92.62, so the idle skip takes the frame: no layout, no place, no paint.
//! The bit itself is dispatch's, written into the state array whatever the
//! frame does, and that array is what `ui.getAppliedStyles` reads. So
//! after the skipped frame the agent must name the new node as hovered and
//! the old one as not.

use fulgurite::invalidate::Boundaries;
use fulgurite::retain::Incremental;
use fulgurite::{App as DeriveApp, StaticTree, Widget};
use fulgurite_agent::{Agent, TreeRef};
use fulgurite_shell::Host;
use fulgurite_widgets::ops::Label;
use serde_json::{json, Value};

#[derive(StaticTree, Default)]
#[widget(column, spacing = 4.0)]
struct Ui {
    #[widget_id("a")]
    a: Label,
    #[widget_id("b")]
    b: Label,
}

#[derive(DeriveApp, Default)]
struct App {
    #[tree]
    ui: Ui,
}

fn hovered(h: &Host<App, Incremental, Boundaries<256>>, wid: &str) -> Value {
    let tree = TreeRef::of_root(&h.app.ui, &h.styles, &h.states);
    let r = Agent::new().dispatch(
        &tree,
        &json!({ "jsonrpc": "2.0", "id": 1, "method": "ui.getAppliedStyles", "params": { "selector": format!("#{wid}") } }),
    );
    assert!(r.get("error").is_none(), "ui.getAppliedStyles #{wid}: {r}");
    r["result"]["state"]["hovered"].clone()
}

#[test]
fn the_agent_reads_a_hover_the_frame_skipped() {
    let mut app = App::default();
    app.ui.a.set("first");
    app.ui.b.set("second");
    let mut h: Host<App, Incremental, Boundaries<256>> = Host::new(app, 320, 200);
    for _ in 0..3 {
        h.pump();
    }
    let centre = |h: &Host<App, Incremental, Boundaries<256>>, w: &str| {
        let s = h.states[fulgurite::style::index_of_wid(<Ui as Widget>::SUB_TABLE, w).expect("id")];
        (s.pos.x + s.size.w / 2.0, s.pos.y + s.size.h / 2.0)
    };
    let (x, y) = centre(&h, "a");
    h.post(fulgurite::Event::PointerMove { x, y });
    h.pump();
    assert_eq!(hovered(&h, "a"), json!(true), "setup: the agent does not see the first hover");
    let before = h.pass_counts();
    let (x, y) = centre(&h, "b");
    h.post(fulgurite::Event::PointerMove { x, y });
    h.pump();
    let d = h.pass_counts().since(before);
    let (a, b) = (hovered(&h, "a"), hovered(&h, "b"));
    println!("after the skipped frame: skipped {} (want 1), #a hovered {a}, #b hovered {b}", d.skipped);
    assert_eq!(d.skipped, 1, "setup: the hover's frame was not skipped, so this leg proves nothing");
    assert_eq!((a, b), (json!(false), json!(true)), "the agent read last frame's hover after a skipped frame");
}
