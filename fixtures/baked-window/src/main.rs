//! The window: `baked_window::program`. `FULGURITE_SHOT=f.ppm` writes one
//! headless frame of it and exits, which `tests/shot.rs` reads.
use fulgurite_winit::Run;

fn main() {
    if baked_window::program().run().is_err() {
        std::process::exit(1);
    }
}
