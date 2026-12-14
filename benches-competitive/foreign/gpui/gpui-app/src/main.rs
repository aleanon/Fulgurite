//! GPUI's size and idle-RSS arm for fulgurite's comparison -- M102/T102.17.
//! Written here, for this comparison; GPUI is pinned by `../Cargo.lock`
//! (provenance: `../../Cargo.toml`).
//!
//! The same content as `../../apps/iced-app`, `../../gtk/app.c` and the Qt
//! one: a window with a count and a button that increments it, shown, then
//! idle. GPUI has no button widget, so the button is what a GPUI
//! application writes for one: a clickable `div` with a label. It runs on
//! GPUI's real Linux platform (`gpui_platform`: X11 or Wayland, drawing
//! through wgpu), so it needs a display; `competitors.sh size` only reads
//! the file and opens nothing.
use gpui::{
    div, prelude::*, px, rgb, size, App, Bounds, Context, SharedString, Window, WindowBounds,
    WindowOptions,
};
use gpui_platform::application;

struct Counter {
    count: i64,
}

impl Render for Counter {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .gap_2()
            .p_2()
            .size_full()
            .bg(rgb(0xffffff))
            .text_color(rgb(0x000000))
            .child(SharedString::from(self.count.to_string()))
            .child(
                div()
                    .id("increment")
                    .px_2()
                    .py_1()
                    .bg(rgb(0xdddddd))
                    .rounded_md()
                    .child("Increment")
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.count += 1;
                        cx.notify();
                    })),
            )
    }
}

fn main() {
    application().run(|cx: &mut App| {
        let bounds = Bounds::centered(None, size(px(300.0), px(200.0)), cx);
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                ..Default::default()
            },
            |_, cx| cx.new(|_| Counter { count: 0 }),
        )
        .detach_and_log_err(cx);
        cx.activate(true);
    });
}
