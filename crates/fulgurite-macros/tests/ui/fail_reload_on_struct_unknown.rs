//! M97/T97.22 (R-k-agent-reload-macros-2): an unknown key beside a mode
//! on a struct-level `#[reload]` is refused at the first argument that is
//! not `crate = path`; it compiled, ignored, before T97.22.
use fulgurite::Reloadable;

#[derive(Reloadable, Default)]
#[reload(utter_nonsense = 5, fresh)]
struct Panel {
    #[reload(keep)]
    count: i64,
}

fn main() {}
