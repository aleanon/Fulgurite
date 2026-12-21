//! **A wrapper's tables live in an array close to their length** —
//! M92/T92.91 (R-g-trait-1; `fulgurite::widget::Fitted`).
//!
//! A hand-written wrapper builds its tables in a padded array, because
//! inside a generic impl an array cannot be sized from the content's
//! `NODE_COUNT`. `Fitted` re-homes the used prefix in the smallest array
//! of a fixed ladder. What is checked here is the ladder and the copy;
//! that the padded array then stays out of a linked image is
//! `scripts/wrapper_tables.sh`'s, on a firmware.

use fulgurite::desc::{NodeDesc, NO_PARENT};
use fulgurite::style::{Fields, Seed};
use fulgurite::widget::{Fitted, Padded, MAX_FITTED_NODES};

/// A padded table with `N` entries used: a root and `N - 1` leaves under
/// it, each seed named for its index so a misplaced one shows.
struct Pad<const N: usize>;

const KINDS: [&str; 4] = ["k0", "k1", "k2", "k3"];

impl<const N: usize> Pad<N> {
    const ARRAY: [NodeDesc; MAX_FITTED_NODES] = {
        let mut t = [NodeDesc::EMPTY; MAX_FITTED_NODES];
        t[0] = NodeDesc::new(if N > 1 { 1 } else { 0 }, NO_PARENT, 0, (N - 1) as u16, NodeDesc::CONTAINER);
        let mut j = 1;
        while j < N {
            t[j] = NodeDesc::new(0, 0, if j + 1 < N { j as u32 + 1 } else { 0 }, 0, 0);
            j += 1;
        }
        t
    };
    const SEED_ARRAY: [Seed; MAX_FITTED_NODES] = {
        let mut s = [Seed::WIDGET; MAX_FITTED_NODES];
        let mut j = 0;
        while j < N {
            s[j] = Seed::new(KINDS[j % 4], fulgurite::style::plain_style, Fields::NONE);
            j += 1;
        }
        s
    };
}

impl<const N: usize> Padded for Pad<N> {
    const NODES: &'static [NodeDesc] = Self::ARRAY.split_at(N).0;
    const SEEDS: &'static [Seed] = Self::SEED_ARRAY.split_at(N).0;
}

fn check<const N: usize>() -> usize {
    let (nodes, seeds, cap) = (Fitted::<Pad<N>>::NODES, Fitted::<Pad<N>>::SEEDS, Fitted::<Pad<N>>::CAPACITY);
    assert_eq!(Fitted::<Pad<N>>::LEN, N);
    assert_eq!((nodes.len(), seeds.len()), (N, N), "the fitted slices are not the padded ones' length");
    for j in 0..N {
        let (a, b) = (&nodes[j], &Pad::<N>::NODES[j]);
        assert_eq!(
            (a.first_child, a.parent, a.next_sibling, a.child_count, a.flags),
            (b.first_child, b.parent, b.next_sibling, b.child_count, b.flags),
            "entry {j} of {N} was not copied"
        );
        assert_eq!(seeds[j].kind, KINDS[j % 4], "seed {j} of {N} was not copied");
    }
    assert!(fulgurite::widget::table_is_well_formed(nodes), "the fitted table of {N} is not well formed");
    assert!(cap >= N, "{N} entries in an array of {cap}");
    cap
}

/// Every length to 8 has its own array; past that an array is at most a
/// quarter longer than what it holds, and one entry. The capacity is
/// printed beside each bound. (`CAPACITY` is the ladder's answer, not a
/// reading of the array: that the array of that length is the one in the
/// image is the firmware gate's claim.)
#[test]
fn the_array_is_close_to_the_entries_it_holds() {
    macro_rules! each {
        ($($n:literal),*) => { [$(($n, check::<$n>())),*] };
    }
    let seen = each!(1, 2, 3, 5, 8, 9, 15, 16, 17, 33, 64, 65, 129, 200, 255, 256, 257, 321, 513, 700, 1000, 1024);
    for (n, cap) in seen {
        let bound = if n <= 8 { n } else { n + n / 4 + 1 };
        println!("{n:>3} entries live in an array of {cap:>3} (bound {bound})");
        assert!(cap <= bound, "{n} entries were given an array of {cap}, past the bound {bound}");
    }
    // The setup: the ladder was used at all. A `Fitted` that handed the
    // padded slices back would still pass every content check above.
    assert!(seen.iter().any(|&(n, cap)| n < 8 && cap == n), "no small table got an exact array");
    assert_eq!(MAX_FITTED_NODES, 1024);
}
