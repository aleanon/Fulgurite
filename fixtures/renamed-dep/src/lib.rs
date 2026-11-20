//! **An application in a crate that knows the framework by another name**
//! — M92/T92.25 (R-g-trait-13).
//!
//! This crate's manifest names `lightning` and `lightning-widgets`. No
//! crate called `fulgurite` is in scope, so a derive that writes
//! `::fulgurite::Widget` cannot expand here. Every derive on this page
//! says where the core is, once per type, on the container attribute it
//! already has: `#[widget(crate = ..)]` for `StaticTree`,
//! `#[app(crate = ..)]` for `App`, `#[reload(crate = ..)]` for
//! `Reloadable`. One of them serves every derive on the type.
//!
//! What it covers: a struct container with ids and classes, a generic
//! struct (M92/T92.98's lowering), an enum switch, a reloadable struct
//! and enum, and an application with a format binding, a value binding
//! and an `after_update` hook, and a stylesheet read by `include_lss!`,
//! which takes the path as its last argument. `tests/renamed.rs` lays it
//! out, clicks it, styles it and carries it across a save and restore.
#![forbid(unsafe_code)]

use lightning::event::EventCtx;
use lightning::{include_lss, App, Reloadable, StaticTree};
use lightning_widgets::ops::{Button, Label};
use lightning_widgets::Toggle;

/// A row, generic in the application its button calls.
#[derive(StaticTree, Reloadable)]
#[widget(row, spacing = 4.0, crate = ::lightning)]
pub struct Stepper<A: 'static> {
    #[widget_id("value")]
    #[widget_class("readout")]
    pub value: Label<String>,
    #[widget_id("inc")]
    pub inc: Button<A>,
}

impl<A: 'static> Default for Stepper<A> {
    fn default() -> Self {
        Stepper { value: Label::default(), inc: Button::default() }
    }
}

/// An enum switch: which page shows is state.
#[derive(StaticTree, Reloadable)]
#[widget(crate = ::lightning)]
pub enum Page {
    Home(Label),
    Settings(Toggle<Tally>),
}

impl Default for Page {
    fn default() -> Self {
        Page::Home(Label::default())
    }
}

/// The tree. `Reloadable` reads the `crate` its `#[widget]` gives.
#[derive(StaticTree, Default, Reloadable)]
#[widget(column, spacing = 8.0, crate = ::lightning)]
pub struct Ui {
    pub stepper: Stepper<Tally>,
    #[widget_id("page")]
    pub page: Page,
    #[widget_id("on")]
    pub on: Toggle<Tally>,
}

/// What the toggle shows.
#[derive(Default)]
pub struct Flags {
    pub lit: bool,
}

/// The application, with its path on `#[app]`.
#[derive(App)]
#[app(crate = ::lightning, after_update = Tally::settle)]
pub struct Tally {
    #[tree]
    pub ui: Ui,
    #[bind(ui.stepper.value, "{} clicks")]
    pub count: i64,
    /// The value form's source is a path within the annotated field.
    #[bind(ui.on.on, lit)]
    pub flags: Flags,
    /// How many times `settle` ran, so the test sees the hook was wired.
    pub settled: u32,
}

impl Tally {
    pub fn new() -> Self {
        let mut app = Tally { ui: Ui::default(), count: 0, flags: Flags::default(), settled: 0 };
        app.ui.stepper.inc.label = "+";
        app.ui.stepper.inc.on_click = Some(|a: &mut Tally, _: &EventCtx| {
            a.count += 1;
            a.flags.lit = a.count % 2 == 1;
        });
        app
    }

    fn settle(&mut self) -> bool {
        self.settled += 1;
        false
    }
}

impl Default for Tally {
    fn default() -> Self {
        Self::new()
    }
}

/// What a hot swap keeps, in a type that only derives `Reloadable`.
#[derive(Reloadable, Default)]
#[reload(crate = ::lightning)]
pub struct Kept {
    #[reload(keep)]
    pub n: u32,
    #[reload(fresh)]
    pub scratch: u32,
}

/// The tree's stylesheet, parsed at compile time. `include_lss!` is not a
/// derive, so it has no attribute to carry the path: it is the macro's
/// last argument (M92/T92.94, R-g-close-44). Before that argument existed
/// these two lines were E0433, "could not find `fulgurite` in the list of
/// imported crates", fourteen times.
pub const SHEET: &[lightning::Rule] = include_lss!(Ui, "ui.lss", crate = ::lightning);

/// A named `@sheet` block, with the path after the block's name.
pub const LIT: &[lightning::Rule] = include_lss!(Ui, "ui.lss", lit, crate = ::lightning);
