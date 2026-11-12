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

## Follow-up: round 2 (T91.58, 2026-10-15)

A second review of the surfaces the first one never read (§3's critic list,
except wgpu, which is "Follow-up: wgpu"). Seven area finders, read-only at
`3bb8bc5`, each required to name the showing that makes its finding fail. A
skeptic checked each S0–S2 finding. **53 findings, none refuted: 14 S2, 30 S3,
9 S4.** As in both earlier passes, a unanimous read is not evidence; each S2's
fix shows it red first (plan §1). Under T91.58's stop rule the S2s are fixed in
group 6 (T91.70–T91.73), and the S3/S4s are recorded here for a later milestone
(T91.74). The full text, with each finding's evidence and its skeptic's reason, is
in the session's workflow journal; what follows is the record.

**R-l-1: instance_id collapses nested synthetic ids, so arenas inside arenas publish duplicate AccessKit NodeIds**
- Area: core. Location: `crates/fulgurite/src/observe.rs:412`. Severity S2. Task T91.70.
- Claim: `instance_id(container_node, row, t)` shifts `container_node << 44` without masking. When the container is inside another arena, `container_node` is already a synthetic id with bit 63 set. The shift then discards everything except its low 20 bits (the outer row's low 8 bits and the template index). The outer container's node and the high bits of the outer row are lost, so inner instances in different outer containers, or in outer rows that differ by 256, get the same id.
- Failure: `Ui { a: Repeat<Outer>, b: Repeat<Outer> }` with one row each, where `Outer` holds `inner: Repeat<Inner>`. Inner row 0 of `a` and inner row 0 of `b` both get id `1<<63 \| (2 << 44) \| 0 \| t`, because `instance_id(2,0,2)` and `instance_id(4,0,2)` agree in their low 20 bits. The TreeUpdate a platform adapter sends then holds two nodes with one NodeId. A screen-reader action or an agent `ui.resolve` reaches whichever comes last, and row r and row r+256 of one list also collide.
- Showing: Unit test: `assert_ne!(instance_id(instance_id(2,0,2),0,0), instance_id(instance_id(4,0,2),0,0))` fails, because both equal `(1<<63)\|(2<<44)`. Tree-level test in crates/fulgurite-widgets/tests: build the two-repeater `Ui` above with count 1 at every level, lay it out, call `observe::snapshot`, collect `nodes.iter().map(\|(id,_)\| id)` into a HashSet and assert its length equals `nodes.len()`. It fails by the number of inner nodes.
- Fix: Fold the parent id instead of shifting it, for example by hashing (container_id, row, template) into 62 bits with bit 63 set. Or pass the outer row and node through as a path and assert uniqueness in snapshot under debug_assertions.
- Skeptic: not refuted, S2.

**R-l-2: A control inside a disabled container is published as enabled to screen readers and the agent**
- Area: core. Location: `crates/fulgurite/src/observe.rs:135`. Severity S2. Task T91.70.
- Claim: `emit_node` withholds `Focus` using `disabled_at`, which walks ancestors, but calls `set_disabled()` only from the node's own `st[i].disabled`. `Style::disabled` means "this node and everything under it refuses input", and `record_painted` copies only the node's own style. So a Button under a `#form { disabled: true }` container is announced as enabled and still lists its Click action, while dispatch refuses it.
- Failure: A form disabled during a request (`#form { disabled: true }`): the screen reader reads every button in it as available and offers Click. Invoking it does nothing. The agent's `ui.getTree` reports no `disabled` on the buttons, so a drive asserting "Submit is disabled" by the field cannot pass for the inherited case.
- Showing: Add a case to fulgurite-shell/tests/disabled.rs (under `a11y`): a Ui with `#[widget_id("box")] box: Inner` where `Inner` holds `#[widget_id("off")] off: Button`, and the stylesheet `#box { disabled: true }`. Find the button's node in `h.accessibility_tree(..)` and `assert!(n.is_disabled())`. It fails (false), while `n.supports_action(Focus)` is already false, which shows the two flags disagree.
- Fix: Use `disabled_at(table, st, i)` for `set_disabled` too, computed once and shared with the Focus check. Do the same in the agent's JSON.
- Skeptic: not refuted, S2.

**R-l-3: restore_keep's field-by-field merge drops saved map entries, and its log says the rest was kept**
- Area: core. Location: `crates/fulgurite/src/reload.rs:169`. Severity S2. Task T91.70.
- Claim: When a kept struct no longer reads whole (it gained a field), `merge` lays saved keys over the fresh value's serialization by iterating only the fresh object's keys. A `HashMap<String,_>` or `BTreeMap` field serializes as an Object, so it recurses into it and keeps only keys the fresh build's map already had. Every saved entry the boot-built map lacks is dropped without a log line, and the log then claims "the rest of the struct was kept". A `Vec<Item>` whose `Item` gained a field is replaced whole by the saved array and fails to read back, so the whole struct falls back.
- Failure: Kept `struct State { notes: BTreeMap<String, String> }` holding {"todo": "x"}. The developer adds `extra: u32` and saves the file. The swap's plain read fails on the missing `extra`. The merge recurses into `notes` (fresh is `{}` from boot) and copies nothing. The window comes back with `notes` empty, and the bar reads "State.extra: missing from saved state; the rest of the struct was kept". The developer's in-session data is lost under a log line that says it was kept.
- Showing: In crates/fulgurite-shell/tests/reload_schema.rs (beside `a_struct_that_gained_a_field_keeps_the_fields_it_had`), add `notes: BTreeMap<String,u32>` to SettingsV1/SettingsV2. Save V1 with `notes = {"a": 1}` and restore into a V2 whose default has an empty map. `assert_eq!(v2.settings.notes.get("a"), Some(&1))` fails: the map is empty and `take_log()` has no line naming `notes`.
- Fix: When both sides are objects, also copy saved keys absent from fresh (a map's entries). If that makes the read-back fail, fall back to replacing that sub-object whole and log it. Log every saved key that was dropped.
- Skeptic: not refuted, S2.

**R-l-4: InlineClusters<N> cannot hold the end cluster of a full InlineText<N>, so the last character is never tinted**
- Area: core. Location: `crates/fulgurite/src/inline.rs:98`. Severity S2. Task T91.70.
- Claim: The doc claims "N clusters can never be too few for N bytes of text", but every measurer also reports the trailing insertion point (byte == len), and a pair at each direction change. N ASCII bytes therefore need N+1 clusters. When the field is full, the end cluster is dropped (`is_full` stops BakedFace at font.rs:198, and `cluster` ignores pushes past N). `caret::spans` then has no next cluster for the last character and is passed `ends = &[]` by TextInput, so the trailing edge is `c.x` and the span has zero width.
- Failure: On the no-alloc build, `TextInput<InlineText<64>>` is the default type. Type 64 ASCII characters and press Ctrl+A: the selection tint covers characters 0..63 and stops at the last character's leading edge. A composition underline ending at the text's end misses its last glyph the same way. The caret at the end falls back to `shaped_size.0`, which is the ceil'd width rather than the pen position.
- Showing: Test in crates/fulgurite/tests/inline.rs: shape "abcd" with `BakedFace` (or the per-byte measurer in tests/selection.rs) into `InlineClusters::<4>` and `assert_eq!(c.as_slice().last().unwrap().byte, 4)`. It fails: the last byte is 3. End to end: `TextInput<InlineText<4>>::new("abcd")`, `select_all()`, paint into a recording painter, and assert the tint rect's right edge equals the run width. It fails, ending at the advance of "abc".
- Fix: Pair `InlineText<N>` with `InlineClusters<{N + 1}>` (or 2N+1 to cover direction pairs), or pass `ends` (the run width) from TextInput so a missing trailing cluster still has an edge. Correct the doc claim.
- Skeptic: not refuted, S2.

**R-l-5: mirror_styles flips the vertical alignment of every row in a right-to-left locale**
- Area: core. Location: `crates/fulgurite/src/i18n.rs:131`. Severity S2. Task T91.70.
- Claim: `Style::align` is cross-axis alignment (style.rs:118 "Cross-axis alignment of a container's children"). In a row the cross axis is vertical. `mirror_styles` swaps Start and End on every style regardless of the container's axis, so in RTL a row whose children were top-aligned becomes bottom-aligned. A column, whose cross axis is horizontal, is the only case it gets right. It also does not reverse a row's main-axis order, which is what RTL actually changes for a row. No host calls it, and any re-cascade (`set_stylesheet`, `set_palette`, `style_by`) silently undoes a manual call.
- Failure: Toolbar `#[widget(row)]` with an icon (16 px) and a label (24 px), align Start. After `mirror_styles(&mut styles, RightToLeft)` and layout, the icon sits 8 px lower, at the row's bottom, and its horizontal order is unchanged. The RTL application gets a vertically shifted UI rather than a mirrored one.
- Showing: Test in crates/fulgurite/tests/i18n.rs: a derived `#[widget(row)]` Ui with two `Fixed` children of heights 10 and 40 and default align. Cascade, call `mirror_styles(&mut styles, RightToLeft)`, run `pass::layout_with`, and assert the 10 px child's `pos.y` is unchanged (0). It fails with 30.
- Fix: Mirror only alignment on a horizontal cross axis (columns), and reverse main-axis order for rows. That needs the axis, from the table or a seed, which `Style` does not carry. Until then, document the function as columns-only, and give the Host a hook so a re-cascade re-applies it.
- Skeptic: not refuted, S2.

**R-l-6: lss-coverage counts a sheet as read both ways when any file with that basename contains `reload(` -- including doc comments**
- Area: scripts. Location: `scripts/check_lss_coverage.sh:32`. Severity S2. Task T91.73.
- Claim: The gate keys coverage on the sheet's basename and treats the substring `load(` anywhere in a file as 'calls lss::load'. `#[reload(keep)]` contains `load(`, so a file that only mentions `app.lss` twice in rustdoc covers every `app.lss` in the repository.
- Failure: Delete the only real both-ways comparison of a sheet, for example hot-window's `lss::load(SHEET_PATH, ..)` assertions or counter-window's `app_lss_is_the_hand_written_sheet_both_ways`. The gate still prints `both ways in ...` for that sheet and exits 0. So `include_lss!` and `lss::load` can drift apart on a shipped sheet while the T61.5 claim (every .lss read both ways) stays green.
- Showing: Static plant for scripts/selftest/run.sh: `drop_lines fixtures/hot-window/src/lib.rs 'fulgurite_shell::lss::load('`, with CHECK='./scripts/check_lss_coverage.sh' and EXPECT='fixtures/hot-window/app.lss: NOT compared'. At HEAD it reports 'stayed green -- expected red', and the output names hot-window/src/lib.rs (via `#[reload(keep)]`) and crates/fulgurite-shell/src/program.rs as the comparison.
- Fix: Key coverage on the resolved path, not the basename. Require a code-level `lss::load(` call (comments and literals blanked with scripts/lib/rustsrc.py), and require it in the same file as the `include_lss!` of that path. Add a static plant that drops a load line from a file that also holds `#[reload(`.
- Skeptic: not refuted, S2.

**R-l-7: derive-attrs counts any `name =` / `name(` in test code as a use of helper attribute `name`**
- Area: scripts. Location: `scripts/lib/derive_attrs.py:56`. Severity S2. Task T91.73.
- Claim: USE's second alternative, `(?:^\|[\s,(]){a}\s*[=(]`, matches ordinary code such as `let app = ..`, `state(..)` or `value = ..`. A helper attribute with a common name therefore always has users, whether or not anything writes `#[name]`.
- Failure: If every `#[app(..)]` or `#[state]` were removed from tests, examples and fixtures, check_derive_attrs.sh would still print `app 259 uses` / `state 8 uses` and pass. That is the 'feature with zero coverage the compiler will never complain about' the script header says it refuses.
- Showing: Static plant: `replace crates/fulgurite-macros/src/lib.rs 'attributes(reload))]' 'attributes(reload, value))]'`, CHECK='./scripts/check_derive_attrs.sh', EXPECT='helper attribute `value` is declared but used by no'. At HEAD it stays green and prints `derive-attrs: value 27 uses`, although no `#[value]` exists anywhere.
- Fix: Count only attribute syntax: `#\[\s*{a}\b` (and, if wanted, the attribute inside `cfg_attr(..., {a}...)`) on code with comments blanked. Drop the bare-identifier alternative.
- Skeptic: not refuted, S2.

**R-l-8: SVG clipPath ids reuse the nesting depth, so sibling clips share one id and the later group is clipped to the earlier rect**
- Area: shell. Location: `crates/fulgurite-shell/src/svg.rs:122`. Severity S2. Task T91.72.
- Claim: open_clip names each <clipPath> `c{self.clips}`, where `self.clips` is the current open depth. close_clip decrements it, so the next PushClip at the same depth writes a second `<clipPath id="c0">` and a second `url(#c0)`. Duplicate ids are invalid XML ids, and every SVG renderer resolves `url(#c0)` to the first definition, so every clip after the first at a given depth uses the first clip's rect. Shader brackets (svg.rs:349) open through the same function, so they collide too.
- Failure: Any real frame has sibling clips, for example two scroll views or two cards that clip their content. Exporting push_clip([0,0,10,10]); rect; pop_clip; push_clip([50,50,100,100]); rect([50,50,100,100], RED); pop_clip writes two `<clipPath id="c0">`. The second group references the first clipPath, so the red rect at 50..100 is clipped to [0,0,10,10] and disappears from the exported document. The software canvas draws it.
- Showing: New test in tests/svg.rs, `sibling_clips_get_distinct_ids`: render the list above and collect every `<clipPath id="…"` value. Assert they are pairwise distinct. At HEAD it collects ["c0", "c0"] and fails. The existing `clips_open_and_close_as_groups` stays green because it opens only one clip.
- Fix: Use a monotonically increasing clip-id counter, as `grads` does, separate from the depth used for closing groups.
- Skeptic: not refuted, S2.

**R-l-9: SVG linear gradients put their endpoints on the inscribed unit diameter, not the canvas's corner-to-corner span, so diagonal gradients come out compressed and skewed**
- Area: shell. Location: `crates/fulgurite-shell/src/svg.rs:86`. Severity S2. Task T91.72.
- Claim: The canvas and GPU compute t from GradAxis: centre plus a unit direction, with span = \|w·ux\| + \|h·uy\|, so t=0 and t=1 fall on the box's extreme corners. The SVG writer emits x1/y1/x2/y2 = 0.5 ∓ (cos,sin)/2 in objectBoundingBox units. That has two effects. (a) The vector is only 1 bbox unit long, against a span that is up to √2 longer on the diagonal, so the stops are compressed toward the centre. (b) For a non-square rect, bbox units skew the isolines. Only angles of 0 and 90° agree. The radial branch was fixed for (b) in M82/T82.2 by switching to userSpaceOnUse; the linear branch was not.
- Failure: A red→blue gradient at angle π/4 over [0,0,100,100]: at (25,25) the canvas has t=0.25, the SVG has t≈0.147 (x1 sits at user (14.6,14.6), where the canvas's t is 0.146). The exported document shows visibly different colours across the whole diagonal band. On a 200x100 rect the isolines also have slope −2 instead of −1.
- Showing: New test in tests/svg.rs: render a gradient over [0,0,100,100] with GradShape::Linear { angle: FRAC_PI_4 }. Parse x1/y1 and map them to user space (bbox × 100 at HEAD). Assert `GradAxis::new(rect, Linear, [FRAC_PI_4,0,0]).t(x1, y1)` is within 0.01 of 0.0. At HEAD it is 0.146 and the test fails. An angle-0 version stays green, which is why the existing angle-0 tests never saw it.
- Fix: Write linear gradients in userSpaceOnUse, with x1,y1 = c − u·span/2 and x2,y2 = c + u·span/2 from GradAxis, as the radial branch does.
- Skeptic: not refuted, S2.

**R-l-10: A hidden VectorText keeps painting its glyph outline**
- Area: widgets. Location: `crates/fulgurite-widgets/src/vector.rs:271`. Severity S2. Task T91.71.
- Claim: `layout` returns early through `hide_subtree` when `!me.visible`, but it leaves `self.memo` (the outline) and `st[i].fg` from the last visible frame. `paint` never checks visibility or its own area. Derived containers paint every child unconditionally (fulgurite-macros/src/lib.rs:1334-1339). So a VectorText hidden after it has been shown still emits `Cmd::Path`, centred on its zero-size box.
- Failure: With the shell's `vector-text` measurer, an app shows `VectorText::new("turned", 30.0)` and then hides it with `Patch::new().visible(false)`. The node lays out 0x0, but the turned word is still drawn, in its last colour, at the node's position, over whatever sits there. style_reads.rs `hides_its_subtree` cannot see this: it hides the widget on its first layout, when the memo is still None, and it lays out with a measurer that has no outlines.
- Showing: Add a test under fulgurite-shell with `required-features = ["vector-text"]`. Build a Host with `#[widget_id("vt")] vt: VectorText` set to ("turned", 30.0) and pump; assert `h.app.ui.vt.is_vector()`. Then call `h.set_stylesheet(&[Rule::new(Selector::Id("vt"), Patch::new().visible(false))])` and pump again. Assert that `h.list.cmds` has no `Cmd::Path`. At HEAD it has one, with the run's bounds.
- Fix: In `paint`, return when `rect_of(s)` has no area (as Badge, Chip and Avatar do), or clear `self.memo` in the hidden branch of `layout`.
- Skeptic: not refuted, S2.

**R-l-11: Chart hover tooltip panics (f32::clamp min > max) on a chart narrower than its value pill**
- Area: widgets. Location: `crates/fulgurite-widgets/src/chart.rs:548`. Severity S2. Task T91.71.
- Claim: `paint_tip` centres the pill with `f32::clamp(s.pos.x, s.pos.x + s.size.w - w)`. When the pill (`tip_w + 12`) is wider than the chart, min is greater than max, and core's `f32::clamp` asserts and panics. That is reachable from an ordinary hover on any narrow bar or line chart, such as a sparkline in a table cell.
- Failure: A LineChart styled `width: 30px` with data [12.0, 30.0]. The pointer moves over it and `hot` becomes Some(k). Layout measures "12.00" (two decimals, because step is 0 without axes) at 11 px, about 30 px, so w is about 42. paint then calls `clamp(pos.x, pos.x - 12)` and panics with "min > max, or either was NaN". A release build without reload aborts the frame loop; debug builds show the M36 panic screen.
- Showing: Copy chart_axes.rs's `host()` and add `h.set_stylesheet(&[Rule::new(Selector::Id("line"), Patch::new().width(Length::Fixed(30.0)))])`, then pump. Post `Event::PointerMove` at the line chart's centre and pump. At HEAD this panics at chart.rs:548 with "min > max". After a fix, `h.app.ui.line.hot()` should be Some and the pump should not panic.
- Fix: Use `fulgurite::num::clamp` (which does not assert), or clamp `max` to at least `min`.
- Skeptic: not refuted, S2.

**R-l-12: Image with Fit::Cover is not cropped: it paints outside its own box**
- Area: widgets. Location: `crates/fulgurite-widgets/src/image.rs:161`. Severity S2. Task T91.71.
- Claim: `Fit::Cover` is documented as "Smallest size that covers the box, aspect kept. Cropped." But `placed()` returns a rect larger than the box, and `paint` emits `out.image(...)` with no `push_clip`. Nothing crops the image, so it draws over its siblings, outside the node rect that damage and hit testing use. Avatar, in the same crate, clips its own content (trim.rs:621-623); Image does not.
- Failure: A 200x100 thumbnail with `fit = Fit::Cover` in a 100x100 grid cell is drawn 200x100, centred, so it covers 50 px of each neighbouring cell. An animated image (`frame` moving) damages only its 100x100 node rect, so the overflow on the neighbours is left stale.
- Showing: In fulgurite/tests/image.rs, run the Cover setup (a 200x100 source in a 100x100 box) and paint into a DisplayList. Assert that the `Cmd::Image` lies inside a `Cmd::PushClip` whose rect is within the node's rect [0,0,100,100]. At HEAD no PushClip is emitted, so the assertion fails. Alternatively, render it on the software Canvas beside a sibling and read a pixel at x=120: it has the image's colour.
- Fix: Wrap the image in `out.push_clip(r)` / `out.pop_clip()` when the placed rect exceeds `r`.
- Skeptic: not refuted, S2.

**R-l-13: Skeleton shimmer is missing on blocks wider than about 1020 px: only three band copies are drawn**
- Area: widgets. Location: `crates/fulgurite-widgets/src/indicator.rs:389`. Severity S2. Task T91.71.
- Claim: The band repeats every `SHIMMER_PERIOD` (480 px) in window coordinates, but `paint` emits at most three copies, starting from the copy at or left of `r[0]`. Copies beyond `r[0] + ~1020` are never drawn, so a full-width skeleton on a desktop window loses its shimmer on the right part of the block for part of every cycle.
- Failure: Take a Skeleton at x=0, 1920 px wide, with phase 0.9. Then c=432 and k=-1, so band centres are drawn at -48, 432 and 912. The bands centred at 1392 and 1872, which intersect the block, are not drawn, so the right half of the row shows no highlight while the left half does.
- Showing: Build a Host 1920x40 whose tree is one `Skeleton` styled `width: 1920px`, with `phase = 0.9`, and pump. Count the `Cmd::Gradient` entries in `h.list` whose rect intersects [1332, 1452]. Expected 1, actual 0. The total number of gradient commands is 3, where the 5 copies that intersect the block are expected.
- Fix: Loop while `x < r[2]` instead of a fixed `0..3`.
- Skeptic: not refuted, S2.

**R-l-14: Chip is a focusable, clickable control but publishes Role::Label with no Click action and no selected state**
- Area: widgets. Location: `crates/fulgurite-widgets/src/trim.rs:440`. Severity S2. Task T91.71.
- Claim: Since M57/B2, Chip is "a control, where Badge is a label": it is FOCUSABLE, has `on_click`/`on_remove` and a controlled `selected`. Its `observe` still sets `Role::Label` and the text value only. It adds no `Action::Click`, unlike Button (ops.rs:799-801) and Toggle (toggle.rs:308), and publishes no toggled/selected state. Assistive technology therefore cannot activate a chip and is never told that a filter chip is selected. a11y_roles.rs:142 pins `row("Chip", "Chip", Role::Label, false)`, so the role table encodes the defect.
- Failure: With a screen reader, a Chip filter ("Open issues", selected, with on_click toggling it) is announced as static text. Orca/NVDA offer no activate action, and the selected state is never spoken, so a keyboard-free AT user cannot use the filter at all.
- Showing: In crates/fulgurite-widgets/tests/a11y_roles.rs, build the catalogue's Chip with `on_click: Some(..)` and `selected: true`, call `snapshot`, and assert `n.supports_action(Action::Click)` and `n.toggled().is_some()` (or `is_selected`). Both are false at HEAD.
- Fix: Publish Role::Button (or a toggle-button role when `selected` is meaningful), add Action::Click, and set the selected/toggled state.
- Skeptic: not refuted, S2.

**R-l-15: The failure trace is never written at a failure: nothing outside its own test calls it, and it cannot collect two of the facts its doc lists**
- Area: agent-winit. Location: `crates/fulgurite-agent/src/trace.rs:3`. Severity S3. Task T91.74.
- Claim: The module says it writes the frame's facts out at the moment of failure, including `app.perf` and `ui.screenshot`. Nothing does that. `Trace` has no caller outside `tests/trace.rs`, and `TestApp`'s failures (harness.rs:104 `fn fail`) never call `ui.explain`. `collect` dispatches through a `TreeRef` only, so the host-backed `ui.screenshot` cannot be gathered, and `app.perf` is never asked. Plan T12.4's gate ('a deliberately failing test writes a trace containing the failing selector's ui.explain output') is shown only on an in-memory string.
- Failure: `TestApp::click("#save")` on a button covered by an overlay with no handler returns `Failure { why: "the input reached no handler (`handled` was false)" }`. The failure carries no explain answer and no file is written, which is exactly the 'I clicked #save and nothing happened' case T12.4 was built for. A reader has to re-run the test, the outcome the module says it removes.
- Showing: Add a test in crates/fulgurite-agent/tests/harness.rs: a fixture with `#save` covered by a handler-less `Fixed` sibling, `let e = app.click("#save").unwrap_err();` then `assert!(e.why.contains("does NOT reach"), "{}", e.why)`. It fails today because `fail()` never consults `ui.explain`. Also: `grep -rn 'trace::Trace' crates/*/src` returns nothing.
- Fix: Have `TestApp::fail` attach `Trace::collect(.., Some(selector)).summary()`, optionally writing `to_jsonl` under target/, and drop app.perf and ui.screenshot from the doc. Otherwise give Trace an `AgentHost` so it can actually take a screenshot.

**R-l-16: `encode_rgba` panics on a zero width and writes an undecodable PNG on a zero height**
- Area: agent-winit. Location: `crates/fulgurite-agent/src/png.rs:41`. Severity S3. Task T91.74.
- Claim: `rgba.chunks_exact(stride)` with `stride = width*4 = 0` panics with 'chunk size must be non-zero'. With height 0, `raw` is empty, so `raw.chunks(65535)` yields no stored block. The zlib stream then has a header and an adler but no final deflate block, and IHDR declares a zero dimension the PNG spec forbids. `ui.screenshot` passes any host's `frame()` size straight in, and the public `Offscreen::new(w, h)` and custom `AgentHost` impls do not clamp, unlike the window (`size.width.max(1)` at winit lib.rs:971).
- Failure: A headless drive on `Offscreen::new(0, 240)` (or any host whose `frame()` reports width 0) sends `ui.screenshot`. The agent thread panics inside `encode_rgba`, which takes down a `TestApp` that has no catch_unwind. With height 0 the client gets `image_base64` that Python's zlib or `png::Decoder` rejects as truncated, instead of an error saying there is nothing to capture.
- Showing: A unit test in png.rs: `#[test] #[should_panic] fn zero_width() { encode_rgba(0, 1, &[]); }` panics today (the intended assertion is 'returns Err/refuses'). And `png::Decoder::new(Cursor::new(encode_rgba(1, 0, &[]))).read_info()` returns an error. Through the agent: `ui.screenshot` on a `Live` over `Offscreen::new(0, 10)` panics.
- Fix: Refuse `w == 0 \|\| h == 0` in `ui.screenshot` with INVALID_PARAMS, and debug-assert `rgba.len() == w*h*4` in `encode_rgba`.

**R-l-17: The pointer keeps the application's last cursor shape over M36's panic screen**
- Area: agent-winit. Location: `crates/fulgurite-winit/src/lib.rs:1096`. Severity S3. Task T91.74.
- Claim: `cursor::apply` runs only after the `if slot.session.failed() { ... return; }` early exit. So the frame that raises the panic screen, and every frame while it is up, never updates the window's cursor. Even if it ran, `Session::cursor` (session.rs:1109) forwards to `host.cursor()`, which reads the dead application's hovered node. If the pointer was over a TextInput or a SplitPane divider when the panic hit, the screen shows an I-beam or resize cursor over a surface with no controls, and input is swallowed.
- Failure: Hover a TextInput (the cursor becomes Text), then trigger a panic, for example with one of `just panic-drive`'s sites. The panic screen comes up and the pointer stays an I-beam until the user presses R, because nothing calls `set_cursor` on the failed path.
- Showing: In scripts/panic_drive.py, after the hover-then-panic step, read the X cursor with python-xlib's XFixes GetCursorImage (cursor name `xterm`/`text` versus `left_ptr`) and assert it is the default. It fails today. A headless half: a unit test that `Live::cursor()` is `Cursor::Default` after `failed()` becomes true, which also fails today.
- Fix: On the failed path, call `cursor::apply(&window, Cursor::Default, &mut slot.cursor_shown)`, or make `Session::cursor` answer Default while `failed()`.
- Corrected 2026-11-13, at the fix: the window's half is as written and was shown live. The session's half is wrong: `Host::recover_from_panic` releases the hover, so `Session::cursor` already answers `Default` while failed, and the headless test named above passes on the unfixed code. It is kept as a gate (it goes red with the hover's release removed).

**R-l-18: `just grid`'s two frame-correctness gates both compare narrowed frames, so neither can see a layout skip**
- Area: benches-fixtures. Location: `benches/src/bin/grid.rs:864`. Severity S3 (found S2). Task T91.74.
- Claim: The byte-identity gate exists to stop the probe 'report[ing] a saving that is really a frame which did less' (grid.rs:849-852). It compares arm_a ('bound') with arm_b ('narrowed'), and both are Boundaries frames marked at #formula. The full frame the saving is measured against (arm_forced, the `mark_all` row) is never compared. The split-twin gate (grid.rs:897-908) does compare a mark_all frame (an unsplit click) with a narrowed one (the split click). But that edit is one click, from "= 0" to "= 1". The file's own `edit_value` doc says this face's digits share one advance, so a stale box is the same size. The byte gate's comment names this exact trap, which it fixed for itself by moving to 1_234_567. So a framework defect that skips the edited label's layout leaves every assertion in `fn main` green.
- Failure: A Boundaries regression can stop the root and `top` from being re-laid out when only #formula is marked. Both narrowed arms then draw "= 1234567" in the stale "= 0" box. The two arms hash equal, and the split twin's "= 1" also fits the old box. `just grid` exits 0 and publishes a `bound`/`narrowed` frame time for a frame that did less work than the `mark_all` control it is compared with. That frame time is the T29.3/T29.6 figure in docs/results-damage-precision.md.
- Showing: Injection: crates/fulgurite/src/invalidate.rs:111. Change `!self.ranges.iter().any(\|&(rs, re)\| rs < e && s < re)` to `!self.ranges.iter().any(\|&(rs, re)\| rs <= s && s < re)`, so a range is dirty only when its start is marked. A root or `top` that only contains #formula then reads clean. Run `just grid`. Expected: 'frame hash: mark_all X, narrowed X' and 'split twin: unsplit Y, split Y' print equal, and the binary exits 0. `cargo test -p fulgurite-shell --test bind_marks` (an Everything-vs-Boundaries oracle at width-changing values) is expected to go red under the same injection. That shows the defect is real and grid's gates cannot see it.
- Fix: Hash arm_forced at the same value and assert it equals fa and fb. Drive the split-twin comparison to a value whose width differs from the screen's, for example click until cell = 10, or seed cell = 9 first. Print the formula box width beside each hash.
- Skeptic: not refuted, S3.
- Corrected on fixing (2026-11-12): half wrong as written. Under the named injection the byte gate did stay green (`mark_all 0x19e378e3cf79bf4a, narrowed 0x19e378e3cf79bf4a`, both frames still drawing "= 0"), but the split-twin gate went **red** (`unsplit 0x2f9e806b0dcdbfd1, split 0xe458c2d808e24d1`, exit 101): the injection skips the whole frame, not only the box, so "= 1" against a stale "= 0" differs whatever the digits' advance. `just grid` did refuse this injection; what was vacuous is the gate that names itself the byte-identity check. Both are fixed as suggested.

**R-l-19: The bench oracle's labels are all empty, so the dyn arm's text measure is never compared with the framework's**
- Area: benches-fixtures. Location: `benches/tests/equivalence.rs:75`. Severity S3. Task T91.74.
- Claim: equivalence.rs says 'same shapes, same math, so every node's size and position must agree exactly'. Every DLabel is built with `text: ""` (lib.rs:401), and every static `Label` in Ten/Card defaults to empty. So the label width path never computes anything but 0: the dyn arm's `8.0 * len` against BlockMetrics' `size * 0.5 * len`, plus wrapping, which the dyn arm does not implement at all. The two tests that claim node-for-node equivalence cannot fail on the text half of the layout model.
- Failure: The dyn control's label measure can drift from the framework's, for example a different advance or the missing wrap, and both oracle tests stay green. The crossover and fusion benches then rest on an equivalence claim that was only ever checked for zero-width text.
- Showing: Injection: benches/src/lib.rs:287, `8.0 *` -> `9.0 *`, or delete the `* self.text.len() as f32` factor. `cargo test -p benches --test equivalence` stays green: both `static_matches_dyn_node_for_node` and `assembled_matches_dyn_node_for_node` pass, because every label has len 0.
- Fix: Give the shapes non-empty, varied label text on both sides, including one that wraps at the root's width or a documented non-wrapping width. Assert that at least one label's width is non-zero before comparing.

**R-l-20: `--bin bindings` still names Badge/Chip rows '(no memo)', but both widgets now have a memo, so the rows time a hit**
- Area: benches-fixtures. Location: `benches/src/bin/bindings.rs:224`. Severity S3. Task T91.74.
- Claim: The arm says these widgets 'carry no `Measured`, so their unchanged row *is* a miss' and labels both rows '(no memo)'. Since M26/T26.8, Badge and Chip each hold a `FoldedText` memo. The rows now measure a memo hit and still publish under a name that says they price the missing memo, which is the quantity M26/T26.8's 55x was judged on.
- Failure: A reader re-running the bench to price 'no memo' gets a number within a few ns of `short, memo warm (hit)`. The printed guidance ('the gap is what M26/T26.8 removes') describes a gap that no longer exists, so the row cannot measure what it names.
- Showing: Run `cargo run --release -p benches --bin bindings`. The 'Badge layout, unchanged (no memo)' and 'Chip layout, unchanged (no memo)' medians land beside 'short, memo warm (hit)', not near the '~410 ns' trim.rs:310 cites for a reshape. `grep -n FoldedText crates/fulgurite-widgets/src/trim.rs` shows both fields.
- Fix: Rename the rows to 'memo hit (since T26.8)'. Either add a miss arm that alternates the text, as the Label miss arm does, or delete the stale 'no memo' comment and the println.

**R-l-21: `--bin textarea` (K81a's arm) never asserts the keystroke landed**
- Area: benches-fixtures. Location: `benches/src/bin/textarea.rs:87`. Severity S3. Task T91.74.
- Claim: Both timed loops post Tab to focus the TextArea, then post Text 'x' and time the pump. Nothing checks that the area took focus or that its text grew by n bytes, so a focus or dispatch change that drops the keystroke turns the rows into still-frame timings. K81a (docs/plan-shaped-paint.md) and T45.10 are judged on these rows. Its sibling `--bin markdown` asserts its setup ('setup: the appends did not land'); this one does not.
- Failure: The rows publish a fast keystroke time if the Tab no longer focuses the area (focus order, an overlay rule, a changed Tab semantics) or the Text event is not consumed. That would pass K81a's 1.5x comparison trivially, with both sides idle.
- Showing: Injection: delete textarea.rs:87 (`h.post(Event::Key { key: Key::Tab, ... })`) and :119. Run `cargo run --release -p benches --bin textarea -- 1 100`. It prints rows and exits 0, now timing frames in which no character was typed; no line fails or says so.
- Fix: After the loop, assert the area's text length is the document length + n, and print it beside the timing. Assert `pump`'s handled flag, or the focus, after the Tab.

**R-l-22: miri-smoke says its scrolled click 'resolves to a different row' and checks nothing that it ran**
- Area: benches-fixtures. Location: `fixtures/miri-smoke/src/main.rs:126`. Severity S3. Task T91.74.
- Claim: The module doc claims a smoke run of 'hit testing, dispatch, a scrolled repeater'. The step comment says a click 'resolves to a different row'. Nothing asserts that any dispatch landed: `clicks`, `rows` and `hits` are only printed. The binary runs in `just release-shape` and `just smoke` as the whole-core exercise. If the repeater's hit or dispatch path stops being reached, for example the instance press lands outside the button or the row handler is never resolved, the run is still exit 0. The run is crash-only, but its claim that these paths run is not checked.
- Failure: A regression that makes repeater rows unclickable (the class M56 found: 'a scrolled Repeat asked the wrong row for its handler') leaves `rows=[]` in the output and the gate green.
- Showing: Injection: in fixtures/miri-smoke/src/main.rs `bind`, replace `r.pick.on_click = on_pick;` with `r.pick.on_click = \|_, _\| {};`. `cargo run -p miri-smoke` still exits 0 and prints `rows=[]`, and `just release-shape` stays green.
- Fix: Assert `!app.rows.is_empty()` and that the scrolled click's row is greater than or equal to the first row after the scroll (5). Assert `app.clicks >= 1 + 7` (save plus inbox), and `hits > 0`.

**R-l-23: overlays.md says Select owns opening via on_event; since M33/T33.3 the application opens it through the trigger's on_click**
- Area: book. Location: `book/src/overlays.md:115`. Severity S3. Task T91.74.
- Claim: The chapter teaches that Select 'owns **opening**: a press on the trigger is consumed in `Node::on_event` ... It cannot be an `on_click`'. It also says closing needs no application code ('here it is what happens when you write no code for it'). At HEAD the opposite holds. Select is controlled: opening is the trigger's `on_click`, which the application writes, and dismissal needs the application's `on_dismiss` to clear its `open`, or the next binding reopens the menu.
- Failure: An author builds a Select from this chapter and leaves the trigger's `on_click` at its default, because the book says the widget opens itself. Clicking the trigger then does nothing. An author who does wire `open` and writes no `on_dismiss`, because the book says closing needs no code, gets a menu that reopens on the next bound frame after Escape or a press outside.
- Showing: In crates/fulgurite/tests/select.rs, delete the fixture line `app.ui.sel.trigger.on_click = \|s: &mut App, _: &EventCtx\| s.open = true;` (about line 98) and run `a_press_on_the_trigger_opens_it`. It goes red with "the trigger did not open the menu". The widget does not open itself, contrary to overlays.md:115.
- Fix: Rewrite the 'Select<S>: the dropdown' section to the M33 controlled shape: the trigger's on_click sets `open`, a row's on_click records the choice, `on_dismiss` clears `open`, and the value-form `#[bind(.., open)]`. Correct the struct sketch, and fix the stale comment in tests/select.rs:209-211.

**R-l-24: overlays.md says Incremental answers an overlay opening with whole-frame damage; T26.11 made it align the two streams**
- Area: book. Location: `book/src/overlays.md:37`. Severity S3. Task T91.74.
- Claim: The chapter says that opening an overlay changes the stream's length, 'which `Incremental` already answers with whole-frame damage. Correct, and already built.' Since M26/T26.11, Incremental keeps the previous frame and damages only the common-prefix/suffix middle. The same chapter later says a context menu's opening 'damages the list's ink and nothing else', which contradicts the earlier sentence.
- Failure: A reader takes from the book that opening a popup costs a full repaint. They then either avoid overlays for performance reasons, or treat a full-window damage report on popup open as expected. That would hide a regression of T26.11, which AGENT.md records as a 37.5x damage reduction.
- Showing: crates/fulgurite/tests/retain_align.rs::a_frame_that_grows_damages_only_what_appeared passes at HEAD: an Incremental frame that grows reports less than the viewport. The book's sentence predicts Damage::All, so the shipped test contradicts the chapter. Inject `lengths_align` -> `false` in Incremental's finish path and the same test goes red, which shows the book describes the injected behaviour, not the shipped one.
- Fix: Replace the sentence with the T26.11 behaviour: Incremental aligns prefix and suffix and damages the middle, and only `Streaming<N>` answers a length change with Damage::All. Cite docs/results-* for the ratio rather than restating it.

**R-l-25: layout.md's 'A Fixed child does not shrink to fit ... nothing clamps it and nothing warns' is false at HEAD**
- Area: book. Location: `book/src/layout.md:244`. Severity S3. Task T91.74.
- Claim: The first of the chapter's 'Two traps' says a child given more pixels than its parent 'takes them and overflows; nothing clamps it and nothing warns'. Every leaf resolves its box through `resolve_self`, which clamps a `Fixed` length to the limits it was offered. The agent's W1003 (since M55/T55.6) and W1004 warn about a child that escapes its parent or collides with a sibling. The anecdote the trap rests on, a container laying its children out across its offer, was a defect that M56 fixed (`within_own_size`).
- Failure: A reader designs around a non-existent overflow, for example by hand-clamping Fixed sizes. Worse, they rely on the claimed absence of a warning and ignore W1003 when it fires. The trap the chapter teaches is not the one the framework has.
- Showing: Add a ```rust snippet (or test) to the chapter: `#[widget(column)] struct Ui { a: Fixed }` with `ui.a = Fixed { w: 400.0, h: 20.0 }`, laid out under `Constraints { max_w: 300.0, .. }`. Assert `st[1].size.w == 400.0`, which is what the book claims. It fails, because `st[1].size.w` is 300.0. Separately, crates/fulgurite-agent/tests/lint.rs::w1003_fires_on_escape_without_clip passes at HEAD and contradicts 'nothing warns'.
- Fix: Replace the trap with what holds now: a Fixed length is clamped to its offer. Keep the T16.7 story as history and attribute it to the container-across-offer defect M56 fixed. Point at W1003/W1004 as the warning.

**R-l-26: layout.md teaches 'three container modes' and 'three lengths', but the derive accepts wrap and grid and Length has four cases**
- Area: book. Location: `book/src/layout.md:3`. Severity S3. Task T91.74.
- Claim: The chapter opens with 'three container modes, three lengths'. Its mode table lists only row/column/stack, under the sentence '`#[widget(...)]` on a `StaticTree` struct picks one'. The derive has accepted `wrap` and `grid` (with `columns = n`) since M27/T27.8, and attributes.md documents them. The intro's 'three lengths' contradicts the chapter's own '## Four lengths' heading, written when M85 added `Flexible`.
- Failure: A reader of the layout chapter, the one place the book teaches container modes, never learns that wrap or grid exist. They hand-build a flow layout out of rows. The chapter also contradicts itself on the number of lengths.
- Showing: Add a ```rust block to layout.md using `#[derive(StaticTree, Default)] #[widget(grid, columns = 2)] struct G { a: Fixed, b: Fixed, c: Fixed }`, and assert that `c` starts a second line (`st[3].pos.y > 0.0`). It compiles and passes under `just book`, which shows a fourth and fifth mode the chapter says do not exist. Mechanically, `grep -c 'wrap\\|grid' book/src/layout.md` returns 0 while macros/src/lib.rs:289-291 accepts both.
- Fix: Say five modes (row, column, stack, wrap, grid), add them to the table with a pointer to attributes.md and M27/T27.8, and fix 'three lengths' to four.

**R-l-27: agent.md's selector table omits `%k` and `~=`, and claims `~text` is the only term that reaches a repeater row**
- Area: book. Location: `book/src/agent.md:204`. Severity S3. Task T91.74.
- Claim: The selector table lists `#id`, kind, `~text`, `@file:line`, a table index and `#a > #b`. It then says '`~text` is the one term that reaches inside a virtualized list. Every other term is matched against the const `NodeDesc`'. The parser also accepts `%k` (row k of a repeater, M24/T24.4, the per-row addressing AGENT.md lists as done) and `~=text` (exact text, M27/T27.12). `%k` reaches arena rows without matching text. The agent's own rustdoc on `TextContains` repeats the stale claim.
- Failure: An agent or drive author following the book addresses a repeater row by its text, or by arithmetic over a resolved box. Those are the two fragile shapes `%k` was built to replace (lib.rs:2551-2558). Two rows with prefix-sharing names (`RichText`/`RichTextEditor`) cannot be told apart, because the book never mentions `~=`.
- Showing: crates/fulgurite-agent/tests/rows.rs::a_row_index_is_scoped_to_the_repeater_that_owns_it resolves `#left > %0` and `#right > %2` to rows (lines 438-441), and an_exact_text_selector_picks_one_of_two_prefixed_rows uses `~=`. Both pass at HEAD, so a documented-surface check over the book's selector table misses two live terms. `grep -c '%k\\|~=' book/src/agent.md` returns 0.
- Fix: Add `%k` (with `#owner > %k`) and `~=text` rows to the table, rewrite the 'one term' paragraph to name `%k` as the index route and `~text` as the text route, and fix TextContains' rustdoc in the same commit.

**R-l-28: text.md names the widgets that read line_height and overflow, omits Selectable, and says the lint would report it**
- Area: book. Location: `book/src/text.md:47`. Severity S3. Task T91.74.
- Claim: The chapter says '`Label`, `TextArea` and `RichText` read it [line_height]; the sheet lint reports a rule that sets it on anything else', and that '`Label` and `AppBar` read' overflow. Selectable (M80/T80.4) declares both fields in its seed and honours line_height in layout, so W1010 does not report such a rule, contrary to the chapter.
- Failure: A reader expects a `line-height` rule on a Selectable to be reported as having no effect, and drops it. The rule in fact changes the Selectable's pitch. The book's list of what reads the field is the documented basis for W1010's verdict.
- Showing: Build a tree with a Selectable and a sheet rule `Selector::Kind("selectable")` with `Patch::new().line_height(1.5)`, then run `ui.lint` (as crates/fulgurite-agent/tests/lint.rs does for W1010). No W1010 is reported, and the Selectable's laid-out height changes against the same tree without the rule. Both contradict text.md:47-48.
- Fix: Add Selectable to both reader lists, or say that the lint derives the reader set from each widget's Seed mask rather than listing widgets in prose.

**R-l-29: InlineText's derived PartialEq compares stale bytes past len**
- Area: core. Location: `crates/fulgurite/src/inline.rs:27`. Severity S3. Task T91.74.
- Claim: `#[derive(PartialEq, Eq)]` on `InlineText { buf: [u8; N], len }` compares the whole buffer. `clear`, `remove_range` and `set_from_str` leave old bytes past `len`, so two values with equal `as_str()` compare unequal.
- Failure: `InlineText::<8>::new("abcdef")` followed by `remove_range(3..6)` is `!=` `InlineText::<8>::new("abc")`, and a cleared buffer is `!=` `InlineText::default()`. Code that compares storage values (an application's change detection, a test's expected value) sees a change where there is none. The `String`-backed build compares by content.
- Showing: `let mut a = InlineText::<8>::new("abcdef"); a.remove_range(3..6); assert_eq!(a, InlineText::<8>::new("abc"));` fails in crates/fulgurite/tests/inline.rs.
- Fix: Implement PartialEq/Eq (and Hash, if added) by `as_str()`, or zero the tail on every shrink.

**R-l-30: BakedFace ignores newlines: a multi-line text measures and caret-maps as one line**
- Area: core. Location: `crates/fulgurite/src/font.rs:153`. Severity S3. Task T91.74.
- Claim: `BakedFace::shape` breaks lines only on overflow at spaces. A '\n' is looked up as a glyph, gets advance 0 and stays on the same line. The doc calls this "the minimum a text box needs to be usable", and the desktop measurer does break on '\n'.
- Failure: On the embedded profile, a Label or text field holding "Line 1\nLine 2" measures one line tall and paints "Line 1Line 2" run together. Its clusters all report line 0, so a caret after the newline sits on the first line.
- Showing: `BakedFace` (any test face, e.g. fixtures/embedded's) `.measure("a\nb", px, 0.0).h` equals one `line_height` rather than two. `assert!(h >= 2.0 * lh)` fails. Shaping into a `Vec<Cluster>` and asserting the cluster for 'b' has `line == 1` also fails.
- Fix: Treat '\n' as a hard break: record its cluster, set widest, x = 0, line += 1.

**R-l-31: invalidate.rs module doc still says every handler marks everything and that narrowing is OPEN**
- Area: core. Location: `crates/fulgurite/src/invalidate.rs:46`. Severity S3. Task T91.74.
- Claim: The module's "What is not answered here" section says that a handler that ran marks everything, "is what App's callers use", and that this is "Recorded as OPEN in docs/plan-invalidation.md T16.7". M29/T29.6 and M33 shipped narrowing for split applications. The host now marks all only when `!A::STATE_IS_SPLIT`, and bindings mark their own node through an address cache rather than "at zero runtime cost".
- Failure: A reader (or the book, which cites module docs) concludes that handled events always cost a full-tree frame and that the design question is open, though it was settled and measured in docs/results-damage-precision.md T29.6.
- Showing: crates/fulgurite-shell/tests/conservative_marks.rs `a_handled_event_narrows_only_for_a_split_application` passes, asserting that a split application's handled click leaves `Marks { all: false, .. }`. That contradicts the module doc's claim that a handler that ran marks everything.
- Fix: Rewrite the section to point to M29/T29.6 and M33: split applications narrow, and unsplit ones mark everything.

**R-l-32: Book orphan-anchor check is a substring match, so an anchor whose name prefixes an included one is never reported**
- Area: scripts. Location: `scripts/check_book_includes.sh:136`. Severity S3. Task T91.74.
- Claim: The reverse direction looks up `$abs<TAB>$name` with `grep -qF`, a substring search over lines `abs<TAB>included_name`. An orphan `// ANCHOR: recording` in a file whose `recording_image` anchor is included is treated as included. This is the prefix defect the forward direction's comment (lines ~78-84) says was fixed.
- Failure: An anchor added ahead of its chapter, or left behind when a chapter stops including it, goes unreported whenever an included anchor in the same file starts with its name. AGENT.md's rule 'anchors only WITH the chapter that consumes them' is then unenforced for that file.
- Showing: Static plant: `append crates/fulgurite/src/retain.rs '// ANCHOR: recording'` and `append crates/fulgurite/src/retain.rs '// ANCHOR_END: recording'`, with CHECK='./scripts/check_book_includes.sh' and EXPECT='ANCHOR: recording` is included by no chapter'. At HEAD it stays green. With `grep -qxF` it goes red by name.
- Fix: Use `grep -qxF` (whole-line match) on `$abs $name`.

**R-l-33: firmware-delta's cached base reads the work tree's binaries when CARGO_TARGET_DIR is absolute**
- Area: scripts. Location: `scripts/firmware_delta.sh:79`. Severity S3. Task T91.74.
- Claim: The base worktree records cargo's artifact paths in .fwd-paths once and reuses them on every later run. With an absolute CARGO_TARGET_DIR, or a `[build] target-dir` in ~/.cargo/config.toml, the base and work builds write the same paths. Each work build therefore overwrites the 'base' binaries, and the next run's base is the previous work tree.
- Failure: `export CARGO_TARGET_DIR=$PWD/target/shared; just firmware-delta HEAD~1` on a task that grew firmware_interactive by 2 KB: the first run FAILs correctly. A second run (cache hit) prints `.text N -> N (+0)` and exits 0, so K4's per-task cap passes for a task over it.
- Showing: With an absolute CARGO_TARGET_DIR exported: plant `static PAD: [u8; 2048]` used by firmware_interactive's main in the work tree, then run `./scripts/firmware_delta.sh HEAD` twice. Run 1 prints 'FAIL: firmware_interactive grew 2048 B' and exits 1. Run 2 prints '(+0) bound 1000' and exits 0.
- Fix: Copy the base binaries into `$WT/.fwd-bin/` (or record their sizes in `.fwd-sizes`) at build time and read those. Or force `CARGO_TARGET_DIR=$PWD/target` inside the base subshell.
- Corrected on fixing (2026-11-12): worse than written. Run 1 does not fail correctly either. Cargo keys a path package by its place in the workspace, so the base worktree and the work tree share one fingerprint in a shared target dir, and the work build that follows a base build is "fresh" and never rebuilt: a planted 2,048 B table read +0 on the first run as well. Recording sizes would not have fixed that, so the fix is the second option, the base's own forced target dir.

**R-l-34: windows-rss runs in `just live` but never fails: K89b prints FIRES with exit 0, and window 2's first present is not asserted**
- Area: scripts. Location: `scripts/windows_rss.sh:82`. Severity S3. Task T91.74.
- Claim: The only bound windows-rss checks, K89b's GPU share < 50%, is printed and never acted on. The second window's first present is polled for 4 s and never asserted. The script is in scripts/live.sh's aggregate, so `just live` and `just ci` report it as 'pass' even when the shared-context claim it measures is broken.
- Failure: Revert T89.10's context sharing so each window makes its own wgpu device. windows-rss prints 'GPU share 17.5 / 17.5 MB = 100% (bound < 50%: FIRES)' and exits 0, and `just live` reports `windows-rss: pass`. If window 2 never presents within 4 s, its RSS is read before its surface exists and the share reads low, with no complaint.
- Showing: Inject in the GPU backend: make each window create its own device instead of the shared context (undo `5f025ad`'s sharing). Then run `scripts/live.sh windows-rss`: the log ends in 'FIRES' and the aggregate line reads 'windows-rss: pass'.
- Fix: Exit non-zero when share_ratio >= 0.5. After the poll, fail when window 2's presents is still 0.

**R-l-35: windows-drive's no-agent daemon leg passes if the daemon exits 0 at once**
- Area: scripts. Location: `scripts/windows_drive.sh:131`. Severity S3. Task T91.74.
- Claim: The `phase5-noagent` leg claims the daemon 'still runs to its own Request::Quit' with no endpoint. It asserts only exit status 0 within 10 s: no minimum run time, no tick count, no Request::Quit line in the log. The agent legs check `(e) the daemon ended at about tick N, before its Quit at tick 40` (windows_drive.py:871), but this leg has no drive at all.
- Failure: A regression where a windowless program with no agent endpoint returns from the event loop at once, for example `event_loop.exit()` when there are no windows and no agent, exits 0 in milliseconds. The leg passes, though the daemon never ticked, never opened its panel and never reached tick 40.
- Showing: Inject in fulgurite-winit's run loop: when the session is windowless and FULGURITE_AGENT_ADDR is unset, call `event_loop.exit()` in the first `about_to_wait`. Run `scripts/windows_drive.sh`: the agent legs still pass (they set the endpoint), and `phase5-noagent` reports 'app exit status: 0 (expected 0)' and passes.
- Fix: Assert a floor on run time (QUIT_AT x PERIOD, about 4.8 s, less a margin), or have the daemon print its tick at Request::Quit and grep the log for tick 40.

**R-l-36: SVG StrokedRect whose width reaches the box's smaller side emits a zero-size rect and draws nothing, where both rasterisers draw the filled box**
- Area: shell. Location: `crates/fulgurite-shell/src/svg.rs:204`. Severity S3. Task T91.74.
- Claim: The writer insets the path by width/2 and sets the size to `(side - width).max(0.0)`. When width >= the smaller side, that side is 0, and SVG disables rendering of a rect with zero width or height. Since R-close-6 (7be8970a), the canvas and GPU clamp such a border to fill the box. A Style border_width (ops.rs:99) at or above a small control's height reaches this.
- Failure: stroked_rect([0,0,10,10], RED, 0.0, 10.0) is a filled red square on the canvas. The SVG writes `width="0.00" height="0.00"` and shows nothing.
- Showing: New test in tests/svg.rs: render stroked_rect([0,0,10,10], RED, 0.0, 10.0) and assert the emitted element has non-zero width and height (or is a filled rect). At HEAD the output contains `width="0.00" height="0.00"` and the test fails.
- Fix: Clamp width to half the smaller side, as the rasterisers do, and emit a filled rect when the clamped border fills the box.

**R-l-37: Contrast counts a run whose centre is clipped as 'never seen', so a partly visible run is never measured**
- Area: shell. Location: `crates/fulgurite-shell/src/contrast.rs:294`. Severity S3. Task T91.74.
- Claim: A run is put in `clipped` and skipped whenever its centre is outside the clip in force. The module doc (:39) and the field doc (:109) say such a run is never seen. That is false for a run that straddles the clip edge, such as a label half scrolled out of a ScrollView, or a run in a box shorter than its text. The visible half is never measured, so a failing pair there passes the per-demo contrast gate.
- Failure: push_clip([0,0,100,30]); rect([0,0,100,100], BLACK); text([0,20,50,50], "hi", 12, BLACK). Rows 20..30 show black on black (1:1). The report gives measured=0, clipped=1, and no failure.
- Showing: New unit test in contrast.rs with the list above: assert `r.measured.len() == 1` and `r.min().unwrap().ratio < 4.5`. At HEAD measured is empty and clipped is 1, so the test fails.
- Fix: Sample the visible part of the run's rect (for example, the centre of rect ∩ clip) instead of the rect's centre, or document the limitation accurately.

**R-l-38: Golden diff misreports a dimension change with equal pixel count as 0 differing pixels, and writes a malformed diff PPM on any size change**
- Area: shell. Location: `crates/fulgurite-shell/src/golden.rs:194`. Severity S3. Task T91.74.
- Claim: diff_stats treats only a body-length change as a size change. A 20x10 reference against a 10x20 frame has equal-length bodies, so it is compared pixel by pixel using the reference's width. A uniform frame reports `0 of 200 pixels differ, inside [0,0,0,0]` even though the verdict is Differs, because the headers differ. diff_image always writes the reference's header. When the frame is larger, it then appends more pixels than that header declares; when smaller, fewer. The '.diff.ppm' that the module calls 'the part that makes a golden usable' is then not a valid PPM. The doc comment at :191-193 says a size change is a total difference.
- Failure: A layout change transposes a recorded canvas, or grows it. The test fails with "0 of 200 pixels differ", or the diff artifact will not open in a viewer.
- Showing: New test in tests/golden.rs: record a 20x10 all-white canvas, then compare a 10x20 all-white canvas. Assert `Differs { differing, .. }` has differing == 200. At HEAD it is 0. For the artifact, compare a 20x20 canvas against a 20x10 reference, and assert the diff file's length equals its header's 3·w·h plus the header length. At HEAD it is 600 bytes longer.
- Fix: Compare the parsed dimensions first. On a mismatch, report a total difference and write the diff with the larger frame's header (or no diff).

**R-l-39: decode_gif refuses frames over the gif crate's default 50 MB limit as Malformed, below its own documented 256 MiB ceiling**
- Area: shell. Location: `crates/fulgurite-shell/src/image.rs:348`. Severity S3. Task T91.74.
- Claim: MAX_DECODED_BYTES documents 256 MiB as the point past which a decode answers TooLarge. decode_gif builds DecodeOptions::new() without set_memory_limit, so gif 0.14.2 caps each frame's RGBA buffer at 50,000,000 bytes (reader/mod.rs:125). A well-formed GIF with a frame over ~3536x3536 is therefore refused as `Malformed("memory limit reached")` before too_large is consulted.
- Failure: A valid 3700x3700 single-frame GIF (54.8 MB RGBA, under 256 MiB) answers ImageError::Malformed instead of decoding. The error also blames the file instead of a size limit.
- Showing: Test behind `image`: encode a 3700x3700 one-frame GIF with the gif crate's Encoder, then call decode_gif. Assert Ok with w == 3700. At HEAD it returns Err(Malformed(..)) and the test fails.
- Fix: Set `opts.set_memory_limit(MemoryLimit::Bytes(MAX_DECODED_BYTES))` so the two limits agree, and map DecodingError::MemoryLimit to TooLarge.
- Corrected 2026-11-13, at the fix: gif 0.14.2 answers a frame buffer over its limit as `DecodingError::OutOfMemory` ("Out of Memory"), not `MemoryLimit`, which it keeps for the LZW path. The refusal at the unfixed code read `Malformed("Out of Memory")`, and the fix maps both to TooLarge.

**R-l-40: The SVG writer does not clip a text run to its rect, against Cmd::Text's renderer contract**
- Area: shell. Location: `crates/fulgurite-shell/src/svg.rs:229`. Severity S3. Task T91.74.
- Claim: Since R-close-2 (decision D11), Cmd::Text states that a renderer draws the run clipped to `rect`, and the canvas and GPU both do. The SVG Renderer emits a bare <text> at rect[0], rect[1]+0.8·size with no clip. Ink past the rect, such as a long label in a narrow box or descenders below a short box, appears in the export and not on screen. The module doc claims the writer handles the whole command vocabulary.
- Failure: text([0,0,20,16], "a long label", 12, RED) shows the full string in the export, where both rasterisers cut it at x=20.
- Showing: New test in tests/svg.rs: render one text run and assert the <text> element is inside a `<g clip-path=` whose clipPath rect equals the run's rect. At HEAD there is no clip-path and the test fails.
- Fix: Wrap each <text> in a group clipped to its rect, through open_clip and close_clip, once clip ids are unique.

**R-l-41: sin_cos_deg turns a tiny negative angle into 90 degrees**
- Area: widgets. Location: `crates/fulgurite-widgets/src/vector.rs:102`. Severity S3. Task T91.74.
- Claim: `d - floor(d/360)*360` rounds to exactly 360.0 in f32 for any d in about (-1.5e-5, 0). Then `q = floor(360/90).rem_euclid(4) = 0` and `r = (360 - 0).clamp(0, 90) = 90`, which takes the `r == 90.0` arm and returns (1, 0), a quarter turn. `fract_euclid` in core guards exactly this rounding (num.rs:71-74, `if f >= 1.0 { 0.0 }`); `sin_cos_deg` does not.
- Failure: A VectorText whose bound angle settles at -1e-6 from an animation, or from an atan-derived value, is drawn rotated 90 degrees. Its layout box swaps width and height (`turned`), so the surrounding layout jumps too.
- Showing: Add a unit test: `let (s, c) = fulgurite_widgets::vector::sin_cos_deg(-1e-6); assert!(s.abs() < 1e-4 && (c - 1.0).abs() < 1e-4, "{s} {c}");`. At HEAD it returns (1.0, 0.0).
- Fix: After reducing `d`, map `d >= 360.0` to 0.0, as `fract_euclid` does.

**R-l-42: Axis and tooltip labels collapse to "0.00" for small-scale data**
- Area: widgets. Location: `crates/fulgurite-widgets/src/chart.rs:583`. Severity S3. Task T91.74.
- Claim: `fmt_num` caps decimals at 2, but `nice_scale` produces steps down to any power of ten. For data whose maximum is under about 0.02, every y tick label reads the same. The tooltip, which formats at `step / 10`, rounds every value under 0.005 to "0.00".
- Failure: A BarChart with axes over error rates [0.001, 0.004, 0.002] draws five y labels that all read "0.00", and hovering a bar shows "0.00". The scale carries no information.
- Showing: Add a unit test: `let (step, ticks) = nice_scale(0.004); let labels: Vec<String> = (0..=ticks).map(\|t\| { let mut b = [0u8; 16]; fmt_num(step * t as f32, step, &mut b).to_string() }).collect();` and assert the labels are pairwise distinct. At HEAD all are "0.00".

**R-l-43: ScrollView::overflow() disagrees with the range scroll is clamped to when the scroller has padding**
- Area: widgets. Location: `crates/fulgurite-widgets/src/scroll.rs:209`. Severity S3. Task T91.74.
- Claim: `overflow()` is documented as "the range `scroll` is clamped to", but it subtracts the outer size (`st[i].size`, padding included). `layout` clamps against the inner viewport (`outer - padding`). With padding p on the main axis, `overflow()` is p too small.
- Failure: An app that implements "scroll to bottom" as `sv.scroll = sv.overflow(&st, i)` on a scroller with `padding: 10` stops 20 px short of the end. An "at end?" check of `scroll >= overflow()` is true 20 px early.
- Showing: Copy fulgurite/tests/scroll_view.rs's setup (viewport 100, content 240) and give the scroller `Patch::new().padding(Edges::all(10.0))`. Set `scroll = 1e9`, lay out, and assert `s.scroll == s.overflow(&st, 0)`. At HEAD it reads 160 against 140.

**R-l-44: Picker restore takes an out-of-range swatch or file index without logging, against the reload rule**
- Area: widgets. Location: `crates/fulgurite-widgets/src/reload.rs:457`. Severity S3. Task T91.74.
- Claim: The module's rule 1 is that "Every restore that cannot use a saved value keeps the fresh one and logs it", and Strip, Chooser and Pagination check their range through `took`. Picker writes `color` and `file` straight from the JSON with only `.max(0)`. A build with fewer swatches or files keeps an index no cell matches, and nothing is logged.
- Failure: v1 has a FilePicker with 8 files and the user picks file 7. The edited v2 lists 3 files. After the swap the trigger reads "", no cell is lit, and `take_log()` is empty, so the swap silently dropped the value.
- Showing: With the `reload` feature: build a FilePicker, call `set_files` with three names, then `restore` it from `json!({"open":false,"color":0,"year":2026,"month":1,"day":1,"hour":0,"minute":0,"file":7})`. Assert that `fulgurite::reload::take_log()` is non-empty and that `file < file_count()`. At HEAD the log is empty and file is 7.

**R-l-45: No test pins the `Cursor` to `CursorIcon` mapping; swapping two arms stays green**
- Area: agent-winit. Location: `crates/fulgurite-winit/src/cursor.rs:26`. Severity S4. Task T91.74.
- Claim: `icon()` claims that every variant maps to the right platform cursor ('Total, deliberately'). No test in the workspace calls `cursor::icon` or `cursor::apply`. The only call site is lib.rs:1144, which needs a live window. A transposed arm compiles, because the match is still total, and nothing turns red.
- Failure: Swap `Cursor::ColResize => CursorIcon::RowResize` and `Cursor::RowResize => CursorIcon::ColResize`. A SplitPane or PaneGrid divider then shows the perpendicular resize arrow, and `cargo test -p fulgurite-winit` and every drive stay green.
- Showing: Apply the ColResize/RowResize swap and run `cargo test -p fulgurite-winit`. It passes, which is the vacuity. The new test, `assert_eq!(icon(Cursor::ColResize), CursorIcon::ColResize)` for all eight variants, goes red under the swap.
- Fix: Add a table test that asserts `icon(c)` for each of the eight variants.

**R-l-46: A trace records a method's error under the key "result", so the JSONL cannot tell a failed method from an answer**
- Area: agent-winit. Location: `crates/fulgurite-agent/src/trace.rs:90`. Severity S4. Task T91.74.
- Claim: `ask` keeps an error 'as the error', per its doc. It stores the `error` object in the same slot as a result, and `to_jsonl` writes every entry as `{"method": m, "result": value}`. A Lumen-format reader, which the doc says 'reads ours', sees a successful result whose body happens to be `{code, message}`.
- Failure: `collect(.., Some("#nope"))` writes `{"method":"ui.explain","result":{"code":-32602,"message":"no node matches..."}}`. Tooling that filters on an `error` key reports the explain as having succeeded.
- Showing: In tests/trace.rs `the_jsonl_carries_every_method_including_the_ones_that_errored`, add `assert!(jsonl.lines().any(\|l\| l.contains("\"error\"")))`. It fails today.
- Fix: Keep a flag per entry and emit `"error"` for failed methods.
- Corrected 2026-11-13, at the fix: a selector that matches nothing answers NOT_FOUND, so the line is `{"code":-32001,"message":"selector `#nope` matched nothing"}`, not -32602.

**R-l-47: grid.rs cites `fulgurite-shell/src/lib.rs:694` for the handled `mark_all`; that line is now the shadow oracle's `differs` closure**
- Area: benches-fixtures. Location: `benches/src/bin/grid.rs:584`. Severity S4. Task T91.74.
- Claim: Arm C's doc points readers to `mark_all()` at `fulgurite-shell/src/lib.rs:694`. The handled-event marking now lives in `Host::mark_handled` (lib.rs:2157-2177), and since M29/T29.6 it narrows for split applications. The same doc block also says arms are 'reported as (layout µs, paint µs, raster µs)', but they return `()` and report through `Samples`.
- Failure: A reader following the citation lands in unrelated oracle code and misses that the split path narrows.
- Showing: `sed -n 694p crates/fulgurite-shell/src/lib.rs` prints the `differs` closure, not a `mark_all` call. `grep -n 'fn mark_handled' crates/fulgurite-shell/src/lib.rs` gives 2157.
- Fix: Cite `Host::mark_handled` by name, not by line, and correct the return-shape sentence.

**R-l-48: binsize's manifest describes two binaries; the crate has one**
- Area: benches-fixtures. Location: `fixtures/binsize/Cargo.toml:8`. Severity S4. Task T91.74.
- Claim: The manifest says 'Code-size comparison: two binaries doing the same work over the same 90-node shape, one per path'. Only `src/bin/binsize.rs` exists, and `check-extra` prints its size with no comparison and no bound.
- Failure: A reader expects a comparison arm that was removed. The printed size has nothing to compare against and cannot fail.
- Showing: `ls fixtures/binsize/src/bin` prints one file. `grep -n binsize justfile` shows no bound applied.
- Fix: Reword it as a single-binary size record, and say it is unbounded.

**R-l-49: invalidation and cascade benches call Ten10 'ten columns of ten'; it is ten 90-node Blocks**
- Area: benches-fixtures. Location: `benches/src/bin/invalidation.rs:86`. Severity S4. Task T91.74.
- Claim: Both benches describe the fixture as 'ten columns of ten'. Ten10 is ten `Block`s of 90 nodes each, 901 nodes. The marked subtree is a 90-node Block, which the 'a tenth of the tree' clause gets right and the shape description does not.
- Failure: Readers scaling the per-node figures from the comment get 100 nodes, not 901.
- Showing: `cargo run --release -p benches --bin invalidation` prints 'layout of 901 nodes' and '(nodes 1..91)' for the marked range, which contradicts 'ten columns of ten'.
- Fix: Say 'ten 90-node Blocks (901 nodes); one Block is a tenth'.

**R-l-50: text.md says the desktop storage profile is `Cow<'static, str>`, but the alloc default is `String`**
- Area: book. Location: `book/src/text.md:19`. Severity S4. Task T91.74.
- Claim: The storage list presents `Cow<'static, str>` as the desktop choice. The framework's default text storage under `alloc` is `String`, and under no-alloc it is `InlineText<64>`. Cow is only one type that satisfies `AsRef<str> + Default`.
- Failure: A reader assumes the desktop `Label` stores a borrowed literal for free. In fact a default `Label` holds an owned `String`, so `set("...")` allocates.
- Showing: In a ```rust book block built with alloc: `assert_eq!(core::any::type_name::<fulgurite::text::DefaultTextStorage>(), "alloc::string::String")`. It passes, which contradicts the chapter's naming of Cow as the desktop profile.
- Fix: Name `String` (alloc default) and `InlineText<N>` (no_std default), and mention Cow as an option the blanket impl allows.
- Note (2026-11-13, at the fix): the claim holds, and the Failure sentence is wrong in one detail. A bare `Label` is `Label<&'static str>` (`crates/fulgurite-widgets/src/ops.rs`), not an owned `String`. `DefaultTextStorage` is the default of `TextInput` and `TextArea` only. The chapter says both.

**R-l-51: overlays.md's Popup sketch lists three anchors; `Anchor` has five**
- Area: book. Location: `book/src/overlays.md:65`. Severity S4. Task T91.74.
- Claim: The `Popup<W>` sketch gives `anchor: Anchor, // Below \| Above \| Over`. The enum also has `WindowBottom` (M57/B34, toasts) and `At { x, y }` (M90/T90.4). The chapter itself uses `At` later. The sketch also omits `passive` and `modal`, which the Tab section depends on.
- Failure: A reader of the sketch does not know that a toast anchor exists and assumes a context menu needs a custom anchor. The chapter contradicts itself between line 65 and line 210.
- Showing: `grep -c WindowBottom book/src/overlays.md` returns 0. Matching every variant of `fulgurite_widgets::popup::Anchor` against only the book's three names fails to compile with a non-exhaustive-match error naming `WindowBottom` and `At`.
- Fix: List all five variants in the sketch (or include popup.rs's struct by anchor) and add `passive`/`modal`.

**R-l-52: The `symbols` module's doc comment is attached to `build_fields`**
- Area: core. Location: `crates/fulgurite/src/reload.rs:251`. Severity S4. Task T91.74.
- Claim: Lines 251-258 ("The symbol names a reloadable app exports and a loader looks up ...") were meant for `pub mod symbols` but sit directly above `build_fields`'s own doc, so rustdoc joins them. `build_fields` opens by describing symbol names, and `symbols` has no module doc. Lines 22-23 also repeat `#[cfg(feature = "alloc")]`.
- Failure: Rustdoc for `fulgurite::reload::build_fields` starts with a paragraph about symbol names, and `fulgurite::reload::symbols` is undocumented.
- Showing: `cargo doc -p fulgurite --features reload` (or reading the source): the summary line for `build_fields` on the module index is "The symbol names a reloadable app exports and a loader looks up."
- Fix: Move lines 251-258 above `pub mod symbols` and delete the duplicate cfg.

**R-l-53: "No observe, on purpose" comments sit above an observe impl (Divider, Skeleton)**
- Area: widgets. Location: `crates/fulgurite-widgets/src/indicator.rs:403`. Severity S4. Task T91.74.
- Claim: Both widgets now implement `observe` (M57/D7: `set_hidden`, plus busy and GenericContainer for Skeleton). A stale comment in the same impl block still says they have none on purpose and are "allowed by name in the agent's coverage walk" as a GenericContainer. They publish `hidden`, which that claim does not describe.
- Failure: A reader who trusts the comment deletes the `observe` impl as dead or contradictory. The leaves then publish as visible nameless containers again, which is the defect the M57/D7 sweep flagged.
- Showing: `grep -n -A22 'No `observe`, on purpose' crates/fulgurite-widgets/src/trim.rs` shows the comment followed, in the same `impl Node for Divider`, by `fn observe` at trim.rs:104. Emitting either node in a11y_roles.rs's `snapshot` returns `is_hidden() == true`, which contradicts the comment's "stays GenericContainer" with nothing published.
