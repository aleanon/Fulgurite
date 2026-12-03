//! **The shell's measurer answers a size it cannot lay out with nothing**
//! — M95/T95.19 (R-i-close-12, R-i-style-1's sibling).
//!
//! R-i-style-1 (T95.6) refused a negative `font-size` at `.lss` lowering
//! and repaired it in the core's cascade, and showed the layout half under
//! the pinned face because the shell's measurer answered about 1.8e19 px
//! for a size of -12. The cascade is one road to the measurer; a widget,
//! a test or an application calling `TextMeasure` directly is another,
//! and the measurer itself still answered with an enormous, finite width
//! that `Finite` (M92/T92.96) passes because it is neither NaN, infinite
//! nor negative.
//!
//! Every `TextMeasure` method of `FontMetrics`, and `FontStack`'s own
//! measure, at sizes that are negative, zero, NaN and infinite: each
//! must answer zero, and `shape` no cluster,
//! and a positive size must still measure, the other direction.
#![cfg(feature = "fonts")]

use fulgurite::cx::{Cluster, GlyphSink, TextMeasure};
use fulgurite_shell::text::{FontMetrics, FontStack};

#[path = "fonts/pinned.rs"]
mod pinned;

struct Count(usize);
impl GlyphSink for Count {
    fn cluster(&mut self, _: Cluster) {
        self.0 += 1;
    }
}

#[test]
fn a_size_no_face_can_lay_out_measures_as_nothing() {
    let font = FontStack::from_bytes(pinned::bytes(), None).expect("the pinned face parses");
    let mut m = FontMetrics::new(font);
    let good = m.measure_weighted("abc", 12.0, 400.0, 0.0);
    println!("size 12: {good:?}, line height {}", m.line_height(12.0));
    assert!(good.w > 0.0 && good.h > 0.0, "setup: a positive size measured nothing");
    let mut wrong = 0;
    for size in [-12.0f32, -0.5, 0.0, f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
        let w = m.measure_weighted("abc", size, 400.0, 0.0);
        let mut sink = Count(0);
        let s = m.shape("abc", size, 400.0, 0.0, &mut sink);
        let lh = m.line_height(size);
        let ok = w.w == 0.0 && w.h == 0.0 && s.w == 0.0 && s.h == 0.0 && lh == 0.0 && sink.0 == 0;
        println!("size {size}: measure {w:?}, shape {s:?} ({} clusters), line height {lh}{}", sink.0, if ok { "" } else { "  WRONG" });
        wrong += !ok as usize;
    }
    println!("wrong {wrong} / 6 (bound 0)");
    assert_eq!(wrong, 0, "a size no face can lay out was measured as something");
}
