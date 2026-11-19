//! M92/T92.99 (R-g-close-21): `now` answers a descriptor with the
//! application's message, so it needs the message type named, as `jobs`
//! does (`fail_app_jobs_without_msg.rs`).
use fulgurite::deferred::Descriptor;
use fulgurite::{App, StaticTree};
use fulgurite_widgets::ops::Label;

#[derive(StaticTree, Default)]
#[widget(column)]
struct Ui {
    a: Label,
}

fn now(_: Descriptor) -> Option<()> {
    None
}

#[derive(App, Default)]
#[app(now = now)]
struct Clock {
    #[tree]
    ui: Ui,
}

fn main() {}
