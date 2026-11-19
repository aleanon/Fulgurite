//! **An invalidation strategy outside the core** — M92/T92.46, the second
//! half of R-g-trait-12.
//!
//! `Invalidation` is closed to other *representations* (its rustdoc says
//! why) and open to other *policies*. This is one: a strategy that embeds
//! the core's `Boundaries` and marks coarsely, every range widened to
//! whole blocks of four nodes. It is run as a host's strategy and held to
//! the oracle every strategy is held to: the frames `Everything` draws.

use core::ops::Range;

use fulgurite::invalidate::{Boundaries, Changed, Invalidation, Marks};
use fulgurite::retain::Incremental;
use fulgurite::Everything;
use fulgurite_shell::Host;
use renderer_seam::Counter;

/// Marks in blocks of four nodes, and counts what it was told.
#[derive(Default)]
struct Coarse {
    inner: Boundaries<8>,
    told: usize,
    gave_up: usize,
}

impl Invalidation for Coarse {
    const CAN_SKIP: bool = true;

    fn mark(&mut self, r: Range<usize>) {
        self.told += 1;
        self.inner.mark(r.start / 4 * 4..r.end.div_ceil(4) * 4);
    }
    fn mark_all(&mut self) {
        self.gave_up += 1;
        self.inner.mark_all()
    }
    fn is_clean(&self, r: Range<usize>) -> bool {
        self.inner.is_clean(r)
    }
    fn clear(&mut self) {
        self.inner.clear()
    }
    fn view(&self) -> Changed<'_> {
        self.inner.view()
    }
    fn marks(&self) -> Marks {
        self.inner.marks()
    }
}

/// **A strategy written outside the core draws the frames `Everything`
/// draws.** Two hosts of one program, clicked alike; after each frame the
/// two display lists must hash alike.
///
/// *Injection:* `Coarse` forwards neither `mark` nor `mark_all` to the
/// set it embeds. Nothing is ever dirty, the host skips the frame a click
/// asked for, and the lists differ at the first click. **Either alone
/// stays green on this tree**, and the counts printed below say why: a
/// click is told to the strategy both ways (the handled event marks
/// everything, the binding marks its label), and on three nodes a mark
/// widened to a block of four is the whole tree. So what this holds is
/// that the host's frames go through the strategy it was given, not which
/// of the two calls a frame needs.
#[test]
fn a_strategy_outside_the_core_draws_what_everything_draws() {
    let program = renderer_seam::program(8);
    let mut coarse: Host<Counter, Incremental, Coarse> = program.host();
    let mut all: Host<Counter, Incremental, Everything> = program.host();
    coarse.pump();
    all.pump();
    assert_eq!(coarse.list.hash_from(0), all.list.hash_from(0), "setup: the first frames differ");
    let first = all.list.hash_from(0);

    let mut told = 0;
    for click in 9..=11 {
        for h in [&mut coarse as &mut dyn Clicked, &mut all] {
            h.click_button();
        }
        assert_eq!((coarse.app.count, all.app.count), (click, click), "setup: a click did not land");
        told = coarse.driver.invalidation.told;
        let gave_up = coarse.driver.invalidation.gave_up;
        let (c, a) = (coarse.list.hash_from(0), all.list.hash_from(0));
        println!(
            "click {click}: the coarse strategy has been told {told} marks and {gave_up} times to mark everything; its frame hashes {c:016x}, `Everything`'s {a:016x} (must be equal, and not the first frame's {first:016x})"
        );
        assert_ne!(a, first, "setup: the click changed nothing in the frame");
        assert_eq!(c, a, "a strategy outside the core drew another frame than `Everything`");
    }
    assert!(told > 0, "setup: the host never marked through the strategy");
}

/// A click on the tree's last node, the button, and the frame after it.
trait Clicked {
    fn click_button(&mut self);
}

impl<I: Invalidation> Clicked for Host<Counter, Incremental, I> {
    fn click_button(&mut self) {
        let b = self.states[self.states.len() - 1];
        self.click(b.pos.x + b.size.w / 2.0, b.pos.y + b.size.h / 2.0);
        self.pump();
    }
}
