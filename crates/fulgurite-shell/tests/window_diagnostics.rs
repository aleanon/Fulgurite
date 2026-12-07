//! **The shell's window-time lines go through the program's hook** —
//! M98/T98.34's siblings (R-m-platform-3; filed as R-m-close-8).
//!
//! `Program::on_diagnostic` says the window's lines go to the hook. Three
//! lines a window meets came from the shell and went to stderr behind it:
//! a live `.lss` that does not read, a [`FONT_ENV`] naming no face, and a
//! font source with no face at all. Each is driven here with a recording
//! hook, which must hear it once.
//!
//! One binary, its own process: the font lines are said once per process,
//! and the environment is the process's.

use std::sync::Mutex;

use fulgurite::display::Color;
use fulgurite::event::App;
use fulgurite::prelude::*;
use fulgurite::style::{Patch, Rule, Selector};
use fulgurite_shell::program::application;
use fulgurite_shell::Host;
use fulgurite_widgets::prelude::*;

static HEARD: Mutex<Vec<String>> = Mutex::new(Vec::new());

fn hook(line: &str) {
    HEARD.lock().unwrap_or_else(|e| e.into_inner()).push(line.to_string());
}

fn heard(about: &str) -> Vec<String> {
    HEARD.lock().unwrap_or_else(|e| e.into_inner()).iter().filter(|l| l.contains(about)).cloned().collect()
}

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct Ui {
    #[widget_id("title")]
    title: Label,
}

#[derive(Default)]
struct Page {
    ui: Ui,
}

impl App for Page {
    type State = Self;
    fn state_mut(&mut self) -> &mut Self::State {
        self
    }
    type Tree = Ui;
    type Msg = ();
    fn tree(&self) -> &Ui {
        &self.ui
    }
    fn tree_mut(&mut self) -> &mut Ui {
        &mut self.ui
    }
    fn apply(_: &mut Self, _: ()) -> bool {
        false
    }
}

const COMPILED: &[Rule] = &[Rule::new(Selector::Id("title"), Patch::new().color(Color(1, 1, 1, 255)))];

#[test]
fn the_shells_window_time_lines_reach_the_programs_hook() {
    let mut wrong = Vec::new();

    // A live sheet whose file is not there: the compiled one draws, and
    // the reason is said.
    let missing = concat!(env!("CARGO_TARGET_TMPDIR"), "/window_diagnostics/no-such.lss");
    let mut h: Host<Page> = application(Page::default).on_diagnostic(hook).style_lss(COMPILED, missing).live_lss().host();
    h.pump();
    let i = fulgurite::style::index_of_wid(<Ui as Widget>::SUB_TABLE, "title").expect("#title");
    assert_eq!(h.styles[i].color, Color(1, 1, 1, 255), "setup: the compiled sheet did not draw");
    let lss = heard("no-such.lss");
    println!("live .lss missing: the hook heard {lss:?}");
    if lss.is_empty() {
        wrong.push("a live .lss that does not read".to_string());
    }

    #[cfg(feature = "fonts")]
    {
        use fulgurite_shell::fonts::{FaceRef, FontSource};
        use fulgurite_shell::text::{FontStack, FONT_BOLD_ENV, FONT_ENV};
        std::env::set_var(FONT_ENV, "/nonexistent/fulgurite/no-such-face.ttf");
        std::env::remove_var(FONT_BOLD_ENV);
        let _ = FontStack::shared(&FontSource::system(), hook);
        std::env::remove_var(FONT_ENV);
        let env = heard("no-such-face.ttf");
        println!("{FONT_ENV} naming no face: the hook heard {env:?}");
        if env.len() != 1 {
            wrong.push(format!("{FONT_ENV} naming no face: {} line(s) (want 1)", env.len()));
        }

        let none = FontSource::listed(FaceRef::File { path: "/nonexistent/fulgurite/no-face.ttf".into(), index: 0 }, None);
        let stack = FontStack::shared(&none, hook);
        assert!(stack.is_none(), "setup: a source naming no file found a face");
        let face = heard("block glyphs");
        println!("a source with no face: the hook heard {face:?}");
        if face.len() != 1 {
            wrong.push(format!("a source with no face: {} line(s) (want 1)", face.len()));
        }
    }
    assert!(wrong.is_empty(), "lines that did not reach the program's hook: {wrong:?}");
}
