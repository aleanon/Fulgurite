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

*Built 2026-11-22: the premise was false, and nothing was deferred.* The
window had presented the state, inside the agent request: `input.click`
pumps and presents there (`Live::present_counted`), and its one pump both
spawns the sipper and, a few microseconds later, drains its progress
slot. Under load the worker ran all 10,000 values in between, so the
click's own present showed "sip 9999" and the loop's redraw after it had
no damage: "presents 0, skipped 1". `app.presents` counted only the
loop's presents. The order the test sets up is any click whose
consequence lands in its own pump: tasks-drive's swatch click read "in
the request 0 (want 1), the loop's 0, skipped 1" at the parent, on a
quiet machine. `app.presents` now counts a request's presents as
`in_requests` (and its dropped ones in `dropped`), and the sipper's
bound adds them. The sipper's own order needs the load: under 64 busy
loops, one run in three met it again and passed.

**T93.1 — R-g-close-72: app.quit is sometimes not answered.** The window
hands the reply to the transport thread and then quits, so the process
can exit before the reply is written. Show it red with an order (hold
the transport's write until the loop has exited), then make the loop
wait for the reply to be written, with a hang ceiling.

*Checked 2026-11-22: the premise is false at `ea5dce3b`, and the task
was stopped there.* `3cc32716` (M92/T92.100) fixed it, and M92's ledger
row says so: the transport counts every request from its line read to
its reply's last byte written (`ANSWERING`), and `run` calls
`fulgurite_agent::transport::drain` with a 2 s ceiling after `run_app`
returns. The showing is the one this task asks for, an order:
`crates/fulgurite-agent/tests/transport.rs`,
`a_reply_handed_over_before_the_process_ends_arrives`, holds the write
with a 16 MiB reply its reader does not read for 500 ms (red at 0 B with
the drain answering at once). It passes at `a0df46bb`. What that test
does not reach is the window's own call: with the `drain` call in `run`
deleted, nothing goes red deterministically (read, not injected).
`scripts/live/launch.py`'s "app.quit was not answered" is the only check
of a real window's quit reply, and it fails only when the race is lost,
because an `app.quit` reply is a few bytes and fits the socket's
buffers. That gap is reported, not built here.

**T93.2 — R-g-close-70: a refused CPU adapter keeps the GPU instance's
memory.** Under `Prefer::Auto` on a machine with only a CPU rasteriser,
the window keeps about 117 MB more resident than a software build. Ask
whether a non-CPU adapter exists before opening the instance with every
back end. The gate is a count or a size (resident memory against the
software build, beside its bound), read under lavapipe, which is
exactly the machine the finding is about. A figure that wall-clock
noise could move does not gate.

*Built 2026-11-22: fixed in part.* Under `Auto` the GPU crate lists
Vulkan's adapters on a Vulkan-only instance first, and when every one is
an adapter `Auto` refuses, it starts no other back end. The gate is a
count of the instances opened with each API (`instances_with`), in
`cpu_adapter.rs`'s live half under `just gpu`'s lavapipe-only loader:
"Vulkan 1, with GL 1 (want 0)" at the parent, Vulkan 1 and GL 0 after.
Resident memory under `Auto` went from 136.5 to 76.4 MB (software 18.9),
which is GL's half. The rest is the look itself, because listing
Vulkan's adapters loads lavapipe and dropping the instance does not
unload it. What it gives up: a GPU only GL can drive, on a machine that
also has lavapipe, gets the software canvas under `Auto`; the owner
accepted that trade on 2026-11-23.
`docs/results-gpu.md` §5 ("A refusal starts only Vulkan") has the
figures.

**T93.3 — R-g-close-53: a frame on the `alloc` tier that outgrows the
heap ends the program.** Choose between the finding's two shapes, a
fallible frame-path growth that materialises what fits and counts the
truncation, or a window cap the consumer sets and a stated worst case
per construct. Take the one with the smaller firmware cost, judged by
K4 (`just firmware-delta <parent>`, 550 B on the `size` profile), and
extend `fixtures/embedded/tests/heap_exhaustion.rs` so the 4,096-row
case no longer aborts.

*Built 2026-11-22: shape (b), the consumer's cap.* Both shapes were
prototyped and linked for thumb on `size`. K4 reads +0 B for either on
all six gated firmwares, because none links a repeater, so they were
judged on a scratch probe that does: (b) +234 B (+258 B used), (a)
+504 B (+508 B used), and (a) leaves a row's own allocations infallible.
`Repeat::with_window_cap` and `Repeat::heap_bound` ship, and the bound is
exact, because four buffers now reserve exactly. The 4,096-row ask
completes once the consumer caps it. Uncapped, it still aborts, since
that is the policy, and the test still records it.
`docs/results-embedded.md` ("When the heap runs out") has the figures.

## 2. Close

M93 closes on a green `just ci-verify` for its last commit (with
`--allow-skip` while the NVIDIA driver is not loaded), cited here and in
AGENT.md's queue. M62 starts after it.

**CLOSED 2026-11-23: `just ci-verify --allow-skip 194263d4` green** (38
steps, 0 failed, 3 skipped: the GPU step and leg, the NVIDIA driver not
loaded, and the allowed zero-test binaries). R-g-close-74 and -53 are
fixed, -70 is split (the GL half fixed, the Vulkan half measured), -72
was already fixed in M92, and T93.1 filed R-g-close-76.

## 3. What building found

*(Filled in as the tasks land.)*

- **T93.3: K4 cannot judge a construct that no gated firmware links.**
  `just firmware-delta` read +0 B for both shapes. The choice was made on
  a probe binary, and its method is in `docs/results-embedded.md`. Making
  the bound exact cost more than the cap itself: about 230 B of the +234.
  Tightening the test's text allowance to the text the rows actually hold
  found a fourth inexact buffer, the style row, which `Vec`'s minimum
  capacity put 252 B past the bound.

- **T93.2: a library that is loaded stays loaded.** Dropping a wgpu
  instance did not give its back ends' memory back, so the only saving
  was not to start one, and the only way to know a back end has nothing
  worth starting is to start it. The fix trades one back end's memory
  for a GPU only the other can drive, which is a default's trade and is
  written down beside the figures.

- **T93.0: a counter that missed half the presents read as a window
  that presented nothing.** The finding was filed as a pacing defect
  from a gate's number, and the number was the gate's: `app.presents`
  counted the loop's presents and not the ones an agent request makes
  itself. A count a gate bounds by must cover every path that does the
  thing it counts, and the first question about an impossible reading
  is which path the counter does not see.
