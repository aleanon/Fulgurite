//! M97/T97.22 (R-k-agent-reload-macros-2): a empty struct-level `#[reload()]`
//! names nothing and is refused; it compiled, ignored, before T97.22.
use fulgurite::Reloadable;

#[derive(Reloadable, Default)]
#[reload()]
struct Panel {
    #[reload(keep)]
    count: i64,
}

fn main() {}
