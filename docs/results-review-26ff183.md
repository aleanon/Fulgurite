# Multi-agent review of fulgurite at 26ff183

Reviewed 2026-10-12. The repository was not modified. Nineteen area reviewers reported findings. Each finding went to one or more adversarial verifiers. A completeness critic then read the gaps.

**Read this before any count below.** The review was read-only, so no finding here was confirmed by injecting a fault. One refutation in 125 is a far lower rate than M38's, partly because S2–S4 findings each had a single skeptic. §6 records a second pass that gives every S2 three skeptics with distinct lenses. Each fix lands with its own test, shown red before it goes green, and its commit names the finding id (`R-<area>-<n>`).

Severity scale: S0 is security or data loss in the default configuration. S1 is wrong behaviour in ordinary use. S2 is a real defect on a less common path, or a vacuous gate. S3 is robustness, minor defects or doc drift. S4 is a nit.

## 1. Headline counts

| | count |
|---|---|
| Findings reported by area reviewers | 125 |
| Survived verification | 124 |
| Refuted | 1 |
| Distinct after merging duplicates across areas | **116** (8 merges) |
| Critic's own findings (unverified) | 1 |

**By final severity, distinct findings:**

| S0 | S1 | S2 | S3 | S4 |
|---|---|---|---|---|
| 0 | 3 | 47 | 58 | 8 |

The raw 124 survivors split as S1 4, S2 50, S3 61, S4 9.

**Severity changes by verifiers.** Verifiers changed 11 severities: 10 down and 1 up.
- S1 to S2: core-data-1, widgets-text-1, widgets-text-2, tests-vacuous-1.
- S2 to S3: macros-2, shell-session-3, shell-session-4, reload-1, scripts-gates-1.
- S3 to S4: shell-session-5.
- S3 to S2 (raised): core-event-7.

One verifier voted S2 on core-event-2. The final rating stayed S1.

**By category, distinct findings:**

| category | count |
|---|---|
| defect | 70 |
| doc-drift | 21 |
| vacuous-gate | 9 |
| vacuous-test | 8 |
| perf | 5 |
| api | 2 |
| security | 1 |

**No S0.** The two S0s from M38 (the agent transport and physical damage) stay closed. Nothing found here reaches the default configuration with security or data-loss impact.

The decoder memory exhaustion in R-shell-raster-3 can abort the process. It needs the opt-in `image` feature and an untrusted GIF.

## 2. Surviving findings

Findings are ordered by final severity, then by area. Where two areas found the same defect, both ids are given.

Each "Verifiers" line is a one-line summary of the votes.

### S1

**R-core-pass-1 / R-core-event-1: an event consumed inside an open overlay skips all of dispatch's pointer bookkeeping**
- Location: `crates/fulgurite/src/pass.rs:530`.
- Severity: S1. Five votes, all S1.
- Claim: in `overlaid`, an overlay hit whose node consumes the event returns `true` before `dispatch_at` runs. So the following never happen for a control inside a Modal, Sheet, Drawer or Popup:
  - focus does not move to the pressed control;
  - capture is not set;
  - the press latch and `pressed` bit are not set;
  - `clicks` is not updated;
  - hover tracking does not run;
  - a move is not converted to `Event::Hover`.

  An uncaptured `PointerMove` reaches the overlay leaf raw, which `Event::Hover`'s own rustdoc says is wrong.
- Failure:
  - In a Modal with two TextInputs, clicking the second moves its caret, but typed text still goes to the first.
  - A Slider in a Modal or Popup changes value on plain hover. A probe measured 0.5 going to 0.9238 after one unpressed move.
  - A drag that leaves the slider stops tracking.
  - Double-click word selection uses a stale count.
- Fix: route a consuming overlay hit through `dispatch_at` with the preset hit.
- Gate: a veil holding two TextInputs. Click the second, type, and assert the text landed there. Also hover over a Slider in a Popup and assert its value is unchanged.
- Verifiers: confirmed by code reading and a probe. No guard exists elsewhere. `overlay.rs focus_trap` only presses Tab.

**R-core-event-2: a consumed synthesized Hover is never recorded in `Consumed`, so a split app under Boundaries keeps a stale layout**
- Location: `crates/fulgurite/src/pass.rs:1471`.
- Severity: S1. Votes were S1, S2, S1.
- Claim: `dispatch_at` returns the Hover's result without `consumed.push(start)`. For a `STATE_IS_SPLIT` application, `mark_handled` marks only consumed nodes. So a widget whose Hover changes its layout is never marked when `hovered` itself is unchanged.
- Failure: the showcase has a `#[state]` MenuBar. Open File (2 rows) and slide the pointer to View (1 row). View's entry is drawn in a panel 72 px tall, sized for File, instead of 42 px. Hit areas are stale as well.
- Gate gap: `menu_bar.rs:278` asserts only `open_title()`.
- Fix: `if took { consumed.push(start) }`, and assert the list's height in the hover leg.
- Verifiers: all three confirmed that every other consuming path pushes. The S2 vote cited the narrower trigger.

**R-shell-text-1: with Basic shaping, the insertion point after a trailing newline stays on the old line**
- Location: `crates/fulgurite-shell/src/text.rs:997`.
- Severity: S1. Votes were S1, S1, S2.
- Claim: `shape_into` reports the cluster after a trailing `\n` on the newline's own line. Its x is the newline glyph plus that glyph's unchecked advance.
  - fontdue only opens a line when a later character arrives.
  - Unlike `extent_by`, `shape_into` does not skip control-character advances.
  - The Complex shaper handles this correctly.
- Failure: in a default-configuration TextArea holding "ab", press Enter at the end.
  - `caret_line()` stays 0.
  - The caret is drawn about 9.4 px to the right of "b".
  - The area does not grow by a line until a character is typed.
- Fix: when the text ends in a line separator, emit the trailing cluster at (0, last line + 1), add a line to `extent`, and skip control advances.
- Verifiers: confirmed against fontdue 0.9.4's line breaker. The S2 vote noted that the error corrects itself on the next keystroke.

### S2

#### Core: pass, style and events

**R-core-pass-2 / R-core-data-2: `Dyn` forwards the island's `NodeSel` unchanged, so no handler inside a multi-node island runs**
- Location: `crates/fulgurite/src/hatch.rs:1163`.
- Claim: `Dyn::hit` reports `inner: Some((0, k))`, and `Dyn::handler` passes `{i:0, inner:Some((0,k))}` unchanged to the content. A derived container returns `None` for `i == 0`. `List` and `Repeat` unwrap `inner`; `Dyn` does not.
- Failure: `Dyn::new(Toolbar{save, quit})`. Clicking Save never runs the handler.
- Gate gap: the showcase test `a_dyn_island_routes_a_handler` boxes a single Button and queries `{i:0, inner:None}`, a shape the pass never produces, so it is vacuous. The superseded paragraph is also still in the rustdoc.
- Fix: `let (_, node) = sel.inner?; self.inner.handler_for(NodeSel{i: node, inner: None})`.
- Gate: a two-button island driven through `hit_test` and a pump.
- Verifiers: two confirmed. S2 because no shipped example uses an interactive `Dyn`.

**R-core-pass-3: Escape that closes a passive tooltip resets focus to a stale target**
- Location: `pass.rs:415`.
- Claim: the Escape branch restores focus with `take_return` unconditionally. `settle_overlays` records a return target for passive tooltips too, and Tab passes through passive overlays. The other two dismiss paths guard against this.
- Failure: a tooltip opens while focus is on F0. The user tabs to F2 and presses Escape. Focus jumps back to F0, and the Escape never reaches F2.
- Fix: apply `settle_overlays`' rule (restore only if focus is inside the overlay or gone), or skip the restore for non-consuming overlays.
- Verifiers: confirmed. No data loss, focus only.

**R-core-pass-4: the relayout boundary keys on constraints only, so a scroller's content keeps old Fill shares when its viewport changes under loose limits**
- Location: `crates/fulgurite-macros/src/lib.rs:1190`.
- Claim: Fill divides `cx.fill_extent`, which inside a scroller is the scroller's viewport, carried in `fill_span`. The derive skips a clean subtree when `constraints == limits`. A ScrollView offered `min_h: 0` gives its content byte-identical limits when the viewport changes.
- Failure: a bound banner appears above a FILL row holding a FILL ScrollView with `[items, Spacer(FILL), footer]`. Under `Boundaries` the footer is cut off. Under `Everything` it is correct.
- Fix: fold `fill_span` into the skip key, or lay the content out under `Changed::ALL` when the published span changes.
- Gate: compare the footer's rect under `Boundaries` and under `Everything`.
- Verifiers: confirmed. Nothing in tests or the deep review covers `fill_span`.

**R-core-style-1: `Scaled` snaps plain rects ties-to-even but rounded and stroked rects and text half-up**
- Location: `crates/fulgurite/src/display.rs:1870`.
- Claim: `rect` rounds through `nearest` (ties to even, then the `max(p+1)` floor). `rounded_rect`, `stroked_rect` and `text_spaced` use `floor(x+0.5)`. So a 1 px rect with both edges on `.5` is 2 rows thick at some positions and 1 at others, even at scale 1.0. A rect and a rounded rect sharing a `.5` edge disagree. The rustdoc and plan T40.3 say only the pixel choice changes.
- Failure:
  - `rect([0,10.5,40,11.5])` inks 2 rows, while `[0,11.5,40,12.5]` inks 1.
  - Chart's axis rule (chart.rs:520) is 1 or 2 px thick depending on the parity of y.
  - A ScrollView ending at x=100.5 leaves a 1 px gap between its scrollbar and its border.
- Gate gap: `pixel_snap.rs` drives only `Divider`, a rounded_rect. `fractional_ink.rs`'s oracle restates ties-to-even. Both stay green under either injection.
- Fix: one rounding function (half-up) for every snapped path. Add pixel_snap arms for `Painter::rect` at even and odd half-pixel y, and for a rect and a rounded_rect sharing an edge.
- Verifiers: confirmed. Reached in the default shell path, which always wraps in `Scaled`.

**R-core-event-3: `Event::Action` ignores `disabled`**
- Location: `pass.rs:986`.
- Claim: the Action guard checks only `gone`. `Action::Default` therefore activates a disabled button, and `Action::Focus` focuses it. This contradicts M57/A16. `request_context` does check `disabled_at`.
- Failure: a screen reader or `input.invokeAction` presses a "Submit" disabled during a request, causing a double submit. Probed: the counter went 0 to 1, and focus became `Some(1)`.
- Fix: add `|| disabled_at(...)` to the guard, plus two legs in `disabled.rs`.
- Verifiers: confirmed. accesskit also advertises Focus on disabled nodes.

**R-core-event-4: IME commits and pastes are applied ahead of input still in the queue**
- Location: `crates/fulgurite-shell/src/lib.rs:2908`.
- Claim: `post` queues, but `compose` and `paste_taken_with` write into the focused node immediately. Queued Text, Backspace or Tab from the same turn is applied afterwards.
- Failure: probed. `post(Text('a'))` then `Commit("b")` gives "ba". `post(Tab)` then `Commit("c")` puts "c" in the old field.
- Fix: drain the queue before compose and paste, or queue them in order.
- Verifiers: confirmed. Needs several events per frame with an input method active.

**R-core-event-5: compose and paste reach a focused node that is disabled or hidden**
- Location: `shell lib.rs:2909`.
- Claim: dispatch drops a `gone`/`disabled` focus (C5), but `compose`, `paste_taken_with` and `copy` check only the table bound.
- Failure: probed. A field disabled after focusing still accepted "XY".
- Fix: a shared `live_focus` check used by all three.
- Verifiers: confirmed. The window's IME and Ctrl+V paths reach these with no dispatch in between.

**R-core-event-6: a touch `End` is dropped when the queue is full of touch moves, and touch-as-pointer then stays dead**
- Location: `crates/fulgurite/src/event.rs:855`.
- Claim: `push_merged` merges only `PointerMove`, and the eviction searches only for `PointerMove`. 64 queued `Touch{Move}` events refuse the End, so `primary_touch` is never cleared and every later Begin is ignored.
- Failure: a multi-finger gesture during a frame stall of about 100 ms kills touch input until restart.
- Fix: merge or evict touch moves too. Test: 64 moves then End.
- Verifiers: confirmed. Mobile is a goal not yet met.

**R-core-event-7: inside a modal overlay, Tab never reaches the focused widget**
- Location: `pass.rs:455`. Severity S2, raised from S3.
- Claim: the modal trap moves focus and returns, so M57/B25 (offer Tab to the focused widget first) does not apply there.
- Failure: a RangeSlider's high handle and SplitPane's later dividers inside a Modal are unreachable by Tab.
- Fix: offer Tab to `input.focus` before the trap.
- Verifiers: raised to S2. Two widgets depend on the offer.

#### Core: data and tasks

**R-core-data-1: boot jobs are spawned with senders that carry no waker**
- Location: `crates/fulgurite/src/inbox.rs:542`. Severity S2, lowered from S1. Votes were S2, S2, S1.
- Claim: `Sender` copies the waker when it is minted. `set_spawner` spawns held boot jobs inside `Local::with_stack`, before the window calls `set_waker`. Nothing polls in-flight jobs. The `set_waker` rustdoc ("before any application code can ask for a sender") is false for boot.
- Failure: a boot job loading data for 500 ms. An idle window shows the data only on the next input.
- Fix: put the waker in a shared slot (`Arc<OnceLock<..>>`), or hold boot jobs until the waker is set.
- Verifiers: all confirmed. Lowered because no example returns boot jobs and any input masks the problem.

**R-core-data-3: long-running subscriptions can occupy every `Threads` worker**
- Location: `crates/fulgurite/src/spawn.rs:299`.
- Claim: the pool caps at 2–4 workers. Subscriptions such as `video_job` and `GifFeed` never return and share the pool. `Subs::CAPACITY` is 16.
- Failure: two looping GIFs on a 2-core machine. Timers, tasks and chain steps then never run, and `waitSettled` never settles.
- Fix: dedicated threads for subscriptions, or grow the pool.
- Verifiers: confirmed. The showcase declares only one clip.

**R-core-data-4: Repeat's row-band hit uses the raw `scroll` while place and paint use the clamped offset**
- Location: `crates/fulgurite/src/repeat.rs:860`.
- Claim: the hit computes `y - pos.y + self.scroll` and bounds by `count`. Place uses `offset(viewport)`. DataGrid's PointerDown repeats the raw arithmetic (data.rs:1478).
- Failure: a 1,000-row DataGrid scrolled to the end and then maximised. A click selects a row 10 below the one under the pointer.
- Fix: use `offset(viewport)` and `reachable_rows()` in both places.
- Verifiers: confirmed.

**R-core-data-5: a hot swap re-issues jobs the application cancelled**
- Location: `spawn.rs:433`.
- Claim: `Inbox::cancel` only bumps the epoch. `Ledger::unsettled()` filters out stopped jobs but cannot see the epoch, so `reissuable()` lists cancelled descriptors and the new build applies their results.
- Failure: tasks-demo. Cancel a slow job, then hot-swap. The cancel is undone.
- Fix: carry the epoch into `unsettled`. Test: spawn, cancel, assert `reissuable()` is empty.
- Verifiers: confirmed.

#### Macros and `.lss`

**R-macros-1: a derived enum ignores its own `visible: false`**
- Location: `crates/fulgurite-macros/src/lib.rs:1901`.
- Claim: the enum layout never reads `me.visible`. Only the enum's own box collapses. The active variant is laid out at full size and painted. It is also unclickable, because the enum's 0×0 box fails `contains`, and it stays Tab-focusable. The seed declares VISIBLE, so W1010 is silent.
- Fix: return `hide_subtree` as the struct derive does. Test: hide an enum and assert its text is absent.
- Verifiers: confirmed. Breaks Style.visible's rustdoc contract.

**R-macros-3: a hidden child in a derived row or column still takes its spacing and its Fill share**
- Location: `lib.rs:530`.
- Claim: the gap count `spaced(#n, …)` and the Fill portions count every field, and `place` adds spacing after a hidden child. The flow lowering does the same.
- Failure: two FILL panels with one hidden. The visible one gets about 396 px of an 800 px row. Hiding the middle of three buttons doubles the gap.
- Fix: count only visible children.
- Verifiers: confirmed. `place` already checks visibility for cross-stretch, so the omission is local.

**R-macros-4 / R-lss-2: `include_lss!` refuses `#id`/`.class` names that exist only in a Repeat, List or Dyn row template**
- Location: `crates/fulgurite-macros/src/lss.rs:141/177`.
- Claim: the check reads `<Tree>::SUB_TABLE`, where an arena owner is a single entry. The runtime `cascade_arenas` does style row templates, and `repeat_box.rs` relies on that.
- Failure: `#cell { width: fill }` on `Repeat<Row>` is a build error saying "names no node". The showcase gets around it with a kind selector.
- Fix: expose arena template names as a const and check against their union, or defer such names to W1010. Document the limit in plan-lss §2.3.
- Verifiers: both confirmed.

**R-macros-5: a derived enum claims every hit inside its box**
- Location: `lib.rs:1984`.
- Claim: `inner.or(Some(Hit{node:i}))`, although the enum paints nothing of its own and defaults to FILL width. The struct derive declines on a transparent box because of the glass stack bug.
- Failure: an enum Toasts layer in a stack swallows clicks beside the toast that were meant for the content beneath.
- Fix: return `inner` alone.
- Verifiers: confirmed. No shipped example does this.

**R-lss-1: a `!` inside a function's parentheses loops the `.lss` parser until memory runs out**
- Location: `crates/fulgurite-lss/src/parser.rs:632`.
- Claim: the argument loop stops only on `)`, `;`, `}` or EOF. `value()` stops on `!` without consuming it, so the loop repeats and pushes an error each time.
- Failure: reproduced with `width: fixed(12px !important)`, which aborts with OOM within 5 s. A fuzz run found 1,399 inputs. `include_lss!` brings down rustc, and a live dev window aborts on save.
- Fix: stop on `Bang`, or bump when `pos` did not advance. Add the case to REFUSED.
- Verifiers: confirmed.

**R-lss-3: a saved `.lss` does not reach an idle window**
- Location: `crates/fulgurite-shell/src/program.rs:625`.
- Claim: `MtimeKey::changed` is checked only inside a pump. The window waits with `ControlFlow::Wait`, and the only watcher is for `.rs` under `src/` behind `reload`. The rustdoc and the book promise "the next frame".
- Failure: edit `app.lss` and save. Nothing changes until the pointer moves.
- Fix: watch the file, or poll on a WaitUntil deadline.
- Verifiers: confirmed. Dev-only, and recovered by any input. R-shell-session-3 covers the related gaps.

#### Shell: host, raster, text, session

**R-shell-host-1: panic recovery leaves the primary touch and long-press tracker latched**
- Location: `crates/fulgurite-shell/src/lib.rs:826`.
- Claim: `recover_from_panic` resets pointer state but not `primary_touch`, `touch_spent` or `long_press`. The touch End is swallowed by the panic screen.
- Failure: after R, touch taps do nothing, and a stray long press fires a context menu.
- Fix: reset the three fields.
- Verifiers: confirmed. Needs debug or reload builds and a touch screen.

**R-shell-host-2 / R-winit-2: the panic screen swallows ModifiersChanged and ScaleFactorChanged**
- Location: `crates/fulgurite-winit/src/lib.rs:2427/2442`.
- Claim: the failed branch handles only close, resize, redraw and R. Nothing re-reads modifiers or scale on retry.
- Failure:
  - Release Ctrl during the screen, then press R. Every letter is treated as a shortcut: "v" pastes and "c" copies.
  - Change monitor during the screen. The UI is laid out at the old scale.
- Fix: let both events through, or re-read both on retry.
- Verifiers: all confirmed.

**R-winit-1 / R-shell-session-4: tray clicks and screen-reader actions are queued into a failed session and replayed on retry**
- Location: `winit lib.rs:1850`, `shell session.rs:910`.
- Severity: S2 from the winit verifier. The session verifier gave S3 for the same mechanism.
- Claim: `UserEvent::Menu` and `UserEvent::A11y` post with no `failed()` check. `Host::retry` clears only `failure`, so the queued events dispatch on the first frame after R. `a11y_tree` keeps publishing the application's tree under the panic screen. This breaks M36 §2.2.
- Failure: click a tray "Delete all" twice during the panic screen, then press R. It runs twice against possibly half-mutated state.
- Fix: return early while failed, or clear the queue in `retry`.
- Verifiers:
  - The finding's agent part is refuted: `input.*` is refused while failed (agent lib.rs:722).
  - The tray and a11y parts are confirmed.

**R-shell-raster-1: odd-width circles and vertical pills blend their centre column twice**
- Location: `crates/fulgurite-shell/src/software.rs:356`.
- Claim: with `rad = w/2` and odd w, `left = ceil` and `right = floor` overlap, so column 10 is in both ranges.
- Failure: reproduced. A translucent 21 px circle has a centre column at 63 against neighbours at 127. GPU and software disagree, and this is reachable at fractional scales.
- Fix: start the second range at `max(right, min(x1, left))`.
- Verifiers: confirmed.

**R-shell-raster-2: banded frames allocate a fresh `PathScratch`/`GlassScratch` per strip, and the threaded allocation gate has no path**
- Location: `software.rs:1974`. Category: vacuous-gate.
- Claim: the scratches are built inside the per-strip loop, contradicting "one scratch per worker" and "workers allocate nothing". `alloc_gate_threads.rs` draws only rects and text.
- Failure: measured 128 extra allocations per frame at 1080p with one path.
- Fix: hoist the scratches above the loop and add a Path to the gate's scene.
- Verifiers: confirmed. Affects `threads` builds only.

**R-shell-raster-3: a 35-byte GIF makes `decode_gif` allocate 17 GB before the size check**
- Location: `crates/fulgurite-shell/src/image.rs:355`. Category: security.
- Claim: the canvas is allocated from the logical screen size before `too_large`. `decode_png` checks first, and the doc says the decoder refuses "instead of allocating it".
- Failure: reproduced. The largest allocation was 17,179,344,900 B against a 268 MB limit. With strict overcommit the process aborts.
- Fix: call `too_large(w, h, 1)` first, and add a counting-allocator test.
- Verifiers: confirmed. Only reached with the `image` feature and untrusted input.

**R-shell-text-2: under `Shaping::Complex` a TextArea's carets and wrap come from shaping the whole document, but a Latin-only line is painted by fontdue**
- Location: `text.rs:1022`.
- Claim: `complex()` decides per string. The document is shaped by rustybuzz (fractional advances), while each painted line is laid out separately by fontdue (ceil'd advances).
- Failure: probed. The caret before "dog" is at 329.77 while the glyph is painted at 355. Lines near the box width wrap again and overlap the line below.
- Fix: decide the shaping mode once per widget and use it for both measure and paint.
- Verifiers: confirmed. Complex is opt-in.

**R-shell-text-3: the shaper parses every face at collection index 0**
- Location: `crates/fulgurite-text/src/lib.rs:290`.
- Claim: `Face::from_slice(bytes, 0)`. `FaceSource` cannot pass an index, while fontdue honours `slot.index`. Glyph ids come from face 0 and are rasterised from face N.
- Failure: `with_fallbacks(&[(".ttc", 2)])` under Complex draws the wrong glyphs.
- Fix: carry the index through `FaceSource`.
- Verifiers: confirmed. Only reached through the public API with a non-zero index.

**R-shell-session-1: the agent's `input.paste` runs application code without the guard**
- Location: `session.rs:1368`.
- Claim: `Live::paste` wraps every panic as `AppPanic`, and `Session::agent` re-raises it under every policy. Every other `Live` entry uses `run_guarded`. Paste also runs and presents over M36's screen.
- Failure: a debug window dies with exit 101 instead of showing the panic screen. A hot window unwinds across the cdylib boundary.
- Fix: route through `run_guarded`, and add an `input.paste` arm to `agent_panic.rs`.
- Verifiers: confirmed.

**R-shell-session-2: `source_root` is None for a package at its own workspace root**
- Location: `program.rs:404`.
- Claim: `file.find("/src/")` fails on the relative path `src/main.rs`. Hot reload silently turns off, and panic reports lose the application frame.
- Failure: a `cargo new myapp` crate with `hot` reports "cannot find the application's crate". Every in-repo program lives under a subdirectory, so nothing tests this.
- Fix: treat a leading `src/` as root `.`.
- Verifiers: confirmed.

#### Widgets

**R-widgets-text-1: an IME composition's byte range outlives `set_str` and focus loss, then panics**
- Location: `crates/fulgurite-widgets/src/input.rs:312`. Severity S2, lowered from S1 by all three verifiers.
- Claim: `preedit` is cleared only by `compose`. `set_str` and blur do not clear it, and the next compose calls `remove_range(stale)`, which is `String::replace_range`.
- Failure:
  - Picking a Combobox option mid-composition, or a SearchField's ×, panics on the next Preedit.
  - Clicking away mid-composition leaves the provisional text in the value.
- Fix: clear `preedit` in `set_str` and on `Focus{gained:false}`.
- Verifiers: all confirmed a reachable panic. Lowered because it needs an input method mid-composition. TextArea has the same shape.

**R-widgets-text-2: `TextArea::set_str` keeps the old selection anchor, and the next keystroke panics**
- Location: `textarea.rs:156`. Severity S2, lowered from S1 by all three verifiers.
- Claim: `set_str` clears neither `anchor` nor `preedit`. TextInput's does. `insert`, then `delete_selection`, then `remove_range(0..6)` on "" panics.
- Failure: select a word, Send clears the box, Tab back in, type. The window crashes.
- Fix: two lines.
- Verifiers: confirmed. Needs a selection, then `set_str`, then a keyboard edit with no click in between.

**R-widgets-text-3: NumberInput swallows an empty Preedit, so a cancelled composition stays in the value**
- Location: `field.rs:354`.
- Claim: the digit filter returns `false` before forwarding, and an empty Preedit filters to nothing.
- Failure: cancelling "1" in the input method leaves "5.001", and blur commits it.
- Fix: forward the empty case.
- Verifiers: confirmed.

**R-widgets-text-4: a click or drag puts the caret inside a grapheme**
- Location: `input.rs:964`.
- Claim: pointer offsets come from Basic clusters, which are per character, with no snap to a grapheme boundary. The field doc says the caret is always on one. TextArea and Selectable have the same shape.
- Failure: click the middle of 🇳🇴 then Backspace, and half a flag is left. "ex\u{301}a" moves the accent onto the typed letter.
- Fix: snap pointer offsets with `crate::edit`.
- Verifiers: confirmed.

**R-widgets-other-1: OptionList's scroll is reset by the agent's audit probe**
- Location: `choose.rs:333`.
- Claim: layout clamps `scroll` against a 1e6 px probe box, and there is no `probe` override (cf. Repeat, Pagination). The audit sweep's OptionList is empty, so it cannot see this.
- Failure: in an agent build, a long Combobox list never scrolls past one notch, and under Boundaries a release picks a row offset from the one painted.
- Fix: save and restore `scroll` in `probe`.
- Verifiers: confirmed. Needs an observe or agent build.

**R-widgets-other-2: OptionList hit-tests with a hard-coded 6 px top padding while paint uses the styled padding**
- Location: `choose.rs:425`.
- Claim: `row_at(y - 6.0)`. Chip (literal 8) and Toast (literal 12) have the same split for their × zones. M27/T27.11 #14 fixed this exact defect in Tree.
- Failure: `padding-top: 12px` picks the next row. A Chip with `padding-right: 24px` runs `on_click` when the × is pressed.
- Fix: keep the resolved padding.
- Verifiers: confirmed.

**R-widgets-other-3: Collapsible lays its body out across its offer, not inside its own width**
- Location: `split.rs:517`.
- Claim: the M57/B26 defect, not fixed here. There is no `within_own_size`, and `wrapper_own_size.rs` lacks this widget.
- Failure: a 200 px Collapsible draws a 372 px slider. The finding said the overflow is pressable; a verifier refuted that part, and only the drawn overflow is real.
- Fix: `inner_limits(within_own_size(..))`, and add the widget to the test.
- Verifiers: confirmed.

**R-widgets-other-4: DatePicker's keyboard cannot change the month**
- Location: `pick.rs:324`.
- Claim: `shift_month` is reached only by a pointer on the header arrows. `Pad::key` clamps at cells 0 and 41, and PageUp/PageDown do nothing.
- Fix: map PageUp/PageDown, and arrows past the grid edge, to `shift_month`.
- Verifiers: confirmed.

**R-widgets-other-5: FilePicker's keyboard reaches only the first 8 files**
- Location: `pick.rs:215`.
- Claim: `cells()` is the visible window, and `first` changes only with the wheel. OptionList's `move_highlight` likewise never scrolls the highlight into view.
- Fix: adjust `first` and `scroll` with the lit item.
- Verifiers: confirmed. The showcase has only 7 files.

#### Agent

**R-agent-1: `#owner > %k` is always ambiguous for multi-node row templates**
- Location: `crates/fulgurite-agent/src/lib.rs:2527`.
- Claim: `Term::Row` matches every node of the row, including the template root and every descendant.
- Failure: the showcase's `DataGrid<GridRow>` gives -32002 "matched N nodes".
- Gate gap: `rows.rs` uses single-node Button rows.
- Fix: also require `(id & 0xFFF) == 0`.
- Verifiers: confirmed. `%3 ~text` can still narrow to a cell.

**R-agent-2: `TestApp::fill(selector, text)` ignores its selector**
- Location: `harness.rs:134`. Category: api.
- Claim: it sends `input.type`, which reads only `text`. Unknown selectors return Ok. No caller exercises it.
- Fix: route to `input.fill`, or click and then check `chars`.
- Verifiers: confirmed.

**R-agent-3: `input.fill` on a multi-line TextArea deletes the wrong text, then reports "not an editable field"**
- Location: `lib.rs:1166`.
- Claim: fill clicks the centre, presses End (end of the current line, not the document), then sends one Backspace per character.
- Failure: "one\ntwo\nthree" becomes "new\nthree", and the error blames the control.
- Fix: send End with JUMP, or select all and delete.
- Verifiers: confirmed.

#### winit

**R-winit-3: trackpad `PixelDelta` scroll is passed through in physical pixels**
- Location: `crates/fulgurite-winit/src/translate.rs:155`.
- Claim: winit's `PixelDelta` is physical, and `dy` is logical. Positions are converted, the delta is not.
- Failure: at scale 2 a trackpad scrolls twice as far as the fingers moved.
- Gate gap: the test uses an identity conversion.
- Fix: convert the delta. Test with `|x,y| (x/2, y/2)`.
- Verifiers: confirmed against winit 0.30.13.

**R-winit-4: typing a plain "v", "c" or "x" reads the clipboard, or copies the selection, before the shortcut check**
- Location: `keys.rs:131`. Category: perf.
- Claim: `clipboard_shortcut` fetches by key first and checks modifiers afterwards. On X11 that is a synchronous selection round trip for every "v".
- Failure: a busy or hung clipboard owner stalls typing.
- Fix: check the modifier and focus first.
- Verifiers: confirmed.

#### Gates and tests

**R-scripts-gates-2: `ui_check.py` has no minimum node count, and "presented" counts an unreadable surface as a pass**
- Location: `scripts/ui_check.py:322`. Category: vacuous-gate.
- Claim:
  - Five checks loop over `nodes(c, "Button")` with no floor, so zero Buttons passes. The M30 GenericContainer case is real history.
  - `check_presented` returns `[]` on a read-back error, contradicting its own docstring.
- Fix: assert the expected count, and treat "not checkable" as 77 unless the skip is allowed.
- Verifiers: confirmed.

**R-scripts-gates-3: widget-drive's Boundaries+scale2 leg never checks that the window is at scale 2**
- Location: `scripts/widget_drive.sh:82`. Category: vacuous-gate.
- Claim: `run.py` prints the scale and its comment names this failure, but nothing asserts it. `hot_window_drive.py` and `shader_drive.py` do assert theirs.
- Failure: on Wayland, D6 runs a second scale-1 pass and reports green.
- Fix: fail unless `shot['scale'] == 2.0`.
- Verifiers: confirmed. Works today under Xephyr.

**R-scripts-gates-4: gpu-parity does not check its legs' setup**
- Location: `scripts/gpu_parity.sh:206`. Category: vacuous-gate.
- Claim:
  - The software legs never check their log for "software (softbuffer)".
  - The drop legs never count dropped presents, and drop20 has only an upper bound, so 0 passes.
- Fix: grep each leg's backend line, and require `tried >= 4`.
- Verifiers: confirmed.

**R-tests-vacuous-1: the only buffer-age (age > 1) tests cannot see a broken ring union**
- Location: `crates/fulgurite-shell/tests/damage_oracle.rs:279`. Category: vacuous-test. Severity S2, lowered from S1 by all three verifiers.
- Claim: `take_damage_for_age(n>1)` is what the default software window asks for (`surface.rs:125`). Both tests put the newer frame's damage over the older frames'. Deleting the union loop, or the trailing `dilate`, stays green. No glass arm runs at age above 1.
- Fix: use spatially disjoint changes, assert the result differs from the newest frame's damage alone, and add a glass arm at age 3.
- Verifiers: confirmed. The mechanism is correct today, so this is a test gap only.

### S3

| id | title | location | claim / failure in brief | fix | verifiers |
|---|---|---|---|---|---|
| R-core-pass-5 | `content_absent` rustdoc opens with a stale `probe` paragraph | widget.rs:544 | Lines 544-577 tell authors to override `probe` and name `Label`, which has no override. This contradicts `probe`'s M57/A3 doc. | Delete or merge the paragraph. | Confirmed, doc only. |
| R-core-style-2 | `background_fill` gradient not snapped, unlike its bg and border | display.rs:1961 | `Scaled::gradient` forwards the exact rect. Square gradients fill `floor..ceil` at full alpha, so a column shows outside the snapped border at `.5` edges. | Snap with `self.snapped`, and add a pixel_snap arm. | Confirmed. Radius 0 only. |
| R-core-style-3 | Negative spacing passes the cascade unrepaired | style.rs:1361 | `needs_repair` checks only finiteness for spacing. `spacing:-50px` places a child outside its parent with no W1012. | Use `ok_edge` for spacing. | Spacing part confirmed. The negative-`Fixed` part refuted: `limits.clamp` zeroes it. |
| R-core-style-4 / R-shell-host-4 | Wrapper composition docs describe the pre-M40 order | retain.rs:895, overlay.rs:223, display.rs:1790/1269, style.rs:446, shell lib.rs:2614 | `Recording(Scaled(sink))`, the R1-F1 order. "Every other shape keeps exact geometry", which is false. "At 1.0 a forwarding wrapper", which is false. `Seed::reads` says ALL comes from `Seed::new`, which is false. "Six provided methods" (actually 11). | Correct each sentence. | Both confirmed. Following the doc would reintroduce R1-F1. |
| R-core-event-8 | A press moves `hovered` without sending `Event::Leave` | pass.rs:1326 | The PointerDown arm bypasses `track_hover`. The agent's `input.click` (down/up, no move) leaves a Tree row lit. | Route through `track_hover`. | Confirmed. Real windows send a move first. |
| R-core-data-6 | Inbox drain cap counts only applied messages | inbox.rs:605 | Stale and stopped messages are dropped uncounted, so a tight-looping stopped producer stretches the frame. | Count every pop. | Confirmed, small impact. Category: perf. |
| R-core-data-7 | `Timers::every` adds a duplicate (kind, key), and `cancel` removes one | spawn.rs:814 | Clicking "start" twice and then "stop" leaves one timer firing. tasks-demo works around it. | Replace or refuse duplicates. | Confirmed. Category: api. |
| R-core-data-8 | `wire::decode` range sums overflow on 32-bit | wire.rs:381 | A wrapped path or uniform range passes decode, then `els_of` panics. The text range is safe because of the boundary check. | `checked_add`. | Confirmed. No production caller. |
| R-macros-2 | `style_reads` counts the enum's `visible` as read from geometry | style_reads.rs:335 | Cannot tell "hides its subtree" from "zeroes its own slot". The header's "every kind must honour visible" is stale. | Assert the subtree's commands disappear. | Lowered from S2. `visible.rs` covers struct hiding, but it has no enum fixture. |
| R-macros-6 | Container seed declares SPACING for `stack` | lib.rs:1068 | A stack never reads spacing, so W1010 is silent on a dead rule. `style_reads` measures no stack, wrap or grid. | Per-axis mask, plus probes. | Confirmed. |
| R-macros-7 | Grid with an empty column places later columns past its width | lib.rs:913 | Layout counts spacing only for non-empty columns, while `place` adds it for all. 0/50/50 at spacing 8 ends at 116 against a width of 108. | Skip spacing after empty columns. | Confirmed, rare. |
| R-lss-4 | Parity gate leaves most hand-written enum arms unexercised | shell/src/lss.rs:144 | Sheets use one cursor, one align, one overflow and 8 of 15 roles. Swapping `Danger → OnDanger` stays green. | A sheet with every variant. | Confirmed. Category: vacuous-test. |
| R-lss-5 | `.lss` accepts negative padding at build time | lower.rs:578 | The core defines it as invalid (`ok_edge`) and repairs it at run time. The plan promises a compile error. | Refuse in `Takes::Edges`. | Padding part confirmed. The negative font-size part is not established. |
| R-lss-6 | A token defined in two `@tokens` blocks is silently overwritten | lower.rs:405 | Same block: an error. Two blocks: last wins. | Check in `Lower::define`. | Confirmed. |
| R-lss-7 | `include_lss!` errors print the path relative to the invoking `.rs` | macros/src/lss.rs:93 | `../app.lss:12:5` resolves nowhere from the workspace root. | Print the resolved path. | Confirmed. The macro span still points at the call site. Category: doc-drift. |
| R-shell-host-3 | A long press by a second finger spends the primary touch | shell lib.rs:2818 | The primary's release becomes PointerCancel, so its button never activates. | Spend only when the long-press id is the primary. | Confirmed, two-finger sequence. |
| R-shell-raster-4 | A shadow with an inverted rect panics in `f32::clamp` | software.rs:987 | Reached only through raw `cmds` or `wire::decode`, not through `Painter`. The finding said the GPU draws nothing; the GPU has the same clamp and panics too. | `max(0).min(half)` on both backends. | Confirmed with corrections. |
| R-shell-raster-5 | A narrow stroked rect blends its inner columns twice | software.rs:424 | Reproduced: `[127,63,144,63,127]`. | Clamp the second range. | Confirmed. |
| R-shell-raster-6 | A ninth nested clip is dropped, so content paints outside it | software.rs:2600 | The comment and `clip_depth.rs` call this the conservative direction; it is the opposite. GPU is unbounded. | Intersect into the top slot. | Confirmed. No shipped tree is deeper than 4. |
| R-shell-text-4 | Basic cluster x is the floored ink origin, not the pen | text.rs:991 | The caret sits up to 1 px inside glyphs, and the end caret is past the measured box. Disagrees with Complex. | Rebuild the pen as `extent_by` does. | Confirmed. |
| R-shell-text-5 | `Gpu::set_font` keeps a cap-shift cache keyed by face id | wgpu lib.rs:1066 | A different stack keeps the old face's vertical shift. `FontMetrics::set_stack` too. | Reset `ShapeScratch`. | Confirmed. Public API only. |
| R-shell-text-6 | macOS Helvetica.ttc index 0 is used as both regular and bold | text.rs:266 | Bold renders regular on a Mac without Noto or DejaVu. | Give each candidate a collection index. | Confirmed. |
| R-shell-session-3 | A live `.lss` is live only in the primary static session | session.rs:603, program.rs:1105 | `hot::boot` and `OpenProgram::session` skip `live_lss`, and the hot watcher ignores `.lss`. | Make liveness part of session build. | Lowered from S2. No current program combines `.lss` with hot or multi-window. |
| R-widgets-text-5 | ime.rs "typing over a composition" never types over a live one | tests/ime.rs:97 | It commits before `insert`, so `preedit` is already None. | Drop the Commit step. | Confirmed. Category: vacuous-test. |
| R-widgets-text-6 | RichTextEditor Ctrl+B or Ctrl+E with no selection leaves the caret after `****` | rich.rs:1807 | Typed text is plain. `tests/rich.rs` checks only the inserted text. | Move the caret back by `marker.len()`. | Confirmed. |
| R-widgets-text-7 | Docs say "there is no blur event" and "No IME" | field.rs:27, input.rs:19 | `Event::Focus{gained:false}` exists (M57/A7), and IME is implemented. | Rewrite both. | Confirmed. Category: doc-drift. |
| R-widgets-other-6 | PaneGrid's keyboard divider is not reset when focus arrives | split.rs:1107 | A forward re-entry starts at `kbd == 2`, and two dividers are skipped. | `Focus{gained}` arm as in RangeSlider. | Confirmed. |
| R-widgets-other-7 | Labelled answers a label press with label-relative local x | labelled.rs:200 | The doc claims "`Labelled<Slider>` would work"; a label click sets it to max. | Fix the doc or map to the control's centre. | Confirmed, latent. Category: doc-drift. |
| R-agent-4 | `ui.regionHash` with x0 > x1 panics on a slice | agent lib.rs:1094 | The window's `catch_unwind` survives it; TestApp does not. Not in `hostile.rs`. | Normalise or reply -32602. | Confirmed. |
| R-agent-5 | W1011 misses nested duplicate ids | agent lib.rs:1790 | The lint scopes ids to the nearest owner, but `#a > #x` matches at any depth. | Lint on resolution ambiguity. | Confirmed. |
| R-agent-6 | `refuse()` drains per read, not per connection, and refusal threads are unbounded | transport.rs:245 | A drip-feeding local client pins threads for hours. The "holds a slot" part adds nothing. | Wall-clock deadline, capped threads. | Confirmed with corrections. Loopback only. Category: doc-drift. |
| R-agent-7 | Audit re-runs `layout` on every live leaf every frame | audit.rs:639 | Can mask missing-mark cache defects in agent-attached Boundaries drives. | Restore only what the probe disturbed. | Confirmed. Masking happens later, not in the same frame. |
| R-agent-8 | `frame_done` allocation gate measures only frames where nothing changed | alloc_frame_done.rs:91 | `Vec<Change>` is allocated per changed frame. The docs claim zero without qualification. | Add a changing leg, or narrow the claim. | Confirmed. Category: vacuous-test. |
| R-winit-5 | A presented animating frame redraws immediately, with no pacing on the software backend | winit lib.rs:265 | softbuffer is not vsynced and there is no `pre_present_notify`, so tick-driven motion renders back to back. | Treat software as unpaced. | Confirmed. Animated images use deadlines. Category: perf. |
| R-reload-1 | `swap_all` starts the new build's jobs before knowing the swap will go ahead | reload lib.rs:745 | A refused multi-session swap still runs the re-issued jobs. | Defer `reissue` until all boots succeed. | Lowered from S2. Already inside the documented at-least-once contract. |
| R-reload-2 | Crossing-type check reads only seven outer paths | reload lib.rs:309 | The "no crossing type holds a third-party type" claim is false: `A11yTree` holds accesskit. | Derive the list from Session, and fix the docs. | Confirmed. Category: vacuous-test. |
| R-reload-3 | `shim_tests.rs` says `just miri-reload` runs it; it does not | shim_tests.rs:9 | Macro-generated shims are never run under miri. The plan already says so. | Fix the rustdoc. | Confirmed. Category: doc-drift. |
| R-reload-4 | Every swap writes a full cdylib copy that is never deleted | reload lib.rs:668 | Unbounded growth of `target/reload/`. | Unlink copy N-2. | Confirmed. |
| R-examples-1 | glasswall bench claims a settled frame damages `All`; it now reports `None` | glasswall main.rs:660 | M53's idle skip. results-glass.md row stale. | Measure a frame that changes. | Confirmed by code reading. Category: doc-drift. |
| R-examples-2 | Modal, Sheet and Drawer "confirmed" counts every button press | showcase catalog.rs:848 | `presses` is global and never reset in `choose`. | A separate counter. | Confirmed. |
| R-examples-3 | Showcase DataGrid bind allocates four Strings per row per frame | catalog.rs:118 | The pattern `Repeat::bind`'s rustdoc forbids. | `format_into`. | Confirmed. Category: perf. |
| R-examples-4 | counter-window "no event loop" test skips `app.rs` | counter-window app.rs:425 | A planted loop in app.rs stays green, and there is no accept-direction check. | Scan app.rs minus the test module. | Confirmed. Category: vacuous-test. |
| R-examples-5 | `repeater_announce` overlap loop never reads the announced set | observe-tests repeater_announce.rs:57 | Only `announced < materialized` is checked. | Map child ids to rows. | Confirmed. Category: vacuous-test. |
| R-examples-6 | counter doc says ci.yml runs `just fixtures` | counter main.rs:7 | It does not; only local `just ci` does. | Fix the doc. | Confirmed. Category: doc-drift. |
| R-examples-7 | form fixture documents a tab `Either` and an About tab that do not exist | form main.rs:72 | Handlers are no-ops and `AboutTab` is unused. | Build it or delete the claim. | Confirmed. Category: doc-drift. |
| R-scripts-gates-1 / R-tests-vacuous-3 | About 13 font-dependent tests pass silently with no system face | avatar_centre.rs:19, scaled_popup_damage.rs:28, others | They ignore `FULGURITE_REQUIRE_FONTS`, which is not exported for nextest anyway. The justfile says only `font_discovery` needs a font. | Use the committed pinned face. | Lowered from S2. Fonts exist on the reference machine. Category: vacuous-gate. |
| R-scripts-gates-5 | `check_default_crates` compares only HEAD with HEAD^ in `ci` | check_default_crates.sh:43 | A leak in a non-closing commit passes K2. | Compare against the milestone base. | Confirmed. The opt-in hook catches it. Category: vacuous-gate. |
| R-scripts-gates-6 | `just stack` sweep loop has no line-count floor | check_stack.sh:80 | A reworded fixture line means 0 lines read and a pass. | Require ≥ 4. | Confirmed. Category: vacuous-gate. |
| R-scripts-gates-7 | idle-count asserts nothing in its window phases, and K89d has no lower bound | idle_count.py:120 | `windows_drive` partly covers the daemon. | Add bounds or drop it from `live`. | Confirmed. Category: vacuous-gate. |
| R-scripts-gates-8 | K1 lss-parity cannot tell whether the lss build used the lss sheet | check_lss_parity.sh:35 | A renamed env var means a self-comparison and a pass. | A distinguishable marker. | Confirmed, latent. Category: vacuous-gate. |
| R-scripts-gates-9 | AGENT.md says every static check has a planted self-test; eight have none | AGENT.md:1156 | Includes `check_one_agent_server.sh`. | Plants, or a correspondence check. | Confirmed. Category: doc-drift. |
| R-tests-vacuous-2 | "damage covers what moved" never asserts coverage | damage_oracle.rs:185 | The probe is discarded (`let _ = v`). | Assert containment of the value label's rect. | Confirmed. Category: vacuous-test. |
| R-docs-1 | Book frame and damage chapters say handlers and bindings mark the whole tree | book/src/frame.md:68, damage.md:72 | Outdated since M29 and M53. | Rewrite. | Confirmed. Category: doc-drift. |
| R-docs-2 | Spec §2.1 still says "PLANNED, not built" | 00-handoff:95 | Contradicts line 1209. The RIGID clause should be marked DEFERRED. | Re-mark. | Confirmed. Category: doc-drift. |
| R-docs-3 | Spec §6 still specifies `Reloadable::fresh`/`Saved` | 00-handoff:574 | Removed by M49/T49.4. Also stale in Button, spawn, inbox and rich rustdoc and in book events.md. | AMENDED marker. | Confirmed. Category: doc-drift. |
| R-docs-4 | README: a `--headless` flag that does not exist, 5 of 10 crates, a stale work queue | README.md:93 | `--headless` opens a window. | Rewrite. | Confirmed. Category: doc-drift. |
| R-docs-5 | `docs/README.md` index omits 71 docs and lists finished milestones as open | docs/README.md:41 | M29, M12, T11.5/6. | Regenerate, and add a static check. | Confirmed. Category: doc-drift. |
| R-docs-6 | Book's "4K full redraw 2.50 ms" is the opt-in threads+simd figure | book/src/index.md:41 | The default is 19.73 ms. | Name the features. | Confirmed. Category: doc-drift. |

### S4

| id | title | location | note | verifiers |
|---|---|---|---|---|
| R-core-pass-6 | `rect_of`'s doc line and `#[inline]` are attached to `hide_subtree` | ops.rs:22 | `hide_subtree` is `doc(hidden)`, so this shows only in source and IDE hovers. | Confirmed. |
| R-core-data-9 | lib.rs calls `wire` the reload boundary; wire.rs says it is not | lib.rs:215 | | Confirmed. |
| R-shell-host-5 / R-docs-8 | Stale sizes: NodeState "asserted at 76 B" (88), Style "stays 80 B" (84), glass.rs "72 B" | shell lib.rs:2927, style.rs:288, glass.rs:11 | The fixture asserts 88 at lib.rs:443. The original finding said it does not assert; that part was refuted. | Confirmed. |
| R-shell-session-5 | Request answers delivered while failed are dropped silently | session.rs:1205 | Lowered from S3. Consistent with M36's drop policy, but undocumented for answers. | Confirmed with correction. |
| R-winit-6 | `must_present` not cleared by a non-own redraw (`&&` short-circuit) | winit lib.rs:853 | One extra present after a resize or move. Category: perf. | Confirmed. |
| R-reload-5 | hot-host ignores the `usize::MAX` panic sentinel from `hot_save` | hot-host main.rs:143 | Fixture only. | Confirmed. |
| R-examples-8 | Stale counts and defaults in showcase and wake-gate docs | showcase main.rs:17 | "52"/"18" demos (actually 65). `--press` defaults to Divider. wake-gate says exit 0 (actually 77). | Confirmed. |
| R-docs-7 | Book says the sheet lint costs 183 µs | book/src/styling.md:147 | T26.17 #10 made it 4.04× cheaper. | Confirmed. |

## 3. Completeness critic

### Gaps the critic named (not reviewed or only skimmed)

- **fulgurite-wgpu internals.** About 2,000 of 2,629 lines are unread: collect, glyphs, image_slot, submit, the glass splits, gradients, the path mask, and its parity, alloc and shader tests. This is the largest unread surface.
  - Given R-core-style-1, it is unknown whether GPU snapping (`snap_out`, region snapping after M40) agrees with software on hairlines and shared edges.
  - It is also unknown whether gpu-parity's bound can see a disagreement.
- **Core modules with no owner:** most of `cx.rs`, `observe.rs`, `desc.rs`, `i18n.rs`, `menu.rs`, `inline.rs`, `font.rs`, `reload.rs` (only `build_fields`), and the non-impl half of `invalidate.rs`. The critic itself covered `bind`, `anim`, `gesture`, `drag`, `num`, `assemble` and `hit`.
- **Widgets never opened:** toggle, slider (beyond its press mapping), indicator, glass, vector, shader, image, chart paint, scroll outside its node impl, reload, and trim (903 lines).
- **Shell modules skimmed or unread:** contrast, golden, image encode, svg, shader, backend.
  - Side note: `Svg::escape` (svg.rs:146-160) does not filter XML-illegal control characters. It has no in-tree caller, so S4, and it is not filed.
- **Agent and winit files unread:** agent `png.rs` and `trace.rs`; winit `agent.rs`, `cursor.rs`, and the dnd half of `translate.rs`.
- **Other unread code:**
  - the benches crate;
  - `fixtures/embedded/src/lib.rs`, const-budget, binsize, bake-font and miri-smoke;
  - the doc-identifier, doc-path, book-include, attr-table, derive and lss check scripts;
  - `firmware_delta.sh`;
  - the windows, resume, tray and a11y drives;
  - `motion_present`, `windows_rss`, `mobile_check.sh` and `selftest/live.sh`;
  - most book chapters: layout, text, overlays, agent, backends, containers.

### Duplicates the critic named

All were merged above:
- core-pass-1 with core-event-1;
- core-pass-2 with core-data-2;
- macros-4 with lss-2;
- shell-host-2 with winit-2;
- shell-session-4 with winit-1;
- scripts-gates-1 with tests-vacuous-3;
- shell-host-5 with docs-8.

### Cross-cutting risks no single area checked

- **IME ordering combined with a stale preedit** (R-core-event-4 with R-widgets-text-1). An out-of-order commit can apply a composition range to a field whose text a still-queued event replaced. That turns an ordering defect into a `replace_range` panic. Unverified.
- **Agent-attached oracles** (R-agent-7 with the Boundaries findings R-core-pass-4, R-macros-1, R-macros-3). The audit's per-frame re-layout may make the shadow-oracle sweep, which runs with the agent attached, structurally blind to missing-mark defects. All the Boundaries defects above were found by reading, not by the oracle. Unverified.

### Critic's own finding (unverified)

**R-critic-1: `Drag<T>` clears the drag on release before a drop can take it**
- Location: `crates/fulgurite/src/drag.rs:110`. Severity S2. Category: api.
- Claim: `feed(PointerUp)` sets `phase = Idle`. `take()` and `payload()` require `Active`. The rustdoc says the drop is decided from `take` after release.
- Failure: feed-then-take on release always returns None, so a reorder list never drops.
- Gate gap: `a_release_ends_the_drag_but_does_not_drop` never calls `take()`. There is no in-tree user of `Drag`.
- Fix: an `Ended` phase that `take()` accepts once, or document take-before-feed. Then make the test assert `take()` after release.
- Status: not verified.

## 4. Refuted findings

| id | title | location | refuting reason |
|---|---|---|---|
| R-scripts-gates-R1 | observe-inlining (`just test`) has no positive control; its pattern is never shown to match | scripts/check_observe_inlining.sh:31 | `docs/plan-observe-cost.md` records the gate red on both arms at T35.0 and again under a T35.1 injection. The pattern matches the demangled path at HEAD, and the rename updated it. The failure scenario needs a future rename. What remains is a hardening suggestion (a standing plant in `scripts/selftest/`), S4 at most. |

Separately, verifiers refuted parts of these surviving findings:
- R-core-style-3: the negative `Fixed` length is clamped.
- R-widgets-other-3: the overflow is not pressable.
- R-shell-raster-4: the GPU does not draw nothing; it panics too.
- R-shell-session-4: agent input is refused while failed.
- R-agent-6: the slot-holding claim adds nothing.
- R-shell-host-5: the fixture does assert 88.
- R-lss-5: the font-size half is not established.

Each of these is a fact about the reviewer's reading, not about the code.

## 5. Suggested follow-up milestones

1. **Overlay and dispatch parity.** Pointer events inside overlays go through `dispatch_at`, and the event path's guards apply everywhere.
   - Findings: R-core-pass-1, R-core-event-2, -3, -5, -7, -8, R-core-pass-3.
   - Gates: a form in a Modal (click, type, slider hover); MenuBar hover-switch height under Boundaries.
2. **Text editing robustness.** Close every `replace_range` panic path, then the caret geometry.
   - Findings: R-widgets-text-1, -2, -3, -4, R-shell-text-1, -2, -4, R-core-event-4, R-widgets-text-5 (rebuild that test), R-widgets-text-6.
   - Also check the cross-cutting ordering risk in §3.
3. **Boundaries completeness, round 2.** Fix the visibility and fill-span gaps in the derive and the hit swallowing.
   - Findings: R-core-pass-4, R-macros-1, -3, -5, -6, -7, R-core-pass-2 (Dyn), R-widgets-other-3, R-core-style-3.
   - Rebuild the oracle so it can run without the agent attached (R-agent-7), and give `style_reads` an enum fixture (R-macros-2).
4. **Raster fidelity and parity.**
   - Findings: R-core-style-1, -2, R-shell-raster-1, -4, -5, -6, -2 (hoist the scratch and extend the gate), R-shell-text-3, -5, -6.
   - Review the unread wgpu snapping (§3), extend pixel_snap, and fix R-tests-vacuous-1 in the same pass.
5. **Tasks, inbox and reload lifecycle.**
   - Findings: R-core-data-1, -3, -5, -6, -7, R-reload-1, -2, -4, R-shell-session-1, -2, -5.
6. **Panic-screen and recovery state.** Everything the failed branch drops, queues or leaves latched.
   - Findings: R-shell-host-1, -2, R-winit-1, R-shell-session-4.
7. **.lss hardening.**
   - Findings: R-lss-1 (OOM loop, first), R-macros-4, R-lss-3, -4, -5, -6, -7, R-shell-session-3, R-scripts-gates-8.
8. **Keyboard and agent reach of widgets.**
   - Findings: R-widgets-other-1, -2, -4, -5, -6, -7, R-agent-1, -2, -3, -4, -5, R-core-event-6, R-shell-host-3, R-winit-3, -4.
9. **Gate hygiene, round 2.** Every gate checks its own setup and has a lower bound.
   - Findings: R-scripts-gates-1 through -9, R-tests-vacuous-2, R-examples-4, -5, R-agent-8, R-shell-raster-2, R-critic-1 (after verification).
10. **Doc currency sweep.**
    - Findings: R-docs-1 through -8, R-core-pass-5, -6, R-core-style-4, R-core-data-9, R-widgets-text-7, R-reload-3, R-examples-1, -6, -7, -8.
    - Add a static check that `docs/README.md` indexes every doc.

## 6. Second pass over the S2s (2026-10-14)

The first pass gave each S2–S4 finding one skeptic. This pass gave every
finding whose first-pass rating was S2 (50 of them, before merging) three
more skeptics. Each skeptic had a different lens:
- **text:** does the quoted code exist and say what is claimed;
- **reachability:** trace the scenario from a real entry point, and look
  for a guard;
- **consequence:** how bad is it, and is it already recorded as known.

They read a frozen worktree at `26ff183`, so fixes landing on the branch
could not change what they judged.

| result | count |
|---|---|
| findings judged | 50 |
| survived (at least 2 of 3 confirm) | **50** |
| votes that refuted | **0 of 150** |
| raised to S1 | 2: R-core-data-1, R-widgets-text-2 |
| lowered to S3 | 1: R-shell-text-3 |

**How far to trust it.** Unanimity across three lenses is consistent with
findings that each arrived with quoted code and a scenario. It is also
consistent with skeptics that agree too readily. This pass cannot tell
those apart. Only an injection can: break the mechanism, then watch a
test go red. Until a finding's fix lands with that evidence, treat it as
**likely, not proven**.

**The re-ratings:**
- **R-core-data-1, S2 → S1.** Votes: S1, S2, S1. Every application whose
  boot returns jobs is affected, and the window is idle until some other
  input wakes it.
- **R-widgets-text-2, S2 → S1.** Votes: S1, S2, S1. `set_str` is how an
  application resets a field, so the panic is one keystroke after an
  ordinary call.
- **R-shell-text-3, S2 → S3.** Votes: S3, S2, S3. It needs a `.ttc`
  fallback at a non-zero index, which no shipped configuration names.

**The fixing order** is the five S1s first, then the IME panic
(R-widgets-text-1). Each fix's commit names its id.

## 7. Fixed (2026-10-14)

The S1s, plus the IME panic. Each one has its own commit and a test that
was shown red first; the commit body records the red and green numbers.

| finding | commit | gate | red before | green after |
|---|---|---|---|---|
| R-core-pass-1 / R-core-event-1 | `e999b32` | `fulgurite-shell/tests/overlay_dispatch.rs` | focus stayed on field a after clicking b; slider 0.5 → 0.94 on unpressed moves | focus moved to b and 'x' landed there; slider stays at 0.5, and a pressed drag still moves it (0.83) |
| R-core-event-2 | `552212d` | `fulgurite-shell/tests/menu_bar.rs`, hover leg | Boundaries list 72 px against 42 by click | 42 / 42 under both strategies |
| R-shell-text-1 | `b1568f4` | `fulgurite-shell/tests/trailing_newline_caret.rs` (`truetype`) | caret line 0, x 38.6 (padded left 8.0), height 31 → 31 | line 1, x 8.0, height 31 → 50 |
| R-widgets-text-2 | `17ff1aa` | `fulgurite-shell/tests/set_str_resets_ranges.rs` | panic "range end index 11 out of range" | text "x" |
| R-widgets-text-1 | `39f66fd` | the same file, two cases | panic "range end index 14 out of range", both widgets | text "x" in each |
| R-core-data-1 | `33b8051` | `fulgurite/tests/inbox_wake.rs`, `fulgurite-shell/tests/boot_jobs_wake.rs` (`truetype`) | 0 wakes, in both tests | 1 wake |

**What fixing them found:**
- **The first R-widgets-text-2 test passed with the defect in place.**
  Ctrl+A puts the anchor at 0, which `set_str("")` also sets the caret
  to, so the stale selection was the empty 0..0. That is the "setup
  silently did not happen" shape. The finding was right; that test could
  not show it. The test now selects from the end and asserts the anchor.
- **R-core-data-1 reverses an M28 test.** `inbox_wake.rs` pinned "an
  early sender cannot wake" as intended. Its comment named this exact
  hazard and called it hypothetical.
- **R-core-event-2's gate was there and could not see it.** The hover
  leg asserted `open_title()` only, which is right while the geometry is
  wrong.
- **`truetype` is off by default in `fulgurite-shell`**, so a plain
  `cargo test -p fulgurite-shell` compiles every `truetype` test to
  nothing. Two of the gates above need `--features truetype`. `just ci`
  runs them; a bare package test does not.

**Still open from these findings:** focus loss mid-composition leaves
the provisional text in the value (the other half of R-widgets-text-1).
It is not a panic, because the range still points into unchanged text,
and whether a blur commits or cancels a composition is a behaviour
decision.

## 8. Found while closing

Defects the review did not name, found while closing M91's groups. They
are defined here so `scripts/check_review_ledger.py` holds each to a
ledger row, as it does the review's own.

**R-close-1: a window opened at a scale other than 1 lays out at the program's logical size read as physical pixels, and a demo switch leaves stale ink**
- Location: `crates/fulgurite-winit/src/lib.rs`, `Win::redraw` (now `fit_to_surface`) and `Win::open_window`.
- Claim: the session was told the surface's size only when the backend's `resize` answered that it changed. A backend is built at the window's `inner_size`, so on the first frame it answers `false`, and the session's `Host` kept the size `Program::host` built it with: the program's logical size, which `Host` reads as physical. At scale 1 the two agree. At scale 2 the host laid out at half the window (560x380 logical in a 2240x1520 surface), and its list declared that quarter as its bounds.
- Failure: closing group 1, M57/D6's scale-2 leg (`FULGURITE_DRIVE_LEGS=Boundaries+scale2 widget_drive.sh Switch`, under Xephyr with `FULGURITE_SCALE=2` since `9905cfd`) failed on its first action: the damaged frame differed from a full repaint over physical (627, 760, 945, 816), 1,913 px, max channel delta 217. The Label demo's body, squeezed into a 380-high window, drew lines past its box; switching to Switch never redrew them, because that ink is outside the rect retention damages (R-close-2). A window manager that resizes the window after mapping it hides the defect, because the first `Resized` makes the backend answer `true`. That is why T91.59's run on the desktop (scale 2, resized to 1920x1048) was green.
- Backends: the size is the window's and the session's, not the renderer's. `GpuBackend::resize` also answers `false` at the size it was built at, so the GPU window lays out at the same wrong size. Only the software leg was run.
- Gate gap: every scale test (`tests/damage_scale.rs`, `tests/scaled_damage.rs`, `tests/gpu_regions.rs`) builds its `Host` at the physical size directly, so host and surface agree by construction. The window's sequence (a session from the program, `set_scale`, a backend at the surface's size) ran only live, and the live leg ran at scale 1 under Xephyr until `9905cfd` (R-scripts-gates-3).
- Fix (`8d1c5e7`): `fit_to_surface` tells the backend and the session each on its own, every redraw (`Host::resize` is a compare when nothing changed), and `open_window` tells the session the surface's size beside `set_scale`, so an agent request served before the first redraw lays out right too.
- Gate: `a_window_opened_at_a_scale_lays_out_at_its_surface` in `crates/fulgurite-winit/src/lib.rs`. It drives the window's sequence through `fit_to_surface` into an offscreen canvas at scale 2, switches a long wrapping body to a short one, and compares the damaged frame with a full render. Red: "the damaged frame differs from a full repaint by 2171 px over [0, 120, 147, 218]", and the root laid out at 80x60 against 160x120. Green: 0 px, 160x120. Live: the scale-2 leg is green for Switch, Label, Select and DataGrid.

**R-close-2: text drawn past a box shorter than it is never damaged, so changing it leaves the overflow stale**
- Location: `crates/fulgurite/src/retain.rs`, `Recording::text_spaced`, which damages the run's `rect`; and the renderers, which draw a run's later lines past that rect.
- Claim: `text_spaced`'s rustdoc says a run's ink stays inside its rect at any pitch. That holds when the box is as tall as the text. A wrapping `Label` given less height (a `height: Fixed` rule, or limits tighter than its text) draws its later lines below its box, and retention damages only the box. When the text changes, the old lines below the box are never cleared.
- Failure: at scale 1, a 160x120 window with a `Label` fixed at 20 px whose long body wraps over several lines. Changing the body to "short" leaves 2,119 px stale over [0, 46, 150, 120], the lines below the label's box. This was found by running R-close-1's gate with the scale at 1 and the label's height fixed. In the showcase it is what made R-close-1 visible: the squeezed Label demo's body overflowed its card.
- Gate gap: none of the damage oracles gives a text widget less height than its text needs.
- Fix (decided D11, clip): both renderers draw a text run clipped to its rect, so a label sized shorter than its text shows the lines that fit. The rustdoc's claim is true by construction now, and the runs' cull is on the bare rect.
- Gates: `text_in_a_box_shorter_than_it_leaves_nothing_stale` (`fulgurite-winit`, R-close-1's gate at scale 1 with the body fixed at 20 px; red 2,119 px over [0, 46, 150, 120], green 0); `a_text_run_is_cut_at_its_own_rect` (`clip_test.rs`, block glyphs); `a_text_run_is_cut_at_its_rect_on_both_backends` (`fulgurite-wgpu`'s `parity.rs`, both backends with the system face).
- What moved: no golden and no test expectation. Three showcase entries' renders lose ink that was outside a run's rect: Avatar 5 px (a "J"'s left overhang), BarChart 6 px and LineChart 6 px (a "J" descender below the chart's own box).

**R-close-3: a `Button` styled hidden still paints its label**
- Location: `crates/fulgurite-widgets/src/ops.rs`, `Button::paint`.
- Claim: `ops::hide_subtree` relies on "a zero-area node paints nothing a renderer can see". `Button::paint` draws its label at the label's *measured* size, centred in the box with the offset clamped at zero, so a button styled `visible: false` is 0x0 and still draws its label at its position.
- Failure: a column of a `Button` labelled "GO" and a `Label`; hiding the button by id leaves "GO" drawn at the top of the column, over the label that moved up into its place.
- Found: while building T91.17's gate for R-macros-2, which holds every kind that declares `visible` to hiding its whole subtree (`style_reads.rs`, `hides_its_subtree`). It fired on `button` with 256 px² inked and nothing else.
- Gate gap: `tests/visible.rs` hid only a `Label` as its leaf, and `style_reads.rs` counted `visible` as read from the button's own geometry.
- Fix: `Button::paint` returns on a zero-area box. Gate: `a_hidden_button_does_not_draw_its_label` in `crates/fulgurite/tests/visible.rs`.


**R-close-4: a `TextArea` given a `Fixed` width narrower than its offer shapes at the offer**
- Location: `crates/fulgurite-widgets/src/textarea.rs`, `TextArea::layout`.
- Claim: the area shapes against `limits.max_w`, the width it was offered, not its own resolved width. A `Fixed` width below the offer means paint wraps a line that the measure did not, so carets, wrapping and height come from a layout that is not the one drawn.
- Found: by Phase E (T91.28), building the per-line measure. `ime_area.rs` sizes the window rather than the area to stay clear of it (`docs/results-text.md` M91/T91.28).
- Status: open, T91.82.

**R-close-5: Basic's multi-face fallback costs about 350 ms per keystroke on a 100 KB mixed document**
- Location: `crates/fulgurite-shell/src/text.rs`, the `Faces::Many` path.
- Claim: a document whose characters need a fallback face (Hebrew, which the system face lacks) goes through `Faces::Many` under `Shaping::Basic`. A keystroke there costs about 350 ms at 100 KB, against about 6 ms for a Latin document of the same size (`docs/results-text.md` M91/T91.28). That is two orders of magnitude, on the default shaping mode.
- Found: by Phase E (T91.28)'s `--doc mixed` bench arm.
- Status: open, T91.83. Category: perf.

**R-close-6: a border clamped to fill an odd-width box leaves its middle column at half coverage**
- Location: `crates/fulgurite-shell/src/software.rs`, `stroke_rounded_within`, and the GPU's stroke in `crates/fulgurite-wgpu/src/shader.wgsl`; both subtract the inner rect's SDF coverage.
- Claim: a border at least half the box's width is clamped so it fills the box ("a border thicker than half the box is a filled box"). The clamped inner rect then has zero width. At an odd width its centre line passes through the middle column's pixel centres, where the SDF reads coverage 0.5, so that column is drawn at half the border's coverage.
- Failure: a 3 px box with a 1.5 px (or wider) border at half alpha on white inks `[127, 192, 127]` against the filled box's `[127, 127, 127]`. The GPU agrees (`parity.rs`, `translucent_shapes_blend_once_on_both_backends`: 0 px over 8 levels in that box).
- Found: by T91.31, building R-shell-raster-5's arm, whose first oracle (stroke equals filled box) failed at the odd width after the double blend was fixed.
- Status: open, T91.84. S4: only a box narrower than twice its border shows it.

**R-close-7: the GPU backend's present is assumed to wait for the display, and on a server that delivers no vblank it does not**
- Location: `crates/fulgurite-winit/src/gpu.rs`, `GpuBackend::paced` (true); `crates/fulgurite-winit/src/lib.rs`, `next_frame`, which asked for the next frame at once after a present on a backend that said it was paced; `scripts/present_rate.sh` and `scripts/present_rate.py`, the gate's GPU leg.
- Claim: T91.41 (R-winit-5, D7) made a presented animating frame wait one display interval on the software backend, and left the GPU backend asking at once, on the reasoning that a swapchain with `wgpu::PresentMode::AutoVsync` waits in its present. FIFO waits only when the display server delivers vblanks, and Xephyr does not, so on it the GPU backend presents as fast as it renders, which is R-winit-5 again on the other backend.
- Gate gap: T91.41's GPU accept leg never ran on a GPU. `present_rate.sh` built the showcase with `--features agent` only, so the window could not make a GPU backend and the leg fell back to software; `present_rate.py` then printed NOT MEASURED and **exited 0**, against its own script's header, which says 77. The "accept leg" read as a pass.
- Failure: with the build line at `--features agent,gpu` and the fallback exiting 77, `DISPLAY=:73 scripts/present_rate.sh` (its own private Xephyr) runs the GPU leg on the RTX 4070 and fails: "backend 'gpu (NVIDIA GeForce RTX 4070 (Vulkan, DiscreteGpu))', paced True: 213 presents … in 2.00 s -- 106.4 presents per second (bound 75.0 = 1.25 x the display rate 60.0)".
- Found: by the coordinator, checking Phase G's report, 2026-10-15.
- Fix (`4aaa6d0`, T91.85): `next_frame` waits one display interval from the frame's start for every moving frame on every backend; only a deferred backlog asks at once. The backend's claim about its present is removed. The gate builds with `gpu`, and a fallback skips with 77.
- Gate: `scripts/present_rate.sh` on Xephyr: GPU 110.7 → 59.5 presents a second, software 60.0, bound 75.0; the injection (ask at once after a present) reads 94.4 and 109.1. The real desktop was not measured: its monitors were in DPMS Off, where FIFO waits about a second per present (`docs/results-frame-cost.md`).

**R-close-8: under the panic screen the window still publishes the application's accessibility tree**
- Location: `crates/fulgurite-shell/src/session.rs`, `Local::tree_for_platform` (`Session::a11y_tree`); `crates/fulgurite-winit/src/lib.rs`, the redraw's `failed()` return, which skipped the adapter's update.
- Claim: part of R-winit-1's claim ("`a11y_tree` keeps publishing the application's tree under the panic screen. This breaks M36 §2.2."). T91.37 fixed that finding's replay and left this half, as "outside the plan's fix list", while the ledger row said the finding was fixed. A screen reader under the screen is told the application's controls, which are not on screen and cannot be reached, and is never told that anything failed.
- Failure: `panic_queue.rs` with `a11y`: a session failed by a panicking click publishes `[(Button, "boom"), (Button, "count"), (Window, "fulgurite")]`.
- Found: by the coordinator, checking Phase G's report, 2026-10-15.
- Fix (`b4be3af`, T91.86): `recover::failure_tree`, a window holding the screen's lines as labels (the same list `failure_frame` draws), is what a failed session's `a11y_tree` answers; the window sends it on the frame that shows the screen. That last half is not shown, since it needs a live assistive technology.
- Gate: `the_panic_screen_publishes_its_own_tree` in `crates/fulgurite-shell/tests/panic_queue.rs` (`--features truetype,a11y`): red `[(Button, "boom"), (Button, "count"), (Window, "fulgurite")]`; green the title, the message, the location and "Press R to retry", none of the application's; after R the application's tree again.


**R-close-9: the agent's `input.fill` cannot write a multi-line value**
- Location: `crates/fulgurite-agent/src/lib.rs`, `input.fill`.
- Claim: fill types its text as `Event::Text` per character, a newline included. A `TextArea` takes a line break as `Key::Enter`, not as `Event::Text('\n')`. So a fill of "a\nb" into a `TextArea` loses the break.
- Found: by Phase I (T91.49), fixing R-agent-3.
- Status: open, T91.87, group 5.
## Follow-up: wgpu (T91.34, 2026-10-15)

The critic's largest unread surface (§3): `fulgurite-wgpu`'s `collect`,
`glyphs`, `path_mask`, `image_slot`, `submit` and the glass splits, the
region path, the shaders (`shader.wgsl`, `prelude.wgsl`, `blit.wgsl`),
`custom.rs`, `atlas.rs`, and the crate's parity, glass, alloc and shader
tests, with `scripts/gpu_parity.sh`. Three readers took one slice each
and confirmed what they could on the reference GPU (RTX 4070, Vulkan),
with probes outside the repository or injections in scratch worktrees.
The findings whose showing says "re-run" were then shown again by the
reviewer of record, by re-running the probe or by an injection in the
working tree (all reverted); the rest carry the reader's own
measurement. Findings that could not be shown are not filed (end of
this section). **These are not fixed here**: their tasks
are T91.60–T91.68, close group 7 (`docs/plan-review-fixes-26ff183.md`,
Phase M).

### The two lead questions

**Does the GPU snap hairlines and shared edges as the software now
does?** For every command `Scaled` snaps, **yes**: both backends receive
the same whole-pixel geometry after T91.30, and draw it alike. A new
`parity.rs` arm, `every_snapped_path_agrees_across_backends_at_fractional_scales`
(rounded and stroked hairlines, a rect and a rounded rect sharing a
`.5` edge, a square gradient inside a 1 px border), reads **0 px over 8
levels at 1.0, 1.25 and 1.5** (bound 2, worst 1). Injection: `Scaled`'s
`rounded_rect` left unsnapped turns it red at 813 / 1,044 / 1,239 px.
**For what `Scaled` does not snap, no**: a clip scope, a line, and a
text run's far edges reach the GPU fractional, and the two backends
round them differently (R-wgpu-1).

**Can `gpu-parity`'s bound see a one-row disagreement?** **No.** Run
live with every `RoundedRect` drawn one row lower on the GPU
(`collect`), `scripts/gpu_parity.sh` passed: `minimal` 320×160 read
**198 px (0.387%) over 8 against its 1% bound (512 px)**; the showcase's
PaintBox 1,705 px (0.200%) and VectorText 1,576 px (0.185%) against
8,512 px each. The same injection fails `parity.rs`'s
`every_region_is_within_its_own_bound` headlessly. R-wgpu-4.

### Findings

**R-wgpu-1: the GPU clips at pixel centres where the software canvas covers `floor..ceil`, so a fractional clip, line or text-run edge differs by a whole row or column**
- Location: `crates/fulgurite-wgpu/src/shader.wgsl`, the fragment's `p.x < in.clip.x || p.x > in.clip.z …` discard; `crates/fulgurite-wgpu/src/lib.rs` `collect`, which passes `clipped(*rect, clip)` unsnapped as every quad's clip. The software canvas iterates `floor(x0)..ceil(x1)` in `fill`, `blit_glyph`, `stroke_line` and `glass_within`.
- Claim: a quad's clip is tested at pixel centres, so a pixel less than half inside a fractional clip edge is discarded on the GPU and drawn whole by the software canvas. Since the clip is also the quad's own rect, the one-pixel skirt "so an antialiased edge has somewhere to ramp" is always discarded for rects and lines. `snap_out`'s rustdoc ("both backends follow one convention: `floor(x0)..ceil(x1)`") is false outside damage regions, and `parity.rs`'s `tolerance_is_bounded_at_fractional_edges` ("the GPU ramps it") holds only at the `.4`/`.6` edges it uses.
- Failure: `push_clip([0, 10.75, 64, 20.25])` then a full black rect: rows 10 and 20 are black on the software canvas and white on the GPU (255 levels). A 1 px line at x 10.3: column 9 reads 205 on the software canvas, 255 on the GPU. `Scaled::push_clip` and `Scaled::line` do not snap, and since R-close-2 a text run's rect is a clip with a fractional far edge, so every scroll viewport, line and text cut at 1.25 or 1.5 can show it.
- Showing: a `parity.rs` arm painting that clip and that line on both backends, asserting rows 10 and 20 and column 9 agree (they differ by 255 and 50). Shown by the reviewer's probe, re-run: `clip y=10: sw [0,0,0] gpu [255,255,255]`, `y=20` likewise; `line x=9: sw 205, gpu 255`.
- Severity: S2.

**R-wgpu-2: when a frame gives up on the image or glyph atlas, every damage region after the one that overflowed is neither cleared nor drawn**
- Location: `lib.rs` `draw_regions_into`: `outcome = self.collect(…); if outcome.is_err() { break; }`, then the give-up attempt submits only the regions collected so far.
- Claim: the rustdoc says a frame that does not fit is "drawn with what fitted". The regions after the overflowing one get nothing, and their damage is consumed, so a window keeps their stale pixels.
- Failure: two 600×600 images (they cannot fit the 1024² image atlas, which never grows) in region 1 and a rect turning from blue to red in region 2: after `draw_regions(l, [[0,0,50,50], [90,90,160,160]], page)` the rect's pixel (120,120) is still blue; with the regions swapped it is red. `atlas_stats`: `give_ups` 1, `resets` 1.
- Showing: that frame pair as a test; assert (120,120) is red. Re-run: `region2 px(120,120) [0, 0, 255, 255] (expected red)`, swapped `[255, 0, 0, 255]`.
- Severity: S2.

**R-wgpu-3: overlapping damage regions make a partial redraw with a glass panel differ from a full one, on both backends**
- Location: `crates/fulgurite/src/retain.rs` `Regions::push`, which merges a rect into an overlapping region without rescanning the regions it already passed; the GPU's rustdoc in `draw_regions` and `draw_regions_into` ("disjoint by construction"); `crates/fulgurite-winit/src/surface.rs`'s "written the same value twice".
- Claim: a grown region can overlap one already in the set and is drawn after it. A glass panel's blur in the later region reads a source that, outside that region, already holds the earlier region's finished pixels, panel included: the panel is blurred over itself. `Damage::regions` itself says regions may overlap, so the region path's "disjoint" claim is the false one.
- Failure: `Damage::rect([20,0,180,160]) ∪ rect([0,100,15,320]) ∪ rect([10,170,200,200])` on a 200×400 viewport gives `[[20,0,180,160], [0,100,200,320]]`. Stripes under `glass([60,40,140,120], 12, FROSTED)`, unchanged between frames, then a partial redraw over those regions: GPU 1,538 px differ from the full redraw (worst 26), software 1,546 (worst 22); in the reverse order, 0 on both.
- Showing: that damage and scene in `damage_oracle.rs` (software) and `parity.rs` (GPU), comparing partial with full. Re-run: `gpu [R, A] partial vs full: (1538, 26)`, `[A, R]: (0, 0)`, `sw [R, A]: (1546, 22)`.
- Severity: S2.

**R-wgpu-4: the live `gpu-parity` gate's 1% window bound cannot see a one-row disagreement, and on the showcase legs it exceeds all the ink the legs exist to check**
- Location: `scripts/gpu_parity.sh`, both comparisons (`frac > 0.01`).
- Claim: `minimal` is 320×160, so 1% is 512 px, while its measured baseline is 0 (`docs/results-gpu.md`); PaintBox and VectorText are 1120×760, so 1% is 8,512 px, more than PaintBox's 6,134 px and VectorText's 1,528 px of drawing ink. A GPU that draws a shape one row off, or a path in the wrong place, stays green; only a missing path-mask log line is caught.
- Failure: with every `RoundedRect` one row lower on the GPU, the gate passed live: 198 px (0.387%), 1,705 px (0.200%), 1,576 px (0.185%) over 8. `parity.rs` caught the same injection headlessly.
- Showing: that injection and run (the lead question above).
- Severity: S2 (vacuous gate).

**R-wgpu-5: `glass_parity.rs`'s B1 bound (10% of the panel) sits over a measured 0, so the GPU's specular, Fresnel, inner shadow and saturation are ungated**
- Location: `crates/fulgurite-wgpu/tests/glass_parity.rs`, B1; the terms in `shader.wgsl`'s glass branch.
- Claim: B1 measures 0 of 24,000 panel px over 8 (worst 3) and is bounded at 2,400. B2 compares dispersion on against off, so it cancels every other term. No other GPU test probes the material away from the panel's centre.
- Failure: `if (m.p0.z > 0.0)` → `if (false)` (no specular or Fresnel): B1 1,016 px (4.2%), worst 204, green. The reader also measured no inner shadow at 9.2% and no saturation at 0.8% B1 (B2 2.8 and 5.8 against 8), all green.
- Showing: the specular injection, re-run: `B1: 1016 of 24000 panel px over 8 (4.2%, bound 10%), worst 204`, `test result: ok`.
- Severity: S2 (vacuous gate).

**R-wgpu-6: above a blur of 4, the GPU's frosted glass is blurred less than the software canvas's**
- Location: `lib.rs`'s glass path, which blurs at full resolution with box windows scaled by `k`, against the software canvas's downsample by `k`, box, and upsample.
- Claim: the rustdoc says the GPU "delivers the same sigma". A window of `2hk + 1` taps has a variance below `k²` times that of a `2h + 1` window plus the resampling, so the GPU's effective sigma is 0.856 of the canvas's at `Material::FROSTED` (σ 12, k 5), 0.842 at σ 20, 0.930 at `LIQUID` on a 2x display (k 2).
- Failure: a flat FROSTED panel over a black/white edge: 10–90% edge width 33 px on the canvas, 28 on the GPU; 11.9% of the panel's pixels over 8, which would fail B1's own 10%. `glass_parity.rs` renders only LIQUID at k 1.
- Showing: a FROSTED case in `glass_parity.rs` (by the reader, on the reference GPU: 11.9% over 8).
- Severity: S2.

**R-wgpu-7: an image wider or taller than 1,024 px is never drawn on the GPU, and is drawn by the software canvas**
- Location: `lib.rs` `image_slot`, which returns `Ok(None)` for an image larger than the image atlas; `IMAGE_ATLAS` is fixed at 1024 and never grows, unlike the glyph atlas.
- Claim: the rustdoc calls this "refused, not scaled", but the backends disagree on ordinary input: any photo of 1,025 px or more, common at 2x, is blank under the GPU.
- Failure: one 1100×60 image at [10,10,1110,70]: pixel (500,40) is `[0,0,200]` on the canvas and the page `[255,255,255]` on the GPU.
- Showing: that frame on both backends (re-run in a probe of the reviewer of record).
- Severity: S3.

**R-wgpu-8: a target larger than the device's texture limit panics rather than failing**
- Location: `lib.rs` `make_target`, called from `Gpu::on` and `Gpu::resize` with no check against `max_texture_dimension_2d`.
- Failure: `Gpu::headless(40000, 4)` panics in `create_texture` ("Dimension X value 40000 exceeds the limit of 32768") instead of returning `None`; a resize past the limit does the same in a live window. A window spanning several monitors on an adapter limited to 8,192 or 16,384 is the realistic case. The software canvas has no such limit.
- Showing: that call under `catch_unwind` (re-run: `headless(40000,4): Err("panicked")`).
- Severity: S3.

**R-wgpu-9: a frame that cannot fit the image atlas re-rasterises and re-uploads everything on every frame, and its message cites the wrong limit**
- Location: `lib.rs` `draw_regions_into`'s retry: attempt 0 overflows, attempt 1 resets the glyph atlas and the images and overflows again.
- Claim: `AtlasStats`'s rustdoc says an idle frame adds no uploads. A set that never fits adds a reset and every image's upload each frame (2 uploads, 2.88 MB, in R-wgpu-2's frame, every frame). The give-up line names the device's texture limit (32,768), which bounds the glyph atlas, not the image atlas that overflowed.
- Showing: R-wgpu-2's frame drawn twice; `atlas_stats().resets` and `image_uploads` grow on the second.
- Severity: S3 (perf).

**R-wgpu-10: a stroked rect with a NaN width or radius fills its box on the GPU and draws nothing on the software canvas**
- Location: `lib.rs` `collect`, `Cmd::StrokedRect`: `width.min(half_w)` is `half_w` for a NaN width (`f32::min` returns the non-NaN operand); the radius likewise. `software::stroke_rounded_within` returns early on either. `DisplayList::stroked_rect` refuses only `width <= 0.0`, which NaN passes.
- Failure: `stroked_rect([10,10,50,50], black, 4.0, NaN)` records one command; its centre is white on the canvas and black on the GPU.
- Showing: that list on both backends (re-run: `nan stroke centre: sw [255,255,255] gpu [0,0,0]`).
- Severity: S3.

**R-wgpu-11: the GPU's glass blur clamps at the window edge where the software canvas renormalises, and the shader's comment says the opposite**
- Location: `shader.wgsl`, the blur's tap loop: "normalised by the number of contributing taps", but `n` counts every tap and `tap()` clamps to the edge; `software.rs`'s `box_rows`/`box_cols` divide by the samples that exist.
- Failure: a flat LIQUID panel at x 0 over a 3 px black strip: canvas `[107,123,138,151,…]`, GPU `[70,91,115,142,…]`, 37 levels, 4 columns over 8. A panel flush with the window (a sidebar, an app bar) is the ordinary case; no gate puts one there.
- Showing: that panel in `glass_parity.rs` (by the reader, on the reference GPU).
- Severity: S3.

**R-wgpu-12: no test reads a custom shader's `in.local` or the frame uniform's layout**
- Location: `crates/fulgurite-wgpu/src/prelude.wgsl`; the `FulguriteFrame` mirror in `custom.rs`; `tests/shader.rs`.
- Claim: every test shader returns a constant colour, so the mapping from the quad to `in.local`, and the order of the frame uniform's fields, are never observed.
- Failure: with `out.local = vec2(0.5)` (no mapping at all), `cargo test -p fulgurite-wgpu --features shader --test shader --test parity --test alloc` passed 2, 21 and 7 tests (by the reader, in a scratch worktree).
- Showing: that injection, and a gradient shader returning `vec4(in.local, 0, 1)` with its corners asserted as the fix's gate.
- Severity: S3 (vacuous gate).

**R-wgpu-13: the path-mask atlas key leaves out the tile's size, so a path whose far ink edge crosses a pixel reuses a mask one pixel too small, stretched**
- Location: `lib.rs` `path_mask`: `MaskKey::Path { hash, paint, frac, tile }` without `tw`/`th`, which depend on `ceil(ink[2]) - ix`; a fill's key also ignores the stroke width that grows the rect.
- Failure: a square path (10.9,10.9)–(20,20), then the same with its far corner at 20.001: `path_masks` stays 1 (a hit), and at (20,15) the canvas is white and the GPU black. Reachable through a raw or `wire::decode`d `Cmd::Path`, or a fill with a stroke width under 1/256 px.
- Showing: that frame pair (re-run: `path masks 1 -> 1`, `path x=20 row15: sw [255,…] gpu [0,…]`).
- Severity: S4.

**R-wgpu-14: a raw `Cmd::Line` with a NaN or zero width draws a hairline on the GPU and nothing on the canvas**
- Location: `lib.rs` `collect`, `Cmd::Line`: `hw = (width / 2.0).max(0.5)` before the cull. `DisplayList::line` refuses `width <= 0`, so only a raw or decoded list reaches it.
- Failure: a 190 px horizontal line with width NaN, and with width 0: 0 px inked on the canvas, 191 on the GPU, each.
- Showing: those two raw commands on both backends (re-run in a probe of the reviewer of record).
- Severity: S4.

**R-wgpu-15: a failed GPU readback is an empty buffer, and `parity.rs`'s `compare` scores an empty buffer as identical**
- Location: `lib.rs` `read_rgba`, which ignores the `map_async` result and can return an empty `Vec`; `tests/parity.rs`'s `compare`, which zips the two buffers.
- Failure: with `read_rgba` returning `Vec::new()`, `hairlines_through_scaled_agree_at_fractional_scales` and `every_snapped_path_agrees_across_backends_at_fractional_scales` stay green (as do `the_frame_uses_every_command`, `the_gpu_half_ran` and `an_inverted_rect_panics_neither_backend`, which do not compare pixels).
- Showing: that injection, run (`FULGURITE_REQUIRE_GPU=1 cargo test -p fulgurite-wgpu`): the two comparing tests listed pass.
- Severity: S3 (vacuous gate).

**R-wgpu-16: `parity.rs`'s shadow region is bounded at 110 px over a baseline of 54 that is one known float tie**
- Location: `tests/parity.rs`, `BASE_DISCRETE`'s shadow entry and `bound`'s `2b + 2`.
- Claim: the baseline is a tie at `d == -1`, where the two backends' thresholds (`d >= -1` and `d < -1`) round one row differently, so a shadow defect adding 50 px or fewer stays green. The reader's real injections (`cov = t`: 1,622 px) were all caught, so this bounds the gate's resolution, not its existence.
- Showing: move the shadow off the tie row and the baseline reads 0, which makes the bound 2 (by the reader; not re-run).
- Severity: S4.

### Not filed

Each was reported by a reader and could not be shown, or has no
reachable trigger: the GPU backend not marking the frame after a resize
as age 0 (correct today because `Host::resize` damages everything); a
surface that offers only sRGB formats double-encoding the blit (no
machine here offers one); `present` never reconfiguring a `Suboptimal`
swapchain; `Gpu::draw(list, None, Some((c, r)))` clipping the whole list
to `r` (no caller passes a smaller `r`); and a 1-LSB summation-order
difference between a path tile and the canvas's row, not quantified.
