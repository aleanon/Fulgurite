//! What a renderer keeps of the text it draws: glyph coverage, and each
//! run's placements — M50/T50.2 and M92/T92.15.
//!
//! In a module of its own since M92/T92.16: both stores are filled
//! through the core's `fulgurite::text::TextPaint` and name no font
//! library, so the software canvas draws text for any painter, with the
//! shell's fontdue stack compiled in or not.

use fulgurite::style::TextLook;
use fulgurite::text::{GlyphKey, Placement, TextPaint};

/// Glyphs the software canvas blitted, in this process.
static DRAWN: core::sync::atomic::AtomicU64 = core::sync::atomic::AtomicU64::new(0);

/// Count `n` glyphs blitted — the software canvas's call.
pub(crate) fn count_drawn(n: u64) {
    DRAWN.fetch_add(n, core::sync::atomic::Ordering::Relaxed);
}

/// How many glyphs the software canvas has blitted in this process: a
/// count for a test that must assert a raster drew text, whichever
/// painter it drew with. Process-wide, like the stack's own counters
/// (`text::text_counters`, which reports this as `drawn`).
pub fn glyphs_drawn() -> u64 {
    DRAWN.load(core::sync::atomic::Ordering::Relaxed)
}

/// What a software canvas's glyph cache has done — M50/T50.2
/// ([`crate::software::Canvas::glyph_cache_stats`]).
///
/// `uncached` is the number `docs/plan-raster-allocation.md` §5 names as
/// the risk to watch: a glyph drawn straight from the painter because it
/// did not fit, which for the fontdue stack allocates. It must read 0 after warm-up on a real
/// screen; `just grid` and showcase's headless frame print it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CacheStats {
    /// Lookups answered from the cache.
    pub hits: u64,
    /// Lookups that rasterised a glyph and kept it.
    pub misses: u64,
    /// Glyphs rasterised and drawn without being kept: larger than the
    /// arena's per-glyph limit. Allocates, and is never skipped.
    pub uncached: u64,
    /// Times the cache emptied itself to make room.
    pub resets: u64,
    /// Glyphs a band drew straight from the painter because the cache did
    /// not hold them — M92/T92.71 (R-g-text-7): the `uncached` ones, and
    /// every glyph a reset in the middle of a frame dropped after it was
    /// filled. Allocates for the fontdue stack, like `uncached`; it was
    /// counted nowhere, so a frame over the cache's capacity rasterised
    /// glyphs twice and every count but `resets` read 0.
    pub fallbacks: u64,
}

/// The software canvas's coverage cache — M50/T50.2, R8-F1.
///
/// Keyed on the core's `GlyphKey`, which one painter answers with
/// byte-identical coverage for as long as its generation stands
/// (`fulgurite::text::TextPaint`), so a hit is exact rather than
/// approximate. The key carries its subpixel phase (M81/T81.8): a shaped
/// glyph is up to three entries, one per third it lands on
/// (`fulgurite::text::pen_of`), and a `Basic` glyph one, at phase 0. K81b bounds what that costs a real screen
/// (`docs/results-text.md` M81/T81.8). One arena of coverage bytes and an index, both sized
/// **once**, on first use: a lookup that hits never allocates, and a
/// miss allocates only inside the painter (the fontdue stack's does).
///
/// **Bounded, and a miss never drops a glyph** (plan §2.1). When the
/// arena or the index is full the cache empties itself and starts over,
/// which costs re-rasterising what the next frames draw and nothing
/// else. A glyph too large to keep is rasterised and drawn anyway, and
/// counted as `uncached`: a cache that dropped glyphs to keep a zero
/// would be the GPU atlas's defect (M51, R9-F1), on purpose avoided.
pub(crate) struct GlyphCache {
    // bound: fixed-size entries, emptied with the arena when either is
    // full (above).
    index: std::collections::HashMap<GlyphKey, (u32, u16, u16), GlyphHash>,
    // bound: its byte cap: emptied with `index` when either is full (the doc above)
    arena: Vec<u8>,
    stats: CacheStats,
    /// Glyphs the index holds before it resets, and coverage bytes the
    /// arena does — M92/T92.71: the consumer's, by
    /// `Canvas::set_glyph_capacity`, [`GlyphCache::ENTRIES`] and
    /// [`GlyphCache::BYTES`] until set.
    cap: (usize, usize),
    /// The bands' fallbacks ([`CacheStats::fallbacks`]), counted through
    /// the shared `&` the bands hold.
    fallbacks: core::sync::atomic::AtomicU64,
}

impl Default for GlyphCache {
    fn default() -> Self {
        GlyphCache {
            index: std::collections::HashMap::with_hasher(GlyphHash),
            arena: Vec::new(),
            stats: CacheStats::default(),
            cap: (Self::ENTRIES, Self::BYTES),
            fallbacks: core::sync::atomic::AtomicU64::new(0),
        }
    }
}

impl GlyphCache {
    /// Glyphs the index holds before it resets, until a canvas is given
    /// its own capacity.
    pub(crate) const ENTRIES: usize = 4096;
    /// Coverage bytes the arena holds before it resets, until a canvas is
    /// given its own: at 16 px a Latin glyph is about 150 bytes, so this
    /// is several thousand glyphs at body sizes and still dozens at
    /// display sizes.
    pub(crate) const BYTES: usize = 2 << 20;

    /// A glyph larger than this is drawn without being kept, so one huge
    /// glyph cannot empty the cache for everything else: an eighth of the
    /// arena.
    fn max_glyph(&self) -> usize {
        self.cap.1 / 8
    }

    pub(crate) fn stats(&self) -> CacheStats {
        CacheStats { fallbacks: self.fallbacks.load(core::sync::atomic::Ordering::Relaxed), ..self.stats }
    }

    /// Give the cache room for `entries` glyphs and `bytes` of coverage —
    /// emptied, and sized again on its next use (M92/T92.71).
    pub(crate) fn set_capacity(&mut self, entries: usize, bytes: usize) {
        self.cap = (entries.max(1), bytes.max(1));
        // take: a capacity change is a configuration call, not a frame: the arena is sized again on its next use
        self.arena = Vec::new();
        self.index = std::collections::HashMap::with_hasher(GlyphHash);
    }

    /// A band drew a glyph the cache did not hold.
    pub(crate) fn count_fallback(&self) {
        self.fallbacks.fetch_add(1, core::sync::atomic::Ordering::Relaxed);
    }

    /// Forget every glyph: the painter's generation changed, so a kept
    /// key may no longer mean its coverage (M92/T92.16).
    pub(crate) fn clear(&mut self) {
        self.arena.clear();
        self.index.clear();
    }

    /// Make sure glyph `key` is in the cache, asking `paint` for its
    /// coverage if not — the frame thread's half (`TextState::prepare` in
    /// `software.rs`). A glyph too large to keep is counted `uncached` and
    /// left for the band that draws it to ask for.
    #[inline]
    pub(crate) fn fill(&mut self, paint: &dyn TextPaint, key: GlyphKey) {
        if self.index.contains_key(&key) {
            self.stats.hits += 1;
            return;
        }
        self.fill_miss(paint, key);
    }

    /// [`GlyphCache::fill`]'s miss: out of line, so the lookup that hits
    /// on every glyph of a warm frame stays small enough to inline.
    #[cold]
    #[inline(never)]
    fn fill_miss(&mut self, paint: &dyn TextPaint, key: GlyphKey) {
        let (max_glyph, (entries, bytes)) = (self.max_glyph(), self.cap);
        let (arena, index, stats) = (&mut self.arena, &mut self.index, &mut self.stats);
        paint.coverage(key, &mut |w, h, cov| {
            let (w, h) = (w as usize, h as usize);
            let n = w * h;
            if n > max_glyph || w > u16::MAX as usize || h > u16::MAX as usize || cov.len() < n {
                stats.uncached += 1;
                return;
            }
            if arena.capacity() == 0 {
                // First use: size both once. Nothing after this grows either.
                arena.reserve_exact(bytes);
                index.reserve(entries);
            }
            if arena.len() + n > bytes || index.len() >= entries {
                arena.clear();
                index.clear();
                stats.resets += 1;
            }
            let off = arena.len();
            arena.extend_from_slice(&cov[..n]);
            index.insert(key, (off as u32, w as u16, h as u16));
            stats.misses += 1;
        });
    }

    /// Glyph `key`'s coverage and size, if the cache holds it — the
    /// bands' half, through a shared `&`.
    pub(crate) fn get(&self, key: GlyphKey) -> Option<(&[u8], usize, usize)> {
        let &(off, w, h) = self.index.get(&key)?;
        let (off, w, h) = (off as usize, w as usize, h as usize);
        Some((&self.arena[off..off + w * h], w, h))
    }
}

/// What a canvas's kept placements have done — M92/T92.15
/// (`software::Canvas::kept_run_stats`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RunStats {
    /// Runs answered from the store: nothing was laid out.
    pub hits: u64,
    /// Runs laid out and kept.
    pub misses: u64,
    /// Times the store emptied itself.
    pub resets: u64,
    /// Bytes the store holds now: placements, keys and the runs' text.
    pub bytes: usize,
    /// Bytes its buffers keep allocated: [`RunStats::bytes`] counted at
    /// their capacities, with the index at its own (M97/T97.30's arm,
    /// `docs/results-costs-m97d.md`). What a reset does not give back.
    pub held: usize,
}

/// One kept run: its key, and where its placements are.
struct KeptRun {
    /// Range into [`RunStore::texts`].
    text: (u32, u32),
    px: u32,
    weight: u32,
    width: u32,
    line_height: u8,
    /// Its lines' alignment (M63/T63.3) and its decoration (M64/T64.12),
    /// one byte, in the byte the struct's tail had.
    look: TextLook,
    /// Range into [`RunStore::placed`].
    at: (u32, u32),
    /// The next entry whose hash is the same, or `u32::MAX`.
    next: u32,
}

/// **A renderer's placements, kept across rasters** — M92/T92.15
/// (R-g-raster-5; `docs/results-text.md`, "placements are kept").
///
/// A run's placements depend on its text, size, weight, pitch and the
/// width it is laid out in, and on the painter; not on where its rect is.
/// So a run that meets a second damage region, or the next frame's
/// raster, is found here and not laid out again. One arena of placements,
/// one of the runs' text, and an index by a hash of the whole key. **A
/// hit compares the whole key, text included**: a hash that collided
/// would otherwise draw another run's glyphs.
///
/// **Bounded by what a frame shows.** The store empties itself, between
/// rasters and never during one, when it holds more than half as much
/// again as the most bytes one raster has read lately — in this epoch of
/// [`RunStore::EPOCH`] rasters or the last (M97/T97.30) — and more than
/// [`RunStore::FLOOR_BYTES`]. **Bytes, not placements** (M95/T95.25,
/// R-i-shell-3): a run's text and key are kept as well as its
/// placements, and a run that inks nothing (whitespace) places none, so a
/// bound on placements alone let distinct blank runs grow the store
/// without limit (`kept_runs_that_ink_nothing_are_bounded` in
/// `tests/banded.rs`). A screen whose text changes every frame
/// therefore costs one full re-placing per reset, and an unchanged one
/// costs nothing. The canvas owns it; a change of painter, or of the
/// painter's generation, drops it (`Canvas::set_font`).
#[derive(Default)]
pub(crate) struct RunStore {
    // bound: the store's bytes (`begin`, M95/T95.25), which count this
    // index's entries.
    heads: std::collections::HashMap<u64, u32, GlyphHash>,
    // bound: the store's bytes (`begin`, M95/T95.25), which count every kept run's text, key and placements
    runs: Vec<KeptRun>,
    // bound: the store's bytes (`begin`, M95/T95.25), which count every kept run's text, key and placements
    texts: String,
    // bound: the store's bytes (`begin`, M95/T95.25), which count every kept run's text, key and placements
    pub(crate) placed: Vec<Placement>,
    /// Bytes of kept runs read by the raster in progress
    /// ([`RunStore::kept_bytes`]); the most one raster read in this epoch
    /// of [`RunStore::EPOCH`] rasters, and in the epoch before it.
    touched: usize,
    high: usize,
    prev: usize,
    /// Rasters begun in this epoch.
    rasters: u32,
    stats: RunStats,
}

impl RunStore {
    /// Placements the store may hold whatever a raster reads: below this
    /// a reset would save nothing worth a re-placing.
    const FLOOR: usize = 1024;

    /// The bytes per run beyond its placements and text: its `KeptRun` and
    /// its index entry.
    const RUN_BYTES: usize = core::mem::size_of::<KeptRun>() + 12;

    /// [`RunStore::FLOOR`] in bytes: that many placements, with the keys
    /// and text first use reserves room for (`run_miss`).
    const FLOOR_BYTES: usize =
        Self::FLOOR * core::mem::size_of::<Placement>() + Self::FLOOR / 4 * Self::RUN_BYTES + Self::FLOOR * 4;

    /// Rasters in an epoch: **the bound remembers the most one raster read
    /// over the last one to two epochs**, not over the canvas's life
    /// (M97/T97.30, R-k-shell-4, Q7). A screen that rasters its whole
    /// working set at least once an epoch keeps the bound it had; one large
    /// frame is forgotten 256 to 512 rasters later.
    const EPOCH: u32 = 256;

    /// What one kept run holds: its placements, its key and its text.
    const fn kept_bytes(placements: u32, text: u32) -> usize {
        placements as usize * core::mem::size_of::<Placement>() + Self::RUN_BYTES + text as usize
    }

    pub(crate) fn stats(&self) -> RunStats {
        RunStats {
            bytes: self.placed.len() * core::mem::size_of::<Placement>()
                + self.runs.len() * Self::RUN_BYTES
                + self.texts.len(),
            held: self.placed.capacity() * core::mem::size_of::<Placement>()
                + self.runs.capacity() * core::mem::size_of::<KeptRun>()
                + self.heads.capacity() * 12
                + self.texts.capacity(),
            ..self.stats
        }
    }

    /// Before a raster's runs are asked for: the one moment the store may
    /// empty itself, since a raster's runs index into it.
    ///
    /// **The bound decays** (M97/T97.30, R-k-shell-4, Q7): it is half as
    /// much again as the most one raster read in this epoch or the last
    /// ([`RunStore::EPOCH`]), where it was the most any raster had ever
    /// read, so one frame of a 200,000-character run kept 5 MB of runs and
    /// 9 MB of buffers for good under a screen of small labels
    /// (`docs/results-costs-m97d.md`). **And a reset gives capacity back**
    /// when its buffers keep more than four times the bound: they are
    /// shrunk to what first use reserves, so a store that grew for one frame
    /// does not keep that frame's buffers. A store whose buffers grew to its
    /// own bound never shrinks, so a steady screen allocates nothing
    /// (`tests/alloc_gate.rs`).
    pub(crate) fn begin(&mut self) {
        self.high = self.high.max(self.touched);
        self.touched = 0;
        self.rasters += 1;
        if self.rasters >= Self::EPOCH {
            self.prev = self.high;
            self.high = 0;
            self.rasters = 0;
        }
        let seen = self.high.max(self.prev);
        let bound = Self::FLOOR_BYTES.max(seen + seen / 2);
        if self.stats().bytes > bound {
            self.clear();
            self.stats.resets += 1;
            if self.stats().held > 4 * bound {
                self.placed.shrink_to(Self::FLOOR * 2);
                self.runs.shrink_to(Self::FLOOR / 4);
                self.heads.shrink_to(Self::FLOOR / 4);
                self.texts.shrink_to(Self::FLOOR * 4);
            }
        }
    }

    /// Forget every run: the painter's generation changed, so a kept run
    /// may no longer be what it would lay out (M92/T92.16).
    pub(crate) fn clear(&mut self) {
        self.heads.clear();
        self.runs.clear();
        self.texts.clear();
        self.placed.clear();
    }

    /// Forget how much a raster has read: the surface changed size, and
    /// the bound follows what the new one shows.
    pub(crate) fn resized(&mut self) {
        self.high = 0;
        self.prev = 0;
        self.rasters = 0;
        self.touched = 0;
    }

    fn hash(text: &str, px: u32, weight: u32, width: u32, line_height: u8, look: TextLook) -> u64 {
        use std::hash::Hasher;
        let mut h = GlyphHasher(0);
        h.write_u32(px);
        h.write_u32(weight);
        h.write_u32(width);
        h.write_u8(line_height);
        h.write_u8(look.bits());
        let mut chunks = text.as_bytes().chunks_exact(8);
        for c in &mut chunks {
            h.write_u64(u64::from_le_bytes([c[0], c[1], c[2], c[3], c[4], c[5], c[6], c[7]]));
        }
        for b in chunks.remainder() {
            h.write_u8(*b);
        }
        h.write_u32(text.len() as u32);
        h.finish()
    }

    /// The range of [`RunStore::placed`] holding this run's placements,
    /// asking `paint` to lay the run out only if the store does not hold
    /// it. The painter's placements are its own until its next call, so
    /// they are copied here: this is the copy `TextPaint::place` names.
    ///
    /// **Keyed on the alignment and the decoration too** (M63/T63.3,
    /// M64/T64.12): the first moves every line of a run whose text, size and
    /// width did not change, the second adds a placement to each, so a kept
    /// run found without them would draw a restyled label as it was.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn run(
        &mut self,
        paint: &mut dyn TextPaint,
        text: &str,
        px: f32,
        weight: f32,
        line_height: u8,
        look: TextLook,
        width: f32,
    ) -> (u32, u32) {
        let (pxb, wb, widthb) = (px.to_bits(), weight.to_bits(), width.to_bits());
        let hash = Self::hash(text, pxb, wb, widthb, line_height, look);
        let head = self.heads.get(&hash).copied().unwrap_or(u32::MAX);
        let mut i = head;
        while let Some(r) = self.runs.get(i as usize) {
            if r.px == pxb
                && r.weight == wb
                && r.width == widthb
                && r.line_height == line_height
                && r.look == look
                && self.texts.get(r.text.0 as usize..r.text.1 as usize) == Some(text)
            {
                self.stats.hits += 1;
                self.touched += Self::kept_bytes(r.at.1 - r.at.0, r.text.1 - r.text.0);
                return r.at;
            }
            i = r.next;
        }
        self.run_miss(paint, text, px, weight, line_height, look, width, hash, head)
    }

    /// [`RunStore::run`]'s miss: the run is laid out and kept. Out of
    /// line and cold, so the lookup a kept run takes stays small.
    #[cold]
    #[inline(never)]
    #[allow(clippy::too_many_arguments)]
    fn run_miss(
        &mut self,
        paint: &mut dyn TextPaint,
        text: &str,
        px: f32,
        weight: f32,
        line_height: u8,
        look: TextLook,
        width: f32,
        hash: u64,
        head: u32,
    ) -> (u32, u32) {
        let (pxb, wb, widthb) = (px.to_bits(), weight.to_bits(), width.to_bits());
        let (placed, _) = paint.place(text, px, weight, line_height, look, width);
        if self.placed.capacity() == 0 {
            // First use: room for what the floor lets the store hold, so a
            // small screen whose text changes never grows it again. A
            // larger one grows to half as much again as its fullest raster
            // and stops (`tests/alloc_gate.rs`).
            self.placed.reserve(Self::FLOOR * 2);
            self.runs.reserve(Self::FLOOR / 4);
            self.heads.reserve(Self::FLOOR / 4);
            self.texts.reserve(Self::FLOOR * 4);
        }
        let at = (self.placed.len() as u32, (self.placed.len() + placed.len()) as u32);
        self.placed.extend_from_slice(placed);
        let t = (self.texts.len() as u32, (self.texts.len() + text.len()) as u32);
        self.texts.push_str(text);
        self.heads.insert(hash, self.runs.len() as u32);
        self.runs.push(KeptRun { text: t, px: pxb, weight: wb, width: widthb, line_height, look, at, next: head });
        self.stats.misses += 1;
        self.touched += Self::kept_bytes(at.1 - at.0, t.1 - t.0);
        at
    }
}

/// A hasher for a glyph key: four small integers, so a multiply-and-fold
/// rather than SipHash, whose resistance to chosen keys buys nothing for
/// keys the painter itself produced.
#[derive(Clone, Copy, Default)]
pub(crate) struct GlyphHash;

impl std::hash::BuildHasher for GlyphHash {
    type Hasher = GlyphHasher;
    fn build_hasher(&self) -> GlyphHasher {
        GlyphHasher(0)
    }
}

pub(crate) struct GlyphHasher(u64);

impl std::hash::Hasher for GlyphHasher {
    fn finish(&self) -> u64 {
        self.0
    }
    fn write(&mut self, bytes: &[u8]) {
        for b in bytes {
            self.write_u64(*b as u64);
        }
    }
    fn write_u8(&mut self, v: u8) {
        self.write_u64(v as u64);
    }
    fn write_u16(&mut self, v: u16) {
        self.write_u64(v as u64);
    }
    fn write_u32(&mut self, v: u32) {
        self.write_u64(v as u64);
    }
    fn write_u64(&mut self, v: u64) {
        self.0 = (self.0.rotate_left(5) ^ v).wrapping_mul(0x51_7c_c1_b7_27_22_0a_95);
    }
}

