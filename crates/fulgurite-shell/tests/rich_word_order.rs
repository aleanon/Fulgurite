//! **A rich paragraph places its words left to right, whatever their
//! direction** — M100/T100.29 (R-o-widgets-text-3, Q3 (a),
//! `docs/plan-review-fixes-fc924cb5.md`).
//!
//! `RichText` and `Markdown` place each word (a span, `rich.rs`'s header)
//! at the next x on its line, in the source's order. A word is shaped right
//! to left inside itself, but the words of a right-to-left sentence are not
//! reordered: "אחת שתיים שלוש" puts its logical first word leftmost, where a
//! reader of Hebrew looks for its last. **That is a documented limit, not
//! a layout this test approves of** (both widgets' rustdoc and
//! `book/src/text.md`'s "Right-to-left"): the word order is the direction
//! and translation milestone's, which M92's D13 queued.
//!
//! So the test **asserts today's order** (PR-S-19: Rust has no expected
//! failure, and an `#[ignore]` never runs). When the order is built, this
//! goes red, and the rustdoc and the book move with it (rule 18).
//!
//! Two stacks: the pinned face (DejaVu Sans, which has Hebrew), and the
//! system's Noto Sans with Noto Sans Hebrew, skipped unless
//! `FULGURITE_REQUIRE_FONTS=1` says the machine must have it (rule 21).
#![cfg(all(feature = "shaping", feature = "fonts"))]

use fulgurite::{App as DeriveApp, StaticTree};
use fulgurite_shell::fonts::Shaping;
use fulgurite_shell::text::{FontMetrics, FontStack};
use fulgurite_shell::Host;
use fulgurite_widgets::{Markdown, RichText};

#[path = "fonts/pinned.rs"]
mod pinned;

/// "One two three", in Hebrew: three right-to-left words.
const SENTENCE: &str = "\u{5d0}\u{5d7}\u{5ea} \u{5e9}\u{5ea}\u{5d9}\u{5d9}\u{5dd} \u{5e9}\u{5dc}\u{5d5}\u{5e9}";

/// The documented limit, as the failure message says it.
const LIMIT: &str = "RichText and Markdown place a right-to-left sentence's words left to right \
     (rich.rs's `RichText` rustdoc, book/src/text.md): if the words are reordered now, \
     the order was built, and the rustdoc and the book must say so in the same commit";

#[derive(StaticTree, Default)]
#[widget(column)]
struct Ui {
    #[widget_id("rt")]
    rt: RichText,
    #[widget_id("md")]
    md: Markdown,
}

#[derive(DeriveApp, Default)]
struct App {
    #[tree]
    ui: Ui,
}

const NOTO: &str = "/usr/share/fonts/truetype/noto/NotoSans-Regular.ttf";
const NOTO_HEBREW: &str = "/usr/share/fonts/truetype/noto/NotoSansHebrew-Regular.ttf";

fn system_stack() -> Option<FontStack> {
    let required = std::env::var("FULGURITE_REQUIRE_FONTS").as_deref() == Ok("1");
    let have = std::path::Path::new(NOTO).exists() && std::path::Path::new(NOTO_HEBREW).exists();
    if !have {
        assert!(!required, "FULGURITE_REQUIRE_FONTS=1 but Noto Sans or Noto Sans Hebrew is missing");
        println!("rich-word-order: the system's Noto Sans stack is missing; skipped");
        return None;
    }
    Some(FontStack::from_files(NOTO, None).expect("Noto Sans parses").with_fallbacks(&[(NOTO_HEBREW, 0)]).with_shaping(Shaping::Complex))
}

fn run(stack: FontStack, name: &str) {
    let mut m = FontMetrics::new(stack);
    let mut app = App::default();
    app.ui.rt = RichText::new(SENTENCE);
    app.ui.md = Markdown::new(SENTENCE);
    let mut h: Host<App> = Host::new(app, 400, 300);
    h.pump_with(&mut m);
    for (kind, r) in [("RichText", &h.app.ui.rt), ("Markdown", h.app.ui.md.rich())] {
        let xs: Vec<(String, f32)> = (0..r.spans().len()).map(|k| (r.span_str(k).to_string(), r.placed()[k].0)).collect();
        println!("{name} {kind}: {xs:?} ({} line(s))", r.lines());
        // Setup: three words on one line, each measured, so an order exists.
        assert_eq!(xs.len(), 3, "setup: {name} {kind} parsed {} words, not 3", xs.len());
        assert_eq!(r.lines(), 1, "setup: {name} {kind} wrapped");
        assert!(r.placed().iter().all(|p| p.2 > 0.0), "setup: {name} {kind} measured a word as empty");
        let ltr = xs.windows(2).all(|w| w[0].1 < w[1].1);
        assert!(ltr, "{name} {kind}: {xs:?}\n{LIMIT}");
    }
}

#[test]
fn a_right_to_left_sentence_is_placed_left_to_right_pinned() {
    run(FontStack::from_static(pinned::bytes(), None).expect("the pinned face parses").with_shaping(Shaping::Complex), "pinned");
}

#[test]
fn a_right_to_left_sentence_is_placed_left_to_right_system() {
    if let Some(stack) = system_stack() {
        run(stack, "system");
    }
}
