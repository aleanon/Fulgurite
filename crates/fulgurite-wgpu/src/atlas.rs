//! A shelf-packed texture atlas, and the reason the GPU path has one.
//!
//! Text is the expensive half of a GPU backend, and it is expensive for
//! one reason: a glyph is a bitmap, and uploading it per frame is worse
//! than the software renderer's problem, not better. The atlas is what
//! turns "rasterise every glyph every frame" into "rasterise every glyph
//! once" — a run is placed through the painter (`TextPaint`) and its
//! placements kept across frames (`runs.rs`, M92/T92.82), and a glyph is
//! rasterised only on a miss. The renderer keeps three of these: glyphs,
//! path masks (their own since M92/T92.82; the glyph atlas held them from
//! M82/T82.6), rasterised by the software canvas's `rasterize_path` on a
//! miss and keyed by [`crate::MaskKey`], and images.
//!
//! **Shelves, not a general packer.** Glyphs at one size are all about
//! one height, so a row-based packer wastes almost nothing on the input
//! this actually gets, and it is thirty lines instead of three hundred.
//! An application whose atlas fills is handled by [`Atlas::reset`] and a
//! rebuild of the frame, not by a better packer — and one whose frame
//! does not fit an *empty* atlas by a larger one, which the renderer
//! makes (M51/T51.1; the packer is not what ran out, `docs/results-gpu.md`
//! §4).

use std::collections::HashMap;
use std::hash::Hash;

/// Where one entry sits, in texels.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Slot {
    pub x: u32,
    pub y: u32,
    pub w: u32,
    pub h: u32,
}

impl Slot {
    /// The entry's uv rect in an atlas of `size` texels square.
    pub fn uv(&self, size: u32) -> [f32; 4] {
        let s = size as f32;
        [self.x as f32 / s, self.y as f32 / s, (self.x + self.w) as f32 / s, (self.y + self.h) as f32 / s]
    }
}

/// A square atlas of `size` texels, packed in shelves.
pub struct Atlas<K> {
    size: u32,
    /// Top of the shelf being filled, and its height.
    shelf_y: u32,
    shelf_h: u32,
    /// Next free x on that shelf.
    pen: u32,
    /// The draw in progress, by count ([`Atlas::begin_draw`]); each entry
    /// keeps the last draw that used it (M98/T98.26).
    drawn: u32,
    // bound: fixed-size entries, at most one a packed slot, so the atlas's
    // texels; emptied by `reset`.
    map: HashMap<K, (Slot, u32)>,
}

/// One texel of gutter between entries, never written.
///
/// The sampler is `Nearest`. A glyph is drawn at its bitmap's size, on
/// whole pixels, so its uv lands on texel centres. **An image is not**:
/// drawn scaled or at a fractional rect, an interpolated uv's edge pixel
/// fell a hair outside its slot on the RTX 4070, into this gutter --
/// transparent on a fresh texture -- so an image's edge column depended on
/// where its slot was (R-i-gpu-1, `docs/results-review-7536906f.md`).
/// Since M95/T95.21 the shader reads an image's texel by index, from the
/// slot's origin and size, and discards a pixel whose index is outside
/// the image, so no image read reaches the gutter. This said "every uv
/// lands on a texel centre, so nothing should bleed" until M95/T95.19. The
/// gutter stays: a bitmap abutting its neighbour is the kind of thing that
/// goes wrong on one driver and not another, and a texel per entry is not
/// a cost worth arguing about.
const GUTTER: u32 = 1;

impl<K: Eq + Hash> Atlas<K> {
    pub fn new(size: u32) -> Self {
        Atlas { size, shelf_y: 0, shelf_h: 0, pen: 0, drawn: 0, map: HashMap::new() }
    }

    pub fn size(&self) -> u32 {
        self.size
    }

    pub fn len(&self) -> usize {
        self.map.len()
    }

    pub fn is_empty(&self) -> bool {
        self.map.is_empty()
    }

    pub fn get(&self, key: &K) -> Option<Slot> {
        self.map.get(key).map(|e| e.0)
    }

    /// [`Atlas::get`], and mark the entry used by the draw in progress —
    /// M98/T98.26 (R-m-gpu-2): what [`Atlas::texels_drawn`] counts. The
    /// glyph and path atlases look their entries up through this.
    pub fn use_slot(&mut self, key: &K) -> Option<Slot> {
        let now = self.drawn;
        self.map.get_mut(key).map(|e| {
            e.1 = now;
            e.0
        })
    }

    /// A new draw begins: entries it uses (or inserts) are its own, and
    /// [`Atlas::texels_drawn`] counts those (M98/T98.26).
    pub fn begin_draw(&mut self) {
        self.drawn = self.drawn.wrapping_add(1);
    }

    /// The texels, gutter included, of the entries the draw in progress
    /// used or inserted — **what is live on screen** after a draw of the
    /// whole surface, however much more the atlas holds (M98/T98.26).
    /// A walk over every entry: the renderer asks only of an atlas larger
    /// than its start.
    pub fn texels_drawn(&self) -> u64 {
        let now = self.drawn;
        self.map
            .values()
            .filter(|e| e.1 == now)
            .map(|e| (e.0.w + GUTTER) as u64 * (e.0.h + GUTTER) as u64)
            .sum()
    }

    /// The texels held by entries whose key satisfies `keep` — how the
    /// renderer measures what path masks take of their atlas (M82/T82.6,
    /// K82d; the glyph atlas they shared until M92/T92.82). Counted from
    /// the entries, so a reset needs no bookkeeping to forget them.
    pub fn texels_where(&self, keep: impl Fn(&K) -> bool) -> u64 {
        self.map.iter().filter(|(k, _)| keep(k)).map(|(_, e)| e.0.w as u64 * e.0.h as u64).sum()
    }

    /// Forget everything. The caller must re-upload whatever it still
    /// needs; nothing here holds pixels.
    pub fn reset(&mut self) {
        self.map.clear();
        self.shelf_y = 0;
        self.shelf_h = 0;
        self.pen = 0;
    }

    /// Reserve `w` x `h` for `key`. `None` means the atlas is full —
    /// which the caller answers with [`Atlas::reset`] and a retry, then
    /// with a larger atlas, and drops a glyph only at the device's texture
    /// limit, where it counts the drop (M51/T51.1; until then this said a
    /// glyph was never dropped, and one was, silently). A zero `w` or `h`
    /// is `None` too, so a caller asks about an empty bitmap before it
    /// asks here: `glyphs()` draws it as nothing (M97/T97.17, R-k-gpu-1).
    pub fn insert(&mut self, key: K, w: u32, h: u32) -> Option<Slot> {
        if w == 0 || h == 0 || w > self.size || h > self.size {
            return None;
        }
        if self.pen + w > self.size {
            // Next shelf.
            self.shelf_y += self.shelf_h + GUTTER;
            self.shelf_h = 0;
            self.pen = 0;
        }
        if self.shelf_y + h > self.size {
            return None;
        }
        let slot = Slot { x: self.pen, y: self.shelf_y, w, h };
        self.pen += w + GUTTER;
        self.shelf_h = self.shelf_h.max(h);
        self.map.insert(key, (slot, self.drawn));
        Some(slot)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn entries_do_not_overlap_and_stay_inside() {
        let mut a: Atlas<u32> = Atlas::new(64);
        let mut slots = Vec::new();
        let mut k = 0;
        // Ragged sizes, so shelves are not all the same height.
        while let Some(s) = a.insert(k, 7 + (k % 5), 9 + (k % 3)) {
            assert!(s.x + s.w <= 64 && s.y + s.h <= 64, "escaped the atlas: {s:?}");
            slots.push(s);
            k += 1;
            if k > 100 {
                break;
            }
        }
        assert!(slots.len() > 20, "packed only {}", slots.len());
        for (i, a) in slots.iter().enumerate() {
            for b in &slots[i + 1..] {
                let disjoint = a.x + a.w <= b.x
                    || b.x + b.w <= a.x
                    || a.y + a.h <= b.y
                    || b.y + b.h <= a.y;
                assert!(disjoint, "{a:?} overlaps {b:?}");
            }
        }
    }

    #[test]
    fn a_full_atlas_refuses_rather_than_wrapping() {
        let mut a: Atlas<u32> = Atlas::new(16);
        assert!(a.insert(0, 16, 16).is_some());
        assert!(a.insert(1, 4, 4).is_none(), "there is no room and none must be invented");
        a.reset();
        assert!(a.insert(2, 4, 4).is_some(), "a reset atlas takes entries again");
        assert!(a.get(&0).is_none(), "and has forgotten the old ones");
    }

    /// M98/T98.26: a draw counts the entries it used or inserted, gutter
    /// included, and none it did not.
    #[test]
    fn a_draw_counts_only_the_entries_it_used() {
        let mut a: Atlas<u32> = Atlas::new(64);
        a.insert(0, 7, 3);
        a.insert(1, 4, 4);
        assert_eq!(a.texels_drawn(), 8 * 4 + 5 * 5, "the inserting draw uses both");
        a.begin_draw();
        assert_eq!(a.texels_drawn(), 0, "a new draw has used nothing");
        assert_eq!(a.use_slot(&1).map(|s| (s.w, s.h)), Some((4, 4)));
        a.insert(2, 2, 9);
        assert_eq!(a.texels_drawn(), 5 * 5 + 3 * 10, "the entry it used and the one it inserted");
        assert!(a.get(&0).is_some() && a.texels_drawn() == 55, "`get` marks nothing");
    }

    #[test]
    fn an_entry_larger_than_the_atlas_is_refused_not_clamped() {
        let mut a: Atlas<u32> = Atlas::new(16);
        assert!(a.insert(0, 17, 4).is_none());
        assert!(a.insert(1, 4, 0).is_none(), "a zero dimension has nothing to store");
    }
}
