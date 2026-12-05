//! M97/T97.22 (R-k-agent-reload-macros-2): a struct-level `#[reload]`
//! takes `crate = path` and nothing else. `#[reload(keep)]` on a struct
//! reads as "keep the whole struct", and compiled and did nothing.
use fulgurite::Reloadable;

#[derive(Reloadable, Default)]
#[reload(keep)]
struct Panel {
    #[reload(keep)]
    count: i64,
}

fn main() {}
