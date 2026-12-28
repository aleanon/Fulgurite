//! **M104/T104.7 (#11): `#[derive(App)]` forwards `clip_for`, `answered`
//! and `failed`.**
//!
//! A derived application could queue a `Request::ClipboardWrite` through
//! `#[app(requests = ..)]`, but the derive had no key for `App::clip_for`,
//! so every write was answered `Refused(Empty)` and the window was never
//! asked; nor for `App::answered` (an answer was only counted in
//! `Host::unmodelled_answers`) or `App::failed` (a failed job only in
//! `Host::unmodelled_failures`). The only way out was a hand-written
//! `impl App`. This file derives one with all three and drives each
//! through the host, as `requests.rs` and `failure.rs` do for the
//! hand-written impls.
//!
//! | claim | bound |
//! |---|---|
//! | a clipboard write reaches the window with the derived `clip_for`'s text | `Payload::Text("hello")`, no refusal |
//! | an answer becomes the derived `answered`'s message, applied inside the call | `written` = 1, `unmodelled_answers` = 0 |
//! | a panicking job becomes the derived `failed`'s message | `failures` = 1, `unmodelled_failures` = 0 |

use fulgurite::deferred::{AnyOutbox, Descriptor, Outbox};
use fulgurite::prelude::*;
use fulgurite::request::{Answer, AnyRequests, Clip, ClipKind, Refusal, Request, Requests};
use fulgurite::spawn::{Failure, Immediate, JobFn};
use fulgurite::App;
use fulgurite_shell::request::{Outgoing, Payload};
use fulgurite_shell::Host;
use fulgurite_widgets::prelude::*;

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct Ui {
    shown: Label<String>,
}

#[derive(Debug)]
enum Msg {
    Written,
    Refused(Refusal),
    Failed(Failure),
}

#[derive(Default)]
struct State {
    requests: Requests<4>,
    outbox: Outbox<4>,
    clip: Option<String>,
    written: u32,
    refusals: Vec<Refusal>,
    failures: Vec<Failure>,
}

#[derive(App, Default)]
#[app(requests = requests, clip_for = clip_for, msg = Msg, apply = apply, answered = answered)]
#[app(outbox = outbox, jobs = job_for, failed = failed, long_jobs = long_job)]
struct Copier {
    #[tree]
    ui: Ui,
    #[state]
    state: State,
}

fn requests(c: &mut Copier) -> Option<&mut AnyRequests> {
    Some(&mut c.state.requests)
}

fn outbox(c: &mut Copier) -> Option<&mut AnyOutbox> {
    Some(&mut c.state.outbox)
}

fn clip_for(c: &mut Copier, tag: u64) -> Option<Clip<'_>> {
    (tag == 5).then_some(())?;
    c.state.clip.as_deref().map(Clip::Text)
}

fn answered(tag: u64, a: Answer<'_>) -> Option<Msg> {
    match (tag, a) {
        (5, Answer::Written) => Some(Msg::Written),
        (5, Answer::Refused(r)) => Some(Msg::Refused(r)),
        _ => None,
    }
}

fn failed(_d: Descriptor, why: Failure) -> Option<Msg> {
    Some(Msg::Failed(why))
}

fn boom(_d: Descriptor, _tx: &fulgurite::inbox::Sender<Msg>) {
    panic!("the job body panicked on purpose (M104/T104.7)");
}

/// M104/T104.17 (#21): kind 2 is long, kind 1 is not.
fn long_job(d: Descriptor) -> bool {
    d.kind == 2
}

fn job_for(d: Descriptor) -> Option<JobFn<Msg>> {
    (d.kind == 1).then_some(boom as JobFn<Msg>)
}

fn apply(s: &mut State, m: Msg) -> bool {
    match m {
        Msg::Written => s.written += 1,
        Msg::Refused(r) => s.refusals.push(r),
        Msg::Failed(f) => s.failures.push(f),
    }
    true
}

fn host() -> Host<Copier> {
    let mut h: Host<Copier> = Host::new(Copier::default(), 200, 40);
    h.pump();
    h
}

#[test]
fn a_derived_clip_for_reaches_the_window() {
    let mut h = host();
    h.app.state.clip = Some("hello".into());
    assert!(h.app.state.requests.push(Request::ClipboardWrite { tag: 5, kind: ClipKind::Clipboard }), "setup: the push was refused");
    let got = h.take_requests();
    println!(
        "derived clip_for: taken {got:?} (want one write carrying \"hello\"); refusals {:?} (want [])",
        h.app.state.refusals
    );
    assert_eq!(
        got,
        vec![Outgoing {
            request: Request::ClipboardWrite { tag: 5, kind: ClipKind::Clipboard },
            payload: Payload::Text("hello".into()),
        }],
        "a derived app's clipboard write was not handed to the window: the derive did not forward `clip_for`"
    );
    assert!(h.app.state.refusals.is_empty(), "the write was refused: {:?}", h.app.state.refusals);
}

#[test]
fn a_derived_answered_turns_the_answer_into_a_message() {
    let mut h = host();
    h.answer(5, Answer::Written);
    println!(
        "derived answered: written {} (want 1), unmodelled_answers {} (want 0)",
        h.app.state.written,
        h.unmodelled_answers()
    );
    assert_eq!(h.app.state.written, 1, "the answer was not applied: the derive did not forward `answered`");
    assert_eq!(h.unmodelled_answers(), 0, "a modelled answer was counted as unmodelled");
}

#[test]
fn a_derived_failed_turns_a_panicking_job_into_a_message() {
    let mut h = host();
    h.set_spawner(Box::new(Immediate));
    let prev = std::panic::take_hook();
    std::panic::set_hook(Box::new(|_| {}));
    assert!(h.app.state.outbox.push(Descriptor { kind: 1, step: 0, payload: 0 }), "setup: the push was refused");
    h.pump();
    h.pump();
    std::panic::set_hook(prev);
    println!(
        "derived failed: failures {:?} (want [Panicked]), unmodelled_failures {} (want 0)",
        h.app.state.failures,
        h.unmodelled_failures()
    );
    assert_eq!(
        h.app.state.failures,
        vec![Failure::Panicked],
        "the panicking job's failure was not applied: the derive did not forward `failed`"
    );
    assert_eq!(h.unmodelled_failures(), 0, "a modelled failure was counted as unmodelled");
}

/// M104/T104.17 (#21): `long_jobs` reaches `App::long_job`, which the
/// host reads at both spawn sites (`tests/long_job.rs` holds those).
#[test]
fn a_derived_long_jobs_reaches_the_trait() {
    let (long, short) = (
        <Copier as fulgurite::event::App>::long_job(Descriptor::new(2, 0)),
        <Copier as fulgurite::event::App>::long_job(Descriptor::new(1, 0)),
    );
    println!("derived long_jobs: kind 2 long {long} (want true), kind 1 long {short} (want false)");
    assert!(long, "the derive did not forward `long_jobs`: kind 2 answered short");
    assert!(!short, "kind 1 answered long");
}
