//! The same program on the desktop: `cargo run -p mobile`.

use fulgurite_winit::Run;

fn main() -> Result<(), fulgurite_winit::RunError> {
    mobile::program().run()
}
