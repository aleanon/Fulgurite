//! **`input.paste` pastes, through the session a window drives** —
//! M45/T45.7. The drive harness pastes into a `TextArea` with it, and a
//! recorded session keeps it as a paste rather than as typing.
//!
//! The answer is what the node **kept**, so a single-line field reports
//! fewer characters than it was given, and a host that cannot paste says
//! so rather than answering 0.

use fulgurite::prelude::*;
use fulgurite::{Color, Event, Key};
use fulgurite_shell::session::{FrameSource, Local, Crashing, Screen, Session};
use fulgurite_shell::Host;
use fulgurite_widgets::TextArea;
use serde_json::Value;

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct Ui {
    #[widget_id("area")]
    area: TextArea,
}

#[derive(DeriveApp, Default)]
struct Fx {
    #[tree]
    ui: Ui,
}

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

#[test]
fn input_paste_reaches_the_focused_area_as_one_edit() {
    let mut s: Local<Fx, Crashing> = Local::from_host(Host::new(Fx::default(), 300, 200), "paste", Color(255, 255, 255, 255), Crashing);
    fulgurite_shell::fonts::lend(&mut s);
    s.frame(0.0, 300, 200);
    s.post(Event::Key { key: Key::Tab, down: true });
    s.frame(0.0, 300, 200);
    assert_eq!(s.host.input.focus, Some(1), "setup: Tab did not focus the area");
    let f0 = s.host.frame_number();
    let req = r#"{"jsonrpc":"2.0","id":1,"method":"input.paste","params":{"text":"ab\r\ncd\u0007"}}"#;
    let reply: Value = serde_json::from_str(&s.agent(req, &mut Blind)).expect("JSON");
    println!("reply {reply}; area {:?}; frames {}", s.host.app.ui.area.as_str(), s.host.frame_number() - f0);
    assert_eq!(reply["result"]["kept"], 5, "{reply}");
    assert_eq!(reply["result"]["chars"], 7, "{reply}");
    assert_eq!(s.host.app.ui.area.as_str(), "ab\ncd");
    assert_eq!(s.host.frame_number() - f0, 1, "a paste is one pump");
}

/// **A burst typed into a small queue all lands** — M92/T92.99
/// (R-g-close-20). The agent feeds a burst half the host's queue at a
/// time. That half was a constant 32, half of the 64 the host's queue
/// used to be, so a session whose program asked for sixteen slots was fed
/// thirty-two between pumps and lost sixteen of each.
#[test]
fn input_type_feeds_a_small_queue_what_it_holds() {
    let mut host = Host::new(Fx::default(), 300, 200);
    host.set_input_capacity(16);
    let mut s: Local<Fx, Crashing> = Local::from_host(host, "type", Color(255, 255, 255, 255), Crashing);
    fulgurite_shell::fonts::lend(&mut s);
    s.frame(0.0, 300, 200);
    s.post(Event::Key { key: Key::Tab, down: true });
    s.frame(0.0, 300, 200);
    assert_eq!(s.host.input.focus, Some(1), "setup: Tab did not focus the area");
    assert_eq!(s.host.input_capacity(), 16, "setup: the queue holds 16");

    let text: String = (0..100).map(|k| (b'a' + (k % 26) as u8) as char).collect();
    let req = serde_json::json!({"jsonrpc":"2.0","id":1,"method":"input.type","params":{"text":text}}).to_string();
    let reply: Value = serde_json::from_str(&s.agent(&req, &mut Blind)).expect("JSON");
    let landed = s.host.app.ui.area.as_str().chars().count();
    println!(
        "100 characters typed into a queue of 16: {landed} landed (want 100), {} dropped (want 0); reply {reply}",
        s.host.dropped_inputs()
    );
    assert_eq!(landed, 100, "the agent fed the queue more than it holds");
    assert_eq!(s.host.dropped_inputs(), 0);
    assert_eq!(s.host.app.ui.area.as_str(), text);
}
