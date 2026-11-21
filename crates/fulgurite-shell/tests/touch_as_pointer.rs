//! **The primary touch drives the pointer** — M44/T44.4
//! (`docs/plan-input-semantics.md` §2.4), closing R15-F4.
//!
//! `Event::Touch` is translated one to one from the platform, and no
//! stock widget handles it, so on a touchscreen a tap activated nothing:
//! a `Button` did not click, a `CheckBox` did not toggle and a `Slider`
//! did not move. From the review's r15-touch-only fixture (probe
//! `85ad947`). Each control is tapped at its centre, by touch and then —
//! the accept direction — by pointer, and the state change each tap made
//! is printed beside the count.

use fulgurite::event::{EventCtx, TouchPhase};
use fulgurite::prelude::*;
use fulgurite::style::{Length, Patch, Rule, Selector};
use fulgurite::Event;
use fulgurite_shell::Host;
use fulgurite_widgets::prelude::*;
use fulgurite_widgets::slider::Slider;

#[derive(StaticTree, Default)]
#[widget(column, spacing = 8.0)]
struct Ui {
    #[widget_id("button")]
    button: Button<App>,
    #[widget_id("check")]
    check: CheckBox<App>,
    #[widget_id("slider")]
    slider: Slider,
}

#[derive(DeriveApp, Default)]
struct App {
    #[tree]
    ui: Ui,
    clicks: u32,
    toggles: u32,
}

fn host() -> Host<App> {
    let mut app = App::default();
    app.ui.button.label = "tap";
    app.ui.button.on_click = Some(|a: &mut App, _: &EventCtx| a.clicks += 1);
    app.ui.check.on_toggle = Some(|a: &mut App, _: &EventCtx| a.toggles += 1);
    app.ui.slider = Slider::new(0.1);
    let mut h: Host<App> = Host::new(app, 320, 200);
    h.set_stylesheet(&[
        Rule::new(Selector::Id("button"), Patch::new().width(Length::Fixed(80.0)).height(Length::Fixed(32.0))),
        Rule::new(Selector::Id("check"), Patch::new().width(Length::Fixed(24.0)).height(Length::Fixed(24.0))),
        Rule::new(Selector::Id("slider"), Patch::new().width(Length::Fixed(200.0)).height(Length::Fixed(24.0))),
    ]);
    h.pump();
    h.pump();
    h
}

/// A point on `wid`: its centre, or for the slider three quarters along,
/// so a tap that lands moves the value away from its 0.1 start.
fn point(h: &Host<App>, wid: &str) -> (f32, f32) {
    let i = fulgurite::style::index_of_wid(<Ui as Widget>::SUB_TABLE, wid).expect(wid);
    let s = h.states[i];
    assert!(s.size.w > 0.0 && s.size.h > 0.0, "setup: #{wid} has no area");
    let fx = if wid == "slider" { 0.75 } else { 0.5 };
    (s.pos.x + s.size.w * fx, s.pos.y + s.size.h / 2.0)
}

fn state(h: &Host<App>) -> (u32, u32, f32) {
    (h.app.clicks, h.app.toggles, h.app.ui.slider.value())
}

/// Tap each of the three with `tap`, and count the taps that changed
/// what they should have.
fn tap_all(tap: impl Fn(&mut Host<App>, f32, f32)) -> (usize, Vec<String>) {
    let mut h = host();
    let mut landed = 0;
    let mut log = Vec::new();
    for wid in ["button", "check", "slider"] {
        let (x, y) = point(&h, wid);
        // The probe must hit the control, or a "0" means the tap missed.
        let hit = h.probe(x, y).expect("setup: the tap point hits nothing");
        let want = fulgurite::style::index_of_wid(<Ui as Widget>::SUB_TABLE, wid).unwrap() as u32;
        assert_eq!(hit.node, want, "setup: the tap point on #{wid} hits node {} instead", hit.node);
        let before = state(&h);
        tap(&mut h, x, y);
        let after = state(&h);
        let moved = match wid {
            "button" => after.0 == before.0 + 1,
            "check" => after.1 == before.1 + 1,
            _ => after.2 != before.2,
        };
        landed += moved as usize;
        log.push(format!("#{wid}: {before:?} -> {after:?}"));
    }
    (landed, log)
}

fn by_pointer(h: &mut Host<App>, x: f32, y: f32) {
    h.post(Event::down(x, y));
    h.post(Event::up(x, y));
    h.pump();
}

fn by_touch(h: &mut Host<App>, x: f32, y: f32) {
    h.post(Event::Touch { id: 7, x, y, phase: TouchPhase::Begin });
    h.post(Event::Touch { id: 7, x, y, phase: TouchPhase::End });
    h.pump();
}

/// The accept direction: the same three taps by pointer all land, so a
/// 0 from touch is about touch and not about the fixture.
#[test]
fn a_pointer_tap_lands_on_all_three() {
    let (n, log) = tap_all(by_pointer);
    println!("pointer actions handled: {n} / 3  {log:?}");
    assert_eq!(n, 3, "the fixture's pointer taps do not land");
}

#[test]
fn a_touch_tap_lands_on_all_three() {
    let (p, _) = tap_all(by_pointer);
    let (n, log) = tap_all(by_touch);
    println!("touch actions handled: {n} / 3 (pointer: {p} / 3)  {log:?}");
    assert_eq!(n, 3, "a tap on a touchscreen does not activate the control under it");
}

fn touch(h: &mut Host<App>, id: u32, x: f32, y: f32, phase: TouchPhase) {
    h.post(Event::Touch { id, x, y, phase });
}

/// **A cancelled touch is not a tap** (M44/T44.4): Begin then Cancel on
/// the button presses it, then releases the press and the capture, and
/// clicks nothing.
#[test]
fn a_cancelled_touch_clicks_nothing_and_releases_the_press() {
    let mut h = host();
    let (x, y) = point(&h, "button");
    touch(&mut h, 3, x, y, TouchPhase::Begin);
    h.pump();
    let button = fulgurite::style::index_of_wid(<Ui as Widget>::SUB_TABLE, "button").unwrap() as u32;
    assert_eq!(h.input.pressed, Some(button), "setup: the touch did not press the button");
    touch(&mut h, 3, x, y, TouchPhase::Cancel);
    h.pump();
    println!(
        "Begin then Cancel on the button: clicks {} (expected 0); pressed {:?} capture {:?} (expected None None)",
        h.app.clicks, h.input.pressed, h.input.capture
    );
    assert_eq!(h.app.clicks, 0, "a cancelled touch clicked the button");
    assert_eq!((h.input.pressed, h.input.capture), (None, None), "the cancel left the press or the capture");

    // And a slider dragged by a finger that is then cancelled lets go.
    let (sx, sy) = point(&h, "slider");
    touch(&mut h, 4, sx, sy, TouchPhase::Begin);
    h.pump();
    assert!(h.input.capture.is_some(), "setup: the slider did not capture the touch");
    touch(&mut h, 4, sx, sy, TouchPhase::Cancel);
    h.pump();
    let v = h.app.ui.slider.value();
    h.post(Event::PointerMove { x: sx - 150.0, y: sy });
    h.pump();
    println!("slider after a cancelled drag and a free move: {v} -> {} (capture {:?})", h.app.ui.slider.value(), h.input.capture);
    assert_eq!(h.input.capture, None, "the cancel did not release the slider's capture");
    assert_eq!(h.app.ui.slider.value(), v, "a free move dragged the slider after its touch was cancelled");
}

/// **Only the primary touch is a pointer**: a second finger down and up
/// on the button while the first is held elsewhere clicks nothing.
///
/// The first finger rests on the **background**, not on a control. The
/// first version held it on the slider, whose capture then took the
/// second finger's release whatever the promotion did — so promoting
/// every finger (the injection) left the test green.
#[test]
fn a_second_finger_does_not_click() {
    let mut h = host();
    let (bx, by) = point(&h, "button");
    let (ex, ey) = (310.0, 190.0);
    assert!(h.probe(ex, ey).is_none_or(|x| x.node == 0), "setup: the first finger's point is on a control");
    touch(&mut h, 1, ex, ey, TouchPhase::Begin);
    h.pump();
    assert_eq!(h.input.capture, None, "setup: the first finger captured something");
    touch(&mut h, 2, bx, by, TouchPhase::Begin);
    touch(&mut h, 2, bx, by, TouchPhase::End);
    h.pump();
    println!("second finger tapped the button while the first rested on the background: clicks {} (expected 0)", h.app.clicks);
    assert_eq!(h.app.clicks, 0, "a second finger clicked the button");
    touch(&mut h, 1, ex, ey, TouchPhase::End);
    h.pump();
    // With the first finger gone, the next Begin is primary again.
    touch(&mut h, 5, bx, by, TouchPhase::Begin);
    touch(&mut h, 5, bx, by, TouchPhase::End);
    h.pump();
    assert_eq!(h.app.clicks, 1, "after the primary lifted, the next finger did not become primary");
}

/// **X11's extra `CursorMoved`**: winit synthesises a cursor move for the
/// first touch there. It must be one more move and never a second press.
#[test]
fn a_platform_cursor_move_for_the_touch_is_not_a_second_press() {
    let mut h = host();
    let (x, y) = point(&h, "button");
    touch(&mut h, 9, x, y, TouchPhase::Begin);
    h.post(Event::PointerMove { x, y });
    touch(&mut h, 9, x, y, TouchPhase::End);
    h.post(Event::PointerMove { x, y });
    h.pump();
    println!("touch tap with the platform's cursor moves interleaved: clicks {} (expected 1)", h.app.clicks);
    assert_eq!(h.app.clicks, 1, "the platform's cursor move turned one tap into {} clicks", h.app.clicks);
}

/// **M91/T91.37 (R-shell-host-1): a panic does not leave the primary
/// touch latched.** `recover_from_panic` released the pointer's capture,
/// press and hover, but not `primary_touch`, `touch_spent` or the long
/// press, and the panic screen swallows the finger's `End`. So after R,
/// every later finger was a "second finger" and clicked nothing, and the
/// held touch's long press still came due and asked for a context menu.
/// `scripts/panic_drive.sh` is M36's gate and drives the mouse only.
///
/// Setup asserted: the first finger pressed the button, the guarded
/// entry failed, and its `End` is never posted (the screen swallowed it).
#[cfg(panic = "unwind")]
#[test]
fn a_touch_held_across_a_panic_does_not_outlive_the_retry() {
    let mut h = host();
    let (x, y) = point(&h, "button");
    let button = fulgurite::style::index_of_wid(<Ui as Widget>::SUB_TABLE, "button").unwrap() as u32;
    touch(&mut h, 1, x, y, TouchPhase::Begin);
    h.pump();
    assert_eq!(h.input.pressed, Some(button), "setup: the first finger did not press the button");
    let failed = h.guard(|_| -> () { panic!("a handler panicked on purpose (M91/T91.37)") });
    assert!(failed.is_none() && h.failure().is_some(), "setup: the guarded entry did not fail");
    // The window swallows input while the screen is up: finger 1's End
    // never arrives. Then R.
    h.retry();
    let deadline = h.next_deadline_ms();
    touch(&mut h, 2, x, y, TouchPhase::Begin);
    touch(&mut h, 2, x, y, TouchPhase::End);
    h.pump();
    println!(
        "after a panic with finger 1 down and R: next deadline {deadline:?} (want None: no long \
         press pending), a tap by finger 2 clicked {} (want 1)",
        h.app.clicks
    );
    assert_eq!(h.app.clicks, 1, "a tap after the retry clicked nothing: the held touch is still primary");
    assert_eq!(deadline, None, "the held touch's long press survived the panic: {deadline:?} ms to a context menu");
}

/// **A tap leaves no hover behind** — M92/T92.51 (R-g-mob-8). A touch's
/// `Begin` is a move and a press, so it hovers what it lands on; its `End`
/// was a release and nothing else, so the control stayed hovered after the
/// finger lifted, and painted its hover shade until the next touch landed
/// elsewhere. A lifted finger is over nothing: the host follows the
/// release with `Event::PointerLeft`. The hover is asserted to land first,
/// so a tap that never hovered cannot pass, and a cancelled touch is held
/// to the same.
#[test]
fn a_tap_leaves_no_hover_behind() {
    let mut h = host();
    let (x, y) = point(&h, "button");
    let button = fulgurite::style::index_of_wid(<Ui as Widget>::SUB_TABLE, "button").unwrap();
    for (id, end) in [(11, TouchPhase::End), (12, TouchPhase::Cancel)] {
        touch(&mut h, id, x, y, TouchPhase::Begin);
        h.pump();
        assert_eq!(h.input.hovered, Some(button as u32), "setup: the touch did not hover the button");
        assert!(h.states[button].hovered, "setup: the button's hovered bit is not set under the finger");
        touch(&mut h, id, x, y, end);
        h.pump();
        println!(
            "Begin then {end:?} on the button: hovered {:?} (want None), the button's bit {} (want false), clicks {}",
            h.input.hovered, h.states[button].hovered, h.app.clicks
        );
        assert_eq!(h.input.hovered, None, "the finger lifted ({end:?}) and the button is still hovered");
        assert!(!h.states[button].hovered, "the button's hovered bit survived the finger lifting ({end:?})");
    }
    assert_eq!(h.app.clicks, 1, "setup: the tap did not click, or the cancel did");
}

/// Show 3 of T92.51: the **pixels** under the finger, after the hover
/// blend (M86) has run its course, under both invalidation strategies.
/// Behind the shell's `session` feature, which gives `Offscreen`: `just
/// dev-shape`'s `image`-only build of these tests has it off.
#[cfg(feature = "session")]
mod shade {
    use super::*;
    use fulgurite::invalidate::Invalidation;
    use fulgurite::retain::Incremental;
    use fulgurite::Color;
    use fulgurite_shell::session::{Offscreen, Screen};

    const W: u32 = 320;
    const H: u32 = 200;
    const PAGE: Color = Color(255, 255, 255, 255);

    fn host<I: Invalidation + Default>() -> Host<App, Incremental, I> {
        let mut app = App::default();
        app.ui.button.label = "tap";
        app.ui.button.on_click = Some(|a: &mut App, _: &EventCtx| a.clicks += 1);
        let mut h: Host<App, Incremental, I> = Host::new(app, W, H);
        h.set_stylesheet(&[Rule::new(
            Selector::Id("button"),
            Patch::new()
                .width(Length::Fixed(120.0))
                .height(Length::Fixed(40.0))
                .background(Color(40, 120, 200, 255))
                .hover_dim(0.2)
                .transition_ms(150),
        )]);
        h.pump();
        h.pump();
        h
    }

    /// Run the clock past the 150 ms blend, a frame at a time, and present.
    fn settle<I: Invalidation>(h: &mut Host<App, Incremental, I>, screen: &mut Offscreen) {
        for _ in 0..6 {
            h.tick(50.0);
            h.pump();
            screen.present(h, PAGE);
        }
    }

    /// A pixel of the button's own fill: a tenth of the way in, at
    /// mid-height, clear of the label and the corners.
    fn fill<I: Invalidation>(h: &Host<App, Incremental, I>, screen: &Offscreen, i: usize) -> [u8; 4] {
        let s = h.states[i];
        let (x, y) = ((s.pos.x + s.size.w * 0.1) as u32, (s.pos.y + s.size.h / 2.0) as u32);
        let p = ((y * W + x) * 4) as usize;
        screen.canvas.pixels[p..p + 4].try_into().unwrap()
    }

    fn tap_and_read<I: Invalidation + Default>() {
        let strategy = std::any::type_name::<I>();
        let mut h = host::<I>();
        let mut screen = Offscreen::new(W, H, None);
        screen.present(&mut h, PAGE);
        let button = fulgurite::style::index_of_wid(<Ui as Widget>::SUB_TABLE, "button").unwrap();
        let rest = fill(&h, &screen, button);
        // The shade, shown by a hover alone, so the bound below is a
        // difference this frame can exhibit.
        let s = h.states[button];
        let (x, y) = (s.pos.x + s.size.w / 2.0, s.pos.y + s.size.h / 2.0);
        h.post(Event::PointerMove { x, y });
        h.pump();
        settle(&mut h, &mut screen);
        let shaded = fill(&h, &screen, button);
        // Off it by a move, onto the background: the path that already
        // cleared a hover, so the blend's way back is shown to reach rest.
        h.post(Event::PointerMove { x: W as f32 - 4.0, y: H as f32 - 4.0 });
        h.pump();
        settle(&mut h, &mut screen);
        assert_ne!(shaded, rest, "setup ({strategy}): a hover paints no shade, so the check cannot fail");
        assert_eq!(fill(&h, &screen, button), rest, "setup ({strategy}): a move off did not restore the fill");
        // The tap.
        h.post(Event::Touch { id: 21, x, y, phase: TouchPhase::Begin });
        h.pump();
        settle(&mut h, &mut screen);
        assert_eq!(h.input.hovered, Some(button as u32), "setup ({strategy}): the touch did not hover the button");
        h.post(Event::Touch { id: 21, x, y, phase: TouchPhase::End });
        h.pump();
        settle(&mut h, &mut screen);
        let after = fill(&h, &screen, button);
        println!(
            "{strategy}: the button's fill at rest {rest:?}, hovered {shaded:?}, 300 ms after a tap {after:?} \
             (want the rest); clicks {}",
            h.app.clicks
        );
        assert_eq!(h.app.clicks, 1, "setup ({strategy}): the tap did not click");
        assert_eq!(after, rest, "{strategy}: the button still shows its hover shade after the finger lifted");
    }

    #[test]
    fn a_tapped_button_returns_to_its_resting_fill_under_boundaries() {
        tap_and_read::<fulgurite::Boundaries<256>>();
    }

    #[test]
    fn a_tapped_button_returns_to_its_resting_fill_under_everything() {
        tap_and_read::<fulgurite::Everything>();
    }
}
