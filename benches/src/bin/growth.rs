//! M92/T92.60 (R-g-frame-1): what one size change in a column costs the
//! siblings after it.
//!
//! A derived column offers each non-`Fill` child `main - used` as its
//! main-axis maximum, so when the first child grows every later child is
//! offered a different maximum height. The relayout boundary keys on all
//! four limits and so does every text memo, so both miss for every later
//! sibling though none of them can lay out differently: a label wraps on
//! its width, and its height is under both maxima.
//!
//! Three rows, each under `Boundaries` (only the first child marked) and
//! `Everything` (the oracle's whole walk):
//!
//! - **tall**: a column of 100 labels in a window tall enough that the
//!   last label's offered height exceeds its own before and after the
//!   change (asserted and printed), so every later sibling's maximum moves
//!   and none of them binds;
//! - **fold**: the same column in a 600 px window, where the labels past
//!   the fold are offered 0 both times, so only those above it move;
//! - **buttons**: a column of 100 buttons whose first gains a line.
//!
//! Each prints "siblings whose limits changed N" (read from the state
//! array, not inferred), the measure calls one frame makes (counted in the
//! measurer), and the layout time a frame, the median of 1000 pairs of frames, each frame
//! alternating the first child between one line and two.
//!
//! Run: `cargo run --release -p benches --bin growth`

use std::cell::Cell;
use std::time::Instant;

use fulgurite::cx::{BlockMetrics, LayoutCx, TextMeasure};
use fulgurite::invalidate::{Boundaries, Changed, Invalidation};
use fulgurite_shell::text::{FontMetrics, FontStack};
use fulgurite::widget::Node;
use fulgurite::{pass, Constraints, NodeState, Size, StaticTree, Style, Widget};
use fulgurite_widgets::ops::{Button, Label};

thread_local! {
    static CALLS: Cell<u64> = const { Cell::new(0) };
}

/// The measurer, counting every measurement it answers.
///
/// **A real face where there is one**, as `--bin grid` measures: the cost
/// this arm prices is re-shaping, and `BlockMetrics` answers a measurement
/// in a few nanoseconds, so a stand-in would price the walk and call it
/// the shaping. It forwards every method it overrides on the face.
struct Counting<'a>(&'a mut dyn TextMeasure);

impl TextMeasure for Counting<'_> {
    fn measure(&mut self, text: &str, size: f32, max_w: f32) -> Size {
        CALLS.with(|c| c.set(c.get() + 1));
        self.0.measure(text, size, max_w)
    }
    fn measure_weighted(&mut self, text: &str, size: f32, weight: f32, max_w: f32) -> Size {
        CALLS.with(|c| c.set(c.get() + 1));
        self.0.measure_weighted(text, size, weight, max_w)
    }
    fn shape(&mut self, text: &str, size: f32, weight: f32, max_w: f32, sink: &mut dyn fulgurite::cx::GlyphSink) -> Size {
        CALLS.with(|c| c.set(c.get() + 1));
        self.0.shape(text, size, weight, max_w, sink)
    }
    fn line_height(&mut self, size: f32) -> f32 {
        self.0.line_height(size)
    }
    fn generation(&self) -> u32 {
        self.0.generation()
    }
}

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct Labels {
    l0: Label<String>,
    l1: Label<String>,
    l2: Label<String>,
    l3: Label<String>,
    l4: Label<String>,
    l5: Label<String>,
    l6: Label<String>,
    l7: Label<String>,
    l8: Label<String>,
    l9: Label<String>,
    l10: Label<String>,
    l11: Label<String>,
    l12: Label<String>,
    l13: Label<String>,
    l14: Label<String>,
    l15: Label<String>,
    l16: Label<String>,
    l17: Label<String>,
    l18: Label<String>,
    l19: Label<String>,
    l20: Label<String>,
    l21: Label<String>,
    l22: Label<String>,
    l23: Label<String>,
    l24: Label<String>,
    l25: Label<String>,
    l26: Label<String>,
    l27: Label<String>,
    l28: Label<String>,
    l29: Label<String>,
    l30: Label<String>,
    l31: Label<String>,
    l32: Label<String>,
    l33: Label<String>,
    l34: Label<String>,
    l35: Label<String>,
    l36: Label<String>,
    l37: Label<String>,
    l38: Label<String>,
    l39: Label<String>,
    l40: Label<String>,
    l41: Label<String>,
    l42: Label<String>,
    l43: Label<String>,
    l44: Label<String>,
    l45: Label<String>,
    l46: Label<String>,
    l47: Label<String>,
    l48: Label<String>,
    l49: Label<String>,
    l50: Label<String>,
    l51: Label<String>,
    l52: Label<String>,
    l53: Label<String>,
    l54: Label<String>,
    l55: Label<String>,
    l56: Label<String>,
    l57: Label<String>,
    l58: Label<String>,
    l59: Label<String>,
    l60: Label<String>,
    l61: Label<String>,
    l62: Label<String>,
    l63: Label<String>,
    l64: Label<String>,
    l65: Label<String>,
    l66: Label<String>,
    l67: Label<String>,
    l68: Label<String>,
    l69: Label<String>,
    l70: Label<String>,
    l71: Label<String>,
    l72: Label<String>,
    l73: Label<String>,
    l74: Label<String>,
    l75: Label<String>,
    l76: Label<String>,
    l77: Label<String>,
    l78: Label<String>,
    l79: Label<String>,
    l80: Label<String>,
    l81: Label<String>,
    l82: Label<String>,
    l83: Label<String>,
    l84: Label<String>,
    l85: Label<String>,
    l86: Label<String>,
    l87: Label<String>,
    l88: Label<String>,
    l89: Label<String>,
    l90: Label<String>,
    l91: Label<String>,
    l92: Label<String>,
    l93: Label<String>,
    l94: Label<String>,
    l95: Label<String>,
    l96: Label<String>,
    l97: Label<String>,
    l98: Label<String>,
    l99: Label<String>,
}

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct Buttons {
    b0: Button<(), String>,
    b1: Button<(), String>,
    b2: Button<(), String>,
    b3: Button<(), String>,
    b4: Button<(), String>,
    b5: Button<(), String>,
    b6: Button<(), String>,
    b7: Button<(), String>,
    b8: Button<(), String>,
    b9: Button<(), String>,
    b10: Button<(), String>,
    b11: Button<(), String>,
    b12: Button<(), String>,
    b13: Button<(), String>,
    b14: Button<(), String>,
    b15: Button<(), String>,
    b16: Button<(), String>,
    b17: Button<(), String>,
    b18: Button<(), String>,
    b19: Button<(), String>,
    b20: Button<(), String>,
    b21: Button<(), String>,
    b22: Button<(), String>,
    b23: Button<(), String>,
    b24: Button<(), String>,
    b25: Button<(), String>,
    b26: Button<(), String>,
    b27: Button<(), String>,
    b28: Button<(), String>,
    b29: Button<(), String>,
    b30: Button<(), String>,
    b31: Button<(), String>,
    b32: Button<(), String>,
    b33: Button<(), String>,
    b34: Button<(), String>,
    b35: Button<(), String>,
    b36: Button<(), String>,
    b37: Button<(), String>,
    b38: Button<(), String>,
    b39: Button<(), String>,
    b40: Button<(), String>,
    b41: Button<(), String>,
    b42: Button<(), String>,
    b43: Button<(), String>,
    b44: Button<(), String>,
    b45: Button<(), String>,
    b46: Button<(), String>,
    b47: Button<(), String>,
    b48: Button<(), String>,
    b49: Button<(), String>,
    b50: Button<(), String>,
    b51: Button<(), String>,
    b52: Button<(), String>,
    b53: Button<(), String>,
    b54: Button<(), String>,
    b55: Button<(), String>,
    b56: Button<(), String>,
    b57: Button<(), String>,
    b58: Button<(), String>,
    b59: Button<(), String>,
    b60: Button<(), String>,
    b61: Button<(), String>,
    b62: Button<(), String>,
    b63: Button<(), String>,
    b64: Button<(), String>,
    b65: Button<(), String>,
    b66: Button<(), String>,
    b67: Button<(), String>,
    b68: Button<(), String>,
    b69: Button<(), String>,
    b70: Button<(), String>,
    b71: Button<(), String>,
    b72: Button<(), String>,
    b73: Button<(), String>,
    b74: Button<(), String>,
    b75: Button<(), String>,
    b76: Button<(), String>,
    b77: Button<(), String>,
    b78: Button<(), String>,
    b79: Button<(), String>,
    b80: Button<(), String>,
    b81: Button<(), String>,
    b82: Button<(), String>,
    b83: Button<(), String>,
    b84: Button<(), String>,
    b85: Button<(), String>,
    b86: Button<(), String>,
    b87: Button<(), String>,
    b88: Button<(), String>,
    b89: Button<(), String>,
    b90: Button<(), String>,
    b91: Button<(), String>,
    b92: Button<(), String>,
    b93: Button<(), String>,
    b94: Button<(), String>,
    b95: Button<(), String>,
    b96: Button<(), String>,
    b97: Button<(), String>,
    b98: Button<(), String>,
    b99: Button<(), String>,
}

/// A row of two labels: the later siblings of the `rows` arm are
/// containers, so the relayout boundary is what they would skip on.
#[derive(StaticTree, Default)]
#[widget(row, spacing = 8.0)]
struct Pair {
    a: Label<String>,
    b: Label<String>,
}

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct Rows {
    r0: Pair,
    r1: Pair,
    r2: Pair,
    r3: Pair,
    r4: Pair,
    r5: Pair,
    r6: Pair,
    r7: Pair,
    r8: Pair,
    r9: Pair,
    r10: Pair,
    r11: Pair,
    r12: Pair,
    r13: Pair,
    r14: Pair,
    r15: Pair,
    r16: Pair,
    r17: Pair,
    r18: Pair,
    r19: Pair,
    r20: Pair,
    r21: Pair,
    r22: Pair,
    r23: Pair,
    r24: Pair,
    r25: Pair,
    r26: Pair,
    r27: Pair,
    r28: Pair,
    r29: Pair,
    r30: Pair,
    r31: Pair,
    r32: Pair,
    r33: Pair,
    r34: Pair,
    r35: Pair,
    r36: Pair,
    r37: Pair,
    r38: Pair,
    r39: Pair,
    r40: Pair,
    r41: Pair,
    r42: Pair,
    r43: Pair,
    r44: Pair,
    r45: Pair,
    r46: Pair,
    r47: Pair,
    r48: Pair,
    r49: Pair,
    r50: Pair,
    r51: Pair,
    r52: Pair,
    r53: Pair,
    r54: Pair,
    r55: Pair,
    r56: Pair,
    r57: Pair,
    r58: Pair,
    r59: Pair,
    r60: Pair,
    r61: Pair,
    r62: Pair,
    r63: Pair,
    r64: Pair,
    r65: Pair,
    r66: Pair,
    r67: Pair,
    r68: Pair,
    r69: Pair,
    r70: Pair,
    r71: Pair,
    r72: Pair,
    r73: Pair,
    r74: Pair,
    r75: Pair,
    r76: Pair,
    r77: Pair,
    r78: Pair,
    r79: Pair,
    r80: Pair,
    r81: Pair,
    r82: Pair,
    r83: Pair,
    r84: Pair,
    r85: Pair,
    r86: Pair,
    r87: Pair,
    r88: Pair,
    r89: Pair,
    r90: Pair,
    r91: Pair,
    r92: Pair,
    r93: Pair,
    r94: Pair,
    r95: Pair,
    r96: Pair,
    r97: Pair,
    r98: Pair,
    r99: Pair,
}

/// One line at 800 px under `BlockMetrics` (8 px a byte at 16 px), and two.
const SHORT: &str = "first";
const LONG: &str = "first label, long enough to wrap onto a second line at eight hundred pixels wide under the block \
    measurer and under a real face at sixteen pixels, which needs about a hundred and twenty characters, so this has more";

fn view(h: f32) -> Constraints {
    Constraints { min_w: 0.0, max_w: 800.0, min_h: 0.0, max_h: h }
}

/// The median of `n` samples, in microseconds. **The median, not the
/// minimum** that `--bin invalidation` takes: the first frame of a loop
/// can re-set the value the first child already holds, which is a still
/// frame of 1 µs that a minimum reports as the arm. **And a sample is a
/// pair of frames**, one that grows the first child and one that shrinks
/// it: the two cost different amounts (the long text shapes three lines),
/// and a median over single frames sits on the edge between the two modes
/// and reads either.
fn best(n: u32, mut f: impl FnMut()) -> f64 {
    let mut v: Vec<f64> = (0..n)
        .map(|_| {
            let t = Instant::now();
            f();
            t.elapsed().as_secs_f64() * 1e6
        })
        .collect();
    v.sort_by(|a, b| a.partial_cmp(b).unwrap());
    v[v.len() / 2]
}

/// One arm: a tree `T`, a setter that makes its first child one line
/// (`false`) or two (`true`), and the window height.
fn arm<T: Widget + Node + Default>(
    face: &mut dyn TextMeasure,
    name: &str,
    h: f32,
    init: fn(&mut T),
    set: fn(&mut T, bool),
    tall: bool,
) {
    let mut app = T::default();
    init(&mut app);
    let styles: Vec<Style> = pass::default_styles(&app);
    let mut st = vec![NodeState::default(); T::NODE_COUNT];
    let table = T::SUB_TABLE;
    let first = fulgurite::style::subtree_range(table, 1);
    // The root's children after the first: the siblings the change moves.
    let siblings: Vec<usize> = (first.end..T::NODE_COUNT).filter(|&k| table[k].parent == 0).collect();
    // `marked`: 0 nothing (a still frame), 1 the first child alone, 2
    // everything (the oracle).
    let mut lay = |app: &mut T, st: &mut [NodeState], marked: u8| {
        let mut m = Counting(&mut *face);
        let mut b: Boundaries<16> = Boundaries::default();
        b.clear();
        b.mark(first.clone());
        let changed = match marked {
            0 => Changed::NONE,
            1 => b.view(),
            _ => Changed::ALL,
        };
        let mut cx = LayoutCx::with_changed(&mut m, changed);
        app.layout(&mut cx, view(h), &styles, st, 0);
    };
    // Warm, one line.
    set(&mut app, false);
    for _ in 0..3 {
        lay(&mut app, &mut st, 2);
    }
    let before: Vec<Constraints> = st.iter().map(|s| s.constraints).collect();
    let h_before = st[1].size.h;
    let last = *siblings.last().expect("a sibling after the first");
    let (last_off0, last_own0) = (st[last].constraints.max_h, st[last].size.h);
    // The change: two lines, the first child alone marked.
    set(&mut app, true);
    CALLS.with(|c| c.set(0));
    lay(&mut app, &mut st, 1);
    let calls = CALLS.with(|c| c.get());
    let changed = siblings.iter().filter(|&&k| st[k].constraints != before[k]).count();
    let (last_off1, last_own1) = (st[last].constraints.max_h, st[last].size.h);
    assert!(st[1].size.h > h_before, "setup: the first child did not gain a line ({h_before} -> {})", st[1].size.h);
    if tall {
        assert!(
            last_off0 > last_own0 && last_off1 > last_own1,
            "setup: the last child's offered height must exceed its own before and after: \
             offered {last_off0} / own {last_own0}, then {last_off1} / {last_own1}"
        );
    }
    // The oracle's frame, for the same change.
    set(&mut app, false);
    lay(&mut app, &mut st, 2);
    set(&mut app, true);
    CALLS.with(|c| c.set(0));
    lay(&mut app, &mut st, 2);
    let calls_all = CALLS.with(|c| c.get());
    println!(
        "{name:<8} siblings whose limits changed {changed} of {}; measure calls {calls} (Boundaries), {calls_all} (Everything); \
         first child {h_before} -> {} px; last child offered {last_off0} -> {last_off1}, own {last_own0} -> {last_own1}",
        siblings.len(),
        st[1].size.h,
    );
    let mut two = false;
    CALLS.with(|c| c.set(0));
    let bounded = best(1000, || {
        for _ in 0..2 {
            two = !two;
            set(&mut app, two);
            lay(&mut app, &mut st, 1);
        }
    }) / 2.0;
    let per_bounded = CALLS.with(|c| c.replace(0)) as f64 / 2000.0;
    let full = best(1000, || {
        for _ in 0..2 {
            two = !two;
            set(&mut app, two);
            lay(&mut app, &mut st, 2);
        }
    }) / 2.0;
    let per_full = CALLS.with(|c| c.replace(0)) as f64 / 2000.0;
    println!("{name:<8} measure calls a timed frame: Boundaries {per_bounded:.1}, Everything {per_full:.1}");
    // The unchanged frame: nothing marked, nothing changed. The kill's
    // row, because a check added to the skip is paid here on every frame.
    let still = best(2000, || {
        lay(&mut app, &mut st, 0);
    });
    let still_all = best(2000, || {
        lay(&mut app, &mut st, 2);
    });
    println!(
        "{name:<8} layout: Boundaries {bounded:8.2} us, Everything {full:8.2} us; unchanged frame: Boundaries {still:6.2} us, \
         Everything {still_all:8.2} us"
    );
}

/// Varied text, so the measurer has something to shape.
const WORDS: [&str; 5] = ["alpha beta", "Q3 total", "1,417.25", "pending review", "ok"];

fn init_labels(t: &mut Labels) {
    t.l1.set(format!("label 1: {}", WORDS[1 % WORDS.len()]));
    t.l2.set(format!("label 2: {}", WORDS[2 % WORDS.len()]));
    t.l3.set(format!("label 3: {}", WORDS[3 % WORDS.len()]));
    t.l4.set(format!("label 4: {}", WORDS[4 % WORDS.len()]));
    t.l5.set(format!("label 5: {}", WORDS[5 % WORDS.len()]));
    t.l6.set(format!("label 6: {}", WORDS[6 % WORDS.len()]));
    t.l7.set(format!("label 7: {}", WORDS[7 % WORDS.len()]));
    t.l8.set(format!("label 8: {}", WORDS[8 % WORDS.len()]));
    t.l9.set(format!("label 9: {}", WORDS[9 % WORDS.len()]));
    t.l10.set(format!("label 10: {}", WORDS[10 % WORDS.len()]));
    t.l11.set(format!("label 11: {}", WORDS[11 % WORDS.len()]));
    t.l12.set(format!("label 12: {}", WORDS[12 % WORDS.len()]));
    t.l13.set(format!("label 13: {}", WORDS[13 % WORDS.len()]));
    t.l14.set(format!("label 14: {}", WORDS[14 % WORDS.len()]));
    t.l15.set(format!("label 15: {}", WORDS[15 % WORDS.len()]));
    t.l16.set(format!("label 16: {}", WORDS[16 % WORDS.len()]));
    t.l17.set(format!("label 17: {}", WORDS[17 % WORDS.len()]));
    t.l18.set(format!("label 18: {}", WORDS[18 % WORDS.len()]));
    t.l19.set(format!("label 19: {}", WORDS[19 % WORDS.len()]));
    t.l20.set(format!("label 20: {}", WORDS[20 % WORDS.len()]));
    t.l21.set(format!("label 21: {}", WORDS[21 % WORDS.len()]));
    t.l22.set(format!("label 22: {}", WORDS[22 % WORDS.len()]));
    t.l23.set(format!("label 23: {}", WORDS[23 % WORDS.len()]));
    t.l24.set(format!("label 24: {}", WORDS[24 % WORDS.len()]));
    t.l25.set(format!("label 25: {}", WORDS[25 % WORDS.len()]));
    t.l26.set(format!("label 26: {}", WORDS[26 % WORDS.len()]));
    t.l27.set(format!("label 27: {}", WORDS[27 % WORDS.len()]));
    t.l28.set(format!("label 28: {}", WORDS[28 % WORDS.len()]));
    t.l29.set(format!("label 29: {}", WORDS[29 % WORDS.len()]));
    t.l30.set(format!("label 30: {}", WORDS[30 % WORDS.len()]));
    t.l31.set(format!("label 31: {}", WORDS[31 % WORDS.len()]));
    t.l32.set(format!("label 32: {}", WORDS[32 % WORDS.len()]));
    t.l33.set(format!("label 33: {}", WORDS[33 % WORDS.len()]));
    t.l34.set(format!("label 34: {}", WORDS[34 % WORDS.len()]));
    t.l35.set(format!("label 35: {}", WORDS[35 % WORDS.len()]));
    t.l36.set(format!("label 36: {}", WORDS[36 % WORDS.len()]));
    t.l37.set(format!("label 37: {}", WORDS[37 % WORDS.len()]));
    t.l38.set(format!("label 38: {}", WORDS[38 % WORDS.len()]));
    t.l39.set(format!("label 39: {}", WORDS[39 % WORDS.len()]));
    t.l40.set(format!("label 40: {}", WORDS[40 % WORDS.len()]));
    t.l41.set(format!("label 41: {}", WORDS[41 % WORDS.len()]));
    t.l42.set(format!("label 42: {}", WORDS[42 % WORDS.len()]));
    t.l43.set(format!("label 43: {}", WORDS[43 % WORDS.len()]));
    t.l44.set(format!("label 44: {}", WORDS[44 % WORDS.len()]));
    t.l45.set(format!("label 45: {}", WORDS[45 % WORDS.len()]));
    t.l46.set(format!("label 46: {}", WORDS[46 % WORDS.len()]));
    t.l47.set(format!("label 47: {}", WORDS[47 % WORDS.len()]));
    t.l48.set(format!("label 48: {}", WORDS[48 % WORDS.len()]));
    t.l49.set(format!("label 49: {}", WORDS[49 % WORDS.len()]));
    t.l50.set(format!("label 50: {}", WORDS[50 % WORDS.len()]));
    t.l51.set(format!("label 51: {}", WORDS[51 % WORDS.len()]));
    t.l52.set(format!("label 52: {}", WORDS[52 % WORDS.len()]));
    t.l53.set(format!("label 53: {}", WORDS[53 % WORDS.len()]));
    t.l54.set(format!("label 54: {}", WORDS[54 % WORDS.len()]));
    t.l55.set(format!("label 55: {}", WORDS[55 % WORDS.len()]));
    t.l56.set(format!("label 56: {}", WORDS[56 % WORDS.len()]));
    t.l57.set(format!("label 57: {}", WORDS[57 % WORDS.len()]));
    t.l58.set(format!("label 58: {}", WORDS[58 % WORDS.len()]));
    t.l59.set(format!("label 59: {}", WORDS[59 % WORDS.len()]));
    t.l60.set(format!("label 60: {}", WORDS[60 % WORDS.len()]));
    t.l61.set(format!("label 61: {}", WORDS[61 % WORDS.len()]));
    t.l62.set(format!("label 62: {}", WORDS[62 % WORDS.len()]));
    t.l63.set(format!("label 63: {}", WORDS[63 % WORDS.len()]));
    t.l64.set(format!("label 64: {}", WORDS[64 % WORDS.len()]));
    t.l65.set(format!("label 65: {}", WORDS[65 % WORDS.len()]));
    t.l66.set(format!("label 66: {}", WORDS[66 % WORDS.len()]));
    t.l67.set(format!("label 67: {}", WORDS[67 % WORDS.len()]));
    t.l68.set(format!("label 68: {}", WORDS[68 % WORDS.len()]));
    t.l69.set(format!("label 69: {}", WORDS[69 % WORDS.len()]));
    t.l70.set(format!("label 70: {}", WORDS[70 % WORDS.len()]));
    t.l71.set(format!("label 71: {}", WORDS[71 % WORDS.len()]));
    t.l72.set(format!("label 72: {}", WORDS[72 % WORDS.len()]));
    t.l73.set(format!("label 73: {}", WORDS[73 % WORDS.len()]));
    t.l74.set(format!("label 74: {}", WORDS[74 % WORDS.len()]));
    t.l75.set(format!("label 75: {}", WORDS[75 % WORDS.len()]));
    t.l76.set(format!("label 76: {}", WORDS[76 % WORDS.len()]));
    t.l77.set(format!("label 77: {}", WORDS[77 % WORDS.len()]));
    t.l78.set(format!("label 78: {}", WORDS[78 % WORDS.len()]));
    t.l79.set(format!("label 79: {}", WORDS[79 % WORDS.len()]));
    t.l80.set(format!("label 80: {}", WORDS[80 % WORDS.len()]));
    t.l81.set(format!("label 81: {}", WORDS[81 % WORDS.len()]));
    t.l82.set(format!("label 82: {}", WORDS[82 % WORDS.len()]));
    t.l83.set(format!("label 83: {}", WORDS[83 % WORDS.len()]));
    t.l84.set(format!("label 84: {}", WORDS[84 % WORDS.len()]));
    t.l85.set(format!("label 85: {}", WORDS[85 % WORDS.len()]));
    t.l86.set(format!("label 86: {}", WORDS[86 % WORDS.len()]));
    t.l87.set(format!("label 87: {}", WORDS[87 % WORDS.len()]));
    t.l88.set(format!("label 88: {}", WORDS[88 % WORDS.len()]));
    t.l89.set(format!("label 89: {}", WORDS[89 % WORDS.len()]));
    t.l90.set(format!("label 90: {}", WORDS[90 % WORDS.len()]));
    t.l91.set(format!("label 91: {}", WORDS[91 % WORDS.len()]));
    t.l92.set(format!("label 92: {}", WORDS[92 % WORDS.len()]));
    t.l93.set(format!("label 93: {}", WORDS[93 % WORDS.len()]));
    t.l94.set(format!("label 94: {}", WORDS[94 % WORDS.len()]));
    t.l95.set(format!("label 95: {}", WORDS[95 % WORDS.len()]));
    t.l96.set(format!("label 96: {}", WORDS[96 % WORDS.len()]));
    t.l97.set(format!("label 97: {}", WORDS[97 % WORDS.len()]));
    t.l98.set(format!("label 98: {}", WORDS[98 % WORDS.len()]));
    t.l99.set(format!("label 99: {}", WORDS[99 % WORDS.len()]));
}

fn init_buttons(t: &mut Buttons) {
    t.b1.label = format!("button 1: {}", WORDS[1 % WORDS.len()]);
    t.b2.label = format!("button 2: {}", WORDS[2 % WORDS.len()]);
    t.b3.label = format!("button 3: {}", WORDS[3 % WORDS.len()]);
    t.b4.label = format!("button 4: {}", WORDS[4 % WORDS.len()]);
    t.b5.label = format!("button 5: {}", WORDS[5 % WORDS.len()]);
    t.b6.label = format!("button 6: {}", WORDS[6 % WORDS.len()]);
    t.b7.label = format!("button 7: {}", WORDS[7 % WORDS.len()]);
    t.b8.label = format!("button 8: {}", WORDS[8 % WORDS.len()]);
    t.b9.label = format!("button 9: {}", WORDS[9 % WORDS.len()]);
    t.b10.label = format!("button 10: {}", WORDS[10 % WORDS.len()]);
    t.b11.label = format!("button 11: {}", WORDS[11 % WORDS.len()]);
    t.b12.label = format!("button 12: {}", WORDS[12 % WORDS.len()]);
    t.b13.label = format!("button 13: {}", WORDS[13 % WORDS.len()]);
    t.b14.label = format!("button 14: {}", WORDS[14 % WORDS.len()]);
    t.b15.label = format!("button 15: {}", WORDS[15 % WORDS.len()]);
    t.b16.label = format!("button 16: {}", WORDS[16 % WORDS.len()]);
    t.b17.label = format!("button 17: {}", WORDS[17 % WORDS.len()]);
    t.b18.label = format!("button 18: {}", WORDS[18 % WORDS.len()]);
    t.b19.label = format!("button 19: {}", WORDS[19 % WORDS.len()]);
    t.b20.label = format!("button 20: {}", WORDS[20 % WORDS.len()]);
    t.b21.label = format!("button 21: {}", WORDS[21 % WORDS.len()]);
    t.b22.label = format!("button 22: {}", WORDS[22 % WORDS.len()]);
    t.b23.label = format!("button 23: {}", WORDS[23 % WORDS.len()]);
    t.b24.label = format!("button 24: {}", WORDS[24 % WORDS.len()]);
    t.b25.label = format!("button 25: {}", WORDS[25 % WORDS.len()]);
    t.b26.label = format!("button 26: {}", WORDS[26 % WORDS.len()]);
    t.b27.label = format!("button 27: {}", WORDS[27 % WORDS.len()]);
    t.b28.label = format!("button 28: {}", WORDS[28 % WORDS.len()]);
    t.b29.label = format!("button 29: {}", WORDS[29 % WORDS.len()]);
    t.b30.label = format!("button 30: {}", WORDS[30 % WORDS.len()]);
    t.b31.label = format!("button 31: {}", WORDS[31 % WORDS.len()]);
    t.b32.label = format!("button 32: {}", WORDS[32 % WORDS.len()]);
    t.b33.label = format!("button 33: {}", WORDS[33 % WORDS.len()]);
    t.b34.label = format!("button 34: {}", WORDS[34 % WORDS.len()]);
    t.b35.label = format!("button 35: {}", WORDS[35 % WORDS.len()]);
    t.b36.label = format!("button 36: {}", WORDS[36 % WORDS.len()]);
    t.b37.label = format!("button 37: {}", WORDS[37 % WORDS.len()]);
    t.b38.label = format!("button 38: {}", WORDS[38 % WORDS.len()]);
    t.b39.label = format!("button 39: {}", WORDS[39 % WORDS.len()]);
    t.b40.label = format!("button 40: {}", WORDS[40 % WORDS.len()]);
    t.b41.label = format!("button 41: {}", WORDS[41 % WORDS.len()]);
    t.b42.label = format!("button 42: {}", WORDS[42 % WORDS.len()]);
    t.b43.label = format!("button 43: {}", WORDS[43 % WORDS.len()]);
    t.b44.label = format!("button 44: {}", WORDS[44 % WORDS.len()]);
    t.b45.label = format!("button 45: {}", WORDS[45 % WORDS.len()]);
    t.b46.label = format!("button 46: {}", WORDS[46 % WORDS.len()]);
    t.b47.label = format!("button 47: {}", WORDS[47 % WORDS.len()]);
    t.b48.label = format!("button 48: {}", WORDS[48 % WORDS.len()]);
    t.b49.label = format!("button 49: {}", WORDS[49 % WORDS.len()]);
    t.b50.label = format!("button 50: {}", WORDS[50 % WORDS.len()]);
    t.b51.label = format!("button 51: {}", WORDS[51 % WORDS.len()]);
    t.b52.label = format!("button 52: {}", WORDS[52 % WORDS.len()]);
    t.b53.label = format!("button 53: {}", WORDS[53 % WORDS.len()]);
    t.b54.label = format!("button 54: {}", WORDS[54 % WORDS.len()]);
    t.b55.label = format!("button 55: {}", WORDS[55 % WORDS.len()]);
    t.b56.label = format!("button 56: {}", WORDS[56 % WORDS.len()]);
    t.b57.label = format!("button 57: {}", WORDS[57 % WORDS.len()]);
    t.b58.label = format!("button 58: {}", WORDS[58 % WORDS.len()]);
    t.b59.label = format!("button 59: {}", WORDS[59 % WORDS.len()]);
    t.b60.label = format!("button 60: {}", WORDS[60 % WORDS.len()]);
    t.b61.label = format!("button 61: {}", WORDS[61 % WORDS.len()]);
    t.b62.label = format!("button 62: {}", WORDS[62 % WORDS.len()]);
    t.b63.label = format!("button 63: {}", WORDS[63 % WORDS.len()]);
    t.b64.label = format!("button 64: {}", WORDS[64 % WORDS.len()]);
    t.b65.label = format!("button 65: {}", WORDS[65 % WORDS.len()]);
    t.b66.label = format!("button 66: {}", WORDS[66 % WORDS.len()]);
    t.b67.label = format!("button 67: {}", WORDS[67 % WORDS.len()]);
    t.b68.label = format!("button 68: {}", WORDS[68 % WORDS.len()]);
    t.b69.label = format!("button 69: {}", WORDS[69 % WORDS.len()]);
    t.b70.label = format!("button 70: {}", WORDS[70 % WORDS.len()]);
    t.b71.label = format!("button 71: {}", WORDS[71 % WORDS.len()]);
    t.b72.label = format!("button 72: {}", WORDS[72 % WORDS.len()]);
    t.b73.label = format!("button 73: {}", WORDS[73 % WORDS.len()]);
    t.b74.label = format!("button 74: {}", WORDS[74 % WORDS.len()]);
    t.b75.label = format!("button 75: {}", WORDS[75 % WORDS.len()]);
    t.b76.label = format!("button 76: {}", WORDS[76 % WORDS.len()]);
    t.b77.label = format!("button 77: {}", WORDS[77 % WORDS.len()]);
    t.b78.label = format!("button 78: {}", WORDS[78 % WORDS.len()]);
    t.b79.label = format!("button 79: {}", WORDS[79 % WORDS.len()]);
    t.b80.label = format!("button 80: {}", WORDS[80 % WORDS.len()]);
    t.b81.label = format!("button 81: {}", WORDS[81 % WORDS.len()]);
    t.b82.label = format!("button 82: {}", WORDS[82 % WORDS.len()]);
    t.b83.label = format!("button 83: {}", WORDS[83 % WORDS.len()]);
    t.b84.label = format!("button 84: {}", WORDS[84 % WORDS.len()]);
    t.b85.label = format!("button 85: {}", WORDS[85 % WORDS.len()]);
    t.b86.label = format!("button 86: {}", WORDS[86 % WORDS.len()]);
    t.b87.label = format!("button 87: {}", WORDS[87 % WORDS.len()]);
    t.b88.label = format!("button 88: {}", WORDS[88 % WORDS.len()]);
    t.b89.label = format!("button 89: {}", WORDS[89 % WORDS.len()]);
    t.b90.label = format!("button 90: {}", WORDS[90 % WORDS.len()]);
    t.b91.label = format!("button 91: {}", WORDS[91 % WORDS.len()]);
    t.b92.label = format!("button 92: {}", WORDS[92 % WORDS.len()]);
    t.b93.label = format!("button 93: {}", WORDS[93 % WORDS.len()]);
    t.b94.label = format!("button 94: {}", WORDS[94 % WORDS.len()]);
    t.b95.label = format!("button 95: {}", WORDS[95 % WORDS.len()]);
    t.b96.label = format!("button 96: {}", WORDS[96 % WORDS.len()]);
    t.b97.label = format!("button 97: {}", WORDS[97 % WORDS.len()]);
    t.b98.label = format!("button 98: {}", WORDS[98 % WORDS.len()]);
    t.b99.label = format!("button 99: {}", WORDS[99 % WORDS.len()]);
}

fn init_rows(t: &mut Rows) {
    t.r1.a.set("row 1".to_owned());
    t.r1.b.set(WORDS[1 % WORDS.len()].to_owned());
    t.r2.a.set("row 2".to_owned());
    t.r2.b.set(WORDS[2 % WORDS.len()].to_owned());
    t.r3.a.set("row 3".to_owned());
    t.r3.b.set(WORDS[3 % WORDS.len()].to_owned());
    t.r4.a.set("row 4".to_owned());
    t.r4.b.set(WORDS[4 % WORDS.len()].to_owned());
    t.r5.a.set("row 5".to_owned());
    t.r5.b.set(WORDS[5 % WORDS.len()].to_owned());
    t.r6.a.set("row 6".to_owned());
    t.r6.b.set(WORDS[6 % WORDS.len()].to_owned());
    t.r7.a.set("row 7".to_owned());
    t.r7.b.set(WORDS[7 % WORDS.len()].to_owned());
    t.r8.a.set("row 8".to_owned());
    t.r8.b.set(WORDS[8 % WORDS.len()].to_owned());
    t.r9.a.set("row 9".to_owned());
    t.r9.b.set(WORDS[9 % WORDS.len()].to_owned());
    t.r10.a.set("row 10".to_owned());
    t.r10.b.set(WORDS[10 % WORDS.len()].to_owned());
    t.r11.a.set("row 11".to_owned());
    t.r11.b.set(WORDS[11 % WORDS.len()].to_owned());
    t.r12.a.set("row 12".to_owned());
    t.r12.b.set(WORDS[12 % WORDS.len()].to_owned());
    t.r13.a.set("row 13".to_owned());
    t.r13.b.set(WORDS[13 % WORDS.len()].to_owned());
    t.r14.a.set("row 14".to_owned());
    t.r14.b.set(WORDS[14 % WORDS.len()].to_owned());
    t.r15.a.set("row 15".to_owned());
    t.r15.b.set(WORDS[15 % WORDS.len()].to_owned());
    t.r16.a.set("row 16".to_owned());
    t.r16.b.set(WORDS[16 % WORDS.len()].to_owned());
    t.r17.a.set("row 17".to_owned());
    t.r17.b.set(WORDS[17 % WORDS.len()].to_owned());
    t.r18.a.set("row 18".to_owned());
    t.r18.b.set(WORDS[18 % WORDS.len()].to_owned());
    t.r19.a.set("row 19".to_owned());
    t.r19.b.set(WORDS[19 % WORDS.len()].to_owned());
    t.r20.a.set("row 20".to_owned());
    t.r20.b.set(WORDS[20 % WORDS.len()].to_owned());
    t.r21.a.set("row 21".to_owned());
    t.r21.b.set(WORDS[21 % WORDS.len()].to_owned());
    t.r22.a.set("row 22".to_owned());
    t.r22.b.set(WORDS[22 % WORDS.len()].to_owned());
    t.r23.a.set("row 23".to_owned());
    t.r23.b.set(WORDS[23 % WORDS.len()].to_owned());
    t.r24.a.set("row 24".to_owned());
    t.r24.b.set(WORDS[24 % WORDS.len()].to_owned());
    t.r25.a.set("row 25".to_owned());
    t.r25.b.set(WORDS[25 % WORDS.len()].to_owned());
    t.r26.a.set("row 26".to_owned());
    t.r26.b.set(WORDS[26 % WORDS.len()].to_owned());
    t.r27.a.set("row 27".to_owned());
    t.r27.b.set(WORDS[27 % WORDS.len()].to_owned());
    t.r28.a.set("row 28".to_owned());
    t.r28.b.set(WORDS[28 % WORDS.len()].to_owned());
    t.r29.a.set("row 29".to_owned());
    t.r29.b.set(WORDS[29 % WORDS.len()].to_owned());
    t.r30.a.set("row 30".to_owned());
    t.r30.b.set(WORDS[30 % WORDS.len()].to_owned());
    t.r31.a.set("row 31".to_owned());
    t.r31.b.set(WORDS[31 % WORDS.len()].to_owned());
    t.r32.a.set("row 32".to_owned());
    t.r32.b.set(WORDS[32 % WORDS.len()].to_owned());
    t.r33.a.set("row 33".to_owned());
    t.r33.b.set(WORDS[33 % WORDS.len()].to_owned());
    t.r34.a.set("row 34".to_owned());
    t.r34.b.set(WORDS[34 % WORDS.len()].to_owned());
    t.r35.a.set("row 35".to_owned());
    t.r35.b.set(WORDS[35 % WORDS.len()].to_owned());
    t.r36.a.set("row 36".to_owned());
    t.r36.b.set(WORDS[36 % WORDS.len()].to_owned());
    t.r37.a.set("row 37".to_owned());
    t.r37.b.set(WORDS[37 % WORDS.len()].to_owned());
    t.r38.a.set("row 38".to_owned());
    t.r38.b.set(WORDS[38 % WORDS.len()].to_owned());
    t.r39.a.set("row 39".to_owned());
    t.r39.b.set(WORDS[39 % WORDS.len()].to_owned());
    t.r40.a.set("row 40".to_owned());
    t.r40.b.set(WORDS[40 % WORDS.len()].to_owned());
    t.r41.a.set("row 41".to_owned());
    t.r41.b.set(WORDS[41 % WORDS.len()].to_owned());
    t.r42.a.set("row 42".to_owned());
    t.r42.b.set(WORDS[42 % WORDS.len()].to_owned());
    t.r43.a.set("row 43".to_owned());
    t.r43.b.set(WORDS[43 % WORDS.len()].to_owned());
    t.r44.a.set("row 44".to_owned());
    t.r44.b.set(WORDS[44 % WORDS.len()].to_owned());
    t.r45.a.set("row 45".to_owned());
    t.r45.b.set(WORDS[45 % WORDS.len()].to_owned());
    t.r46.a.set("row 46".to_owned());
    t.r46.b.set(WORDS[46 % WORDS.len()].to_owned());
    t.r47.a.set("row 47".to_owned());
    t.r47.b.set(WORDS[47 % WORDS.len()].to_owned());
    t.r48.a.set("row 48".to_owned());
    t.r48.b.set(WORDS[48 % WORDS.len()].to_owned());
    t.r49.a.set("row 49".to_owned());
    t.r49.b.set(WORDS[49 % WORDS.len()].to_owned());
    t.r50.a.set("row 50".to_owned());
    t.r50.b.set(WORDS[50 % WORDS.len()].to_owned());
    t.r51.a.set("row 51".to_owned());
    t.r51.b.set(WORDS[51 % WORDS.len()].to_owned());
    t.r52.a.set("row 52".to_owned());
    t.r52.b.set(WORDS[52 % WORDS.len()].to_owned());
    t.r53.a.set("row 53".to_owned());
    t.r53.b.set(WORDS[53 % WORDS.len()].to_owned());
    t.r54.a.set("row 54".to_owned());
    t.r54.b.set(WORDS[54 % WORDS.len()].to_owned());
    t.r55.a.set("row 55".to_owned());
    t.r55.b.set(WORDS[55 % WORDS.len()].to_owned());
    t.r56.a.set("row 56".to_owned());
    t.r56.b.set(WORDS[56 % WORDS.len()].to_owned());
    t.r57.a.set("row 57".to_owned());
    t.r57.b.set(WORDS[57 % WORDS.len()].to_owned());
    t.r58.a.set("row 58".to_owned());
    t.r58.b.set(WORDS[58 % WORDS.len()].to_owned());
    t.r59.a.set("row 59".to_owned());
    t.r59.b.set(WORDS[59 % WORDS.len()].to_owned());
    t.r60.a.set("row 60".to_owned());
    t.r60.b.set(WORDS[60 % WORDS.len()].to_owned());
    t.r61.a.set("row 61".to_owned());
    t.r61.b.set(WORDS[61 % WORDS.len()].to_owned());
    t.r62.a.set("row 62".to_owned());
    t.r62.b.set(WORDS[62 % WORDS.len()].to_owned());
    t.r63.a.set("row 63".to_owned());
    t.r63.b.set(WORDS[63 % WORDS.len()].to_owned());
    t.r64.a.set("row 64".to_owned());
    t.r64.b.set(WORDS[64 % WORDS.len()].to_owned());
    t.r65.a.set("row 65".to_owned());
    t.r65.b.set(WORDS[65 % WORDS.len()].to_owned());
    t.r66.a.set("row 66".to_owned());
    t.r66.b.set(WORDS[66 % WORDS.len()].to_owned());
    t.r67.a.set("row 67".to_owned());
    t.r67.b.set(WORDS[67 % WORDS.len()].to_owned());
    t.r68.a.set("row 68".to_owned());
    t.r68.b.set(WORDS[68 % WORDS.len()].to_owned());
    t.r69.a.set("row 69".to_owned());
    t.r69.b.set(WORDS[69 % WORDS.len()].to_owned());
    t.r70.a.set("row 70".to_owned());
    t.r70.b.set(WORDS[70 % WORDS.len()].to_owned());
    t.r71.a.set("row 71".to_owned());
    t.r71.b.set(WORDS[71 % WORDS.len()].to_owned());
    t.r72.a.set("row 72".to_owned());
    t.r72.b.set(WORDS[72 % WORDS.len()].to_owned());
    t.r73.a.set("row 73".to_owned());
    t.r73.b.set(WORDS[73 % WORDS.len()].to_owned());
    t.r74.a.set("row 74".to_owned());
    t.r74.b.set(WORDS[74 % WORDS.len()].to_owned());
    t.r75.a.set("row 75".to_owned());
    t.r75.b.set(WORDS[75 % WORDS.len()].to_owned());
    t.r76.a.set("row 76".to_owned());
    t.r76.b.set(WORDS[76 % WORDS.len()].to_owned());
    t.r77.a.set("row 77".to_owned());
    t.r77.b.set(WORDS[77 % WORDS.len()].to_owned());
    t.r78.a.set("row 78".to_owned());
    t.r78.b.set(WORDS[78 % WORDS.len()].to_owned());
    t.r79.a.set("row 79".to_owned());
    t.r79.b.set(WORDS[79 % WORDS.len()].to_owned());
    t.r80.a.set("row 80".to_owned());
    t.r80.b.set(WORDS[80 % WORDS.len()].to_owned());
    t.r81.a.set("row 81".to_owned());
    t.r81.b.set(WORDS[81 % WORDS.len()].to_owned());
    t.r82.a.set("row 82".to_owned());
    t.r82.b.set(WORDS[82 % WORDS.len()].to_owned());
    t.r83.a.set("row 83".to_owned());
    t.r83.b.set(WORDS[83 % WORDS.len()].to_owned());
    t.r84.a.set("row 84".to_owned());
    t.r84.b.set(WORDS[84 % WORDS.len()].to_owned());
    t.r85.a.set("row 85".to_owned());
    t.r85.b.set(WORDS[85 % WORDS.len()].to_owned());
    t.r86.a.set("row 86".to_owned());
    t.r86.b.set(WORDS[86 % WORDS.len()].to_owned());
    t.r87.a.set("row 87".to_owned());
    t.r87.b.set(WORDS[87 % WORDS.len()].to_owned());
    t.r88.a.set("row 88".to_owned());
    t.r88.b.set(WORDS[88 % WORDS.len()].to_owned());
    t.r89.a.set("row 89".to_owned());
    t.r89.b.set(WORDS[89 % WORDS.len()].to_owned());
    t.r90.a.set("row 90".to_owned());
    t.r90.b.set(WORDS[90 % WORDS.len()].to_owned());
    t.r91.a.set("row 91".to_owned());
    t.r91.b.set(WORDS[91 % WORDS.len()].to_owned());
    t.r92.a.set("row 92".to_owned());
    t.r92.b.set(WORDS[92 % WORDS.len()].to_owned());
    t.r93.a.set("row 93".to_owned());
    t.r93.b.set(WORDS[93 % WORDS.len()].to_owned());
    t.r94.a.set("row 94".to_owned());
    t.r94.b.set(WORDS[94 % WORDS.len()].to_owned());
    t.r95.a.set("row 95".to_owned());
    t.r95.b.set(WORDS[95 % WORDS.len()].to_owned());
    t.r96.a.set("row 96".to_owned());
    t.r96.b.set(WORDS[96 % WORDS.len()].to_owned());
    t.r97.a.set("row 97".to_owned());
    t.r97.b.set(WORDS[97 % WORDS.len()].to_owned());
    t.r98.a.set("row 98".to_owned());
    t.r98.b.set(WORDS[98 % WORDS.len()].to_owned());
    t.r99.a.set("row 99".to_owned());
    t.r99.b.set(WORDS[99 % WORDS.len()].to_owned());
}

fn set_row(t: &mut Rows, two: bool) {
    t.r0.a.set(if two { LONG } else { SHORT }.to_owned());
}

fn set_label(t: &mut Labels, two: bool) {
    t.l0.set(if two { LONG } else { SHORT }.to_owned());
}

fn set_button(t: &mut Buttons, two: bool) {
    t.b0.label = if two { LONG } else { SHORT }.to_owned();
}

fn main() {
    let mut block = BlockMetrics;
    let mut real = FontStack::system().map(FontMetrics::new);
    let face: &mut dyn TextMeasure = match real.as_mut() {
        Some(f) => f,
        None => {
            println!("!! no system font: BlockMetrics, which prices the walk and not the shaping");
            &mut block
        }
    };
    println!("growth: a column of 100 whose first child gains a line, layout a frame, the median of 1000 pairs\n");
    arm::<Labels>(face, "tall", 4000.0, init_labels, set_label, true);
    arm::<Labels>(face, "fold", 600.0, init_labels, set_label, false);
    arm::<Buttons>(face, "buttons", 6000.0, init_buttons, set_button, true);
    arm::<Rows>(face, "rows", 4000.0, init_rows, set_row, true);
}
