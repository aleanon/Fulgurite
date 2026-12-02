//! Deferred work **as data**, in every tier — M92/T92.31
//! (`docs/seams-decision.md` §3).
//!
//! What an application asks for and what a timer fires are values: a
//! [`Descriptor`] in an [`Outbox`], a period in [`Timers`], a `(kind,
//! key)` in [`Subs`]. All three tables are fixed arrays with no
//! allocation, and none of them names a thread, a channel or a clock, so
//! they build without `std` and without `alloc`. Until T92.31 they sat in
//! `spawn` beside the thread pool, and that module is `std`'s: a firmware
//! that wanted a label updated once a second could not name
//! `Timers::every`.
//!
//! # How a firing reaches the application
//!
//! Two ways, and which one is the application's choice per descriptor:
//!
//! | answered by | where it runs | tiers |
//! |---|---|---|
//! | [`App::now`] | the frame that drained it: the message is applied on the spot | every tier |
//! | `App::job_for` | a job on the host's spawner; its message comes back through the inbox, a frame or more later | `std` |
//!
//! [`fire`] and [`drain`] are the two steps of a frame that do it, and
//! they are what a host with no allocator calls: [`fire`] advances the
//! application's timers into its outbox, and [`drain`] asks
//! [`App::now`] for each descriptor and applies the answer. The `std`
//! host calls the same two functions, and hands what `now` declined to
//! its spawner.
//!
//! **Nothing below `std` runs a job body or a subscription's stream**
//! (D11 of `docs/plan-goal-fixes-d06e7bec.md`). [`Subs`] is here as data
//! only: a host that has threads diffs it, and no other host reads it.
//!
//! # Capacities are the application's
//!
//! Each table is sized by a const generic the application writes —
//! [`Outbox<N>`], [`Timers<N>`], [`Subs<N>`] — and there is no default:
//! a firmware with one timer holds one slot, and a desktop application
//! that fans out a hundred requests in a frame can hold a hundred
//! (M92/T92.36; they were 32, 8 and 16, chosen here, and a small target
//! paid for all of them).
//!
//! **Nothing that reads a table names its capacity.** The `App` hooks
//! hand out [`AnyOutbox`], [`AnyTimers`] and [`AnySubs`]: the same table
//! with its length erased, as a slice is an array's. A sized table
//! dereferences to its erased form, so `Some(&mut self.outbox)` is the
//! whole hook, and every method lives on the erased type, written once.
//!
//! A full table **refuses and counts**, never drops in silence:
//! `refused()` on each, and `coalesced()` for a timer's firings that
//! found no room. A host reads them; the `std` host publishes them
//! through the agent's `app.diagnostics`.
//!
//! # No `f64`
//!
//! The arithmetic is `f32` at the edges and `u64` microseconds inside.
//! The firmware gate holds soft double-precision symbols at zero
//! (`docs/results-embedded.md`), and `f64::round` does not exist below
//! `std`, which is how the first version of the millisecond conversion
//! was written.

use crate::event::App;

/// What to do, as data — `docs/plan-tasks.md` §2.1.
///
/// Three fields and no closure. `kind` says which job, `step` says where
/// in a chain it is, `payload` is whatever that pair agrees it means.
///
/// **Kind and step ids are stable identifiers, append-only.** A
/// descriptor whose `(kind, step)` the currently loaded build does not
/// recognise is dropped with a counted fallback rather than guessed at —
/// the same rule the reload model already applies to an enum variant a
/// new build removed. Without it a renumbering silently runs the wrong
/// step.
///
/// **Crossing a dylib swap it crosses as primitives.** Rule 3 forbids a
/// code reference in flight; `docs/step4-hot-reload.md`'s honesty list
/// separately forbids a framework type crossing the seam, because v1 and
/// v2 each link their own copy and no layout agreement is promised.
/// Three `u64`s are not a framework type. Within one process, between
/// threads, this is an ordinary Rust value and neither half applies.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct Descriptor {
    /// Which job. Stable, append-only.
    pub kind: u64,
    /// Which step of a chain — `docs/plan-tasks.md` §2.1's answer to
    /// iced's `.then(|out| next)`, which holds a closure across an await
    /// and cannot be ported literally.
    pub step: u64,
    /// Whatever `(kind, step)` agrees it means.
    pub payload: u64,
}

impl Descriptor {
    /// A first step of `kind`, carrying `payload`.
    pub const fn new(kind: u64, payload: u64) -> Descriptor {
        Descriptor { kind, step: 0, payload }
    }

    /// The same job at another step — the chain move, as data.
    pub const fn at(self, step: u64) -> Descriptor {
        Descriptor { step, ..self }
    }
}

/// The queue **out** of a frame — M28/T28.4, `docs/plan-tasks.md` §2.5.
///
/// The review's first blocking finding against this plan's first draft
/// was that **nothing could spawn a task at all**. Every
/// application-authored code path is `fn(&mut S, &EventCtx)`: a handler
/// reaches the app and nothing else. It has no host and no spawner, and
/// it cannot be given one — a spawner handle in the app would be a code
/// reference in saved state, which `#[reload(keep)]` already refuses to
/// compile.
///
/// So the request is **data**, and it travels the way input already
/// does. Input has a queue into the frame; this is the queue out of it:
/// a handler pushes a [`Descriptor`], the host drains after dispatch and
/// pairs each one with the job `fn` from the currently loaded build.
///
/// **A capacity the application chooses, and no allocation**
/// (M92/T92.36: it was 32 for everyone). It lives on the application, which
/// is laid out beside the tree and counted by the same allocation gate
/// as a frame. Overflow refuses and counts, like the inbox's — for a
/// handler's push. [`AnyTimers::advance`] never overflows it: it pushes only
/// as many as there is room for and counts the rest as coalesced
/// (M47/T47.2), because a scratch outbox's refusals were once the only
/// record of a stall's lost ticks, and nothing read them (R7-F4).
pub struct Outbox<const N: usize>(AnyOutbox<[Descriptor; N]>);

impl<const N: usize> Default for Outbox<N> {
    fn default() -> Self {
        Outbox::new()
    }
}

impl<const N: usize> Outbox<N> {
    /// An empty outbox of `N` requests.
    ///
    /// `N` bounds what one frame may ask for: a frame's worth of handler
    /// output and timer firings, not a backlog, because the host drains
    /// it to empty every frame. The refusal counter is what says so when
    /// it was chosen too small.
    pub const fn new() -> Outbox<N> {
        Outbox(AnyOutbox { head: 0, len: 0, refused: 0, q: [Descriptor { kind: 0, step: 0, payload: 0 }; N] })
    }
}

impl<const N: usize> core::ops::Deref for Outbox<N> {
    type Target = AnyOutbox;
    fn deref(&self) -> &AnyOutbox {
        &self.0
    }
}

impl<const N: usize> core::ops::DerefMut for Outbox<N> {
    fn deref_mut(&mut self) -> &mut AnyOutbox {
        &mut self.0
    }
}

/// An [`Outbox`] of any capacity: what `App::outbox` hands out, and
/// where every method lives — M92/T92.36.
///
/// The type parameter is the storage. Outside this module it is only
/// ever the default, a slice: write `AnyOutbox`. An [`Outbox<N>`] holds
/// the array form and dereferences to this one, as an array does to a
/// slice, so nothing that drains, fires into or counts an outbox is
/// compiled once per capacity or can name one.
pub struct AnyOutbox<Q: ?Sized = [Descriptor]> {
    /// The oldest request is at `head`, and `len` follow it, wrapping. A
    /// ring so the oldest can be taken without moving the rest, which
    /// the drain does once per request.
    head: usize,
    len: usize,
    refused: usize,
    q: Q,
}

impl AnyOutbox {
    /// How many requests it can hold: the `N` it was made with.
    pub fn capacity(&self) -> usize {
        self.q.len()
    }

    /// Slot `i` past the oldest, as an index into the ring. A compare
    /// and a subtract, not a remainder: both operands are under the
    /// capacity.
    fn slot(&self, i: usize) -> usize {
        let at = self.head + i;
        if at >= self.q.len() {
            at - self.q.len()
        } else {
            at
        }
    }

    /// Ask for work. Returns whether it was queued.
    ///
    /// **Refuses rather than overwrites** when full. Overwriting would
    /// drop a request that a handler believes it made, silently; the
    /// count is what makes the drop visible.
    pub fn push(&mut self, d: Descriptor) -> bool {
        if self.len == self.q.len() {
            self.refused += 1;
            return false;
        }
        let at = self.slot(self.len);
        self.q[at] = d;
        self.len += 1;
        true
    }

    /// How many requests are waiting for the host to drain.
    pub fn len(&self) -> usize {
        self.len
    }

    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// How many pushes were refused for want of capacity. Monotonic.
    pub fn refused(&self) -> usize {
        self.refused
    }

    /// How many more requests fit before a push is refused.
    pub fn room(&self) -> usize {
        self.q.len() - self.len
    }

    /// Take the oldest request, if there is one.
    ///
    /// This is how [`drain`] walks the queue without a copy of it: the
    /// application is borrowed again for each request, so the queue
    /// cannot be held across the walk.
    pub fn pop(&mut self) -> Option<Descriptor> {
        if self.len == 0 {
            return None;
        }
        let d = self.q[self.head];
        self.head = self.slot(1);
        self.len -= 1;
        Some(d)
    }

    /// Take the oldest requests into `out`, oldest first: as many as it
    /// holds or `out` has room for, whichever is fewer. Returns the
    /// count; anything past `out`'s length stays queued.
    ///
    /// A host drains through [`drain`]; this is for a caller that holds
    /// the queue itself.
    pub fn drain_into(&mut self, out: &mut [Descriptor]) -> usize {
        let mut n = 0;
        for slot in out.iter_mut() {
            match self.pop() {
                Some(d) => *slot = d,
                None => break,
            }
            n += 1;
        }
        n
    }
}

/// What should be running — M28/T28.10, `docs/plan-tasks.md` §2.4.
///
/// iced hashes a *recipe* to decide which streams keep running. Here
/// identity is `(kind, key)` — values — and the host diffs this set each
/// frame against what it already started: start what appeared, stop what
/// vanished, leave the rest alone.
///
/// Hashing code would put the identity of a stream in the code that
/// produces it, which is the same coupling `docs/events-decision.md`
/// rule 3 removes from chains. Two builds that format a URL differently
/// would restart every subscription on reload; two that format it the
/// same would silently share one.
///
/// **Fixed capacity whose overflow is visible**, in the first of this
/// workspace's three flavours: refuse the new item and count the
/// refusal, as `Overlays<16>` does. (`InputQueue<64>` rejects the
/// *newest* event; `Boundaries<N>` widens to everything, which is
/// conservative rather than lossy. They are not interchangeable and the
/// plan's first draft flattened them into one.)
pub struct Subs<const N: usize>(AnySubs<[(u64, u64); N]>);

impl<const N: usize> Default for Subs<N> {
    fn default() -> Self {
        Subs::new()
    }
}

impl<const N: usize> Subs<N> {
    /// An empty set of at most `N` subscriptions at once.
    pub const fn new() -> Subs<N> {
        Subs(AnySubs { len: 0, refused: 0, set: [(0, 0); N] })
    }
}

impl<const N: usize> core::ops::Deref for Subs<N> {
    type Target = AnySubs;
    fn deref(&self) -> &AnySubs {
        &self.0
    }
}

impl<const N: usize> core::ops::DerefMut for Subs<N> {
    fn deref_mut(&mut self) -> &mut AnySubs {
        &mut self.0
    }
}

/// A [`Subs`] of any capacity: what `App::subscriptions` hands out —
/// M92/T92.36. See [`AnyOutbox`] for the shape.
pub struct AnySubs<S: ?Sized = [(u64, u64)]> {
    len: usize,
    refused: usize,
    set: S,
}

impl AnySubs {
    /// How many subscriptions may be declared at once: the `N` it was
    /// made with.
    pub fn capacity(&self) -> usize {
        self.set.len()
    }

    /// Declare one. Returns whether it was taken.
    ///
    /// **Declaring the same `(kind, key)` twice is one subscription**,
    /// not two: the set is a set. Without that, an application that
    /// declares from a loop would start N copies of one stream and the
    /// diff would never settle.
    pub fn declare(&mut self, kind: u64, key: u64) -> bool {
        if self.set[..self.len].contains(&(kind, key)) {
            return true;
        }
        if self.len == self.set.len() {
            self.refused += 1;
            return false;
        }
        self.set[self.len] = (kind, key);
        self.len += 1;
        true
    }

    /// Forget everything declared. **The application calls this**, then
    /// declares what should run now, when its state changes what that is
    /// -- the host never clears the set and has no re-declare hook: it
    /// only reads the set each frame and diffs it against what runs
    /// (`Host`'s subscription diff, `fulgurite-shell`'s `hooks.rs`). So
    /// the set is never momentarily empty between a clear and a declare
    /// the host could observe, and a clear followed by the same
    /// declarations restarts nothing (R-h-close-42).
    pub fn clear(&mut self) {
        self.len = 0;
    }

    /// What is declared right now.
    pub fn as_slice(&self) -> &[(u64, u64)] {
        &self.set[..self.len]
    }

    pub fn len(&self) -> usize {
        self.len
    }

    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// How many declarations were refused for want of capacity.
    pub fn refused(&self) -> usize {
        self.refused
    }
}

/// Periodic work, as **deadlines** rather than sleeping threads —
/// M28/T28.11.
///
/// A thread per timer is the obvious implementation and the wrong one:
/// it costs a thread and a context switch per tick, and it puts the
/// timer's identity in a thread handle rather than in data, which is the
/// coupling [`Subs`] exists to avoid.
///
/// A deadline needs a frame to be checked on, and **an idle window
/// produces none** — the loop is `ControlFlow::Wait` and asks for a
/// redraw only while something is animating. So a host publishes its
/// earliest pending deadline ([`AnyTimers::earliest`]) and the loop waits
/// *until* that instant instead of indefinitely. The plan's first draft
/// gated this on "a second of driven frames", which is the one situation
/// where the defect cannot appear.
///
/// **Waking at the instant is not checking the timer** (M47/T47.1,
/// R7-F1): the timers are ticked by a frame, so the loop must also *ask
/// for one* when it wakes there. Until T47.1 the window did not, and an
/// idle window's 120 ms timer ticked once in three seconds while the
/// live gate stayed green, because its every read asked for a frame
/// (`docs/results-tasks.md` T28.12, the correction). While a panic is
/// shown the window ticks nothing and arms no deadline, and a retry
/// starts from `dt` 0.
pub struct Timers<const N: usize>(AnyTimers<[TimerSlot; N]>);

impl<const N: usize> Default for Timers<N> {
    fn default() -> Self {
        Timers::new()
    }
}

impl<const N: usize> Timers<N> {
    /// A table of at most `N` timers running at once.
    pub const fn new() -> Timers<N> {
        Timers(AnyTimers {
            len: 0,
            refused: 0,
            coalesced: 0,
            t: [TimerSlot { kind: 0, key: 0, period: 0, remaining: 0, coalesced: 0 }; N],
        })
    }
}

impl<const N: usize> core::ops::Deref for Timers<N> {
    type Target = AnyTimers;
    fn deref(&self) -> &AnyTimers {
        &self.0
    }
}

impl<const N: usize> core::ops::DerefMut for Timers<N> {
    fn deref_mut(&mut self) -> &mut AnyTimers {
        &mut self.0
    }
}

/// One running timer: 40 B of a [`Timers`] table. Opaque; it is public
/// because it is the storage [`AnyTimers`] is made of.
///
/// Integer microseconds since M47/T47.2: in `f32` milliseconds a
/// catch-up past about 2^24 periods stopped moving the remainder
/// (R7-F3).
#[derive(Clone, Copy)]
pub struct TimerSlot {
    kind: u64,
    key: u64,
    period: u64,
    remaining: u64,
    coalesced: u64,
}

/// A [`Timers`] of any capacity: what `App::timers` hands out, and
/// where every method lives — M92/T92.36. See [`AnyOutbox`] for the
/// shape.
pub struct AnyTimers<T: ?Sized = [TimerSlot]> {
    len: usize,
    refused: usize,
    /// Every firing ever coalesced, cancelled timers included.
    coalesced: u64,
    t: T,
}

/// What one [`AnyTimers::advance`] did — M47/T47.2.
///
/// `delivered` firings were pushed as descriptors; `coalesced` came due
/// with no room for them and were counted instead. Their sum is how many
/// periods elapsed, which is what `advance` returned alone until T47.2 —
/// counting refused pushes as fired (R7-F4).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Advanced {
    pub delivered: usize,
    pub coalesced: u64,
}

impl Advanced {
    /// Every period that elapsed, delivered or not.
    pub fn fired(&self) -> u64 {
        self.delivered as u64 + self.coalesced
    }
}

/// Milliseconds as whole microseconds, rounded half away from zero and
/// saturating: a period or a `dt` past `u64::MAX` µs (about 580,000
/// years) is held as that. The caller has refused NaN, infinities and
/// anything not above zero.
///
/// **Integers only** (M92/T92.31). An `f32` is a 24-bit integer times a
/// power of two, so the product with 1,000 is exact in a `u64` and the
/// power of two is a shift. It was `(ms as f64 * 1000.0).round() as u64`,
/// which does not build below `std` (`f64::round` is the standard
/// library's) and would link soft double-precision arithmetic on a
/// single-precision FPU. `to_us_is_the_f64_formula` holds the two equal.
fn to_us(ms: f32) -> u64 {
    let bits = ms.to_bits();
    let exp = ((bits >> 23) & 0xff) as i32;
    let frac = (bits & 0x7f_ffff) as u64;
    // `ms` is `m * 2^e` exactly; a subnormal has no implicit bit.
    let (m, e) = if exp == 0 { (frac, -149) } else { (frac | 0x80_0000, exp - 150) };
    let p = m * 1000; // under 2^34
    if e >= 0 {
        if (p.leading_zeros() as i32) < e { u64::MAX } else { p << e }
    } else if e <= -64 {
        0
    } else {
        // Half of the divisor added first: ties go up, as `round` sends
        // a positive tie away from zero.
        (p + (1u64 << (-e - 1))) >> -e
    }
}

/// `(n / d, n % d)` for a `d` above zero, **without the 64-bit division
/// routine** when both fit 32 bits.
///
/// A Cortex-M divides 32 bits in one instruction and 64 through a
/// library call that costs a timer firmware 864 B
/// (`docs/results-embedded.md`). A period and an overshoot in
/// microseconds fit 32 bits up to 71 minutes, which is every timer a
/// frame loop meets; past that the quotient comes from 64 rounds of
/// shift and subtract, which is slow and correct and needs no routine.
/// `div_rem_is_division` holds it to `/` and `%`.
fn div_rem(n: u64, d: u64) -> (u64, u64) {
    if n < d {
        return (0, n);
    }
    if n <= u32::MAX as u64 {
        // `d <= n` here, so it fits too.
        let (n, d) = (n as u32, d as u32);
        return ((n / d) as u64, (n % d) as u64);
    }
    let (mut q, mut r) = (0u64, 0u64);
    let mut i = 64;
    while i > 0 {
        i -= 1;
        // The shift cannot overflow. `r < d` on entry: a `d` up to 2^63
        // keeps `r` under it, and a larger one has a quotient of 0 or 1,
        // so nothing is subtracted before the last round and `r` is the
        // top bits of `n`, under 2^63 until then.
        r = (r << 1) | ((n >> i) & 1);
        if r >= d {
            r -= d;
            q |= 1 << i;
        }
    }
    (q, r)
}

/// Microseconds as milliseconds, for a deadline a loop sleeps on.
///
/// `f32` throughout, for the reason [`to_us`] is integers, and from two
/// 32-bit halves, because a 64-bit integer becomes a float through a
/// library routine on a 32-bit target and a 32-bit one through an
/// instruction. Exact up to 2^24 µs (16.7 s) and correctly rounded
/// there; past it each half is rounded to 24 bits first, which moves a
/// wait of hours by under a microsecond per second.
fn to_ms(us: u64) -> f32 {
    let (hi, lo) = ((us >> 32) as u32, us as u32);
    (hi as f32 * 4_294_967_296.0 + lo as f32) / 1000.0
}

impl AnyTimers {
    /// How many timers may run at once: the `N` it was made with.
    pub fn capacity(&self) -> usize {
        self.t.len()
    }

    /// Fire `(kind, key)` every `period_ms`. Returns whether it was
    /// taken; a non-positive or non-finite period is refused, because a
    /// zero period is an infinite loop and a `NaN` one never fires.
    ///
    /// **Every other period is accepted, up to `f32::MAX`**, and held in
    /// whole microseconds (at least 1, at most `u64::MAX`), so a shell
    /// turning [`AnyTimers::earliest`] into a wait must convert fallibly: a
    /// deadline above about 1.8e22 ms is no `Duration` and no `Instant`
    /// (R7-F10; `fulgurite-winit` waits without a deadline then, since
    /// M47/T47.1).
    ///
    /// **A `(kind, key)` already running is replaced, not added**
    /// (M91/T91.36, R-core-data-7): its period becomes `period_ms` and
    /// its next firing is a whole new period away; its coalesced count
    /// is kept. Until T91.36 a second `every` appended a twin that one
    /// [`AnyTimers::cancel`] did not stop, so "start" twice then "stop" left
    /// a timer firing. A replace is taken at capacity, since it adds
    /// nothing.
    pub fn every(&mut self, kind: u64, key: u64, period_ms: f32) -> bool {
        if !period_ms.is_finite() || period_ms <= 0.0 {
            self.refused += 1;
            return false;
        }
        let p = to_us(period_ms).max(1);
        if let Some(t) = self.t[..self.len].iter_mut().find(|t| (t.kind, t.key) == (kind, key)) {
            t.period = p;
            t.remaining = p;
            return true;
        }
        if self.len == self.t.len() {
            self.refused += 1;
            return false;
        }
        self.t[self.len] = TimerSlot { kind, key, period: p, remaining: p, coalesced: 0 };
        self.len += 1;
        true
    }

    /// Stop `(kind, key)`. Returns whether one was removed.
    pub fn cancel(&mut self, kind: u64, key: u64) -> bool {
        for i in 0..self.len {
            if (self.t[i].kind, self.t[i].key) == (kind, key) {
                self.t.swap(i, self.len - 1);
                self.len -= 1;
                return true;
            }
        }
        false
    }

    /// Advance every timer by `dt_ms` and push a descriptor for each
    /// period that came due, **as far as `out` has room**.
    ///
    /// **Catches up rather than skipping**, up to the outbox's capacity.
    /// A frame that took 80 ms with a 25 ms timer fires it three times,
    /// not once: a timer that silently drops ticks under load is a timer
    /// whose count depends on the frame rate. Past the outbox's free
    /// slots — a stalled host, or a retry after the panic screen before
    /// M47/T47.1 — the rest are **coalesced**: counted per timer
    /// ([`AnyTimers::coalesced`]) and in the return value, not pushed. An
    /// application that needs every tick reads the count; one that does
    /// not gets at most a full outbox after a stall.
    ///
    /// **Arithmetic, not a loop** (M47/T47.2, R7-F3): the number due is
    /// computed in one step in integer microseconds. It was a `while`
    /// adding the period to an `f32` remainder, which stopped moving past
    /// about 2^24 periods and never returned — `dt` 1e9 ms at 16 ms hung.
    pub fn advance(&mut self, dt_ms: f32, out: &mut AnyOutbox) -> Advanced {
        let mut done = Advanced::default();
        if !dt_ms.is_finite() || dt_ms <= 0.0 {
            return done;
        }
        let dt = to_us(dt_ms);
        for i in 0..self.len {
            if let Some((d, push)) = self.step(i, dt, out.room(), &mut done) {
                for _ in 0..push {
                    out.push(d);
                }
            }
        }
        done
    }

    /// Advance timer `i` by `dt` microseconds. When it came due, answers
    /// its descriptor and how many of its firings fit in `room`; the
    /// rest are coalesced here, and both go into `done`.
    ///
    /// One timer at a time so [`fire`] can borrow the application's
    /// timers and its outbox in turn: both come from `&mut A`, and a
    /// table's worth of copying is the only other way to hold the two.
    fn step(&mut self, i: usize, dt: u64, room: usize, done: &mut Advanced) -> Option<(Descriptor, usize)> {
        let TimerSlot { kind, key, period, remaining, .. } = *self.t[..self.len].get(i)?;
        if dt < remaining {
            self.t[i].remaining = remaining - dt;
            return None;
        }
        // Due at `remaining`, then every `period` after it.
        let over = dt - remaining;
        let (periods, into) = div_rem(over, period);
        // No overflow: `remaining` is at least 1, so `over` is under
        // `u64::MAX` and so is the quotient.
        let due = 1 + periods;
        self.t[i].remaining = period - into;
        let push = due.min(room as u64);
        let lost = due - push;
        self.t[i].coalesced += lost;
        self.coalesced += lost;
        done.delivered += push as usize;
        done.coalesced += lost;
        Some((Descriptor { kind, step: 0, payload: key }, push as usize))
    }

    /// Firings of `(kind, key)` coalesced for want of outbox room since
    /// it was started. `None` if no such timer is running.
    pub fn coalesced(&self, kind: u64, key: u64) -> Option<u64> {
        self.t[..self.len].iter().find(|e| (e.kind, e.key) == (kind, key)).map(|e| e.coalesced)
    }

    /// Every firing ever coalesced here, cancelled timers included.
    pub fn coalesced_total(&self) -> u64 {
        self.coalesced
    }

    /// How long until the soonest timer is due, in milliseconds.
    ///
    /// `None` when nothing is pending, which is what tells a loop to
    /// fall back to waiting indefinitely rather than spinning.
    pub fn earliest(&self) -> Option<f32> {
        self.t[..self.len].iter().map(|e| e.remaining).min().map(to_ms)
    }

    pub fn len(&self) -> usize {
        self.len
    }

    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    pub fn refused(&self) -> usize {
        self.refused
    }
}

/// What one [`drain`] did.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Drained {
    /// Descriptors [`App::now`] answered; each message was applied.
    pub answered: usize,
    /// Descriptors `now` declined, handed to the caller's `rest`.
    pub handed: usize,
    /// Whether any applied message reported a change.
    pub changed: bool,
}

/// What an application's tables have turned away, ever — M92/T92.36.
///
/// A capacity is the application's to choose, so a wrong choice has to
/// be visible: every table refuses and counts rather than dropping in
/// silence, and this is the counts in one place. All five are monotonic
/// over the tables' lives. Read by [`refusals`]; the `std` host keeps
/// the last reading (`Host::refusals`) and the agent publishes it in
/// `app.diagnostics`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Refusals {
    /// Pushes a full [`Outbox`] refused.
    pub outbox: usize,
    /// Timers a full [`Timers`] table refused, and nonsense periods.
    pub timers: usize,
    /// Declarations a full [`Subs`] refused. Always 0 without `std`,
    /// where nothing reads the set.
    pub subscriptions: usize,
    /// Timer firings that came due with no room in the outbox, counted
    /// instead of delivered.
    pub coalesced: u64,
    /// Platform requests a full `Requests` queue (the `request` module,
    /// which is `std`'s) refused (M92/T92.91, R-g-close-20). Always 0 without `std`, where
    /// no window drains the queue.
    pub requests: usize,
}

/// Read every table's refusal counters. An application with none of the
/// tables answers each hook with `None`, statically, and this is zeros.
pub fn refusals<A: App>(app: &mut A) -> Refusals {
    let mut r = Refusals::default();
    if let Some(o) = app.outbox() {
        r.outbox = o.refused();
    }
    if let Some(t) = app.timers() {
        r.timers = t.refused();
        r.coalesced = t.coalesced_total();
    }
    #[cfg(feature = "std")]
    if let Some(s) = app.subscriptions() {
        r.subscriptions = s.refused();
    }
    #[cfg(feature = "std")]
    if let Some(q) = app.requests() {
        r.requests = q.refused();
    }
    r
}

/// **A frame's timers**: advance the application's [`Timers`] by `dt_ms`
/// and push what came due into its [`Outbox`], as far as there is room.
///
/// The first step of a frame, before input is dispatched, so a firing is
/// drained — and, when [`App::now`] answers it, applied and painted — in
/// the frame that found it due. The rest of what `advance` promises
/// holds: catch-up up to the outbox's room, and the remainder coalesced
/// and counted on the timer. **Timers and no outbox coalesce every
/// firing**: nothing could carry them.
///
/// An application without timers answers `App::timers` with the provided
/// `None`, statically, and this compiles to nothing.
pub fn fire<A: App>(app: &mut A, dt_ms: f32) -> Advanced {
    let mut done = Advanced::default();
    let n = match app.timers() {
        Some(t) => t.len(),
        None => return done,
    };
    if n == 0 || !dt_ms.is_finite() || dt_ms <= 0.0 {
        return done;
    }
    let dt = to_us(dt_ms);
    for i in 0..n {
        let room = app.outbox().map_or(0, |o| o.room());
        let Some((d, push)) = app.timers().and_then(|t| t.step(i, dt, room, &mut done)) else {
            continue;
        };
        if let Some(o) = app.outbox() {
            for _ in 0..push {
                o.push(d);
            }
        }
    }
    done
}

/// **A frame's outbox, drained**: every descriptor it held on entry,
/// oldest first.
///
/// Each is offered to [`App::now`] first. An answer is applied on the
/// spot through `App::apply`, with the state and not the application,
/// as an inbox message is; the caller marks what [`Drained::changed`]
/// reports the way it marks a message. What `now` declines goes to
/// `rest`: the `std` host pairs it with `App::job_for` and its spawner,
/// and a host with neither counts it ([`Drained::handed`]).
///
/// After dispatch and before `App::update_marked`, which is what puts a
/// firing on screen in the frame that drained it.
///
/// **As many as it held on entry.** A message applied here may push, and
/// what it pushes waits for the next drain: without that bound, a
/// message that re-arms itself would never let the frame end. Each
/// request is taken before it is answered, so its slot is free to the
/// message it becomes.
///
/// **Rule 3 of `docs/events-decision.md` holds by construction.** A
/// descriptor is three `u64`s, it is resolved by the build loaded at this
/// call, and nothing is in flight afterwards.
pub fn drain<A: App>(app: &mut A, mut rest: impl FnMut(&mut A, Descriptor)) -> Drained {
    let mut out = Drained::default();
    let n = app.outbox().map_or(0, |o| o.len());
    for _ in 0..n {
        let Some(d) = app.outbox().and_then(|o| o.pop()) else {
            break;
        };
        match A::now(d) {
            Some(m) => {
                out.answered += 1;
                out.changed |= A::apply(app.state_mut(), m);
            }
            None => {
                out.handed += 1;
                rest(app, d);
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The integer conversion is the `f64` formula it replaced, bit for
    /// bit: every power of two, every decade, the ties, and a sweep of
    /// bit patterns across the positive range.
    #[test]
    fn to_us_is_the_f64_formula() {
        let old = |ms: f32| (ms as f64 * 1000.0).round() as u64;
        let mut checked = 0u32;
        let mut check = |ms: f32| {
            if ms.is_finite() && ms > 0.0 {
                assert_eq!(to_us(ms), old(ms), "to_us({ms:e}) [{:#010x}]", ms.to_bits());
                checked += 1;
            }
        };
        // Every positive bit pattern on a stride coprime to 2^32, plus
        // the neighbours of every exponent boundary.
        let mut b = 1u32;
        while b < 0x7f80_0000 {
            check(f32::from_bits(b));
            b = b.saturating_add(104_729);
        }
        for e in 0..255u32 {
            for d in [0u32, 1, 2, 0x7f_fffe, 0x7f_ffff] {
                check(f32::from_bits((e << 23) | d));
            }
        }
        // Ties: k + 0.5 µs is k/1000 + 0.0005 ms, exact only where the
        // f32 holds it; these are.
        for ms in [0.0005f32, 0.0015, 0.5, 1.5, 120.0, 16.667, 1e-9, 1e9, 1.8e19, 1.9e19, f32::MAX, f32::MIN_POSITIVE] {
            check(ms);
        }
        assert!(checked > 20_000, "the sweep ran: {checked} values");
        // And the three a reader can check by eye.
        assert_eq!(to_us(120.0), 120_000);
        assert_eq!(to_us(0.0005), 1, "a tie rounds away from zero");
        assert_eq!(to_us(f32::MAX), u64::MAX, "saturates");
    }

    /// The outbox is a ring: order survives a wrap, and a pop frees the
    /// slot it took.
    #[test]
    fn the_outbox_keeps_order_across_a_wrap() {
        let d = |n: u64| Descriptor::new(n, n);
        const CAP: usize = 5;
        let mut o: Outbox<CAP> = Outbox::new();
        assert_eq!(o.capacity(), CAP);
        let mut next = 0u64;
        let mut want = 0u64;
        // Fill, take some, refill past the array's end, many times over.
        for round in 0..(CAP * 9) {
            while o.push(d(next)) {
                next += 1;
            }
            assert_eq!(o.len(), CAP);
            assert_eq!(o.room(), 0);
            for _ in 0..(1 + round % CAP) {
                assert_eq!(o.pop(), Some(d(want)), "round {round}");
                want += 1;
            }
        }
        // One refusal a round: the push that found it full.
        assert_eq!(o.refused(), CAP * 9);
        // A short buffer takes the oldest and leaves the rest queued.
        while o.push(d(next)) {
            next += 1;
        }
        let held = o.len();
        assert_eq!(held, CAP, "setup: the queue is full again");
        let mut short = [Descriptor::default(); 2];
        assert_eq!(o.drain_into(&mut short), 2);
        assert_eq!(short, [d(want), d(want + 1)]);
        assert_eq!(o.len(), held - 2, "what did not fit stays queued");
        let mut buf = [Descriptor::default(); CAP];
        let n = o.drain_into(&mut buf);
        assert_eq!(n, held - 2);
        for (i, got) in buf[..n].iter().enumerate() {
            assert_eq!(*got, d(want + 2 + i as u64));
        }
        assert!(o.is_empty() && o.pop().is_none());
    }

    #[test]
    fn div_rem_is_division() {
        let mut n = 0u32;
        let mut check = |a: u64, d: u64| {
            assert_eq!(div_rem(a, d), (a / d, a % d), "{a} / {d}");
            n += 1;
        };
        let edges = [1u64, 2, 3, 7, 1000, 120_000, u32::MAX as u64 - 1, u32::MAX as u64, 1 << 32, (1 << 32) + 1,
            1 << 63, (1 << 63) + 1, u64::MAX - 1, u64::MAX];
        for &a in &edges {
            for &d in &edges {
                check(a, d);
            }
            check(0, a);
        }
        // A sweep through both paths, from a fixed-seed xorshift.
        let mut x = 0x9e37_79b9_7f4a_7c15u64;
        let mut next = || {
            x ^= x << 13;
            x ^= x >> 7;
            x ^= x << 17;
            x
        };
        for _ in 0..20_000 {
            let (a, d) = (next(), next());
            check(a, d.max(1));
            check(a, (d >> 40).max(1));
            check(a >> 34, (d >> 50).max(1));
        }
        assert!(n > 60_000, "the sweep ran: {n} divisions");
    }

    #[test]
    fn to_ms_is_exact_where_a_deadline_lives() {
        for us in [1u64, 999, 1000, 120_000, 16_667, (1 << 24) - 1] {
            assert_eq!(to_ms(us), (us as f64 / 1000.0) as f32, "{us} µs");
        }
        // Past 2^24 µs it is within an ulp of the double's answer.
        for us in [1u64 << 24, 3_600_000_000, u32::MAX as u64, 1 << 32, (1 << 40) + 12_345, u64::MAX] {
            let (a, b) = (to_ms(us), (us as f64 / 1000.0) as f32);
            assert!((a - b).abs() <= 2.0 * b * f32::EPSILON, "{us} µs: {a} against {b}");
        }
    }
}
