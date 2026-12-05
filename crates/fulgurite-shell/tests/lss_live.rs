//! **A live `.lss` is re-read when the file changes** — M61/T61.5
//! (`docs/plan-lss.md` §2.4).
//!
//! `Program::live_lss` is what the window calls in debug and `reload`
//! builds. These go through `Program::host` and `Host::pump`, the path
//! every window and headless frame takes, and read the resolved colour of
//! one node — not whether a function was called.

use fulgurite::display::Color;
use fulgurite::event::App;
use fulgurite::prelude::*;
use fulgurite::style::{Patch, Rule, Selector};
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
const COMPILED_INK: Color = Color(1, 1, 1, 255);
const COMPILED: &[Rule] = &[Rule::new(Selector::Id("title"), Patch::new().color(COMPILED_INK))];

fn title(h: &Host<Page>) -> Color {
    let i = fulgurite::style::index_of_wid(<Ui as Widget>::SUB_TABLE, "title").expect("#title");
    h.styles[i].color
}

/// Write the sheet with an mtime `ahead` seconds from now, so two writes in
/// one second are still two modification times.
fn write(path: &str, css: &str, ahead: i64) {
    std::fs::write(path, css).expect("write the sheet");
    let t = std::time::SystemTime::now() + std::time::Duration::from_secs(ahead as u64);
    std::fs::File::options().write(true).open(path).and_then(|f| f.set_modified(t)).expect("set mtime");
}

fn scratch(name: &str) -> &'static str {
    let dir = std::path::PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("lss_live");
    std::fs::create_dir_all(&dir).expect("scratch dir");
    Box::leak(dir.join(name).to_string_lossy().into_owned().into_boxed_str())
}

#[test]
fn a_live_sheet_follows_its_file_and_falls_back_to_the_compiled_one() {
    let path = scratch("follows.lss");
    write(path, "#title { color: #102030ff; }", 0);
    let mut h: Host<Page> = application(Page::default).style_lss(COMPILED, path).live_lss().host();
    h.pump();
    // **An idle window must still see a save** (M91/T91.43, R-lss-3): the
    // mtime is checked in the pump, and an idle window pumps only when
    // something wakes it. So a live host asks to be polled every
    // `LSS_POLL_MS` -- and a poll is not a deadline (D10): a deadline is a
    // frame, and a poll on a still window must cost one wake and none.
    let poll = h.poll_ms();
    let deadline = h.next_deadline_ms();
    println!(
        "live host's poll: {poll:?} ms (bound: Some, <= {} ms); its deadline {deadline:?} (want None)",
        fulgurite_shell::program::LSS_POLL_MS
    );
    assert!(
        poll.is_some_and(|d| d <= fulgurite_shell::program::LSS_POLL_MS),
        "a live sheet asked for no poll, so an idle window never re-reads its file"
    );
    assert_eq!(deadline, None, "the poll is a deadline, so every poll on a still window draws a frame");
    assert!(!h.sheet_stale(), "nothing was saved and the poll says the sheet changed");
    let first = title(&h);
    println!("read at build: {first:?} (want #102030)");
    assert_eq!(first, Color(0x10, 0x20, 0x30, 0xff), "the live program drew the compiled sheet, not the file");

    // Saved: the poll sees it without a frame, and asking twice does not
    // consume it -- the pump it leads to is where the sheet is re-read.
    write(path, "#title { color: #405060ff; }", 2);
    let (stale, again) = (h.sheet_stale(), h.sheet_stale());
    println!("after a save, before any pump: stale {stale}, asked again {again} (want true, true)");
    assert!(stale && again, "the poll did not see the save, or consumed it");
    h.pump();
    assert!(!h.sheet_stale(), "the pump re-read the sheet and the poll still says it changed");
    let saved = title(&h);
    println!("after a save: {saved:?} (want #405060)");
    assert_eq!(saved, Color(0x40, 0x50, 0x60, 0xff), "the file changed and the frame kept the old sheet");

    // Broken: the compiled sheet, not the last good one and not nothing.
    write(path, "#title { colour: #708090ff; }", 4);
    h.pump();
    let broken = title(&h);
    println!("after a bad save: {broken:?} (want the compiled {COMPILED_INK:?})");
    assert_eq!(broken, COMPILED_INK, "a sheet that does not lower must fall back to the compiled one");
}

/// The other direction: without `live_lss` — what a release window
/// without `reload` runs — the file is never read, however it changes.
#[test]
fn without_live_lss_the_file_is_never_read() {
    let path = scratch("never.lss");
    write(path, "#title { color: #102030ff; }", 0);
    let mut h: Host<Page> = application(Page::default).style_lss(COMPILED, path).host();
    h.pump();
    write(path, "#title { color: #405060ff; }", 2);
    h.pump();
    println!("not live: {:?} (want the compiled {COMPILED_INK:?})", title(&h));
    assert_eq!(title(&h), COMPILED_INK);
    // And it asks for no wake: polling is the live sheet's cost, and only
    // its (M91/T91.43).
    println!("not live: poll {:?}, deadline {:?} (want None, None)", h.poll_ms(), h.next_deadline_ms());
    assert_eq!(h.poll_ms(), None, "a sheet that is not live polls its file");
    assert_eq!(h.next_deadline_ms(), None);
}

/// **A hostile `calc()` is a refusal, not a crash** — M64/T64.3, from the
/// security review of its first cut. A flat `calc(1px + 1px + …)` built a
/// left-nested tree as deep as its operand count, so 100,000 operands
/// overflowed the stack in the evaluation or the tree's `Drop` — in a dev
/// window's live reader and inside `include_lss!` alike. The parenthesis
/// bound never saw it. Through the run-time reader, as a window reads a
/// saved file; and the bound is held both ways, so a `calc` at it lowers.
#[test]
fn a_flat_calc_of_a_hundred_thousand_operands_is_refused_not_a_crash() {
    let terms = |n: usize| vec!["1px"; n].join(" + ");
    let src = format!("#title {{ font-size: calc({}); }}", terms(100_000));
    let e = fulgurite_shell::lss::load_str("hostile.lss", &src, None).expect_err("100,000 operands");
    println!("{:?}", e.messages);
    assert!(e.messages.iter().any(|m| m.starts_with("hostile.lss:1:") && m.contains("at most 64 operands")), "{:?}", e.messages);
    let at = fulgurite_shell::lss::load_str("ok.lss", &format!("#title {{ font-size: calc({}); }}", terms(64)), None)
        .expect("64 operands");
    assert_eq!(at.len(), 1);
    assert!(fulgurite_shell::lss::load_str("no.lss", &format!("#title {{ font-size: calc({}); }}", terms(65)), None).is_err());
}

/// **The live reader refuses what it would ignore** — M97/T97.24. A bare
/// `#` (R-k-core-style-lss-2) lowered to `Id("")`, which styled every
/// unnamed node in a live window while `include_lss!` refused the same
/// file; an unclosed `/*` (R-k-core-style-lss-3) dropped every rule after
/// it at build time and live alike. Both are refused here now, by
/// position, and a named rule beside them is still accepted.
#[test]
fn the_live_reader_refuses_a_bare_hash_and_an_unclosed_comment() {
    use fulgurite_shell::lss::load_str;
    let ok = load_str("ok.lss", "#title { color: #ff0000; }", None).expect("a named rule is accepted");
    assert_eq!(ok.len(), 1);
    for (src, want) in [
        ("# { color: #ff0000; }", "hash.lss:1:1: expected an id after `#`"),
        ("#title { color: #ff0000; } /* note\n.b { color: #00ff00; }", "hash.lss:1:28: an unclosed `/*`"),
    ] {
        let e = load_str("hash.lss", src, None).expect_err("the live reader accepted it");
        println!("{src:?}: {:?}", e.messages);
        assert!(e.messages.iter().any(|m| m.starts_with(want)), "{:?} does not start with {want:?}", e.messages);
    }
}
