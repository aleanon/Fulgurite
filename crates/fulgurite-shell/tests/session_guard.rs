//! **Every `Session` entry, against a session whose application code
//! panics** — M98/T98.4 (`docs/plan-review-fixes-f0cbf519.md`,
//! R-m-shell-1).
//!
//! M36's guard is per entry: each `Session` method that reaches
//! application or widget code catches a panic there and raises the panic
//! screen. The entries were a hand list, and `Session::cursor` was not on
//! it: a widget's `cursor_at` that panicked escaped the session and killed
//! a recovering window (R-m-shell-1). So the list is the compiler's here.
//! `support/session_entries.rs` holds every method of `Session` and
//! `FrameSource` as one token list; [`Forward`] implements both traits from
//! it, and since neither trait has a provided method, a method added to
//! either does not compile here until the list has it. [`class`] then
//! decides each name exhaustively:
//!
//! - **guarded** — the call reaches application code, and a panic there
//!   sets `failed()`;
//! - **caught** — it reaches application code, answers a fallback and
//!   records nothing, with the reason, held by [`caught_reasons_hold`];
//! - **unreached** — it runs no application code.
//!
//! **Each is asserted, not trusted.** Every entry runs on a fresh session
//! whose application and widget hooks all panic, once, when armed
//! ([`fire`]), and counts what they reached; the setup puts the session
//! where each hook is reachable (the hostile field focused and under the
//! pointer, a `@media` block that a resize and a scale change cross, a
//! widget-state rule, a tray, a lifecycle hook, a title function, a saver,
//! a carried job). A guarded entry must reach a hook, keep the panic and
//! fail; a caught one must reach a hook and not fail; an unreached one must
//! reach none. A panic that escapes fails every class by name.
//!
//! **The hooks are every `Node` method a widget writes**: `Hostile`
//! overrides each with `fire` and its provided body, and
//! `tools/source-index/tests/hostile_hooks.rs` holds its impl to the
//! trait's declaration (rule 13), so a method added to `Node` is named
//! there until it is here. The 25 it added found no entry that reached a
//! widget hook unguarded.

// A test target is its own crate root, so the library's Android allow of
// `missing_const_for_thread_local` does not reach it (R-g-close-62;
// the reason is at the library root's attribute, R-g-close-54).
#![cfg_attr(target_os = "android", allow(clippy::missing_const_for_thread_local))]

use std::cell::Cell;

use fulgurite::cx::LayoutCx;
use fulgurite::deferred::Descriptor;
use fulgurite::desc::{NodeDesc, NO_PARENT};
use fulgurite::event::{App, EventCtx, Handlers, NodeSel};
use fulgurite::prelude::*;
use fulgurite::spawn::JobFn;
use fulgurite::style::{Complex, Media, MediaQuery, Patch, Rule, Seed, Selector, Simple, StateSet, Style};
use fulgurite::{Color, Constraints, Event, NodeState, Painter};
use fulgurite_shell::program::{application, KeyOutcome, Lifecycle};
use fulgurite_shell::session::{FrameSource, Local, Offscreen, Recovering, Session};

include!("support/session_entries.rs");
session_entries!(session_entry_enum);

const W: u32 = 300;
const H: u32 = 200;

thread_local! {
    /// Whether the next hook reached panics, and which: `Some("")` any,
    /// `Some(site)` that one. It disarms as it fires.
    static ARMED: Cell<Option<&'static str>> = const { Cell::new(None) };
    /// Hooks reached since the count was last cleared.
    static HITS: Cell<u32> = const { Cell::new(0) };
    /// The first hook reached since then.
    static FIRST: Cell<&'static str> = const { Cell::new("") };
}

/// **A hook of the hostile application**: counted, and panicking once
/// when armed.
fn fire(site: &'static str) {
    HITS.with(|h| {
        if h.get() == 0 {
            FIRST.with(|f| f.set(site));
        }
        h.set(h.get() + 1)
    });
    let fires = ARMED.with(|a| match a.get() {
        Some(at) if at.is_empty() || at == site => {
            a.set(None);
            true
        }
        _ => false,
    });
    if fires {
        panic!("hostile {site} panicked on purpose (M98/T98.4)");
    }
}

/// A focusable leaf every `Node` hook of which a host reaches outside a
/// frame panics when armed.
#[derive(Default)]
struct Hostile;

impl Widget for Hostile {
    const ARENA_NAMES: fulgurite::widget::ArenaNames = fulgurite::widget::ArenaNames::NONE;
    const NODE_COUNT: usize = 1;
    const DEPTH: usize = 1;
    const STACK: usize = ::fulgurite::desc::LEAF_STACK_BYTES;
    const IS_RIGID: bool = false;
    const SUB_TABLE: &'static [NodeDesc] = &[NodeDesc::new(0, NO_PARENT, 0, 0, NodeDesc::FOCUSABLE)];
    const KIND: &'static str = "hostile";
    fn type_defaults() -> Style {
        Style::default()
    }
    const SEEDS: &'static [Seed] = &[Seed::new(
        Self::KIND,
        Self::type_defaults,
        fulgurite::style::Fields::of(&[fulgurite::style::Fields::VISIBLE, fulgurite::style::Fields::BACKGROUND]),
    )];
}

impl Node for Hostile {
    fn layout(&mut self, _cx: &mut LayoutCx, limits: Constraints, style: &[Style], st: &mut [NodeState], i: usize) -> Size {
        fire("layout");
        fulgurite::ops::record_painted(st, i, limits, Size { w: 200.0, h: 120.0 }, &style[i])
    }
    fn paint(&self, st: &[NodeState], i: usize, out: &mut dyn Painter) {
        fire("paint");
        out.rect(fulgurite::ops::rect_of(&st[i]), st[i].bg);
    }
    fn selection(&self) -> Option<&str> {
        fire("selection");
        Some("hostile")
    }
    fn style_state(&self) -> StateSet {
        fire("style_state");
        StateSet::NONE
    }
    fn cursor_at(&self, _local: fulgurite::desc::Point) -> Option<fulgurite::style::Cursor> {
        fire("cursor_at");
        None
    }
    fn takes_press(&self, _local: fulgurite::desc::Point) -> bool {
        fire("takes_press");
        false
    }
    fn inner_cursor(&self, _inner: fulgurite::hit::Inner) -> Option<fulgurite::style::Cursor> {
        fire("inner_cursor");
        None
    }
    fn compose(&mut self, _c: fulgurite::event::Composition<'_>) -> bool {
        fire("compose");
        true
    }
    fn paste(&mut self, text: &str) -> Option<usize> {
        fire("paste");
        Some(text.chars().count())
    }
    fn caret_rect(&self, st: &[NodeState], i: usize) -> Option<fulgurite::display::Rect> {
        fire("caret_rect");
        let s = st.get(i)?;
        Some([s.pos.x + 2.0, s.pos.y + 2.0, s.pos.x + 3.0, s.pos.y + 12.0])
    }
    fn observe(
        &self,
        _st: &[NodeState],
        _i: usize,
        _id: u64,
        _node: &mut fulgurite::observe::accesskit::Node,
        _extra: &mut Vec<(fulgurite::observe::accesskit::NodeId, fulgurite::observe::accesskit::Node)>,
    ) {
        fire("observe");
    }
    // Every other hook a widget author writes, each with its provided
    // body (M98/T98.4's index half, rule 13: `tools/source-index/tests/
    // hostile_hooks.rs` holds this impl to every `Node` method).
    fn on_event(&mut self, _ev: &Event, _cx: &EventCtx) -> bool {
        fire("on_event");
        false
    }
    fn dismiss(&mut self) -> bool {
        fire("dismiss");
        false
    }
    fn dismissal_consumes_press(&self) -> bool {
        fire("dismissal_consumes_press");
        true
    }
    fn dismissal_group(&self) -> u8 {
        fire("dismissal_group");
        0
    }
    fn owns_arrows(&self) -> bool {
        fire("owns_arrows");
        false
    }
    fn row_generation(&self) -> u64 {
        fire("row_generation");
        0
    }
    fn is_modal(&self) -> bool {
        fire("is_modal");
        false
    }
    fn active_row(&self) -> Option<fulgurite::hit::Inner> {
        fire("active_row");
        None
    }
    fn activation_redirect(&self, _i: usize) -> Option<(u32, u64, u32)> {
        fire("activation_redirect");
        None
    }
    fn take_action(&mut self) -> Option<(u32, fulgurite::event::Action)> {
        fire("take_action");
        None
    }
    fn take_menu(&mut self) -> Option<u32> {
        fire("take_menu");
        None
    }
    fn scroll_offset(&self) -> Option<f32> {
        fire("scroll_offset");
        None
    }
    fn dismissed_by_outside_press(&self) -> bool {
        fire("dismissed_by_outside_press");
        true
    }
    fn selects_on_focus(&self) -> bool {
        fire("selects_on_focus");
        false
    }
    fn reveal_rect(&self, st: &[NodeState], i: usize) -> Option<fulgurite::display::Rect> {
        fire("reveal_rect");
        st.get(i).map(fulgurite::ops::rect_of)
    }
    fn virtualizes(&self) -> bool {
        fire("virtualizes");
        false
    }
    fn overlaps_children(&self) -> bool {
        fire("overlaps_children");
        false
    }
    fn clips_children(&self) -> bool {
        fire("clips_children");
        false
    }
    fn floats_children(&self) -> bool {
        fire("floats_children");
        false
    }
    fn content_absent(&self) -> bool {
        fire("content_absent");
        false
    }
    fn in_flow(&self) -> bool {
        fire("in_flow");
        true
    }
    fn arena_count(&self) -> usize {
        fire("arena_count");
        0
    }
    fn arena_mut(&mut self, _a: usize) -> Option<fulgurite::arena::ArenaMut<'_>> {
        fire("arena_mut");
        None
    }
    fn arena_node(&self, _row: u64, _node: usize) -> Option<(&dyn Node, &[NodeState])> {
        fire("arena_node");
        None
    }
    fn arena_node_mut(&mut self, _row: u64, _node: usize) -> Option<&mut dyn Node> {
        fire("arena_node_mut");
        None
    }
    #[cfg(fulgurite_observe)]
    fn probe(&mut self, cx: &mut LayoutCx, limits: Constraints, style: &[Style], st: &mut [NodeState], i: usize) -> Size {
        fire("probe");
        self.layout(cx, limits, style, st, i)
    }
    #[cfg(fulgurite_observe)]
    fn stats(&self, _out: &mut fulgurite::desc::NodeStats) {
        fire("stats");
    }
    #[cfg(fulgurite_observe)]
    fn arena_rows(&self) -> Option<fulgurite::arena::Rows<'_>> {
        fire("arena_rows");
        None
    }
    #[cfg(fulgurite_observe)]
    fn arena_row_classes(&self, _row: u64) -> u8 {
        fire("arena_row_classes");
        0
    }
    #[cfg(fulgurite_observe)]
    fn arena_row_stats(&self, _row: u64, _f: &mut dyn FnMut(usize, usize, &fulgurite::desc::NodeStats)) -> bool {
        fire("arena_row_stats");
        false
    }
    fulgurite::leaf_common!(Hostile, 0);
}

impl<S> Handlers<S> for Hostile {
    fn handler(&self, _sel: NodeSel) -> Option<fn(&mut S, &EventCtx)> {
        None
    }
}

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct Ui {
    #[widget_id("hostile")]
    hostile: Hostile,
}

/// The application: every hook a session can reach outside its frame
/// fires.
#[derive(Default)]
struct Fx {
    ui: Ui,
    requests: fulgurite::request::Requests<4>,
}

fn job(_: Descriptor, _: &fulgurite::inbox::Sender<u8>) {}

impl App for Fx {
    type State = Self;
    fn state_mut(&mut self) -> &mut Self {
        self
    }
    type Tree = Ui;
    type Msg = u8;
    fn tree(&self) -> &Ui {
        &self.ui
    }
    fn tree_mut(&mut self) -> &mut Ui {
        &mut self.ui
    }
    fn apply(_: &mut Self, _: u8) -> bool {
        fire("apply");
        true
    }
    fn update(&mut self) -> bool {
        fire("update");
        false
    }
    fn tick(&mut self, _dt_ms: f32) -> bool {
        fire("tick");
        false
    }
    fn wake_in_ms(&self) -> Option<f32> {
        fire("wake_in_ms");
        None
    }
    fn images(&self) -> Option<&dyn fulgurite::ImageSource> {
        fire("images");
        None
    }
    fn requests(&mut self) -> Option<&mut fulgurite::request::AnyRequests> {
        fire("requests");
        Some(&mut self.requests)
    }
    fn answered(_tag: u64, _a: fulgurite::request::Answer<'_>) -> Option<u8> {
        fire("answered");
        None
    }
    fn job_for(_d: Descriptor) -> Option<JobFn<u8>> {
        fire("job_for");
        Some(job)
    }
}

/// A widget-state rule, so a cascade asks the hostile node's state.
const CHECKED: Selector = Selector::Complex(&Complex::new(&[Simple::Id("hostile"), Simple::State(StateSet::CHECKED)], &[]));
const SHEET: &[Rule] = &[Rule::new(CHECKED, Patch::new().background(Color(0, 90, 200, 255)))];
/// A block a resize to 200 px and a scale of 2 both cross: off at 300 px.
const MEDIA_RULES: &[Rule] = &[Rule::new(Selector::Id("hostile"), Patch::new().background(Color(200, 0, 0, 255)))];
const MEDIA: &[Media] = &[Media::new(&[MediaQuery::ALL.max_width(250.0)], MEDIA_RULES)];

fn title(_: &Fx) -> String {
    fire("title");
    String::from("hostile")
}

fn enabled(_: &Fx) -> fulgurite::menu::MenuMask {
    fire("tray enabled");
    fulgurite::menu::MenuMask::ALL
}

fn on_lifecycle(_: &mut Fx, _: Lifecycle) -> KeyOutcome {
    fire("on_lifecycle");
    KeyOutcome::Handled
}

fn saver(_: &fulgurite_shell::Host<Fx>) -> Vec<u8> {
    fire("save");
    vec![1]
}

const TRAY: fulgurite_shell::tray::TraySpec<Fx> = fulgurite_shell::tray::TraySpec {
    icon: (1, 1, &[0, 0, 0, 255]),
    tooltip: "hostile",
    menu: &[fulgurite::menu::MenuEntry::new("Open", 1)],
    enabled,
};

type S = Local<Fx, Recovering>;

/// **Every method of both traits, forwarded**, from the one list. Neither
/// trait has a provided method, so this does not compile with a method
/// missing or one too many: the list is the traits'.
struct Forward(S);

macro_rules! forward_method {
    ($n:ident [ref] ( $($a:ident : $t:ty),* ) -> $r:ty) => {
        fn $n(&self, $($a: $t),*) -> $r {
            self.0.$n($($a),*)
        }
    };
    ($n:ident [mut] ( $($a:ident : $t:ty),* ) -> $r:ty) => {
        fn $n(&mut self, $($a: $t),*) -> $r {
            self.0.$n($($a),*)
        }
    };
}

macro_rules! forwarding_impl {
    (
        frame_source { $( $f:ident [$fk:ident] ( $($fa:ident : $ft:ty),* ) -> $fr:ty ; )* }
        session { $( $s:ident [$sk:ident] ( $($sa:ident : $st:ty),* ) -> $sr:ty ; )* }
    ) => {
        impl FrameSource for Forward {
            $( forward_method!($f [$fk] ( $($fa : $ft),* ) -> $fr); )*
        }
        impl Session for Forward {
            $( forward_method!($s [$sk] ( $($sa : $st),* ) -> $sr); )*
        }
    };
}

session_entries!(forwarding_impl);

/// What an entry does with application code.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Class {
    /// Reaches it, and a panic there raises the screen.
    Guarded,
    /// Reaches it, answers a fallback and records nothing, for this reason.
    Caught(&'static str),
    /// Runs none.
    Unreached,
}

use Class::{Caught, Guarded, Unreached};

const IMAGES: &str = "a renderer's `&self` read beside the list it borrows: the application was asked inside the frame's guarded entry first, so a panic is recorded there (M84/T84.6)";
const TITLE: &str = "asked after every frame to compare with the title shown; the fallback is the title, and it says the title panicked (M92/T92.68)";
const SAVE: &str = "asked of the build being swapped out, whose session is dropped next: an empty save boots the new build fresh, and a screen raised there would never be drawn";
const AGENT: &str = "the agent's own code (selectors, `observe`): its panic is the request's -32603 reply, and the application's is re-raised (M39/T39.5)";
const A11Y: &str = "the accessibility surface's walk (`observe`), the agent's code as `agent`'s is: a panic answers no tree, and the platform keeps the last one";

/// **Each entry decided, exhaustively**: a method added to the list does
/// not compile here until it is.
fn class(e: SessionEntry) -> Class {
    use SessionEntry as E;
    match e {
        E::list | E::take_damage_for_age | E::timings => Unreached,
        E::images => Caught(IMAGES),
        E::post => Unreached,
        E::copy => Guarded,
        E::has_focus | E::focus => Unreached,
        E::paste | E::compose | E::caret_rect => Guarded,
        E::set_scale | E::resize => Guarded,
        E::scale | E::to_logical => Unreached,
        E::set_insets => Unreached,
        E::lifecycle | E::frame => Guarded,
        E::failed | E::retry => Unreached,
        E::title => Caught(TITLE),
        E::cursor => Guarded,
        E::next_deadline_ms => Guarded,
        E::poll_ms | E::poll | E::more_deferred | E::set_waker | E::page => Unreached,
        E::agent => {
            if cfg!(feature = "agent") {
                Caught(AGENT)
            } else {
                Unreached
            }
        }
        E::agent_frame_done => {
            if cfg!(feature = "agent") {
                Guarded
            } else {
                Unreached
            }
        }
        E::save => Caught(SAVE),
        E::take_restore_log | E::reissued | E::repaint_all | E::damage => Unreached,
        E::a11y_tree => {
            if cfg!(feature = "a11y") {
                Caught(A11Y)
            } else {
                Unreached
            }
        }
        // A row's Click runs its handler at once, and checks the row
        // against the tree first (M99/T99.7, R-n-shell-1): both inside the
        // guard. A main-table id is only queued.
        E::a11y_action => {
            if cfg!(feature = "a11y") {
                Guarded
            } else {
                Unreached
            }
        }
        E::shape | E::wants_quit | E::font_source | E::set_fonts | E::shaders => Unreached,
        E::take_requests | E::answer | E::menu_state | E::start_carried => Guarded,
        E::forget_held_keys => Unreached,
        E::tray_model => Unreached,
    }
}

struct Waker;
impl fulgurite::inbox::Waker for Waker {
    fn wake(&self) {}
}

/// **Call `e` once**, with arguments that reach what it can reach. Its
/// answer, as text, for the caught entries' fallbacks.
fn call(e: SessionEntry, s: &mut dyn Session, screen: &mut Offscreen) -> String {
    use SessionEntry as E;
    match e {
        E::list => format!("{}", s.list().len()),
        E::take_damage_for_age => format!("{:?}", s.take_damage_for_age(1)),
        E::timings => format!("{:?}", s.timings()),
        E::images => format!("{}", s.images().is_some()),
        E::post => {
            s.post(Event::Key { key: fulgurite::event::Key::Enter, down: true });
            String::new()
        }
        E::copy => format!("{:?}", s.copy()),
        E::has_focus => format!("{}", s.has_focus()),
        E::focus => format!("{:?}", s.focus()),
        E::paste => format!("{:?}", s.paste("x")),
        E::compose => format!("{}", s.compose(fulgurite::event::Composition::Commit("x"))),
        E::caret_rect => format!("{:?}", s.caret_rect()),
        E::set_scale => {
            s.set_scale(2.0);
            String::new()
        }
        E::scale => format!("{}", s.scale()),
        E::to_logical => format!("{:?}", s.to_logical(10.0, 10.0)),
        E::resize => {
            s.resize(200, H);
            String::new()
        }
        E::set_insets => {
            s.set_insets([0, 10, 0, 0]);
            String::new()
        }
        E::lifecycle => format!("{}", s.lifecycle(Lifecycle::Suspended)),
        E::frame => format!("{}", s.frame(16.0, W, H)),
        E::failed => format!("{}", s.failed()),
        E::retry => format!("{}", s.retry()),
        E::title => s.title().into_owned(),
        E::cursor => format!("{:?}", s.cursor()),
        E::next_deadline_ms => format!("{:?}", s.next_deadline_ms()),
        E::poll_ms => format!("{:?}", s.poll_ms()),
        E::poll => format!("{}", s.poll()),
        E::more_deferred => format!("{}", s.more_deferred()),
        E::set_waker => {
            s.set_waker(std::sync::Arc::new(Waker));
            String::new()
        }
        E::page => format!("{:?}", s.page()),
        E::agent => s.agent(r#"{"jsonrpc":"2.0","id":1,"method":"ui.getTree","params":{}}"#, screen),
        E::agent_frame_done => {
            s.agent_frame_done(fulgurite_shell::session::FrameTimes::default());
            String::new()
        }
        E::save => format!("{:?}", s.save()),
        E::take_restore_log => s.take_restore_log(),
        E::reissued => format!("{:?}", s.reissued()),
        E::repaint_all => {
            s.repaint_all();
            String::new()
        }
        E::damage => format!("{:?}", s.damage()),
        E::a11y_tree => format!("{}", s.a11y_tree().is_some()),
        // A row of the root's arena (`instance_id(1, 0, 0)`, written out:
        // the builds without `a11y` have no `observe`): the id that runs
        // application code; a main-table id is only queued.
        E::a11y_action => format!("{}", s.a11y_action(1 << 63 | 1 << 44, fulgurite::Action::Default)),
        E::shape => format!("{}", s.shape()),
        E::wants_quit => format!("{}", s.wants_quit()),
        E::font_source => String::new(),
        E::set_fonts => {
            s.set_fonts(None);
            String::new()
        }
        E::shaders => String::new(),
        E::take_requests => format!("{}", s.take_requests().len()),
        E::answer => {
            s.answer(7, fulgurite::request::Answer::Refused(fulgurite::request::Refusal::Unsupported));
            String::new()
        }
        E::tray_model => format!("{}", s.tray_model().is_some()),
        E::menu_state => format!("{:?}", s.menu_state()),
        E::start_carried => {
            s.start_carried();
            String::new()
        }
        E::forget_held_keys => {
            s.forget_held_keys();
            String::new()
        }
    }
}

fn index(wid: &str) -> usize {
    fulgurite::style::index_of_wid(<Ui as Widget>::SUB_TABLE, wid).expect(wid)
}

/// **A session where every hook is reachable**, every step asserted.
fn session() -> Forward {
    let program = application(Fx::default)
        .size(W, H)
        .title(title)
        .style(SHEET)
        .media(MEDIA)
        .tray(TRAY)
        .on_lifecycle(on_lifecycle);
    let mut s = Local::from_program(program, Recovering).with_saver(saver);
    s.frame(16.0, W, H);
    let st = s.host.states[index("hostile")];
    assert!(st.size.w > 0.0, "setup: the hostile node has no area");
    let (x, y) = (st.pos.x + st.size.w / 2.0, st.pos.y + st.size.h / 2.0);
    s.post(Event::PointerMove { x, y });
    s.post(Event::down(x, y));
    s.post(Event::up(x, y));
    s.post(Event::PointerMove { x: x + 1.0, y });
    s.frame(16.0, W, H);
    let i = index("hostile") as u32;
    assert_eq!(s.focus(), Some(i), "setup: the press did not focus the hostile node");
    assert_eq!(s.host.input.hovered, Some(i), "setup: the pointer is not over the hostile node");
    assert!(!s.failed(), "setup: the session failed unarmed");
    s.carry(vec![Descriptor::new(1, 0)]);
    Forward(s)
}

/// One entry, on a fresh session, armed: (reached, escaped, failed, answer,
/// first hook reached).
fn run(e: SessionEntry) -> (u32, bool, bool, String, &'static str) {
    run_armed(e, "")
}

/// [`run`], with only the hook `at` armed (`""`: any).
fn run_armed(e: SessionEntry, at: &'static str) -> (u32, bool, bool, String, &'static str) {
    let mut f = session();
    let mut screen = Offscreen::new(W, H, None);
    HITS.with(|h| h.set(0));
    FIRST.with(|x| x.set(""));
    ARMED.with(|a| a.set(Some(at)));
    let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| call(e, &mut f, &mut screen)));
    ARMED.with(|a| a.set(None));
    let hits = HITS.with(|h| h.get());
    let first = FIRST.with(|x| x.get());
    let failed = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| f.failed())).unwrap_or(false);
    match r {
        Ok(answer) => (hits, false, failed, answer, first),
        Err(_) => (hits, true, failed, String::new(), first),
    }
}

#[test]
fn every_entry_keeps_application_code_inside_its_class() {
    let mut bad = Vec::new();
    let (mut g, mut c, mut u) = (0, 0, 0);
    for &e in SessionEntry::ALL {
        let class = class(e);
        let (hits, escaped, failed, answer, first) = run(e);
        let verdict = match class {
            _ if escaped => Some(format!("the panic in `{first}` escaped the session")),
            Guarded if hits == 0 => Some("setup: reached no application code".to_string()),
            Guarded if !failed => Some(format!("reached `{first}` and raised no screen")),
            Caught(_) if hits == 0 => Some("setup: reached no application code".to_string()),
            Caught(_) if failed => Some(format!("reached `{first}` and raised the screen: it is guarded")),
            Unreached if hits > 0 => Some(format!("reached `{first}` ({hits} hooks)")),
            Unreached if failed => Some("failed with nothing reached".to_string()),
            _ => None,
        };
        match class {
            Guarded => g += 1,
            Caught(_) => c += 1,
            Unreached => u += 1,
        }
        println!(
            "{e:?}: {class:?}  reached {hits} (first `{first}`), escaped {escaped}, failed {failed}, answer {:?}{}",
            answer.chars().take(60).collect::<String>(),
            verdict.as_deref().map(|v| format!("  <- {v}")).unwrap_or_default()
        );
        if let Some(v) = verdict {
            bad.push(format!("{e:?} ({class:?}): {v}"));
        }
    }
    println!("entries {}: {g} guarded, {c} caught, {u} unreached", SessionEntry::ALL.len());
    assert!(bad.is_empty(), "{} entries outside their class:\n  {}", bad.len(), bad.join("\n  "));
}

/// **The caught entries' reasons, each held**: the fallback a caught
/// entry answers is the one its reason names, and the image store's
/// reason — that the frame asks it guarded first — is a frame that fails.
#[test]
fn caught_reasons_hold() {
    let (_, _, _, title, _) = run(SessionEntry::title);
    println!("title, armed: {title:?}");
    assert_eq!(title, "(the title panicked)", "the title's fallback does not say it panicked");
    let (_, _, _, save, _) = run(SessionEntry::save);
    println!("save, armed: {save:?}");
    assert_eq!(save, "[]", "an armed save did not answer the empty save that boots fresh");
    if cfg!(feature = "agent") {
        let (_, _, _, reply, _) = run(SessionEntry::agent);
        println!("agent, armed: {}", reply.chars().take(120).collect::<String>());
        assert!(reply.contains("-32603"), "the agent's own panic was not its reply: {reply}");
    }
    if cfg!(feature = "a11y") {
        // The title is asked first, and caught; the walk's own panic too.
        let (hits, escaped, failed, tree, _) = run_armed(SessionEntry::a11y_tree, "observe");
        println!("a11y_tree, `observe` armed: reached {hits}, escaped {escaped}, failed {failed}, a tree {tree}");
        assert!(hits > 1 && !escaped && !failed && tree == "false", "an armed walk did not answer no tree");
    }
    // `images` is asked inside the frame's guarded entry first: armed
    // there alone, a frame fails, naming it.
    let mut f = session();
    f.0.host.invalidate_all();
    ARMED.with(|a| a.set(Some("images")));
    f.frame(16.0, W, H);
    let left = ARMED.with(|a| a.replace(None));
    let at = f.0.host.failure().map(|r| r.message.clone()).unwrap_or_default();
    println!("a frame with `images` armed: failed {}, armed left {left:?}, {at:?}", f.failed());
    assert!(left.is_none(), "setup: the frame never asked `images`");
    assert!(f.failed() && at.contains("images"), "the frame's guarded entry did not hold `images`: {at:?}");
}

/// **A size and a scale given while the screen is up are the host's after
/// the retry** — M98/T98.4. `Host::guard` runs nothing while a failure is
/// kept, so a guarded resize under the screen would be dropped: the
/// screen drawn at a stale size, the application laid out at its old one
/// after R. The size and scale are applied outside the guard; the media
/// queries they move are asked on the first frame after the retry.
#[test]
fn a_resize_under_the_screen_survives_the_retry() {
    let mut f = session();
    ARMED.with(|a| a.set(Some("")));
    f.0.host.invalidate_all();
    f.frame(16.0, W, H);
    ARMED.with(|a| a.set(None));
    assert!(f.failed(), "setup: the armed frame did not fail");
    f.resize(200, 150);
    f.set_scale(2.0);
    let v = f.0.host.viewport();
    println!("under the screen: scale {}, viewport {} x {}", f.scale(), v.width, v.height);
    assert!(f.failed(), "setup: the screen went down");
    assert!(f.retry(), "setup: no retry");
    f.frame(16.0, 200, 150);
    let v = f.0.host.viewport();
    let blocks = f.0.host.stylesheet().len();
    println!("after the retry: scale {}, viewport {} x {} at {}, sheet in force {blocks} rules", f.scale(), v.width, v.height, v.scale);
    assert!(!f.failed(), "the retried frame failed");
    assert_eq!(f.scale(), 2.0, "the scale given under the screen was lost");
    assert_eq!((v.width, v.height, v.scale), (100.0, 75.0, 2.0), "the size given under the screen was lost");
    assert_eq!(blocks, SHEET.len() + MEDIA_RULES.len(), "the media block the new size crosses was not composed after the retry");
}
