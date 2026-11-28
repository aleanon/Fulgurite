//! Shapes and baselines for the benchmarks.
//!
//! The `DynWidget` arm is the §10 control: a naive `Box<dyn Widget>`
//! tree over the same shapes and the same layout math. The framework arm
//! is now recursive descent over the derived `Widget` impls
//! (`docs/results-traversal.md`).

pub mod fwd;

use fulgurite_widgets::ops::{Fixed, Label, Spacer};
use fulgurite::{Constraints, Point, Size, StaticTree};

// ---- static arm shapes -----------------------------------------------------

/// 10 nodes exactly (1 + 9 leaves).
#[derive(StaticTree, Default)]
#[widget(row, spacing = 2.0)]
pub struct Ten {
    pub l1: Label,
    pub f1: Fixed,
    pub s1: Spacer,
    pub l2: Label,
    pub f2: Fixed,
    pub l3: Label,
    pub f3: Fixed,
    pub s2: Spacer,
    pub l4: Label,
}

/// 5 nodes: a list-row shape (icon, name, filler, detail).
#[derive(StaticTree, Default)]
#[widget(row, spacing = 4.0)]
pub struct Item {
    pub icon: Fixed,
    pub name: Label,
    pub gap: Spacer,
    pub size: Label,
}

/// 22 nodes: title + 4 items. The repeated unit for the big trees.
#[derive(StaticTree, Default)]
#[widget(column, spacing = 2.0)]
pub struct Card {
    pub title: Label,
    pub r1: Item,
    pub r2: Item,
    pub r3: Item,
    pub r4: Item,
}

/// 90 nodes, fully const: nesting depth check for the derive.
#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
pub struct Block {
    pub title: Label,
    pub c1: Card,
    pub c2: Card,
    pub c3: Card,
    pub c4: Card,
}

// ---- dyn arm: the naive recursive-descent OOP tree -------------------------
//
// The §10 control, implementing the *same* layout model as the framework
// (iced's `Length`: Fixed / Shrink / Fill), so geometry equivalence is a
// meaningful oracle. What it does not have is the framework's const
// tables, compile-time node counts or zero allocation — it is a
// `Box<dyn>` tree built at runtime, which is the point of the contrast.

#[derive(Clone, Copy, PartialEq)]
pub enum DLen {
    Fixed(f32),
    Shrink,
    Fill(u16),
}

impl DLen {
    fn portion(&self) -> u16 {
        match self {
            DLen::Fill(k) => *k,
            _ => 0,
        }
    }
    fn is_fill(&self) -> bool {
        matches!(self, DLen::Fill(_))
    }
}

pub trait DynWidget {
    fn layout(&mut self, c: Constraints) -> Size;
    fn place(&mut self, at: Point);
    fn paint(&self, out: &mut u64);
    fn size_of(&self) -> Size;
    fn len_w(&self) -> DLen;
    fn len_h(&self) -> DLen;
    /// Overwrite the cross extent when a container stretches this child.
    fn stretch_cross(&mut self, cross: f32, horizontal: bool);

    /// Append `(size, pos)` for this node and its subtree, in DFS
    /// pre-order — the same order the static arm's `NodeState` array is
    /// in, so the two can be compared node for node.
    ///
    /// The oracle built a per-node vector on the static side and then
    /// compared four scalars from it, while its module doc claimed
    /// "every node's size and position must agree exactly". The dyn side
    /// tracked `pos` and reported it nowhere, so `place` was dead code
    /// (`docs/plan-review-fixes.md` F6.10).
    fn collect(&self, out: &mut Vec<(Size, Point)>);
}

#[inline]
fn fold(out: &mut u64, v: u64) {
    *out = out.wrapping_mul(0x9E37_79B9_7F4A_7C15).wrapping_add(v);
}

fn resolve(c: Constraints, w: DLen, h: DLen, content: Size) -> Size {
    let ww = match w {
        DLen::Fixed(v) => v,
        DLen::Shrink => content.w,
        DLen::Fill(_) => c.max_w,
    };
    let hh = match h {
        DLen::Fixed(v) => v,
        DLen::Shrink => content.h,
        DLen::Fill(_) => c.max_h,
    };
    Size { w: ww.clamp(c.min_w, c.max_w), h: hh.clamp(c.min_h, c.max_h) }
}

pub struct DBox {
    pub children: Vec<Box<dyn DynWidget>>,
    pub spacing: f32,
    pub horizontal: bool,
    pub size: Size,
    pub pos: Point,
}

impl DBox {
    fn main(&self, s: Size) -> f32 {
        if self.horizontal { s.w } else { s.h }
    }
    fn cross(&self, s: Size) -> f32 {
        if self.horizontal { s.h } else { s.w }
    }
    fn child_len(&self, c: &dyn DynWidget) -> DLen {
        if self.horizontal { c.len_w() } else { c.len_h() }
    }
    fn child_cross_len(&self, c: &dyn DynWidget) -> DLen {
        if self.horizontal { c.len_h() } else { c.len_w() }
    }
}

impl DynWidget for DBox {
    fn collect(&self, out: &mut Vec<(Size, Point)>) {
        out.push((self.size, self.pos));
        for c in &self.children {
            c.collect(out);
        }
    }

    fn stretch_cross(&mut self, cross: f32, horizontal: bool) {
        if horizontal {
            self.size.h = cross;
        } else {
            self.size.w = cross;
        }
    }

    fn layout(&mut self, c: Constraints) -> Size {
        let n = self.children.len();
        let gaps = if n > 1 { self.spacing * (n - 1) as f32 } else { 0.0 };
        let avail_main = if self.horizontal { c.max_w } else { c.max_h };

        // Scan 1: non-fill children.
        let mut used = gaps;
        let mut cross = 0.0f32;
        let mut portions: u32 = 0;
        for k in 0..n {
            let l = self.child_len(self.children[k].as_ref());
            if l.is_fill() {
                portions += l.portion() as u32;
                continue;
            }
            let rem = (avail_main - used).max(0.0);
            let cc = if self.horizontal {
                Constraints { min_w: 0.0, max_w: rem, min_h: 0.0, max_h: c.max_h }
            } else {
                Constraints { min_w: 0.0, max_w: c.max_w, min_h: 0.0, max_h: rem }
            };
            let s = self.children[k].layout(cc);
            used += self.main(s);
            // A cross-stretched child conforms to the container; it does
            // not define the container's cross size.
            if !self.child_cross_len(self.children[k].as_ref()).is_fill() {
                cross = cross.max(self.cross(s));
            }
        }

        // Scan 2: fills share the remainder.
        let free = (avail_main - used).max(0.0);
        for k in 0..n {
            let l = self.child_len(self.children[k].as_ref());
            if !l.is_fill() {
                continue;
            }
            let share =
                if portions == 0 { 0.0 } else { free * l.portion() as f32 / portions as f32 };
            let cc = if self.horizontal {
                Constraints { min_w: share, max_w: share, min_h: 0.0, max_h: c.max_h }
            } else {
                Constraints { min_w: 0.0, max_w: c.max_w, min_h: share, max_h: share }
            };
            let s = self.children[k].layout(cc);
            used += self.main(s);
            if !self.child_cross_len(self.children[k].as_ref()).is_fill() {
                cross = cross.max(self.cross(s));
            }
        }

        let content =
            if self.horizontal { Size { w: used, h: cross } } else { Size { w: cross, h: used } };
        self.size = resolve(c, self.len_w(), self.len_h(), content);
        self.size
    }

    fn place(&mut self, at: Point) {
        self.pos = at;
        let cross_extent = self.cross(self.size);
        let horizontal = self.horizontal;
        let spacing = self.spacing;
        let mut cur = at;
        for ch in &mut self.children {
            // Stretch cross-fill children to the settled extent, as the
            // framework's `place` does.
            let cl = if horizontal { ch.len_h() } else { ch.len_w() };
            if cl.is_fill() {
                ch.stretch_cross(cross_extent, horizontal);
            }
            ch.place(cur);
            let s = ch.size_of();
            cur = if horizontal {
                Point { x: cur.x + s.w + spacing, y: cur.y }
            } else {
                Point { x: cur.x, y: cur.y + s.h + spacing }
            };
        }
    }

    fn paint(&self, out: &mut u64) {
        fold(out, 0);
        fold(out, self.size.w.to_bits() as u64 ^ ((self.size.h.to_bits() as u64) << 32));
        fold(out, self.pos.x.to_bits() as u64 ^ ((self.pos.y.to_bits() as u64) << 32));
        for ch in &self.children {
            ch.paint(out);
        }
    }

    fn size_of(&self) -> Size {
        self.size
    }
    fn len_w(&self) -> DLen {
        DLen::Fill(1)
    }
    fn len_h(&self) -> DLen {
        DLen::Shrink
    }
}

pub struct DLabel {
    pub text: &'static str,
    pub size: Size,
    pub pos: Point,
}

impl DynWidget for DLabel {
    fn collect(&self, out: &mut Vec<(Size, Point)>) {
        out.push((self.size, self.pos));
    }

    fn stretch_cross(&mut self, cross: f32, horizontal: bool) {
        if horizontal {
            self.size.h = cross;
        } else {
            self.size.w = cross;
        }
    }

    fn layout(&mut self, c: Constraints) -> Size {
        let content = Size { w: 8.0 * self.text.len() as f32, h: 16.0 };
        self.size = resolve(c, DLen::Shrink, DLen::Shrink, content);
        self.size
    }
    fn place(&mut self, at: Point) {
        self.pos = at;
    }
    fn paint(&self, out: &mut u64) {
        fold(out, 1);
        fold(out, self.size.w.to_bits() as u64 ^ ((self.size.h.to_bits() as u64) << 32));
        fold(out, self.pos.x.to_bits() as u64 ^ ((self.pos.y.to_bits() as u64) << 32));
        for &b in self.text.as_bytes() {
            fold(out, b as u64);
        }
    }
    fn size_of(&self) -> Size {
        self.size
    }
    fn len_w(&self) -> DLen {
        DLen::Shrink
    }
    fn len_h(&self) -> DLen {
        DLen::Shrink
    }
}

pub struct DFixed {
    pub w: f32,
    pub h: f32,
    pub size: Size,
    pub pos: Point,
}

impl DynWidget for DFixed {
    fn collect(&self, out: &mut Vec<(Size, Point)>) {
        out.push((self.size, self.pos));
    }

    fn stretch_cross(&mut self, cross: f32, horizontal: bool) {
        if horizontal {
            self.size.h = cross;
        } else {
            self.size.w = cross;
        }
    }

    fn layout(&mut self, c: Constraints) -> Size {
        self.size = resolve(c, DLen::Shrink, DLen::Shrink, Size { w: self.w, h: self.h });
        self.size
    }
    fn place(&mut self, at: Point) {
        self.pos = at;
    }
    fn paint(&self, out: &mut u64) {
        fold(out, 2);
        fold(out, self.size.w.to_bits() as u64 ^ ((self.size.h.to_bits() as u64) << 32));
        fold(out, self.pos.x.to_bits() as u64 ^ ((self.pos.y.to_bits() as u64) << 32));
        fold(out, self.w.to_bits() as u64 ^ self.h.to_bits() as u64);
    }
    fn size_of(&self) -> Size {
        self.size
    }
    fn len_w(&self) -> DLen {
        DLen::Shrink
    }
    fn len_h(&self) -> DLen {
        DLen::Shrink
    }
}

pub struct DSpacer {
    pub size: Size,
    pub pos: Point,
}

impl DynWidget for DSpacer {
    fn collect(&self, out: &mut Vec<(Size, Point)>) {
        out.push((self.size, self.pos));
    }

    fn stretch_cross(&mut self, cross: f32, horizontal: bool) {
        if horizontal {
            self.size.h = cross;
        } else {
            self.size.w = cross;
        }
    }

    fn layout(&mut self, c: Constraints) -> Size {
        self.size = resolve(c, DLen::Fill(1), DLen::Fill(1), Size::default());
        self.size
    }
    fn place(&mut self, at: Point) {
        self.pos = at;
    }
    fn paint(&self, out: &mut u64) {
        fold(out, 3);
        fold(out, self.size.w.to_bits() as u64 ^ ((self.size.h.to_bits() as u64) << 32));
        fold(out, self.pos.x.to_bits() as u64 ^ ((self.pos.y.to_bits() as u64) << 32));
    }
    fn size_of(&self) -> Size {
        self.size
    }
    fn len_w(&self) -> DLen {
        DLen::Fill(1)
    }
    fn len_h(&self) -> DLen {
        DLen::Fill(1)
    }
}

// ---- dyn shape builders (mirror the static shapes exactly) -----------------

pub fn d_label() -> Box<dyn DynWidget> {
    d_label_of("")
}

/// A label that says something. The benches' shapes are all empty labels
/// (`d_label`), which is what they time; the oracle in
/// `tests/equivalence.rs` needs text, or the width half of this arm's
/// label measure is only ever compared at zero (M91, R-l-19).
///
/// **This arm does not wrap.** A text passed here must fit the width its
/// container offers, which the oracle asserts.
pub fn d_label_of(text: &'static str) -> Box<dyn DynWidget> {
    Box::new(DLabel { text, size: Size::default(), pos: Point::default() })
}

pub fn d_fixed() -> Box<dyn DynWidget> {
    Box::new(DFixed { w: 24.0, h: 24.0, size: Size::default(), pos: Point::default() })
}

pub fn d_spacer() -> Box<dyn DynWidget> {
    Box::new(DSpacer { size: Size::default(), pos: Point::default() })
}

pub fn d_ten() -> Box<dyn DynWidget> {
    d_ten_of([""; 4])
}

/// `d_ten` with its four labels' texts, in field order (`l1`..`l4`).
pub fn d_ten_of(t: [&'static str; 4]) -> Box<dyn DynWidget> {
    Box::new(DBox {
        children: vec![
            d_label_of(t[0]), d_fixed(), d_spacer(), d_label_of(t[1]), d_fixed(),
            d_label_of(t[2]), d_fixed(), d_spacer(), d_label_of(t[3]),
        ],
        spacing: 2.0,
        horizontal: true,
        size: Size::default(),
        pos: Point::default(),
    })
}

pub fn d_item() -> Box<dyn DynWidget> {
    d_item_of([""; 2])
}

/// `d_item` with its labels' texts: `name`, then `size`.
pub fn d_item_of(t: [&'static str; 2]) -> Box<dyn DynWidget> {
    Box::new(DBox {
        children: vec![d_fixed(), d_label_of(t[0]), d_spacer(), d_label_of(t[1])],
        spacing: 4.0,
        horizontal: true,
        size: Size::default(),
        pos: Point::default(),
    })
}

pub fn d_card() -> Box<dyn DynWidget> {
    d_card_of("", [[""; 2]; 4])
}

/// `d_card` with its title and each row's two labels.
pub fn d_card_of(title: &'static str, rows: [[&'static str; 2]; 4]) -> Box<dyn DynWidget> {
    Box::new(DBox {
        children: vec![
            d_label_of(title),
            d_item_of(rows[0]),
            d_item_of(rows[1]),
            d_item_of(rows[2]),
            d_item_of(rows[3]),
        ],
        spacing: 2.0,
        horizontal: false,
        size: Size::default(),
        pos: Point::default(),
    })
}

/// `count` cards under a spacing-0 column — mirrors `Assembled<Card>`.
pub fn d_assembled(count: usize) -> Box<dyn DynWidget> {
    Box::new(DBox {
        children: (0..count).map(|_| d_card()).collect(),
        spacing: 0.0,
        horizontal: false,
        size: Size::default(),
        pos: Point::default(),
    })
}

// ---- rigid-heavy shapes for the partition probe ----------------------------

/// 5 nodes, entirely rigid once derived (all children rigid → the row is).
#[derive(StaticTree, Default)]
#[widget(row, spacing = 4.0)]
pub struct RigidItem {
    pub a: Fixed,
    pub b: Fixed,
    pub c: Fixed,
    pub d: Fixed,
}

/// 22 nodes, ~91% rigid: only the card root and its title are flexible.
#[derive(StaticTree, Default)]
#[widget(column, spacing = 2.0)]
pub struct RigidCard {
    pub title: Label,
    pub r1: RigidItem,
    pub r2: RigidItem,
    pub r3: RigidItem,
    pub r4: RigidItem,
}

// ---- shared micro-bench harness ---------------------------------------------

/// Number of timed blocks per measurement. Odd, so the median is a
/// sample rather than an average of two.
const BLOCKS: usize = 21;

/// Batched timing: `iters` calls are split into `BLOCKS` blocks, each
/// timed as one window, and the per-call cost is `window / calls`.
///
/// This replaced per-iteration timing after review showed the old
/// harness could not resolve what was being asked of it: an empty
/// closure measured 10–27 ns (the timer itself), and every row of the
/// bindings table sat within a few ns of that floor. The "~4–13 ns"
/// range one decision was built on turned out to be the same quantity
/// sampled five times. Batched, run-to-run spread on that quantity fell
/// from ±40% to ±0.01 ns.
///
/// Prints the median, minimum and maximum over blocks. The minimum is
/// the least-perturbed estimate and the most stable across runs; the
/// median is what to quote. The first call in a process also prints the
/// harness floor — an empty closure through this same path — so that a
/// result within a small multiple of it is recognisable as noise.
///
/// **`BENCH_ONLY=<label>` runs that one row as a plain loop** and times
/// nothing — `BENCH_N` times, or `iters` — so a counter can be read on it
/// alone: `BENCH_ONLY=1k/static perf stat -e instructions ./crossover`
/// (M63/T63.1). Every other row is skipped. An instruction count does not
/// move with the machine's load, which a timing does; that is how T63.1's
/// cost was attributed (`docs/plan-style-capabilities.md` T63.1).
pub fn bench(label: &str, iters: usize, mut f: impl FnMut() -> u64) {
    if only_row(label, iters, &mut f) {
        return;
    }
    print_floor_once();
    let (med, min, max) = measure(iters, &mut f);
    println!("{label:<36} median {med:>11.2} ns   min {min:>11.2}   max {max:>11.2}");
}

/// `BENCH_ONLY`'s loop, for [`bench()`] and [`bench_cpu`]: whether the
/// variable is set, having run `label`'s row `BENCH_N` (or `iters`) times
/// untimed if it names this row.
fn only_row(label: &str, iters: usize, f: &mut impl FnMut() -> u64) -> bool {
    let Ok(only) = std::env::var("BENCH_ONLY") else { return false };
    if only == label {
        let n = std::env::var("BENCH_N").ok().and_then(|v| v.parse().ok()).unwrap_or(iters);
        for _ in 0..n {
            std::hint::black_box(f());
        }
    }
    true
}

fn measure(iters: usize, f: &mut impl FnMut() -> u64) -> (f64, f64, f64) {
    let per_block = (iters / BLOCKS).max(1);
    for _ in 0..per_block.max(3) {
        std::hint::black_box(f());
    }
    let mut blocks: Vec<f64> = Vec::with_capacity(BLOCKS);
    for _ in 0..BLOCKS {
        let t0 = std::time::Instant::now();
        for _ in 0..per_block {
            std::hint::black_box(f());
        }
        blocks.push(t0.elapsed().as_nanos() as f64 / per_block as f64);
    }
    blocks.sort_by(|a, b| a.partial_cmp(b).unwrap());
    (blocks[BLOCKS / 2], blocks[0], blocks[BLOCKS - 1])
}

/// [`bench()`], timed on **the thread's CPU clock** rather than the wall
/// clock — M62/T62.0 (`docs/plan-lss-selectors.md` §7.2 item 9).
///
/// A preempted thread accrues no CPU time, so the load of a machine in
/// use (the owner's rule of 2026-11-21, `docs/results-load-independence.md`)
/// moves a block far less than it moves `Instant`. Each block is still a
/// window over `iters / BLOCKS` calls, so the clock's own cost is
/// amortised as in [`bench()`]. Prints the 1-minute load beside the row.
/// Returns `(median, min, max)` in ns per call, so a caller can
/// interleave two arms and compare them.
///
/// **`BENCH_ONLY` reaches these rows too** (M64/T64.0), as in [`bench()`],
/// and every row then returns zeros. Before T64.0 it did not: a counter
/// read with `BENCH_ONLY="k62.2 Named10 111 simple"` on `--bin cascade`
/// skipped the `bench()` rows and still timed every `bench_cpu` row in
/// full, so it counted all five of them.
pub fn bench_cpu(label: &str, iters: usize, mut f: impl FnMut() -> u64) -> (f64, f64, f64) {
    if only_row(label, iters, &mut f) {
        return (0.0, 0.0, 0.0);
    }
    let per_block = (iters / BLOCKS).max(1);
    for _ in 0..per_block.max(3) {
        std::hint::black_box(f());
    }
    let mut blocks: Vec<f64> = Vec::with_capacity(BLOCKS);
    for _ in 0..BLOCKS {
        let t0 = thread_cpu_ns();
        for _ in 0..per_block {
            std::hint::black_box(f());
        }
        blocks.push((thread_cpu_ns() - t0) as f64 / per_block as f64);
    }
    blocks.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let (med, min, max) = (blocks[BLOCKS / 2], blocks[0], blocks[BLOCKS - 1]);
    println!("{label:<36} median {med:>11.2} ns   min {min:>11.2}   max {max:>11.2}   (cpu, load {})", load1());
    (med, min, max)
}

/// The calling thread's CPU time in ns (`CLOCK_THREAD_CPUTIME_ID`).
pub fn thread_cpu_ns() -> u64 {
    let mut ts = libc::timespec { tv_sec: 0, tv_nsec: 0 };
    // SAFETY: `ts` is a valid, writable timespec and the clock id is a
    // constant the C library defines. `benches` is outside `crates/`, so
    // `scripts/check_no_unsafe.sh` does not cover it, as for the shell's
    // `tests/support/patience.rs`.
    let rc = unsafe { libc::clock_gettime(libc::CLOCK_THREAD_CPUTIME_ID, &mut ts) };
    assert_eq!(rc, 0, "clock_gettime(CLOCK_THREAD_CPUTIME_ID) failed");
    ts.tv_sec as u64 * 1_000_000_000 + ts.tv_nsec as u64
}

/// The 1-minute load average, as `/proc/loadavg` prints it.
pub fn load1() -> String {
    std::fs::read_to_string("/proc/loadavg").map_or_else(|_| "?".into(), |s| s.split(' ').next().unwrap_or("?").to_owned())
}

fn print_floor_once() {
    static ONCE: std::sync::Once = std::sync::Once::new();
    ONCE.call_once(|| {
        let (med, min, _) = measure(200_000, &mut || 0u64);
        println!(
            "{:<36} median {med:>11.2} ns   min {min:>11.2}   (results within ~3x of this are noise)\n",
            "harness floor (empty closure)"
        );
    });
}

// ---- fused shapes (Step 6): identical geometry to Ten/Item/Card ------------

/// `Ten`, fused: 1 table entry instead of 10.
#[derive(StaticTree, Default)]
#[widget(row, spacing = 2.0, fuse)]
pub struct FusedTen {
    pub l1: Label,
    pub f1: Fixed,
    pub s1: Spacer,
    pub l2: Label,
    pub f2: Fixed,
    pub l3: Label,
    pub f3: Fixed,
    pub s2: Spacer,
    pub l4: Label,
}

/// `Item`, fused.
#[derive(StaticTree, Default)]
#[widget(row, spacing = 4.0, fuse)]
pub struct FusedItem {
    pub icon: Fixed,
    pub name: Label,
    pub gap: Spacer,
    pub size: Label,
}

/// `Card`, fused all the way down: 1 table entry instead of 22.
#[derive(StaticTree, Default)]
#[widget(column, spacing = 2.0, fuse)]
pub struct FusedCard {
    pub title: Label,
    pub r1: FusedItem,
    pub r2: FusedItem,
    pub r3: FusedItem,
    pub r4: FusedItem,
}

/// `Ten10` behind an `App` — M26/T26.0.
///
/// `pass::dispatch` is generic over `event::App`, not over `Widget`, so
/// the per-event work it does (publishing hover, press and focus over
/// every node) cannot be measured against a bare tree.
#[derive(fulgurite::App, Default)]
pub struct Ten10App {
    #[tree]
    pub ui: Ten10,
}

/// Two `Card` branches behind an `Either` — M26/T26.0.
///
/// The hidden branch is zeroed every frame rather than skipped
/// (`docs/plan-review-fixes.md` F1.6), and no arm has ever priced that.
/// M26/T26.1 changes what a hider does and Phase D asks whether the
/// zeroing is worth caching, so both need a number first. 45 nodes of
/// the 64 `Either` allows.
#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
pub struct EitherCard {
    pub switch: fulgurite::hatch::Either<Card, Card>,
}

/// ~1k nodes of ordinary static tree, for measuring anything that walks
/// the table rather than the arenas.
#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
pub struct Ten10 {
    pub a: Block,
    pub b: Block,
    pub c: Block,
    pub d: Block,
    pub e: Block,
    pub f: Block,
    pub g: Block,
    pub h: Block,
    pub i: Block,
    pub j: Block,
}
