//! **The window on Android** — M92/T92.50 (R-g-mob-1).
//!
//! One program: a label counting taps, a button, and a text field. On
//! Android it is a `cdylib` an APK loads, entered through `android_main`;
//! on the desktop, `src/main.rs` runs the same [`program`].
//!
//! **It does not start on Android yet**: the window crate builds its event
//! loop without the `AndroidApp` winit requires there, and no entry point
//! takes one, so `android_main` can only call `run` and the loop's builder
//! panics before the first frame.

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
}

/// The entry an APK's NativeActivity calls.
#[cfg(target_os = "android")]
#[no_mangle]
fn android_main(app: winit::platform::android::activity::AndroidApp) {
    let _ = app;
    use fulgurite_winit::Run;
    let _ = program().run();
}
