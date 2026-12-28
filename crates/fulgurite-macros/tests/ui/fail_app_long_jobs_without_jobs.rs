//! M104/T104.17 (#21): `long_jobs` marks jobs a host spawns from
//! `job_for`, so with no `jobs` table it would mark nothing.
use fulgurite::deferred::Descriptor;
use fulgurite::{App, StaticTree};
use fulgurite_widgets::ops::Label;

#[derive(StaticTree, Default)]
#[widget(column)]
struct Ui {
    a: Label,
}

fn hook(_: Descriptor) -> bool {
    true
}

#[derive(App, Default)]
#[app(long_jobs = hook)]
struct Copier {
    #[tree]
    ui: Ui,
}

fn main() {}
