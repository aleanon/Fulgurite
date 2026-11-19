//! M92/T92.99 (R-g-close-21): an application with a timer derives.
//!
//! `timers` and `outbox` hand the host the application's own tables with
//! their lengths erased, and `now` answers a fired descriptor in the
//! frame that found it due. Before these keys such an application was a
//! hand-written `impl App` (`fixtures/embedded`'s `Clock`,
//! `fixtures/hot-window`'s panel).
use fulgurite::deferred::{AnyOutbox, AnyTimers, Descriptor, Outbox, Timers};
use fulgurite::{App, StaticTree};
use fulgurite_widgets::ops::Label;

#[derive(StaticTree, Default)]
#[widget(column)]
struct Ui {
    readout: Label<String>,
}

const KIND_TICK: u64 = 1;

enum Msg {
    Tick,
}

fn apply(c: &mut Clock, m: Msg) -> bool {
    match m {
        Msg::Tick => c.ticks += 1,
    }
    true
}
fn timers(c: &mut Clock) -> Option<&mut AnyTimers> {
    Some(&mut c.timers)
}
fn outbox(c: &mut Clock) -> Option<&mut AnyOutbox> {
    Some(&mut c.outbox)
}
fn now(d: Descriptor) -> Option<Msg> {
    (d.kind == KIND_TICK).then_some(Msg::Tick)
}

#[derive(App, Default)]
#[app(msg = Msg, apply = apply)]
#[app(timers = timers, outbox = outbox, now = now)]
struct Clock {
    #[tree]
    ui: Ui,
    #[bind(ui.readout, "{}")]
    ticks: u32,
    timers: Timers<1>,
    outbox: Outbox<4>,
}

fn main() {
    let mut c = Clock::default();
    c.timers.every(KIND_TICK, 1, 120.0);

    // The hooks answer with the application's own tables.
    assert!(c.timers().is_some(), "`timers` did not reach the application's table");
    assert!(c.outbox().is_some(), "`outbox` did not reach the application's queue");
    assert!(matches!(<Clock as fulgurite::event::App>::now(Descriptor::new(KIND_TICK, 1)), Some(Msg::Tick)));
    assert!(<Clock as fulgurite::event::App>::now(Descriptor::new(99, 1)).is_none());

    // The two frame steps a host runs, over 3,000 ms in 10 ms frames: a
    // 120 ms timer is applied 25 times.
    let mut fired = 0u32;
    for _ in 0..300 {
        fulgurite::deferred::fire(&mut c, 10.0);
        fulgurite::deferred::drain(&mut c, |_: &mut Clock, _| {});
        fired = c.ticks;
    }
    println!("ticks {fired} (want 25)");
    assert_eq!(fired, 25);
    c.update();
    assert_eq!(c.ui.readout.as_str(), "25");
}
