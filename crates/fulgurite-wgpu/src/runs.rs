//! **The placed-run cache** — M92/T92.82 (R-g-gpu-13).
//!
//! A text run's placements are a function of its text, size, weight, line
//! pitch, look (alignment and, M64/T64.12, decoration) and wrap width, for as long as the painter's
//! generation stands (`TextPaint::generation`'s contract names this use).
//! On a 1080p page of text the painter's `place` was 0.56 ms of a 1.0 ms
//! CPU half, asked again for every run on every frame; this keeps each
//! run's placements across frames and asks only on a miss.
//! `docs/results-gpu.md`, "Placed runs, kept", owns the figures.
//!
//! **Exact by construction**: a hit hands back the placements the painter
//! answered for the same inputs, and the per-glyph walk (`pen_of`, the
//! atlas, the clip) runs on them unchanged. A run whose rect *moves* is
//! still a hit, because the walk adds the rect's origin after placing.
//!
//! **Cleared with the glyph atlas** whenever the painter is replaced or
//! its generation moves, the same rule the atlas follows for its keys.
//! Bounded by count **and by bytes** (M96/T96.11, R-j-gpu-2): once it
//! holds more than [`CAP`] runs or more than [`BUDGET`] bytes, the entries
//! the last frame did not use are dropped at the start of the next. The
//! count alone let one 2,000-character run whose text changed every frame
//! keep 186.8 MB (`docs/results-gpu.md`, "The placed-run cache's bytes").

use fulgurite::style::TextLook;
use fulgurite::text::{Placement, TextPaint};
use std::collections::HashMap;
use std::hash::{Hash, Hasher};

/// Runs held before the entries a frame did not use are dropped.
pub(crate) const CAP: usize = 4096;

/// Bytes held (each entry's map slot, its text and its placements) before
/// the entries a frame did not use are dropped — M96/T96.11 (R-j-gpu-2). **Taken from the arm** (Q3): 4,096
/// entries of a 1080p page's distinct runs hold 6.79 MB, so 8 MiB, the next
/// power of two; for ordinary text the count binds first, and only runs
/// longer than a page's are cut (`docs/results-gpu.md`, "The placed-run
/// cache's bytes"). Past it a frame's own runs are still kept, so a frame
/// larger than the budget places each run once, as below it; the next
/// eviction waits until the cache is twice what that one kept, so such a
/// frame does not walk the map on every frame.
pub const BUDGET: usize = 8 << 20;

struct Entry {
    text: Box<str>,
    size: u32,
    weight: u32,
    line_height: u8,
    look: TextLook,
    max_w: u32,
    // bound: one run's placements; the map of entries is bounded by [`BUDGET`] bytes
    placements: Vec<Placement>,
    /// The frame that last used it.
    used: u64,
}

impl Entry {
    /// What the entry holds on the heap and in the map's slot: the slot
    /// (key and entry), the text, and the placements (kept at their exact
    /// length, `out.clone()`). The map's control bytes and spare slots are
    /// not counted. M96/T96.11's arm reads the sum.
    fn bytes(&self) -> usize {
        core::mem::size_of::<(u64, Entry)>() + self.text.len() + self.placements.capacity() * core::mem::size_of::<Placement>()
    }
}

#[derive(Default)]
pub(crate) struct Runs {
    // bound: [`BUDGET`] bytes and [`CAP`] entries, past either of which
    // `begin_frame` drops what the last frame did not use (M96/T96.11).
    map: HashMap<u64, Entry>,
    /// The sum of every entry's [`Entry::bytes`] — M96/T96.11.
    bytes: usize,
    /// What the last eviction kept, in bytes: the next waits for twice it
    /// when that is above [`BUDGET`].
    kept: usize,
    /// What the last eviction kept, in entries: the next waits for twice
    /// it when that is above [`CAP`] — M97/T97.29 (R-k-gpu-5), the byte
    /// term's hysteresis given to the count term.
    kept_n: usize,
    frame: u64,
    /// `begin_frame`'s walks over the map — M97/T97.29's arm
    /// (R-k-gpu-5, `docs/results-costs-m97d.md`).
    pub(crate) walks: u64,
    /// Every run asked of the painter, for the arm's other side and for
    /// the injection that shows the cache is what a test counts.
    pub(crate) off: bool,
}

impl Runs {
    pub(crate) fn clear(&mut self) {
        self.map.clear();
        self.bytes = 0;
        self.kept = 0;
        self.kept_n = 0;
    }

    /// The bytes the entries hold — M96/T96.11 (R-j-gpu-2), reported as
    /// `AtlasStats::run_bytes`.
    pub(crate) fn bytes(&self) -> usize {
        self.bytes
    }

    /// One frame begins: past [`CAP`] or [`BUDGET`], what the last frame did
    /// not use goes. **Each term waits for twice what the last eviction
    /// kept** when that is above its bound (M97/T97.29, R-k-gpu-5): a page
    /// of more than [`CAP`] distinct runs keeps them all, since the last
    /// frame used every one, and with the count term bare the map stayed
    /// above it and was walked on every frame — 99 walks in 100 frames of
    /// 5,000 runs (`docs/results-costs-m97d.md`).
    pub(crate) fn begin_frame(&mut self) {
        if self.map.len() > CAP.max(2 * self.kept_n) || self.bytes > BUDGET.max(2 * self.kept) {
            let last = self.frame;
            self.walks += 1;
            let mut freed = 0;
            self.map.retain(|_, e| {
                let keep = e.used >= last;
                if !keep {
                    freed += e.bytes();
                }
                keep
            });
            self.bytes -= freed;
            self.kept = self.bytes;
            self.kept_n = self.map.len();
        }
        self.frame += 1;
    }

    /// The run's placements into `out` (cleared first); `true` when the
    /// painter was asked.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn place(
        &mut self,
        paint: &mut (dyn TextPaint + Send + Sync),
        text: &str,
        size: f32,
        weight: f32,
        line_height: u8,
        look: TextLook,
        max_w: f32,
        out: &mut Vec<Placement>,
    ) -> bool {
        out.clear();
        if self.off {
            out.extend_from_slice(paint.place(text, size, weight, line_height, look, max_w).0);
            return true;
        }
        let (size, weight, max_w) = (size.to_bits(), weight.to_bits(), max_w.to_bits());
        let mut h = std::collections::hash_map::DefaultHasher::new();
        text.hash(&mut h);
        (size, weight, line_height, look.bits(), max_w).hash(&mut h);
        let key = h.finish();
        let frame = self.frame;
        if let Some(e) = self.map.get_mut(&key) {
            if &*e.text == text
                && e.size == size
                && e.weight == weight
                && e.line_height == line_height
                && e.look == look
                && e.max_w == max_w
            {
                e.used = frame;
                out.extend_from_slice(&e.placements);
                return false;
            }
        }
        // A miss, or another run under the same hash: asked, and kept in
        // its place.
        let (f, w, m) = (f32::from_bits(size), f32::from_bits(weight), f32::from_bits(max_w));
        out.extend_from_slice(paint.place(text, f, w, line_height, look, m).0);
        let e = Entry { text: text.into(), size, weight, line_height, look, max_w, placements: out.clone(), used: frame };
        self.bytes += e.bytes();
        if let Some(old) = self.map.insert(key, e) {
            self.bytes -= old.bytes();
        }
        true
    }
}

/// **The cache's walks over a page larger than [`CAP`]** — M97/T97.29
/// (R-k-gpu-5). A painter that answers one placement a run, so no device
/// is needed; 5,000 distinct runs drawn as one page for 100 frames.
#[cfg(test)]
mod tests {
    use super::{Runs, CAP};
    use fulgurite::style::TextLook;
    use fulgurite::text::{GlyphKey, Placement, TextPaint};

    // bound: the one placement it is built with; a test's painter.
    struct One(Vec<Placement>);

    impl TextPaint for One {
        fn place(&mut self, _: &str, _: f32, _: f32, _: u8, _: TextLook, _: f32) -> (&[Placement], fulgurite::Size) {
            (&self.0, fulgurite::Size { w: 1.0, h: 1.0 })
        }
        fn coverage(&self, _: GlyphKey, _: &mut dyn FnMut(u32, u32, &[u8])) {}
        fn generation(&self) -> u32 {
            0
        }
    }

    /// (walks, runs placed again after the first frame, entries held).
    pub(super) fn page(runs: usize, frames: u32) -> (u64, u64, usize) {
        let mut paint = One(vec![Placement { key: GlyphKey { px_bits: 0, index: 1, face: 0, phase: 0 }, x: 0.0, y: 0.0, w: 1, h: 1 }]);
        let texts: Vec<String> = (0..runs).map(|k| format!("run {k}")).collect();
        let mut c = Runs::default();
        let mut out = Vec::new();
        let mut again = 0;
        for f in 0..frames {
            c.begin_frame();
            for t in &texts {
                let asked = c.place(&mut paint, t, 12.0, 400.0, 0, TextLook::START, 600.0, &mut out);
                if f > 0 && asked {
                    again += 1;
                }
            }
        }
        (c.walks, again, c.map.len())
    }

    /// The gate: a page past the cap walks the map at most twice in 100
    /// frames, printed beside the bound, and places no run again.
    #[test]
    fn a_page_past_the_cap_walks_the_map_once() {
        let (walks, again, held) = page(5_000, 100);
        println!("5,000 distinct runs (CAP {CAP}) for 100 frames: {walks} walks (bound 2), {again} runs placed again, {held} held");
        assert_eq!(again, 0, "a page past the cap placed {again} runs again");
        assert!(walks <= 2, "a page of 5,000 runs walked the cache's map {walks} times in 100 frames (bound 2)");
    }

    /// The accept direction: pages of 5,000 runs that change every frame
    /// are still evicted, the map never holding more than three pages.
    #[test]
    fn pages_past_the_cap_that_change_are_still_evicted() {
        let mut paint = One(vec![Placement { key: GlyphKey { px_bits: 0, index: 1, face: 0, phase: 0 }, x: 0.0, y: 0.0, w: 1, h: 1 }]);
        let mut c = Runs::default();
        let mut out = Vec::new();
        let mut most = 0;
        for f in 0..40u32 {
            c.begin_frame();
            for k in 0..5_000 {
                c.place(&mut paint, &format!("frame {f} run {k}"), 12.0, 400.0, 0, TextLook::START, 600.0, &mut out);
            }
            most = most.max(c.map.len());
        }
        println!("40 frames of 5,000 new runs: at most {most} entries held (bound 15,000), {} walks", c.walks);
        assert!(most <= 15_000, "the cache held {most} entries of pages that change every frame (bound three pages, 15,000)");
        assert!(c.walks >= 10, "setup: pages that change every frame were walked only {} times", c.walks);
    }
}
