//! **A live `.lss` re-reads its `@media` blocks and its `@fills` table**
//! — M102/T102.4 (`docs/plan-cleanup-m102.md`), the gap M64 left open:
//! a live window re-read a file's rules and kept the media blocks and
//! fill table its build compiled in, so an edit inside either needed a
//! rebuild.
//!
//! A program says its blocks and table came from its file with
//! `Program::media_lss` and `Program::fills_lss`; with `Program::live_lss`
//! (what the window calls in debug and `reload` builds) both are re-read
//! whenever the rules are. These go through `Program::host` and
//! `Host::pump`, and read the resolved colour of one node and the host's
//! fill table, not whether a reader was called. Writes are seconds apart
//! by modification time, as `lss_live.rs` sets them: no clock, no sleep.

use fulgurite::display::{Color, GradShape, Stops};
use fulgurite::event::App;
use fulgurite::prelude::*;
use fulgurite::style::{Fill, Media, MediaQuery, Patch, Rule, Selector};
use fulgurite_shell::program::application;
use fulgurite_shell::Host;
use fulgurite_widgets::prelude::*;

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

/// What this "build compiled in": the release answer, and the fallback.
const COMPILED: &[Rule] = &[Rule::new(Selector::Id("title"), Patch::new().color(Color(1, 1, 1, 255)))];
const COMPILED_MEDIA_INK: Color = Color(3, 3, 3, 255);
const COMPILED_MEDIA: &[Media] = &[Media::new(
    &[MediaQuery::ALL],
    &[Rule::new(Selector::Id("title"), Patch::new().color(COMPILED_MEDIA_INK))],
)];
const COMPILED_FILLS: &[Fill] = &[Fill {
    stops: Stops::two(Color(9, 9, 9, 255), Color(9, 9, 9, 255)),
    roles: [None; 4],
    shape: GradShape::Linear { angle: 90.0 },
}];

fn sheet(media_ink: &str, fill_from: &str) -> String {
    format!(
        "#title {{ color: #101010ff; }}\n\
         @media (min-width: 1px) {{ #title {{ color: {media_ink}; }} }}\n\
         @fills {{ band: linear-gradient(90deg, {fill_from}, #0000ffff); }}\n"
    )
}

fn title(h: &Host<Page>) -> Color {
    let i = fulgurite::style::index_of_wid(<Ui as Widget>::SUB_TABLE, "title").expect("#title");
    h.styles[i].color
}

/// The first stop of the first fill, as the frame paints it.
fn first_stop(h: &Host<Page>) -> Color {
    h.fills().first().expect("a fill table").stops.color[0]
}

fn write(path: &str, css: &str, ahead: u64) {
    std::fs::write(path, css).expect("write the sheet");
    let t = std::time::SystemTime::now() + std::time::Duration::from_secs(ahead);
    std::fs::File::options().write(true).open(path).and_then(|f| f.set_modified(t)).expect("set mtime");
}

fn scratch(name: &str) -> &'static str {
    let dir = std::path::PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("lss_live_media");
    std::fs::create_dir_all(&dir).expect("scratch dir");
    Box::leak(dir.join(name).to_string_lossy().into_owned().into_boxed_str())
}

#[test]
fn a_live_program_re_reads_its_media_blocks_and_fill_table() {
    let path = scratch("follows.lss");
    write(path, &sheet("#202020ff", "#ff0000ff"), 0);
    let mut h: Host<Page> = application(Page::default)
        .style_lss(COMPILED, path)
        .media_lss(COMPILED_MEDIA)
        .fills_lss(COMPILED_FILLS)
        .live_lss()
        .host();
    h.pump();
    let (ink, stop) = (title(&h), first_stop(&h));
    println!("at build: title {ink:?} (want #202020, the file's @media), first stop {stop:?} (want #ff0000)");
    assert_eq!(ink, Color(0x20, 0x20, 0x20, 0xff), "the live program drew its compiled media blocks, not the file's");
    assert_eq!(stop, Color(0xff, 0, 0, 0xff), "the live program drew its compiled fill table, not the file's");

    // An edit inside `@media` and inside `@fills` only: the top-level rules
    // are byte for byte the same, so only the re-read blocks can move.
    write(path, &sheet("#303030ff", "#00ff00ff"), 2);
    h.pump();
    let (ink, stop) = (title(&h), first_stop(&h));
    println!("after an edit inside @media and @fills: title {ink:?} (want #303030), first stop {stop:?} (want #00ff00)");
    assert_eq!(ink, Color(0x30, 0x30, 0x30, 0xff), "an edit inside @media did not reach the frame");
    assert_eq!(stop, Color(0, 0xff, 0, 0xff), "an edit inside @fills did not reach the frame");

    // Broken: the compiled blocks and table, not the last good ones.
    write(path, "#title { colour: #708090ff; }", 4);
    h.pump();
    let (ink, stop) = (title(&h), first_stop(&h));
    println!("after a bad save: title {ink:?} (want the compiled {COMPILED_MEDIA_INK:?}), first stop {stop:?} (want #090909)");
    assert_eq!(ink, COMPILED_MEDIA_INK, "a file that does not lower must fall back to the compiled media blocks");
    assert_eq!(stop, Color(9, 9, 9, 255), "a file that does not lower must fall back to the compiled fill table");
}

/// The other direction: blocks and a table given with `Program::media`
/// and `Program::fills` are the program's own, not the file's, and a live
/// window keeps them however the file's change.
#[test]
fn blocks_and_a_table_not_from_the_file_are_kept() {
    let path = scratch("kept.lss");
    write(path, &sheet("#202020ff", "#ff0000ff"), 0);
    let mut h: Host<Page> = application(Page::default)
        .style_lss(COMPILED, path)
        .media(COMPILED_MEDIA)
        .fills(COMPILED_FILLS)
        .live_lss()
        .host();
    h.pump();
    write(path, &sheet("#303030ff", "#00ff00ff"), 2);
    h.pump();
    let (ink, stop) = (title(&h), first_stop(&h));
    println!("program's own blocks and table, after a file edit: title {ink:?}, first stop {stop:?} (want the compiled ones)");
    assert_eq!(ink, COMPILED_MEDIA_INK, "Program::media's blocks were replaced by the file's");
    assert_eq!(stop, Color(9, 9, 9, 255), "Program::fills' table was replaced by the file's");
}

/// Reading the same blocks again leaks nothing new (`lss::read_media`'s
/// note): equal content is the same `'static` slice.
#[test]
fn equal_media_blocks_are_one_leak() {
    let path = scratch("once.lss");
    write(path, &sheet("#202020ff", "#ff0000ff"), 0);
    let a = fulgurite_shell::lss::read_media(path, None).expect("read");
    let b = fulgurite_shell::lss::read_media(path, None).expect("read again");
    println!("two reads of one file: {:p} and {:p} (want equal), {} block(s)", a.as_ptr(), b.as_ptr(), a.len());
    assert_eq!(a.len(), 1);
    assert!(core::ptr::eq(a, b), "a second read of the same blocks leaked a second copy");
}
