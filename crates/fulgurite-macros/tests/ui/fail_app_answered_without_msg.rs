//! M104/T104.7 (#11): `answered` answers with the application's message, so
//! it needs the message type named, as `jobs` and `now` do
//! (`fail_app_now_without_msg.rs`).
use fulgurite::request::Answer;
use fulgurite::{App, StaticTree};
use fulgurite_widgets::ops::Label;

#[derive(StaticTree, Default)]
#[widget(column)]
struct Ui {
    a: Label,
}

fn hook(_: u64, _: Answer<'_>) -> Option<()> {
    None
}

#[derive(App, Default)]
#[app(answered = hook)]
struct Copier {
    #[tree]
    ui: Ui,
}

fn main() {}
