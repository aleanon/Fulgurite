//! `tray` — a tray application (M90/T90.7). See the library's
//! documentation for what it does.
use fulgurite_winit::Run;

fn main() -> Result<(), fulgurite_winit::RunError> {
    #[cfg(feature = "everything")]
    return tray::program().invalidation::<fulgurite::Everything>().run();
    #[cfg(not(feature = "everything"))]
    tray::program().run()
}
