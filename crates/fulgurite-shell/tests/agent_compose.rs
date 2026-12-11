//! **`input.compose` routes through the window's own path** — M48/T48.13.
//!
//! The index assigned it (no plan added it): without it IME is covered
//! only by headless host tests, and the shadow oracle can never see a live
//! compose frame — R1-F2's, which M41/T41.1 closed. This is the headless
//! gate: a session driven as the window drives it, a field focused by a
//! click, "abc" typed by preedit and then committed, each through
//! `Session::agent`. **The live leg — `agent_drive.sh`'s Boundaries leg
//! with the oracle judging those frames — waits for M41/T41.2b.**

use fulgurite::prelude::*;
use fulgurite::Color;
use fulgurite_shell::session::{FrameSource, FrameTimes, Local, Crashing, Screen, Session};
use fulgurite_shell::Host;
use fulgurite_widgets::prelude::*;
use serde_json::Value;

#[derive(StaticTree, Default)]
#[widget(column, spacing = 8.0)]
struct Ui {
    #[widget_id("field")]
    field: TextInput<String>,
}

#[derive(DeriveApp, Default)]
struct Form {
    #[tree]
    ui: Ui,
}

struct Blind;

impl Screen for Blind {
    fn present(&mut self, _src: &mut dyn FrameSource, _page: Color) -> FrameTimes {
        Default::default()
    }
    fn frame_rgba(&mut self) -> Option<(u32, u32, &[u8])> {
        None
    }
    fn fetch_rgba(&mut self) -> Option<(u32, u32, Vec<u8>)> {
        None
    }
}

fn ask(s: &mut Local<Form, Crashing>, method: &str, params: &str) -> Value {
    let req = format!(r#"{{"jsonrpc":"2.0","id":1,"method":"{method}","params":{params}}}"#);
    serde_json::from_str(&s.agent(&req, &mut Blind)).expect("the reply is JSON")
}

#[test]
fn preedit_then_commit_types_into_the_focused_field() {
    let host: Host<Form, _, _> = Host::new(Form::default(), 320, 120);
    let mut s = Local::from_host(host, "agent-compose", Color(255, 255, 255, 255), Crashing);
    fulgurite_shell::fonts::lend(&mut s);
    s.frame(0.0, 320, 120);
    s.agent_frame_done(Default::default());
    let r = ask(&mut s, "input.click", r##"{"selector":"#field"}"##);
    assert_eq!(r["result"]["handled"], true, "setup: the click did not focus the field: {r}");
    s.frame(16.0, 320, 120);
    s.agent_frame_done(Default::default());

    let mut judged = 0;
    for (params, want) in [
        (r#"{"text":"a"}"#, "a"),
        (r#"{"text":"ab"}"#, "ab"),
        (r#"{"text":"abc"}"#, "abc"),
        (r#"{"text":"abc","commit":true}"#, "abc"),
    ] {
        let r = ask(&mut s, "input.compose", params);
        assert!(r.get("error").is_none(), "{params}: {r}");
        s.frame(16.0, 320, 120);
        s.agent_frame_done(Default::default());
        let v = ask(&mut s, "ui.resolve", r##"{"selector":"#field"}"##);
        let shown = v["result"]["value"].as_str().unwrap_or("").to_string();
        println!("compose {params}: changed {}, field shows {shown:?} (want {want:?})", r["result"]["changed"]);
        assert_eq!(r["result"]["changed"], true, "{params}: the step changed nothing");
        assert_eq!(shown, want, "{params}");
        judged += 1;
    }
    println!("compose frames driven {judged} / bound >= 2 (the oracle's judgement is the live leg's, M41/T41.2b)");
    // A commit is not a preedit: a cancel after it leaves the text, where
    // a cancel after a preedit would drop it.
    let r = ask(&mut s, "input.compose", r#"{"cancel":true}"#);
    assert!(r.get("error").is_none(), "cancel: {r}");
    s.frame(16.0, 320, 120);
    let v = ask(&mut s, "ui.resolve", r##"{"selector":"#field"}"##);
    println!("cancel after the commit: field shows {}", v["result"]["value"]);
    assert_eq!(v["result"]["value"], "abc", "the commit did not commit");
    let r = ask(&mut s, "input.compose", "{}");
    assert_eq!(r["error"]["code"], -32602, "no text and no cancel must be refused: {r}");
}

/// `input.paste` (M45/T45.7) keeps T48.1's contract: its reply's `frame`
/// is the journal frame it lands in, so `since = frame - 1` finds it.
/// Pasted three times, because the two counters agree on a fresh session.
#[test]
fn a_paste_reply_names_the_journal_frame() {
    let host: Host<Form, _, _> = Host::new(Form::default(), 320, 120);
    let mut s = Local::from_host(host, "agent-paste-frame", Color(255, 255, 255, 255), Crashing);
    fulgurite_shell::fonts::lend(&mut s);
    s.frame(0.0, 320, 120);
    s.agent_frame_done(Default::default());
    ask(&mut s, "input.click", r##"{"selector":"#field"}"##);
    s.frame(16.0, 320, 120);
    s.agent_frame_done(Default::default());
    let field = ask(&mut s, "ui.resolve", r##"{"selector":"#field"}"##)["result"]["index"].as_u64().unwrap();
    for k in 1..=3 {
        let r = ask(&mut s, "input.paste", r#"{"text":"xy"}"#);
        let f = r["result"]["frame"].as_u64().expect("a paste names a frame");
        s.frame(16.0, 320, 120);
        s.agent_frame_done(Default::default());
        let lc = ask(&mut s, "ui.lastChange", &format!(r#"{{"since":{}}}"#, f - 1));
        let hit = lc["result"]["changed"].as_array().unwrap().iter().any(|c| c["index"].as_u64() == Some(field));
        println!("paste {k}: reply frame {f}, #field among the changes: {hit}");
        assert!(hit, "paste {k}: `since = reply.frame - 1` did not find the field: {lc}");
    }
}

/// **A preedit's `cursor` reaches the caret** — M100/T100.31
/// (R-o-platform-2): `input.compose` takes `cursor: [start, end]` as the
/// window takes winit's, and the session's caret goes to its end. Every
/// other shape is refused, and so is a cursor on a commit.
#[test]
fn a_preedit_cursor_places_the_caret() {
    let caret = |cursor: Option<&str>| -> (f64, Value) {
        let host: Host<Form, _, _> = Host::new(Form::default(), 320, 120);
        let mut s = Local::from_host(host, "agent-compose-cursor", Color(255, 255, 255, 255), Crashing);
        fulgurite_shell::fonts::lend(&mut s);
        s.frame(0.0, 320, 120);
        s.agent_frame_done(Default::default());
        let r = ask(&mut s, "input.click", r##"{"selector":"#field"}"##);
        assert_eq!(r["result"]["handled"], true, "setup: the click did not focus the field: {r}");
        s.frame(16.0, 320, 120);
        let params = match cursor {
            Some(c) => format!(r#"{{"text":"abc","cursor":{c}}}"#),
            None => r#"{"text":"abc"}"#.to_owned(),
        };
        let r = ask(&mut s, "input.compose", &params);
        s.frame(16.0, 320, 120);
        (s.caret_rect().map_or(-1.0, |c| c[0] as f64), r)
    };
    let (end, _) = caret(None);
    let (one, r1) = caret(Some("[1,1]"));
    let (zero, r0) = caret(Some("[0,0]"));
    println!("caret x: no cursor {end}, [1,1] {one}, [0,0] {zero}");
    assert!(r1.get("error").is_none() && r0.get("error").is_none(), "a cursor was refused: {r1} {r0}");
    assert!(zero < one && one < end, "the caret did not follow the cursor: {zero} {one} {end}");
    for bad in ["[1]", "[1,2,3]", "\"1\"", "[-1,1]", "[1.5,2]"] {
        let (_, r) = caret(Some(bad));
        println!("cursor {bad}: {}", r["error"]["message"]);
        assert_eq!(r["error"]["code"], -32602, "cursor {bad} was not refused: {r}");
    }
    let host: Host<Form, _, _> = Host::new(Form::default(), 320, 120);
    let mut s = Local::from_host(host, "agent-compose-cursor", Color(255, 255, 255, 255), Crashing);
    let r = ask(&mut s, "input.compose", r#"{"text":"abc","commit":true,"cursor":[1,1]}"#);
    assert_eq!(r["error"]["code"], -32602, "a commit with a cursor was not refused: {r}");
}
