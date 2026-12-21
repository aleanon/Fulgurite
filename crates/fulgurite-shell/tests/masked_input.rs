//! **A masked `TextInput` lets its secret out through no path** —
//! M104/T104.8, issue #12 (`docs/plan-issues-m104.md`).
//!
//! A field masked with `TextInput::set_masked(true)` draws one bullet
//! (U+2022) per grapheme in place of its text, and the family of paths that
//! read a field's text out of it was enumerated from the code, not from the
//! plan's list:
//!
//! | path | where it reads the text | case here |
//! |---|---|---|
//! | the painted run | `TextInput::paint`'s `text_weighted` | the session's display list |
//! | copy and cut | `Node::selection`, through `Host::copy` and `Session::copy`, which Ctrl+C, Ctrl+X (`fulgurite-winit`'s `keys::clipboard_shortcut`: a cut is decided by the copy) and the window's `app.copy` all read | `Session::copy` after select-all |
//! | the agent | `Node::observe`'s value, which `ui.getTree`, `ui.resolve`, the journal (`ui.lastChange`) and every other query serialise through `observe::node_json` | every `Query` method in `fulgurite_agent::METHODS`, each answer searched |
//! | the platform tree | the same `observe`, through `Host::accessibility_tree` | the whole `TreeUpdate`, searched; the role is a password's |
//!
//! The audit's probe (`TextInput::probe`) measures the run the field
//! shows too, so its natural size is the bullets', but nothing it answers
//! reaches out: a text field scrolls, so its natural width is never a
//! truncation finding's, and an injection measuring the value leaves every
//! answer here unchanged. It is kept for the one-string rule, not asserted.
//!
//! **No path exists** for the other two the plan names, so nothing is
//! asserted for them: the window hands an input method its caret rect and
//! whether it is allowed (`fulgurite-winit`'s `ime.rs`, `ImeWindow`), and
//! no surrounding text; and no widget starts a drag, so nothing drags text
//! out. `Reloadable::save` keeps the text across a hot swap, in the
//! process, as it keeps every field's: that is state, not output.
//!
//! The secret holds a flag (two code points, one grapheme) and a combining
//! accent, so a bullet that stood for a code point rather than a grapheme
//! shows as a count, and the needles searched for are every run of four
//! characters of it, so a path that leaked a part of it is found too.
//! `the_paths_carry_the_text_unmasked` runs the same paths on the same
//! fields unmasked and requires each to carry the secret, so a path that
//! could never show it is not mistaken for one that hid it.
//!
//! **The members**: `TextInput`, and the two composites that publish a
//! public `TextInput`'s text as their own value, `SearchField` (its
//! `field`) and `Combobox` (its `trigger`), which publish what the field
//! shows. `NumberInput` keeps its field private and offers no mask, and a
//! number is not a secret; `TextArea` is its own editor, and a multi-line
//! secret is not a field anyone builds.

use fulgurite::prelude::*;
use fulgurite_shell::program::{application, Program};
use fulgurite_shell::session::{Local, Offscreen, Recovering, Session};
use fulgurite_widgets::prelude::*;
use serde_json::{json, Value};

const W: u32 = 320;
const H: u32 = 240;
/// Ten graphemes: eight letters and digits no answer spells, a flag, and
/// `e` with a combining acute.
const SECRET: &str = "Qx7Kz9vW\u{1f1f3}\u{1f1f4}e\u{301}";
const GRAPHEMES: usize = 10;

/// The composites that publish a public `TextInput`'s text as their own
/// value: a `SearchField`'s `field` and a `Combobox`'s `trigger`. Each has
/// a secret of its own, so the setup can tell which node carried which.
const SEARCH_SECRET: &str = "Jq4Rt8mH";
const COMBO_SECRET: &str = "Vy3Pd6sN";

#[derive(StaticTree, Default)]
#[widget(column, spacing = 8.0)]
struct Ui {
    #[widget_id("pw")]
    pw: TextInput,
    #[widget_id("search")]
    search: SearchField,
    #[widget_id("combo")]
    combo: Combobox<2>,
}

#[derive(DeriveApp, Default)]
struct Fx {
    #[tree]
    ui: Ui,
}

fn boot_masked() -> Fx {
    let mut f = boot_plain();
    f.ui.pw.set_masked(true);
    f.ui.search.field.set_masked(true);
    f.ui.combo.trigger.set_masked(true);
    f
}

fn boot_plain() -> Fx {
    let mut f = Fx::default();
    f.ui.pw.set_str(SECRET);
    f.ui.search.field.set_str(SEARCH_SECRET);
    f.ui.combo = Combobox::new(["one", "two"]);
    f.ui.combo.trigger.set_str(COMBO_SECRET);
    f
}

fn program(masked: bool) -> Program<Fx> {
    application(if masked { boot_masked } else { boot_plain }).size(W, H)
}

/// Every run of four characters of each secret: a leak of any part of one
/// holds one. Four, not three: "nte" is in `pointer_mix`, and a needle an
/// ordinary answer spells finds nothing about the field.
fn needles_of(secret: &str) -> Vec<String> {
    let cs: Vec<char> = secret.chars().collect();
    cs.windows(4).map(|w| w.iter().collect()).collect()
}

fn needles() -> Vec<String> {
    [SECRET, SEARCH_SECRET, COMBO_SECRET].iter().flat_map(|s| needles_of(s)).collect()
}

fn leaks(hay: &str) -> Vec<String> {
    needles().into_iter().filter(|n| hay.contains(n.as_str())).collect()
}

/// What each path carries, as text, after the field is focused and its
/// whole value selected, so copy has a selection to give.
fn paths(masked: bool) -> Vec<(&'static str, String)> {
    let mut s = Local::from_program(program(masked), Recovering);
    let mut screen = Offscreen::new(W, H, None);
    let _ = s.frame(16.0, W, H);
    // A combobox whose trigger holds text no option reads opens its list
    // (it is a query), and a press outside an open list only dismisses it;
    // the setup closes it so the first click lands on `#pw`.
    s.host.app.ui.combo.list.open = false;
    let _ = s.frame(16.0, W, H);
    let agent = fulgurite_agent::Agent::new();
    let mut out = Vec::new();
    {
        let mut live = s.live(&mut screen);
        let mut call = |m: &str, p: Value| agent.dispatch_input(&mut live, &json!({ "jsonrpc": "2.0", "id": 1, "method": m, "params": p }));
        let r = call("input.click", json!({ "selector": "#pw" }));
        assert!(r.get("error").is_none(), "setup: input.click #pw answered {r}");
        let r = call("input.key", json!({ "key": "a", "mods": ["ctrl"] }));
        assert!(r.get("error").is_none(), "setup: Ctrl+A answered {r}");
    }
    let sel = s.host.app.ui.pw.selection();
    assert_eq!(sel, Some(0..SECRET.len()), "setup: Ctrl+A did not select the whole value (masked={masked})");
    {
        let mut live = s.live(&mut screen);
        let mut call = |m: &str, p: Value| agent.dispatch_input(&mut live, &json!({ "jsonrpc": "2.0", "id": 1, "method": m, "params": p }));
        // Every query the agent answers, each with the field's selector:
        // the journal's, the tree's, the lint's and the rest.
        let mut answers = String::new();
        let mut asked = 0;
        for (m, class) in fulgurite_agent::METHODS {
            if *class != fulgurite_agent::MethodClass::Query {
                continue;
            }
            for p in [json!({ "selector": "#pw" }), json!({})] {
                answers.push_str(&call(m, p).to_string());
                asked += 1;
            }
        }
        println!("masked={masked}: {asked} agent queries asked");
        assert!(asked >= 20, "setup: only {asked} agent queries were asked");
        out.push(("the agent's answers", answers));
    }
    let _ = s.frame(16.0, W, H);
    let sel = s.host.app.ui.pw.selection();
    assert_eq!(sel, Some(0..SECRET.len()), "setup: the agent's queries dropped the selection (masked={masked})");
    assert!(s.host.input.focus.is_some(), "setup: the field is not focused (masked={masked})");
    let list = &s.host.list;
    let painted: String = list
        .cmds
        .iter()
        .filter_map(|c| match c {
            fulgurite::Cmd::Text { text, .. } => Some(list.str_of(*text).to_string()),
            _ => None,
        })
        .collect::<Vec<_>>()
        .join("|");
    println!("masked={masked}: painted runs {painted:?}");
    out.push(("the painted run", painted));
    out.push(("copy (Ctrl+C, Ctrl+X, app.copy)", s.copy().unwrap_or_default()));
    out.push(("the platform tree", format!("{:?}", s.host.accessibility_tree("t"))));
    out
}

/// **Masked, the secret is in no path**, and the painted run is one
/// bullet a grapheme.
#[test]
fn a_masked_field_lets_its_secret_out_through_no_path() {
    let mut bad = Vec::new();
    for (path, carried) in paths(true) {
        let l = leaks(&carried);
        println!("masked: {path}: {} of {} needles found (bound 0)", l.len(), needles().len());
        if !l.is_empty() {
            for n in &l {
                let at = carried.find(n.as_str()).unwrap();
                let lo = carried.floor_char_boundary(at.saturating_sub(60));
                let hi = carried.ceil_char_boundary((at + 60).min(carried.len()));
                println!("  {n:?} in {:?}", &carried[lo..hi]);
            }
            bad.push(format!("{path} carries {l:?}"));
        }
        if path == "the painted run" {
            let want = GRAPHEMES + SEARCH_SECRET.len() + COMBO_SECRET.len();
            let bullets = carried.chars().filter(|&c| c == '\u{2022}').count();
            println!("masked: the painted runs hold {bullets} bullets for {want} graphemes");
            if bullets != want {
                bad.push(format!("the painted runs hold {bullets} bullets, not {want}"));
            }
        }
    }
    assert!(bad.is_empty(), "a masked field leaks:\n{}", bad.join("\n"));
}

/// **Unmasked, every path carries it** — the setup: each check above can
/// see the secret when it is there to see.
#[test]
fn the_paths_carry_the_text_unmasked() {
    for (path, carried) in paths(false) {
        // Copy reads the focused field alone; every other path, all three.
        let secrets: &[&str] = if path.starts_with("copy") { &[SECRET] } else { &[SECRET, SEARCH_SECRET, COMBO_SECRET] };
        for secret in secrets {
            let n = needles_of(secret);
            let found = n.iter().filter(|x| carried.contains(x.as_str())).count();
            println!("unmasked: {path}: {found} of {} needles of {secret:?} found (setup: > 0)", n.len());
            assert!(found > 0, "setup: {path} does not carry {secret:?} even unmasked, so its masked check proves nothing");
        }
    }
}

/// The platform tree names a masked field a password field.
#[test]
fn a_masked_field_is_a_password_field_to_a_reader() {
    use fulgurite::observe::accesskit::{NodeId, Role};
    for masked in [false, true] {
        let mut s = Local::from_program(program(masked), Recovering);
        let _ = s.frame(16.0, W, H);
        let i = fulgurite::style::index_of_wid(<Ui as fulgurite::Widget>::SUB_TABLE, "pw").expect("#pw");
        let tree = s.host.accessibility_tree("t");
        let (_, n) = tree.nodes.iter().find(|(id, _)| *id == NodeId(i as u64 + 1)).expect("the field is in the tree");
        println!("masked={masked}: role {:?}, value {:?}", n.role(), n.value());
        let want = if masked { Role::PasswordInput } else { Role::TextInput };
        assert_eq!(n.role(), want, "masked={masked}: the field's role");
    }
}

/// One agent call against the session, outside any held borrow, so the
/// display list can be read between calls.
fn call<A: fulgurite::App + 'static>(
    s: &mut Local<A, Recovering>,
    screen: &mut Offscreen,
    agent: &fulgurite_agent::Agent,
    m: &str,
    p: Value,
) -> Value {
    let mut live = s.live(screen);
    let r = agent.dispatch_input(&mut live, &json!({ "jsonrpc": "2.0", "id": 1, "method": m, "params": p }));
    assert!(r.get("error").is_none(), "setup: {m} {p} answered {r}");
    r
}

/// The caret's rect in the list: the one 1 px wide rect (`CARET_W`), in
/// the focused field alone.
fn caret_x(list: &fulgurite::DisplayList) -> f32 {
    let xs: Vec<f32> = list
        .cmds
        .iter()
        .filter_map(|c| match c {
            fulgurite::Cmd::Rect { rect, .. } if (rect[2] - rect[0] - 1.0).abs() < 1e-3 => Some(rect[0]),
            _ => None,
        })
        .collect();
    assert_eq!(xs.len(), 1, "setup: {} caret rects in the list, not 1", xs.len());
    xs[0]
}

/// Where the caret is drawn at each grapheme boundary, Home to End, and
/// the caret's offset in the value at each.
fn caret_stops(masked: bool) -> (Vec<f32>, Vec<usize>) {
    let mut s = Local::from_program(program(masked), Recovering);
    let mut screen = Offscreen::new(W, H, None);
    let _ = s.frame(16.0, W, H);
    s.host.app.ui.combo.list.open = false;
    let _ = s.frame(16.0, W, H);
    let agent = fulgurite_agent::Agent::new();
    call(&mut s, &mut screen, &agent, "input.click", json!({ "selector": "#pw" }));
    call(&mut s, &mut screen, &agent, "input.key", json!({ "key": "Home" }));
    let (mut xs, mut at) = (Vec::new(), Vec::new());
    for _ in 0..=GRAPHEMES {
        let _ = s.frame(16.0, W, H);
        xs.push(caret_x(&s.host.list));
        at.push(s.host.app.ui.pw.caret());
        call(&mut s, &mut screen, &agent, "input.key", json!({ "key": "Right" }));
    }
    (xs, at)
}

/// **The caret steps one bullet a grapheme**: on a masked field each step
/// is the same width, a bullet's, and the caret stops at every grapheme
/// boundary of the value. Unmasked, the same walk's steps differ (`Q`
/// against the flag), which is what makes the equal-step check able to
/// fail.
#[test]
fn the_caret_steps_one_bullet_a_grapheme() {
    let spread = |xs: &[f32]| {
        let d: Vec<f32> = xs.windows(2).map(|w| w[1] - w[0]).collect();
        let lo = d.iter().cloned().fold(f32::INFINITY, f32::min);
        let hi = d.iter().cloned().fold(f32::NEG_INFINITY, f32::max);
        (d, lo, hi)
    };
    let (plain, _) = caret_stops(false);
    let (_, lo, hi) = spread(&plain);
    println!("unmasked: steps {lo:.2}..{hi:.2} px (setup: spread > 1)");
    assert!(hi - lo > 1.0, "setup: the unmasked steps are equal too ({lo}..{hi}), so equal steps prove nothing");

    let (xs, at) = caret_stops(true);
    let (d, lo, hi) = spread(&xs);
    println!("masked: carets {xs:?}\nmasked: offsets {at:?}\nmasked: steps {lo:.3}..{hi:.3} px (bound: spread < 0.01, step > 2)");
    assert!(lo > 2.0, "masked: a step of {lo} px: the caret did not move a bullet ({d:?})");
    assert!(hi - lo < 0.01, "masked: steps of {lo}..{hi} px, not one bullet each ({d:?})");
    assert_eq!(at, [0, 1, 2, 3, 4, 5, 6, 7, 8, 16, SECRET.len()], "masked: the caret's offsets in the value");
}

/// **A press on a bullet places the caret at that bullet's grapheme**: a
/// press on the right half of the flag's bullet lands after the flag,
/// whose two code points take 8 bytes, and one on its left half before
/// it. A double click on a bullet selects the whole masked value, and
/// does not tell where a word ends.
#[test]
fn a_press_on_a_bullet_lands_on_its_grapheme() {
    let (xs, _) = caret_stops(true);
    let mut s = Local::from_program(program(true), Recovering);
    let mut screen = Offscreen::new(W, H, None);
    let _ = s.frame(16.0, W, H);
    s.host.app.ui.combo.list.open = false;
    let _ = s.frame(16.0, W, H);
    let agent = fulgurite_agent::Agent::new();
    let r = call(&mut s, &mut screen, &agent, "input.click", json!({ "selector": "#pw" }));
    let y = r["result"]["at"][1].as_f64().expect("the click's point");
    // The flag is the ninth grapheme: its bullet is between stops 8 and 9.
    for (x, want) in [(xs[8] + 0.75 * (xs[9] - xs[8]), 16usize), (xs[8] + 0.25 * (xs[9] - xs[8]), 8)] {
        call(&mut s, &mut screen, &agent, "input.click", json!({ "x": x, "y": y }));
        let got = s.host.app.ui.pw.caret();
        println!("masked: a press at x {x:.1} put the caret at byte {got} (want {want})");
        assert_eq!(got, want, "masked: a press at {x} on the flag's bullet");
    }
    call(&mut s, &mut screen, &agent, "input.click", json!({ "x": xs[2] + 1.0, "y": y, "clicks": 2 }));
    let sel = s.host.app.ui.pw.selection();
    println!("masked: a double click selected {sel:?}");
    assert_eq!(sel, Some(0..SECRET.len()), "masked: a double click on a bullet");
}

/// A URL with only its password masked.
fn url_part(t: &str) -> std::ops::Range<usize> {
    let a = t.find(':').map_or(t.len(), |i| i + 1);
    let b = t[a..].find('@').map_or(t.len(), |i| a + i);
    a..b
}

#[derive(StaticTree, Default)]
#[widget(column)]
struct UrlUi {
    #[widget_id("url")]
    url: TextInput,
}

#[derive(DeriveApp, Default)]
struct UrlFx {
    #[tree]
    ui: UrlUi,
}

fn boot_url() -> UrlFx {
    let mut f = UrlFx::default();
    f.ui.url.set_str("user:Qx7Kz9vW@host");
    f.ui.url.set_masked(true);
    f.ui.url.set_mask_part(Some(url_part));
    f
}

fn painted(list: &fulgurite::DisplayList) -> String {
    list.cmds
        .iter()
        .filter_map(|c| match c {
            fulgurite::Cmd::Text { text, .. } => Some(list.str_of(*text).to_string()),
            _ => None,
        })
        .collect()
}

/// **Partial masking is the same run with a range**: `user:` and `@host`
/// show and copy, the password does neither, and a character typed into
/// it is hidden in the frame it appears, because the part is asked of the
/// value at each shaping rather than stored.
#[test]
fn a_partly_masked_field_hides_only_its_part() {
    let mut s = Local::from_program(application(boot_url).size(W, H), Recovering);
    let mut screen = Offscreen::new(W, H, None);
    let _ = s.frame(16.0, W, H);
    let shown = painted(&s.host.list);
    println!("partial: painted {shown:?}");
    assert_eq!(shown, "user:\u{2022}\u{2022}\u{2022}\u{2022}\u{2022}\u{2022}\u{2022}\u{2022}@host");
    let agent = fulgurite_agent::Agent::new();
    call(&mut s, &mut screen, &agent, "input.click", json!({ "selector": "#url" }));
    call(&mut s, &mut screen, &agent, "input.key", json!({ "key": "Home" }));
    for _ in 0..4 {
        call(&mut s, &mut screen, &agent, "input.key", json!({ "key": "Right", "mods": ["shift"] }));
    }
    let a = s.copy();
    call(&mut s, &mut screen, &agent, "input.key", json!({ "key": "Right", "mods": ["shift"] }));
    call(&mut s, &mut screen, &agent, "input.key", json!({ "key": "Right", "mods": ["shift"] }));
    let b = s.copy();
    println!("partial: copy of the clear part {a:?}, of one character more {b:?}");
    assert_eq!(a.as_deref(), Some("user"), "partial: the clear part copies");
    assert_eq!(b, None, "partial: a selection into the masked part copies nothing");
    call(&mut s, &mut screen, &agent, "input.key", json!({ "key": "End" }));
    for _ in 0..5 {
        call(&mut s, &mut screen, &agent, "input.key", json!({ "key": "Left" }));
    }
    call(&mut s, &mut screen, &agent, "input.type", json!({ "text": "Z" }));
    assert_eq!(s.host.app.ui.url.as_str(), "user:Qx7Kz9vWZ@host", "setup: the typed character landed");
    let _ = s.frame(16.0, W, H);
    let shown = painted(&s.host.list);
    println!("partial: after typing, painted {shown:?}");
    assert!(!shown.contains('Z'), "partial: the typed character shows: {shown:?}");
    assert_eq!(shown.chars().filter(|&c| c == '\u{2022}').count(), 9, "partial: bullets after typing");
    let tree = s.host.accessibility_tree("t");
    let (_, n) = tree.nodes.iter().find(|(_, n)| n.value().is_some_and(|v| v.contains("@host"))).expect("the field");
    println!("partial: role {:?}, value {:?}", n.role(), n.value());
    assert_eq!(n.role(), fulgurite::observe::accesskit::Role::TextInput, "partial: the role");
    assert!(!n.value().unwrap().contains("Qx7K"), "partial: the reader's value carries the password");
}
