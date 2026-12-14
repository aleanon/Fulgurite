//! **A live `.lss` reaches every session a window drives** — M91/T91.43
//! (R-shell-session-3, `docs/plan-review-fixes-26ff183.md`).
//!
//! The primary window made its program live in `fulgurite-winit`'s
//! `run_program`; a second window's session (`OpenProgram::session`) and
//! a hot library's (`session::hot::boot`) were built without it, so their
//! `.lss` was never read again. Each case here builds the session the
//! window builds, draws it into an [`Offscreen`], saves the file, draws
//! again, and reads the swatch's pixel — and asserts the session asks for
//! the poll deadline that lets an idle window see the save.

use fulgurite::display::Color;
use fulgurite::prelude::*;
use fulgurite::style::{Length, Patch, Rule, Selector};
use fulgurite_shell::program::{application, Program};
use fulgurite_shell::session::{Offscreen, Screen, Session};
use fulgurite_widgets::prelude::*;

/// A derived box, because a derived container paints its own
/// `background` and a `Fixed` does not.
#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct Box40 {
    inner: Spacer,
}

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct SwatchUi {
    #[widget_id("swatch")]
    swatch: Box40,
}

/// `Reloadable`, as every window program is in a `reload` build.
#[derive(Default, fulgurite::Reloadable)]
struct Swatch {
    #[reload(fresh)]
    ui: SwatchUi,
}

impl App for Swatch {
    type State = Self;
    fn state_mut(&mut self) -> &mut Self {
        self
    }
    type Tree = SwatchUi;
    type Msg = ();
    fn tree(&self) -> &SwatchUi {
        &self.ui
    }
    fn tree_mut(&mut self) -> &mut SwatchUi {
        &mut self.ui
    }
    fn apply(_: &mut Self, _: ()) -> bool {
        false
    }
}

const COMPILED: &[Rule] = &[Rule::new(
    Selector::Id("swatch"),
    Patch::new().width(Length::Fixed(40.0)).height(Length::Fixed(40.0)).background(Color(1, 1, 1, 255)),
)];

fn scratch(name: &str) -> &'static str {
    let dir = std::path::PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("lss_live_sessions");
    std::fs::create_dir_all(&dir).expect("scratch dir");
    Box::leak(dir.join(name).to_string_lossy().into_owned().into_boxed_str())
}

fn write(path: &str, rgb: &str, ahead: u64) {
    let css = format!("#swatch {{ width: 40px; height: 40px; background: #{rgb}ff; }}");
    std::fs::write(path, css).expect("write the sheet");
    let t = std::time::SystemTime::now() + std::time::Duration::from_secs(ahead);
    std::fs::File::options().write(true).open(path).and_then(|f| f.set_modified(t)).expect("set mtime");
}

fn program(path: &'static str) -> Program<Swatch> {
    application(Swatch::default).title("swatch").size(80, 80).style_lss(COMPILED, path)
}

/// One frame, presented; the swatch's pixel at (20, 20).
fn pixel(s: &mut dyn Session, screen: &mut Offscreen) -> [u8; 4] {
    s.frame(16.0, 80, 80);
    let page = s.page();
    screen.present(s, page);
    let (w, _, px) = screen.frame_rgba().expect("pixels");
    let i = ((20 * w + 20) * 4) as usize;
    [px[i], px[i + 1], px[i + 2], px[i + 3]]
}

/// What both kinds of session must do: draw the file, follow a save, and
/// ask for the poll.
fn follows_its_file(what: &str, path: &'static str, mut s: Box<dyn Session>) {
    let mut screen = Offscreen::for_session(80, 80, s.as_mut());
    let first = pixel(s.as_mut(), &mut screen);
    let poll = s.poll_ms();
    println!("{what}: first frame {first:?} (want [16, 32, 48, 255]), poll every {poll:?} ms");
    assert_eq!(first, [0x10, 0x20, 0x30, 0xff], "{what}: the session drew the compiled sheet, not the file");
    assert!(!s.poll(), "{what}: nothing saved, and the poll asks for a frame");
    write(path, "405060", 2);
    // What the window asks at the poll's instant, with no frame (D10).
    let polled = s.poll();
    println!("{what}: the poll after a save, no frame: {polled} (want true)");
    assert!(polled, "{what}: the poll did not see the save, so an idle window would never draw it");
    let saved = pixel(s.as_mut(), &mut screen);
    println!("{what}: after a save {saved:?} (want [64, 80, 96, 255])");
    assert_eq!(saved, [0x40, 0x50, 0x60, 0xff], "{what}: the file changed and the session kept the old sheet");
    assert!(
        poll.is_some_and(|d| d <= fulgurite_shell::program::LSS_POLL_MS),
        "{what}: a live session asked for no poll, so an idle window never re-reads its file"
    );
    assert!(!s.poll(), "{what}: the frame re-read the sheet and the poll still says it changed");
}

#[test]
fn a_second_windows_session_reads_its_sheet_live() {
    use fulgurite_shell::program::OpenProgram;
    let path = scratch("second.lss");
    write(path, "102030", 0);
    let entry: Box<dyn OpenProgram> = Box::new(program(path));
    let s = entry.session(false, Some(fulgurite_shell::lss::READER));
    follows_its_file("second window", path, s);
}

/// What a release window without `reload` passes: no reader, so the file
/// is never read and nothing polls.
#[test]
fn a_second_windows_session_without_a_reader_is_not_live() {
    use fulgurite_shell::program::OpenProgram;
    let path = scratch("second_off.lss");
    write(path, "102030", 0);
    let entry: Box<dyn OpenProgram> = Box::new(program(path));
    let mut s = entry.session(false, None);
    let mut screen = Offscreen::for_session(80, 80, s.as_mut());
    let first = pixel(s.as_mut(), &mut screen);
    println!("not live: {first:?} (want the compiled [1, 1, 1, 255]), poll {:?} (want None)", s.poll_ms());
    assert_eq!(first, [1, 1, 1, 255]);
    assert_eq!(s.poll_ms(), None);
    assert!(!s.poll());
}

#[cfg(feature = "reload")]
#[test]
fn a_hot_librarys_session_reads_its_sheet_live() {
    let path = scratch("hot.lss");
    write(path, "102030", 0);
    let s = fulgurite_shell::session::hot::boot(program(path), None);
    follows_its_file("hot library", path, s);
}
