//! **The window on Android** — M92/T92.50 (R-g-mob-1).
//!
//! One program: a label counting taps, a button, and a text field. On
//! Android it is a `cdylib` an APK loads, entered through `android_main`;
//! on the desktop, `src/main.rs` runs the same [`program`].
//! `scripts/mobile_drive.sh` (`just mobile-drive`) packages it, boots an
//! emulator and drives it through the agent over a forwarded port.

use fulgurite::prelude::*;
use fulgurite_widgets::prelude::*;
use fulgurite_widgets::TextInput;
use fulgurite_winit::{application, Program};

/// The application.
#[derive(DeriveApp)]
pub struct Mobile {
    #[tree]
    ui: Ui,
    #[bind(ui.value, "tapped {} times")]
    count: i64,
}

/// The tree.
#[derive(StaticTree, Default)]
#[widget(column, spacing = 16.0)]
pub struct Ui {
    #[widget_id("value")]
    value: Label<String>,
    #[widget_id("tap")]
    tap: Button<Mobile>,
    #[widget_id("field")]
    field: TextInput,
}

/// The program, described once: the window and every headless frame
/// start from it.
pub fn program() -> Program<Mobile> {
    application(|| {
        let mut app = Mobile { ui: Ui::default(), count: 0 };
        app.ui.tap.label = "tap me";
        app.ui.tap.on_click = Some(|m: &mut Mobile, _: &EventCtx| m.count += 1);
        app
    })
    .title("fulgurite mobile")
    .size(360, 640)
    .agent("127.0.0.1:9230")
    .backend(BACKEND)
}

/// The software canvas unless built with `gpu`, which asks for the GPU
/// renderer on any adapter (M92/T92.55): an emulator's is a CPU one, which
/// `Prefer::Auto` refuses.
#[cfg(feature = "gpu")]
const BACKEND: fulgurite_winit::Prefer = fulgurite_winit::Prefer::Gpu;
#[cfg(not(feature = "gpu"))]
const BACKEND: fulgurite_winit::Prefer = fulgurite_winit::Prefer::Auto;

// ANCHOR: android_main
/// The entry an APK's NativeActivity calls, with the activity winit
/// needs to build its loop (M92/T92.50).
#[cfg(target_os = "android")]
#[no_mangle]
fn android_main(app: fulgurite_winit::android::AndroidApp) {
    use fulgurite_winit::Run;
    if let Err(e) = program().run_android(app) {
        eprintln!("mobile: {e}");
    }
}
// ANCHOR_END: android_main
