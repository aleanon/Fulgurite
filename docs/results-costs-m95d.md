# Costs with kill rules — M95d (T95.22–T95.27)

> **Each section's arm, bound and kill rule was committed before its fix
> was built**, from `docs/plan-review-fixes-7536906f.md` §2 (M95d) and the
> findings in `docs/results-review-7536906f.md` §4. The verdict is appended
> under each, with its figures. T95.21 (the GPU precision fixes) is the
> last section; it waited for the reference GPU's driver.
>
> **Counts, not clocks, wherever a count captures the claim.** M95b's
> K95.8c (`docs/reveal-decision.md` §6) found two inert placement controls
> landing 24,669 and 147,144 instructions apart on the frame arm, more
> than the effect being judged. A count of the work the finding names
> (rows examined, presents, roundtrips, bytes kept, allocations) does not
> move with code placement and does not move with load, so no placement
> control is needed for it; where a section still uses an instruction
> count, it says why and takes two controls.

## T95.22 — R-i-widgets-3: `Tree`'s visibility walk

**The claim.** `Tree::is_visible(i)` walks back from row `i` to its
ancestors, O(i) for a row of depth > 0, and `visible()` (layout), the
paint loop, `row_at`, `key_walk`, `observe` and M95b's `reveal` each call
it once per row: O(n²) for one folder of n entries.

**The arm.** A unit test in `crates/fulgurite-widgets/src/data.rs`
counts **rows examined by a visibility walk** (each step of
`is_visible`'s backward loop, and each row a forward walk passes),
through a counter that exists only under `cfg(test)`. The tree is one
root and n − 1 children at depth 1, all open; the work counted is one
`visible()`, one `row_at` at the last row, one `key(End)` (the walk and
`reveal`), and one `paint` into a `DisplayList`. Taken at n = 1,000 and
4,000.

**The bound.** The ratio of the two counts at most **5** (linear gives 4
plus constant terms; the quadratic walk gives about 16). Printed beside
the bound. A count needs no placement control.

**The kill rule.** Fires if the linear walk needs per-row storage (a
field sized by `N` or by the row count beyond what `Tree` holds today),
which would grow every tree's RAM. Paint culling stays decided against
(R-g-widgets-3, K85c) and is not part of the fix.

**Equivalence.** The new walk must agree with `is_visible` on every row
of a family of generated trees (irregular depths, closed rows at every
level), so a walk that skips wrongly is red there and not only slow.

**Verdict: fixed, the kill rule did not fire.** `Tree::shown` walks the
rows forward once and steps over a closed row's run of deeper rows; the
six whole-tree walks (`visible`, `reveal`, `row_at`, `key_walk`, `paint`,
`observe`) use it, and `is_visible` stays for one row's question. No
per-row storage was added.

| | n = 1,000 | n = 4,000 | ratio (bound 5) |
|---|---|---|---|
| before (HEAD `03cc1081`) | 2,497,500 | 39,990,000 | 16.01 |
| after | 9,306 | 38,244 | 4.11 |

`firmware_data`, the only firmware with a `Tree`, is 32 B smaller; every
other firmware +0 (`just firmware-delta`), and `just stack` holds.
`the_forward_walk_agrees_with_is_visible` (400 generated trees, about
half irregular) went red under two injections into the walk: ignoring
`open`, and stopping the skip at an equal depth (`>=` for `>`).

**Siblings.** M95b's `Tree::reveal` counted the rows above the selection
with `is_visible` (the plan's named twin) and is now on the walk; the
key walk and the accessibility value were the other two not named by
the finding. `parent`/`parent_of` walk back once per key, linear. The
crate's `step_rows` (`OptionList`, `CommandList`, `Select`) asks its
predicate once per row per step, linear in the rows. No other widget
walks back per row.

## T95.26 — R-i-text-6: `Markdown::set_images` allocates

**The claim.** `set_images` (and `set_theme`) takes the source out of the
span store with `core::mem::take` and re-parses it through `set_str`,
whose `parse` pushes it back into the emptied `String`: one allocation and
one free the size of the document on every call that changes the refs,
against the rustdoc's "allocates nothing after the first".

**The arm.** `crates/fulgurite-shell/tests/alloc_gate.rs`, the per-thread
counting allocator: parse a document holding an image, warm with two
calls naming different ids, then count allocations and frees across five
further calls that each name a new id. The same for `set_theme`,
alternating two themes.

**The bound.** **0 allocations and 0 frees per warmed call**, printed
beside the bound. A count, so no placement control. The setup asserts
each call resolved the image to the id it named, so a call that changed
nothing cannot pass.

**The kill rule.** Fires if the fix needs a second document-sized buffer
kept per `Markdown` (a scratch copy of the source), which would double
what a large document holds.

**Verdict: fixed, the kill rule did not fire.** `set_images` and
`set_theme` re-parse the source where the store holds it
(`Markdown::reparse`); `set_str` still copies in a new source first. No
buffer was added.

| | allocs/call | frees/call |
|---|---|---|
| `set_images`, before (a 4,142 B document) | 1.00 | 1.00 |
| `set_images`, after | 0.00 | 0.00 |
| `set_theme`, the old shape restored alone | 1.00 | 1.00 |
| `set_theme`, after | 0.00 | 0.00 |

No firmware reaches `Markdown` (it is `alloc`'s).

**Siblings.** `RichText::split_plain` takes its text and puts it back, so
it allocates nothing. `RichTextEditor::sync` copies the editor's text into
`seen` with `to_string()` on every change: filed as R-i-close-16 and fixed
on its own.

## T95.25 — R-i-shell-3: the kept-run store's bound

**The claim.** `RunStore::begin` empties the store only when its
*placements* exceed `max(FLOOR, 1.5 × high)`, but every miss also keeps
the run's text, a `KeptRun` and an index entry. A run that places no glyph
(whitespace) adds bytes and never moves the bound, so a screen that shows
distinct whitespace-only runs grows the store without limit.

**The arm.** `crates/fulgurite-shell/tests/banded.rs`, on
`Canvas::with_font(200, 50)` with the pinned face, one run a frame, two
arms of 4,000 frames each: *letters* (`"v{k}"`, a run that inks) and
*spaces* (a whitespace-only run, distinct each frame, up to 220 bytes).
Each arm records the peak of `kept_run_stats().bytes` and its reset
count; the spaces arm's largest frame's need is the bytes a fresh canvas
keeps after drawing that frame's run alone.

**The bound.** The spaces arm's peak at most **2 × max(the letters arm's
peak, 1.5 × its own largest frame's need)**: the letters arm is the store
doing what it was built to do (its peak is the floor plus a run), so a
store bounded by what a frame reads holds whitespace no worse. Printed
beside the bound. Counts and bytes, so no placement control. The setup
asserts the letters arm reset at least once and that every spaces frame
was a miss (a distinct run).

**The kill rule.** Fires if the letters arm's reset count rises (which
would mean a screen of steady text is re-shaped more often), on the arm
above and on the review probe's 20,000-run letters arm (106 resets at
HEAD).

**Verdict: fixed, the kill rule did not fire.** The store empties itself
by the bytes it keeps (placements, keys and text), against half as much
again as the most bytes one raster read, with a floor of
`RunStore::FLOOR` placements and the keys and text first use reserves
room for. A run's bytes count when a raster reads it, hit or miss.
*(Amended by M97/T97.30, R-k-shell-4: "the most bytes one raster read"
is now the most in the last one to two epochs of 256 rasters, not over
the canvas's life, and a reset gives back capacity above four times the
bound; `docs/results-costs-m97d.md`.)*

| | letters peak | letters resets | spaces peak | spaces resets | bound |
|---|---|---|---|---|---|
| before (`78345f54`) | 39,282 B | 18 | 670,000 B | 0 | 78,564 B |
| after | 41,058 B | 16 | 41,128 B | 16 | 82,116 B |

The spaces arm's largest frame is 286 B. On the review probe's 20,000-run
arms (release): letters 106 → **89** resets (33,660 B kept at the end),
spaces 41,050,010 B → **32,479 B**, with 969 resets. The kill rule wanted
the letters arm's resets not to rise; they fell, since a store counted in
bytes reaches its floor a little later than one counted in placements.
`kept_placements_are_bounded_by_what_a_raster_reads` (M92/T92.15) reads
peak 148,960 B against its 152,873 B bound (148,055 B before), 35 resets
(36 before). A first try with the floor at twice `FLOOR` placements (the
capacity first use reserves) dropped the letters arm to 10 resets with a
65,626 B peak; the floor was set at `FLOOR` to stay near the old store.
No firmware reaches the canvas's store (it is `std`'s).

**Siblings.** The glyph cache empties itself when its coverage arena or
its index is full, both sized once, so it is bounded in bytes already;
`ImageStore` is keyed by `ImageId`, not by text. No other store in the
shell keys on text. The GPU's placed-run cache (`fulgurite-wgpu`'s
`runs.rs`) bounds by entries, `CAP` runs, and a blank run is an entry
like any other, so it holds: blank runs cannot grow it past `CAP`. Its
bytes are `CAP` times the longest kept text, a bound but a loose one;
recorded, not filed, since nothing in the finding's shape escapes it.

## T95.23 and T95.24 — R-i-platform-2 and -4: a resize, and the size a frame reads

One arm measures both, because both are counts a window's own X
connection shows: `just resize-cost` (`scripts/resize_cost.sh` and
`.py`). A pass-through proxy on a display number of its own counts the
window's X requests by opcode; `examples/two-windows` (release, the
software canvas, its agent) is launched on the proxy alone, and the drive
talks to the real display. **The reference display is the private Xephyr
`:73`**, which has no window manager. **Wayland cannot be tested on this
machine's display**, and is not.

**T95.24 — R-i-platform-4: an X roundtrip per frame.**

- *The claim.* `redraw` calls `window.inner_size()` on every frame,
  skipped ones included; on winit 0.30's X11 back end that is
  GetGeometry, a blocking roundtrip.
- *The arm.* 200 XTest motions over the window, then
  GetGeometry requests (opcode 14) divided by the frames
  `app.presents` says ran (`presents` + `skipped`). The setup requires at
  least 5 frames.
- *The bound.* **At most 0.05 GetGeometry per frame** (one per resize
  or scale change is what a kept size still needs; none per frame).
  Printed with the frames and the total requests.
- *The kill rule.* Fires if
  `a_window_opened_at_a_scale_lays_out_at_its_surface` or D6's scale-2
  leg goes red. D6's leg (`scripts/scale2_check.py` under
  `just widget-drive`) is not run here (the brief forbids
  `just widget-drive`); its unit-level twin, the named test, is.

**T95.23 — R-i-platform-2: every resize presents twice.**

- *The claim.* The `Resized` arm sets `must_present` and calls `redraw`
  synchronously, and winit's own `RedrawRequested` for the same resize is
  not the window's own, so `present_needed` presents again.
- *The arm.* Twenty configures of the window's size, alternately larger
  and smaller, each waited for until a present lands and the present count
  stands still (a settle period only decides when to read; a late present
  can only raise the count), with a hang ceiling.
- *The bound.* **1.00 presents per resize.**
- *The kill rule.* Fires if any resize leaves the window unpresented or
  presented at another size than the configure asked (the surface read
  back through `ui.screenshot`'s `surface` source must be the new size),
  which is what a blank or stale frame on resize would be; or if the count
  does not fall to 1.00.

**T95.24's verdict: fixed, the kill rule did not fire.** The slot keeps
the surface's size: read from the window when it opens, kept from each
`Resized`, and read once more on a change of scale (a platform that
changes the size with the scale sends `Resized` too). `redraw` and the
hot swap's adoption read the kept size.

| `just resize-cost` on `:73` | GetGeometry | requests in all | frames |
|---|---|---|---|
| before (`00861384`), scale 1 | 180 (**1.00** a frame) | 219 | 180 |
| after, scale 1 | 0 (**0.00**) | 39 | 179 |
| after, scale 2 | 0 (**0.00**) | 39 | 168 |

The arm gained a scale-2 leg (forced with `FULGURITE_SCALE`, as D6's
leg is, and checked by the drive before it counts) and a second size
check per resize: the session's canvas, what it laid out and drew at,
must be the configured size as well as the surface. Both held at both
scales over 20 resizes; with the `Resized` arm's size update deleted,
all 20 resizes went red at both scales (the surface and the canvas
stayed at the open size, 340 × 440 and 680 × 880).
`a_window_opened_at_a_scale_lays_out_at_its_surface` is green. D6's own
leg runs under `just widget-drive`, which was not run; the scale-2 leg
above is the same forced scale on the same display.

**Siblings.** `move_off_lost_device` and the window's open read
`inner_size` once each, which is right (a size before any `Resized`).
On Android, `platform_insets` reads `inner_size` and `content_rect`
every frame; neither is a server roundtrip there, so it holds.

**R-i-close-17, found by T95.23's sweep: fixed.** T95.24 kept the size
in `window_event_unfailed`'s `Resized` arm, which the panic screen's
branch returns before; the size is now kept at the top of
`window_event_impl`, before any branch. `just resize-cost` has a fourth
leg for it (`panic`, `panic-app --window`): configured (580, 250) under
the screen, the surface and canvas read (540, 220) under it and after
`app.retry` at `5af8db2f`, and (580, 250) at each after the fix.

**T95.23's first verdict: measured, the kill rule fired** (superseded
by the owner's decision below). The fix was built:
the `Resized` arm keeps the size and sets `must_present` and asks for a
frame with `request_redraw`, where it drew and presented at once. No
resize was left unpresented or presented at another size (the surface
and the session's canvas were the configured size after every one of
them, at scale 1 and 2), so the stale-frame half of the rule held. **The
count did not fall to 1.00**, which is the other half:

| presents per resize, 20 resizes a run | proxy, scale 1 | proxy, scale 2 | direct (no proxy) |
|---|---|---|---|
| before (`4c132792`) | 2.00 | 2.00 | 2.00, 2.00, 2.00 |
| the fix | 1.00, 1.05, 1.15, 1.20 | 1.05, 1.25 | 1.55, 1.40, 1.50 |

**What the residue is.** The proxy counts the server's events: every
resize on `:73` brings one ConfigureNotify and one Expose. When the Expose
reaches the window in the same read as the ConfigureNotify, winit folds
its redraw into the one the arm asked for and the resize presents once;
when it arrives in a later read, its `RedrawRequested` is the platform's,
and `pacing::present_needed` presents any platform redraw (M53/T53.4:
what was presented last may be what the server cleared). Every resize
that presented twice had its Expose; the extra hop through the proxy
changes how often the two are split, which is why the direct leg reads
higher. At HEAD the arm's synchronous present was always followed by
the Expose's, 2.00 exactly. An Expose the server generated for the
resize, before the window's present reached it, is redundant; one
generated after is not, and winit 0.30 hands the window neither the
event's serial nor its region, so the window cannot tell them apart.

The patch is kept at
`target/review-probes/m95d-T95.23/fix-r-i-platform-2.patch` and the code
is unchanged. **For the owner**: the patch takes the count from 2.00 to
about 1.5 on `:73` with no stale frame seen, and what is left is the
platform's own redraw; whether the bound should read "1.00 plus the
Exposes that arrive in a read of their own" is a decision outside §4.
Wayland was not tested (no Wayland display on this machine).

**Siblings.** Under M36's panic screen a `Resized` draws synchronously
too (`panic_screen::WhileFailed::Redraw`), the same shape on the screen's
frames; the kept patch leaves it, and it goes with this decision.
`Occluded`, `ScaleFactorChanged`, input and the agent's wakes ask for a
frame. The sweep found that T95.24's kept size missed the same branch:
R-i-close-17.

**T95.23 decided: fixed, on the owner's Q12 (2026-12-03,
`docs/plan-review-fixes-7536906f.md` §4).** The bound is **1.00 presents
per resize plus the Exposes that arrive alone**: the residue above is
the platform's own redraw, Xephyr's Expose arriving after the resize in
a read of its own, which winit 0.30 cannot tell from a real one, so one
present is allowed for each. The kept patch is applied (the `Resized`
arm asks for a frame and draws nothing itself).

`scripts/resize_cost.py`'s proxy counts, per window, the Exposes the
server sent in a read of its stream that holds no ConfigureNotify for
that window; the drive judges `presents per resize <= 1.00 + lone/20`
and prints each quantity beside the bound, and every resize's count
beside its Expose and whether it was alone. The direct leg has no proxy,
so it cannot count lone Exposes: its count is printed, not judged. On
`:73`, 20 resizes a leg:

| `just resize-cost` | proxy, scale 1 | proxy, scale 2 | direct (printed) |
|---|---|---|---|
| the patch reverted (`cebcb378`'s winit) | **2.00**, bound 1.25 (5 alone): FAIL | **2.00**, bound 1.35 (7 alone): FAIL | 2.00 |
| the fix | **1.00**, bound 1.30 (6 alone) | **1.20**, bound 1.55 (11 alone) | 1.50 |
| injection: the arm draws, then asks for a frame | **2.00**, bound 1.60 (12 alone): FAIL | **2.00**, bound 1.60 (12 alone): FAIL | 2.00 |

With the fix, each of the four resizes that presented twice had its
Expose alone; no resize presented twice without one. The stale-frame
half of K95.23 held throughout (surface and canvas the configured size
after every resize, at both scales). R-i-close-17's `panic` leg passed
in all three runs: (580, 250) under the screen and after the retry.
Wayland was not tested.

The panic screen's synchronous `Resized` draw (the sibling above) is
unchanged: the screen's frames are not the window's frames, and moving
it is outside Q12.

## T95.27 — the image atlas keeps its peak (R-i-close-18)

**Shown first, and red**: `image_frames.rs`'s
`a_transient_large_image_does_not_keep_the_atlas_at_its_peak`, on
llvmpipe: one 300 × 2100 image drawn once grows the image atlas to
4096² (64 MiB), and 200 frames that draw only a 40 × 40 image leave it
there (bound 1024², 4 MiB). Filed as R-i-close-18.

**Decided: shrink after a quiet period**, rather than record it
`measured`. 64 MiB of GPU memory held for the renderer's life after one
transient image is the largest resource cost in this group, and on an
integrated GPU it is the machine's RAM; the remedy below is a count of
draws, needs no per-image storage, and adds one comparison a frame.

**The mechanism (to be built).** Each draw notes the largest side any
image it asked the atlas for had. A draw whose images all fit a smaller
edge than the atlas's counts toward a quiet period; one that needs the
current edge ends it. After 120 quiet draws the atlas is
remade at the edge the largest image of the quiet period needs (1024² at
least), which forgets every slot, so the next draw re-uploads what it
draws. `AtlasStats` counts the shrinks.

**The gate.** The showing above, green: after the 200 quiet frames the
atlas is at most 1024², and the small image is still drawn.

**The kill rules**, each a count:

- **K95.27a — no churn while the large image stays.** The large image
  drawn every frame for 300 frames: one upload, no shrink.
- **K95.27b — a shrunk atlas grows again and draws right.** After the
  shrink, the large image drawn again is drawn as the software canvas
  draws it (pixel probes), with one more growth.
- **K95.27c — nothing else moves.** Every test in `fulgurite-wgpu`
  green with `FULGURITE_REQUIRE_GPU=1` on llvmpipe. The RTX 4070 leg is
  owed with T95.21's (driver mismatch).

**The trade, stated before building.** Draws under partial damage that
do not reach a large image still on screen count as quiet, so a window
showing a large photo while a caret blinks elsewhere frees the 64 MiB
after 120 such draws and re-grows it (one texture and one upload) when
the photo's region is next drawn. That is the memory the finding asks
back, paid for with one re-upload; a slideshow of large images never
shrinks, since every draw needs the edge.

**Verdict: fixed, no kill rule fired.** Built as written above
(`IMAGE_QUIET` = 120 draws, `Gpu::settle_atlases` (then settle_image_atlas) at the head of each
draw, `AtlasStats::image_shrinks`). On llvmpipe (Vulkan):

| | image atlas | shrinks | uploads |
|---|---|---|---|
| the showing, before (`bdc1f7ba`) | 4096² (64 MiB) after 200 quiet frames | n/a | n/a |
| the showing, after | **1024² (4 MiB)** | 1 | 3 (the large image, the small one, the small one again after the shrink) |
| K95.27a, 300 frames of the large image | 4096² | **0** | **1** |
| K95.27b, the large image after a shrink | 4096², one growth, no give-up | 1 | n/a |

K95.27b's four probes agree with the software canvas. K95.27c: `just gpu`
green on llvmpipe, every binary with an adapter required (the one skip is
the recipe's own allowed one). An injection that counted every draw as
quiet turned all three tests red (K95.27a: 3 uploads and 2 shrinks where
1 and 0 were wanted). **The RTX 4070 leg is owed** with T95.21's: the
NVIDIA driver and kernel module disagree until a reboot.

**Siblings.** The glyph and path atlases grow by doubling and never
shrink either. They are R8 (one byte a texel, a quarter of the image
atlas's cost at one edge), grow only when one frame's glyphs or path
tiles do not fit an empty atlas, and were not shown to keep a transient
peak; not filed. The software canvas's `ImageStore` keeps decoded images
by id, which is the application's set, not a peak.

## T95.21 — R-i-gpu-1, -2: the fragment's position and the image's texel

**The claim.** `shader.wgsl`'s `fs` evaluates every shape at `in.p`, a
varying interpolated from the quad's corners, and the RTX 4070's
rasteriser snaps those corners to its sub-pixel grid, so `p` sits off the
pixel centre by up to about 1/512 px. At a hard threshold that flips a
decision: a shadow's `d < -1` discard (R-i-gpu-2), and a nearest-sampled
image's texel column, read from outside its atlas slot at an edge
(R-i-gpu-1) or shifted by one across the whole image (R-i-gpu-2's image
half). The software canvas evaluates at exact pixel centres.

**Red first, on both adapters** (`tests/parity.rs`,
`images_and_shadows_at_fractional_rects_agree_across_the_backends`, with
`KNOWN_RED` emptied; pixels over 2 levels, the worst channel):

| case | RTX 4070 (Vulkan, discrete) | llvmpipe (lavapipe, `just gpu`'s Vulkan-only build) |
|---|---|---|
| an image's edge column in its second slot (R-i-gpu-1) | **21 px, worst 171** | 0 px, worst 1 |
| a ramp at x 10.5005 (R-i-gpu-2, image half) | **128 px, worst 111** | **8 px, worst 111** |
| a shadow at y 40.49924 (R-i-gpu-2) | **14 px, worst 76** | 0 px, worst 2 |

**The arm** for the cost half is `examples/gpu_costs.rs precision`: a
1080p frame of every fragment kind the shapes pipeline has (96 cells of a
shadow, a rounded rect, a border, a gradient, a line, an image at a
fractional origin and a text run; one LIQUID panel; 674 commands), its
**GPU time read from timestamps** written on the same queue before and
after the frame's submission, so the figure is the device's and does not
move with the CPU's load. A run is the median of 21 frames. The sides are
separate builds of the same binary, since the shader is compiled in: the
base, **two placement controls** (the base with an inert change in `fs`:
a dead `discard` branch before the `switch`, and a dead store after the
image arm's sample), and the fix. The four binaries are run one run at a
time, interleaved, eight runs each, on the RTX 4070.

**The kill rule**, written before the fix:

- **K95.21a** fires if `just gpu-parity`'s per-row or per-column count
  moves on any leg that draws no image (`minimal`, `paintbox`,
  `vectortext`: total, worst row and worst column all 0 at the base, on
  the RTX 4070 under Xephyr `:73`), or if any non-image region of
  `tests/parity.rs`'s frame moves from its baseline (all 0, both classes).
- **K95.21b** fires if the fix's eight run medians lie **outside** the
  envelope of the base's and both controls' runs, on the slower side (its
  fastest run slower than the slowest run of all three). Inside the
  envelope, or faster, does not fire.

If either fires, the findings close `measured` with these figures and the
patch is kept under `target/review-probes/m95d-T95.21/`.

**Verdict: both fixed, neither kill rule fired.** `c548d80a` (R-i-gpu-2)
takes `p` from `@builtin(position)`, the exact centre; `a187a56c`
(R-i-gpu-1) gives an image the one-pixel skirt, reads its texel by index
from the slot with a discard outside the image, and floors the canvas's
index where it truncated.

| case | RTX 4070 before | after `c548d80a` | after `a187a56c` | llvmpipe before / after |
|---|---|---|---|---|
| an image's edge column in its second slot | 21 px, worst 171 | 0, worst 1 | 0, worst 1 | 0 / 0 |
| a quarter-size image at x 70.99 in its second slot (added) | | | 0, worst 1 | – / 0 |
| a ramp at x 10.5005 | 128 px, worst 111 | 8 px, worst 111 | 0, worst 1 | 8 px, worst 111 / 0 |
| a shadow at y 40.49924 | 14 px, worst 76 | 0, worst 2 | 0, worst 2 | 0 / 0 |

The ramp's 8 px after the first fix were column 26 on both adapters: its
centre lies inside the rect, the canvas drew it, and the snapped quad
excluded it.

- **K95.21a holds.** `just gpu-parity` on the RTX 4070 under `:73`:
  `minimal`, `paintbox` and `vectortext` read total 0, worst row 0, worst
  column 0 (worst channel delta 1, 3, 3), as at the base. Every region
  of `tests/parity.rs`'s frame reads 0 over 8 on both classes.
- **K95.21b holds.** GPU timestamps, microseconds, each run the median of
  21 frames, eight runs a side interleaved a run at a time
  (`target/review-probes/m95d-T95.21/k95.21b-session*.txt`):

  | session | base | control A | control B | fix | fires? |
  |---|---|---|---|---|---|
  | 1 | 359.42 (358.40..364.54) | 360.45 (357.38..365.57) | 359.42 (355.33..363.52) | 359.42 (355.33..361.47) | no: 355.33 under the envelope's 365.57 |
  | 2 | 360.45 (358.40..363.52) | 363.01 (361.47..458.75) | 360.45 (359.42..363.52) | 360.45 (358.40..362.50) | no: 358.40 under 363.52 without control A's one outlier |

  The timestamp period quantises a run to about 1.02 us; the fix's median
  equals the base's in both sessions. Control A's 458.75 is one run of
  sixteen; the verdict does not rest on it.

