//! What the `Painter` sink costs — M10a's gate.
//!
//! `Node::paint` used to write into a concrete `&mut DisplayList`
//! through inherent, inlinable methods. It now writes through
//! `&mut dyn Painter`. The recursion into children was *already* an
//! indirect call for ordinary trees (`call_child_ref` emits
//! `&dyn Node`), so what is new is the indirection on the **leaf builder
//! calls** — and in a `#[fuse]`d tree, where paint was 100% static, it
//! is the only indirection there is. `#[fuse]` exists to devirtualize
//! (`docs/results-traversal.md`), so a change that reintroduces a call
//! it cannot remove has to be measured rather than assumed.
//!
//! Run: `cargo run --release -p benches --bin paint_sink`

use std::hint::black_box;

use benches::bench;
use fulgurite::display::{Affine, Color, DisplayList, PathEl, PathPaint, Painter, Rect};
use fulgurite::retain::{Incremental, Recording, Retention};

const R: [f32; 4] = [1.0, 2.0, 30.0, 40.0];
const C: Color = Color(10, 20, 30, 255);

/// One node's worth of painting, against a concrete list — what the
/// call looked like before M10a.
#[inline(never)]
fn paint_concrete(out: &mut DisplayList, n: usize) {
    for _ in 0..n {
        out.rounded_rect(R, C, 4.0);
        out.text_weighted(R, "label", 16.0, 400.0, C);
    }
}

/// The same, through the trait object — what it looks like now.
#[inline(never)]
fn paint_sink(out: &mut dyn Painter, n: usize) {
    for _ in 0..n {
        out.rounded_rect(R, C, 4.0);
        out.text_weighted(R, "label", 16.0, 400.0, C);
    }
}

/// A painter that forwards every required method to the one it wraps —
/// M92/T92.63's probe for R-g-frame-6. `P` is `dyn Painter` for the stack
/// the host builds today (one indirect call per layer) and a concrete
/// type for the statically composed one the finding proposes. It does no
/// work of its own, so the two stacks differ in **the indirect calls
/// alone**: what devirtualising the three wrappers could save at most.
struct Fwd<'a, P: Painter + ?Sized>(&'a mut P);

impl<P: Painter + ?Sized> Painter for Fwd<'_, P> {
    fn rect(&mut self, rect: Rect, color: Color) {
        self.0.rect(rect, color)
    }
    fn text_spaced(&mut self, rect: Rect, s: &str, size: f32, weight: f32, line_height: u8, align: fulgurite::style::TextAlign, color: Color) {
        self.0.text_spaced(rect, s, size, weight, line_height, align, color)
    }
    fn rounded_rect(&mut self, rect: Rect, color: Color, radius: f32) {
        self.0.rounded_rect(rect, color, radius)
    }
    fn shadow(&mut self, rect: Rect, radius: f32, spread: f32, offset: Option<fulgurite::desc::Point>, color: fulgurite::display::Color) {
        self.0.shadow(rect, radius, spread, offset, color)
    }
    fn stroked_rect(&mut self, rect: Rect, color: Color, radius: f32, width: f32) {
        self.0.stroked_rect(rect, color, radius, width)
    }
    fn push_clip(&mut self, rect: Rect) {
        self.0.push_clip(rect)
    }
    fn pop_clip(&mut self) {
        self.0.pop_clip()
    }
    fn fills(&self) -> &[fulgurite::style::Fill] {
        self.0.fills()
    }
    fn path(&mut self, els: &[PathEl], xf: Affine, paint: PathPaint) {
        self.0.path(els, xf, paint)
    }
}

/// Three dynamic hops above the list, as the host's
/// `Deferring(Scaled(Recording(list)))` is, with the widget's own call
/// through one `&mut dyn Painter` at the top.
#[inline(never)]
fn three_dyn(list: &mut DisplayList, n: usize) {
    let mut a = Fwd::<dyn Painter>(list);
    let mut b = Fwd::<dyn Painter>(&mut a);
    let mut c = Fwd::<dyn Painter>(&mut b);
    paint_sink(&mut c, n);
}

/// The same three layers composed statically: the widget's call is the
/// only indirect one.
#[inline(never)]
fn three_static(list: &mut DisplayList, n: usize) {
    let mut a = Fwd(list);
    let mut b = Fwd(&mut a);
    let mut c = Fwd(&mut b);
    paint_sink(&mut c, n);
}

/// What the host paints through today, for scale: `Deferring(Scaled(
/// Recording(list)))`, each layer doing its own work (a hash, a
/// multiply), at scale 1.
#[inline(never)]
fn host_stack(list: &mut DisplayList, ret: &mut Incremental, n: usize) {
    let mut ov = fulgurite::overlay::NoOverlays;
    let mut rec = Recording::new(list, ret);
    let mut sc = fulgurite::Scaled::new(&mut rec, 1.0);
    let mut def = fulgurite::overlay::Deferring::new(&mut sc, &mut ov);
    paint_sink(&mut def, n);
}

fn main() {
    black_box(());
    println!("paint_sink: concrete `&mut DisplayList` vs `&mut dyn Painter`\n");

    // ---- M92/T92.63: three nested dyn wrappers (R-g-frame-6) ----------
    //
    // 2,000 commands, the finding's count. The ceiling is the dyn stack
    // less the static one; the host's stack is printed beside them so the
    // ceiling can be read as a share of what painting costs.
    {
        let nodes = 1000usize;
        let mut l = DisplayList::new();
        bench("2000 cmds  one dyn (the list)", 20_000, || {
            l.clear();
            paint_sink(&mut l, nodes);
            l.len() as u64
        });
        bench("2000 cmds  three dyn wrappers", 20_000, || {
            l.clear();
            three_dyn(&mut l, nodes);
            l.len() as u64
        });
        bench("2000 cmds  three static wrappers", 20_000, || {
            l.clear();
            three_static(&mut l, nodes);
            l.len() as u64
        });
        let mut ret = Incremental::default();
        bench("2000 cmds  the host's stack", 20_000, || {
            l.clear();
            host_stack(&mut l, &mut ret, nodes);
            let _ = ret.finish();
            l.len() as u64
        });
        assert_eq!(l.len(), 2 * nodes, "setup: the host's stack did not reach the list");
        println!();
    }

    // Command counts spanning the real range: the tally emits ~34, a
    // 900-node tree ~1-2k (docs/results-frame-cost.md).
    for nodes in [17usize, 500, 1000] {
        let cmds = nodes * 2;
        let mut a = DisplayList::new();
        bench(&format!("{cmds} cmds  concrete"), 20_000, || {
            a.clear();
            paint_concrete(&mut a, nodes);
            a.len() as u64
        });
        let mut b = DisplayList::new();
        bench(&format!("{cmds} cmds  dyn Painter"), 20_000, || {
            b.clear();
            paint_sink(&mut b, nodes);
            b.len() as u64
        });
        println!();
    }
    println!(
        "The difference is the per-command indirect call. Compare it against\n\
         a frame's render cost in docs/results-frame-cost.md before calling it\n\
         significant: render p95 is ~0.089 ms."
    );
}
