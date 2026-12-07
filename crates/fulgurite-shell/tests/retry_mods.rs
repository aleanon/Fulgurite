//! **`app.retry` hands the host the modifiers held now, as R does** —
//! M95/T95.5 (R-i-close-6).
//!
//! While M36's screen is up, a window keeps its modifiers current
//! (M91/T91.37) and posts each change to the session, which refuses
//! every post while failed. R's retry, in the window's event handler,
//! re-posts the window's modifiers after `Session::retry`; `app.retry`
//! goes through the agent to `Host::retry` and re-posted nothing, so a
//! modifier released (or pressed) under the screen stayed stale in the
//! host after an agent's retry: Ctrl held when the panic came and
//! released under the screen still read as held, and the next plain key
//! was a shortcut.
//!
//! The session here is driven as a window drives one: a `Modifiers`
//! event posted through `Session::post` (as `window_event_unfailed`
//! posts the translated `ModifiersChanged`), the panic raised by a pump,
//! the release posted while failed, and the retry asked over the agent.
//! The host's modifiers are read from `Host::input`.
#![cfg(panic = "unwind")]

use std::cell::Cell;

use fulgurite::cx::LayoutCx;
use fulgurite::desc::{NodeDesc, NO_PARENT};
use fulgurite::event::{App, EventCtx, Handlers, Mods, NodeSel};
use fulgurite::prelude::*;
use fulgurite::style::{Seed, Style};
use fulgurite::{Color, Constraints, Event, NodeState, Painter};
use fulgurite_shell::session::{FrameSource, Local, Recovering, Screen, Session};
use fulgurite_shell::Host;
use serde_json::Value;

#[derive(Default)]
struct Bomb {
    armed: Cell<bool>,
}

impl Widget for Bomb {
    const ARENA_NAMES: fulgurite::widget::ArenaNames = fulgurite::widget::ArenaNames::NONE;
    const NODE_COUNT: usize = 1;
    const DEPTH: usize = 1;
    const STACK: usize = ::fulgurite::desc::LEAF_STACK_BYTES;
    const IS_RIGID: bool = false;
    const SUB_TABLE: &'static [NodeDesc] = &[NodeDesc::new(0, NO_PARENT, 0, 0, 0)];
    const KIND: &'static str = "bomb";
    fn type_defaults() -> Style {
        Style::default()
    }
    const SEEDS: &'static [Seed] = &[Seed::new(
        Self::KIND,
        Self::type_defaults,
        fulgurite::style::Fields::of(&[fulgurite::style::Fields::VISIBLE]),
    )];
}

impl Node for Bomb {
    fn layout(&mut self, _cx: &mut LayoutCx, limits: Constraints, style: &[Style], st: &mut [NodeState], i: usize) -> Size {
        if self.armed.get() {
            panic!("the application's layout panicked on purpose (M95/T95.5)");
        }
        fulgurite::ops::record_painted(st, i, limits, Size { w: 40.0, h: 40.0 }, &style[i])
    }
    fn paint(&self, st: &[NodeState], i: usize, out: &mut dyn Painter) {
        out.rect(fulgurite::ops::rect_of(&st[i]), st[i].bg);
    }
    fulgurite::leaf_common!(Bomb, 0);
}

impl<S> Handlers<S> for Bomb {
    fn handler(&self, _sel: NodeSel) -> Option<fn(&mut S, &EventCtx)> {
        None
    }
}

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct Ui {
    #[widget_id("bomb")]
    bomb: Bomb,
}

#[derive(Default)]
struct Fx {
    ui: Ui,
}

impl App for Fx {
    type State = Self;
    fn state_mut(&mut self) -> &mut Self {
        self
    }
    type Tree = Ui;
    type Msg = ();
    fn tree(&self) -> &Ui {
        &self.ui
    }
    fn tree_mut(&mut self) -> &mut Ui {
        &mut self.ui
    }
    fn apply(_: &mut Self, _: ()) -> bool {
        false
    }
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

fn ask(s: &mut Local<Fx, Recovering>, method: &str) -> Value {
    let req = format!(r#"{{"jsonrpc":"2.0","id":1,"method":"{method}","params":{{}}}}"#);
    serde_json::from_str(&s.agent(&req, &mut Blind)).expect("the reply is JSON")
}

/// Ctrl held when the panic comes; `under` posted while the screen is
/// up; then retried by `retry`. The host's modifiers after.
fn mods_after(under: Mods, retry: impl FnOnce(&mut Local<Fx, Recovering>)) -> Mods {
    let mut host: Host<Fx, _, _> = Host::new(Fx::default(), 200, 200);
    host.pump();
    let mut s = Local::from_host(host, "retry-mods", Color(255, 255, 255, 255), Recovering);
    s.post(Event::Modifiers(Mods::CTRL));
    s.frame(16.0, 200, 200);
    assert_eq!(s.host.input.mods, Mods::CTRL, "setup: the host did not take Ctrl");
    s.host.app.ui.bomb.armed.set(true);
    s.host.invalidate_all();
    s.frame(16.0, 200, 200);
    assert!(s.failed(), "setup: the armed layout did not raise the screen");
    // The window's `ModifiersChanged` under the screen: passed through
    // to `window_event_unfailed`, which posts it.
    s.post(Event::Modifiers(under));
    s.host.app.ui.bomb.armed.set(false);
    retry(&mut s);
    assert!(!s.failed(), "setup: the retry did not clear the screen");
    s.frame(16.0, 200, 200);
    s.host.input.mods
}

#[test]
fn app_retry_carries_the_modifiers_changed_under_the_screen() {
    let by_agent = mods_after(Mods::NONE, |s| {
        let r = ask(s, "app.retry");
        assert_eq!(r["result"]["retried"], true, "setup: app.retry refused: {r}");
    });
    // R's arm in the window: `Session::retry`, then the window's
    // modifiers re-posted (M91/T91.37).
    let by_r = mods_after(Mods::NONE, |s| {
        assert!(s.retry());
        s.post(Event::Modifiers(Mods::NONE));
    });
    println!("Ctrl held at the panic, released under the screen: host mods after app.retry {by_agent:?}, after R {by_r:?} (wanted {:?})", Mods::NONE);
    assert_eq!(by_r, Mods::NONE, "setup: R's path does not carry the release");
    assert_eq!(by_agent, Mods::NONE, "app.retry left the host with stale modifiers");
}

/// The other direction: with nothing changed under the screen, the
/// modifiers the host held before the panic are kept by either retry.
#[test]
fn app_retry_keeps_the_modifiers_nothing_changed() {
    let mut host: Host<Fx, _, _> = Host::new(Fx::default(), 200, 200);
    host.pump();
    let mut s = Local::from_host(host, "retry-mods", Color(255, 255, 255, 255), Recovering);
    s.post(Event::Modifiers(Mods::SHIFT));
    s.frame(16.0, 200, 200);
    s.host.app.ui.bomb.armed.set(true);
    s.host.invalidate_all();
    s.frame(16.0, 200, 200);
    assert!(s.failed(), "setup: the armed layout did not raise the screen");
    s.host.app.ui.bomb.armed.set(false);
    let r = ask(&mut s, "app.retry");
    assert_eq!(r["result"]["retried"], true, "{r}");
    s.frame(16.0, 200, 200);
    assert_eq!(s.host.input.mods, Mods::SHIFT, "app.retry dropped the modifiers held before the panic");
}
