//! **Every agent method that sends text treats a line break as the field
//! does** — M100/T100.9 (`docs/plan-review-fixes-fc924cb5.md`,
//! R-o-agent-reload-macros-2).
//!
//! `input.fill` typed its text before it checked it, so a fill of "ab\ncd"
//! into a single-line field pressed Enter there (the field submitted) and
//! only then refused, with the field holding "abcd". Now a fill refuses a
//! line break into a node that takes none before it posts anything.
//!
//! The family is the methods `fulgurite_agent::TEXT_METHODS` marks (the
//! index's `methods` scan refuses a method that reads a `text` parameter
//! without the mark). Each is sent "a<sep>b" for every character
//! `fulgurite::text::ends_line` names, `\r\n` too, into a single-line
//! `TextInput` and a multi-line `TextArea`, in a live session through the
//! agent: **no Enter reaches the single-line field or its ancestors**
//! (the field does not submit, the program's key hook hears none, and its
//! value holds no break), and
//! **the multi-line field stores "a\nb"**. A fill into the single-line
//! field is refused and leaves the field as it was, unfocused. The table
//! of methods by characters by fields is printed.

use fulgurite::prelude::*;
use fulgurite::{Event, Key, Mods};
use fulgurite_shell::program::{application, KeyOutcome, Program};
use fulgurite_shell::session::{Local, Offscreen, Recovering, Session};
use fulgurite_widgets::prelude::*;
use serde_json::{json, Value};

const W: u32 = 320;
const H: u32 = 240;

#[derive(StaticTree, Default)]
#[widget(column, spacing = 8.0)]
struct Ui {
    #[widget_id("name")]
    name: TextInput,
    #[widget_id("area")]
    area: TextArea,
}

#[derive(Default)]
struct Heard {
    /// Enter presses the program's key hook heard: an Enter no node took.
    enters: u32,
}

#[derive(DeriveApp, Default)]
struct Fx {
    #[tree]
    ui: Ui,
    #[state]
    heard: Heard,
}

fn boot() -> Fx {
    let mut f = Fx::default();
    f.ui.name.set_str("keep");
    f
}

fn on_key(h: &mut Heard, key: Key, _: Mods) -> KeyOutcome {
    if key == Key::Enter {
        h.enters += 1;
    }
    KeyOutcome::Ignored
}

fn program() -> Program<Fx> {
    application(boot).size(W, H).on_key(on_key)
}

fn seps() -> Vec<String> {
    (0..=0x10ffffu32)
        .filter_map(char::from_u32)
        .filter(|&c| fulgurite::text::ends_line(c))
        .map(String::from)
        .chain(["\r\n".to_string()])
        .collect()
}

/// One (method, separator, field) case: `(cell, failure)`.
fn case(method: &str, sep: &str, field: &str) -> (String, Option<String>) {
    let mut s = Local::from_program(program(), Recovering);
    let mut screen = Offscreen::new(W, H, None);
    let _ = s.frame(16.0, W, H);
    let agent = fulgurite_agent::Agent::new();
    let mut live = s.live(&mut screen);
    let mut call = |m: &str, p: Value| agent.dispatch_input(&mut live, &json!({ "jsonrpc": "2.0", "id": 1, "method": m, "params": p }));
    let sel = format!("#{field}");
    let text = format!("a{sep}b");
    if method != "input.fill" {
        let r = call("input.click", json!({ "selector": sel }));
        assert!(r.get("error").is_none(), "setup: input.click {sel} answered {r}");
    }
    let r = match method {
        "input.fill" => call(method, json!({ "selector": sel, "text": text })),
        "input.compose" => call(method, json!({ "text": text, "commit": true })),
        _ => call(method, json!({ "text": text })),
    };
    drop(live);
    let err = r.get("error").map(|e| e["code"].clone());
    let (value, submitted, enters, focus) = {
        let app = &mut s.host.app;
        let v = if field == "name" { app.ui.name.as_str().to_string() } else { app.ui.area.as_str().to_string() };
        (v, app.ui.name.take_submitted(), app.heard.enters, s.host.input.focus)
    };
    let cell = format!("{method} {sep:?} #{field}: value {value:?}, submitted {submitted}, key hook Enters {enters}, error {err:?}");
    let bad = if field == "name" {
        let refused_cleanly = method != "input.fill" || (err.is_some() && value == "keep" && focus.is_none());
        let held = value.chars().any(fulgurite::text::ends_line);
        (submitted || enters > 0 || held || !refused_cleanly).then(|| {
            format!("{cell}: an Enter reached the single-line field or its ancestors, its value holds a break, or a fill acted before refusing (focus {focus:?})")
        })
    } else {
        (value != "a\nb" || err.is_some()).then(|| format!("{cell}: the multi-line field does not hold \"a\\nb\""))
    };
    (cell, bad)
}

/// **Methods by characters by field kinds**, floor `input.fill` and
/// `input.paste`.
#[test]
fn every_text_method_treats_a_line_break_as_the_field_does() {
    let methods = fulgurite_agent::TEXT_METHODS;
    assert!(
        methods.contains(&"input.fill") && methods.contains(&"input.paste"),
        "setup: the marked methods {methods:?} lack the floor, input.fill and input.paste"
    );
    let mut bad = Vec::new();
    let mut n = 0;
    for m in methods {
        for sep in seps() {
            for field in ["name", "area"] {
                let (cell, b) = case(m, &sep, field);
                n += 1;
                println!("{cell}");
                bad.extend(b);
            }
        }
    }
    println!("text methods: {} methods x {} characters x 2 fields = {n} cases, {} failures", methods.len(), seps().len(), bad.len());
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

/// The setup the matrix leans on: a plain Enter in the single-line field
/// submits, so a submitted flag is how an Enter that reached it shows.
#[test]
fn an_enter_in_the_single_line_field_submits() {
    let mut s = Local::from_program(program(), Recovering);
    let _ = s.frame(16.0, W, H);
    let i = fulgurite::style::index_of_wid(<Ui as Widget>::SUB_TABLE, "name").expect("#name");
    let st = s.host.states[i];
    s.host.post(Event::down(st.pos.x + 4.0, st.pos.y + st.size.h / 2.0));
    s.host.post(Event::up(st.pos.x + 4.0, st.pos.y + st.size.h / 2.0));
    s.host.post(Event::Key { key: Key::Enter, down: true });
    s.host.post(Event::Key { key: Key::Enter, down: false });
    s.host.pump();
    let submitted = s.host.app.ui.name.take_submitted();
    println!("Enter in #name: submitted {submitted} (want true)");
    assert!(submitted, "setup: an Enter in the single-line field does not submit, so the matrix could not see one");
}
