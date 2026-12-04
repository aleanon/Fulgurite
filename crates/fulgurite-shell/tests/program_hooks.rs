//! **The two program hooks M60 adds** — `Program::on_key` (T60.1) and
//! `Program::style_by` (T60.2), `docs/plan-tally-slim.md` §2.
//!
//! Every gate here builds its host with `Program::host`, the function the
//! window's session boots through, and drives it with `post` and `pump` —
//! the queue and the pump the window and the agent use (rule 1). Each one
//! asserts that its action *landed* (the hook's own call count, `pump`'s
//! `handled`, a click reaching its handler) before it compares a frame,
//! and prints the quantity it bounds.

use fulgurite::display::Color;
use fulgurite::event::EventCtx;
use fulgurite::invalidate::{Boundaries, Everything, Invalidation};
use fulgurite::prelude::*;
use fulgurite::retain::Incremental;
use fulgurite::style::{Patch, Rule, Selector};
use fulgurite::{Event, Key, Mods};
use fulgurite_shell::program::{application, KeyOutcome, Program};
use fulgurite_shell::software::Canvas;
use fulgurite_shell::Host;
use fulgurite_widgets::prelude::*;

const W: u32 = 320;
const H: u32 = 200;
const PAGE: Color = Color(255, 255, 255, 255);
const INK: Color = Color(0x20, 0x20, 0x20, 0xff);
const NEG: Color = Color(0xfb, 0x71, 0x85, 0xff);

#[derive(StaticTree, Default)]
#[widget(column, spacing = 8.0)]
struct Ui {
    #[widget_id("value")]
    value: Label<String>,
    #[widget_id("field")]
    field: TextInput,
    #[widget_id("flip")]
    flip: Button<Count>,
}

/// The state: the count, and how many times the key hook was called.
#[derive(Default)]
struct Count {
    n: i64,
    calls: u32,
}

#[derive(DeriveApp, Default)]
struct Keys {
    #[tree]
    ui: Ui,
    #[state]
    #[bind(ui.value, n, "{}")]
    count: Count,
}

/// Up adds ten — so "0" becomes "10" and the label's box grows, which
/// the block glyphs of a font-less canvas can show — Down takes ten,
/// Escape quits, anything else is not the application's.
fn keys(c: &mut Count, key: Key, _mods: Mods) -> KeyOutcome {
    c.calls += 1;
    match key {
        Key::Up => {
            c.n += 10;
            KeyOutcome::Handled
        }
        Key::Down => {
            c.n -= 10;
            KeyOutcome::Handled
        }
        Key::Escape => KeyOutcome::Quit,
        _ => KeyOutcome::Ignored,
    }
}

/// The value is drawn in `NEG` while the count is negative.
fn sheet(sign: i64) -> Vec<Rule> {
    vec![Rule::new(Selector::Id("value"), Patch::new().color(if sign < 0 { NEG } else { INK }))]
}

fn boot() -> Keys {
    let mut k = Keys::default();
    k.ui.flip.label = "flip";
    k.ui.flip.on_click = Some(|c: &mut Count, _: &EventCtx| c.n -= 20);
    k
}

fn program() -> Program<Keys> {
    application(boot).size(W, H).on_key(keys).style_by(|k: &Keys| k.count.n.signum(), sheet)
}

fn frame<A: fulgurite::event::App, I: Invalidation>(h: &Host<A, Incremental, I>) -> Vec<u8> {
    let mut c = Canvas::new(W, H);
    c.clear(PAGE);
    h.render(&mut c);
    c.pixels
}

fn differing(a: &[u8], b: &[u8]) -> usize {
    a.chunks(4).zip(b.chunks(4)).filter(|(x, y)| x != y).count()
}

fn key(h: &mut Host<Keys, Incremental, impl Invalidation>, k: Key) {
    h.post(Event::Key { key: k, down: true });
    h.post(Event::Key { key: k, down: false });
}

fn index(wid: &str) -> usize {
    fulgurite::style::index_of_wid(<Ui as Widget>::SUB_TABLE, wid).unwrap_or_else(|| panic!("no #{wid}"))
}

fn centre<A: fulgurite::event::App, I: Invalidation>(h: &Host<A, Incremental, I>, wid: &str) -> (f32, f32) {
    let s = &h.states[index(wid)];
    (s.pos.x + s.size.w / 2.0, s.pos.y + s.size.h / 2.0)
}

/// **An unconsumed key reaches the hook, and its change is drawn under
/// `Boundaries`** — the default strategy, compared pixel for pixel with
/// the `Everything` diagnostic (§0 rule 2).
#[test]
fn an_unconsumed_key_reaches_the_hook_and_is_painted_under_boundaries() {
    let mut b: Host<Keys, Incremental, Boundaries<256>> = program().host();
    let mut e: Host<Keys, Incremental, Everything> = program().host();
    b.pump();
    e.pump();
    let before = frame(&b);

    key(&mut b, Key::Up);
    key(&mut e, Key::Up);
    let handled = b.pump();
    e.pump();
    println!(
        "Up: hook calls {} (want 1: the release is not a press), count {} (want 10), pump handled {handled}",
        b.app.count.calls, b.app.count.n
    );
    assert_eq!(b.app.count.calls, 1, "the hook never ran for an unconsumed Up, or ran for its release too");
    assert_eq!(b.app.count.n, 10, "the hook's change did not land");
    assert!(handled, "a key the hook handled must count as handled");
    assert_eq!(b.app.ui.value.as_str(), "10", "the binding did not present the hook's change");

    let (after_b, after_e) = (frame(&b), frame(&e));
    let moved = differing(&before, &after_b);
    let stale = differing(&after_b, &after_e);
    println!("the key's frame: {moved} px changed (bound > 0); Boundaries vs Everything differ by {stale} px (bound 0)");
    assert!(moved > 0, "the frame after the key is the frame before it");
    assert_eq!(stale, 0, "Boundaries drew a stale frame for a key the hook handled");
}

/// **A key a focused widget owns never reaches the hook** — navigation
/// and editing keys in a `TextInput`, which owns its arrows (M44/T44.1),
/// and Tab, which dispatch consumes to move focus.
/// And the accept direction, in the same session: with nothing focused
/// the same Up does reach it.
#[test]
fn a_key_a_focused_widget_consumes_never_reaches_the_hook() {
    let mut h: Host<Keys, Incremental, Boundaries<256>> = program().host();
    h.pump();
    let (x, y) = centre(&h, "field");
    h.click(x, y);
    h.pump();
    let field = index("field") as u32;
    println!("setup: focus after clicking #field is {:?} (want Some({field}))", h.input.focus);
    assert_eq!(h.input.focus, Some(field), "setup: the click did not focus the field");

    // The field is empty, so each of these is a no-op at its edge and
    // dispatch reports it unconsumed (`handled` false) — which is the
    // case the rule exists for: a field owns its navigation and editing
    // keys whether or not it moved, or an arrow at the end of a field
    // would nudge the application (§2.1).
    for k in [Key::Left, Key::Right, Key::Up, Key::Down, Key::Home, Key::End, Key::Backspace, Key::Delete] {
        key(&mut h, k);
        let handled = h.pump();
        println!("{k:?} into the focused field: handled {handled}, hook calls {}", h.app.count.calls);
        assert_eq!(h.input.focus, Some(field), "setup: {k:?} moved focus off the field");
        assert_eq!(h.app.count.calls, 0, "{k:?} belongs to the focused field and still reached the hook");
    }
    key(&mut h, Key::Tab);
    h.pump();
    println!("Tab: focus {:?}, hook calls {}", h.input.focus, h.app.count.calls);
    assert_ne!(h.input.focus, Some(field), "setup: Tab did not move focus");
    assert_eq!(h.app.count.calls, 0, "Tab moved focus and still reached the hook");

    // The accept direction: nothing focused, and Up is the application's.
    h.input.focus = None;
    key(&mut h, Key::Up);
    h.pump();
    println!("Up with nothing focused: hook calls {} (want 1), count {} (want 10)", h.app.count.calls, h.app.count.n);
    assert_eq!(h.app.count.calls, 1, "an unconsumed Up did not reach the hook");
    assert_eq!(h.app.count.n, 10);
}

/// `Quit` asks to close and `Ignored` is not handled.
#[test]
fn quit_is_recorded_and_ignored_is_not_handled() {
    let mut h: Host<Keys, Incremental, Boundaries<256>> = program().host();
    h.pump();
    key(&mut h, Key::Char('x'));
    let handled = h.pump();
    println!("x: hook calls {}, handled {handled} (want false), quit {}", h.app.count.calls, h.quit_requested());
    assert_eq!(h.app.count.calls, 1, "the hook never saw an unconsumed x");
    assert!(!handled, "an Ignored key counted as handled");
    assert!(!h.quit_requested());
    key(&mut h, Key::Escape);
    h.pump();
    println!("Escape: hook calls {}, quit {} (want true)", h.app.count.calls, h.quit_requested());
    assert_eq!(h.app.count.calls, 2, "the hook never saw an unconsumed Escape");
    assert!(h.quit_requested(), "KeyOutcome::Quit was not recorded");
}

// ---- an unsplit application ----------------------------------------------

#[derive(StaticTree, Default)]
#[widget(column, spacing = 8.0)]
struct LooseUi {
    #[widget_id("note")]
    note: Label,
    #[widget_id("other")]
    other: Label,
}

#[derive(DeriveApp, Default)]
struct Loose {
    #[tree]
    ui: LooseUi,
}

/// **An unsplit application's hook may write the tree**, with no binding
/// to mark it — so `Handled` must mark everything, or `Boundaries` skips
/// the note and draws last frame's (§2.1).
#[test]
fn an_unsplit_hook_that_writes_the_tree_is_painted_under_boundaries() {
    fn program() -> Program<Loose> {
        application(|| {
            let mut l = Loose::default();
            l.ui.other.set("other");
            l
        })
        .size(W, H)
        .on_key(|l: &mut Loose, k: Key, _: Mods| {
            if k != Key::Up {
                return KeyOutcome::Ignored;
            }
            l.ui.note.set("a long note the hook wrote");
            KeyOutcome::Handled
        })
    }
    let mut b: Host<Loose, Incremental, Boundaries<256>> = program().host();
    let mut e: Host<Loose, Incremental, Everything> = program().host();
    b.pump();
    e.pump();
    let before = frame(&b);
    for h in [&mut b as &mut dyn FnPost, &mut e] {
        h.up();
    }
    let handled = b.pump();
    e.pump();
    let (after_b, after_e) = (frame(&b), frame(&e));
    let (moved_e, stale) = (differing(&before, &after_e), differing(&after_b, &after_e));
    println!(
        "Up: note {:?}, handled {handled}; Everything's frame moved {moved_e} px (bound > 0), Boundaries differs by {stale} px (bound 0)",
        b.app.ui.note.as_str()
    );
    assert_eq!(b.app.ui.note.as_str(), "a long note the hook wrote", "the hook never ran");
    assert!(moved_e > 0, "setup: the note's change is not visible even under Everything");
    assert_eq!(stale, 0, "Boundaries drew a stale frame for an unsplit hook's write");
}

/// Posting Up to hosts of two strategies through one loop.
trait FnPost {
    fn up(&mut self);
}
impl<I: Invalidation> FnPost for Host<Loose, Incremental, I> {
    fn up(&mut self) {
        self.post(Event::Key { key: Key::Up, down: true });
    }
}

// ---- style keyed on state -------------------------------------------------

/// Pixels exactly `c` inside `wid`'s box.
fn pixels_of<A: fulgurite::event::App, I: Invalidation>(h: &Host<A, Incremental, I>, px: &[u8], wid: &str, c: Color) -> usize {
    let s = &h.states[index(wid)];
    let (x0, y0) = (s.pos.x.max(0.0) as u32, s.pos.y.max(0.0) as u32);
    let (x1, y1) = (((s.pos.x + s.size.w) as u32).min(W), ((s.pos.y + s.size.h) as u32).min(H));
    let mut n = 0;
    for y in y0..y1 {
        for x in x0..x1 {
            let i = ((y * W + x) * 4) as usize;
            if px[i..i + 3] == [c.0, c.1, c.2] {
                n += 1;
            }
        }
    }
    n
}

/// **A click that flips the key is drawn in the new sheet on the frame
/// the click lands** — one pump, no second frame to catch up (§2.2).
#[test]
fn a_click_that_flips_the_key_is_drawn_in_the_new_sheet_on_its_own_frame() {
    let mut b: Host<Keys, Incremental, Boundaries<256>> = program().host();
    let mut e: Host<Keys, Incremental, Everything> = program().host();
    b.pump();
    e.pump();
    let neg_before = pixels_of(&b, &frame(&b), "value", NEG);
    let (x, y) = centre(&b, "flip");
    b.click(x, y);
    e.click(x, y);
    let handled = b.pump();
    e.pump();
    let (fb, fe) = (frame(&b), frame(&e));
    let neg_after = pixels_of(&b, &fb, "value", NEG);
    let stale = differing(&fb, &fe);
    println!(
        "flip: handled {handled}, count {} (want -20); #value in NEG: {neg_before} px before (want 0), \
         {neg_after} px on the click's frame (bound > 0); Boundaries vs Everything {stale} px (bound 0)",
        b.app.count.n
    );
    assert!(handled && b.app.count.n == -20, "setup: the click did not reach its handler");
    assert_eq!(neg_before, 0, "setup: the value was already negative-coloured");
    assert!(neg_after > 0, "the sign flipped and the value was not drawn in the negative sheet on that frame");
    assert_eq!(stale, 0, "Boundaries drew the re-styled frame differently from Everything");

    // And back: three Ups cross zero, and the sheet follows again.
    // Focus off the button first: the click focused it, and an arrow on a
    // focused button with a focusable sibling moves focus in the group
    // (T15.6) — consumed, so the hook would never see it (§2.1).
    b.input.focus = None;
    for _ in 0..3 {
        key(&mut b, Key::Up);
    }
    b.pump();
    let fb = frame(&b);
    println!("three Ups: count {} (want 10); #value in NEG {} px (want 0)", b.app.count.n, pixels_of(&b, &fb, "value", NEG));
    assert_eq!(b.app.count.n, 10);
    assert_eq!(pixels_of(&b, &fb, "value", NEG), 0, "the value kept the negative sheet after the count went positive");
}

// ---- a palette keyed on state: M92/T92.32 (R-g-api-8) ---------------------

use fulgurite::display::{GradShape, Stops};
use fulgurite::style::{Fill, Palette, Role};

/// The value takes the accent role, so its colour is the palette's.
const ROLED: &[Rule] = &[Rule::new(Selector::Id("value"), Patch::new().color_role(Role::Accent))];

/// One fill whose second stop is a role: the table follows the palette
/// too, and nothing in the tree has to use it for that to be read.
const FILLS: [Fill; 1] = [Fill::new(Stops::two(PAGE, PAGE), GradShape::Linear { angle: 0.0 }).role(1, Role::Accent)];

/// Dark while the count is negative: `flip` takes twenty, so one click
/// is a change of theme the application made by itself.
fn themed() -> Program<Keys> {
    application(boot)
        .size(W, H)
        .on_key(keys)
        .style(ROLED)
        .fills(&FILLS)
        .palette_by(|k: &Keys| k.count.n < 0, |dark| if dark { Palette::DARK } else { Palette::LIGHT })
}

/// **A handler flips a flag and the palette follows, on the frame the
/// click lands** — the task's Show. Until T92.32 a program's palette was
/// a constant, and the only route to a theme switch in a running window
/// was `Host::set_palette` called from outside the application.
///
/// Shown red by removing the palette's key from the after-update hook:
/// "#value in the dark accent: 0 px on the click's frame (bound > 0)",
/// with the click landed and the count at -20.
#[test]
fn a_handler_that_flips_the_key_re_themes_its_own_frame() {
    let (light, dark) = (Palette::LIGHT.accent, Palette::DARK.accent);
    assert_ne!(light, dark, "setup: the palettes differ in the role the label takes");
    let mut b: Host<Keys, Incremental, Boundaries<256>> = themed().host();
    let mut e: Host<Keys, Incremental, Everything> = themed().host();
    b.pump();
    e.pump();
    let first = frame(&b);
    let (light_before, dark_before) = (pixels_of(&b, &first, "value", light), pixels_of(&b, &first, "value", dark));
    assert!(light_before > 0, "setup: the value is not drawn in the light accent to begin with");
    assert_eq!(dark_before, 0, "setup: the value is already in the dark accent");
    assert_eq!(b.fills()[0].stops.color[1], light, "setup: the fill's role stop is not the light accent");

    let (x, y) = centre(&b, "flip");
    b.click(x, y);
    e.click(x, y);
    let handled = b.pump();
    e.pump();
    let (fb, fe) = (frame(&b), frame(&e));
    let (dark_after, light_after) = (pixels_of(&b, &fb, "value", dark), pixels_of(&b, &fb, "value", light));
    let stale = differing(&fb, &fe);
    println!(
        "flip: handled {handled}, count {} (want -20); #value in the dark accent: {dark_after} px on the click's frame \
         (bound > 0), {light_after} px still light (want 0); Boundaries vs Everything {stale} px (bound 0)",
        b.app.count.n
    );
    assert!(handled && b.app.count.n == -20, "setup: the click did not reach its handler");
    assert!(dark_after > 0, "the flag flipped and the value was not drawn under the new palette on that frame");
    assert_eq!(light_after, 0, "part of the value kept the old palette");
    assert_eq!(stale, 0, "Boundaries drew the re-themed frame differently from Everything");
    assert_eq!(*b.palette(), Palette::DARK, "the host's own palette is not the one the frame was drawn under");
    assert_eq!(b.fills()[0].stops.color[1], dark, "the fill table's role stop kept the old palette");

    // And back: three Ups cross zero, through the key hook this time.
    b.input.focus = None;
    for _ in 0..3 {
        key(&mut b, Key::Up);
    }
    b.pump();
    let fb = frame(&b);
    println!("three Ups: count {} (want 10); #value in the dark accent {} px (want 0)", b.app.count.n, pixels_of(&b, &fb, "value", dark));
    assert_eq!(pixels_of(&b, &fb, "value", dark), 0, "the value kept the dark palette after the count went positive");
    assert_eq!(*b.palette(), Palette::LIGHT);
}

/// **The key is asked at boot and again for an adopted application**, so
/// a host starts under the palette its state names. And a palette set
/// from outside stands until the key next changes.
#[test]
fn the_palette_key_is_asked_at_boot_and_on_adopt() {
    fn negative() -> Keys {
        let mut k = boot();
        k.count.n = -5;
        k
    }
    let p = application(negative).size(W, H).style(ROLED).palette_by(|k: &Keys| k.count.n < 0, |d| if d { Palette::DARK } else { Palette::LIGHT });
    let mut h: Host<Keys, Incremental, Boundaries<256>> = p.host();
    println!("booted negative: dark {}", *h.palette() == Palette::DARK);
    assert_eq!(*h.palette(), Palette::DARK, "the key was not asked at boot");
    h.pump();
    assert!(pixels_of(&h, &frame(&h), "value", Palette::DARK.accent) > 0, "the first frame was not drawn under the boot state's palette");

    h.adopt(boot());
    println!("adopted a positive application: light {}", *h.palette() == Palette::LIGHT);
    assert_eq!(*h.palette(), Palette::LIGHT, "the key was not asked of the adopted application");

    // From outside: it stands while the key's value does.
    h.set_palette(Palette::DARK);
    h.pump();
    h.pump();
    assert_eq!(*h.palette(), Palette::DARK, "a palette set from outside was overridden with the key unchanged");
}

/// **Both keys in one pump**: the click changes the sheet's key and the
/// palette's. The new sheet is cascaded once, under the new palette, so
/// a role only the negative sheet names is drawn in the dark palette's
/// colour on that frame.
///
/// Shown red by cascading the keyed sheet under the palette the pump
/// started with: "0 px in the dark accent, 288 px in the light accent".
/// Asking the two keys in the other order is **not** a fault this can
/// see, and is not one: the palette's own cascade then runs second and
/// repairs it, at the price of cascading twice.
#[test]
fn a_sheet_and_a_palette_keyed_on_one_change_agree_on_its_frame() {
    fn by_sign(sign: i64) -> Vec<Rule> {
        vec![Rule::new(Selector::Id("value"), Patch::new().color_role(if sign < 0 { Role::Accent } else { Role::Muted }))]
    }
    let p = || {
        application(boot)
            .size(W, H)
            .style_by(|k: &Keys| k.count.n.signum(), by_sign)
            .palette_by(|k: &Keys| k.count.n < 0, |dark| if dark { Palette::DARK } else { Palette::LIGHT })
    };
    let mut b: Host<Keys, Incremental, Boundaries<256>> = p().host();
    let mut e: Host<Keys, Incremental, Everything> = p().host();
    b.pump();
    e.pump();
    assert!(pixels_of(&b, &frame(&b), "value", Palette::LIGHT.muted) > 0, "setup: the value starts in the light muted role");
    let (x, y) = centre(&b, "flip");
    b.click(x, y);
    e.click(x, y);
    let handled = b.pump();
    e.pump();
    let (fb, fe) = (frame(&b), frame(&e));
    let (dark, light) = (pixels_of(&b, &fb, "value", Palette::DARK.accent), pixels_of(&b, &fb, "value", Palette::LIGHT.accent));
    println!(
        "both keys: handled {handled}; #value {dark} px in the dark accent (bound > 0), {light} px in the light accent (want 0); \
         Boundaries vs Everything {} px (bound 0)",
        differing(&fb, &fe)
    );
    assert!(handled && b.app.count.n == -20, "setup: the click did not reach its handler");
    assert!(dark > 0, "the new sheet was not drawn under the new palette: {dark} px in the dark accent");
    assert_eq!(light, 0, "the new sheet resolved against the old palette");
    assert_eq!(differing(&fb, &fe), 0);
}

// A tree with a subtree the click does not touch, for the mark.

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct Aside {
    #[widget_id("aside")]
    aside: Label,
}

#[derive(StaticTree, Default)]
#[widget(column, spacing = 8.0)]
struct TwoParts {
    side: Aside,
    #[widget_id("theme")]
    theme: Button<bool>,
}

#[derive(DeriveApp, Default)]
struct Parted {
    #[tree]
    ui: TwoParts,
    #[state]
    dark: bool,
}

/// **A subtree the click never touched is re-themed too.** The handler
/// writes one flag and no binding reads it, so under `Boundaries` only
/// the pressed button is marked; `#aside` sits in a container that is
/// clean and would be skipped before a widget saw the new style. A
/// change of palette marks everything, as `Host::set_palette` does.
///
/// Shown red by cascading without the mark: "#aside 0 px in the dark
/// accent; Boundaries vs Everything 480 px (bound 0)". The test above
/// cannot see that fault: its label is bound to the state the click
/// changes, so it is marked whatever the palette does.
#[test]
fn a_palette_change_reaches_a_subtree_the_click_did_not_mark() {
    const SHEET: &[Rule] = &[Rule::new(Selector::Id("aside"), Patch::new().color_role(Role::Accent))];
    fn boot() -> Parted {
        let mut p = Parted::default();
        p.ui.side.aside = Label::new("aside");
        p.ui.theme.label = "theme";
        p.ui.theme.on_click = Some(|dark: &mut bool, _: &EventCtx| *dark = !*dark);
        p
    }
    let p = || application(boot).size(W, H).style(SHEET).palette_by(|p: &Parted| p.dark, |d| if d { Palette::DARK } else { Palette::LIGHT });
    let at = |h: &Host<Parted, Incremental, Boundaries<256>>, px: &[u8], c: Color| {
        let i = fulgurite::style::index_of_wid(<TwoParts as Widget>::SUB_TABLE, "aside").expect("#aside");
        let s = &h.states[i];
        let mut n = 0;
        for y in s.pos.y as u32..(s.pos.y + s.size.h) as u32 {
            for x in s.pos.x as u32..(s.pos.x + s.size.w) as u32 {
                let k = ((y * W + x) * 4) as usize;
                n += (px[k..k + 3] == [c.0, c.1, c.2]) as usize;
            }
        }
        n
    };
    let mut b: Host<Parted, Incremental, Boundaries<256>> = p().host();
    let mut e: Host<Parted, Incremental, Everything> = p().host();
    for _ in 0..2 {
        b.pump();
        e.pump();
    }
    assert!(b.changed().can_skip(), "setup: a still frame leaves nothing marked");
    assert!(at(&b, &frame(&b), Palette::LIGHT.accent) > 0, "setup: #aside is drawn in the light accent");
    let i = fulgurite::style::index_of_wid(<TwoParts as Widget>::SUB_TABLE, "theme").expect("#theme");
    let s = &b.states[i];
    let (x, y) = (s.pos.x + s.size.w / 2.0, s.pos.y + s.size.h / 2.0);
    b.click(x, y);
    e.click(x, y);
    let handled = b.pump();
    e.pump();
    let (fb, fe) = (frame(&b), frame(&e));
    let dark = at(&b, &fb, Palette::DARK.accent);
    let stale = differing(&fb, &fe);
    println!(
        "theme: handled {handled}, dark {}; #aside {dark} px in the dark accent (bound > 0); Boundaries vs Everything {stale} px (bound 0)",
        b.app.dark
    );
    assert!(handled && b.app.dark, "setup: the click did not reach its handler");
    assert!(dark > 0, "a subtree the click did not mark kept the old palette");
    assert_eq!(stale, 0, "Boundaries drew the re-themed frame differently from Everything");
}

// ---- M92/T92.94 (R-g-close-26): the page follows the state ---------------

const DARK_PAGE: Color = Color(15, 23, 42, 255);

fn page_of(dark: bool) -> Color {
    if dark {
        DARK_PAGE
    } else {
        PAGE
    }
}

/// `themed`, with its page on the palette's key, and a hook for the
/// desktop's theme that sets the count's sign.
fn paged() -> Program<Keys> {
    themed().page_by(|k: &Keys| k.count.n < 0, page_of).on_theme(|c: &mut Count, dark| {
        c.n = if dark { -1 } else { 1 };
        KeyOutcome::Handled
    })
}

/// One present into a canvas that keeps its pixels, as a window's
/// backend makes it: the host's damage, cleared to the page it names.
fn present<I: Invalidation>(h: &mut Host<Keys, Incremental, I>, c: &mut Canvas, age: u8) -> fulgurite::retain::Damage {
    let damage = h.take_damage_for_age(age);
    let page = h.page().expect("setup: the program keyed its page, so the host names one");
    fulgurite::Renderer::render_scene(
        c,
        fulgurite::Scene { list: &h.list, width: W, height: H, damage, page: Some(page), images: None, text: None },
    );
    damage
}

/// The bottom-right pixel, which no node of this tree covers.
fn corner(c: &Canvas) -> Color {
    let i = ((H - 1) * W + (W - 1)) as usize * 4;
    Color(c.pixels[i], c.pixels[i + 1], c.pixels[i + 2], c.pixels[i + 3])
}

/// **A handler flips the theme and the page follows on that frame,
/// everywhere no node paints** — R-g-close-26. The page was a constant
/// the window read once, so `palette_by` changed every role and left the
/// clear colour.
///
/// Shown red with `Host::ask_page` not called after the pump: "the
/// corner after the flip: Color(255, 255, 255, 255) (want Color(15, 23,
/// 42, 255)); the host's page Some(Color(255, 255, 255, 255))", the click
/// landed and the count at -20. And with the key asked but the surface
/// not owed (`repaint_all` removed): the host's page is dark and the
/// corner is still white, because the frame's damage is its nodes'.
#[test]
fn a_handler_that_flips_the_key_changes_the_page_on_its_own_frame() {
    for strategy in ["Boundaries", "Everything"] {
        let mut canvas = Canvas::new(W, H);
        let (before, after, handled, n, page, damage) = if strategy == "Boundaries" {
            let mut h: Host<Keys, Incremental, Boundaries<256>> = paged().host();
            page_flip(&mut h, &mut canvas)
        } else {
            let mut h: Host<Keys, Incremental, Everything> = paged().host();
            page_flip(&mut h, &mut canvas)
        };
        println!(
            "[{strategy}] the corner before the flip: {before:?} (want {PAGE:?}); flip: handled {handled}, count {n} \
             (want -20); the corner after the flip: {after:?} (want {DARK_PAGE:?}); the host's page {page:?}; \
             that frame's damage {damage:?}"
        );
        assert_eq!(before, PAGE, "setup: the corner is not the light page, so a node covers it or the page is wrong");
        assert!(handled && n == -20, "setup: the click did not reach its handler");
        assert_eq!(page, Some(DARK_PAGE), "the key flipped and the host still names the old page");
        assert_eq!(after, DARK_PAGE, "the page changed and a pixel no node covers kept the old one");
    }
}

fn page_flip<I: Invalidation>(
    h: &mut Host<Keys, Incremental, I>,
    canvas: &mut Canvas,
) -> (Color, Color, bool, i64, Option<Color>, fulgurite::retain::Damage) {
    h.pump();
    present(h, canvas, 0);
    let before = corner(canvas);
    let (x, y) = centre(h, "flip");
    h.click(x, y);
    let handled = h.pump();
    let damage = present(h, canvas, 1);
    (before, corner(canvas), handled, h.app.count.n, h.page(), damage)
}

/// **The desktop's theme reaches the application as an event**, and a
/// program with no hook for it is not changed by it.
///
/// Shown red with the driver's intake sending `Event::Theme` to dispatch
/// as it does a pointer event: "Theme {{ dark: true }}: handled false,
/// count 0 (want -1)".
#[test]
fn the_desktop_theme_reaches_the_hook_and_the_page() {
    let mut h: Host<Keys, Incremental, Boundaries<256>> = paged().host();
    let mut canvas = Canvas::new(W, H);
    h.pump();
    present(&mut h, &mut canvas, 0);
    assert_eq!((corner(&canvas), *h.palette()), (PAGE, Palette::LIGHT), "setup: the program boots light");

    h.post(Event::Theme { dark: true });
    let handled = h.pump();
    present(&mut h, &mut canvas, 1);
    println!(
        "Theme {{ dark: true }}: handled {handled}, count {} (want -1), corner {:?} (want {DARK_PAGE:?}), dark palette {}",
        h.app.count.n,
        corner(&canvas),
        *h.palette() == Palette::DARK
    );
    assert!(handled, "the theme hook answered Handled and the pump did not say so");
    assert_eq!(h.app.count.n, -1, "the event did not reach `Program::on_theme`");
    assert_eq!(*h.palette(), Palette::DARK, "the palette's key did not follow the state the hook wrote");
    assert_eq!(corner(&canvas), DARK_PAGE, "the page's key did not follow the state the hook wrote");

    // Without a hook the event is nobody's: nothing is handled, nothing
    // changes. `themed` has a palette key and no theme hook.
    let mut plain: Host<Keys, Incremental, Boundaries<256>> = themed().host();
    plain.pump();
    plain.post(Event::Theme { dark: true });
    let handled = plain.pump();
    println!("with no hook: handled {handled} (want false), count {} (want 0)", plain.app.count.n);
    assert!(!handled && plain.app.count.n == 0 && *plain.palette() == Palette::LIGHT);
    assert_eq!(plain.page(), None, "a program that keyed no page names none");
}

// ---- M96/T96.5 (R-j-shell-1): a page that is the palette's ----------------

/// `themed` with its page the palette's `page` role, and the desktop's
/// theme setting the count's sign.
fn palette_paged() -> Program<Keys> {
    themed().page_from_palette().on_theme(|c: &mut Count, dark| {
        c.n = if dark { -1 } else { 1 };
        KeyOutcome::Handled
    })
}

/// **Every path that changes the palette repaints a page that is the
/// palette's**, under both strategies — R-j-shell-1. `Host::set_palette`
/// (the agent's route) owed the whole surface when the page moved; the
/// palette's key, asked in the after-update hook, assigned the palette and
/// owed nothing, so after a handler or the desktop's theme flipped it,
/// `Host::page()` answered the dark page and every pixel no node covers
/// kept the light one. The page is now compared once a pump with the one
/// the surface was last owed at, whatever changed it.
///
/// The paths, each from a fresh host booted light: a handler flipping
/// the key, `Event::Theme` through `Program::on_theme`, `Host::set_palette`,
/// and `Host::adopt` of an application whose key names the dark palette.
/// Each asserts its change landed (the palette in force is dark) and
/// prints the corner no node covers beside the dark page.
#[test]
fn every_path_that_changes_the_palette_repaints_its_page() {
    type Path<I> = (&'static str, fn(&mut Host<Keys, Incremental, I>));
    fn paths<I: Invalidation>() -> [Path<I>; 4] {
        [
            ("a handler flips the key", |h| {
                let (x, y) = centre(h, "flip");
                h.click(x, y);
            }),
            ("the desktop's theme through on_theme", |h| h.post(Event::Theme { dark: true })),
            ("Host::set_palette", |h| h.set_palette(Palette::DARK)),
            ("Host::adopt of a dark application", |h| {
                let mut app = boot();
                app.count.n = -5;
                h.adopt(app);
            }),
        ]
    }
    fn run<I: Invalidation>(strategy: &str, bad: &mut Vec<String>) {
        for (name, act) in paths::<I>() {
            let mut h: Host<Keys, Incremental, I> = palette_paged().host();
            let mut canvas = Canvas::new(W, H);
            h.pump();
            present(&mut h, &mut canvas, 0);
            let before = corner(&canvas);
            assert_eq!(before, Palette::LIGHT.page, "setup [{strategy}] {name}: the corner is not the light page");
            act(&mut h);
            h.pump();
            let damage = present(&mut h, &mut canvas, 1);
            let after = corner(&canvas);
            println!(
                "[{strategy}] {name}: palette dark {}, page {:?}; corner {after:?} (want {:?}); damage {damage:?}",
                *h.palette() == Palette::DARK,
                h.page(),
                Palette::DARK.page
            );
            assert_eq!(*h.palette(), Palette::DARK, "setup [{strategy}] {name}: the palette did not change");
            if after != Palette::DARK.page {
                bad.push(format!("[{strategy}] {name}: corner {after:?}"));
            }
        }
    }
    let mut bad = Vec::new();
    run::<Boundaries<256>>("Boundaries", &mut bad);
    run::<Everything>("Everything", &mut bad);
    assert!(bad.is_empty(), "the palette's page changed and a pixel no node covers kept the old one: {bad:#?}");

    // The other direction: a palette whose page did not move owes nothing
    // whole. The dark palette here keeps the light page.
    const DARK_ON_LIGHT: Palette = Palette { page: Palette::LIGHT.page, ..Palette::DARK };
    let same_page = themed()
        .page_from_palette()
        .palette_by(|k: &Keys| k.count.n < 0, |dark| if dark { DARK_ON_LIGHT } else { Palette::LIGHT });
    let mut h: Host<Keys, Incremental, Boundaries<256>> = same_page.host();
    let mut canvas = Canvas::new(W, H);
    h.pump();
    present(&mut h, &mut canvas, 0);
    let (x, y) = centre(&h, "flip");
    h.click(x, y);
    h.pump();
    let damage = present(&mut h, &mut canvas, 1);
    println!("a palette change that keeps the page: palette changed {}, damage {damage:?} (want not All)", *h.palette() == DARK_ON_LIGHT);
    assert_eq!(*h.palette(), DARK_ON_LIGHT, "setup: the click did not change the palette");
    assert!(!matches!(damage, fulgurite::retain::Damage::All), "a palette change that kept the page owed the whole surface");
}
