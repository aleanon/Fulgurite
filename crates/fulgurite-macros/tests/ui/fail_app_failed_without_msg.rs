//! M104/T104.7 (#11): `failed` answers with the application's message, so
//! it needs the message type named, as `jobs` and `now` do
//! (`fail_app_now_without_msg.rs`).
use fulgurite::deferred::Descriptor;
use fulgurite::spawn::Failure;
use fulgurite::{App, StaticTree};
use fulgurite_widgets::ops::Label;

#[derive(StaticTree, Default)]
#[widget(column)]
struct Ui {
    a: Label,
}

fn hook(_: Descriptor, _: Failure) -> Option<()> {
    None
}

#[derive(App, Default)]
#[app(failed = hook)]
struct Copier {
    #[tree]
    ui: Ui,
}

fn main() {}
