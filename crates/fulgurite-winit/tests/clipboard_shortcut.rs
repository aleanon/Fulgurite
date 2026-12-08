//! **A clipboard shortcut routes on when it has nothing to do** — M45/T45.0
//! item 11, for R10-F13 (`docs/plan-text-correctness.md` §1.5).
//!
//! `clipboard_shortcut` returned `true` — which drops the event — for Ctrl
//! or Cmd with `c`/`x` when there was nothing to copy, and for `v`
//! always, so an application never saw those keys, not even with nothing
//! focused. It accepted Ctrl or Meta on every OS, so Super+C copied on
//! Linux.
//!
//! The decision is `keys::clipboard_decision`, the function the window's
//! handler calls. Each row prints the decision beside the one wanted.

use fulgurite::{Key, Mods};
use fulgurite_winit::keys::{clipboard_decision, Clip, Os, Shortcut};

struct Row {
    name: &'static str,
    input: Shortcut,
    want: Option<Clip>,
}

fn s(mods: Mods, c: char, focused: bool, selection: bool, clipboard: bool, os: Os) -> Shortcut {
    Shortcut { mods, key: Some(Key::Char(c)), focused, selection, clipboard, os }
}

fn table() -> Vec<Row> {
    use Os::*;
    let (ctrl, meta) = (Mods::CTRL, Mods::META);
    vec![
        Row { name: "nothing focused, Ctrl+C", input: s(ctrl, 'c', false, false, true, Other), want: None },
        Row { name: "focused, no selection, Ctrl+C", input: s(ctrl, 'c', true, false, true, Other), want: None },
        Row { name: "a selection, Ctrl+C", input: s(ctrl, 'c', true, true, true, Other), want: Some(Clip::Copy) },
        Row { name: "a selection, Ctrl+X", input: s(ctrl, 'x', true, true, true, Other), want: Some(Clip::Cut) },
        Row { name: "Super+C on Linux", input: s(meta, 'c', true, true, true, Other), want: None },
        Row { name: "Cmd+C on macOS", input: s(meta, 'c', true, true, true, MacOs), want: Some(Clip::Copy) },
        Row { name: "Ctrl+C on macOS", input: s(ctrl, 'c', true, true, true, MacOs), want: None },
        Row { name: "Ctrl+V, empty clipboard", input: s(ctrl, 'v', true, false, false, Other), want: None },
        Row { name: "Ctrl+V, nothing focused", input: s(ctrl, 'v', false, false, true, Other), want: None },
        Row { name: "Ctrl+V, text on the clipboard", input: s(ctrl, 'v', true, false, true, Other), want: Some(Clip::Paste) },
        Row { name: "Ctrl+A", input: s(ctrl, 'a', true, true, true, Other), want: None },
        Row { name: "plain c", input: s(Mods::NONE, 'c', true, true, true, Other), want: None },
    ]
}

#[test]
fn the_shortcut_decision_routes_on_what_it_cannot_act_on() {
    let mut wrong = 0;
    for r in table() {
        let got = clipboard_decision(r.input);
        let ok = got == r.want;
        println!("{:<34} got {:<14} want {:<14} {}", r.name, format!("{got:?}"), format!("{:?}", r.want), if ok { "ok" } else { "WRONG" });
        wrong += !ok as usize;
    }
    println!("wrong {wrong} / {} (bound 0)", table().len());
    assert_eq!(wrong, 0, "{wrong} shortcut decisions differ from the table");
}

// ---- M80/T80.4: Ctrl+X on a `Selectable` is a copy ---------------------
//
// `docs/plan-text-fit.md` puts this gate in the widgets crate's
// `tests/selectable.rs`; it lives here because it drives
// `keys::clipboard_shortcut`, the function the window's handler calls,
// and only this crate can name it (the widgets crate cannot depend on the
// window). A drag selects a word through a `Local` session measuring with
// the pinned face, the decision for that state is `Cut`, and the Cut
// copies the word and deletes nothing.
//
// **And it reaches no binding** — M96/T96.6 (R-j-platform-1). The window
// faked a Cut's delete by posting a Backspace press (and never its
// release) whatever was focused. Read-only text does not take it, so the
// made-up Ctrl+Backspace went on to the program's `on_key` hook and its
// accelerators while Ctrl was held. This test used to post that
// Backspace by hand and assert it was *not handled*, which is the very
// condition that let it leak, and its program had neither a key hook nor
// a menu to hear it (AGENT.md's table of tests found proving nothing).
// Now the Cut posts its delete only to a node with a caret, as a press
// and its release; the program here has both a key hook and a
// Ctrl+Backspace accelerator, and neither may hear the Cut.

#[path = "../../fulgurite-shell/tests/fonts/pinned.rs"]
mod pinned;

mod selectable_cut {
    use fulgurite::display::Color;
    use fulgurite::event::{Event, Key, Mods, PointerButton};
    use fulgurite::menu::{MenuEntry, MenuMask, MenuSection};
    use fulgurite::style::{Patch, Rule, Selector};
    use fulgurite::{App as DeriveApp, StaticTree, TextMeasure, Widget};
    use fulgurite_shell::fonts::{FaceRef, FontSource};
    use fulgurite_shell::program::{application, KeyOutcome, Program};
    use fulgurite_shell::session::{Crashing, Local, Session};
    use fulgurite_shell::text::{FontMetrics, FontStack};
    use fulgurite_widgets::{Selectable, TextInput};
    use fulgurite_winit::keys::{clipboard_decision, clipboard_shortcut, Clip, ClipText, Os, Shortcut};

    use super::pinned;

    const TEXT: &str = "copy this word";
    const FIELD: &str = "cut this word";
    /// The accelerator a Cut's made-up Backspace pressed: an application's
    /// "delete word" or "delete item".
    const DELETE_WORD: u32 = 7;
    const EDIT: [MenuEntry; 1] = [MenuEntry::new("Delete word", DELETE_WORD).accel(Key::Backspace, Mods::CTRL)];
    const SECTIONS: [MenuSection; 1] = [MenuSection { title: "Edit", entries: &EDIT }];

    #[derive(StaticTree, Default)]
    #[widget(column, spacing = 8.0)]
    struct Ui {
        #[widget_id("sel")]
        sel: Selectable<String>,
        #[widget_id("field")]
        field: TextInput<String>,
    }

    /// What the application's hooks heard.
    #[derive(Default)]
    struct Heard {
        keys: Vec<(Key, Mods)>,
        menu: Vec<u32>,
    }

    #[derive(DeriveApp, Default)]
    struct Page {
        #[tree]
        ui: Ui,
        #[state]
        heard: Heard,
    }

    fn on_key(h: &mut Heard, key: Key, mods: Mods) -> KeyOutcome {
        h.keys.push((key, mods));
        KeyOutcome::Ignored
    }

    fn on_menu(h: &mut Heard, id: u32) -> KeyOutcome {
        h.menu.push(id);
        KeyOutcome::Handled
    }

    fn boot() -> Page {
        let mut a = Page::default();
        a.ui.sel.label.set(TEXT.to_owned());
        a.ui.field = TextInput::new(FIELD);
        a
    }

    fn program() -> Program<Page> {
        static SHEET: [Rule; 1] = [Rule::new(Selector::Id("sel"), Patch::new().color(Color(0, 0, 0, 255)))];
        application(boot)
            .size(400, 120)
            .style(&SHEET[..])
            .fonts(FontSource::listed(FaceRef::from_static(pinned::bytes()), None))
            .on_key(on_key)
            .menu(&SECTIONS, |_: &Heard| MenuMask::ALL)
            .on_menu(on_menu)
    }

    /// A clipboard that is not the desktop's.
    struct Fake(Option<String>);
    impl ClipText for Fake {
        fn read(&mut self) -> Option<String> {
            self.0.clone()
        }
        fn write(&mut self, text: &str) {
            self.0 = Some(text.to_owned());
        }
    }

    fn pump(s: &mut Local<Page, Crashing>) -> bool {
        s.frame(0.0, 400, 120)
    }

    /// Drag across `text[from..to]` of node `wid`, whose text is `text`.
    /// The caller asserts the selection it made: a frame answers whether it
    /// ran, not whether the drag was taken.
    fn drag(s: &mut Local<Page, Crashing>, m: &mut FontMetrics, wid: &str, text: &str, from: usize, to: usize) {
        let i = fulgurite::style::index_of_wid(<Ui as Widget>::SUB_TABLE, wid).expect("a part");
        let st = s.host.states[i];
        // The caret's pen at byte `n`, not the prefix's box: the box ceils
        // every advance and the pen does not (M99/T99.14), so over a few
        // words the box runs past the next character's midpoint.
        let x_at = |m: &mut FontMetrics, n: usize| {
            let mut c: Vec<fulgurite::cx::Cluster> = Vec::new();
            m.shape(text, 16.0, 400.0, f32::INFINITY, &mut c);
            st.pos.x + st.pad.0 + c.iter().find(|c| c.byte as usize == n).expect("a caret stop").x
        };
        let y = st.pos.y + st.size.h / 2.0;
        let (a, b) = (x_at(m, from), x_at(m, to));
        s.post(Event::PointerDown { x: a, y, button: PointerButton::Left, clicks: 1 });
        pump(s);
        s.post(Event::PointerMove { x: b, y });
        pump(s);
        s.post(Event::up(b, y));
        pump(s);
    }

    /// Ctrl+X as the window handles it: the modifier held, the clipboard
    /// shortcut, a frame, the modifier let go.
    fn ctrl_x(s: &mut Local<Page, Crashing>, clip: &mut Fake) -> bool {
        s.post(Event::Modifiers(Mods::CTRL));
        pump(s);
        let consumed = clipboard_shortcut(s, Some(Key::Char('x')), Mods::CTRL, Os::Other, clip);
        pump(s);
        s.post(Event::Modifiers(Mods::NONE));
        pump(s);
        consumed
    }

    #[test]
    fn ctrl_x_on_a_selectable_copies_and_deletes_nothing() {
        let mut s: Local<Page, Crashing> = Local::from_program(program(), Crashing);
        fulgurite_shell::fonts::lend(&mut s);
        pump(&mut s);
        let mut m = FontMetrics::new(FontStack::from_bytes(pinned::bytes(), None).expect("the pinned face parses"));
        drag(&mut s, &mut m, "sel", TEXT, "copy ".len(), "copy this".len());
        let word = s.copy();
        // The window's decision, from what the window reads: focus and the
        // session's copy.
        let decision = clipboard_decision(Shortcut {
            mods: Mods::CTRL,
            key: Some(Key::Char('x')),
            focused: s.has_focus(),
            selection: word.is_some(),
            clipboard: false,
            os: Os::Other,
        });
        println!("setup: focus {:?}, selection {word:?}, decision {decision:?}", s.focus());
        assert_eq!(word.as_deref(), Some("this"), "setup: the drag did not select the word");
        assert_eq!(decision, Some(Clip::Cut), "setup: the window would not treat Ctrl+X as a Cut here");

        let mut clip = Fake(None);
        let consumed = ctrl_x(&mut s, &mut clip);
        let text = s.host.app.ui.sel.as_str().to_owned();
        let still = s.copy();
        let (keys, menu) = (s.host.app.heard.keys.clone(), s.host.app.heard.menu.clone());
        println!(
            "Ctrl+X on the label: consumed {consumed} (want true); clipboard {:?} (want \"this\"); text {text:?} (want {TEXT:?}); \
             copy {still:?} (want \"this\"); on_key heard {keys:?} (want []); accelerators ran {menu:?} (want [])",
            clip.0
        );
        assert!(consumed, "Ctrl+X with a selection was not consumed as a Cut");
        assert_eq!(clip.0.as_deref(), Some("this"), "the Cut did not copy the word");
        assert_eq!(text, TEXT, "the Cut changed read-only text");
        assert_eq!(still.as_deref(), Some("this"), "the Cut dropped the selection");
        assert!(keys.is_empty(), "the Cut's delete reached the application's key hook: {keys:?}");
        assert!(menu.is_empty(), "the Cut's delete ran an accelerator: {menu:?}");
    }

    /// Accept: in a field the Cut deletes the selection, as one press and
    /// its release, and the next real Backspace is a press (nothing left
    /// held) that deletes one character. The hooks hear none of it.
    #[test]
    fn ctrl_x_in_a_field_deletes_the_selection_and_leaves_no_key_held() {
        let mut s: Local<Page, Crashing> = Local::from_program(program(), Crashing);
        fulgurite_shell::fonts::lend(&mut s);
        pump(&mut s);
        let mut m = FontMetrics::new(FontStack::from_bytes(pinned::bytes(), None).expect("the pinned face parses"));
        drag(&mut s, &mut m, "field", FIELD, "cut ".len(), "cut this".len());
        assert_eq!(s.copy().as_deref(), Some("this"), "setup: the drag did not select the word in the field");
        let mut clip = Fake(None);
        let consumed = ctrl_x(&mut s, &mut clip);
        let after_cut = s.host.app.ui.field.as_str().to_owned();
        s.post(Event::Key { key: Key::Backspace, down: true });
        s.post(Event::Key { key: Key::Backspace, down: false });
        pump(&mut s);
        let after_bs = s.host.app.ui.field.as_str().to_owned();
        let heard = (s.host.app.heard.keys.clone(), s.host.app.heard.menu.clone());
        println!(
            "Ctrl+X in the field: consumed {consumed}; clipboard {:?}; text {after_cut:?} (want \"cut  word\"); \
             a Backspace after it: {after_bs:?} (want \"cut word\"); hooks heard {heard:?} (want ([], []))",
            clip.0
        );
        assert!(consumed && clip.0.as_deref() == Some("this"), "the field's Cut did not copy");
        assert_eq!(after_cut, "cut  word", "the field's Cut did not delete the selection");
        assert_eq!(after_bs, "cut word", "the Backspace after a Cut did not delete one character (a key left held?)");
        assert!(heard.0.is_empty() && heard.1.is_empty(), "a field's Cut reached the application's hooks: {heard:?}");
    }
}

// ---- M90/T90.5 (X3): a paste nobody took routes Ctrl+V on --------------
//
// `docs/plan-desktop-integration.md`, "`Win`'s clipboard shortcuts come
// first, and today too often". The window decided on "any node focused",
// so Ctrl+V with a `Button` focused and text on the clipboard was a paste
// and was swallowed: an Edit menu's Paste accelerator never fired, and no
// agent input passes through the window to have seen it. Driven through
// `keys::clipboard_shortcut` and `keys::deliver_key` -- the two functions
// the window's handler calls, in its order -- into a real `Local` session
// built by `Program::host`, with a clipboard holding "x".

mod paste_precedence {
    use fulgurite::event::PointerButton;
    use fulgurite::menu::{MenuEntry, MenuMask, MenuSection};
    use fulgurite::prelude::*;
    use fulgurite::{Event, Key, Mods};
    use fulgurite_shell::program::{application, KeyOutcome, Program};
    use fulgurite_shell::session::{Crashing, Local};
    use fulgurite_widgets::prelude::*;
    use fulgurite_winit::keys::{clipboard_shortcut, deliver_key, ClipText, Os};
    use winit::keyboard::Key as WKey;

    /// The physical key, where it cannot matter: an ASCII or named logical
    /// key is never replaced by its physical one (M94/T94.9).
    const UNIDENTIFIED: winit::keyboard::PhysicalKey =
        winit::keyboard::PhysicalKey::Unidentified(winit::keyboard::NativeKeyCode::Unidentified);

    const PASTE: u32 = 30;
    const EDIT: [MenuEntry; 1] = [MenuEntry::new("Paste", PASTE).accel(Key::Char('v'), Mods::CTRL)];
    const SECTIONS: [MenuSection; 1] = [MenuSection { title: "Edit", entries: &EDIT }];

    #[derive(StaticTree, Default)]
    #[widget(column, spacing = 8.0)]
    struct Ui {
        #[widget_id("btn")]
        btn: Button<Ran>,
        #[widget_id("field")]
        field: TextInput<String>,
    }

    #[derive(Default)]
    struct Ran {
        ids: Vec<u32>,
    }

    #[derive(DeriveApp, Default)]
    struct App {
        #[tree]
        ui: Ui,
        #[state]
        ran: Ran,
    }

    fn on_menu(r: &mut Ran, id: u32) -> KeyOutcome {
        r.ids.push(id);
        KeyOutcome::Handled
    }

    fn boot() -> App {
        let mut a = App::default();
        a.ui.btn.label = "button";
        a
    }

    fn program() -> Program<App> {
        application(boot).size(400, 200).menu(&SECTIONS, |_: &Ran| MenuMask::ALL).on_menu(on_menu)
    }

    /// A clipboard that is not the desktop's, counting its reads: on X11
    /// a read is a synchronous selection round trip.
    struct Fake(Option<String>, u32);
    impl ClipText for Fake {
        fn read(&mut self) -> Option<String> {
            self.1 += 1;
            self.0.clone()
        }
        fn write(&mut self, text: &str) {
            self.0 = Some(text.to_owned());
        }
    }

    fn focus(s: &mut Local<App, Crashing>, wid: &str) {
        let i = fulgurite::style::index_of_wid(<Ui as Widget>::SUB_TABLE, wid).expect("a part");
        let st = s.host.states[i];
        let (x, y) = (st.pos.x + 6.0, st.pos.y + st.size.h / 2.0);
        s.host.post(Event::PointerDown { x, y, button: PointerButton::Left, clicks: 1 });
        s.host.post(Event::up(x, y));
        s.host.pump();
        assert_eq!(s.host.input.focus, Some(i as u32), "setup: #{wid} did not take focus");
    }

    /// Ctrl+V as the window handles it: the clipboard shortcut first, and
    /// the key on through `deliver_key` when that did not consume it.
    fn ctrl_v(s: &mut Local<App, Crashing>, clip: &mut Fake) -> bool {
        s.host.post(Event::Modifiers(Mods::CTRL));
        s.host.pump();
        let consumed = clipboard_shortcut(s, Some(Key::Char('v')), Mods::CTRL, Os::Other, clip);
        if !consumed {
            deliver_key(s, &WKey::Character("v".into()), UNIDENTIFIED, None, true, Mods::CTRL);
            deliver_key(s, &WKey::Character("v".into()), UNIDENTIFIED, None, false, Mods::CTRL);
        }
        s.host.post(Event::Modifiers(Mods::NONE));
        s.host.pump();
        consumed
    }

    #[test]
    fn ctrl_v_on_a_button_reaches_the_paste_accelerator_and_a_field_keeps_it() {
        let mut s: Local<App, Crashing> = Local::from_program(program(), Crashing);
        fulgurite_shell::fonts::lend(&mut s);
        s.host.pump();
        let mut clip = Fake(Some("x".into()), 0);

        // ANCHOR: x3_gate
        focus(&mut s, "btn");
        let consumed = ctrl_v(&mut s, &mut clip);
        let ids = s.host.app.ran.ids.clone();
        println!("Button focused, \"x\" on the clipboard: Ctrl+V consumed as a paste {consumed} (want false); on_menu {ids:?} (want [{PASTE}])");
        assert!(!consumed, "Ctrl+V on a Button was swallowed as a paste nothing took");
        assert_eq!(ids, vec![PASTE], "Ctrl+V on a Button did not run the Paste accelerator once");
        // ANCHOR_END: x3_gate

        // Accept: a focused field takes the paste, and the menu hears nothing.
        focus(&mut s, "field");
        let consumed = ctrl_v(&mut s, &mut clip);
        let (text, ids) = (s.host.app.ui.field.as_str().to_owned(), s.host.app.ran.ids.len());
        println!("TextInput focused: Ctrl+V consumed {consumed} (want true); text {text:?} (want \"x\"); on_menu {ids} (want 1, unchanged)");
        assert!(consumed, "a field's paste was not consumed");
        assert_eq!(text, "x", "the field did not take the paste");
        assert_eq!(ids, 1, "a field's paste also ran the menu");
    }

    /// **A plain "v" never reads the clipboard** — M91/T91.15, R-winit-4
    /// (`docs/results-review-26ff183.md`). `clipboard_shortcut` fetched by
    /// key first and checked the modifiers afterwards, so every "v" typed
    /// into a field was a synchronous selection round trip on X11, and a
    /// busy or hung clipboard owner stalled typing. Shown by the read
    /// count, not timed. The test above only ever held Ctrl.
    #[test]
    fn a_plain_v_or_an_unfocused_ctrl_v_does_not_read_the_clipboard() {
        let mut s: Local<App, Crashing> = Local::from_program(program(), Crashing);
        fulgurite_shell::fonts::lend(&mut s);
        s.host.pump();
        let mut clip = Fake(Some("x".into()), 0);
        focus(&mut s, "field");
        for _ in 0..3 {
            let consumed = clipboard_shortcut(&mut s, Some(Key::Char('v')), Mods::NONE, Os::Other, &mut clip);
            assert!(!consumed, "a plain v was consumed as a shortcut");
        }
        let plain = clip.1;
        s.host.input.focus = None;
        clipboard_shortcut(&mut s, Some(Key::Char('v')), Mods::CTRL, Os::Other, &mut clip);
        let unfocused = clip.1 - plain;
        println!("clipboard reads: 3 plain v into a focused field {plain} (want 0); Ctrl+V with nothing focused {unfocused} (want 0)");
        assert_eq!(plain, 0, "a plain v read the clipboard");
        assert_eq!(unfocused, 0, "Ctrl+V with nothing focused read the clipboard");
        // Accept: Ctrl+V into the focused field reads it, once.
        focus(&mut s, "field");
        let consumed = ctrl_v(&mut s, &mut clip);
        let reads = clip.1 - plain - unfocused;
        println!("Ctrl+V into the field: consumed {consumed}, reads {reads} (want 1), text {:?}", s.host.app.ui.field.as_str());
        assert!(consumed && reads == 1, "Ctrl+V into a focused field did not read the clipboard once");
    }
}

// ---- M98/T98.4 (R-m-close-3): a Ctrl+C whose selection read panicked ---
//
// `Session::copy` runs the focused widget's `selection`, and was `caught`:
// a panic there answered nothing and raised no screen, so the application
// ran on past a widget that had panicked. It is guarded now, and
// `clipboard_shortcut` answers `true` when the read failed the session --
// the keystroke is spent on the screen, and the window's caller asks for
// the frame that draws it (an idle window draws nothing otherwise).

mod selection_panic {
    use fulgurite::cx::LayoutCx;
    use fulgurite::desc::{NodeDesc, NO_PARENT};
    use fulgurite::event::{EventCtx, Handlers, Key, Mods, NodeSel};
    use fulgurite::style::{Seed, Style};
    use fulgurite::{App as DeriveApp, Constraints, Event, NodeState, Painter, Size, StaticTree, Widget};
    use fulgurite::widget::Node;
    use fulgurite_shell::program::application;
    use fulgurite_shell::session::{Local, Recovering, Session};
    use fulgurite_winit::keys::{clipboard_shortcut, ClipText, Os};

    /// A focusable leaf whose `selection` panics.
    #[derive(Default)]
    struct Boom;

    impl Widget for Boom {
        const ARENA_NAMES: fulgurite::widget::ArenaNames = fulgurite::widget::ArenaNames::NONE;
        const NODE_COUNT: usize = 1;
        const DEPTH: usize = 1;
        const STACK: usize = ::fulgurite::desc::LEAF_STACK_BYTES;
        const IS_RIGID: bool = false;
        const SUB_TABLE: &'static [NodeDesc] = &[NodeDesc::new(0, NO_PARENT, 0, 0, NodeDesc::FOCUSABLE)];
        const KIND: &'static str = "boom";
        fn type_defaults() -> Style {
            Style::default()
        }
        const SEEDS: &'static [Seed] = &[Seed::new(
            Self::KIND,
            Self::type_defaults,
            fulgurite::style::Fields::of(&[fulgurite::style::Fields::VISIBLE, fulgurite::style::Fields::BACKGROUND]),
        )];
    }

    impl Node for Boom {
        fn layout(&mut self, _cx: &mut LayoutCx, limits: Constraints, style: &[Style], st: &mut [NodeState], i: usize) -> Size {
            fulgurite::ops::record_painted(st, i, limits, Size { w: 200.0, h: 40.0 }, &style[i])
        }
        fn paint(&self, st: &[NodeState], i: usize, out: &mut dyn Painter) {
            out.rect(fulgurite::ops::rect_of(&st[i]), st[i].bg);
        }
        fn selection(&self) -> Option<&str> {
            panic!("a widget's selection read");
        }
        fulgurite::leaf_common!(Boom, 0);
    }

    impl<S> Handlers<S> for Boom {
        fn handler(&self, _sel: NodeSel) -> Option<fn(&mut S, &EventCtx)> {
            None
        }
    }

    #[derive(StaticTree, Default)]
    #[widget(column, spacing = 0.0)]
    struct Ui {
        #[widget_id("boom")]
        boom: Boom,
    }

    #[derive(DeriveApp, Default)]
    struct Page {
        #[tree]
        ui: Ui,
    }

    struct NoClip;
    impl ClipText for NoClip {
        fn read(&mut self) -> Option<String> {
            None
        }
        fn write(&mut self, _text: &str) {}
    }

    #[test]
    fn a_copy_whose_selection_panicked_raises_the_screen_and_spends_the_key() {
        let mut s: Local<Page, Recovering> = Local::from_program(application(Page::default).size(300, 100), Recovering);
        s.frame(0.0, 300, 100);
        s.post(Event::down(20.0, 20.0));
        s.post(Event::up(20.0, 20.0));
        s.frame(0.0, 300, 100);
        assert!(s.has_focus() && !s.failed(), "setup: a click on the leaf did not focus it");
        let spent = clipboard_shortcut(&mut s, Some(Key::Char('c')), Mods::CTRL, Os::Other, &mut NoClip);
        println!("Ctrl+C over a panicking selection: failed {}, the key spent {spent} (want true, true)", s.failed());
        assert!(s.failed(), "the selection read's panic raised no screen");
        assert!(spent, "the key that raised the screen was routed on, so the window asked for no frame to draw it");
    }
}
