//! **A toast floats at the window's bottom, times out, and closes** —
//! M57/B34 (`docs/plan-widget-fixes.md`). It drew a pill in the flow
//! and did nothing else (`docs/widget-audit.md`, Toast).

use fulgurite::{App as DeriveApp, Event, StaticTree, Widget};
use fulgurite_shell::Host;
use fulgurite_widgets::{Anchor, Popup, Toast};

#[derive(StaticTree, Default)]
#[widget(column)]
struct Slot {
    #[widget_id("toast")]
    t: Toast,
}

#[derive(StaticTree, Default)]
#[widget(column)]
struct Ui {
    #[widget_id("pop")]
    pop: Popup<Slot>,
}

#[derive(DeriveApp, Default)]
struct App {
    #[tree]
    ui: Ui,
}

const W: u32 = 600;
const H: u32 = 400;

fn host(closable: bool) -> Host<App> {
    host_with(closable)
}

/// Under either invalidation strategy (M97/T97.7's tests run both).
fn host_with<I: fulgurite::invalidate::Invalidation>(closable: bool) -> Host<App, fulgurite::Incremental, I> {
    let mut app = App::default();
    let mut t = Toast::new("Saved");
    t.closable = closable;
    let mut p = Popup::new(Slot { t });
    p.anchor = Anchor::WindowBottom;
    p.open = true;
    app.ui.pop = p;
    let mut h: Host<App, fulgurite::Incremental, I> = Host::new(app, W, H);
    // A derived struct is FILL, and the popup centres its *content*: the
    // slot must shrink to the toast, or the toast sits at the left of a
    // window-wide column.
    h.set_stylesheet(&[fulgurite::style::Rule::new(
        fulgurite::style::Selector::Kind("Slot"),
        fulgurite::style::Patch::new().width(fulgurite::style::Length::Shrink),
    )]);
    h.pump();
    h
}

fn toast(h: &Host<App>) -> fulgurite::NodeState {
    h.states[fulgurite::style::index_of_wid(<Ui as Widget>::SUB_TABLE, "toast").unwrap()]
}

#[test]
fn it_sits_at_the_windows_bottom_centre() {
    let h = host(false);
    let s = toast(&h);
    let centre = s.pos.x + s.size.w / 2.0;
    let bottom = s.pos.y + s.size.h;
    println!("toast {:?}+{:?}: centre x {centre}, bottom {bottom} in a {W}x{H} window", s.pos, s.size);
    assert!(s.size.w > 20.0, "setup: the toast has no size");
    assert!((centre - W as f32 / 2.0).abs() < 1.0, "not centred");
    assert!((bottom - (H as f32 - 24.0)).abs() < 1.0, "not 24 px above the bottom");
}

#[test]
fn a_timed_toast_goes_away_on_the_applications_clock() {
    let mut h = host(false);
    h.app.ui.pop.content.t.show(Some(1000.0));
    assert!(!h.app.ui.pop.content.t.tick(600.0), "gone before its time");
    let gone = h.app.ui.pop.content.t.tick(600.0);
    h.invalidate_all();
    h.pump();
    println!("gone after 1200 ms: {gone}; size now {:?}", toast(&h).size);
    assert!(gone && !h.app.ui.pop.content.t.is_shown(), "a 1000 ms toast outlived 1200 ms");
    assert_eq!(toast(&h).size.w, 0.0, "a hidden toast still takes room");
}

#[test]
fn the_x_closes_it_and_a_toast_without_one_takes_no_press() {
    for closable in [true, false] {
        let mut h = host(closable);
        let s = toast(&h);
        // 6 px in from the right: on the × when there is one, and in the
        // same band when there is not. 14 px in was outside the band a
        // ×-less toast would test, so an injection that made every toast
        // closable left the no-× leg green.
        let (x, y) = (s.pos.x + s.size.w - 6.0, s.pos.y + s.size.h / 2.0);
        h.post(Event::PointerDown { x, y, button: fulgurite::PointerButton::Left, clicks: 1 });
        let down = h.pump();
        h.post(Event::PointerUp { x, y, button: fulgurite::PointerButton::Left });
        h.pump();
        println!("closable {closable}: press handled {down}, shown after {}", h.app.ui.pop.content.t.is_shown());
        assert_eq!(h.app.ui.pop.content.t.is_shown(), !closable, "closable={closable}");
        if !closable {
            assert!(!down, "a toast without a × took the press");
        }
    }
}

/// A press elsewhere does not dismiss a window-anchored popup: the
/// showcase's Save button dismissed the toast it had just asked for.
#[test]
fn a_press_elsewhere_leaves_a_window_toast_up() {
    let mut h = host(false);
    let (x, y) = (10.0, 10.0);
    h.post(Event::PointerDown { x, y, button: fulgurite::PointerButton::Left, clicks: 1 });
    h.pump();
    h.post(Event::PointerUp { x, y, button: fulgurite::PointerButton::Left });
    h.pump();
    println!("popup open after a press at ({x}, {y}): {}", h.app.ui.pop.open);
    assert!(h.app.ui.pop.open, "a press elsewhere dismissed the toast's popup");
}

/// **The × is where it is drawn, whatever the padding** — M91,
/// R-widgets-other-2. `on_event` placed the × zone with a literal 12 px
/// while `paint` drew the × inside the styled right padding, so a toast
/// styled `padding-right: 40px` ignored a press on its ×.
/// `the_x_closes_it_and_a_toast_without_one_takes_no_press` pressed 6 px
/// from the edge on the default padding, which both answers include.
#[test]
fn the_x_follows_a_styled_right_padding() {
    use fulgurite::style::{Edges, Length, Patch, Rule, Selector};
    let mut h = host(true);
    let pad = Edges { left: 16.0, right: 40.0, top: 10.0, bottom: 10.0 };
    h.set_stylesheet(&[
        Rule::new(Selector::Kind("Slot"), Patch::new().width(Length::Shrink)),
        Rule::new(Selector::Id("toast"), Patch::new().padding(pad)),
    ]);
    h.pump();
    let s = toast(&h);
    assert_eq!(s.pad.2, 40.0, "setup: the styled padding did not resolve");
    // The ×'s drawn centre, as `Toast::paint` computes it.
    let (x, y) = (s.pos.x + s.size.w - s.pad.2 - Toast::<&'static str>::CLOSE_W / 2.0 + 2.0, s.pos.y + s.size.h / 2.0);
    h.post(Event::PointerDown { x, y, button: fulgurite::PointerButton::Left, clicks: 1 });
    let down = h.pump();
    h.post(Event::PointerUp { x, y, button: fulgurite::PointerButton::Left });
    h.pump();
    println!(
        "padding-right {}: × drawn at x {x} (toast right edge {}); press handled {down}, shown after {}",
        s.pad.2,
        s.pos.x + s.size.w,
        h.app.ui.pop.content.t.is_shown()
    );
    assert!(!h.app.ui.pop.content.t.is_shown(), "a press on the drawn × did not close the toast");
}

/// An application holding a toast, ticked by a window loop: `deadline`
/// says whether it answers the toast's remaining time from `wake_in_ms`
/// (the pattern `Toast::remaining_ms` exists for) or keeps answering
/// `true` from `tick` while the countdown runs (all it could do before).
#[derive(StaticTree, Default)]
#[widget(column)]
struct TimedUi {
    #[widget_id("toast")]
    t: Toast,
}

#[derive(DeriveApp, Default)]
#[app(tick = timed_tick, wake = timed_wake)]
struct Timed {
    #[tree]
    ui: TimedUi,
    #[state]
    deadline: bool,
}

fn timed_tick(a: &mut Timed, dt: f32) -> bool {
    let hid = a.ui.t.tick(dt);
    if a.deadline { hid } else { hid || a.ui.t.is_counting() }
}

fn timed_wake(a: &Timed) -> Option<f32> {
    if a.deadline { a.ui.t.remaining_ms() } else { None }
}

/// Frames a window draws while a 3,000 ms toast counts down: it waits on
/// the host's deadline when there is one and steps 16.67 ms otherwise,
/// and draws a frame whenever `tick` asks for one. Answers the loop's
/// wakes, the frames drawn and whether the toast went away.
fn countdown(deadline: bool) -> (u32, u32, bool) {
    let mut app = Timed { deadline, ..Default::default() };
    app.ui.t = Toast::new("Saved");
    app.ui.t.show(Some(3000.0));
    let mut h: Host<Timed> = Host::new(app, W, H);
    h.pump();
    let (mut wakes, mut frames, mut t) = (0u32, 0u32, 0.0f32);
    while h.app.ui.t.is_shown() && t < 10_000.0 {
        let dt = h.next_deadline_ms().unwrap_or(1000.0 / 60.0).max(0.0);
        t += dt;
        wakes += 1;
        if h.tick(dt) {
            frames += 1;
            h.pump();
        }
    }
    (wakes, frames, !h.app.ui.t.is_shown())
}

/// **A toast's countdown is one frame** — M92/T92.72 (R-g-widgets-9).
/// With nothing to tell the window when the toast was due, an application
/// kept `tick` answering `true` and the window drew every display frame
/// for three seconds; with `remaining_ms` as its wake it sleeps until the
/// instant and draws the frame the toast goes away in.
#[test]
fn a_toasts_countdown_is_one_frame_with_its_deadline() {
    let (wakes, polled, gone) = countdown(false);
    println!("3,000 ms toast, ticked at 16.67 ms: {wakes} wakes, {polled} frames drawn");
    assert!(gone && polled > 150, "setup: the polled toast did not count down over the display's frames ({polled})");
    let (wakes, woken, gone) = countdown(true);
    println!("the same, woken at its remaining_ms: {wakes} wakes (bound 1), {woken} frames drawn (bound 1)");
    assert!(gone, "the toast woken at its deadline never went away");
    assert_eq!((wakes, woken), (1, 1), "a toast woken at its deadline woke the window {wakes} times and drew {woken} frames");
}

/// **Tab does not dismiss a window-anchored toast** — M97/T97.7,
/// R-k-close-10. Such a popup hangs from nothing, so a press elsewhere is
/// not "outside" it (M57/B34, `Popup::dismissed_by_outside_press`), but
/// Tab treated it as a menu and closed it through Escape's path: the
/// first Tab after "Saved" appeared took the toast away and walked past
/// it. Both directions: a popup anchored below its trigger is still a
/// menu Tab closes.
#[test]
fn tab_walks_past_a_window_toast_and_closes_a_menu() {
    tab_walks::<fulgurite::invalidate::Boundaries<256>>("boundaries");
    tab_walks::<fulgurite::invalidate::Everything>("everything");
}

fn tab_walks<I: fulgurite::invalidate::Invalidation>(strategy: &str) {
    for anchor in [Anchor::WindowBottom, Anchor::Below] {
        let mut h = host_with::<I>(true);
        h.app.ui.pop.anchor = anchor;
        h.invalidate_all();
        h.pump();
        assert!(h.app.ui.pop.open, "setup: the popup is not open");
        h.post(Event::Key { key: fulgurite::event::Key::Tab, down: true });
        let handled = h.pump();
        println!("{strategy}, {anchor:?}: Tab handled {handled}, popup open after {}", h.app.ui.pop.open);
        assert!(handled, "setup: Tab was not handled");
        assert_eq!(h.app.ui.pop.open, anchor == Anchor::WindowBottom, "{strategy}, {anchor:?}: Tab");
    }
}

/// **A closable toast closes without a pointer** — M97/T97.7
/// (R-k-widgets-other-5, Q12). Its × was a band of the toast's box that
/// only a press could reach: nothing took focus, so Tab never reached it,
/// and an assistive technology's click (`Action::Default`) was declined.
/// The × is a focusable part when the toast is closable, and a toast
/// without one has nothing a keyboard can land on.
#[test]
fn a_closable_toast_closes_by_tab_and_enter_and_by_an_action() {
    closes_without_a_pointer::<fulgurite::invalidate::Boundaries<256>>("boundaries");
    closes_without_a_pointer::<fulgurite::invalidate::Everything>("everything");
}

fn closes_without_a_pointer<I: fulgurite::invalidate::Invalidation>(strategy: &str) {
    use fulgurite::event::{Action, Key};
    for closable in [true, false] {
        // Tab, then Enter.
        let mut h = host_with::<I>(closable);
        h.post(Event::Key { key: Key::Tab, down: true });
        h.pump();
        let focus = h.input.focus;
        h.post(Event::Key { key: Key::Enter, down: true });
        let entered = h.pump();
        h.post(Event::Key { key: Key::Enter, down: false });
        h.pump();
        let by_key = !h.app.ui.pop.content.t.is_shown();
        // An action on the toast's own node, as an AT's click arrives.
        let mut a = host_with::<I>(closable);
        let node = fulgurite::style::index_of_wid(<Ui as Widget>::SUB_TABLE, "toast").unwrap() as u32;
        let at = fulgurite::style::index_of_wid(<Ui as Widget>::SUB_TABLE, "toast").unwrap();
        let close = (at + 1..<Ui as Widget>::SUB_TABLE.len()).find(|&k| <Ui as Widget>::SUB_TABLE[k].is_focusable());
        a.post(Event::Action { node: close.map_or(node, |k| k as u32), action: Action::Default });
        let acted = a.pump();
        let by_action = !a.app.ui.pop.content.t.is_shown();
        println!(
            "{strategy}, closable {closable}: Tab focused {focus:?} (the ×'s node {close:?}), Enter handled {entered}, closed {by_key}; action handled {acted}, closed {by_action}"
        );
        if closable {
            assert!(focus.is_some() && focus.map(|f| f as usize) == close, "Tab did not reach the ×");
            assert!(by_key, "Enter on the × left the toast shown");
            assert!(by_action, "an action on the × left the toast shown");
        } else {
            assert_eq!(focus, None, "Tab focused a toast with no ×");
            assert!(!by_key && !by_action && !acted, "a toast with no × closed");
        }
    }
}
