//! **A journal cursor carries its session** — M95/T95.18 (R-i-agent-4,
//! `docs/results-review-7536906f.md`), reopening R-h-agent-2 in part.
//!
//! M94/T94.21 flagged a cursor past the newest frame as a reset, which
//! catches a pre-swap cursor only until the new session's frame count
//! passes it. From then on `since = <old cursor>` read as a cursor into
//! the new journal: the changes the new session made at frames at or
//! below that number were skipped, with `reset` and `truncated` false.
//! Ported from the review's probe (its swap_cursor function, in
//! `target/review-probes/r4-agent-reload-macros/clickprobe`): session v1
//! runs three frames (cursor 3); a fresh agent v2 seeds at frame 1, the
//! title changes at its frame 2, and it runs on to frame 6.
//!
//! Every reply that names a journal frame names its `session`, and the
//! four methods that take a cursor (`ui.lastChange`, `ui.lastDamage`,
//! `app.logs`, `app.perf`'s `since`) take it back: a cursor from another
//! session is answered from the oldest frame held, flagged `reset`.

use fulgurite::{pass, Constraints, NodeState, StaticTree, Style, Widget};
use fulgurite_agent::{Agent, TreeMut, TreeRef};
use fulgurite_widgets::ops::Label;
use serde_json::{json, Value};

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct Bar {
    #[widget_id("title")]
    title: Label,
    other: Label,
}

const VIEW: Constraints = Constraints { min_w: 0.0, max_w: 200.0, min_h: 0.0, max_h: 200.0 };

fn frame(app: &mut Bar, st: &mut [NodeState; Bar::NODE_COUNT], styles: &[Style], agent: &mut Agent) {
    pass::layout(app, styles, st, VIEW);
    let mut t = TreeMut::of_root(app, styles, st, None);
    agent.frame_done(&mut t, fulgurite_agent::FrameTiming::passes(1000, 500));
}

fn ask(agent: &Agent, app: &Bar, styles: &[Style], st: &[NodeState], method: &str, params: Value) -> Value {
    let t = TreeRef::of_root(app, styles, st);
    let r = agent.dispatch(&t, &json!({ "jsonrpc": "2.0", "id": 1, "method": method, "params": params }));
    assert!(r.get("error").is_none(), "{method} {params}: {r}");
    r["result"].clone()
}

#[test]
fn a_cursor_from_another_session_is_a_reset_however_far_the_new_one_has_run() {
    // Session v1: three frames, and the client's cursor with its session.
    let mut a = Bar::default();
    a.title.set("v1");
    let styles = pass::default_styles(&a);
    let mut sa = [NodeState::default(); Bar::NODE_COUNT];
    let mut v1 = Agent::new();
    for _ in 0..3 {
        frame(&mut a, &mut sa, &styles, &mut v1);
    }
    let r1 = ask(&v1, &a, &styles, &sa, "ui.lastChange", json!({}));
    let (cursor, session) = (r1["frame"].as_u64().unwrap(), r1["session"].clone());
    println!("v1: cursor {cursor}, session {session}");

    // The swap: a fresh session whose agent counts from 0; the title
    // changes at its frame 2, and it runs on to frame 6.
    let mut b = Bar::default();
    b.title.set("v1");
    let mut sb = [NodeState::default(); Bar::NODE_COUNT];
    let mut v2 = Agent::new();
    frame(&mut b, &mut sb, &styles, &mut v2);
    b.title.set("v2 after the swap, much longer");
    for _ in 0..5 {
        frame(&mut b, &mut sb, &styles, &mut v2);
    }
    // Setup: the change is in v2's journal, and the old cursor is inside
    // v2's frame range -- the case `since > newest` cannot see.
    let all = ask(&v2, &b, &styles, &sb, "ui.lastChange", json!({ "since": 0 }));
    let has_title = |r: &Value| r["changed"].as_array().is_some_and(|c| c.iter().any(|n| n["wid"] == "title"));
    println!("v2 at frame {}: since 0 -> title changed {}", v2.frame, has_title(&all));
    assert!(has_title(&all), "setup: the title change is not in v2's journal: {all}");
    assert!(cursor <= v2.frame, "setup: the old cursor {cursor} is past v2's frame {}", v2.frame);
    let mut wrong = 0;
    let distinct = all["session"].is_string() && all["session"] != session;
    println!("sessions: v1 {session}, v2 {}{}", all["session"], if distinct { "" } else { "  WRONG" });
    wrong += !distinct as usize;
    for method in ["ui.lastChange", "ui.lastDamage", "app.logs"] {
        let r = ask(&v2, &b, &styles, &sb, method, json!({ "since": cursor, "session": session }));
        let ok = r["reset"] == true && (method != "ui.lastChange" || has_title(&r));
        println!("{method} since {cursor} of {session} at v2 frame {}: reset {} title {}{}", v2.frame, r["reset"], has_title(&r), if ok { "" } else { "  WRONG" });
        wrong += !ok as usize;
    }
    let perf = ask(&v2, &b, &styles, &sb, "app.perf", json!({ "since": cursor, "session": session }));
    let ok = perf["since"]["reset"] == true;
    println!("app.perf since {cursor} of {session}: reset {}{}", perf["since"]["reset"], if ok { "" } else { "  WRONG" });
    wrong += !ok as usize;

    // The other direction: the new session's own cursor, with its own
    // session, is not a reset, and the change before it is not repeated.
    let own = all["session"].clone();
    for method in ["ui.lastChange", "ui.lastDamage", "app.logs"] {
        let r = ask(&v2, &b, &styles, &sb, method, json!({ "since": 3, "session": own }));
        let ok = r["reset"] == false && !has_title(&r);
        println!("{method} since 3 of its own session: reset {} title {}{}", r["reset"], has_title(&r), if ok { "" } else { "  WRONG" });
        wrong += !ok as usize;
    }
    println!("wrong {wrong} / 8 (bound 0)");
    assert_eq!(wrong, 0);
}

/// A `session` that is not a string is refused, not ignored.
#[test]
fn a_malformed_session_is_refused() {
    let a = Bar::default();
    let styles = pass::default_styles(&a);
    let sa = [NodeState::default(); Bar::NODE_COUNT];
    let agent = Agent::new();
    let t = TreeRef::of_root(&a, &styles, &sa);
    for method in ["ui.lastChange", "ui.lastDamage", "app.logs", "app.perf"] {
        let r = agent.dispatch(&t, &json!({ "jsonrpc": "2.0", "id": 1, "method": method, "params": { "since": 0, "session": 7 } }));
        println!("{method} session 7: {}", r["error"]);
        assert_eq!(r["error"]["code"], -32602, "{method}: {r}");
    }
}
