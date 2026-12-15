//! `showcase` — every built-in widget, one at a time. The application is
//! the library (`lib.rs`), so that a window built `--features hot` can
//! rebuild it as one and swap to it (M102/T102.16); this is its command
//! line and window, unchanged.
fn main() {
    showcase::main()
}
