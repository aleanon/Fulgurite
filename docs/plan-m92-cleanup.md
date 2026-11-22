# M93 — four defects M92 left open

> **Written 2026-11-22, on the owner's word** ("start cleanup and move
> straight to M62 after that"). M92 (`docs/plan-goal-fixes-d06e7bec.md`)
> closed with 18 findings open. Most of them are figures owed to the
> reference GPU or a quiet machine, or tooling. Four are defects a user
> can meet, and this milestone fixes those four, before M62 starts.
>
> The findings are written up in `docs/results-review-d06e7bec.md` §7,
> and their status lives in M92's appendix ledger
> (`python3 scripts/check_review_ledger.py m92`), which this milestone
> updates rather than starting a ledger of its own.

M92's protocol applies unchanged (its §1, and AGENT.md's "Tests must be
shown to fail"): each finding is shown red on the code as it stands
before it is fixed, one finding per commit, and **no test this
milestone adds may depend on wall-clock time or an idle machine**
(`docs/results-load-independence.md`). A finding whose showing will not
go red closes as `not-reproduced`, never as fixed on the reading.

## 1. Tasks

**T93.0 — R-g-close-74: a deferred present that nothing wakes.**
Under load a window whose state had changed presented nothing for 60 s
after a click. Find what defers the present and what should wake it,
and show it red on a stepped clock or an order the test sets up, not on
load. Fix in `crates/fulgurite-winit`.

**T93.1 — R-g-close-72: app.quit is sometimes not answered.** The window
hands the reply to the transport thread and then quits, so the process
can exit before the reply is written. Show it red with an order (hold
the transport's write until the loop has exited), then make the loop
wait for the reply to be written, with a hang ceiling.

**T93.2 — R-g-close-70: a refused CPU adapter keeps the GPU instance's
memory.** Under `Prefer::Auto` on a machine with only a CPU rasteriser,
the window keeps about 117 MB more resident than a software build. Ask
whether a non-CPU adapter exists before opening the instance with every
back end. The gate is a count or a size (resident memory against the
software build, beside its bound), read under lavapipe, which is
exactly the machine the finding is about. A figure that wall-clock
noise could move does not gate.

**T93.3 — R-g-close-53: a frame on the `alloc` tier that outgrows the
heap ends the program.** Choose between the finding's two shapes, a
fallible frame-path growth that materialises what fits and counts the
truncation, or a window cap the consumer sets and a stated worst case
per construct. Take the one with the smaller firmware cost, judged by
K4 (`just firmware-delta <parent>`, 550 B on the `size` profile), and
extend `fixtures/embedded/tests/heap_exhaustion.rs` so the 4,096-row
case no longer aborts.

## 2. Close

M93 closes on a green `just ci-verify` for its last commit (with
`--allow-skip` while the NVIDIA driver is not loaded), cited here and in
AGENT.md's queue. M62 starts after it.

## 3. What building found

*(Filled in as the tasks land.)*
