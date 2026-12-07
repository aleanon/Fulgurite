//! M98/T98.22 (R-m-agent-reload-macros-1): `App` derives a struct, so an
//! enum is refused whole, wherever its attributes sit: this is the
//! attribute matrix's case for `#[app]`, `#[tree]`, `#[state]` and
//! `#[bind]` on a variant and on a variant's field.
use fulgurite::App;

#[derive(App)]
enum Counter {
    #[app(after_update = f)]
    #[tree]
    #[state]
    #[bind(x)]
    A(#[app(after_update = f)] #[tree] #[state] #[bind(x)] i64),
}

fn main() {}
