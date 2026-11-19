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

// --- a control inside a disabled container: M91, R-l-2 -------------------
// Only the `a11y` and `live-agent` tests below use this fixture, so it is
// compiled with them: a build with neither (`just simd`, `just threads`) ran
// it as dead code under -D warnings.


#[cfg(any(feature = "a11y", feature = "live-agent"))]
#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct Inner {
    #[widget_id("inner")]
    b: Button<Boxed>,
}

#[cfg(any(feature = "a11y", feature = "live-agent"))]
#[derive(StaticTree, Default)]
#[widget(row, spacing = 20.0)]
struct BoxUi {
    #[widget_id("box")]
    boxed: Inner,
}

#[cfg(any(feature = "a11y", feature = "live-agent"))]
#[derive(DeriveApp, Default)]
struct Boxed {
    #[tree]
    ui: BoxUi,
    presses: u32,
}

#[cfg(any(feature = "a11y", feature = "live-agent"))]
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
        assert!(!h.states[at].disabled, "setup: the button's own flag is set, so this is the case above");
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
#[cfg(feature = "live-agent")]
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
