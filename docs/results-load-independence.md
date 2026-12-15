# Load independence: which gates read the clock, and what each became

*2026-11-21. The owner's rule: none of the tests run before a commit may
depend on the machine being idle. The reference machine is a desktop in
use, with a 1-minute load of 5 to 10 from its owner's own programs, and
`just ci` runs on it.*

This is an inventory of every check in a `just ci` step that reads
wall-clock time or depends on scheduling, and what each was changed to.
Rows still marked **open** have not been changed yet, and each one says
what it depends on. Nothing in a measurement recipe is listed
(`just compare`, `just consumers`'s timings, the bench-locked benches,
kill-rule readings); `scripts/bench_lock.sh` is reached by no CI step
(checked: only the `bench-lock`, `compare` and `a11y-cost` recipes call
it, and none is in the `check` closure or the ci-only list in `scripts/ci.sh`).

## How a check is made load-independent

Five forms, strongest first. The class column below uses these letters.

- **T, time to work.** The claim is about work, so count the work, or
  time it on the thread's own CPU clock (`CLOCK_THREAD_CPUTIME_ID`, which
  preemption does not move), with the arms interleaved so a burst of
  load lands on all of them. A complexity claim keeps its ratio and its
  bound. The helper is `crates/fulgurite-shell/tests/support/patience.rs`.
- **O, an order instead of a race.** A job that "takes 400 ms" becomes
  a job that runs until the test releases it, so "the quick one landed
  first" is an order the test sets up, not a race the scheduler decides.
- **W, a wait for the condition.** A fixed sleep before a check becomes
  a poll of the state the test is about, with a ceiling that only catches
  a hang (60 s, `patience::HANG`), and the time it took printed.
- **C, a hang ceiling.** A timeout on something that always finishes is
  raised to a ceiling load cannot reach, and the real time is printed.
  A ceiling that decides only a test that would otherwise wait for ever
  is not a time claim.
- **M, moved out.** A genuine time claim that cannot be made
  load-independent leaves the gate for a measurement recipe, and the gate
  keeps a load-independent proxy where one exists.

## The inventory

Status `fixed` names the commit; `open` says what the row still depends
on. Line numbers are at `cd910692`.

### Rust tests (`dev-shape`, `test-crates`, `fixtures`)

| test | claim | what depended on load | class | status |
|---|---|---|---|---|
| shell `textarea_scale.rs` `a_keystroke_scales_linearly_with_the_document` | a keystroke costs its text, not its text squared | wall-clock minima, one size timed after the other; failed at load 42 | T | fixed |
| widgets `markdown_m69.rs` `set_str_is_linear` | parsing is linear | the same shape | T | fixed |
| shell `ledger.rs` `a_slow_job_does_not_hold_a_quick_one_back` | a busy worker does not hold a second job | a 400 ms sleep beside a 1 ms job and a 300 ms bound | O | fixed |
| shell `ledger.rs` `threads_jobs_leave_the_ledger_when_they_land` | the ledger empties | a 5 s ceiling | C | fixed |
| shell `timers.rs` `a_huge_dt_returns_within_the_watchdog` | a stalled `dt` does not hang the catch-up | a 200 ms watchdog, and `took < 200 ms` asserted | C | fixed |
| shell `timers.rs` `twenty_firings_create_at_most_the_pool` | the pool caps threads | a 5 s wait for the firings | C | fixed |
| shell `capacities.rs` `a_programs_workers_are_the_pool_its_window_installs` | a program's worker count is its pool | overlap of 30 ms sleeps decides "more than one thread"; a 10 s ceiling | O, C | fixed |
| shell `failure.rs` (two tests) | a panicking job delivers a failure, and is counted | 500 pumps 1 ms apart, about 0.5 s | C | fixed |
| shell `spawner.rs` `threads_arrives_within_a_bounded_number_of_pumps` | a threaded result arrives | 200 pumps 1 ms apart | C | fixed |
| shell `batch.rs` `a_batch_promises_arrival_not_order` | three results arrive | 500 pumps 1 ms apart | C | fixed |
| shell `agent_settled.rs` | a job in flight is not settled; a subscription is not waited on | a 100 ms job must still be running when asked; a 30 s subscription must outlive the binary's tests | O | fixed |
| shell `sipper.rs` `no_sipper_blocks_while_nothing_drains` | `progress` never blocks with nothing draining | bodies must return in 50 ms; timer ticks over 3 s of wall clock, plus or minus 1 | T, W | fixed |
| shell `subscriptions.rs` stop, re-key, declared, stop-ignoring | a stopped subscription stops | a 35 ms sleep must let the ticker send; 200 ms for the new key to deliver; a 20 ms sleep before a freed slot is reused; 2 to 5 s ceilings | W | fixed |
| shell `subscriptions.rs` `two_endless_subscriptions_leave_a_timer_room_on_a_two_worker_pool` | endless subscriptions leave a timer room | a 20 ms timer over 400 ms of wall clock, at least 5 landings | T | fixed |
| shell `boot_jobs_wake.rs` | a boot job's result wakes the window | 10 s ceilings | C | fixed |
| shell `image_decode.rs` gif screen | a decode's limit holds | a 10 s ceiling | C | fixed |
| shell `video.rs` `a_feed_is_paced_to_its_pts` | a feed is paced | the stepped clock's 5 s give-up; a 20 s setup ceiling | C | fixed |
| shell `font_heap.rs` coverage | a coverage question parses nothing | until M95/T95.14 (R-i-gates-3) this row said "timings printed only" while both tests asserted a question's wall-clock time at most 10% of its face's parse's, the two timed one after the other; 20 ms of sleep inside a question's span failed both with nothing parsed | — | fixed: the time asserts dropped, the times printed; parse and heap counts judge |
| agent `transport.rs` `a_reply_is_not_held_for_an_ack` | a reply is one write, not held by Nagle | median round trip under 10 ms | T: the least of 16 round trips, since the stall is a 40 ms floor | fixed |
| agent `transport.rs` `a_dripping_client_does_not_hold_a_refusal` | a refusal ends on a deadline | open for under 1 s against a 250 ms deadline | C | fixed |
| agent `transport.rs` idle client, seventeenth connection, flood, bind | various | 1 to 2 s read timeouts; a 100 ms sleep before a freed slot is reused; a child given 2 s to start | C, W | fixed |
| winit `agent_transport.rs` | the window serves through the transport | 2 s timeouts; 200 and 300 ms waits for the first frame and the redraw; the clipboard cases' wait for a label that already matched | C, W | fixed |
| wgpu `parity.rs` `readback_cost` | K88c: a 1080p readback costs at most 100 ms | a median time | M: `just readback-cost`; `just gpu` keeps the setup checks | fixed |
| lss `hostile.rs` | every input terminates | a 2 s no-progress deadline on the wall clock; the harness's own test needs input 0 to finish within 200 ms | T | fixed |
| winit `surface_drop.rs` timing | — | printed only | — | no verdict |
| driver-gate `pacing.rs`, embedded `timer.rs`, `timers.rs` fake-clock tests | — | already on a stepped clock | — | load-independent |

### Build-time gates (`release-shape`, `selftest-slow`)

| gate | claim | what depended on load | class | status |
|---|---|---|---|---|
| `just const-budget` | 3,711 nodes' const tables build in under 5 s | a clean build timed with `date` and stopped by `timeout 6`; missing from this inventory until M95/T95.14 (R-i-embedded-4) | T: the build's CPU time (`/usr/bin/time`'s user + system), stopped by `ulimit -t 6`; the `timeout` left is a 600 s hang ceiling | fixed |

### Live legs (`live`, `selftest-live`, `adversary-plant`)

From a full read of every script `scripts/live.sh` lists and what they
import. Short ceilings (class C) are listed per script rather than one
by one.

| leg | check | what depends on load | class | status |
|---|---|---|---|---|
| launcher `scripts/live/launch.py` | `app.quit` exits within 2000 ms | wall-clock exit time; every `--stop quit` leg | C: the exit within 60 s (the launcher's quit ceiling), its time printed | fixed |
| `live-gate` (all three), `ui_check.py` | click-to-present latency at most 100 ms; frame p95 at most 16 ms | measured latencies | M: judged under `FULGURITE_MEASURE=1` (`just ui-budgets`); the gate keeps "every click's frame carried its latency" and "the frames were timed" | fixed |
| `wake-gate` | a send wakes an idle window | a 5 s deadline counted from process start, so it includes window creation | C: 60 s, the launcher's 120 s | fixed |
| `tasks-drive` | ticks, cancels, settles | tick counts within one of the wall clock's periods; a cancel or a settle read must land inside a 400 ms job; 4 s settles | R: the tick floors are half the periods (the defect reads about one); the 400 ms-job reads stay, see below | fixed in part |
| `panic-drive` | a panic screen does not spin; a retry is not handed the screen's time | wakes counted as voluntary plus involuntary switches; 0.2 to 0.5 s sleeps before pixel and tick checks; the retry's clock started after its reply | R: voluntary only (T92.0's rule); W: each check waited for; the clock starts before the retry | fixed |
| `windows-drive` | window lifecycle, a daemon's timer | a closed window must reap in 2 s; tick counts within one of the wall clock's; one present after fixed sleeps | C: 60 s; R: half the periods | fixed in part |
| `motion-present` | motion coalesces, presents follow frames | setup floors of 20 redraws and 20 presents a second; exactly one present after one 0.6 s sleep | R: floors 5 and 3, which only prove the input landed; W: the present is waited for, then the old 0.6 s for a second | fixed |
| `present-rate` | an animation presents at most 1.25 times the display rate | a setup floor of half the display rate, which load can push a running spinner under | R: the floor is a tenth; the ceiling, which load cannot cross, is unchanged | fixed |
| `widget-drive` image, video, surface, nav | animation and playback actions | presents for a 10 fps image 9 to 11 over a slept second; first change within 250 ms; K84c layout median at most 100 µs; scrub position within one frame while playing; 0.15 s setup sleeps | R: at most one present a 100 ms frame over the span measured, at least 3; W: the first change waited for (the press that must not play keeps 250 ms); the scrub bound carries the reads' own time; M: K84c's median under `FULGURITE_MEASURE=1` only | fixed |
| `widget-drive` harness (`scripts/drive/harness.py`) | `ui.lint` gains nothing; D6, the damaged frame equals a full repaint | the lint read and D6's settle (3 s at most, then the last read) could land mid-transition: W1001, W1003, W1005 and one Toast D6 diff, 1 to 5 actions of 185 a Boundaries leg under 64 busy loops, none quiet (*corrected by M102/T102.18*: the W1003 was no transition but a finding every open sheet carried, which a baseline read before the sheet opened made look gained; `Veil::clips_children` fixes it) | W: on the failing path only, settle with the 60 s ceiling and read again; a finding the settled frame still has is the action's | fixed |
| `hot-window-drive` | a swap lands; a panel's timer redraws it and not the primary | 2 s polls; three panel presents within one 1.2 s sleep, which failed at 4x oversubscription (16 redraws that presented nothing) | W: the three presents waited for, the primary held unchanged over the same span; the 2 s polls stay, open | fixed in part |
| `gpu-parity` | parity, drop switch | 3 s settles; 4 to 8 retries in 3 s idle | W, R | open |
| `resume-drive` | resume reloads images | a fixed-clock hook at 4 and 8 s from process start; a slow launch puts the first shot after it | W | open |
| `shader-drive` | shader resume | a hook at 10 s from process start | W | open |
| `idle-count 15` | an idle window does not wake; a timer keeps drawing | the timer floor is one frame per 120 ms period | counts, already (T92.0); the floor has 2x headroom: under 64 busy loops the timer read 250 frames for 125 periods, covered 252 | measured, unchanged |
| `a11y-drive`, `tray-drive`, `device-lost`, `windows-rss`, `mobile-drive` | various | 3 to 10 s polls; the tray's Quit must exit in 2 s | C: the tray's exit within 60 s; the 3 to 10 s polls stay, open | fixed in part |
| `consumers-rss` | idle memory | values printed, not judged; the quiet-machine wait is in the timed modes only | — | no verdict |

## Measured under load

Each changed test was run quiet and under synthetic load: 64 busy-loop
processes (`while :; do :; done`) on the 32-thread reference machine,
twice its core count, as the R-g-close-57 investigation did with 40.
The load average is printed beside each run.

| test | injection (red) | quiet | under load |
|---|---|---|---|
| `a_keystroke_scales_linearly_with_the_document` | `line_of` searches every line: ratio 104.2 against 25 | pass, ratio 14.5 at load 25 | 5/5, ratio 10.0 to 10.5 at load 32 to 39 |
| `set_str_is_linear` | each line's offset re-scanned from byte 0: ratio 44.1 | pass, ratio 10.4 | 5/5 |
| `a_slow_job_does_not_hold_a_quick_one_back` | the pool starts one worker: the quick job never lands, and the wait fails at 60 s | pass | 5/5 |
| `a_programs_workers_are_the_pool_its_window_installs` | `Threads` starts one worker: "with room for three, six overlapping jobs used more than one (1)" | pass | 5/5 |
| `a_task_in_flight_is_not_settled_until_its_result_is_applied` | `settled` ignores pending tasks: "settled with a job in flight" | pass | 5/5 |
| `no_sipper_blocks_while_nothing_drains` | `progress` waits for its slot to drain: "progress blocked" | pass | 5/5 |
| `two_endless_subscriptions_leave_a_timer_room_on_a_two_worker_pool` | a long job takes a pool worker: 0 of 20 periods landed | pass | 5/5 |
| `just const-budget` (M95/T95.14) | the slow tier's two quadratics: "stopped at 6060 ms of CPU" (and 6,069, 6,080 twice), red on both reruns of each | 600 ms of CPU (the old recipe: 926 ms of wall) | pinned to cores 30-31 beside 16 busy loops on them, 8x oversubscribed: 950 ms of CPU, pass; the old recipe read "stopped at 6033 ms, over the 5000 ms budget" there |
| `font_heap.rs` coverage (M95/T95.14) | `Slot::covers` answers from the parsed face: "parsed 3 fallback faces", "the label parsed 10 faces, 2 draw it"; a 20 ms sleep inside a question's span, which failed both tests before, passes them | pass | (the sleep is the load case: preemption inside the timed span) |

The rest of the shell batch (timers, failure, spawner, batch,
boot_jobs_wake, image_decode, video, the other subscription tests) only
had a ceiling raised or a sleep replaced by a wait; each still fails
under the injection it was committed with, because the injection is a
hang or a missing result, which no ceiling hides. Every binary in the
batch: 3/3 quiet, 5/5 under 64 busy loops (load average 48 to 81 with
other agents' builds beside it).
| `a_reply_is_not_held_for_an_ack` | the reply written in pieces: least 40.47 ms against 10 (median 41.08) | pass, least 0.12 ms | 8/8 |
| `a_dripping_client_does_not_hold_a_refusal` | the deadline reset on every read (R-agent-6's defect): open 15,009 ms against 10,000 | pass, 351 ms | 8/8 |
| `a_seventeenth_connection_is_refused_and_sixteen_answer` | a slot never given back: "slots were not given back", at the 30 s ceiling | pass | 8/8 |
| `the_harness_names_a_parse_past_the_deadline` | the worker's CPU clock frozen: "want the CPU deadline on input 1, got Deadline { input: 1, blocked: true }" | pass | 8/8 |
| winit `agent_transport.rs` journal case | no redraw asked and no catch-up: 0 changes | pass | 8/8 |
| winit `agent_transport.rs` clipboard cases | the press never asks for the read: both cases fail; under the old wait the refusal case passed | pass | 8/8 |
| `readback_cost` | a bound of 0 under `FULGURITE_MEASURE=1`: "K88c fired"; unset, the same test passes | lavapipe at first (the NVIDIA driver was not loaded); on the RTX 4070, 2026-11-27, `just readback-cost` at load 2.6: median 1.74 ms of 8 (min 0.90, max 9.67), bound 100 ms | not judged under `just gpu`; `just readback-cost` 3/3 on the RTX under 64 busy loops (32 threads): medians 6.57, 5.22 and 3.41 ms (max 39.85), bound 100 ms |

## The live legs, quiet and loaded

`DISPLAY=:73` (Xephyr), `FULGURITE_ALLOW_SKIP=1` because the NVIDIA
driver is not loaded (`gpu-parity` skips 77).

| run | load | result |
|---|---|---|
| `just live` before the changes | quiet (load 10 to 25 from other agents) | 21 of 23 passed, `gpu-parity` skipped; `consumers-rss` failed on a binary its own build no longer makes, which `6cbbc9eb` fixed beside this work |
| `just live` with the script changes | 64 busy loops (load 64 to 110) | 17 passed: the two live-gate legs on this doc's own first proxy (all five clicks timed, itself a race, now at least one); `widget-drive` on one Menu lint read (W1001, see below); `hot-window-drive` while a second set of 64 loops ran by mistake (load 110), now a wait; `consumers-rss` as above |

Before the last commit, at `5bbd1607` plus the tasks-drive change below:

| check | quiet (load 3 to 30) | under 64 busy loops (load 58 to 78) |
|---|---|---|
| `just static` | pass | pass |
| `just selftest` | pass | pass |
| workspace nextest, `FULGURITE_REQUIRE_FONTS=1`, without the GPU crate | pass | pass |
| `scripts/test_crates.sh` | pass | 10 of 11 crates; `fulgurite-wgpu`'s `downlevel` binary died on SIGSEGV once in its run, then 1 in 20 alone and 0 in 16 more (8 single-threaded): **open**, not shown to be ours |
| `just fixtures` | pass | pass |
| `just adversary-plant`, `just selftest-live` | pass (the planted weaknesses still caught) | not run |
| `just live` | 22 of 23, `gpu-parity` skipped | 20 of 23: `tasks-drive` (the sipper, below), `mobile-drive` (the emulator relaunched the activity mid-drive, R-g-close-55's known hang: **open**), `gpu-parity` skipped |

**tasks-drive's sipper check, under load.** It read the label before the
presents counter caught up, and under load the last frame was still
unpresented: fixed by waiting for the count, which nothing else can
satisfy on that idle window. Three loaded runs after the fix: 2 passed,
and one had **no present at all for 60 s** after the click (presents 0,
skipped 1), with the label already reading "sip 9999". That is no longer
the drive's race. A window whose state moved and that never presented it
looks like a deferred present that nothing wakes, a framework defect the
load exposes. It is **open**, reported for a finding id and not fixed
here.

**Attributed and fixed by M93/T93.0 (R-g-close-74, 2026-11-22): nothing
was deferred, and the window had presented.** `input.click` pumps and
presents inside the request, and the click's pump spawns the sipper (the
outbox drain) and then drains its progress slot (the deferred drain) a
few microseconds later. Under load the window thread was descheduled
between the two while the worker ran all 10,000 values, so the click's
own present showed "sip 9999", and the loop's redraw after it found no
damage and skipped: "presents 0, skipped 1". `app.presents` counted only
the loop's presents. It now counts a request's own as `in_requests`, and
the sipper bounds what it read by both. The mechanism is shown on every
machine by tasks-drive's swatch click (red at the parent: "in the request
0 (want 1), the loop's 0, skipped 1"); the sipper's order needs the load,
and under 64 busy loops one of three runs met it again and passed
("the loop's 0, in requests 1, skipped 1").

## What doing it found

- **A long poll can be satisfied by the wrong event.** Replacing the
  journal case's 300 ms sleep with a 60 s poll made it green under the
  injection it exists for (no redraw requested): some later frame from
  elsewhere fed the journal within the minute. The fix was no wait at
  all, because since R-g-close-57 a journal read draws the frame it is
  owed. A wait for a condition is only as strong as the condition: if
  something other than the mechanism can make it true, the ceiling turns
  a race into a vacuous pass.
- **A condition that is already true is no wait.** The clipboard cases
  waited for the label to contain "pasted", and its first text is
  "nothing pasted", so the wait ended on the first read. Under load the
  read came first, and one case's "the read was answered" held for a
  read that had not been. Found as 1 failure in 8 loaded runs.
- **A transient read as a finding.** The widget drive's lint and its D6
  full-repaint check read the window as it stands, and under load the
  read came mid-transition: a sheet sliding in outside its parent, a
  field mid-resize, a toast mid-slide. Quiet runs never saw them because
  the transitions had ended by the time the read came. Now each is read
  again on a settled window before it fails, which keeps a persistent
  finding red and drops a transient one. Settling every action that long
  would not work, because a looping animation never settles.
- **A process-wide cap shared between tests.** `transport::MAX_REFUSALS`
  counts refusals for the whole process, and the drip tests' refusals,
  still alive beside the seventeenth-connection test, filled it; its
  refusal was dropped unanswered (3 of 5 loaded runs). The framework is
  right to cap per process; the tests now take turns.
- **The Nagle stall is a floor, so a minimum keeps it.** Load only ever
  adds to a round trip, so the least of sixteen is load-independent
  where the median was not. The first four are skipped because Linux
  acknowledges a new connection's first segments at once, and the first
  request read 1.66 ms even with the defect in place.
