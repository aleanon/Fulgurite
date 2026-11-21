//! `--bin markdown`: a one-character append to a Markdown document of a
//! size given in KB, then `Markdown::set_str` and a layout under
//! `FontStack` — M87/T87.1, judged by T87.6 (`docs/plan-markdown.md`, kill
//! rule K87; `docs/results-markdown.md` owns the numbers).
//!
//! `cargo run --release -p benches --bin markdown -- 1 16 64` prints, per
//! size, the median and minimum of the appends it times (whole: parse +
//! measure + place), and the three split quantities' medians:
//!
//! - **parse** — `set_str` over the whole document, which is what the
//!   editor does on every keystroke;
//! - **measure** — the first layout after the parse minus the place-only
//!   layout below. Until T87.6 the memo keyed the whole text (`RichText`'s
//!   `fold`), so an append re-measured every word through `FontStack` —
//!   88% of the append, and K87 fired on it. Since T87.6 a miss of that
//!   fold re-measures only the words whose content key changed
//!   (`RichText::remeasure`), so what is left here is the key comparison
//!   and the one word the append touched;
//! - **place** — a second layout of the same text, memo warm: the line
//!   breaker, plus the fold of the whole text that decides the memo is
//!   warm.
//!
//! Two more rows per size, M92/T92.69 (R-g-widgets-2, R-g-widgets-3,
//! R-g-text-10):
//!
//! - **unchanged layout** — a third layout of the same text at the same
//!   width, which nothing changed since the second: what a frame that
//!   reaches a still document pays;
//! - **paint** — the document inside a 600 px `ScrollView`, painted into
//!   a `DisplayList` bounded by the surface, with the text commands it
//!   wrote printed beside the spans the viewport can show. That count is
//!   the primary quantity, which machine load cannot move; the time is
//!   beside it.
//!
//! **The setup-did-not-happen check comes first**: the span count must
//! equal the document's word count (printed), or no row is printed. Before
//! T87.1 the span store kept 192 words, and a timing of it timed a
//! truncated parse.

use std::time::Instant;

use fulgurite::widget::{Node, Widget};
use fulgurite::{Constraints, LayoutCx, NodeState, Point};
use fulgurite_shell::text::{FontMetrics, FontStack};
use fulgurite_widgets::{Markdown, ScrollView};

/// Lines of Markdown: headings, bullets, bold and code words, prose. No
/// blank lines, so every span is a word (a blank line is an empty span).
fn doc(bytes: usize) -> String {
    let lines = [
        "# A heading over the section\n",
        "lorem ipsum **dolor** sit amet `consectetur` adipiscing elit sed\n",
        "- do eiusmod tempor incididunt ut labore et dolore magna\n",
        "aliqua ut enim ad minim veniam quis nostrud exercitation\n",
    ];
    let mut s = String::with_capacity(bytes + 80);
    'fill: loop {
        for l in lines {
            if s.len() >= bytes {
                break 'fill;
            }
            s.push_str(l);
        }
    }
    s
}

/// Words a reader sees: whitespace-separated tokens less the line markers.
fn words(src: &str) -> usize {
    src.split_whitespace().filter(|w| !matches!(*w, "#" | "##" | "###" | "-")).count()
}

fn lay(m: &mut Markdown, metrics: &mut FontMetrics, styles: &[fulgurite::Style], st: &mut [NodeState]) {
    let limits = Constraints { min_w: 0.0, max_w: 640.0, min_h: 0.0, max_h: f32::INFINITY };
    {
        let mut cx = LayoutCx::new(metrics);
        Node::layout(m, &mut cx, limits, styles, st, 0);
    }
    Node::place(m, Point { x: 0.0, y: 0.0 }, styles, st, 0);
}

/// The scroller's height in the paint row.
const VIEW_H: f32 = 600.0;

fn median(v: &mut [f64]) -> f64 {
    v.sort_by(f64::total_cmp);
    v[v.len() / 2]
}

fn main() {
    let Some(font) = FontStack::system() else {
        println!("no system face; skipped");
        return;
    };
    let sizes: Vec<usize> = std::env::args().skip(1).filter_map(|a| a.parse().ok()).collect();
    let sizes = if sizes.is_empty() { vec![1, 16, 64] } else { sizes };
    for &kb in &sizes {
        let mut src = doc(kb * 1024);
        let mut m = Markdown::new(&src);
        let mut metrics = FontMetrics::new(font.clone());
        let styles = fulgurite::pass::default_styles(&m);
        let mut st = vec![NodeState::default(); <Markdown as Widget>::NODE_COUNT];
        lay(&mut m, &mut metrics, &styles, &mut st);

        // Setup: every word is a span, or the timing is of a truncated parse.
        let (spans, want) = (m.rich().spans().len(), words(&src));
        println!("markdown, {kb} KB: setup {spans} spans of {want} words (bound: equal)");
        assert_eq!(spans, want, "setup: the span store did not keep every word, so no row is printed");

        let n = 21;
        let (mut whole, mut parse, mut measure, mut place) = (vec![], vec![], vec![], vec![]);
        for _ in 0..n {
            src.push('x');
            let t0 = Instant::now();
            m.set_str(&src);
            let t1 = Instant::now();
            lay(&mut m, &mut metrics, &styles, &mut st);
            let t2 = Instant::now();
            lay(&mut m, &mut metrics, &styles, &mut st);
            let t3 = Instant::now();
            let ms = |a: Instant, b: Instant| (b - a).as_secs_f64() * 1e3;
            let (p, l, w) = (ms(t0, t1), ms(t1, t2), ms(t2, t3));
            whole.push(p + l);
            parse.push(p);
            measure.push((l - w).max(0.0));
            place.push(w);
        }
        assert_eq!(m.rich().as_str().len(), src.len(), "setup: the appends did not land");
        let min = whole.iter().copied().fold(f64::INFINITY, f64::min);
        println!(
            "append + set_str + layout, {kb} KB: median {:.3} ms  min {min:.3} ms  ({n} appends; \
             split medians: parse {:.3} ms, measure {:.3} ms, place {:.3} ms)",
            median(&mut whole),
            median(&mut parse),
            median(&mut measure),
            median(&mut place)
        );

        // ---- an unchanged layout — M92/T92.69 (R-g-widgets-2) ----
        lay(&mut m, &mut metrics, &styles, &mut st);
        let mut still = vec![];
        for _ in 0..n {
            let t0 = Instant::now();
            lay(&mut m, &mut metrics, &styles, &mut st);
            still.push(t0.elapsed().as_secs_f64() * 1e6);
        }
        let smin = still.iter().copied().fold(f64::INFINITY, f64::min);
        println!("unchanged layout, {kb} KB: median {:.3} us  min {smin:.3} us  ({n} layouts)", median(&mut still));

        // ---- paint inside a 600 px scroller — M92/T92.69 (R-g-widgets-3, R-g-text-10) ----
        let mut sv = ScrollView::new(Markdown::new(&src));
        let svs = fulgurite::pass::default_styles(&sv);
        let mut svst = vec![NodeState::default(); <ScrollView<Markdown> as Widget>::NODE_COUNT];
        let view = Constraints { min_w: 640.0, max_w: 640.0, min_h: VIEW_H, max_h: VIEW_H };
        let lay_sv = |sv: &mut ScrollView<Markdown>, metrics: &mut FontMetrics, st: &mut [NodeState]| {
            {
                let mut cx = LayoutCx::new(metrics);
                Node::layout(sv, &mut cx, view, &svs, st, 0);
            }
            Node::place(sv, Point { x: 0.0, y: 0.0 }, &svs, st, 0);
        };
        lay_sv(&mut sv, &mut metrics, &mut svst);
        // Half way down, so spans lie both above and below the window.
        sv.scroll = sv.content.rich().placed().last().map_or(0.0, |p| p.1) / 2.0;
        lay_sv(&mut sv, &mut metrics, &mut svst);
        let off = sv.scroll;
        let visible = sv
            .content
            .rich()
            .placed()
            .iter()
            .filter(|p| p.1 + 40.0 > off && p.1 < off + VIEW_H)
            .count();
        let surface = [0.0, 0.0, 640.0, VIEW_H];
        let mut list = fulgurite::DisplayList::new();
        let mut paint_t = vec![];
        let mut texts = 0;
        for _ in 0..n {
            list.clear();
            list.set_bounds(Some(surface));
            let t0 = Instant::now();
            fulgurite::pass::paint(&sv, &svst, &mut list);
            paint_t.push(t0.elapsed().as_secs_f64() * 1e6);
            texts = list.cmds.iter().filter(|c| matches!(c, fulgurite::display::Cmd::Text { .. })).count();
        }
        assert!(visible > 0 && off > 0.0, "setup: the scroller shows no span at offset {off}");
        println!(
            "paint in a {VIEW_H} px scroller, {kb} KB: painted {texts} text commands against {visible} visible spans \
             (offset {off:.0} px); median {:.3} us",
            median(&mut paint_t)
        );
    }
}
