//! M97/T97.22's attribute matrix: an empty field-level `#[reload()]`
//! names no mode and is refused, not read as an untagged field.
use fulgurite::Reloadable;

#[derive(Reloadable, Default)]
struct Panel {
    #[reload()]
    #[reload(keep)]
    count: i64,
}

fn main() {}
