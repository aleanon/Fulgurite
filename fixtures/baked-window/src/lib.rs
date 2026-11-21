//! **A window that draws text with no font library linked** — M92/T92.26
//! (R-g-gpu-11).
//!
//! The window crate is built without its `fonts`, so the shell's fontdue
//! stack is not in the graph (`scripts/check_backend_sets.sh` counts it).
//! The program lends its sessions a fonts object of its own,
//! `fixtures/text-paint`'s `BakedFonts` over the embedded fixture's baked
//! face, with `Program::fonts_with`; the session measures with it and the
//! software backend draws with its painter.
#![forbid(unsafe_code)]

use std::sync::Arc;

use fulgurite::prelude::*;
use fulgurite_shell::fonts::Fonts;
use fulgurite_widgets::prelude::*;
use fulgurite_winit::{application, Program};

#[derive(DeriveApp)]
pub struct Hello {
    #[tree]
    pub ui: Ui,
}

#[derive(StaticTree, Default)]
#[widget(column, spacing = 4.0)]
pub struct Ui {
    pub title: Label<&'static str>,
}

/// The window's logical size.
pub const SIZE: (u32, u32) = (200, 48);

/// The baked face, as a fonts object.
pub fn fonts() -> Arc<dyn Fonts> {
    Arc::new(text_paint::BakedFonts(text_paint::Faces::new(vec![embedded::face::FACE])))
}

/// The program: one label, its text drawn by the baked face.
pub fn program() -> Program<Hello> {
    application(|| {
        let mut app = Hello { ui: Ui::default() };
        app.ui.title.set("baked text");
        app
    })
    .title("baked-window")
    .size(SIZE.0, SIZE.1)
    .fonts_with(|_| Some(fonts()))
}
