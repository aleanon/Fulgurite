# Text: what the measurer, the painter and the editors agree on

M45's results (`docs/plan-text-correctness.md`). Every figure a text
gate prints is recorded here once and cited from the rustdoc, the plan
and the commits.

## T45.0 — the baseline, at `826c7c3` (2026-09-26)

Each gate was written before its fix and committed `#[ignore = "red
until T45.k"]`. The quantity it prints, beside its bound:

| item | gate | finding | at `826c7c3` | bound |
|---|---|---|---|---|
| 1 | `fulgurite-shell/tests/text_containment.rs` | R10-F1 | **600 / 1200** runs re-wrapped, worst overhang 93 px (y) | 0 wrapped, 1.0 px |
| 2 | `fulgurite-text/tests/paint_shaped.rs` | R10-F2 | painted `[1390, 1366, 1375, 1365, 1371]` against shaped `[5256, 5260, 5277, 5288, 5341]`; unwrapped paint **equals the isolated cmap forms** | painted = shaped, ink in box |
| 3 | `fulgurite-text/tests/shaping.rs` | R10-F11 | green: RTL x falls 24.07 → 0.0; joined width 37 against 47.47 summed | x falls; width < summed |
| 4 | `fulgurite-widgets/tests/measure_scale_widgets.rs` | R2-F6 | `TextInput` served 129 (width and caret) against fresh 130; `TextArea` caret 129 against 130 | served = fresh |
| 5 | `fulgurite/tests/measure_key.rs` | R2-F10 | **5** measurer calls for five NaN layouts | 1 |
| 6 | `fulgurite-shell/tests/font_fallback.rs` | R10-F12 | `你好` and `שלום` laid out as glyph 34 (`?`) at every character, pixels identical to `??`/`????` | 0 substituted |
| 7 | `fulgurite-shell/tests/paste.rs`, `clipboard.rs` | R8-F4, R8-F5, R10-F5, R10-F6 | 6 mismatches (newlines lost, count 8 for 6 kept); a 256 KB paste **4,096 pumps** | 0; 1 pump |
| 8 | `fulgurite-shell/tests/graphemes.rs` | R10-F7 | **0 / 40** whole graphemes, five widgets | 40 / 40 |
| 9 | `fulgurite-shell/tests/text_motion.rs` | R10-F14 | **12** motions wrong of 12 (0 since T45.6) | 0 |
| 10 | `fulgurite-winit/tests/key_text.rs` | R10-F8 | **0 / 4** multi-character key texts whole (`"^a"` → `"^"`) | 4 / 4 |
| 11 | `fulgurite-winit/tests/clipboard_shortcut.rs`, `clipboard.rs` | R10-F13 | **6 / 12** decisions wrong; `NumberInput` copy `None` | 0; its text |
| 12 | `fulgurite-shell/tests/compose_marks.rs` | R10-F15 | `NumberInput` refused `"12"` and `"ab"` alike | accept `"12"`, refuse `"ab"` |
| 13 | `fulgurite-shell/tests/textarea_scale.rs` | R16-F7 | plain 20→200 KB ratio **59.5**; substituted 2→20 KB ratio **93.2**; self-ratio 1.00 | 25 |
| 14 | `fulgurite-shell/tests/textarea_visible.rs` | R8-F3 | **53,595** glyphs rasterised for one Left in 64 KB | 330 (6 lines × 55 × 1 region) |
| 15 | `fixtures/embedded/tests/wrap.rs` | R10-F10 | closed early by T45.12 (plan header) | — |

Item 13's timings were taken under load (load average 10 on the build
machine; the self-ratio beside them is the check that load did not
spoil the ratio).

## T45.1 — the measurer and the painter agree on the box (R10-F1)

`FontStack::extent` measures each line from where fontdue's pen ends
(`ceil(advance)` per glyph from the line's start) and where its ink ends;
`place_run` lays a run out in the rect's width plus half a pixel.
`tests/text_containment.rs`, 1,200 cases, labels at four logical x
offsets (0, 0.3, 7.7, 13.1):

| build | wrapped | worst overhang right/y | leading bearing (not bounded) |
|---|---|---|---|
| `826c7c3` (ink-origin width, x = 0 only) | 600 / 1200 | 0 / 93 px | — (clipped by the canvas edge) |
| T45.1 | **0 / 1200** | 0.45 / 0 px | 2.4 px |
| T45.1 with the ink-origin width restored | 600 / 1200 | 0.45 / 93 px | 2.4 px |
| T45.1 with the painter's slack removed | 92 / 1200 | 0.45 / 76 px | 2.4 px |

The slack case is the fractional-scale round-down: a rect whose two
edges are scaled separately, so its physical width comes out a hair
under the whole-pixel run measured for it. It needs a label off the
pixel grid; at x = 0 the product was exact for
every case and deleting the slack left the gate green.

A `TextInput` scrolled part-way handed the painter `inner + scroll`,
narrower than its run: 327 px for a 384 px run, and the word at the
right edge painted on a second line under the clip. It paints in its
run's width now (`a_part_scrolled_field_paints_its_run_on_one_line`).
`just gpu-parity` after the change: worst channel delta 1, 0 px over 8
(its baseline, `docs/results-gpu.md`).

## T45.2 — one key for every text memo (R2-F6, R2-F10)

`MeasureKey::new(cx, limits, style)` is the constructor every text memo
uses: limits, size, weight and scale as bit patterns, and the measurer's
`TextMeasure::generation`. `TextInput` and `TextArea` build their shaped
keys from it plus the text length; `TextInput`'s has no width.

| gate | before | after | bound |
|---|---|---|---|
| `measure_scale_widgets`, `TextInput` (width, caret) | 129 served, 130 fresh | 130 / 130 | equal |
| `measure_scale_widgets`, `TextArea` caret | 129 served, 130 fresh | 130 / 130 | equal |
| `measure_key`, five NaN layouts | 5 calls | **1** | 1 |
| `measurer_generation`, `set_stack` between layouts | — | 1 call, then 2 | more than 1 |
| an unchanged scale, three layouts | 1 call | 1 call | 1 |

Injections: the scale dropped from the key fires both widget legs and
`measure_scale.rs`; the limits stored by value (`Constraints`, `f32`
equality) fires the NaN gate at 5 calls; the generation dropped fires
`measurer_generation` at 1 call after the bump.

RAM: `Ui` on the target 1,168 → 1,176 B, the generation's cost
(`docs/results-embedded.md`).

**`RichText` was the exception until M94/T94.3** (R-h-text-4,
`docs/results-review-282f4ac4.md`): its word widths keyed on the font
size and scale, not `MeasureKey`, and left the generation out, so a new
measurer re-placed the words with the old face's widths ("alpha beta
gamma" at 7 then 14 px a character: `[(0,0,35),(42,0,28),(77,0,35)]`
kept against `[(0,0,70),(84,0,56),(154,0,70)]` fresh; `Markdown` the
same). Its fold and `remeasure`'s `measured_at` take the generation now
(`text_memo_keys.rs`).

### The memo key's generation — a regression, found and fixed 2026-09-27

**Found by the post-M55 regression run.** An interleaved A/B of every
common bench, `1717808` against the finished branch (8 runs a side,
under the bench lock, load 0.6–2.2), flagged memo hits and text-heavy
layout as slower. Then:

- A sweep across all 24 milestone merge points showed every flagged
  metric flat through M47 and stepping up at M45.
- Measuring each of M45's commits pinned the step to this task's
  `c9aff22`. Before it, grid's `mark_all` layout was 22.80 µs and a
  memo hit 5.19 ns; at it, 28.66 µs and 10.38 ns. No later commit moved
  either.

**Cause.** `MeasureKey::new` read `cx.text.generation()` through
`&mut dyn TextMeasure`, which is a virtual call for every text node on
every layout, in the hottest loop the framework has.

**Fix.** `LayoutCx` reads the generation once, when it is built. A
measurer's generation changes only through `&mut self` on the concrete
type (`FontMetrics::set_stack`, or a constructor), and the context holds
the measurer exclusively borrowed for the whole pass, so the cached value
is the one the call would have returned.

Measured against the unpatched tip, 8 interleaved runs a side, load 1.1–1.4:

| metric | tip, unpatched | fixed | before M45 |
|---|---|---|---|
| memo hit, `short, memo warm (hit)` (min) | 10.20 ns | **6.63 ns** | 5.19 ns |
| grid `mark_all` layout (median) | 28.66 µs | **18.73 µs** | 22.80 µs |
| grid `mark_all` whole pump (median) | 82.13 µs | **72.93 µs** | — |
| fusion `1k/fused` (min) | 12.08 µs | **10.23 µs** | 10.79 µs |
| crossover `1k/static` (min) | 11.70 µs | **10.37 µs** | 10.97 µs |

The ~1.4 ns left on a memo hit is the wider key's comparison: bit
patterns plus a generation, which is what makes the key correct.
Grid's layout now beats its pre-M45 figure. M50's glyph cache and
layout scratch had been paying off all along, hidden behind this call.

**The key still guards.** With `LayoutCx::generation` forced to 0,
`measurer_generation.rs`'s `a_new_generation_reshapes_a_warm_field`
fails. Restored, it passes. The test needs `--features truetype`: run
without it, it lists zero tests and proves nothing.

## T45.3 — a font stack with fallback (R10-F12)

`FontStack::system` attaches a list of fallback faces, each read the first
time a run needs a character no earlier face has; a run that needs several
faces is appended to fontdue's layout as one segment per face. On the
build machine (`tests/font_fallback.rs`):

| text | faces per character | glyphs | width vs tofu |
|---|---|---|---|
| `你好` | fallback 6 (DroidSansFallbackFull), both | 7416, 10005 | 48 vs 22 |
| `שלום` | fallback 0 (DejaVuSans), all four | 1344, 1331, 1324, 1332 | 55 vs 44 |

A mixed run's carets are the caller's offsets: `ab你好cd` reports
`[0, 1, 2, 5, 8, 9, 10]`, x rising across the faces.

**Latin is unchanged**: the twelve containment strings at 11, 16 and
24 px through the system stack hash `0xf688fc6aefbb610b` before and
after.

**Kill rule (§5)**, `--bin bindings`, the real-face "memo cold (miss)"
arms, eight runs a side interleaved under the bench lock (LOADED: load
average 3–7):

| build | short label, ns (median of each run) | 60-char wrapped, ns |
|---|---|---|
| before (T45.2) | 435.4–489.9 | 2,326.6–2,415.2 |
| first build: glyph `user_data` for segment offsets | 452.3–467.8 against 435.9–450.8 | 2,376.4–2,407.5 against 2,311.1–2,355.4 |
| shipped: no user data, `Faces::Many` boxed | 436.6–445.8, one run 493.5 | 2,313.3–2,373.6 |

The first build fired the rule, **+3.4% and +2.4%**, on a path Latin
never takes: fontdue's `user_data` made every glyph of every run eight
bytes wider to serve the multi-face path. The shipped build recovers
multi-face offsets from the laid-out text instead, and returns the one-
face `Faces` in 16 bytes rather than 48. Its runs sit inside the before
build's own spread on both arms.

## T45.4 — complex text says what it does (R10-F2, R10-F11)

Documentation, and two pins in `fulgurite-text/tests/paint_shaped.rs`:
the claim T15.8 made, `#[should_panic]` on "the painter drew other glyphs
than the shaper produced", and the limitation as it stands — painted
`[1390, 1375, 1371, 1366, 1365]`, the isolated letters in logical order.
The smallest possible shaped paint, injected (the test word's joined
presentation forms in visual order, unwrapped), turns both red: painted
`[5256, 5260, 5277, 5288, 5341]` equals the shaper's, and the claim then
fails on its next clause instead (ink to y 49 in a box ending at 47.25).
T45.0 item 3's assertions stay green: RTL x falls, the Arabic word joins.

## T45.5 — edit by grapheme (R10-F7)

`crate::edit::{prev_boundary, next_boundary}` in `fulgurite-widgets`,
`GraphemeCursor` over the whole buffer, behind `alloc`; both editors and
so all five text widgets step through them.

| gate | before | after | bound |
|---|---|---|---|
| `graphemes.rs`, five widgets × four clusters × {Backspace, Right+Delete} | 0 / 40 | **40 / 40** | 40 |
| with `prev_boundary` reverted | — | 20 Backspace cases wrong, 0 Right+Delete | — |
| with `next_boundary` reverted | — | 0 Backspace, 20 Right+Delete wrong | — |
| `handled_narrowing.rs`, Backspace over a flag under `Boundaries<16>` | — | same frame, one range marked | equal |

Leaf `.text` unchanged at 27,964 B; the alloc tier's host cost is in
`docs/results-embedded.md`.

## T45.6 — words, clicks and line ends (R10-F14)

`crate::edit::{next_word, prev_word, word_at, line_at}` in
`fulgurite-widgets`, over `unicode-segmentation`'s word bounds behind
`alloc` (runs of letters, digits and `_` without it); both editors move
and select through them. Built on M44/T44.1's `owns_arrows`.

| gate | before | after | bound |
|---|---|---|---|
| `text_motion.rs`, `words_clicks_and_line_ends` (12 motions) | 12 wrong | **0 wrong** | 0 |
| — with `EventCtx.clicks` ignored | — | 4 wrong (both double and both triple clicks) | — |
| — with the word branch dropped | — | 4 wrong (word-Left moves 17 → 16, word-Right 0 → 1) | — |
| — with the jump branch dropped | — | 3 wrong (Ctrl+End 18 for 23, Ctrl+Home 8 for 0) | — |
| `text_motion.rs`, `home_and_end_keep_to_a_wrapped_line` (3) | — | **0 wrong** | 0 |
| — with the visual line replaced by the `\n`-line | — | 2 wrong (Home 0 for 10, End 19 for 9) | — |
| `handled_narrowing.rs`, word-Left, double and triple click, End beside a button, `Boundaries<16>` | — | same frames, one range marked each | equal |
| — with a collapsing End answering "unchanged" | — | 0 ranges marked | ≥ 1 |
| `agent_motion.rs`: `input.key` `mods`, `input.click` `clicks` | — | caret 4, then 3; selection `0..7` | — |
| `just widget-drive TextInput TextArea`, both strategies and the oracle | 4 + 3 actions | **7 + 8 actions green**, damage 1.00× each, the shadow oracle diverged on no frame | — |

The live drive's first run was vacuous twice, and both are fixed in the
inventory: an isolate typed `Z` over a word that was already `Z`, which
"replaced a word" with the value unchanged; and Ctrl+End was pressed on
the last line, where the line's end is the text's end, so a plain End
passed. Leaf `.text` unchanged at 27,968 B (measured with and without
the change); the 0.85% against `docs/results-embedded.md`'s headline is
older than this task.

## T45.7 — a paste is one edit (R8-F4, R8-F5, R10-F5, R10-F6)

`Node::paste` takes the whole string; `Host::paste_with` asks the focused
node, marks its subtree, and pumps once. A node without one gets typing,
dispatched at once, each line ending as Enter.

| gate | before | after | bound |
|---|---|---|---|
| `paste.rs`, `"ab\ncd\r\nef"` into a `TextArea` / `TextInput`, both strategies | `"abcdef"` / count 8 for 6 kept; 6 mismatches | `"ab\ncd\nef"` (8) / `"abcdef"` (6); 0 mismatches | 0 |
| `paste.rs`, 256 KB into a `TextArea` | 4,096 pumps, 258,048 of 262,144 bytes | **1 pump**, whole | 1 |
| `paste_widgets.rs`, seven widgets (six with a paste, one without) | — | 0 wrong, frames equal under both strategies | 0 |
| `clipboard.rs`, `"a\nb\tc"` into a `TextArea` | `"abc"` | `"a\nbc"`, 4 | — |
| `handled_narrowing.rs`, a paste into a split application's field | — | same frame, one range marked | equal |
| `agent_paste.rs`, `input.paste` through a `Local` session | — | kept 5 of 7, one pump | — |
| `just widget-drive TextArea`, both strategies | not driven | 3 actions green, damage 1.00× | 4.0× |

Injections: the typing fallback mapping `'\n'` to `Event::Text` (the
widget with no paste reads `"abcd\nef"`); `TextArea::paste` dropping
newlines (`clipboard.rs` and the live drive, "kept 6 (want 7)"); the
chunk-and-pump loop restored (4,096 pumps against 1); `TextInput`
counting what was offered (9 against 6); `NumberInput`'s forward removed
(count 5 against 4); the paste left unmarked (all six hook widgets'
frames differ under `Boundaries`, and `handled_narrowing.rs` fires).

## T45.8 — key text arrives whole (R10-F8)

`translate::key_text` sorts a key press's text into none, one character
(an `Event::Text`, unchanged) or `Whole`, which `keys::deliver_key`
commits to the focused node through `Session::compose`.
`fulgurite-winit/tests/key_text.rs`, a `Local` session under its
default `Boundaries`:

| key text | before | after (width 16 → ) |
|---|---|---|
| `"^a"` | `"^"` | `"^a"`, 35 |
| `"e\u{301}"` | `"e"` | whole, 26 |
| a flag | half | whole, 30 |
| `"क्ष"` | `"क"` | whole, 39 |

`whole 4 / 4` (was 0 / 4). A single `a` is still `[Key(Char('a')),
Text('a')]`. Injection: `key_text` answering the first character for
several: `whole 0 / 4`, `"^a"` → `"^"`.

## T45.9 — shortcuts route on; `NumberInput` forwards (R10-F13, R10-F15)

`keys::clipboard_decision` takes the platform's modifier and answers
`None` — route the key on — when nothing is focused, nothing is selected
for `c`/`x`, or the clipboard is empty for `v`; `Session::has_focus`
tells the window which. `NumberInput` forwards `selection`, and filters
`compose` through its number rule.

| gate | before | after |
|---|---|---|
| `clipboard_shortcut.rs`, twelve rows | 6 wrong | **0 wrong** |
| `NumberInput`, Ctrl+A then copy | `None` | `Some("0.00")` |
| `NumberInput`, commit `"12"` / `"ab"` | refused / refused | accepted (`"0.0012"`) / refused |
| `SearchField`, Ctrl+A then copy (accept) | — | `Some("needle")` |

Injections: copy whenever the modifier is held (the nothing-focused and
no-selection rows fire, 2 wrong); the `selection` forward removed (copy
`None`); the `compose` override removed (`"12"` refused); the filter
removed (`"ab"` accepted, `"0.0012ab"`).

## T45.10 — shaping without the quadratics (R16-F7)

Two changes in `FontStack::shape_into`, measured separately: a line
cursor that advances with the glyph index instead of a search per glyph,
and caller offsets walked in step with the glyphs instead of a
`position` and an `nth` per glyph. Clusters for seven texts (empty
lines, a trailing newline, wrapped prose, substitution, a multi-face
run) are byte-identical before and after both.

`tests/textarea_scale.rs`, ratio of minima of five keystroke+layout
timings (bound 25; linear ≈ 10):

| build | plain 20 → 200 KB | substituted 2 → 20 KB |
|---|---|---|
| before | 59.5 | 93.2 |
| line cursor only | **11.1** | 94.2 |
| both | **10.1** | **10.1** |
| both, the line search restored | 53.6 | 18.2 |
| both, the per-glyph remap restored | 10.3 | 92.4 |

`--bin textarea`, keystroke plus layout with the system face, the median
of each run's median, eight runs a side interleaved under the bench lock
(LOADED, load average 6–8):

| size | before | after |
|---|---|---|
| 1 KB | 0.059 ms | 0.058 ms |
| 100 KB | 34.8 ms | **5.4 ms** |
| 1 MB | not run (minutes) | 82.2 ms |

§5's kill rule: a 100 KB keystroke is inside a 16.7 ms frame, so no
paragraph cache.

## T45.11 — a `TextArea` paints what is visible (R8-F3, part a)

One text command per visible line, from the clusters' line starts and
the scroll offset; the whole value as one run only when a measurer
reports no clusters (the stand-in). `tests/textarea_visible.rs`, one
Left and a damage-driven render:

| area | before | after | bound |
|---|---|---|---|
| 64 KB, glyphs rasterised | 53,595 | **225** | 330 (6 lines × 55 × 1 region) |
| 64 KB, allocations during the render | 107,235 (with the whole run restored) | 530 | 660 |
| five lines (accept) | 225 glyphs | 225 glyphs, 472–530 allocations | 330 / 660 |

Injection: the whole value painted as one run again — 53,595 glyphs and
107,235 allocations. `audit_is_inert.rs` read the area's scroll from its
whole-value run; it reads the first painted line now, and still fires
when `TextArea`'s probe override is removed (the Boundaries arm paints
the unwrapped paragraph at the padding edge). `RichText` and `Markdown`
already paint one run per span, a word, and are unchanged.

Part (b) — rasterising only the glyphs of a run that meet the clip —
needed no task: M50/T50.2's glyph cache closes it
(`docs/plan-text-correctness.md` §4). And the gate above counts glyphs
**placed** since T50.2, not rasterised: a warm cache rasterises nothing
for a caret move whether the area paints one run per line or one run in
all, so the rasterised count stopped being able to see this defect.
Placed, the same move is 180 glyphs against the bound of 660, and the
whole value as one run again is 107,190.

## M80/T80.1 — lines at a pitch: the paint seam (2026-10-04)

`Painter::text_spaced` (required; `text_weighted` now a provided forward
to it), `Cmd::Text.line_height` (sixteenths of the size, `0` = the face's
own spacing), and `FontStack::place_run_into` re-placing fontdue's lines
at that pitch with half-leading. Nothing sets the byte from a `Style`
until T80.2, so every default tree paints the same pixels; the gates
drive the placer, the canvas, `Recording`, the wire and the wrappers
directly. Measured on the pinned face (`DejaVuSans.ttf`) at 16 px, two
lines `"Ågjy\nÅgjy"`, whose ceiled new-line size `nls` is **19 px**
(1.19 em):

| gate | quantity | measured | bound | injection → measured |
|---|---|---|---|---|
| placement, `tests/line_height.rs` | line 2 − line 1, at 16/24/32 | 16 / 24 / 32 px | pitch ± 0.5 | re-placement skipped: **19** px at 16 (= `nls`) |
| | box height, at 16/24/32 | 35 / 48 / 64 | `2 × pitch + max(0, nls − pitch)` = 35 / 48 / 64 | re-placement skipped: 38 at 16 |
| | at 0, glyphs off fontdue's own layout | 0 of 8 | 0 | 0 treated as 16 (1.0×): **4 of 8** |
| ink at 1.0× (half-leading −1.5) | ink rows above / below the rect | 0 / 0 (35 rows inked, 35 tall) | 0 / 0 | `max(0, nls − pitch)` dropped: **1** above |
| | changed pixels outside `Recording`'s damage, text change | 0 of 611 | 0 | `max(0, nls − pitch)` dropped: **5** of 611 |
| canvas paints the byte | line 2 − line 1 ink rows at 24 / 32 | 24 / 32 | pitch ± 1 | re-placement skipped: one ink band, setup refuses |
| GPU passes the byte, `fulgurite-wgpu/tests/parity.rs` (RTX 4070) | px over 8, a pitched run at 24 | 0 (28 rows each side) | 2 (the text region's) | GPU passes 0: **366** |
| retention, `tests/retain_align.rs` | damage, only the byte changed | 9,600 px² | the rect's 9,600 | `Recording` skips the byte: **0** |
| wire, `wire.rs` | line_height after a round trip | 24 (`VERSION` 2) | 24 | decode skips the byte: **0** |
| forwarding, `tests/overlay.rs` | `Deferring` commands in / out | 6 / 6 | equal | empty body: **6 in, 5 out**; via `inner.text_weighted`: differs at command 5, `line_height` 24 → 0 |
| | `Scaled` at 2.0, `Recording`: forwarded `line_height` | 24, 24 | 24 | either forwards 0: **0** |

`Cmd` stays **60 B** (`tests/glass_cmd.rs`; `Text`'s payload 36 → 37 B).
Firmware, `just firmware-delta 845de0c firmware_interactive=1000`: **+56 B**
`.text` on `firmware`, `firmware_bind` and `firmware_cascade`, **+52 B** on
`firmware_interactive` (bound 1,000), `.rodata` +4 B each
(`docs/results-embedded.md`, the four-binary table).

The placer's rule, `pitch < nls` included, is `FontStack::place_run_into`'s
rustdoc. **The face's spacing is 19/16 here, not the ≈22/16 the plan
assumed**, so iced's 1.3 (21/16) is *above* it on this face and only 1.0×
to 1.1875× exercise the deficit (`docs/plan-text-fit.md`, "What building
found").

## M80/T80.2 — `Style.line_height`, measured and painted (2026-10-04)

`Style.line_height` (sixteenths of the font size, `0` = the face's
spacing), `Patch::line_height(ratio)` rounded to sixteenths by the
cascade, `.lss` `line-height`, `Fields::LINE_HEIGHT` (bit 17; `EACH` 17 →
18), `NodeState.line_height` stamped by `record_painted`, `MeasureKey`'s
`flow` word, and `LineCount`. `Label` measures `lines × pitch`
(`cx::measure_spaced`) and paints through `text_spaced`; `TextArea`'s row
is the pitch; `RichText` uses the field in place of its 1.45. Measured on
the pinned face at 16 px unless a row says otherwise (`nls` 19 px):

| gate | quantity | measured | bound | injection → measured |
|---|---|---|---|---|
| `Label`, `shell/tests/line_height.rs`, 3 lines at 24 | content height, scale 1 / 2 | 72 / 72 | exactly `3 × 24/16 × 16` = 72 | `Label` measures with `measure_weighted`: **57** |
| | line 3 − line 1 first ink row, scale 1 / 2 | 48 / 96 px | `2 × pitch × scale` ± 1 | `record_painted` does not stamp the byte: **38** (2 × 19) |
| | at 0, content height | 57 | `measure_weighted`'s 57 | — (accept) |
| `TextArea` at 32, caret on line 3 | caret top − content top | 64 px | `2 × pitch` = 64 ± 1 | `line_h` stays the face's: **37** |
| | line 3's ink rows / the caret's rows | 80..92 / 70..102 | inside ± 1 | (same) caret 43..62 against ink 53..65 |
| memo, `fulgurite/tests/measure_key.rs` | warm at 0, cold at 24; height | warm / cold; 32 → 48 | cold, heights differ | `flow` dropped: still warm, **32** served |
| lint, `fulgurite/tests/sheet_lint.rs` | findings: `line_height` on `#go` (Button), on `#title` (Label) | 1 (`Unread(LINE_HEIGHT)` on the button) | the button only | `Label`'s seed omits the bit: **2** |
| masks, `widgets/tests/style_reads.rs` | kinds measured reading `line_height` | `label`, `textarea`, `richtext` (33 kinds) | exactly those | `TextArea`'s seed omits the bit: "textarea: omits read [line_height]" |
| runtime applier, `shell/tests/lss_parity.rs` | `pass_accept.lss` rules, both lowerings | 6 / 6 (loud 7 / 7), equal | equal | `set` arm deleted: panics "no setter `line_height` taking F32(1.5)"; `check_lss_setters.sh` stays green (23 setters, 23 declared) |
| sizes, `fulgurite/tests/cursor.rs` | `Style`, `NodeState`, per node, per 100 nodes | 80, 84, 164 B, 16.0 KB | 80, 84 | — (K80a, unmoved) |
| live, `just widget-drive Label`, four legs | label height after the switch, scale 1 / 2 | 88 → **96** (4 × 24) / 66 → **72** (3 × 24), Noto Sans `nls` 22 | `lines × pitch` ± 0.5, grown by `lines × (pitch − before)` | `measure_weighted`: **88 → 88** on every leg |

The live drive's other checks on the same action: the label's pixels
change (`ui.regionHash`, 27,544 px at scale 1), the damage region over it
is **1.00×** its own box (30,048 px² at scale 1, 22,932 at scale 2; the
switch is the action's `subject`, since the stage re-centres the demo),
the press outside the switch changes nothing (96 → 96), the keyboard pass
reaches the switch in one Tab, and the shadow oracle compared 310 frames
with none diverging. The headless showcase test
`the_label_demos_switch_sets_a_line_height` is the same press without a
window.

Embedded `Ui` 1,192 → **1,216 B**, all of it the `flow` word through
alignment (`docs/results-embedded.md` M80/T80.2). Firmware, `just
firmware-delta 076ae16`: **+630 B** `.text` on `firmware`, **+802 B** on
`firmware_interactive` (bound 1,000), +678 / +730 on `firmware_bind` /
`firmware_cascade`; M80a's K80b total so far is 686 of 1,024 B and 854 of
1,536 B (the four-binary table there).

K80c, read here because `flow` is what the memo-warm compare pays (eight
invocations a side under `just bench-lock`, base `076ae16`): `grid`'s
`mark_all` frame 97.94 µs (89.16–98.66) → **95.17**; `retain --text`'s
build + `Incremental` 19,250.6 ns (18,759.9–19,746.8) → **18,867.5**;
`bindings`' "layout, memo warm" 7.54 ns (6.79–13.02) → **7.71**. All
three inside the parent's spread; the rule did not fire.

## M80/T80.3 — `TextOverflow::Clip` and `Ellipsis` (2026-10-04)

`Style.overflow: TextOverflow { Wrap, Clip, Ellipsis }` (`Style`'s last
spare byte, so 80 B), `Patch::overflow`, `Fields::OVERFLOW` (bit 18;
`EACH` 18 → 19), `.lss` `text-overflow` (`Takes::Overflow`,
`lower::Val::TextOverflow`, the shell's `set` arm and the macro's quote
arm), the overflow byte in `MeasureKey`'s `flow`, `edit::floor_boundary`,
and `fit::cut`, the grapheme-snapped binary search `Label` and `AppBar`
share. `Label` keeps its cut as `fit: (u32, f32)` from inside the memo's
miss and paints the prefix and `…` as two runs; it measures and cuts
against its own width less its padding (T80.2's carried defect). Without
an allocator `Label` reads every mode as `Wrap` (K80b's fallback,
`docs/results-embedded.md` M80/T80.3). Pinned face at 16 px unless a row
says otherwise:

| gate | quantity | measured | bound | injection → measured |
|---|---|---|---|---|
| corpus, `shell/tests/ellipsis_graphemes.rs`, `AppBar` and an `Ellipsis` `Label` | cuts inside the ZWJ family / flag / skin tone / accent | 0 / 0 / 0 / 0 for both (20 / 10 / 10 / 0 at `553fa5e`); near 542 / 352 / 352 / 138 (bar), 383 / 214 / 214 / 122 (label) | 0 inside, > 0 near | `floor_boundary` snaps to `char`: bar **20 / 10 / 10**, label **18 / 9 / 9**; the accent stays 0 (advance 0, T80.0) |
| | the old pins against the new code | — | — | `[0, 20, 10, 10]` asserted, `[0, 0, 0, 0]` measured: red, as the flip should be |
| `.lss`, `shell/tests/lss_parity.rs` | `pass_accept.lss` rules both ways (it gained `text-overflow: ellipsis`) | 6 / 6, loud 7 / 7, equal | equal | `set` arm deleted: panics "no setter `overflow` taking TextOverflow(Ellipsis)"; the macro maps `ellipsis` to `Clip`: "rule 1 (Kind(\"label\")) differs" with both patches printed |
| masks, `widgets/tests/style_reads.rs` (34 kinds; `AppBar` added) | kinds reading `overflow` | `label`, `appbar` | exactly those | probe texts left short: "label: declares unread [overflow]", "appbar: declares unread [overflow]" |
| | setup: the probe text under `Wrap` at 200 / 400 px | 4 / 2 lines | > 1 | — |
| fits its box, `shell/tests/text_containment.rs`, 46 widths × 5 texts | truncated cases; worst ink overhang right/top/bottom | **201** of 230; **0 px** | ≥ 30; 0 | `fit::cut` forgets the mark's width: **14 px** |
| | uncut cases byte-identical to `Wrap` | 29 of 29 | all | — (accept) |
| the carried defect, same file: `Fixed(90)`, padding 8, offered 480 | lines measured; ink overhang | 4 lines; 0 px | > 1; 0 | measured against the offer: **1 line, 54 px** |
| `Clip` damage, same file (the host's retained damage) | damage / the label's box | 1,520 / 1,520 px² = **1.00×** | 1.00× | whole text in a 10,000 px rect under a clip: **6.00×** (window-clipped) |
| S2, `agent/tests/damage_shape.rs`, two cut labels in a column | the journal's changed ids after the first cut moves (`"a first"` → `"abcdef"`) | `["first"]` | second absent | `Cmd::hash_into` folds `text.0`: `["first", "second"]` |
| memo, `fulgurite/tests/measure_key.rs`, `"one\ntwo"` | warm under `Wrap`, cold under `Ellipsis`; height | warm / cold; 32 → 16, shown `"one"` | cold, heights differ | overflow dropped from `flow`: still warm, **32** served |
| cost (K80d), `shell/tests/fit_cost.rs`, 1,568 cuts over 7 titles | runs measured per cut, worst, by title length | 8 (49–64 B), 11 (352–408 B), 6 (13 B) | `⌈log2 len⌉ + 3` = 9 / 12 / 7 | linear search: **50–65, 135–147, 14** |
| sizes, `fulgurite/tests/cursor.rs` | `Style`, `NodeState`, per node, per 100 nodes | 80, 84, 164 B, 16.0 KB | 80, 84 | — (K80a holds) |

`size_of` on the host (alloc tier): `Label<&str>` 72 → **80 B**,
`Label<String>` 80 → 88 B (the `fit` pair); `AppBar` 72 → **104 B**, its
hand-rolled `(fold, room, size, weight)` key replaced by a `FoldedText`
under `MeasureKey::new`, which adds the measurer's generation and the
overflow byte the old key never had. The embedded `Ui` is unchanged at
1,216 B because the leaf tier has no cut.

**Live**, `just widget-drive Label`, all four legs green (`Everything`,
`Boundaries`, the shadow oracle with 375 frames compared and none
diverging, and scale 2): the ellipsis switch takes the paragraph from
**88 → 22 px** (4 × 22, Noto Sans; 66 → 22 at scale 2, 3 × 22),
`getAppliedStyles` reports `overflow: Ellipsis`, the agent still publishes
all 113 characters, and `~changes.` (the last word, which the cut drops)
still resolves to the label; its pixels change (`ui.regionHash`, 27,544 px
at scale 1); the press outside changes nothing (22 → 22); a second press
wraps it back to 88. Under the injection the inventory names (`Label`
reads every mode as `Wrap`, the leaf tier's rule, on the host) the action
fails on all four legs, "height 88.0 -> 88.0" (66 → 66 at scale 2).
Damage over the label is **1.05×** (cut) and
**1.47×** (re-wrapped) of its own box at scale 1, **2.09×** at scale 2,
under the journal's bound of 4.0: the label's box changes height and the
stage re-centres the demo, so the region over it holds its old and new
rects, where T80.2's line height grew the box in place and read 1.00×.
`just widget-drive AppBar` (inventory unchanged) is green on all four
legs, the oracle comparing 411 frames with none diverging. The headless
twin is `the_label_demos_ellipsis_switch_cuts_to_one_line`.

**K80c** (eight invocations a side under `just bench-lock`, base
`3b99585`) **fired on the first build** and was answered: `bindings`'
"layout, memo warm" read **9.81 ns** against the parent's 7.13–7.92,
because `Label` now computes the room it measures against on every layout,
memo hit included, and called `resolve_self` for it. Attributed by putting
the room back at the offer (the rest of T80.3 kept): about 8.3 ns against
the base's 7.77, so the call was about 1.1 ns. With the width half of
`resolve_self` written out (`text_room` in `ops.rs`): `grid`'s `mark_all`
frame 96.29 µs (93.11–100.50) → **96.73**; `retain --text`'s build +
`Incremental` 18,712.2 ns (18,585.8–19,849.5) → **18,989.6**; "layout,
memo warm" 7.82 ns (7.33–13.49) → **7.88**. All three inside; the rule
does not fire on the committed code.

Firmware, `just firmware-delta 3b99585`: **+224 B** `.text` on
`firmware`, **+296 B** on `firmware_interactive` (bound 1,000), +248 /
+236 on `firmware_bind` / `firmware_cascade`, `.rodata` +0; K80b, `just
firmware-delta 845de0c firmware=1024 firmware_interactive=1536`: **910 of
1,024 B** and **1,150 of 1,536 B**, after the fallback (2,710 B on
`firmware` without it).


## M80/T80.4 — `Selectable<S>` and `app.copy` (2026-10-04)

`Selectable<S: TextStorage>` (`fulgurite-widgets`, `selectable.rs`,
behind `alloc`): one `FOCUSABLE` table entry that owns a `Label<S>`, lays
it out and paints it at the same index, shapes the shown text into a
cluster list keyed exactly as the label's memo is, and answers
`Node::selection` itself, so `Host::copy` (which asks the focused index)
gets the selection. Press, drag under capture, double press (`word_at`),
triple press and Ctrl+A (all), Escape and a lost focus (clear);
`Backspace` and `Delete` are not handled, so the window's Cut copies and
deletes nothing. `TextTarget` clamps the selection when a bind replaces
the text. `Label`'s paint is split `pub(crate)` into `paint_ground` and
`paint_run` so the tint goes between them. The window answers `app.copy`
(`{copied, clipboard, set, error}`). Pinned face at 16 px:

| gate | quantity | measured | bound | injection → measured |
|---|---|---|---|---|
| copy, `widgets/tests/selectable.rs`, a drag over two lines | `Host::copy()` after a press at "quick" and a drag to "jumps" on line 2 | `"quick brown fox\nLid jumps"`, 25 B | exactly the dragged substring | `Selectable`'s `selection` override removed: **`None`**, press and drag still handled |
| | setup: press / drag handled; the focused index | true / true; the Selectable's (1) | both; its own | — |
| | a double press; a triple press | `"over"`; all 52 B | one word; the text | — |
| | accept: a press on a plain `Label` beside it | not handled, `copy()` `None` | false, `None` | — |
| rows, same file, 8 identical lines | each line's (ink top − tint top) against line 1's, at `line_height` 0 and 24 | 0.00 px on every line, both (rows 19 px at 0, 24 at 24) | ≤ 1 px | rows at `TextMeasure::line_height` (18.6 px at 0): line 5 **2.00 px**; at 24, line 2 **5.00 px** |
| the bind seam, same file | `copy()` after a whole-text selection and a bind writing `"Hold"` | `"Hold"` | the new text | no clamp in `TextTarget::set_str`: **`None`** |
| idle, `widgets/tests/selectable_idle.rs` (alone in its binary) | runs measured or shaped over two forced-layout idle frames | **0** | 0 | reshape on every layout: **2** |
| | setup: both frames rewrote the node's zeroed box; the first frames shaped | 2 of 2; 2 runs | 2; > 0 | — |
| Ctrl+X, `winit/tests/clipboard_shortcut.rs` | the Cut's `Backspace`: handled; text; `copy()` | false; unchanged; `"this"` | false; unchanged; the word | `Selectable` clears its selection on `Backspace`: **handled true, `copy()` `None`** |
| | setup: the drag handled; `keys::clipboard_decision` for that state | true / true; `Cut` | `Cut` | — |
| sizes, `selectable.rs` | `Label<&str>`, `Label<String>` on the host | 80, 88 B | T80.3's 80, 88 | — |
| role, `widgets/tests/a11y_roles.rs` | rows / `Node` impls covered | 64 / 48 of 48 | all | the row deleted: "Node impls with no row in the table: [\"Selectable\"]" |
| contrast (M57's D4), showcase `every_demo_text_reads_in_both_palettes` | the demo's text over its own tint, light / dark | **8.66 / 5.58:1** at alpha 40 | 4.5 | alpha 64 (`input::selection_tint`'s): dark **3.62:1** |

**The highlight is lighter than a field's, by measurement.** The plan
reused `input::selection_tint` (the text colour at alpha 64). The demo
opens with its paragraph selected so the contrast gates see text over the
tint, and at 64 the dark palette read 3.62:1, under AA. `Selectable`'s
default is the same colour at alpha 40 (`selectable::tint_of`), which
passes both palettes. A `TextInput`'s or `TextArea`'s selected text sits
on the alpha-64 tint and is not measured by any gate, because no demo
opens with a field's text selected; that is recorded here, not changed by
this task.

**Live**, `just widget-drive Selectable`, all four legs green
(`Everything`, `Boundaries`, the shadow oracle with 322 frames compared and
none diverging, scale 2 with the full-repaint check): a drag along the
first line then `app.copy` copied **`"Drag across these words to"`**
(26 chars, 5 words; 27 at scale 2), `clipboard` equal and `error` null,
both inputs `handled`; a double click copied one word (`"across"`;
`"these"` at scale 2); the same drag above the widget, and a press just
outside, left `copied: null`. Each action changed the widget's pixels
(`ui.regionHash`, 26,576 px) and damaged **1.00×** its own box (26,576 px²;
20,922 at scale 2). The keyboard pass reached it in one Tab; Escape
cleared the selection and Ctrl+A selected all 117 characters again (the
readout). Under the inventory's injection (no `selection` override) the
drag's inputs are both `handled` and `app.copy` answers `copied: null`:
the action fails on all four legs.

Firmware, `just firmware-delta 1cd123e firmware=0 firmware_interactive=0
firmware_bind=0 firmware_cascade=0`: **+0 B** `.text` and `.rodata` on all
four binaries — `Selectable` is `alloc`-tier and the paint split compiles
to the same leaf code. With `paint_run` marked `#[inline(never)]`: +28 /
+332 / +40 / +28 B `.text` (+16 `.rodata` each), failing all four by name.

## M80/T80.5 — `caret_rect` and the IME area (2026-10-04)

`Node::caret_rect(&self, st, i)` (provided `None`) answers the caret `paint`
draws, in logical px, scroll included: `TextInput` and `TextArea` override
it, `NumberInput` forwards it (it shares its field's index), and a
read-only field answers `None`. `Host::caret_rect()` asks the focused index
and scales to physical px. `Session::caret_rect()` is required (the
compiler is the `Hot` forward's gate) and `Local`'s body runs through the
host's guard. The window passes the rect to `set_ime_cursor_area` after
each frame in which it changed (its own frames and an agent request's),
keeps it, and answers `app.imeArea` (`{area}`). Pinned face at 16 px:

| gate | quantity | measured | bound | injection → measured |
|---|---|---|---|---|
| painted caret, `shell/tests/ime_area.rs` (`TextInput` empty, mid-text, filled past its width; `TextArea` line 3; `NumberInput`; scale 1 and 2) | \|`Host::caret_rect()` centre − the caret column's centre found in the software canvas\| | worst **0.36 px** over 10 cases (0.00 on seven) | ≤ 1 physical px | `TextInput::caret_rect` leaves out its scroll: the scrolled case **356.14 / 671.28 px**; `Host` returns the logical rect: every scale-2 case off, worst **232.50 px** |
| | setup: the press focused the field; the caret column found (rows); `TextArea`'s caret line | all 10; 18–19 px of an 18.6 px line (37 of 37.2 at 2); line 3 | focused; ≥ 70% of a line; 3 | — |
| every composing node, `widgets/tests/caret_rect.rs` (the catalogue) | composed with a box / failed | **6** of 7 composed (35 focusable; the menu's boxless trigger counted, not judged) / **0** | ≥ 5 / 0 | `NumberInput` does not forward: **1** failed, `numberinput #NumberInput: composed and answered None` |
| live, `widget_drive.sh TextInput,TextArea,NumberInput,SearchField`, four legs | \|`app.imeArea` centre − the caret column in `ui.screenshot`\| after every action leaving a field focused | **96** checks (24 a leg), worst **0.50 px**; the oracle 1,842 frames compared, none diverged | ≤ 1 physical px | the window never calls `set_ime_cursor_area` (Boundaries): `app.imeArea` **null** on the first focusing action; it passes the logical rect (scale 2): **556.04 px** |
| across a swap, `just hot-window-drive` | after four swaps, `#field` focused: `app.imeArea` against the field's physical box | `[8, 84, 9, 105.8]` inside `[0, 78, 16, 111.8]` | inside | `Hot::caret_rect` returns `None`: **null**, step 8 fails |
| panic guard, `just panic-drive`, both legs | sites caught / panics logged; `app.imeArea` while each screen is up | **8 / 9** (site 8, a focused field's `caret_rect`, at `lib.rs:130`); null at every site | 8 / 9; null | `Local::caret_rect` unguarded: sites 1–7 pass, the window **dies at site 8** (exit 101, 8 panics logged of 9) |

**Two defects the gates found first.** A full `TextInput`'s end caret was
painted nowhere: the view kept the caret's left edge in the padded box and
the clip ended there, so the one-pixel caret lay wholly outside it (the
scrolled case found a 12 px glyph stem instead of a 19 px caret, and at
scale 2 a shaper's unrounded end pen, 580.14 against a 580 width, cut
0.78 px off it). The clip now runs `CARET_W` into the right padding, `place`
reserves only what that padding cannot hold, and the scroll's end is the
further of the run's width and the caret's x. And a read-only field
(a pick list's trigger) took an input method's preedit and a paste into its
shown option, against M57/B20's rule; it refuses both now. The catalogue
gate's first run named it: `textinput #chooser-trigger: composed and
answered None`.

**A read-only trigger, found by the full catalogue** (follow-up,
2026-10-04). The live check above demanded an IME area for every focused
text entry, and a pick list's read-only trigger correctly has none, so
`just ci d4859b4`'s all-widget drive failed on `PickList` while the
four-field drive was green (`docs/plan-text-fit.md`, What building found).
A read-only `TextInput` now publishes `readOnly`, and the check expects
`app.imeArea` **null** on it:

| gate | quantity | measured | bound | injection → measured |
|---|---|---|---|---|
| live, `widget_drive.sh PickList,Combobox,TextInput,TextArea,NumberInput,SearchField`, six legs | read-only: `app.imeArea` on the focused trigger; editable: \|area centre − caret column\| | read-only **18** checks (3 a leg), null at every one; editable **168** (28 a leg), worst **0.50 px**; the oracle 3,402 frames compared, none diverged | null; ≤ 1 physical px | the agent omits `readOnly`: `PickList/releasing over a row chooses it: node 174 (TextInput) is focused and app.imeArea is null` (the CI failure, by name); a read-only `TextInput` answers a `caret_rect`: `node 174 (TextInput) is read-only and focused and app.imeArea is [639.66, 418.10, 640.66, 439.90], not null` |
| `agent/tests/tree_fields.rs` | `readOnly` on a pick list's trigger / on an editable `TextInput` | `true` / absent | `true` / absent | the agent omits it: trigger `readOnly null`, the assertion fires by name |

Firmware, `just firmware-delta cf1f623` (K4's default, bound 1,000 B on
`firmware_interactive`): `.text` **+60 / +116 / +56 / +60 B** (`firmware`,
`firmware_interactive`, `firmware_bind`, `firmware_cascade`), `.rodata`
+16 / +44 / +16 / +16 — the `Node` vtable slot and its shared default on
every binary, and `TextInput`'s `caret_rect`, clip and scroll on the
interactive one. `docs/results-embedded.md` T80.5 has the table.

## M81 baselines — T81.0, at `d4859b4` (2026-10-04)

Recorded before M81 (`docs/plan-shaped-paint.md`) changes anything, so
every later M81 task compares against a number taken on the same machine
from the same tree. Two pins land with them; both compile today and hold
today's behaviour.

| what | gate or command | at `d4859b4` | bound / later use |
|---|---|---|---|
| Hebrew paint order | `fulgurite-text/tests/paint_shaped.rs` `hebrew_paints_right_to_left` (`should_panic`; moved to the shell's tests by T81.3) | `שלום` painted as glyphs `[1344, 1331, 1324, 1332]` at x **1, 24, 44, 53** (logical order, rising); every letter has a cmap glyph (setup) | x strictly falling; T81.3 drops the `should_panic` |
| — accept direction | the same assertion fed `ComplexText::shaped_glyphs`' x per glyph | x **48.14, 29.95, 21.23, 0** — falling; the harness reports "did not panic" | — |
| every `Basic` placement | `fulgurite-shell/tests/basic_placements.rs` | `BASIC_CHECKSUM` **0x866444d1064ccda8**; 6,600 glyphs (2,200 per scale at 1, 1.25, 2), 240 narrowed runs wrapped per scale, **0** glyphs at a fractional x or y | equal, with `shaping` compiled in (T81.3) and phases built (T81.8) |
| — injection | `cap_shift` floors instead of rounding | checksum 0x550bf3328192bd02; scale 1 named first (0xe46a0473ae03abd5 against 0x5ed8be5616d27ffd) | — |
| firmware, paint-only | `just firmware-size` | `.text` **29,586 B**, `.rodata` 13,276 B, `.bss` 4 B | K4: 81,920 B |
| the four firmwares | `just firmware` | `.text` / `.rodata`: `firmware` **29,586** / 13,276; `firmware_interactive` **63,188** / 21,806; `firmware_bind` **33,046** / 13,880; `firmware_cascade` **31,726** / 14,052 | T81.1 Δ 0 on all four; T81.2 ≤ 64 B each |
| face heap, pinned face (759,720 B file) | `fulgurite-shell/tests/font_heap.rs` | one parsed face **19,011,952 B**; a stack with a bold face built 19,771,672 B; peak through a regular frame 22,045,057 B; one bold run grew the heap 18,251,760 B | K81c (T81.3): a `Complex` stack ≤ `Basic` + file size + 64 KiB |

**Every `Basic` glyph sits on whole pixels** (the fractional count above):
fontdue lays glyphs out at whole pixels and `cap_shift` rounds its shift, so the
plan's first injection, flooring one glyph's `y` in `place_run_into`, was
a no-op and left the gate green. The injection that breaks the mechanism
is the rounding that makes `y` whole: `cap_shift` floors instead of
rounding, and the checksum moves at every scale
(`docs/plan-shaped-paint.md`, "What building found").

## M81/T81.1 — the dependency turned, and `GlyphKey` (2026-10-04)

`fulgurite-text` depends on the core alone; the shell is its
dev-dependency (for `tests/paint_shaped.rs`), and the shell reaches the
text crate behind its default-off `shaping` feature, forwarded by
`fulgurite-winit`, `fulgurite-wgpu`, `benches` and the frame arm.
`shaping` joins `abi_fields` and `process_features`. The core gains
`text::GlyphKey`; the shell's `GlyphId` is a newtype over it. No
behaviour changes: `BASIC_CHECKSUM` is unchanged (0x866444d1064ccda8).

| gate | quantity | measured | bound | injection → measured |
|---|---|---|---|---|
| `shell/tests/basic_placements.rs` sizes | `size_of` `GlyphKey`, `GlyphId` | **8**, **8** | 8, 8 | — (accept direction at HEAD) |
| `shell/tests/basic_placements.rs` round trip | corpus ids read back as a `GlyphKey` field for field; distinct ids / keys | **3,300** ids (1,650 regular, 1,650 bold); 1,300 / 1,300 | all fields equal; equal counts | the conversion drops `face`: `GlyphKey.face is 0, expected 1`, first id `index: 55, face: 1` (`Taj`, 10 px, 700) |
| `just release-window-shape` | `rustybuzz::`/`unicode_bidi::` symbols, default release `examples/minimal` | **0** | 0 | — (the symbol positive control is T81.3's; the pattern finds 1,082 in `paint_shaped`'s test binary) |
| — graph | `cargo tree -p fulgurite-shell -e normal`, unique packages, `truetype` → `shaping` | 16 → **27** (+11) | > 0 | `shaping` without `dep:fulgurite-text`: 16 → 16, **0**, the script fails |
| `just abi-stamp` | a `shaping` library under a loader without / both with | refused, naming `fulgurite-shell features` (`reload,truetype` against `reload,truetype,shaping`) / accepted, 20 fields | refuse / accept | `shaping` left out of `abi_fields`: the mismatched pair is **accepted** and the host panics "accepted a library that should have been refused" |
| `just fonts`' new lines | `clippy -p fulgurite-shell --features shaping --all-targets`, `cargo doc` with it | clean | clean | an unused binding under `cfg(feature = "shaping")`: the shaping clippy line fails, the `truetype` line stays clean |
| `just firmware-delta faeffe7`, all four bounded at 0 | `.text`/`.rodata` Δ | **+0 / +0** on all four | 0 | — |

Crate counts by K2's method (`cargo tree -e normal --prefix none`, `(*)`
stripped, deduplicated): the shell 8 default, 16 `truetype`, 27
`shaping`; `fulgurite-winit` **96 → 103** with `shaping` (the text
crate, rustybuzz and five unicode tables; ttf-parser is already there);
the text crate 21 (27 while the shell was a normal dependency). The
stripped showcase delta is K81e's, measured in T81.3 when the feature
has code.

## M81/T81.2 — `Shaper`, `FaceSource`, and clusters in source order (2026-10-04)

`fulgurite-text` gains `Shaper` over a `FaceSource` (bidi levels only
when a character can be right to left, runs by direction and face,
rustybuzz per run in logical order, greedy UAX #14 breaking, each line
reordered visually) and its output `ShapedRun` (`ShapedGlyph`s keyed by
the core's `GlyphKey`, `Cluster`s, `ShapedLine`s). `ComplexText` is a
single-face `FaceSource` over it: it now wraps to `max_w` and reports
clusters in source order with leading-edge `x`. The core's `Cluster`
gains `rtl`, set by every constructor. Nothing paints from the shaper
yet (T81.3). Gates in `crates/fulgurite-text/tests/shaper.rs`, pinned
face, 16 px:

| gate | quantity | measured | bound | injection → measured |
|---|---|---|---|---|
| Hebrew source order | `שלום`'s clusters (byte, leading x, rtl) | (0, **35.41**), (2, 24.07), (4, 14.98), (6, 10.62), all `rtl`; the first equals the run's width | byte rises, x strictly falls, `rtl` set | lines laid out in logical order (an RTL run's clusters not reversed): x **11.34, 20.43, 24.79, 35.41**, "Hebrew leading edges do not fall" |
| — accept, same test | `Latin` | x 0, 8.91, 18.72, 24.99, 29.44, 39.58, `rtl` clear | x strictly rises | — |
| wrap, 80..400 px step 8 | the containment corpus's twelve strings as one paragraph | 8 lines at 80 px (setup > 1); worst overshoot **−0.578 px** (at 88); 101 breaks at an opportunity, 0 inside a word | ≤ 0.5 px; every break at a UAX #14 opportunity or inside a word wider than `max_w` | the breaker ignores `max_w`: **1 line** at 80 px, overshoot **446.0 px** |
| — in-word breaks, 40 px | the same paragraph | 15 lines, worst −0.430 px; 9 at an opportunity, **5** inside `Settings` (65.6 px), `jejunj`, `POSITIVE`, `gypsy`, `Mahal` | the same; setup in-word > 0 | — |
| weight and fallback | faces per char, a source with face 0 regular, 1 bold, 2 Hebrew | `a`, `b` → 0; `ש ל ו ם` → **2**; `ab` at 700 → **1, 1** | Hebrew 2, Latin 0, bold 1 | the shaper ignores the source's face: "Hebrew 'ש' (U+05E9) was keyed face 0" |
| `size_of::<Cluster>()` | bytes | **12** | 12 | — (accept direction at HEAD) |
| firmware | `.text` Δ against `cdaf0ec`, four binaries | **−220 / −240 / −220 / −220 B** | 64 B each | `docs/results-embedded.md` M81/T81.2 |

Crate counts by K2's method after `unicode-linebreak` (one crate, no
dependencies): the text crate **22**, the shell with `shaping` **28**,
`fulgurite-winit` with `shaping` **104** (96 default, unchanged).

## M81/T81.3 — `Shaping` on the stack: both backends paint shaped (2026-10-04)

`FontStack` gains a mode, `Shaping { Basic, Complex }` (`Complex` with the
shell's `shaping` feature), set by `with_shaping`. Under `Complex`,
`place_run_into` (both backends), `measure_run` and `shape_into` lay a run
out with `fulgurite-text`'s `Shaper` over the stack's own `FaceSource`,
and put each glyph on fontdue's baseline, the `Basic` cap shift and M80's
pitch. Face bytes come back from where the stack read them (`from_files`,
`system`) or the caller's `'static` bytes (`from_static`), interned once
per process; `from_bytes` keeps none, and lays out as `Basic`. A cut
`Label` puts its `…` at the left of a right-to-left prefix (`fit::rtl`).
**K81a fired, and its response is built**: a run with nothing to shape
(`text::needs_shaping`) takes fontdue's path under `Complex` too.

### K81a — `Complex` on Latin

`cargo run --release -p benches --features shaping --bin textarea --
--shaping basic|complex 1 100`, the new "keystroke + layout + paint
[mode]" rows, eight invocations a side under `just bench-lock` (all
sixteen quiet each time), medians of eight:

| build | 1 KB basic / complex | ratio | 100 KB basic / complex | ratio | bound |
|---|---|---:|---|---:|---:|
| as first built: every `Complex` run shaped | 0.155 / 0.337 ms | **2.17×** | 5.338 / 19.376 ms | **3.63×** | 1.5× — **fired** |
| K81a's response: a run `needs_shaping` refuses takes fontdue | 0.158 / 0.153 ms | **0.97×** | 5.342 / 5.277 ms | **0.99×** | 1.5× — holds |

Attribution of the first row: on 100 KB of Latin, `Shaper::shape` took
12.7 ms with a one-face source or the stack's (the face lookup costs
nothing measurable), **rustybuzz alone 10.2 ms**, `unicode_linebreak`
0.21 ms, against fontdue's whole `Basic` measure at 3.8 ms. The shaper is
the cost, not its bookkeeping. Setup, after the response: the `complex`
rows report 0 runs through the shaper (the document is Latin) and 84 runs
painted. Injection: `needs_shaping` always answers yes; one quiet
invocation a side prints 0.158 / 0.346 ms and 5.599 / 20.077 ms, with 105
runs through the shaper — the ratio back at 2.2× and 3.6×. K3's
"keystroke + layout" row, computed first and unchanged: 0.068 / 5.213 ms
(median of 16), inside its spread. `Complex` stays opt-in; per-widget
shaping is reopened (`docs/plan-shaped-paint.md`).

### The gates

| gate | quantity | measured | bound | injection → measured |
|---|---|---|---|---|
| `shell/tests/paint_shaped.rs` Arabic pin (`Complex`) | painted ids left to right; ink against the box the stack measured | `[5256, 5260, 5277, 5288, 5341]` = the shaper's; box [10, 10, 84, 48], ink 13..83 × 16..49 | equal; inside ±1 px | `place_run_into` ignores the mode: painted `[1390, 1366, 1375, 1365, 1371]`, "the painter drew other glyphs than the shaper produced" |
| — Hebrew pin | `שלום`'s x per letter, logical order | **49.5, 31.3, 24.1, 2.9** | strictly falling | the same injection: 1, 24, 44, 53, "the painter drew Hebrew in logical order" |
| — `Basic` pin | painted ids on a `Basic` stack | `[1390, 1375, 1371, 1366, 1365]` = cmap, logical order | equal | — (the accept direction of both pins) |
| `basic_placements.rs`, `shaping` build | `BASIC_CHECKSUM` | **0x866444d1064ccda8** | equal | `Complex` branch whenever compiled: 0xa2f9db2d8e3371bd, scale 1 named first, 2,188 of 2,200 glyphs fractional |
| — on a `Complex` stack (K81a's response) | the corpus's checksum; runs through the shaper; a mixed paragraph's runs | **0x866444d1064ccda8**, **0** runs; `Taj Mahal, ` and ` quay j` identical to `Basic`, `שלום עולם` 1 run through the shaper and placed otherwise | equal; 0; identical / shaped | `needs_shaping` always yes: scale 1 0xa5087129ecf88821 against 0x5ed8be5616d27ffd |
| `glyph_placement.rs` on `Complex` | centring offset; ink rows against `Basic`'s at 16–64 px | −0.5 px; rows equal at all five sizes | ≤ 1 px; equal | cap shift dropped: rows one off at 32 px (107..130 against 108..131) and 64 px (113..160 against 114..161) |
| `text_containment.rs` on `Complex` | 18 strings (the corpus + 6 RTL, joined, mixed and a paragraph) × 10 sizes × 2 weights × scales 1, 1.25, 1.5, 2, `Host` label, measured with one stack and painted with a clone | 1,440 cases, **0** wrapped, worst overhang **1** px; mixed runs report both directions; the paragraph wraps in 80 of 80 (setup) | 0; ≤ 1 px | the `Complex` measure ignores `max_w`: **80** wrapped, worst overhang 286 px, every paragraph case named |
| — the right-to-left cut | the `…`'s ink x against the prefix's, three 120 px `Ellipsis` labels | Hebrew `…` 5..19, prefix 20.7..111.4; LTR-base mixed `…` 100..114 after 5.0..98.4; RTL-base mixed `…` 5..19, prefix 21.5..109.1; overhang 0 | leftmost / rightmost by base; 0 | `fit::rtl` answers false: both RTL `…` at x 97 and 95, "not the leftmost ink" |
| `line_height.rs`, `line_height` 12 `Label` on `Complex` | measured content height; painted line-start y | 43 (want 3 × 12 + (19 − 12)); 3, 15, 27 (scale 1) and 7, 31, 55 (scale 2) | ±1; pitch × scale ± 1 | the `Complex` branch ignores `line_height`: line starts 3, 22, 41, "line 2 painted 19 px below line 1, want 12" |
| `font_heap.rs` K81c | resident heap after one frame, kept stack + canvas | `Complex` **803,992 B** above `Basic`; a second `Complex` stack 44,112 B; `Basic` from the file = from bytes (+0) | file 759,720 + 64 KiB = 825,256; `Basic` ≤ from bytes + 64 KiB | the bytes kept under `Basic` too: `Basic` from the file 759,366 B over from bytes, the `Basic` bound fires; the older peak bound did not (22,045,185 under 23,966,104) |
| `alloc_gate.rs` `mod complex` | allocations per frame, after warm-up | combining-mark label **0** (2 shaped runs a frame, 0 bidi); plain Latin **0** (0 shaped); still RTL screen **0**; changing RTL label **960** = 80 bidi runs × 12 | 0 / 0 / 0 / bidi runs × `unicode_bidi`'s own count | a shape plan per call: the combining-mark arm prints 650 allocations in 50 frames |
| `fulgurite-wgpu/tests/parity.rs`, `just gpu` | `שלום world 123` on a `Complex` stack, px over 8 | **0** (worst 1), ink 355 both, 2 bidi runs (RTX 4070) | 2 (the text region's) | the GPU shapes with a `Basic` clone: **885** px, "the backends disagree on a shaped run" |
| `just release-window-shape` | `rustybuzz::`/`unicode_bidi::` symbols, release `minimal` | default **0**; with `fulgurite-winit/shaping` **310** | 0; > 0 | `shaping` a default shell feature: default 310, "a default release window links 310 shaper symbols" |
| `--bin grid --shaping basic\|complex` | the truetype pass's glyph cache, runs painted / through the shaper | identical under both: 28 misses, 0 resets, 909 runs painted, **0** through the shaper | — (K81b is T81.8's) | — |

### K2 and K81e

By K2's method: the shell 8 default, 16 `truetype`, **28** `shaping`;
`fulgurite-winit` 96 default, **104** with `shaping` — unchanged from
T81.2, since T81.3 adds no crate (`unicode-bidi` joins the shell as a
dev-dependency, the version the text crate already pulls). Stripped
release `examples/showcase`: 9,679,336 B → 10,428,296 B with
`fulgurite-winit/shaping`, **+748,960 B** (0.71 MiB) against K81e's
3 MB — holds.

## M81/T81.5 — caret, selection and hit test over bidi runs (2026-10-04)

`TextInput`, `TextArea` and `Selectable` place their caret, answer
`caret_rect`, hit-test a press and tint a selection through one module,
`fulgurite-widgets`' `caret`: an offset is the **last** cluster with
its byte (`caret::at`, which `TextInput::x_of` and `TextArea::cluster_at`
read), a press the nearest leading edge, a selection one rect per visually
contiguous span (`caret::spans`). `fulgurite-text`'s `Shaper` reports
a direction change as **two insertion points with one byte** — the ending
run's trailing edge, then the next leading edge — because no leading edge
is that boundary (`docs/plan-shaped-paint.md`, "What building found").
The tint colours are unchanged: `Selectable` keeps M80/T80.4's alpha 40,
the fields their 64, which is still unmeasured under text.

Gates in `crates/fulgurite-shell/tests/bidi_caret.rs` (`just fonts`):
pinned face, 16 px, a `Complex` stack from `from_static`, each on an
`Everything` and a `Boundaries<256>` host with identical output, every
input asserted handled:

| gate | quantity | measured | bound | injection → measured |
|---|---|---|---|---|
| typing `שלום 123` into an empty `TextInput` | caret x from the run's right edge, per keystroke | −12, −21, −26, −36, −41, −52, −62, −72 | strictly falling | `find(byte >= at)` in `TextInput::x_of`: −12, −21, −26, −36, −41, **−41.82, −41.64, −41.46** |
| — into an empty `TextArea` | the same | the same eight | strictly falling | `find(byte >= at)` in `TextArea::cluster_at`: the same three rising values |
| a `TextInput` over `abc שלום`, bytes 2..8 selected by keys | selected letters' ink columns covered; ink columns of unselected letters inside the tint; tint rects | **23/23**, **0**, **2** | all, 0 (±1 px), 2 | one rect from `x_of(start)` to `x_of(end)`: 7/23, **10** stray (columns 43..50, 54..55: `ם`, `ו`), 1 rect |
| — a `Selectable<String>`, the same bytes by a drag | the same | **23/23**, **0**, **2** | the same | the same one-rect injection in `tint_rows`: 7/23, **10** stray, 1 rect |
| — either, the shaper's pair removed | the same | — | — | `place_line` pushes no closing point: 23/23 but **10** stray in both (the space's span ends at the word's right end), 2 rects in the field and 1 in the `Selectable` |
| a press at the visual left end of `שלום` (line 1 of a two-line right-to-left `TextArea`) | the caret's offset | **8**, the `\n` (accept: its right end → 0) | 8; 0 | `offset_at` measures each cluster at its trailing edge: **6** |
| `caret_rect` at scale 2 against the painted caret column | \|centre − column\|, physical px: `TextInput` at byte 4 of `abc שלום` (a direction change), at the end of `שלום`, `TextArea` at line 1's end | **0.50**, 0.00, 0.00 (columns 37 px of a 37.2 px line) | ≤ 1 | `TextInput::caret_rect` with `find(byte >= at)` while paint looks up exactly: **70.31** at byte 4 (the Hebrew word's width), 0 elsewhere |
| `crates/fulgurite-text/tests/shaper.rs` mixed line | pairs (byte, trailing edge, leading edge) in `abc שלום def` | (4, **33.84**, 69.25), (12, **33.84**, 33.84) | bytes 4 and 12; both trailing edges equal, between the space's leading edge (28.76) and the word's (69.25) | no closing point pushed: **[]** |
| firmware | `.text` Δ against `3f5c7e3`, four binaries | **+860 / +844 / +860 / +860 B** | K4: 1,000 B on `firmware_interactive` | `docs/results-embedded.md` M81/T81.5 |


## M81/T81.6 — the live drive, both strategies, and the close of M81a (2026-10-04)

The showcase's `shaping` feature (T81.4) lays the whole catalogue out in
`Shaping::Complex`, and a second `TextInput` entry, `TextInput RTL`
(`#d_textinput_rtl`), is seeded `שלום world 123`: a right-to-left
paragraph whose last run is left to right, so its logical end is at the
visual left. `scripts/widget_drive.sh` gains two legs, `Everything+shaping`
and `Boundaries+shaping`, each declaring `shaping` to `launch.py`. Run as
`scripts/widget_drive.sh "TextInput,TextInput RTL"` (single-widget drives:
the full catalogue opens a window per leg on the reader's desktop), all
six legs green.

Building it found that the action could not pass: the end and `w`'s
leading edge are both at x 0, and the first in source order won (byte 9).
**The text's end now wins a tie** in `TextInput::offset_at` and
`TextArea::offset_at` (`docs/plan-shaped-paint.md`, "What building found").

| gate | quantity | measured | bound | injection → measured |
|---|---|---|---|---|
| `TEXTINPUT_RTL`, live, `Everything+shaping` and `Boundaries+shaping` | where a press 4 px inside the field's left edge, then `!`, puts the character; press handled; the box's pixels | byte **18** of 18 (`שלום world 123!`), handled true, 9,880 px changed, damage 1.00× | 18; true; changed | the tie rule dropped (live, `Boundaries+shaping`): byte **9**, `שלום !world 123`. The plan's injection, trailing edges, left it green (byte 18): the plan's "What building found" says why |
| — the four `Basic` legs (accept direction) | the same | byte **0** (`!שלום world 123`): `Basic` lays the string out in logical order left to right | 0 | — |
| — isolate, all six legs | a press 6 px above the field, then `!` | value unchanged, press handled false | unchanged | — |
| `bidi_caret.rs` (`just fonts`), headless | the offset a press at −3, 0, +1 px from the run's left lands on, `TextInput` and `TextArea`, `Everything` and `Boundaries<256>` | **18** in all 12 cases | 18 | the tie rule dropped in `TextInput::offset_at`: **9** in its 6 cases; in `TextArea::offset_at`: **9** in its 6 |
| M57's D5 parity, filtered to the two entries, both `+shaping` legs | bytes differing between the live demo (agent attached) and `--demo`; `--demo`'s stack mode against the leg's | **0** of 20,440 px each, `TextInput` and `TextInput RTL`; `--demo` **Complex**, leg **Complex** (and Basic/Basic in the four other legs) | 0; equal | `stack_of` builds `FontStack::system()` without the mode: `--demo` prints **Basic** against a `Complex` leg, parity fails by name |
| `showcase` `shaping_shot` (T81.4's gate, now on the shipped entry) | pixels differing, `Complex` against `Basic` `--demo` frames | `TextInput RTL` **868**; `TextInput` (Latin) **0** | > 0; 0 | — (T81.4's) |
| keyboard and a11y passes, all six legs | Tab reaches `#d_textinput_rtl`; typing edits it; silent leaves | 1 Tab; `…123` → `…123x`; 0 | — | — |
| firmware | `.text` Δ against `46072b7`, four binaries | **+0 / −708 / +0 / +0 B**, `.rodata` +0; the −708 is all in `TextInput::on_event` (where `offset_at` inlines), from a symbol diff | K4: 1,000 B on `firmware_interactive` | `docs/results-embedded.md` M81/T81.6 |

### M81a's kill rules, at its close

| rule | bound | measured | verdict |
|---|---|---|---|
| K81a — `Complex` on Latin | 1.5× `Basic` | 2.17× / 3.63× as first built; **0.97× / 0.99×** with the response (T81.3, above) | **fired**; response built, `Complex` opt-in |
| K81c — kept face bytes | file + 64 KiB = 825,256 B | **803,992 B** (T81.3) | holds |
| K81e — the feature's price | 3 MB stripped showcase | **+748,960 B** (T81.3) | holds |
| K2 — crates | — | shell 8 / 16 / **28**, winit 96 / **104** (T81.3) | recorded |
| K4 — firmware per task | 1,000 B on `firmware_interactive` | worst **+844 B** (T81.5); T81.6 −708 | holds |
| K3 — the frame arms, `shaping` on and `Basic` selected, against `d4859b4` | each median inside the base's eight-run spread | see below | **holds**, all seven rows |

**K3**, measured at T81.6: `d4859b4` (before M81) without the feature
against this tree with `shaping` compiled in and `Basic` selected, eight
invocations a side interleaved base/head, `R=1` for the frame arm, all
under one `just bench-lock` (quiet: load1 1.46 before, 1.20 after, bound
8):

| arm / row | base spread (median) | head median (spread) | verdict |
|---|---|---|---|
| frame `idle (floor)` | 51.8–60.3 µs (54.5) | **54.3** (54.1–61.1) | inside |
| frame `ALL rows: +paint` | 1,277.6–1,289.6 µs (1,281.3) | **1,281.3** (1,276.5–1,304.8) | inside |
| frame `layout` | 18.6–21.3 µs (18.7) | **19.6** (19.0–20.9) | inside |
| frame `+paint` | 35.7–43.6 µs (35.95) | **37.9** (36.8–42.1) | inside |
| frame `+render (damage)` | 70.7–84.2 µs (71.15) | **72.6** (70.6–80.5) | inside |
| `--bin textarea -- 100`, `keystroke + layout, 100 KB` | 5.135–5.388 ms (5.21) | **5.33** (5.269–5.594) | inside |
| `--bin cascade`, `cascade_deep (whole table)` | 15,311–16,277 ns (15,950) | **15,678** (14,868–15,713) | inside |

K81b and K81d are M81b's: K81d is measured in T81.7 below (holds), K81b
in T81.8.

## M81/T81.7 — the phase probe: thirds from fontdue's public API (2026-10-04)

`crates/fulgurite-shell/tests/subpixel_phase.rs` (`just fonts`), on the
pinned face. The derivation (test-local until T81.8 moves it into
`FontStack::rasterize`) shifts `rasterize_indexed_subpixel`'s 3× raster by
`round(2·offset_x) + k` sub-columns and sums each pixel's three. The
relative check's reference is the same outline at exactly k/3, drawn by
fontdue's 1× rasteriser at `3·px` and binned 3:1: the plan's literal
"k/3 ± 0.05" fails correct code, because an area-coverage centroid is not
linear in a sub-pixel shift (`docs/plan-shaped-paint.md`, "What building
found", T81.7).

| glyph | px | `offset_x` | 1× cx | phase 1 cx | \|abs\| | shifts ⅓, ⅔: derived / reference | coverage / 1× |
|---|---|---|---|---|---|---|---|
| `l` | 12 | 0.131 | 1.693 | 1.613 | 0.080 | +0.309/+0.309, +0.618/+0.618 | 0.9997 |
| `l` | 16 | 0.508 | 2.158 | 2.154 | 0.004 | +0.422/+0.426, +0.768/+0.768 | 1.0009 |
| `l` | 32 | 0.016 | 4.467 | 4.460 | 0.007 | +0.306/+0.310, +0.654/+0.658 | 1.0000 |
| `o` | 12 | 0.662 | 3.673 | 3.568 | 0.106 | +0.333/+0.336, +0.672/+0.673 | 1.0003 |
| `o` | 16 | 0.883 | 4.910 | 4.982 | 0.072 | +0.321/+0.316, +0.673/+0.665 | 0.9998 |
| `o` | 32 | 0.766 | 9.803 | 9.959 | 0.156 | +0.334/+0.334, +0.667/+0.667 | 1.0000 |
| `W` | 12 | 0.398 | 5.934 | 6.001 | 0.067 | +0.336/+0.335, +0.664/+0.664 | 1.0001 |
| `W` | 16 | 0.531 | 7.913 | 7.891 | 0.022 | +0.333/+0.333, +0.667/+0.667 | 1.0001 |
| `W` | 32 | 0.062 | 15.824 | 15.782 | 0.042 | +0.334/+0.334, +0.667/+0.667 | 1.0000 |
| `ע` | 12 | 0.516 | 3.461 | 3.451 | 0.010 | +0.332/+0.332, +0.663/+0.665 | 1.0003 |
| `ע` | 16 | 0.688 | 4.627 | 4.496 | 0.132 | +0.334/+0.315, +0.645/+0.642 | 0.9997 |
| `ע` | 32 | 0.375 | 9.225 | 9.309 | 0.085 | +0.334/+0.334, +0.666/+0.667 | 1.0001 |

| gate | quantity | measured | bound | injection → measured |
|---|---|---|---|---|
| K81d absolute | \|phase 1 − 1×\| centroid, worst | **0.156 px** | 1/6 + 0.05 = 0.217 | the 2/3·`offset_x` correction dropped (shift = k): **0.606**, nine glyph/size cases named (every one with `offset_x` ≥ 0.375) |
| K81d relative | \|derived shift − reference shift\|, worst | **0.018 px** (raw \|shift − k/3\| 0.101, printed, unbounded) | 0.05 | the phase ignored (shift = round(2·`offset_x`)): **0.768**, 24 checks |
| K81d coverage | \|total / 1× − 1\|, worst | **0.0009** | 0.01 | two sub-columns summed of three: **0.42** |
| setup | largest `offset_x`; the reference against the 1× bitmap | **0.883** (`o`, 16 px); **0.0013** | ≥ 0.4; ≤ 0.05 | — |
| where phases occur, `Complex` stack, 12/13/16 px | grid-like Latin: runs through the shaper, glyphs on a fractional pen; shaped runs: through, distinct thirds | **0**, **0 of 99**; **12 of 12**, **3** (34/28/22 glyphs, 72 of 84 fractional) | 0, 0; all, ≥ 2 | `needs_shaping` always true: Latin **12** through (and 87 of 99 fractional); shaped pens rounded in `shaped_ink`: **1** third |
| pin: a shaped glyph's bearing fraction counted twice | Complex − Basic ink centroid, single glyph, against `round(offset_x)` | **+1.000** in the 7 cases with `offset_x` ≥ 0.5, **0.000** in the 5 others | = `round(offset_x)` ± 0.05 (T81.8 flips to ≤ 0.217) | `shaped_ink` places at `pen + floor(xmin)`: **0.000** everywhere, 7 cases named |
| firmware | `.text` Δ against `123e138`, four binaries | **+0 / +0 / +0 / +0 B**, `.rodata` +0 | 0 each | — (a test file) |

**K81d holds**, so M81b builds as decided: thirds from fontdue's public API,
no `ab_glyph`. K81b cannot be measured on the grid's Latin cells, which
have no fractional pen; T81.8 measures it on a grid whose edited runs need
the shaper (`docs/plan-shaped-paint.md`, "What building found", T81.7).

## M81/T81.8 — phase in the key, the pens, and the close of M81b (2026-10-04)

`FontStack::rasterize` draws `GlyphKey::phase` 1 + *k* as the glyph moved
*k*/3 px, by T81.7's derivation (now shipped, and the probe calls it);
phase 0 stays fontdue's 1× bitmap. A shaped run's placements leave
`place_run_into` at `pen + floor(bounds.xmin)` and marked phaseable, and
both backends draw every glyph through one shell function, `text::pen_of`,
which rounds a phase-0 placement as before and gives a phaseable one its
column `floor(x)` and third `round(3·fract(x))`. The bearing fraction is
counted once (T81.7's pin, flipped). Gates in
`crates/fulgurite-shell/tests/subpixel_phase.rs` (`just fonts`) unless
named:

| gate | quantity | measured | bound | injection → measured |
|---|---|---|---|---|
| the probe through the shipped raster (K81d) | \|phase 1 − 1×\|; \|derived shift − reference\|; \|coverage − 1\|, worst over T81.7's twelve cases | **0.155 px**; **0.019 px**; **0.0027** (setup: max `offset_x` 0.883, reference vs 1× 0.0013) | 0.217; 0.05; 0.01 | 2/3·`offset_x` correction dropped in `FontStack::rasterize`: **0.605 px**, nine cases named (every `offset_x` ≥ 0.375) |
| one canvas, `l` at 16 px at x 10, 10⅓, 10⅔ | cache misses; centroid shift from x 10 against the reference's; phase 1 via the shipped raster against 1× | **3**; **+0.422 / +0.426**, **+0.768 / +0.768**; **0.004 px** (3 runs through the shaper) | == 3; ± 0.05; ≤ 0.217 | `GlyphId` equality ignores `phase`: misses **1**, shifts **+0.000**; correction dropped: abs **0.236** |
| the production way: `llll` + ZWJ at 13 px, whole origin | glyphs on a fractional pen; distinct phases; misses on a fresh canvas | **3 of 4**; **3** (1, 2, 3); **3** = 3 phases × 1 glyph | > 0; ≥ 2; == phases × glyphs | `GlyphId` equality ignores `phase`: misses **1** for 3 keys |
| a shaped glyph's bearing fraction drawn once (T81.7's pin, flipped) | single glyph, `Complex` ink centroid against the shipped phase-1 bitmap at 10 + `floor(xmin)` (from fontdue's metrics), and against `Basic`'s ink | **0.000 px** in all 12; **0.155 px** worst (the derivation's residual, the probe's abs column) | ≤ 0.01; ≤ 0.217 | `shaped_ink` back at `pen + xmin`: **+1.000** (`o`, 16 px), 9 cases named — `pen_of` then counts the fraction a third time, as T81.7 predicted |
| `glyph_placement.rs`, a shaped run's first column (new) | `Complex` against `Basic`'s first inked column, `1\u{200d}H` at 16–64 px | equal at all five (setup: `1`'s `offset_x` 0.758 at 16 px) | equal | the same injection: **13 / 12** at 16 px and **16 / 15** at 48 px |
| `basic_placements.rs` | `BASIC_CHECKSUM`; glyphs `pen_of` phases, `Basic` stack and `Complex` stack | **0x866444d1064ccda8**; **0 of 6,600** each | equal; 0 | `pen_of` phases a phase-0 placement: **6,600** phased, both arms fail |
| `alloc_gate.rs` `mod complex` | allocations per frame after warm-up | **0 / 0 / 0 / 960** — T81.3's values | unchanged | — |
| `scale_memo.rs`, a `Complex` session dragged to 2× (T81.4's gate, re-bounded) | `שלום עולם` at 14 px: 1× box against the 2× measure over 2; the box after the drag | **65** against **64.5** (66 before: the doubled bearing fraction widened the ink); **64.5x19.5** = the measure | part by > 0.25; within 0.01 px (was 0.5, which 0.5 px of staleness passed) | `set_scale` stops reaching the measurer: **65x20**, "kept a stale box" |
| `fulgurite-wgpu/tests/parity.rs`, `just gpu` | `שלום world 123` on a `Complex` stack, px over 8; glyphs per phase 0/1/2/3 | **0** (worst 1), ink 362 both; **[0, 5, 3, 4]**, 3 thirds (RTX 4070) | 2; ≥ 2 thirds | the wgpu site rounds instead of `pen_of`: **568** px over, GPU ink 292 |
| live: `scripts/widget_drive.sh "TextInput,TextInput RTL"`, six legs | actions; M57's D5 parity in the two `+shaping` legs | 8 of 8 each leg; **0** bytes of 20,440 per entry, `--demo` Complex = leg Complex | 0 failed; 0 | — (a phase is not separately observable live; D5 covers phased glyphs) |
| firmware | `.text` Δ against `3b3760d`, four binaries | **+0 / +0 / +0 / +0 B**, `.rodata` +0 | K4: 1,000 B on `firmware_interactive` | `docs/results-embedded.md` M81/T81.8 |

### K81b — phases on the glyph cache

`just grid --shaping complex --content shaped` (system face, 1400×900):
`--content shaped` puts `סכום ` before every sheet cell and, through the
binding's format, before the formula bar's value, so every edited run is
shaped. Twenty edits after three warm frames; the edit values change
length every edit (`edit_value`). The keys are counted by the bench
(`K81bKeys`), phased in thirds by its own arithmetic.

| arm | warm screen: keys / glyphs / phased | warm misses | 20 edits: misses / new keys | worst edit | resets | verdict |
|---|---|---:|---|---|---:|---|
| `--content shaped` | **74 / 32 / 50** (setup: keys > glyphs; 906 runs painted) | 74 | **2 / 2** (edits 2 and 4, one each) | 1 miss over 1 key | **0** | holds (≤ 3× per edit) |
| `--content latin` (accept direction) | 28 / 28 / **0** | 28 | 0 / 0 | — | 0 | 0 phased keys, as required |
| `just grid` (Basic, latin) | 28 / 28 / 0 | 28 | 0 / 0 | — | 0 | unchanged |
| injection: `pen_of` quantises to twelve phases, the counter still thirds | 74 / 32 / 50 | 128 | **20 / 2** | 5 misses over 0 keys (edits 5 and 11) | 0 | **fires**, five edits named |

The first build of this arm wrote `1000 + k`, as the truetype pass always
had, and the injection stayed green at 3 misses over 1 key: this face's
digits share one advance, so twenty four-digit values put every glyph on
the same pens (`docs/plan-shaped-paint.md`, "What building found", T81.8).

### M81b's kill rules, at its close

| rule | bound | measured | verdict |
|---|---|---|---|
| K81d — no honest phase | absolute ≤ 0.217 px, relative ± 0.05 against the reference, coverage 1% | **0.156 / 0.018 / 0.0009** (T81.7, test-local); **0.155 / 0.019 / 0.0027** through the shipped raster (T81.8) | holds; no `ab_glyph`, no deferral |
| K81b — phases thrash the glyph cache | resets 0; misses per edit ≤ 3× new (glyph, phase) keys | **0** resets; **2 misses over 2 keys** in twenty edits, worst edit 1 over 1 | holds; phases ship on |
| K4 — firmware per task | 1,000 B on `firmware_interactive` | T81.7 +0, T81.8 **+0** | holds |

## M91/T91.28 — a `TextArea` measures each line as paint lays it out (2026-10-15)

`docs/plan-review-fixes-26ff183.md` T91.28, R-shell-text-2 and
R-shell-text-4. `FontStack::shape_into`'s `Basic` clusters are at the pen
(`extent_by`'s rule) rather than at fontdue's floored ink origin, and a
`TextArea` whose measurer says the document and its lines may lay out
differently (`TextMeasure::lines_differ`: under `Complex`, a document that
needs the shaper) shapes again, alone, each painted line the measurer would
lay out by another rule — under `Complex`, the Latin lines, by fontdue. A
line the shaper takes keeps the document's clusters. No change to `Cmd`,
`Painter` or the wire (D5 as amended).

### The gates

| gate | quantity | before | after | bound |
|---|---|---|---|---|
| `ime_area.rs` `every_basic_caret_is_a_pen_inside_its_box` (7 strings × scales 1, 1.25, 2) | carets outside `0..=w`, or the first not at 0 | **10 of 21**: "Wall" at 1 end 36.45 in a 36 px box; "jjj" first −1.00 | **0 of 21** | 0 |
| `ime_area.rs` `the_caret_sits_on_the_painted_glyphs_complex` (Latin area and mixed area in one window, 480 px; mixed at 380 px, where the Latin line fits the shaper's width and not fontdue's) | caret before `dog` − `dog`'s first ink column; end caret − the row's last ink column; the end caret's line | mixed 480: **−27.73 / −25.63** px (scale 1), −25.47 / −22.27 (scale 2); mixed 380: caret on line 1, painted on two rows (+12.27, +48.53) | −2.00 / +2.00 (scale 1), −3.00 / +3.00 (scale 2), line 2 at 380 | −2s..=0 / ±2s; the line |
| — `Basic` (accept direction) | the same | −2.00 / +2.00 | unchanged | the same |
| `basic_placements.rs` | `BASIC_CHECKSUM` | 0x866444d1064ccda8 | **unchanged** | equal |

### K81a — `Complex` on Latin, and a mixed document beside it

`--bin textarea` gains `--doc mixed`: the Latin words with a Hebrew word in
each repetition, one paragraph, so about four lines in five need the shaper.
`just bench-lock` around each invocation, before (`9ecf611` plus the bench
flag) and after interleaved, eight a side, all 64 quiet; "keystroke + layout
+ paint" medians of eight, ms:

| document | size | basic before / after | complex before / after | ratio after | bound |
|---|---|---|---|---:|---|
| Latin | 1 KB | 0.166 / 0.166 | 0.167 / 0.168 | **1.01×** | 1.5× — holds |
| Latin | 100 KB | 5.965 / 5.969 | 6.058 (6.025..6.111) / 6.194 (6.137..6.452) | **1.04×** | 1.5× — holds |
| mixed | 1 KB | 0.193 / 0.192 | 0.340 / 0.363 | 1.89× (1.76× before) | not K81a's document |
| mixed | 100 KB | 353.5 / 356.9 | 24.04 / 26.92 | 0.08× | not K81a's document |

K81a is defined on the Latin document (above, "K81a — `Complex` on
Latin"), and holds. On Latin `Complex` costs **+2.2%** at 100 KB, the
`lines_differ` scan of the document; no line is shaped again. The mixed
document's 1 KB ratio was over 1.5× before this task — shaping Hebrew at all
costs that — and the task adds **+7%** (1 KB) and **+12%** (100 KB) to it, the
Latin lines laid out again by fontdue. The first build shaped *every* line
again and cost 0.495 ms and 40.44 ms (+46%, +69%); keeping a shaped line's
document clusters is what took it down.

**Found, not this task's**: the mixed document under `Basic` costs
**350 ms** a keystroke at 100 KB against 6 ms for the Latin one — the
multi-face fallback path (`Faces::Many`), since the system face has no
Hebrew. And a `TextArea` given a `Fixed` width narrower than its offer
shapes at the offer (`limits.max_w`), not at its own width, so paint wraps a
line the measure did not; `ime_area.rs` sizes the window rather than the
area for that reason. *(Fixed by M91/T91.82, R-close-4: a 200 px area in a
400 px offer kept `LATIN` on one line with its end caret at x 393; it wraps
to three lines now, end caret at 41, under both strategies --
`ime_area.rs`, `a_fixed_width_area_wraps_at_its_own_width`.)*

## M91/T91.83 — Basic's multi-face fallback, profiled (2026-10-15)

**R-close-5** (`docs/results-review-26ff183.md` §8). Release,
`benches --bin textarea --doc latin|mixed 1 100` (keystroke + layout,
`Shaping::Basic`, the system face), eight runs a side under
`scripts/bench_lock.sh`, quiet (load1 5.33 before, 3.63 after; bound 8).
Each figure is the median of eight runs' medians of 21 keystrokes:

| document | 1 KB (ms, spread) | 100 KB (ms, spread) |
|---|---:|---:|
| latin | 0.063 (0.062–0.098) | 5.880 (5.796–6.119) |
| mixed | 0.092 (0.092–0.130) | **350.111** (347.693–371.789) |
| ratio mixed / latin | 1.5× | **59.5×** (bound 3×) |

**The shape is quadratic**: latin grows 93× from 1 to 100 KB, mixed
3,800×.

**The profile names it.** `perf` is not available on the reference
machine (`perf_event_paranoid` 4), so 30 stack samples were taken under
`gdb` from a `line-tables-only` release build of the mixed 100 KB arm.
All 30 are in fontdue 0.9.4's `Layout::finalize`, called from
`Layout::append` (`layout.rs:523`), called from `FontStack::run`'s
`Faces::Many` arm (`crates/fulgurite-shell/src/text.rs`). The innermost
frames: 13 in `Vec::push` of a glyph position, 12 on `finalize`'s copy
loop (`layout.rs:547`–`554`), the rest `memcpy` and indexing. fontdue
re-emits **every glyph laid out so far** on every `append`, and the
multi-face path appends once per face segment. A 100 KB document with a
Hebrew word in each 86-byte repetition is about 2,400 segments, so a
keystroke copies on the order of 2,400 × 100,000 glyph positions.

**The kill rule** (written before the build): build only if a profile
names where the time goes **and** a fix brings mixed within 3× of latin
at 100 KB. The first half holds. For the second, a prototype in a
scratch worktree patched a copy of fontdue so `append` can defer
`finalize` and the `Many` arm finalizes once after its last segment:
mixed 100 KB **5.727 ms** against latin **5.801 ms** (1.0×, one run
each, unlocked). So a fix exists, at the ceiling the rule asks for.

**Not built: it needs a change to fontdue**, which has no API to append
without finalizing. Shipping it means a `[patch.crates-io]` fork of a
dependency that contains `unsafe` (`finalize` calls `set_len`) into a
workspace whose crates forbid it (`scripts/check_no_unsafe.sh`), or an
upstream change. Either is a dependency decision, which goes to the
owner (§1.4 of the plan). The other route, laying a paragraph out in
chunks that restart at a wrapped line's start, keeps fontdue as it is
but changes every consumer of the one `Layout` (`shape_into`, `extent`,
paint), and is a design of its own. T91.83 stays open on that decision.

## M92/T92.11 — one stack per process (2026-11-18)

`docs/plan-goal-fixes-d06e7bec.md` T92.11 (R-g-mem-1, R-g-desk-2,
R-g-text-3). Until M92 a window built two font stacks, one for its
session's measurer and one for its renderer, and a second window built
two more. T92.10 made a window's two one. This is the second window.

**The arm** is `crates/fulgurite-shell/tests/font_sharing.rs`, in `just
fonts`: two windows that show the same Latin, Arabic and bold text,
under a live-bytes counting allocator and the process's parse counter
(`text::faces_parsed`, keyed by face path and collection index). A
window there is a session and the canvas its frames are drawn into, lent
one stack, as a window slot is. Its font heap is its heap less a
control's: the same window over a stack whose faces are all parsed
already, 2,465,213 B. Counts and bytes, so no clock and no quiet machine;
the byte figures move by a few hundred with the length of the checkout's
path, which the faces' names carry.

| | faces window 1 parsed | faces window 2 parsed | window 1's font heap | window 2's font heap | of the first's |
|---|---:|---:|---:|---:|---:|
| pinned face, a stack per call (T92.10) | 2 | **2** | 38,023,624 B | 38,023,624 B | **100.0%** |
| pinned face, one per process | 2 | **0** | 38,023,976 B | 0 B | **0.0%** |
| system faces, a stack per call (T92.10) | 3 | **3** | 36,045,408 B | 36,045,408 B | **100.0%** |
| system faces, one per process | 3 | **0** | 36,045,144 B | 0 B | **0.0%** |

The pinned arm is DejaVu Sans as regular and as bold. The system arm on
the reference machine is Noto Sans regular and bold, and DejaVu Sans for
the Arabic. Window 2's whole heap is 2,465,141 B, 72 B under the
control's, so its font heap reads 0.

**The kill rule** (the second window parses any face the first parsed,
or its font heap exceeds 10% of the first's) **does not fire in
process**: 0 faces, 0.0%. The gate holds both bounds, and that the two
windows hold one `Arc`.

**A hot swap**, as the loader takes it, in the same file: a session
replaced by one that answers an equal source is lent the stack already
held. Faces parsed across the swap 0 (2 with a stack per call), live
heap 40,527,099 B before and after, growth 0.

**The hot path, on a real library.** T92.4's answer C holds
(`docs/seams-decision.md` §4): the library's session is lent the
loader's stack and builds none. `just hot-window-drive`, the hot leg,
on `fixtures/hot-window`:

| | a stack per swap (T92.10) | one per process |
|---|---:|---:|
| parses of each face in the loader, after 1 swap | 2 | **1** |
| parses of each face in the loader, after 6 swaps | not reached: the gate fails at the first | **1** |
| faces the library's own image parsed | 0 | **0** |

So the kill does not fire on the hot path either. The loader's count is
the window's `app.fonts`, and the library's is `process.fonts.parsed_here`
in `app.diagnostics`, which the session answers from inside the library.

**Resident memory, recorded and not judged.** One run each, `VmRSS`, on
the private Xephyr display, software canvas:

| | at `c5602505`, before T92.10 | T92.10, a stack per swap | one per process |
|---|---:|---:|---:|
| the hot window after its first hot build | 96,540 kB | 60,264 kB | 49,900 kB |
| the same after four more swaps | 145,964 kB | 108,872 kB | 96,376 kB |
| growth per swap, the drive's own figure | 16,475 kB | 16,203 kB | 15,492 kB |

The first row is font stacks: the window's renderer and each session
built their own, about 36 MB apiece once the bold and the Arabic
fallback are parsed (the system arm above), and now there is one. The
growth per swap barely moves, because it is the library image a swap
maps and never unmaps (`docs/step4-hot-reload.md`), not fonts.

`just windows-rss` is re-read in `docs/results-windows.md` (T89.9's
table): the software canvas's second window fell from +74.5 MB to
+29.4 MB.

## M92/T92.12 — a fallback question does not parse a face (2026-11-18)

`docs/plan-goal-fixes-d06e7bec.md` T92.12 (R-g-mem-2, R-g-text-2). A
character the primary faces lack is asked of each fallback face in list
order, and asking a face meant reading its file and running fontdue's
whole parse, kept for the life of the stack.

**The arm** is `mod coverage` in
`crates/fulgurite-shell/tests/font_heap.rs`, under that file's live-bytes
counting allocator and the process's parse counter (`text::faces_parsed`).
Two labels, laid out once with `FontStack::place_run` at 16 px:

- **pinned:** the committed face as primary and three fallback slots over
  the same file, and a label of U+4E2D, U+3042 and U+10FFFD, none of which
  it maps. Every slot is asked and none answers.
- **system:** the system's stack, and a label of U+4E2D (a CJK
  character), U+1F600 (an emoji) and U+10FFFD (private use, in no face).
  On the reference machine DejaVu Sans draws the emoji (fallback 0) and
  Droid Sans Fallback the CJK character (fallback 6); the third is
  substituted after every face has been asked.

And per installed face, **one question against that face's full parse**:
a fresh stack whose only fallback is that face, asked for U+10FFFD; the
parse is `std::fs::read` and fontdue's `Font::from_bytes`, as a slot runs
it. Heap is counted, so it does not move with load. Each time is the
least of eight runs, with the 1-minute load printed beside it.

### The baseline, where a question is a parse

| | fallback faces parsed | live heap kept | time |
|---|---:|---:|---:|
| pinned label, 3 slots | **3** | 57,035,064 B (100.00% of three parses) | 113.7 ms |
| system label, 10 installed faces | **10** (2 draw it) | 478,820,276 B | 1.83 s |

The system label's 479 MB is ten parsed faces, of which Noto Sans CJK is
313 MB and Droid Sans Fallback 108 MB. Load 2.9 to 4.0 while these were
read; a question's time is a parse's time here, so the ratio does not
depend on it.

| face | file | full parse, heap | full parse, time | one question, peak heap | of the parse | one question, time | of the parse |
|---|---:|---:|---:|---:|---:|---:|---:|
| DejaVuSans.ttf | 759,720 B | 19,011,480 B | 37.6 ms | 19,803,616 B | 104.17% | 38.1 ms | 101.45% |
| NotoSansHebrew-Regular.ttf | 26,892 B | 227,480 B | 0.37 ms | 258,280 B | 113.54% | 0.40 ms | 107.62% |
| NotoSansArabic-Regular.ttf | 244,072 B | 9,136,560 B | 8.8 ms | 9,403,192 B | 102.92% | 9.1 ms | 103.53% |
| NotoSansDevanagari-Regular.ttf | 229,336 B | 3,719,552 B | 3.9 ms | 3,963,256 B | 106.55% | 4.0 ms | 102.26% |
| NotoSansThai-Regular.ttf | 37,744 B | 342,928 B | 0.40 ms | 383,616 B | 111.86% | 0.45 ms | 113.08% |
| DroidSansFallbackFull.ttf | 4,033,420 B | 108,296,992 B | 157.1 ms | 112,532,016 B | 103.91% | 155.8 ms | 99.17% |
| NotoSansCJK-Regular.ttc | 19,484,784 B | 313,261,784 B | 1,374.6 ms | 333,143,912 B | 106.35% | 1,403.8 ms | 102.12% |
| NotoSansSymbols-Regular.ttf | 258,148 B | 5,692,224 B | 7.0 ms | 5,961,352 B | 104.73% | 6.9 ms | 98.78% |
| NotoSansSymbols2-Regular.ttf | 656,852 B | 11,772,352 B | 20.2 ms | 12,450,616 B | 105.76% | 20.3 ms | 100.50% |
| NotoSansMath-Regular.ttf | 590,896 B | 7,355,880 B | 15.1 ms | 7,961,144 B | 108.23% | 15.8 ms | 104.33% |

A question's peak is over 100% of the parse because the file's bytes are
live beside the parsed face until the parse returns.

**The kill rule**, written before the fix: a coverage read's heap or its
time over 10% of that face's full parse, per face, or a need for
`unsafe`. The gate's heap bounds, set from this baseline: one question
keeps at most 1% of that face's full parse, where it kept 100%; and the
system label's questions keep at most 1 MiB between them above the faces
that draw it, where they kept 351 MB (478.8 MB less DejaVu Sans's and
Droid Sans Fallback's parses).

### The fix: a question reads the face's character map

`FontStack` asks a fallback face through `Coverage` (`text.rs`): for a
face file, the table directory and the `cmap` table are read and no other
byte of the file, and the table is kept; for a face held as bytes the
table is found in them. ttf-parser, which fontdue parses with, answers
from the table in place. The face that says yes is then read and parsed,
and asked again parsed. Now named directly by the shell's `truetype`
feature, ttf-parser adds no package: it is the crate, version and
features fontdue builds. No `unsafe`.

| | fallback faces parsed | live heap kept | time |
|---|---:|---:|---:|
| pinned label, 3 slots, before | 3 | 57,035,064 B | 113.7 ms |
| pinned label, 3 slots | **0** | **21,168 B** (0.04% of three parses) | **58 µs** |
| system label, 10 installed faces, before | 10 | 478,820,276 B | 1.83 s |
| system label, 10 installed faces | **2**, the two that draw it | **127,632,155 B** | **231 ms** |

The system label's 127.6 MB is DejaVu Sans's and Droid Sans Fallback's
parses, 127,308,472 B between them, which the label draws from. The eight
faces that were only asked keep 323,683 B, their character maps, where
they kept 351 MB.

| face | full parse, heap | full parse, time | one question, kept | peak heap | of the parse | time | of the parse |
|---|---:|---:|---:|---:|---:|---:|---:|
| DejaVuSans.ttf | 19,011,480 B | 37.2 ms | 7,056 B | 7,456 B | 0.04% | 11.2 µs | 0.03% |
| NotoSansHebrew-Regular.ttf | 227,480 B | 0.37 ms | 454 B | 854 B | **0.38%** | 6.2 µs | **1.68%** |
| NotoSansArabic-Regular.ttf | 9,136,560 B | 8.5 ms | 2,530 B | 2,930 B | 0.03% | 7.0 µs | 0.08% |
| NotoSansDevanagari-Regular.ttf | 3,719,552 B | 3.6 ms | 282 B | 682 B | 0.02% | 5.4 µs | 0.15% |
| NotoSansThai-Regular.ttf | 342,928 B | 0.38 ms | 330 B | 730 B | 0.21% | 5.9 µs | 1.54% |
| DroidSansFallbackFull.ttf | 108,296,992 B | 148.4 ms | 2,886 B | 3,286 B | 0.00% | 8.4 µs | 0.01% |
| NotoSansCJK-Regular.ttc | 313,261,784 B | 1,333.4 ms | 257,193 B | 257,593 B | 0.08% | 30.9 µs | 0.00% |
| NotoSansSymbols-Regular.ttf | 5,692,224 B | 6.7 ms | 10,710 B | 11,110 B | 0.20% | 14.4 µs | 0.22% |
| NotoSansSymbols2-Regular.ttf | 11,772,352 B | 19.9 ms | 17,330 B | 17,730 B | 0.15% | 11.0 µs | 0.06% |
| NotoSansMath-Regular.ttf | 7,355,880 B | 16.2 ms | 24,388 B | 24,788 B | 0.34% | 11.7 µs | 0.07% |

What a question keeps is the face's `cmap` table to the byte, and its peak
is 400 B more, the table directory. Each time is the least of eight; the
1-minute load was 0.97 to 1.20 while they were read, and a run at load 2.4
gave the same worst figures (0.38%, 1.59%).

**The kill rule does not fire.** The worst face is the smallest, Noto Sans
Hebrew: a question peaks at 0.38% of its parse's heap and takes 1.68% of
its time, against 10%; and no `unsafe` was needed.

**The same answer as the parse.** Which face draws a character is "the
first in the list that has it", so a map that answered differently from
fontdue's parsed face would move a character to another face. fontdue
maps a character when any subtable of the map, of any encoding, lists it
with a glyph other than 0. `crates/fulgurite-shell/tests/font_coverage.rs`
asks the map and the parsed face about all 1,112,064 characters: the
committed face as a file and as bytes, and on the reference machine nine
system faces and Noto Sans CJK at collection indices 0 and 2, 0
disagreements each. Two rules were needed and the test found both. With a
plain "the subtable gives a glyph" it disagreed on 29 characters of DejaVu
Sans, which a subtable maps to glyph 0; and on U+FFFF in every face, since
a format 4 subtable's closing segment can be looked up but is not listed.

**The gates**, both in `just fonts` (which `just dev-shape` runs), with
their system arms in `scripts/fonts_masked.sh`'s system list:

- `font_heap`'s `mod coverage`: the pinned label parses 0 fallback faces;
  the system label parses exactly the faces that draw it and its questions
  keep at most 1 MiB; one question keeps at most 1% of that face's parse,
  and peaks at most 10% of it (the kill rule's figure, per face). Its time
  is printed beside the parse's and not judged since M95/T95.14
  (R-i-gates-3): both were wall-clock spans timed one after the other, so
  20 ms of scheduler delay inside a question failed both tests with
  nothing parsed. Injection: `Slot::covers` answers from the parsed face. "parsed 3
  fallback faces" and "the label parsed 10 faces, 2 draw it" fire.
- `font_coverage`: the comparison above, and that a stack asks each
  fallback's map once and parses none it does not draw from.

The Latin path is untouched: `FontStack::prepare` returns before any
fallback is asked when a primary face has the run.

## M92/T92.13 — face bytes held once (2026-11-18)

`docs/plan-goal-fixes-d06e7bec.md` T92.13 (R-g-text-8, R-g-close-18).
fontdue keeps no bytes once it has parsed a face. The shaper borrows a
face's bytes for the process (`shaping`), and outlines are read from them
(`vector-text`), so under those features somebody holds them. The
question is how many times.

**The arm** is `mod held` in `crates/fulgurite-shell/tests/font_heap.rs`.
Each row builds a stack over the committed face (759,720 B) from one
origin, draws one frame of Latin and Hebrew, and counts the live heap
above the application's own buffer, the parsed faces and the frame. What
is left is face bytes the framework holds, given here in file sizes. The
frame's share is a control: the same frame over a stack built from
borrowed bytes, whose own copies the tests above it already hold. A file
row reads a copy of the face under a path of its own, since `shaping`
interns by path. Counted heap, so no clock and no quiet machine.

### The baseline

Regular face only, after one frame (shaped, under `shaping`):

| origin | needed | `truetype` | `shaping` | `vector-text` | `shaping,vector-text` |
|---|---:|---:|---:|---:|---:|
| a file | 1 where a feature keeps bytes | 0.00 | 1.06 | 1.00 | **2.06** |
| a file, a second stack over it | 0 | 0.00 | 0.06 | **1.00** | **1.06** |
| a buffer the application shares | 0 | 0.00 | **1.06** | **1.00** | **2.06** |
| the application's static bytes | 0 | 0.00 | 0.06 | **1.00** | **1.06** |

The 0.06 is the shaper's own parse and plans, 44 KB, which K81c's 64 KiB
allows. A stack with a bold face, `Basic`, before its first bold run:

| origin | needed | `truetype` and `shaping` | `vector-text`, with or without `shaping` |
|---|---:|---:|---:|
| two files, bold unparsed | 1; 2 under `vector-text` | 1.00 | 2.00 |
| two files, after a bold run | 0; 2 under `vector-text` | 0.00 | 2.00 |
| a shared buffer, bold unparsed | 0 | **1.00** | **2.00** |
| static bytes, bold unparsed | 0 | **1.00** | **2.00** |

So the plan's "what is true" holds for files and not for bytes: in the
default build a stack over a buffer the application already holds, shared
or static, copies its bold face and keeps the copy until the first bold
run.

**R-g-close-18**, shown: four sources stated over one static face
(`FaceRef::bytes`) hold 3,039,264 B, 4.00 file sizes, one copy each.

**The kill rule** (closes as `measured` if the live duplicate under
`shaping,vector-text` is under one file size per face) does not fire: the
duplicate there is 1.06 file sizes for a file and 2.06 for a shared
buffer.

### The fix: one buffer per face

Everything that wants a face's bytes after the parse holds the same
buffer (`Bytes` in the shell's `text.rs`): the bold face waiting for its
first run, `vector-text`'s outlines, and the shaper.

- **Static bytes** are held as the reference they are.
- **A buffer the application shares** (`FaceRef::Bytes`) is held by its
  `Arc`.
- **A face file** is read once into one buffer per process, found again
  by its path and held weakly, so the default build still frees it when
  the parse returns.
- **The shaper**, which borrows a face's bytes for the process, leaks one
  reference to that buffer and no bytes. It read the file a second time,
  or copied a shared buffer, and leaked that.

No mmap and no `unsafe`. The same rows, after:

| origin | needed | `truetype` | `shaping` | `vector-text` | `shaping,vector-text` |
|---|---:|---:|---:|---:|---:|
| a file | 1 where a feature keeps bytes | 0.00 | 1.06 | 1.00 | **1.06** |
| a file, a second stack over it | 0 | 0.00 | 0.06 | **0.00** | **0.06** |
| a buffer the application shares | 0 | 0.00 | **0.06** | **0.00** | **0.06** |
| the application's static bytes | 0 | 0.00 | 0.06 | **0.00** | **0.06** |

| origin, with a bold face | needed | `truetype` and `shaping` | `vector-text`, with or without `shaping` |
|---|---:|---:|---:|
| two files, bold unparsed | 1; 2 under `vector-text` | 1.00 | 2.00 |
| two files, after a bold run | 0; 2 under `vector-text` | 0.00 | 2.00 |
| a shared buffer, bold unparsed | 0 | **0.00** | **0.00** |
| static bytes, bold unparsed | 0 | **0.00** | **0.00** |

Every row is at what it needs. Under `shaping,vector-text` a face file
costs 803,364 B above its parse where it cost 1,563,700 B; a shared buffer
44,056 B where it cost 1,563,616 B. While a file's bytes are resident a
second stack over it reads the file 0 times (`text::face_files_read`); in
the default build, where nothing keeps them, it reads it once to parse.

**K81c with `vector-text`.** Its test's setup asserted that a `Complex`
stack keeps bytes a `Basic` one does not. Under both features that was the
duplicate: 803,630 B above `Basic`. It is 43,910 B now, and under
`vector-text` the test holds `Complex` to `Basic` + 64 KiB. Nothing ran
`font_heap` with both features before; `just fonts` does now.

**R-g-close-18.** A face compiled into the program is named with
`FaceRef::from_static`, which finds its one copy again by the static's
address: four sources hold 760,184 B, 1.00 file sizes, where they held
4.00, and 160 B is left after the last is dropped. `FaceRef::bytes` takes
the `Arc` itself now. It took anything that converts into one, and a slice
converts by copying, which is how the copy per source was made without a
word. The copy is not zero, because a face reference is owned
(`docs/seams-decision.md` §4): a source stated in a hot library must not
point into the library's image. `FontStack::from_static`, with no source
in between, copies nothing in any build.

**Injections**, each restored to green:

- `Given::held` copies what it is given: "a shared buffer, bold unparsed
  holds 759724 B of face bytes, over 0 file sizes", and under both
  features "a file holds 1563796 B of face bytes, over 1 file sizes".
- the shaper's borrow leaks a copy: "under `vector-text` a Complex stack
  kept 803646 B above Basic", K81c's own "a second Complex stack over the
  same file kept 803614 B above Basic", and "a second stack over a file
  read it 2 times, with its bytes resident".
- `FaceRef::from_static` does not look its copy up: "four sources over
  one static face hold 3039392 B".

**The gate** is `mod held` and K81c's test in `font_heap`, in `just
fonts`: under `truetype`, `truetype,shaping`, `vector-text` and, new,
`truetype,shaping,vector-text`. The pinned leg of
`scripts/fonts_masked.sh` runs it with the fonts hidden.

**Not measured:** the review's "re-read on each hot swap". Since T92.10 a
hot session is lent the loader's stack, so the shaper's table is the
loader's and a swap reads nothing; that follows from T92.11's hot gate
(the library's image parses 0 faces) and was not read separately here.

## M92/T92.14 — how often text is re-shaped: the arm (2026-11-18)

`docs/plan-goal-fixes-d06e7bec.md` T92.14, for R-g-raster-5. The software
canvas places every run that meets a raster's clip on every raster call:
once per damage region, and again on the next frame though the run did
not change. Only glyph coverage is kept across frames. T92.14 builds the
arm and closes nothing.

**The arm** has two halves.

- **The count** is a test in the shell's `tests/banded.rs`
  (`an_unchanged_run_is_not_laid_out_again` since T92.15, which changed
  what it bounds), on the committed face: one list, four regions,
  rastered twice over. It reads the shell's counters, so
  load cannot move it. It runs in the workspace's nextest run and in
  `just threads`.
- **The times and the ceiling** are `cargo run --release -p benches
  --bin reshape`: a 1280x800 list of 117 runs (108 one-line labels and
  nine paragraphs that wrap), rastered whole, as one region and as four.
  Each row asserts that the runs the counters saw placed are the runs
  its own cull finds, and that the region drew glyphs.

**The ceiling**, by M26 Phase D's method (measure the work with the
suspect part alone): the same runs placed alone, at the same widths,
into a warm scratch. It is the most a raster that placed nothing could
save. A placement that crossed from layout would still be read, clipped,
looked up in the coverage cache and blended.

### The baseline

Eight invocations under `just bench-lock`, all quiet (load 0.94), system
face, medians of each row's medians with the eight-run range:

| row | runs placed per raster / meeting it | raster, us | placing alone (the ceiling), us | share |
|---|---:|---:|---:|---:|
| full frame | 117 / 117 = **1.00** | 768.9 (730.2..775.6) | 169.3 (164.0..174.2) | 22% |
| one region, 400x220 | 22 / 22 = **1.00** | 81.9 (77.3..82.8) | 25.3 (25.2..26.6) | 31% |
| four regions | 5 / 5 a region = **1.00** | 121.9 (120.9..127.6) | 34.9 (33.2..35.2) | 29% |

The count on the committed face (`banded.rs`): 6, 4, 7 and 10 runs meet
the four regions and 6, 4, 7 and 10 are placed, on the first pass and on
the second, where nothing changed.

**The ceiling is outside the arm's own spread** on every row: 169.3 us
against a spread of 45.4, 25.3 against 5.5, 34.9 against 6.7. So the
finding does not close as `measured`, and the third stop of T92.15's kill
rule does not fire. A run costs 1.1 to 1.8 us to place, which is the
review's "roughly 2 us per visible run" less the rasterising its own
verifier said that figure included.

**Bytes kept.** The canvas holds a frame's placements only until the
next raster: 24 B a placed glyph and 12 B a visible run. On the full
frame that is 92,484 B for 3,795 glyphs, **24,370 B per 1,000 visible
glyphs**.

**T92.15's byte bound, set from this row before its prototype is built:
48,740 B kept per 1,000 visible glyphs**, on this arm's full-frame row.
That is twice the baseline: what the renderer already holds for a frame,
and as much again for whatever carries placements across frames. A
design that needs more than a second copy is keeping more than the
placements.

**Injection** (shape twice: `TextState::prepare` calls the placer a
second time for each run), restored to green afterwards:

- `banded.rs`: "first frame [20.0, 20.0, 260.0, 120.0]: 12 runs placed
  where 6 meet the region (bound 1.00 per run)".
- `--bin reshape`: its setup assertion fires, "the counters saw 93834
  runs placed over 401 iterations, and the bench's own cull finds 117
  runs meeting the regions (46917 wanted)". With that assertion doubled
  for the reading, one invocation: full frame 951.6 us (+218), one
  region 104.9 us (+23), four regions 162.5 us (+41). Each raster row
  moves by about its ceiling, and the ceiling rows do not move.

## M92/T92.15 — placements are kept (2026-11-18)

`docs/plan-goal-fixes-d06e7bec.md` T92.15, R-g-raster-5. The plan asked
for the placements layout computed to be handed to paint. **Layout
computes none that paint can use**, which is recorded first; what was
built is the other fix the finding names, and the three stops of the
kill rule are read against it.

**What is true of layout.** A measure lays a run out and keeps its box
only. It does so at the width the parent offered, where paint lays out
in the box the run was given (plus half a pixel, T45.1). The measurer is
not told the line pitch; the core applies it to the box afterwards. And
a `TextArea` measures its document, where paint asks for one visible
line at a time. So no placement exists at layout that is the one paint
asks for, and carrying one across would mean laying every measured run
out a second time, at paint's width, whether or not it is ever drawn.

**What was built.** The canvas keeps each run's placements across
rasters (`RunStore` in the shell's `text.rs`). A run's placements depend
on its text, size, weight, pitch and width, and not on where its rect
is, so a run is found again by those: by a second damage region, and by
the next frame. A hit compares the whole key, text included. The first
raster that meets a run lays it out, as before.

### The gate, and the three stops

`an_unchanged_run_is_not_laid_out_again` in the shell's
`tests/banded.rs`, on the committed face (the count half of T92.14's
arm, in the workspace's nextest run and in `just threads`):

| pass | runs laid out, four regions | bound |
|---|---|---:|
| first frame | 6, 4, 7, 10 for 6, 4, 7, 10 meeting | 1.00 a run |
| next frame, nothing changed | 0, 0, 0, 0 | **0** |
| one label edited | 1 | 1 |
| the same text at its kept width / narrower / larger / bolder | 0 / 1 / 1 / 1 | 0 / 1 / 1 / 1 |
| pixels against a canvas that kept nothing | 0 bytes differ | 0 |

`benches --bin reshape`, eight invocations a side under `just
bench-lock`, medians with the eight-run range, us. The parent is T92.14's
baseline above:

| row | parent | kept | saved | the ceiling |
|---|---:|---:|---:|---:|
| full frame | 768.9 (730.2..775.6) | 596.5 (565.6..600.9) | 172.4 | 169.3 |
| one region | 81.9 (77.3..82.8) | 55.1 (52.6..57.1) | 26.8 | 25.3 |
| four regions | 121.9 (120.9..127.6) | 91.4 (86.7..92.5) | 30.5 | 34.9 |

**The kept rows were taken on a loaded machine** (load 2.9, after an
18-minute wait for another agent's builds), so they are upper readings.
One invocation taken quiet (load 0.6) read 557.8, 54.5 and 86.6 us.

The kill rule's three stops:

| stop | quantity | bound | verdict |
|---|---|---|---|
| K81a's rows leave the parent's spread | medians, kept against parent, ms: basic 1 KB 0.165 in 0.165..0.187; basic 100 KB 5.608 in 5.461..5.874; complex 1 KB 0.163 under 0.167..0.176; complex 100 KB 5.930 in 5.641..6.118 | the parent's eight-run range, one-sided | holds |
| bytes kept per 1,000 visible glyphs | **26,726 B** on the full-frame row; at most half as much again while text changes | 48,740 B | holds |
| T92.14's ceiling inside its own spread | 169.3 / 25.3 / 34.9 us against spreads of 45.4 / 5.5 / 6.7 | outside | holds |

The K81a rows are eight interleaved invocations a side under `just
bench-lock`, at load 2.7. A set taken quiet (load 0.5 to 0.7) on the
prototype before its buffers were sized on first use read the same way:
0.164 in 0.164..0.175, 5.675 in 5.428..5.922, 0.163 under 0.167..0.176,
5.795 in 5.632..6.017.

**No stop fired, so it ships.** A keystroke's raster lays out the one
line that changed: the K81a rows report 21 runs laid out for paint over 21
keystrokes where the parent laid out 84.

### The bound on what is kept

The store empties itself between rasters, never during one, when it
holds more than half as much again as the fullest raster has read (and
more than a floor of 1,024 placements). `kept_placements_are_bounded_by_what_a_raster_reads`:
2,000 frames of one changing label over a 99,185 B frame peak at
148,055 B (bound 152,873 B) through 36 resets. A reset costs the next
raster a layout of what it shows, which is what every raster cost
before.

**The allocation gate** (`tests/alloc_gate.rs`) had been reading its
zeros over frames that cycled thirty values. Those are all kept now, so
its arms warm through two resets and then count frames whose text no
frame has shown: a run laid out and kept allocates nothing once the
store's buffers have reached the size they stop at.

**Injections**, each restored to green:

- a kept run is never found: "next frame, nothing changed [20.0, 20.0,
  260.0, 120.0]: 6 runs laid out where 6 meet the region (bound 0)", and
  the bound test's "the kept placements reached 198370 B over a 99185 B
  frame (bound 152873)";
- the width is not in the key: "key, a narrower box: 0 runs laid out
  (bound 1)";
- the text is not in the key: "first frame [20.0, 20.0, 260.0, 120.0]:
  1 runs laid out where 6 meet the region (bound 6)";
- the store never empties: "2000 changing frames never emptied the
  store", holding 1,908,280 B.

**Not done.** The GPU renderer lays every run out on every frame still;
its draw list is rebuilt whole each frame, so the canvas's store does
not fit it as it is. And the store is the canvas's own: two canvases
over one stack each keep their runs.

## M92/T92.16 — a text seam on the paint side (2026-11-18)

`docs/plan-goal-fixes-d06e7bec.md` T92.16 (R-g-trait-3, R-g-text-4,
R-g-close-17); the design is `docs/seams-decision.md` §5, which records
what building changed. Measuring was a trait and painting was not: both
renderers held the shell's fontdue stack, and `Backend` named it.

**What is built.** The core's `text::TextPaint`: place a run, give one
glyph's coverage, and a generation. The software canvas and the GPU
renderer draw through it. The shell's fonts object hands out both sides
(`Fonts::measurer`, `Fonts::painter`), and `Backend::set_font`,
`BackendTarget::font`, `Offscreen::new`, `fonts::lend` and the window's
slot take that object. The shell's `truetype` is split: `session` holds
the session, the backend and the fonts object, and `truetype` adds
fontdue.

### The kill rule: K81a's rows and the frame arm, one-sided

Eight interleaved invocations a side under `just bench-lock`, parent
`e143b026` against the seam. **Three shapes were measured, and the first
two fired the frame arm's `+render (damage)` row.** The third is what
ships. Its rows, medians with the eight-run range:

| row | parent | the seam, third shape | verdict |
|---|---:|---:|---|
| K81a basic, 1 KB, ms | 0.175 (0.168..0.281) | 0.170 (0.168..0.300) | inside |
| K81a basic, 100 KB, ms | 5.823 (5.669..7.047) | 5.948 (5.660..7.450) | inside |
| K81a complex, 1 KB, ms | 0.171 (0.170..0.176) | 0.172 (0.170..0.290) | inside |
| K81a complex, 100 KB, ms | 6.043 (5.797..6.648) | 6.105 (5.964..6.419) | inside |
| frame `idle (floor)`, us | 52.2 (51.8..57.2) | 52.3 (52.1..57.3) | inside |
| frame `ALL rows: +paint`, us | 1246.7 (1236.7..1276.7) | 1240.0 (1235.3..1273.6) | inside |
| frame `+render (damage)`, us | 71.2 (69.6..72.3) | 71.85 (71.4..72.7) | inside |

**These rows were taken on a loaded machine** (load 15.9 falling to 9.5,
every invocation marked LOADED by the lock): other agents' builds kept
the load up for more than twenty minutes, so the reading was taken
anyway. The `+render (damage)` row sits near the top of its parent's
range, and a quiet re-run is owed before this is quoted as a margin.
T92.14's arm beside them, same invocations: full frame 597.6 against
606.4 us, one region 55.3 against 56.4, four regions 92.7 against 94.1,
each inside its parent's range.

**Read again 2026-11-21 by M92/T92.100 (R-g-close-29), and the kill
still does not fire.** The seam as it landed is `ad9e66e7`, whose
parent after the rebase is `643d2336`, not `e143b026`; the re-read is
that pair, eight interleaved invocations a side of the arm's binary
(min / median / max, µs). The machine was not under 1.0 in 30 minutes
of waiting: the load was 3.4 falling to 2.6, so these are **LOADED** by
this plan's rule, though below the bench lock's own bound of 8.

| row | parent `643d2336` | the seam `ad9e66e7` | verdict |
|---|---:|---:|---|
| `idle (floor)` | 49.40 / 51.95 / 57.50 | 51.90 / 52.80 / 57.70 | inside |
| `ALL rows: +paint` | 1179.8 / 1239.9 / 1244.8 | 1232.3 / 1234.6 / 1240.7 | inside |
| `+render (damage)` | 67.50 / 71.00 / 74.90 | 67.80 / 69.85 / 72.00 | inside |

The row that decided the task reads below its parent's median, not near
the top of its range, so T92.16's Fallback does not apply.

**The two shapes that fired**, and what each cost:

| shape | `+render (damage)`, us | parent's range | the cause |
|---|---:|---|---|
| as first built (quiet, load 1.0 to 1.3) | 72.25 | 67.4..72.0 | `pen_of`, moved to the core, was a call from another crate per glyph, twice a frame; T92.14's full-frame row read 611.9 against 578.0 |
| `pen_of` inlined; the cache's and the canvas's miss paths out of line (load 16 to 19) | 72.45 | 68.4..71.5 | under the arm's fat LTO the raster's own loops were inlined larger: a raster that only found kept runs read 16.7 us against 15.1, on the same 3,002 commands |
| the kept-run lookup's miss out of line, and the canvas's `draw_run` never inlined | 71.85 | 69.6..72.3 | the same raster reads 15.5 against 15.2 |

Neither cost was the trait's. Placing a run through the painter and
placing it directly both read about 700 ns (a probe, not kept). The
comparison workspace builds as one LTO unit, so what the inliner does
with the raster's loops decides that row, and the arm the kill names is
what found it.

**The kill did not fire on the third shape.** The cost the decision
named is one indirect call per run laid out and one per glyph on a cache
miss; since T92.15 a run is laid out once, so a steady frame makes
neither.

`pen_of` rounds as it did in the shell: `f32::round`, which the core
cannot call, so it carries its own, checked against the standard
library's over 6,146 positions (`pen_of_rounds_as_std_does`; the core's
`num::round` in its place differs at 66, the first -63.5). The firmware
is unchanged by the trait: `just firmware-delta` against this task's
parent reads +0 B of `.text` and `.rodata` on all five.

### The gates

| gate | quantity | red | green | bound |
|---|---|---|---|---|
| `fixtures/text-paint`, `a_baked_face_draws_inside_the_box_it_measured` | px differing between a run in its measured box and in a box 180 px tall; the control's overhang | control: a painter of twice the advance reaches +128 px and +318 px past the measured box | 0 and 0; ink 807 and 1,873 px | 0 |
| — `the_canvas_draws_the_baked_coverage_byte_for_byte` | texels where the canvas and the face's blob disagree | — | 0 of 73 inked, 14 full | 0 |
| — `a_painter_that_changes_face_says_so_through_a_wrapper` | px differing from a fresh canvas over the new face | the wrapper's generation a constant: 2,594; the canvas not reading it: 2,594 | 0; 2 runs laid out, one per face | 0 |
| — `a_session_and_its_canvas_share_one_baked_fonts_object` | the label's width against the face's measure; ink inside its box | the measurer answering generation 0: 224 px, the stand-in's | 242 = 242; 1,318 px of ink inside | equal; inside |
| — `a_wrapper_backend_forwards_the_fonts_it_is_told` | px differing from a backend built with the fonts | the wrapper not forwarding `set_font`: 2,663 | 0; and back to blocks on `None`: 0 | 0 |
| window crate, `a_swap_to_a_source_with_no_face_tells_the_backend` (R-g-close-17) | what the backend is told across three swaps | the parent's condition: told `[]`, the canvas keeps its face, the label measures 320 px where the face's is 298 | `[false]`, then `[false, true]`; ink back to 1,884 px | `[false]` |
| GPU crate, `the_gpu_draws_blocks_again_when_told_there_is_no_face` (lavapipe) | px differing from a renderer that never had a face | an absent face ignored: 2,365 | 0; and 0 from its first frame when told the face again | 0 |
| `scripts/check_shell_headless.sh` | font-library crates in the shell's `session` build | `session` asking for fontdue: "the shell's session build depends on fontdue v0.9.4 ttf-parser v0.25.1" | 9 crates, none | 0 |

`fixtures/text-paint` is the second implementation rule 4 asks for: a
painter and a fonts object over the core's `BakedFace`, on the shell's
`session` alone. Its own graph, and the GPU crate's, hold no fontdue,
ttf-parser or rustybuzz (`just fonts` counts both). The window crate
still asks for `truetype`; T92.26 makes that a feature.

**Found by the fixture.** A measurer a fonts object hands out must
answer a generation of its own. `BakedFace` answers the trait's default,
0, which is the block stand-in's, so a session lent the face kept every
box the stand-in had measured.

**R-g-close-17.** `Backend::set_font`, `Canvas::set_font` and the GPU
renderer's take an `Option`, and the window passes on whatever a new
build's source resolves to. The window's step is one function now
(`relend` in the window crate), which is what the test drives.

GPU figures: the GPU crate's 44 tests and the shaped parity region (0 px
over 8, bound 2) pass under lavapipe. The reference GPU's driver was not
loaded, so nothing here is a GPU timing. On the RTX 4070 on 2026-11-27, at
`6d538179`, the shaped parity region reads 0 px over 8, worst 1, 362 px
inked on each backend (`just gpu`'s shaping step), and the crate's suite
passed but for one GLES case (R-g-close-80, `docs/results-gpu.md`), which
since 2026-11-28 runs under Mesa's EGL there.

## M92/T92.69 — text widgets that redo their work (2026-11-21)

`docs/plan-goal-fixes-d06e7bec.md` T92.69: R-g-widgets-1, R-g-widgets-2,
R-g-widgets-3, R-g-text-10 and R-g-close-22.

### Seven widgets measured every label on every layout (R-g-widgets-1)

A strip (`Tabs<5>`), a `Pagination` of 30 pages, a `BarChart` with its
axes, a `MenuBar` of three titles, a `DataGrid`'s gutter and an
end-aligned heading, a date pad and a `Toast` held no memo, so every
layout asked the measurer again. Counted by
`crates/fulgurite-widgets/tests/text_memo.rs`, measure calls over five
still frames after the first, bound 0:

| widget | parent | fixed |
|---|---|---|
| `Tabs<5>` | 25 | 0 |
| `Pagination` (30 pages) | 45 | 0 |
| `BarChart<4>`, axes | 25 | 0 |
| `MenuBar`, 3 titles | 15 | 0 |
| `DataGrid`, gutter and one end heading | 10 | 0 |
| date pad | 10 | 0 |
| `Toast` | 5 | 0 |

The memo is the core's `text::FoldedKey`: the widget folds what its
labels depend on (the texts through `hash_bytes`, which label is bold,
a padding they are offset by, a chart's step and tick count) into a
`text::Fold` and asks whether that and the `MeasureKey` it measures at
moved; the widths stay in the widget's own arrays. The `Toast` holds a
`FoldedText`, as `Badge` does. The miss side is held by the same file:
a new selection, a new page, a new scale and a new toast text measure
again (5, 9, 5 and 1 calls); with `stale` answering `false` once warm,
the first of them is red by name ("a new selection was served from the
memo").

`--bin bindings`, against the face (ns; min / median / max of eight
interleaved invocations a side, quiet, load 0.80):

| row | parent | fixed |
|---|---|---|
| `Tabs (5 items) layout, unchanged` | 771.32 / 815.11 / 842.93 | 14.17 / 14.29 / 14.99 |
| `Chart (axes) layout, unchanged` | 376.23 / 396.68 / 401.34 | 11.81 / 11.87 / 12.50 |

Each fixed maximum is under its parent's minimum, so the default kill
(rule 2) holds.

### A still document folded and placed every word (R-g-widgets-2)

`RichText` (and so `Markdown`) hashed the whole text and every span on
each layout, then placed every span, though nothing had changed. It
counts its edits now (`push` and `clear`, which every parse goes
through), folds only when the edit count, the font size, the scale or
the measurer's generation moved, and keeps the placements of the last
kept layout under the edit count, the inner width, the font size, the
line height, the scale and the generation. A probe neither reads nor
writes that memo.

`--bin markdown -- 64`, the same session (µs; min / median / max of
eight a side, load 0.80): the unchanged layout **186.42 / 192.97 /
193.11 → 0.03 / 0.03 / 0.04**. K87's append row is a guard here and
holds: 0.53 ms median on both sides (maxima 0.64 and 0.71).

### Painting only the visible words was decided against (R-g-widgets-3, R-g-text-10)

`--bin markdown -- 64`'s paint row puts the 64 KB document in a 600 px
`ScrollView`, half way down, and paints it into a `DisplayList` bounded
by the surface: **10,086 text commands against 224 visible spans**, on
the parent and shipped. A cull in `RichText::draw` (two bisections of
`placed`, which is in line order, against the bound) painted 224.

**K92.69 fired**, by `crates/fulgurite-shell/tests/cull_damage.rs`'s
method: a `Markdown` of 400 words in the 240 × 200 scroller, a label
after it and a readout written every step, ten wheel steps of 7 px. With
the cull, 5 of the 10 steps damaged 2,304 px more than without (the
label after the scroller, which a changing command count charges, as it
does after `List`); **979,200 px over the walk against 967,680**, the
same under `Everything` and `Boundaries<256>`. The walk's document is
400 words, not the 64 KB the kill names: what the cull costs is the
damage after the scroller on a step whose count changes, which comes
from where the scroller's window falls on line boundaries, not from the
document's length. So the cull is not
shipped, both findings close `measured`, and the test now holds the
document to the same command count bounded or not (red with the cull:
5 steps differ). The cost the cull would remove is the paint row's time,
67.75 / 78.17 / 78.46 µs a paint on the parent and 67.11 / 78.50 / 78.92
shipped (the same session).

### A character no face has (R-g-close-22)

Measured, not built. `--bin bindings`'s two rows re-measure a nine-
character label on every layout, one ending in U+E000, which no
installed face covers, and one in a letter every face has: 342.53 / 348.23 / 368.79 ns covered against 1,002.14 / 1,008.06 /
1,063.80 ns with the missing character (eight invocations, load 0.80). The
difference is what a miss memo could save **per measure of such a run**,
and a still frame measures nothing (every text widget's memo,
`tests/text_memo.rs`; paint keeps its placements since T92.15), so it is
not a frame cost. Part of it is the substitution itself, which allocates
the substituted text (`FontStack::prepare`).

## M92/T92.70 — a large document's bookkeeping (2026-11-21)

`docs/plan-goal-fixes-d06e7bec.md` T92.70: R-g-text-6, R-g-mem-10,
R-g-text-9 and R-g-widgets-10. R-g-frame-7's open half is in
`docs/results-frame-cost.md` ("A marked list's rows").

### The line index (R-g-text-6, R-g-mem-10)

`Cluster::line` was a `u16`, filled with `as` by the fontdue path and
the area's reline, saturated by the shaper and incremented by
`BakedFace`. Read on the parent:

| check | parent | fixed |
|---|---|---|
| `FontMetrics::shape` of `"a\n"` × 70,000: the last cluster's line (`crates/fulgurite-shell/tests/shaping.rs`) | 4,464, one descent | 70,000, no descent |
| a `TextArea` holding it, caret at the end: `caret_line` | 4,464 | 70,000 |
| `BakedFace::shape` of the same, debug build (`fixtures/embedded/tests/wrap.rs`) | panic, "attempt to add with overflow" | 65,535, saturated, no descent |

The index is `cx::LineIx`: a `u32` where the core has `alloc`, a `u16`
on the inline tier, and every producer saturates it (`cx::line_ix`).
An inline store holds far fewer clusters than 65,535 lines need and
refuses the rest (`GlyphSink::is_full`), so no stored cluster carries
the saturated line. **`Cluster` is 16 B where there is an allocator**
(12 before) and stays 12 B on the leaf tier
(`crates/fulgurite-text/tests/shaper.rs` and
`fixtures/embedded/tests/leaf_editing.rs` print each). The group's
firmware cost is `docs/results-embedded.md`'s ("M92 group 8's firmware
cost").

### One buffer of clusters (R-g-text-9, R-g-widgets-10)

A `TextArea` kept a second cluster buffer of its storage's own type,
swapped in and kept warm, filled only when the measurer says a painted
line lays out other than the document (`TextMeasure::lines_differ`, a
mixed document under `Shaping::Complex`). It is
`TextBuffer::Scratch` now: a `Vec` copied into the clusters and freed
after each reline, and `text::NoClusters`, zero bytes, on the inline
tier, whose storage is then not relined (no measurer without an
allocator differs by line).

Live bytes the area holds after two layouts, less its text, per byte of
text, in cluster sizes (`crates/fulgurite-shell/tests/font_heap.rs`,
pinned face, bound 1.5):

| document | parent | fixed |
|---|---|---|
| 880 KB Latin, `Basic` | 1.23 | 1.23 |
| 55 KB mixed (one Hebrew word), `Complex` | 2.39 | 1.23 |

The 1.23 is a `Vec`'s growth over one cluster per byte. And
`size_of::<TextArea<InlineText<64>>>()` against a `TextInput` of the
same storage, leaf tier: **968 B** against 984 B; with the scratch
injected back as `InlineClusters<64>`, 1,744 B (+776 B, one array).

**Found on the way (R-g-close-67).** The measurer itself keeps
fontdue's layout of the last text it shaped, a glyph record per
character, and never gives it back: 184,025,068 B after laying out the
880 KB document, 209 B per byte, still held once the text area is gone.
*(Fixed 2026-11-21 by M92/T92.100: a run past
`ShapeScratch::KEEP_GLYPHS`, 16,384 glyphs, is not kept warm. The same
test asserts it: the measurer keeps 172 B after the area is gone under
`Basic`, and 253,924 B under `Complex` on the 55 KB document, its
shaper's own state; bound 1 MiB each.)*

*(Narrowed 2026-12-11 by M100/T100.28, T98.30's option C: the 1.5 bound
is an **unfocused** area's. A focused area also holds its layout's
buffers, lent to the measurer so a keystroke reuses them, and gives them
back when it loses focus: 14.00 cluster sizes a byte on the 880 KB
document and 3.89 on the mixed one, printed by the same test, with the
measurer's 1 MiB unchanged. The figures are `docs/results-costs-m98c.md`
T98.30's.)*

## M92/T92.71 — the glyph cache's capacity (2026-11-21)

`docs/plan-goal-fixes-d06e7bec.md` T92.71, R-g-text-7. One frame of the
pinned face's printable ASCII at 49 sizes, 12 to 60 px, 1,600 × 32,000,
rendered twice (`crates/fulgurite-shell/tests/banded.rs`):

| cache | cold frame kept | warm frame rasterised | warm frame resets | band fallbacks, warm |
|---|---|---|---|---|
| default, 4,096 entries and 2 MiB | 4,606 | +4,606 | +1 | +3,586 |
| `Canvas::set_glyph_capacity(16_384, 32 << 20)` | 4,606 | +0 | +0 | +0 |

The fallbacks are `CacheStats::fallbacks`, new: a glyph a band drew
straight from the painter because the cache did not hold it, which
before this counted nowhere (`uncached` counts only a glyph too large to
keep). Injected, the count left out reads 0 and the test is red by name;
the capacity ignored, the large cache's warm frame rasterises 4,606
again. The reset-everything policy is unchanged (a recorded decision,
`docs/plan-raster-allocation.md` §2.1): eviction by frame was not built,
since no arm here shows it cheaper. A window's canvas takes a capacity
by being built in `Program::renderer_with`'s factory.

## M99/T99.14 — one advance rule for Latin under both modes (2026-12-09)

`docs/plan-review-fixes-a78486f0.md` T99.14, R-n-text-6, the owner's Q9
as re-ruled 2026-12-09. Under `Shaping::Complex` a string is shaped only
if it `needs_shaping`; fontdue lays the rest out, and fontdue's pen ceils
every advance while the shaper's does not. So one typed character
(a Hebrew letter, an emoji, U+0301, 。) flipped a Latin field between the
two rules and moved every earlier caret.

**The rule now.** fontdue's path keeps the unrounded advance for its
caret pen (`FontStack::shape_into`), and places each glyph at that pen
rounded to a whole pixel plus its floored bearing (`place_run_into`,
still phase 0, fontdue's own bitmap). The measured box stays ceiled,
since fontdue's wrap advances by `ceil(advance)` (for a one-line run no
longer: M104/T104.14 below). Q9 (c), placement
"rounded at phase 0" with goldens unmoved, was not buildable: fontdue
places a glyph at `floor(ceiled pen + xmin)`, so a caret on the
unrounded pen sits on its glyph only if the glyph moves too.

`crates/fulgurite-shell/tests/latin_advance.rs`, every string the widget
catalogue paints with nothing to shape (63) plus R8's pangram, each with
R8's four suffixes, against the shaper with kerning off
(`FontStack::with_kerning(false)`); 52 pairs skipped because a Hebrew
letter after a string with no strong left-to-right character makes the
paragraph right to left:

| stack | carets compared | largest caret difference, base | fix | glyphs compared | largest glyph difference, base | fix | bound |
|---|---:|---:|---:|---:|---:|---:|---:|
| pinned DejaVu Sans | 1,196 | 25.445 px | **0.000** | 1,069 | 25.445 px | **0.500** | 0.501 |
| system (Noto Sans) | 1,196 | 20.680 px | **0.000** | 1,069 | 20.680 px | **0.500** | 0.501 |

Both base readings are R8's pangram with " א" at 16 px, before "g".

**Kerning is the difference left.** fontdue does not kern and the shaper
applies the font's kerning, so with kerning on (the default) a
caret still moves when a string starts being shaped, by what kerning adds
before it. Per string, the largest:

| stack | strings kerned | largest | where |
|---|---:|---:|---|
| pinned DejaVu Sans | 15 of 64 | 2.317 px | "Two" at 14 px (T–w) |
| system (Noto Sans) | 12 of 64 | 1.280 px | R8's pangram at 16 px |

The rest of either list is under 1.1 px (the test prints every string).
Against R8's 21.96–22.12 px on the same pangram, the jump is 1.28 px on
the system stack.

**What moved.** Over `tests/basic_placements.rs`' corpus 5,654 of the
9,900 placements it makes moved left, by 1 to 6 px (a run's error grows
with its length); none is fractional and none phased, and its checksums
are re-recorded. All 65 showcase entries' `--shot` frames differ (795,959
pixels over the 65), and every entry rasterises exactly the glyphs it
did (the first frame's cache misses equal, entry by entry: no new
identity, so `RASTERISED` is unchanged). The box is unchanged, so no
layout moved; a run's ink now ends up to a pixel a glyph short of its
box's right edge, which an end-aligned line absorbs (its room is
measured from ink, `LineAligner`). The cost is K99.14's
(`docs/results-costs-m99b.md`).

## M100/T100.1 — a wrapped bidi line is painted at its paragraph's level (2026-12-10)

R9's R-o-widgets-text-1 (`docs/results-review-fc924cb5.md`): a `TextArea`
under `Shaping::Complex` places its clusters with each paragraph's base
direction, its first strong character's (UAX #9 P2, P3), and paints each
visual line as its own run, which the renderer shaped alone and gave **the
line's** first strong character. An English paragraph that wraps onto a
line starting with a Hebrew word therefore painted that line right to left
under carets laid out left to right. Q8 (a) moves paint: `TextArea` tells
the renderer its paragraph's direction in `TextLook`'s bits 4–5
(`TextLook::base`, `wire::VERSION` 7 → 8), which `place_run_into` hands
to `Shaper::shape_in`. `Cmd` is unchanged (`glass_cmd.rs`' 60 B pin).

`crates/fulgurite-shell/tests/bidi_wrap_carets.rs` (`just fonts`), the
oracle the canvas's own placement (a recording `TextPaint` logging the
clusters each run's glyphs were placed from), five strings at widths 60
to 180, 16 px:

| stack | graphemes judged | largest caret-to-glyph difference, before → after | presses off their glyph, before → after | bound |
|---|---|---|---|---|
| pinned (DejaVu Sans) | 381 | **124.3** → **0.0** px | 81 → **0** | 1 px; 0 |
| system (Noto Sans + Noto Sans Hebrew) | 357 | **81.2** → **0.0** px | 39 → **0** | 1 px; 0 |

**The residual, a recorded limit (Q8 (a)).** UAX #9 resolves a neutral
(N1, N2) and an isolate against the whole paragraph; paint resolves them
against the line, at the paragraph's level. So a neutral at a line's edge
("abc שלום (עולם) abc" wrapped before "(") and an isolate left open across
a break still differ, and the test holds today's reading within 0.5 px so
a change is seen:

| string | pinned | system |
|---|---|---|
| neutral at a line edge | 46.6 px | 43.2 px |
| isolate open across a break | 39.2 px | 37.8 px |

Closing it is Q8 (d): per-cluster embedding levels handed to paint, a
`Cmd::Text` that grows.

**Where the paragraph's direction comes from.** The document's own
clusters, before `reline` replaces a Latin line's: a paragraph's `'\n'`,
and the text's end, sit at the paragraph's level (UAX #9 L1), so their
`rtl` is its direction (`TextArea`'s `rtl_paras`, empty and never
allocated when no paragraph runs right to left). Read after `reline`, a
right-to-left paragraph whose last line is Latin read left to right (the
sweep's fourth string: 109.5 px with the read removed). Without an
allocator paint is told nothing; no measurer below `std` shapes bidi text.

## M104/T104.14 — a one-line run's box follows its pen (2026-12-28)

GitHub #18; the owner's reversal of M99/T99.14's Q9 (c) for one-line runs
(2026-12-28). Under `Shaping::Basic` a run's box was the sum of
`ceil(advance)` a glyph while its carets and glyphs ride the unrounded
pen, so a shrink label was wider than its text, and a run whose pen
fitted an offer its ceiled sum did not wrapped onto two lines.
`Shaping::Complex` already sized by its pen (`shaped_extent`).

**The rule now.** A run is laid out at its offer as before. One that came
back on one line has a box of the larger of its pen and its ink (the ink
read where the painter puts it, at the pen rounded to a pixel), ceiled.
One that wrapped although it has no hard break and its pen fits is laid
out again with no width; its box is the same, and no wider than the
offer. Every other run keeps the ceiled rule, line by line. The painter
lays a run out unbounded when its pen is within 0.01 px of its rect
(`FIT_SLACK`), so a run measured onto one line is painted on one.

`crates/fulgurite-shell/tests/one_line_box.rs`, the pinned face, 13 px:

| run | box before → after | pen | ink end |
|---|---:|---:|---:|
| `iiiii` | 20 → **19** | 18.06 | 17 |
| `Turn off everywhere` | 140 → **133** | 132.08 | 132 |
| `Settings and preferences for everything` | 280 → **261** | 260.02 | 260 |
| `Wj, fly` | 44 → **41** | 40.61 | 41 |

At an offer of the pen ceiled, the base wrapped `iiiii` onto two lines
(box 16 × 32); now every run is one line, painted on one row. No glyph
moved: `basic_placements.rs`, folded without the box, gave the same three
numbers over its 3,300 unbounded placements before and after; its
checksums were re-recorded for the box. `text_containment.rs`' 1,200
cases are unchanged.

**K104.14** (rule 5, `costs-m99b basic`, K99.14's arm; no bound was
written before the build, so K99.14's was used). Eight invocations a
side, interleaved base / control / fix, pinned to P-core 2; base
`e5026c2c`, the control a never-taken panic at the top of
`place_run_into` and `shape_into`; medians of each invocation's median,
ns. The folds are equal on all three (`a1f2bd7d23380000`,
`f6ebbe66f2a24606`, doc 584 × 4864).

| build | scene place, per run | scene clusters, per run | doc 16 KB measure | verdict |
|---|---:|---:|---:|---|
| first: every character's advance read before the layout | ×1.297 | ×1.227 | ×1.012 | fired (spread 1.4%) |
| second: laid out at the offer first, a wrapped run walked | ×1.026 | ×1.032 | ×1.010 | fired (spread 2.0%, 2.2%) |
| **third: a run wrapped past rounding is not walked** | **×1.015** | **×1.013** | **×1.004** | holds (spread 2.8%, 3.2%, 1.5%) |

Third build, absolute: base 1,502.4 / 1,922.5 / 1,071,032.0; control
1,503.0 / 1,922.1 / 1,066,857.5; fix 1,524.4 / 1,947.5 / 1,075,139.5.
The skip is a lower bound on the ceiled sum from each line's first and
last glyph `x`, less 2 px of bearing either way and a pixel a glyph;
`a_run_rounding_lost_a_pixel_a_glyph_on_still_fits` ("i " × 125 at
14.47 px, pen 1,077.48 against a ceiled sum of 1,250) is the case only the
pixel-a-glyph term lets through.

**Open: a `TextArea` paragraph under the two modes.** Under `Basic` an
area's text is one fontdue run with its hard breaks, a multi-line run, so
a paragraph wraps by the ceiled rule. Under `Complex` paint lays each line
out as a run of its own, and a one-line run fits by its pen. So a
paragraph whose pen fits the area and whose ceiled advances do not is one
row under `Complex` and two under `Basic`: `ime_area.rs`' `LATIN` at
380 px (pen 365 px). Within each mode the caret and the paint agree.
Before T104.14 both modes painted two rows there, while `Complex`'s caret
model said one. Fitting `Basic`'s paragraphs by the pen would mean laying
each one out on its own, past the ruling's "multi-line runs keep the
ceiled rule"; it is the owner's to decide.

