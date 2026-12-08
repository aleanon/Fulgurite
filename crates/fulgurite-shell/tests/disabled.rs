//! **A disabled control takes no input, and says so** — M57/A16
//! (`docs/plan-widget-fixes.md`).
//!
//! No widget had a disabled state at all (`docs/widget-audit.md` X12).
//! `Style::disabled` refuses hits, focus and activation — for the node and
//! for anything inside it — and fades what it paints.

use fulgurite::event::{Action, Key};
use fulgurite::style::{Patch, Rule, Selector};
use fulgurite::{App as DeriveApp, Event, EventCtx, StaticTree};
use fulgurite_shell::Host;
use fulgurite_widgets::ops::Button;

#[derive(StaticTree, Default)]
#[widget(row, spacing = 20.0)]
struct Ui {
    #[widget_id("off")]
    off: Button<App>,
    #[widget_id("on")]
    on: Button<App>,
}

#[derive(DeriveApp, Default)]
struct App {
    #[tree]
    ui: Ui,
    off: u32,
    on: u32,
}

fn host(disabled: bool) -> Host<App> {
    let mut app = App::default();
    app.ui.off.label = "Off";
    app.ui.off.on_click = Some(|s: &mut App, _: &EventCtx| s.off += 1);
    app.ui.on.label = "On";
    app.ui.on.on_click = Some(|s: &mut App, _: &EventCtx| s.on += 1);
    let mut h = Host::new(app, 300, 100);
    h.set_stylesheet(&[Rule::new(Selector::Id("off"), Patch::new().disabled(disabled))]);
    h.pump();
    h
}

fn centre(h: &Host<App>, wid: &str) -> (f32, f32) {
    let i = fulgurite::style::index_of_wid(<Ui as fulgurite::Widget>::SUB_TABLE, wid).unwrap();
    let s = h.states[i];
    (s.pos.x + s.size.w / 2.0, s.pos.y + s.size.h / 2.0)
}

fn click(h: &mut Host<App>, (x, y): (f32, f32)) -> bool {
    h.post(Event::PointerDown { x, y, button: fulgurite::PointerButton::Left, clicks: 1 });
    let a = h.pump();
    h.post(Event::PointerUp { x, y, button: fulgurite::PointerButton::Left });
    let b = h.pump();
    a || b
}

#[test]
fn a_disabled_button_is_not_pressed_not_focused_and_not_tabbed_to() {
    let mut h = host(true);
    let c = centre(&h, "off");
    let handled = click(&mut h, c);
    println!("click on the disabled button: handled={handled}, presses={}, focus={:?}", h.app.off, h.input.focus);
    assert!(!handled && h.app.off == 0, "the disabled button was pressed");
    assert_eq!(h.input.focus, None, "the press focused the disabled button");
    // An assistive technology's action takes the same refusal (M91/T91.10,
    // R-core-event-3): `input.invokeAction` or a screen reader pressing a
    // "Submit" disabled during a request must not submit twice.
    let off = fulgurite::style::index_of_wid(<Ui as fulgurite::Widget>::SUB_TABLE, "off").unwrap() as u32;
    h.post(Event::Action { node: off, action: Action::Default });
    let handled = h.pump();
    println!("Action::Default on the disabled button: handled={handled}, presses={} (want 0)", h.app.off);
    assert!(!handled && h.app.off == 0, "Action::Default pressed the disabled button");
    h.post(Event::Action { node: off, action: Action::Focus });
    let handled = h.pump();
    println!("Action::Focus on the disabled button: handled={handled}, focus={:?} (want None)", h.input.focus);
    assert_eq!(h.input.focus, None, "Action::Focus focused the disabled button");
    h.post(Event::Key { key: Key::Tab, down: true });
    h.pump();
    let on = fulgurite::style::index_of_wid(<Ui as fulgurite::Widget>::SUB_TABLE, "on").unwrap() as u32;
    assert_eq!(h.input.focus, Some(on), "Tab stopped on the disabled button");
}

/// The other direction: the same button, enabled, works — so the refusal
/// above is the flag and not a setup that could never land.
#[test]
fn the_same_button_enabled_is_pressed() {
    let mut h = host(false);
    let c = centre(&h, "off");
    assert!(click(&mut h, c), "the enabled button was not pressed");
    assert_eq!(h.app.off, 1);
    let off = fulgurite::style::index_of_wid(<Ui as fulgurite::Widget>::SUB_TABLE, "off").unwrap() as u32;
    h.post(Event::Action { node: off, action: Action::Default });
    assert!(h.pump(), "Action::Default on the enabled button was not handled");
    assert_eq!(h.app.off, 2, "Action::Default did not press the enabled button");
    h.input.focus = None;
    h.post(Event::Action { node: off, action: Action::Focus });
    h.pump();
    assert_eq!(h.input.focus, Some(off), "Action::Focus did not focus the enabled button");
}

/// **A disabled button does not advertise Focus** — M91/T91.10. A screen
/// reader offers what a node lists, and dispatch refuses `Focus` on a
/// disabled node, so listing it is a promise the framework breaks. Both
/// directions in one test: the enabled button lists it, so the refusal is
/// the flag and not a tree that never published the action. Runs under
/// `a11y`, which the workspace's dev-shape unifies on through the
/// showcase.
#[cfg(feature = "a11y")]
#[test]
fn a_disabled_button_does_not_advertise_focus() {
    use fulgurite::observe::accesskit::{Action as Ak, NodeId};
    let off = fulgurite::style::index_of_wid(<Ui as fulgurite::Widget>::SUB_TABLE, "off").unwrap();
    for disabled in [false, true] {
        let h = host(disabled);
        let tree = h.accessibility_tree("disabled");
        // A node's id is its table index plus one (AccessKit reserves 0).
        let (_, n) = tree.nodes.iter().find(|(id, _)| *id == NodeId(off as u64 + 1)).expect("the button is in the tree");
        println!("disabled={disabled}: is_disabled={}, focus advertised={}", n.is_disabled(), n.supports_action(Ak::Focus));
        assert_eq!(n.is_disabled(), disabled, "setup: the button's disabled flag is not what the sheet set");
        assert_eq!(n.supports_action(Ak::Focus), !disabled, "Focus advertised on a disabled={disabled} button");
    }
}

/// **A disabled control advertises no action at all** — M99/T99.8
/// (R-n-shell-3, Q6 (a)). Dispatch refuses every action on a disabled
/// node (`pass::disabled_at`), and only `Focus` was taken off, so a
/// disabled button still offered `Click` and a disabled slider
/// `Increment`, `Decrement` and `SetValue`, each refused when the
/// platform asked. Both ways, each control disabled by its own rule under
/// an enabled parent: enabled, the actions are there.
#[cfg(feature = "a11y")]
#[test]
fn a_disabled_control_advertises_no_action() {
    use fulgurite::observe::accesskit::{Action as Ak, NodeId};
    #[derive(StaticTree, Default)]
    #[widget(row, spacing = 20.0)]
    struct SUi {
        #[widget_id("press")]
        press: Button<SApp>,
        #[widget_id("level")]
        level: fulgurite_widgets::Slider<SApp>,
    }
    #[derive(DeriveApp, Default)]
    struct SApp {
        #[tree]
        ui: SUi,
    }
    const ALL: [Ak; 7] = [Ak::Click, Ak::Focus, Ak::Increment, Ak::Decrement, Ak::SetValue, Ak::Expand, Ak::ScrollDown];
    for disabled in [false, true] {
        let mut app = SApp::default();
        app.ui.press.label = "Press";
        app.ui.press.on_click = Some(|_: &mut SApp, _: &EventCtx| {});
        app.ui.level = fulgurite_widgets::Slider::with_value(0.5);
        app.ui.level.on_change = Some(|_: &mut SApp, _: &EventCtx| {});
        let mut h: Host<SApp> = Host::new(app, 400, 100);
        static OFF: [Rule; 2] = [Rule::new(Selector::Id("press"), Patch::new().disabled(true)), Rule::new(Selector::Id("level"), Patch::new().disabled(true))];
        let sheet: &'static [Rule] = if disabled { &OFF } else { &[] };
        h.set_stylesheet(sheet);
        h.pump();
        let tree = h.accessibility_tree("disabled");
        for (wid, want) in [("press", &[Ak::Click, Ak::Focus][..]), ("level", &[Ak::Increment, Ak::Decrement, Ak::SetValue, Ak::Focus][..])] {
            let i = fulgurite::style::index_of_wid(<SUi as fulgurite::Widget>::SUB_TABLE, wid).unwrap();
            let (_, n) = tree.nodes.iter().find(|(id, _)| *id == NodeId(i as u64 + 1)).expect("in the tree");
            let has: Vec<Ak> = ALL.iter().copied().filter(|a| n.supports_action(*a)).collect();
            println!("disabled={disabled}: #{wid} is_disabled={}, advertises {has:?}", n.is_disabled());
            assert_eq!(n.is_disabled(), disabled, "setup: #{wid}'s disabled flag is not what the sheet set");
            if disabled {
                assert!(has.is_empty(), "a disabled #{wid} advertises {has:?}");
            } else {
                assert!(want.iter().all(|a| has.contains(a)), "an enabled #{wid} advertises {has:?}, want {want:?}");
            }
        }
    }
}

// --- a control inside a disabled container: M91, R-l-2 -------------------
// Only the `a11y` and `agent` tests below use this fixture, so it is
// compiled with them: a build with neither (`just simd`, `just threads`) ran
// it as dead code under -D warnings.


#[cfg(any(feature = "a11y", feature = "agent"))]
#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct Inner {
    #[widget_id("inner")]
    b: Button<Boxed>,
}

#[cfg(any(feature = "a11y", feature = "agent"))]
#[derive(StaticTree, Default)]
#[widget(row, spacing = 20.0)]
struct BoxUi {
    #[widget_id("box")]
    boxed: Inner,
}

#[cfg(any(feature = "a11y", feature = "agent"))]
#[derive(DeriveApp, Default)]
struct Boxed {
    #[tree]
    ui: BoxUi,
    presses: u32,
}

#[cfg(any(feature = "a11y", feature = "agent"))]
fn boxed_host(disabled: bool) -> Host<Boxed> {
    let mut app = Boxed::default();
    app.ui.boxed.b.label = "Inside";
    app.ui.boxed.b.on_click = Some(|s: &mut Boxed, _: &EventCtx| s.presses += 1);
    let mut h = Host::new(app, 300, 100);
    h.set_stylesheet(&[Rule::new(Selector::Id("box"), Patch::new().disabled(disabled))]);
    h.pump();
    h
}

/// **A control inside a disabled container is announced as disabled**
/// (M91, R-l-2). `Style::disabled` means the node *and everything under
/// it*, and dispatch walks the ancestors (`pass::disabled_at`), but
/// `emit_node` set the AccessKit flag from the node's own state alone:
/// the button inside `#box { disabled: true }` was read out as enabled
/// while its Focus was already withheld, two flags on one node
/// disagreeing. The test above disabled the button itself, where the
/// node's own flag and the walk agree, so it could not see this.
#[cfg(feature = "a11y")]
#[test]
fn a_button_inside_a_disabled_container_is_announced_disabled() {
    use fulgurite::observe::accesskit::{Action as Ak, NodeId};
    let at = fulgurite::style::index_of_wid(<BoxUi as fulgurite::Widget>::SUB_TABLE, "inner").unwrap();
    for disabled in [false, true] {
        let mut h = boxed_host(disabled);
        // The setup: the press lands when enabled, not when disabled, so
        // the container's flag reached dispatch.
        let s = h.states[at];
        let (x, y) = (s.pos.x + s.size.w / 2.0, s.pos.y + s.size.h / 2.0);
        h.post(Event::PointerDown { x, y, button: fulgurite::PointerButton::Left, clicks: 1 });
        h.pump();
        h.post(Event::PointerUp { x, y, button: fulgurite::PointerButton::Left });
        h.pump();
        assert_eq!(h.app.presses, u32::from(!disabled), "setup: dispatch did not see the container's disabled={disabled}");
        // Since M97/T97.6 the cascade carries the container's flag down,
        // so the button's own flag agrees with the walk; this pinned it
        // unset when the walk in `emit_node` was the only route.
        assert_eq!(h.states[at].disabled, disabled, "the cascade did not carry the container's disabled={disabled} down");
        let tree = h.accessibility_tree("boxed");
        let (_, n) = tree.nodes.iter().find(|(id, _)| *id == NodeId(at as u64 + 1)).expect("the button is in the tree");
        println!(
            "container disabled={disabled}: is_disabled={} (want {disabled}), focus advertised={}",
            n.is_disabled(),
            n.supports_action(Ak::Focus)
        );
        assert_eq!(n.supports_action(Ak::Focus), !disabled, "Focus advertised under a disabled={disabled} container");
        assert_eq!(n.is_disabled(), disabled, "a button under a disabled={disabled} container announced is_disabled={}", n.is_disabled());
    }
}

/// The agent says the same (M91, R-l-2): `ui.getTree` serialises the
/// AccessKit node, and `ui.getAppliedStyles`'s `state.disabled` is the
/// effective flag, not the node's own.
#[cfg(feature = "agent")]
#[test]
fn the_agent_reports_an_inherited_disabled() {
    use serde_json::json;
    for disabled in [false, true] {
        let h = boxed_host(disabled);
        let agent = fulgurite_agent::Agent::new();
        let tree = fulgurite_agent::TreeRef::of_root(&h.app.ui, &h.styles, &h.states);
        let call = |m: &str, p: serde_json::Value| agent.dispatch(&tree, &json!({"jsonrpc":"2.0","id":1,"method":m,"params":p}));
        let r = call("ui.resolve", json!({"selector": "#inner"}));
        let on_tree = r["result"]["disabled"].as_bool().unwrap_or(false);
        let st = call("ui.getAppliedStyles", json!({"selector": "#inner"}));
        let state = st["result"]["state"]["disabled"].as_bool();
        println!("container disabled={disabled}: resolve disabled={on_tree}, state.disabled={state:?} (want {disabled})");
        assert!(r.get("result").is_some(), "setup: `#inner` did not resolve: {r}");
        assert_eq!(on_tree, disabled, "the agent's tree says disabled={on_tree} under a disabled={disabled} container");
        assert_eq!(state, Some(disabled), "getAppliedStyles' state.disabled under a disabled={disabled} container");
    }
}

// --- a field disabled or hidden after it was focused ---------------------

/// **A field disabled or hidden after it was focused takes no
/// composition, no paste and gives no copy** — M91/T91.9, R-core-event-5.
///
/// Dispatch drops a focus that has gone or been disabled (C5, M57/A16),
/// but `Host::compose`, `Host::paste_taken_with` and `Host::copy` reach
/// the focused node directly, and checked only that its index was inside
/// the table. A window's IME and Ctrl+V reach them with no dispatch in
/// between, so a field disabled while it held focus still took "XY".
mod field {
    use fulgurite::event::Composition::Commit;
    use fulgurite::style::{Patch, Rule, Selector};
    use fulgurite::{App as DeriveApp, StaticTree, Widget};
    use fulgurite_shell::Host;
    use fulgurite_widgets::prelude::*;

    #[derive(StaticTree, Default)]
    #[widget(column, spacing = 8.0)]
    struct Ui {
        #[widget_id("field")]
        field: TextInput<String>,
    }

    #[derive(DeriveApp, Default)]
    struct App {
        #[tree]
        ui: Ui,
    }

    /// The field, focused by a click (asserted), with all of "hello"
    /// selected (asserted), then restyled by `patch` and pumped.
    fn focused_then(patch: Option<Patch>) -> Host<App> {
        let mut app = App::default();
        app.ui.field = TextInput::new("hello");
        let mut h = Host::new(app, 240, 80);
        h.pump();
        h.pump();
        let i = fulgurite::style::index_of_wid(<Ui as Widget>::SUB_TABLE, "field").unwrap();
        let s = h.states[i];
        h.click(s.pos.x + s.size.w / 2.0, s.pos.y + s.size.h / 2.0);
        h.pump();
        assert_eq!(h.input.focus, Some(i as u32), "setup: the click did not focus the field");
        assert!(h.app.ui.field.select_all(), "setup: nothing to select");
        assert_eq!(h.copy(), Some("hello"), "setup: the selection is not what copy sends");
        if let Some(p) = patch {
            h.set_stylesheet(&[Rule::new(Selector::Id("field"), p)]);
            h.pump();
            let st = h.states[i];
            println!("restyled: disabled {} visible {} size {:?}", st.disabled, h.styles[i].visible, st.size);
        }
        h
    }

    /// What reached the field: (compose took, paste kept, copy, text).
    fn reach(h: &mut Host<App>) -> (bool, usize, Option<String>, String) {
        let copied = h.copy().map(str::to_string);
        let took = h.compose(Commit("X"));
        let kept = h.paste("Y");
        (took, kept, copied, h.app.ui.field.as_str().to_string())
    }

    fn refused(name: &str, patch: Patch) {
        let mut h = focused_then(Some(patch));
        let (took, kept, copied, text) = reach(&mut h);
        println!(
            "{name}: compose took {took} (want false), paste kept {kept} (want 0), copy {copied:?} (want None), \
             text {text:?} (want \"hello\")"
        );
        assert!(!took, "{name}: a composition reached the field");
        assert_eq!(kept, 0, "{name}: a paste reached the field");
        assert_eq!(copied, None, "{name}: copy read the field's selection");
        assert_eq!(text, "hello", "{name}: the field's text changed");
    }

    #[test]
    fn a_field_disabled_after_focus_takes_no_composition_paste_or_copy() {
        refused("disabled", Patch::new().disabled(true));
    }

    #[test]
    fn a_field_hidden_after_focus_takes_no_composition_paste_or_copy() {
        refused("hidden", Patch::new().visible(false));
    }

    /// The accept direction: the same field, left alone, takes all three.
    #[test]
    fn the_same_field_enabled_takes_them() {
        let mut h = focused_then(None);
        let (took, kept, copied, text) = reach(&mut h);
        println!("enabled: compose took {took}, paste kept {kept}, copy {copied:?}, text {text:?} (want \"XY\")");
        assert!(took && kept == 1 && copied.as_deref() == Some("hello"));
        assert_eq!(text, "XY", "the commit replaced the selection and the paste followed it");
    }
}

// --- every catalogue kind inside a disabled column: M97/T97.6 -------------

/// Not with this crate's `shader`: the catalogue's `ShaderView` is behind
/// `cfg(feature = "shader")`, which here names the shell's feature, and a
/// dev-dependency cannot turn the widgets' on with it. The default run,
/// where the gate is judged, builds it.
#[cfg(not(feature = "shader"))]
#[path = "../../fulgurite-widgets/tests/catalogue/mod.rs"]
mod catalogue;

#[cfg(not(feature = "shader"))]
mod form {
use super::*;
use fulgurite::Node as _;

/// The whole catalogue inside one column, `#form`: what a form section
/// switched off with `#form { disabled: true }` holds.
#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct FormUi {
    #[widget_id("form")]
    cat: catalogue::Ui,
}

/// Split, so the catalogue's handlers (`fn(&mut CatApp, ..)`) run on `st`.
#[derive(DeriveApp, Default)]
struct FormApp {
    #[tree]
    ui: FormUi,
    #[state]
    st: catalogue::CatApp,
}

const FT: &[fulgurite::desc::NodeDesc] = <FormUi as fulgurite::Widget>::SUB_TABLE;
/// Tall enough that the whole catalogue is laid out, and every control in it can be pressed.
const FORM_H: u32 = 20_000;

fn form_host<I: fulgurite::invalidate::Invalidation>(disabled: bool, late: bool) -> Host<FormApp, fulgurite::Incremental, I> {
    let app = FormApp { ui: FormUi { cat: catalogue::build() }, ..FormApp::default() };
    let mut h: Host<FormApp, fulgurite::Incremental, I> = Host::new(app, 800, FORM_H);
    let sheet = |d: bool| [Rule::new(Selector::Id("form"), Patch::new().disabled(d))];
    // At build, or after a frame laid out enabled: the flip is what
    // `Boundaries` must carry to the clean nodes under `#form`.
    h.set_stylesheet(&sheet(disabled && !late));
    h.pump();
    h.pump();
    if late {
        h.set_stylesheet(&sheet(disabled));
        h.pump();
        h.pump();
    }
    h
}

/// Every command node `i` paints with a colour, in order: its kind and
/// the colour's alpha.
fn colours(h: &Host<FormApp, fulgurite::Incremental, impl fulgurite::invalidate::Invalidation>, i: usize) -> Vec<(&'static str, fulgurite::display::Rect, u8)> {
    use fulgurite::Cmd;
    let mut dl = fulgurite::DisplayList::new();
    let mut ov = fulgurite::overlay::Overlays::<8>::default();
    {
        let mut d = fulgurite::overlay::Deferring::new(&mut dl, &mut ov);
        h.app.ui.node(i).paint(&h.states, i, &mut d);
    }
    dl.cmds
        .iter()
        .filter_map(|c| match *c {
            Cmd::Rect { rect, color } => Some(("rect", rect, color.3)),
            Cmd::RoundedRect { rect, color, .. } => Some(("rounded rect", rect, color.3)),
            Cmd::StrokedRect { rect, color, .. } => Some(("stroked rect", rect, color.3)),
            Cmd::Text { rect, color, .. } => Some(("text", rect, color.3)),
            Cmd::Line { a, b, color, .. } => Some(("line", [a.x, a.y, b.x, b.y], color.3)),
            Cmd::Shadow { rect, color, .. } => Some(("shadow", rect, color.3)),
            _ => None,
        })
        .collect()
}

/// Node `i`'s own coloured commands: its paint less what each of its
/// table children paints (a container paints its children through
/// `ops::paint_child`), so a failure is named once, by the node that drew it.
fn own_colours(h: &Host<FormApp, fulgurite::Incremental, impl fulgurite::invalidate::Invalidation>, i: usize) -> Vec<(&'static str, u8)> {
    let mut mine = colours(h, i);
    for c in (i + 1..FT.len()).filter(|&c| FT[c].parent as usize == i) {
        for (k, r, _) in colours(h, c) {
            if let Some(at) = mine.iter().position(|m| m.0 == k && m.1 == r) {
                mine.remove(at);
            }
        }
    }
    mine.into_iter().map(|(k, _, a)| (k, a)).collect()
}

/// **Kinds that paint a colour their faded state does not carry**, each
/// an open finding with a text its failures carry; each must still be
/// red, and its fix removes the line.
const KNOWN: &[(&str, &str)] = &[
];

/// **Every catalogue kind inside a disabled column is switched off, and
/// looks it** — M97/T97.6 (R-k-core-style-lss-1, the paint half; Q5).
/// For each node of `#form`'s subtree with a box, under both strategies,
/// with the column disabled at build and after a first frame laid out
/// enabled:
///
/// - **paint**: every colour it paints has at most 40% of the alpha the
///   same node paints enabled (`ops::record_painted`'s fade), plus one
///   for rounding;
/// - **hit**: a press at its centre is not handled;
/// - **focus**: Tab from nowhere focuses nothing under `#form`.
///
/// And the other direction: enabled, at least one press at a control's
/// centre is handled and Tab lands under `#form`, so the refusals are
/// the flag's.
#[test]
fn every_kind_in_a_disabled_column_is_off_and_looks_it() {
    fn run<I: fulgurite::invalidate::Invalidation>(tag: &str, late: bool) -> Vec<String> {
        let mut bad = Vec::new();
        let form = fulgurite::style::index_of_wid(FT, "form").unwrap();
        let span = fulgurite::style::subtree_range(FT, form);
        let on = form_host::<I>(false, false);
        let mut off = form_host::<I>(true, late);
        let mut faded = 0;
        for k in span.clone() {
            let (a, b) = (on.states[k], off.states[k]);
            if a.size.w <= 0.0 || a.size.h <= 0.0 || a.pos != b.pos || a.size != b.size {
                continue;
            }
            let (ca, cb) = (own_colours(&on, k), own_colours(&off, k));
            let mut live: Vec<(&str, u8, u8)> =
                ca.iter().zip(&cb).filter(|(x, y)| x.0 == y.0 && x.1 > 0 && y.1 as u16 > x.1 as u16 * 2 / 5 + 1).map(|(x, y)| (x.0, x.1, y.1)).collect();
            live.dedup_by_key(|l| l.0);
            for (what, a, b) in &live {
                let n = off.app.ui.node(k);
                bad.push(format!("{tag}: {} #{} (node {k}): a {what} at alpha {a} enabled and {b} disabled", n.kind_name(), FT[k].wid));
            }
            if live.is_empty() && !ca.is_empty() {
                faded += 1;
            }
        }
        let mut pressed = 0;
        for k in span.clone().filter(|&k| FT[k].is_focusable()) {
            let s = off.states[k];
            if s.size.w <= 0.0 || s.size.h <= 0.0 || s.pos.y + s.size.h / 2.0 > FORM_H as f32 {
                continue;
            }
            let (x, y) = (s.pos.x + s.size.w / 2.0, s.pos.y + s.size.h / 2.0);
            off.post(Event::PointerDown { x, y, button: fulgurite::PointerButton::Left, clicks: 1 });
            let a = off.pump();
            off.post(Event::PointerUp { x, y, button: fulgurite::PointerButton::Left });
            let b = off.pump();
            pressed += 1;
            if a || b {
                bad.push(format!("{tag}: {} #{} (node {k}): a press at its centre ({x:.0}, {y:.0}) was handled", off.app.ui.node(k).kind_name(), FT[k].wid));
            }
        }
        // Enabled again: every node paints what it paints enabled.
        let mut back = form_host::<I>(true, false);
        back.set_stylesheet(&[Rule::new(Selector::Id("form"), Patch::new().disabled(false))]);
        back.pump();
        back.pump();
        for k in span.clone() {
            if on.states[k].size.w > 0.0 && own_colours(&on, k) != own_colours(&back, k) {
                bad.push(format!("{tag}: {} #{} (node {k}): enabled again, paints {:?}, enabled {:?}", back.app.ui.node(k).kind_name(), FT[k].wid, own_colours(&back, k), own_colours(&on, k)));
            }
        }
        off.input.focus = None;
        off.post(Event::Key { key: Key::Tab, down: true });
        off.pump();
        if let Some(f) = off.input.focus.filter(|&f| span.contains(&(f as usize))) {
            bad.push(format!("{tag}: Tab focused node {f} (#{}) under the disabled #form", FT[f as usize].wid));
        }
        println!("{tag}: {faded} nodes faded, {pressed} controls pressed, {} failures", bad.len());
        assert!(faded > 50 && pressed > 10, "{tag}: setup: only {faded} nodes compared and {pressed} pressed");
        bad
    }
    // The other direction: enabled, a press lands and Tab enters `#form`.
    let mut on = form_host::<fulgurite::Boundaries<256>>(false, false);
    on.post(Event::Key { key: Key::Tab, down: true });
    on.pump();
    let span = fulgurite::style::subtree_range(FT, fulgurite::style::index_of_wid(FT, "form").unwrap());
    assert!(on.input.focus.is_some_and(|f| span.contains(&(f as usize))), "setup: Tab did not enter the enabled #form ({:?})", on.input.focus);
    let mut bad = Vec::new();
    for late in [false, true] {
        let when = if late { "after a frame" } else { "at build" };
        bad.extend(run::<fulgurite::Boundaries<256>>(&format!("boundaries, {when}"), late));
        bad.extend(run::<fulgurite::invalidate::Everything>(&format!("everything, {when}"), late));
    }
    let mut wrong = Vec::new();
    for (id, text) in KNOWN {
        let n = bad.iter().filter(|b| b.contains(text)).count();
        println!("known {id} ({text:?}): {n} failures");
        if n == 0 {
            wrong.push(format!("known member {id} ({text:?}) is green now: remove it from KNOWN"));
        }
    }
    let rest: Vec<&String> = bad.iter().filter(|b| !KNOWN.iter().any(|(_, t)| b.contains(t))).collect();
    for b in rest.iter().take(30) {
        println!("  {b}");
    }
    assert!(rest.is_empty() && wrong.is_empty(), "{} failures inside a disabled column that no known member carries, {wrong:?}; first: {:?}", rest.len(), rest.first());
}
}
