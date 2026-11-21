//! **The embedded face wraps at the space** — M45/T45.12 (R10-F10,
//! `docs/plan-text-correctness.md`).
//!
//! `BakedFace::shape` said it "wraps at the last space that fits". On
//! overflow it rewound only the widest-line counter and reset x: the
//! glyphs of the word already placed stayed on the old line, so the
//! break landed **mid-word** and the reported width included the half
//! word that had moved. `"aaa bbbb"` at 60 px broke at byte 6 and
//! measured 55 px wide against a 60 px box, with its longest line 41.
//!
//! For each phrase and width: no line starts mid-word (unless one word
//! is wider than the box, which must still break at a glyph), each
//! line's content fits, and the measured width is at most the limit.

use embedded::face::FACE;
use fulgurite::cx::{Cluster, GlyphSink, TextMeasure};

/// The core's `Vec<Cluster>` sink is behind its `alloc` feature, which
/// this fixture's device profile leaves off.
struct Sink(Vec<Cluster>);
impl GlyphSink for Sink {
    fn cluster(&mut self, c: Cluster) {
        self.0.push(c);
    }
}

const SIZE: f32 = 16.0;

fn shape(text: &str, max_w: f32) -> (fulgurite::Size, Vec<Cluster>) {
    let mut face = FACE;
    let mut sink = Sink(Vec::new());
    let s = face.shape(text, SIZE, 400.0, max_w, &mut sink);
    (s, sink.0)
}

/// The width of the widest word in `text`, so a phrase whose words all
/// fit can be held to "no mid-word break" and one that cannot is held
/// only to "breaks at a glyph".
fn widest_word(text: &str) -> f32 {
    let mut face = FACE;
    text.split(' ').map(|w| face.measure(w, SIZE, 0.0).w).fold(0.0, f32::max)
}

#[test]
fn aaa_bbbb_at_60_is_two_lines_and_41_wide() {
    let (s, cl) = shape("aaa bbbb", 60.0);
    let lines = cl.iter().map(|c| c.line).max().unwrap_or(0) + 1;
    let start_of_line_1 = cl.iter().find(|c| c.line == 1).map(|c| c.byte);
    println!("\"aaa bbbb\" at 60: {lines} lines, w {} (must be 41), line 1 starts at byte {start_of_line_1:?} (must be 4)", s.w);
    assert_eq!(lines, 2);
    assert_eq!(start_of_line_1, Some(4), "line 1 starts mid-word");
    assert_eq!(s.w, 41.0);
}

#[test]
fn no_line_starts_mid_word_and_every_line_fits() {
    let corpus = [
        "aaa bbbb",
        "the quick brown fox jumps over the lazy dog",
        "Hello, world. A label that wraps.",
        "one two three four five six seven eight nine ten",
        "x yy zzz wwww vvvvv",
    ];
    let mut failures = Vec::new();
    for text in corpus {
        for max_w in [40.0f32, 60.0, 80.0, 120.0, 200.0] {
            let (s, cl) = shape(text, max_w);
            let fits_words = widest_word(text) <= max_w;
            let bytes = text.as_bytes();
            let mut prev_line = 0;
            for c in &cl {
                if c.line != prev_line {
                    let b = c.byte as usize;
                    let mid = b > 0 && b < bytes.len() && bytes[b - 1] != b' ' && bytes[b] != b' ';
                    if mid && fits_words {
                        failures.push(format!("{text:?} at {max_w}: line {} starts mid-word at byte {b}", c.line));
                    }
                    prev_line = c.line;
                }
            }
            if fits_words && s.w > max_w {
                failures.push(format!("{text:?} at {max_w}: width {} over the limit", s.w));
            }
        }
    }
    println!("{} failures: {failures:#?}", failures.len());
    assert!(failures.is_empty(), "{} lines broke wrong", failures.len());
}

/// The accept direction: a word with no space in it wider than the box
/// still breaks at a glyph, without panicking, and every glyph lands.
#[test]
fn an_unbreakable_word_breaks_at_a_glyph() {
    let text = "abcdefghijklmnop";
    let (s, cl) = shape(text, 40.0);
    let lines = cl.iter().map(|c| c.line).max().unwrap_or(0) + 1;
    println!("{text:?} at 40: {lines} lines, w {}, {} clusters", s.w, cl.len());
    assert!(lines >= 4, "a 16-letter word at 40 px must take several lines");
    assert_eq!(cl.len(), text.len() + 1, "every byte and the end have a cluster");
    assert!(s.w <= 40.0, "a hard-broken line is at most the limit, got {}", s.w);
}

/// M91 (R-l-30): a `'\n'` is a hard break. Until then it was looked up as
/// a glyph the face lacks, advanced 0 and stayed on the line, so
/// `"a\nb"` measured one line tall and every cluster reported line 0.
/// The contract is the desktop measurer's: the newline's own cluster
/// ends the line it breaks, the next character starts the next line at
/// x 0, and a trailing newline leaves the end caret on an empty line.
#[test]
fn a_newline_is_a_hard_break() {
    let mut face = FACE;
    let lh = face.line_height(SIZE);
    let a = face.measure("a", SIZE, 0.0).w;

    // Unwrapped (`max_w` 0), which is how a `Label` measures.
    let (s, cl) = shape("a\nb", 0.0);
    let line_of = |cl: &[Cluster], byte: u32| cl.iter().find(|c| c.byte == byte).map(|c| (c.line, c.x));
    println!("\"a\\nb\": h {} (line height {lh}, must be >= {}), clusters {:?}", s.h, 2.0 * lh, cl.iter().map(|c| (c.byte, c.line, c.x)).collect::<Vec<_>>());
    assert_eq!(cl.len(), 4, "setup: three bytes and the end each have a cluster");
    assert!(s.h >= 2.0 * lh, "two lines measure {} against a line height of {lh}", s.h);
    assert_eq!(line_of(&cl, 1).map(|c| c.0), Some(0), "the newline ends line 0");
    assert_eq!(line_of(&cl, 2), Some((1, 0.0)), "'b' starts line 1 at x 0");
    assert_eq!(line_of(&cl, 3).map(|c| c.0), Some(1), "the end is on line 1");
    assert_eq!(s.w, a.max(face.measure("b", SIZE, 0.0).w), "as wide as its widest line, not the two run together");

    // A trailing newline: the caret after it sits on a new, empty line.
    let (s, cl) = shape("a\n", 0.0);
    println!("\"a\\n\": h {}, end cluster {:?}", s.h, line_of(&cl, 2));
    assert_eq!(line_of(&cl, 2), Some((1, 0.0)), "the caret after a trailing newline");
    assert!(s.h >= 2.0 * lh);

    // Under a wrap, the look-ahead that measures a word stops at the
    // newline: "bbb" fits beside "aaa" in 80 px and must not be pushed
    // down by the "cccc" on the line after it.
    let fits = face.measure("aaa bbb", SIZE, 0.0).w;
    let run_on = face.measure("aaa bbbcccc", SIZE, 0.0).w;
    assert!(fits <= 80.0 && run_on > 80.0, "setup: {fits} fits 80 and {run_on} does not");
    let (s, cl) = shape("aaa bbb\ncccc", 80.0);
    let lines = cl.iter().map(|c| c.line).max().unwrap_or(0) + 1;
    println!("\"aaa bbb\\ncccc\" at 80: {lines} lines (must be 2), 'b' at {:?}, 'c' at {:?}", line_of(&cl, 4), line_of(&cl, 8));
    assert_eq!(lines, 2);
    assert_eq!(line_of(&cl, 4).map(|c| c.0), Some(0), "\"bbb\" stays beside \"aaa\"");
    assert_eq!(line_of(&cl, 8), Some((1, 0.0)), "\"cccc\" starts line 1");
    assert!(s.w <= 80.0);
}

/// M92/T92.70 (R-g-text-6): the baked face counted its line in a `u16`
/// with `+= 1`, which panicked in a debug build past 65,535 lines. On the
/// inline tier (this fixture's: no allocator in the core) the index
/// saturates instead; an inline sink holds far fewer clusters than that,
/// so no stored cluster's line is ever the saturated one.
#[test]
fn a_text_past_65535_lines_does_not_overflow_the_line_count() {
    let text = "a\n".repeat(70_000);
    let (_, cl) = shape(&text, 400.0);
    let last = cl.last().expect("clusters").line as u64;
    let descents = cl.windows(2).filter(|w| w[0].line > w[1].line).count();
    println!("70,000 lines on the leaf tier: last cluster's line {last} (saturates at {}), {descents} descents (bound 0)", u16::MAX);
    assert_eq!(descents, 0, "a cluster's line fell below the one before it");
}
