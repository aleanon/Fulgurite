# Results: `.lss` stylesheets, parsed at compile time (M61)

`docs/plan-lss.md` owns the decisions; this document owns the numbers.
Every figure below is cited, not restated, by the plan, the rustdoc and
the book.

## The kill rules — written before the build (`docs/plan-lss.md` §5)

| | Rule | Measured | Verdict |
|---|---|---|---|
| **K1** | the firmwares' `.text` and `.rodata`, byte for byte, with the sheet authored by `include_lss!` against the hand-written one | **0 bytes** apart in all four firmwares | **holds** |
| **K2** | `include_lss!` adds under 100 ms to a warm incremental build of the invoking crate, 8 runs a side under `just bench-lock` | tally **+9 ms**, showcase **+44 ms** (was +94 ms before the one-pass tree check); **+25 / +70 ms** since M91/T91.42's row-template names (below) | **holds** |
| **K3** | a release build without `reload` links no `fulgurite_lss` symbol | **0** symbols; **63** with `reload` | **holds** |

## K1 — zero bytes

`scripts/check_lss_parity.sh`, in `just firmware` (so `just test`). The
firmwares are linked twice: `SHEET` as the hand-written slice in
`fixtures/embedded/src/lib.rs`, and as `fixtures/embedded/src/sheet.lss`
through `include_lss!` (`FULGURITE_SHEET=lss`). Bytes of each section are
compared, not sizes.

| firmware | `.text` hand / lss | `.rodata` hand / lss | |
|---|---:|---:|---|
| `firmware` | 28,020 / 28,020 | 12,848 / 12,848 | identical |
| `firmware_interactive` | 57,198 / 57,198 | 21,282 / 21,282 | identical |
| `firmware_bind` | 31,620 / 31,620 | 13,424 / 13,424 | identical |
| `firmware_cascade` | 30,248 / 30,248 | 13,840 / 13,840 | identical |

Measured 2026-09-28 at T61.3 and re-run at every task since. The two
that do not read `SHEET` are the comparison's control: they must be
identical whatever the sheet is, and they are only because the switch is
a `cfg` from `build.rs`, not a cargo feature — a feature moved 780
`.text` bytes of functions the sheet never touches (`docs/plan-lss.md`,
"What building found").

**What K1 can see**, from its injections: the macro's stub (an empty
sheet) at −396 B `.rodata` in the two firmwares that cascade; the rules
emitted in reverse order at **0 B of size difference and different
bytes** — which is the case for comparing bytes.

## K2 — build time

`scripts/lss_build_cost.sh`, run as `just bench-lock
./scripts/lss_build_cost.sh 8`; a measurement, not a gate. Each arm is
built 8 times after a `touch`, the arms interleaved:

- **hand** — every `include_lss!(..)` replaced by the rules it expands
  to, written out. What K2 compares with.
- **const** — the same plus everything else the macro emits: the tree
  checks and the tracking `include_bytes!`.
- **macro** — the source as committed.

The written-out arms are cut from the macro's own expansion
(`-Zunpretty=expanded`), so no arm is a hand copy.

2026-09-28, quiet (load 3.35 before, 2.80 after; bound 8):

| crate | hand | const | macro | `include_lss!` adds | of which checks | of which the macro |
|---|---:|---:|---:|---:|---:|---:|
| tally (3 invocations, 30 checks) | 416 ms (376–432) | 435 ms (380–499) | 426 ms (387–468) | **+9 ms** | +18 | −10 |
| showcase (1, 49 rules, 42 checks) | 904 ms (868–933) | 936 ms (914–1021) | 949 ms (911–1001) | **+44 ms** | +31 | +14 |

The tally's delta is inside every arm's spread: a warm rebuild of the
tally cannot tell the two authorings apart. The showcase's is not, and it
is the tree checks' cost, not the parser's.

### The first measurement tripped nearly all of the budget

The same script at T61.4's first cut — one `count_wid(TABLE, id) > 0`
assertion per id, each walking the whole table in `const` evaluation:

| crate | hand | const | macro | adds | checks | macro |
|---|---:|---:|---:|---:|---:|---:|
| tally | 407 ms (388–446) | 409 ms (397–481) | 408 ms (382–441) | +2 ms | +2 | −0 |
| showcase | 910 ms (876–959) | 998 ms (978–1035) | 1,004 ms (983–1037) | **+94 ms** | **+88** | +6 |

+94 ms against a 100 ms bound, 88 of it the 42 assertions over the
showcase's table. The fix walks the table **once**, into the list of the
tree's ids (`style::wids_of`) and classes (`style::classes_of`), and each
assertion reads the short list (`style::names_contain`): **88 → 31 ms**.
Every per-name message is kept. A first attempt at K2 that removed the
rules along with the macro read +104 ms for the showcase, which is why
the arms are cut from the expansion: that number charged the macro for
compiling rules a hand-written sheet compiles too.

### Re-measured for M91/T91.42 — row-template names (2026-10-15)

T91.42 (`docs/plan-review-fixes-26ff183.md`, R-macros-4) made every tree
check also ask `Widget::ARENA_NAMES`, so a name only a `Repeat`'s or a
`List`'s row template carries is accepted. Both sides measured in one
session, the parent `cd4109a` in a worktree and `654b278` in place, same
script, 8 runs a side (load 2.4–3.3, bench-lock "quiet"):

| crate | at `cd4109a` adds | at `654b278` adds | of which checks, before → after |
|---|---:|---:|---:|
| tally (30 checks) | +22 ms | +25 ms | −10 → +22 ms |
| showcase (57 → 58 checks) | +37 ms | **+70 ms** | +45 → +73 ms |

**K2 holds**, at +70 ms of 100. The showcase's rise, about 30 ms, is
T91.42's: referencing `<Screen as Widget>::ARENA_NAMES` makes rustc
evaluate that const, and with it the `ARENA_NAMES` of every widget type
in the tree, once per crate — whether or not a name needs it, because a
`const` body evaluates the consts it names before it runs. The tally's
change is inside its arms' spreads. The margin is now 30 ms; a grammar
that adds checks (M62) re-measures here. The absolute times are higher
than M61's table because the showcase has grown since (57 checks, not
42).

**K1 holds**: the four firmwares are byte-identical between the two
authorings at `654b278` (`firmware_interactive` `.text` 64,740 B both
sides), and `just firmware-delta cd4109a` reads −4 B of `.text` on three
firmwares and +0 B of `.rodata` everywhere: `ARENA_NAMES` is a `const`
only `include_lss!`'s assertions read, so nothing of it links.

## K3 — nothing in a release window

`scripts/check_lss_release.sh`, in `just release-window-shape`
(`check-extra`). The tally — the first program that styles itself from a
`.lss` — built in release twice, counting symbols whose demangled name
contains `fulgurite_lss`:

| build | symbols | `.text` |
|---|---:|---:|
| release, no `reload` | **0** (bound 0) | 3,272,886 B |
| release, `fulgurite-winit/reload` | 63 (bound > 0) | 3,398,102 B |

The reader is compiled into the shell unconditionally and reached only
through `Program::live_lss`, which the window calls under its own
`cfg(any(debug_assertions, feature = "reload"))`; the linker drops the
rest. Injection: the window calls `live_lss()` unconditionally — 63
symbols in the no-`reload` build, and **+96,880 B of `.text`**, which is
what the reader costs a window that links it.

## The pilot — the tally's frames

`examples/counter-window/app.lss` replaces the hand-written
`stylesheet_for`. `FULGURITE_SHOT` at counts −3, 0 and 7, against shots taken
before the migration (686,415 B each):

| count | debug window (file read live) | release window (compiled in) |
|---:|---|---|
| −3 | byte-identical | byte-identical |
| 0 | byte-identical | byte-identical |
| 7 | byte-identical | byte-identical |

In `just test`, `the_lss_frames_are_the_hand_written_frames` renders the
same three counts headlessly from the compiled sheet, the live one and
the hand-written one: 0 px apart of 228,800. Injection: `pos` and `neg`
swapped in `app.lss` — 6,768 px apart at −3, 3,994 at 7, 0 at 0.

Non-test `app.rs`: 249 → 209 lines, plus `app.lss` at 80 (most of it the
header that says where it differs from Lumen's, and why).

## M62 — the baselines (T62.0, 2026-11-23)

`docs/plan-lss-selectors.md` owns M62's kill rules (§5, as §7.2 re-scoped
them); this section owns their baselines, taken at `235c84bd` (M93 closed
at `194263d4`; the code is `2839cacd`'s, plus the arms). **Every timing
below was taken LOADED or near it**: other agents were building
throughout, and the machine never went under a 1-minute load of 5. Each
row says its load. The cascade and hover rows are on the thread's CPU
clock, which preemption does not move; K2 is a wall-clock build time and
is the most exposed.

### K62.1 and K62.2 — `benches --bin cascade`, the `k62.*` rows

`bench_cpu` (`CLOCK_THREAD_CPUTIME_ID`), 21 blocks of about 950 calls,
the median of each invocation; eight invocations under `just bench-lock`
(load 7.8 before, 7.3 after; per-row loads 4.9 to 8.0). ns per cascade,
min / median / max of the eight medians:

| row | tree | sheet | min | median | max |
|---|---|---|---:|---:|---:|
| `k62.1 Ten10 2 Kind` | Ten10 (no ids, no classes) | 2 `Kind` | 15,330.4 | **15,620.4** | 18,563.4 |
| `k62.1 Ten10 showcase-shaped` | Ten10 | 24 `Id` + 3 `Kind` | 19,665.8 | **20,239.9** | 21,511.1 |
| `k62.1 Named10 6 simple` | Named10 | 2 `Id`, 2 `Class`, 2 `Kind` | 28,083.1 | **28,609.8** | 28,884.6 |
| `k62.2 Named10 111 simple` | Named10 | 90 `Id`, 16 `Class`, 5 `Kind` | 124,693.3 | **125,750.2** | 126,852.3 |

`Named10` is Ten10's shape node for node (901 nodes) with ids and
classes: 580 nodes carry an id (64%; the showcase's table is 189 of 293,
65%) and 740 a class (the showcase has 9 classed nodes; denser on
purpose, so a class part is tested and not skipped). The six-rule sheet's
rules each match nodes (370, 40, 160, 50, 160 and 10 of 901); of the 111,
34 match, for 2,308 (node, rule) matches — the other 77 name ids and
classes the tree lacks, as a real sheet styles screens that are not
showing. The bench prints both, so an arm whose rules match nothing is
visible.

**What the arm can see** (injection, `235c84bd`'s commit body): 64
`black_box` per `Id`/`Class` test in `style::matches` moves the Named10
rows +40% and 3.8x and the two Ten10 rows +9% and +10%, because a Ten10
node skips those levels. Eight `black_box` moved the 111-rule row +9% and
left the six-rule row inside its spread: that row resolves about a 10%
change.

### K62.3 — the showcase's hover frame (`showcase`, `mod k62_hover`)

The Button demo, the pointer moving between `#d_button_a` and
`#d_button_b`, whole pump time on the CPU clock, the two arms interleaved
round by round (8 rounds of 200 frames, median per round, three
invocations under `just bench-lock`, load 7.1 to 7.4). Both arms are one
binary, so they share the core's `transitions` setting, which
`fulgurite-shell` enables: the shade blends in both. µs per frame:

| arm | invocation 1 | 2 | 3 |
|---|---:|---:|---:|
| `hover-dim` (today: a paint-time dim) | 2.30 | 2.28 | 2.35 |
| `re-cascade` (proxy: `cascade_wid_with` on both buttons against the 130-rule sheet plus a recolouring rule, and `Host::invalidate`) | 4.57 | 4.48 | 4.57 |
| ratio of medians (bound 1.5) | **1.99** | **1.97** | **1.95** |

**A proxy, not a firing**: `:hovered` does not exist yet, and K62.3 is
judged at T62.7 on the path it builds. What the proxy says is that the
naive mechanism — a scoped re-cascade of each node whose hover changed,
against the whole sheet — costs about one hover frame again on this
sheet, so T62.7 should expect §2.3's fallback (colour-only state rules
lower to the paint-time dims) unless its re-cascade walks only the
sheet's state rules.

### K2 — build time, at M62's start

`just bench-lock ./scripts/lss_build_cost.sh 8`, LOADED (load 8.9
before, 8.0 after):

| crate | hand | const | macro | `include_lss!` adds | of which checks | of which the macro |
|---|---:|---:|---:|---:|---:|---:|
| tally (30 checks) | 576 ms (502–640) | 545 ms (512–616) | 549 ms (523–583) | −28 ms | −32 | +4 |
| showcase (58 checks) | 1,584 ms (1,534–1,669) | 1,651 ms (1,588–1,755) | 1,645 ms (1,613–1,693) | **+60 ms** | +66 | −6 |

**K2 holds at +60 ms of 100**, so T62.5–T62.7's added checks have about
40 ms between them on the showcase (T91.42 read +70, quiet; this is a
loaded reading inside that one's spread). The tally's delta is inside
every arm's spread. Absolute times are about 1.7x T91.42's: the load.

### The firmwares and the stack, at M62's start

`just firmware-delta 2839cacd print`, the `size` profile (D15), the work
tree at `235c84bd` (its changes touch no firmware): B, identical on both
sides.

| firmware | `.text` | `.rodata` |
|---|---:|---:|
| `firmware` | 16,978 | 11,476 |
| `firmware_interactive` | 35,208 | 14,112 |
| `firmware_bind` | 21,356 | 12,152 |
| `firmware_cascade` | 19,072 | 12,292 |
| `firmware_timer` | 20,684 | 11,736 |
| `firmware_partial` | 37,896 | 12,456 |

`just stack`, `size` profile: cold frame 1,288 B, warm 1,120, typed char
820, bound update 576, timer session 1,440, band walk 1,256, partial
update 2,200 / 2,312 (bound 4,096 each); the depth sweep 1,216 / 1,504 /
1,792 / 2,016 B at depths 3 to 6. Each Part B task reads both against
these (§7.2 item 4).

## M62/T62.5 — compound selectors, and the sheet's order (2026-11-23)

`docs/lss-selectors-decision.md` §1 is the design (O4: the sheet is in
ascending specificity, and the cascade walks it once per node). Figures
are against the baselines above, read again beside the change rather than
quoted, because the machine was loaded throughout (**LOADED**: 1-minute
load 1.7 to 4.4 during the timing below, 2 to 13 around it).

### K62.1 — the simple sheets, interleaved with the parent

The parent (`a9682c4c`) and the work tree built side by side, the two
`benches --bin cascade` binaries run in turn eight times each under
`just bench-lock`, each row `bench_cpu`'s median (thread CPU clock). ns per
cascade, min / median / max of the eight medians:

| row | parent | T62.5 | median ratio |
|---|---:|---:|---:|
| `k62.1 Ten10 2 Kind` | 14,905.0 / 15,091.9 / 15,306.1 | 13,194.0 / 13,521.8 / 13,877.6 | 0.90 |
| `k62.1 Ten10 showcase-shaped` | 18,668.0 / 18,744.7 / 19,082.9 | 16,316.8 / 16,556.6 / 17,180.8 | 0.88 |
| `k62.1 Named10 6 simple` | 26,141.0 / 26,394.7 / 26,996.4 | 20,394.3 / 20,503.3 / 20,678.7 | 0.78 |
| `k62.2 Named10 111 simple` | 120,775.2 / 121,080.9 / 121,580.1 | 102,653.6 / 102,898.5 / 103,379.9 | 0.85 |

**K62.1 holds**: every simple sheet is faster, outside the parent's
spread on the fast side, which the rule does not forbid (it reads
one-sided as a stop, as K82c was read). The probe's ×0.78–0.84 is
reproduced.

**The first build fired it, on the 111-rule row.** With the class skip
tested per rule for every node — `needs() & lacks == 0`, a byte test —
`k62.2 Named10 111 simple` read 141,727.5 ns against the parent's
121,248.1 (×1.17, eight a side; the parent's max 121,614.8 under the new
minimum 141,157.0), while the three `k62.1` rows read ×0.89–0.96. The
fallback K62.1 names (a fast path for simple sheets) did not need taking:
the cost was the test itself, paid on every rule for the 740 classed
nodes that can never fail it. Two changes, each measured on its own
build, interleaved with the parent:

- skip the test for a node that has classes: the 111-rule row 142.3 →
  101.5–101.9 µs, but `Ten10 showcase-shaped` 18.7 → 20.3–21.2 µs (its
  nodes have no classes, so they still paid the test);
- and skip it for every node when no rule in the sheet needs a class, as
  the tier loop skipped an empty `Class` level: the table above.

`#[inline(always)]` on the matcher and the test changed nothing (142.3,
142.4), and the inner walk not forced inline read 159.9–160.3 µs.

### K4 — the firmwares

`just firmware-delta a9682c4c`, `size` profile (D15), B:

| firmware | `.text` | `.rodata` |
|---|---:|---:|
| `firmware_interactive` | 35,104 → 35,300 (**+196**, bound 550) | 14,100 → 14,100 (+0) |
| `firmware_cascade` | 18,984 → 19,154 (+170) | 12,280 → 12,280 (+0) |
| the other four | +0 | +0 |

The probe predicted +132 B for O4 with the compound matcher. The first
build read +34 / +26; the class-skip changes above are the rest. The
order check (`Stylesheet::new`) is evaluated in the firmwares' `const`
sheet and links nothing: `.rodata` did not move, and K1's parity holds
(`fixtures/embedded`'s `SHEET` is a `const Stylesheet` both ways).

### K2 — build time

`just bench-lock ./scripts/lss_build_cost.sh 8` at `fb0e7b5c`, LOADED
(load 7.45 before, 7.35 after):

| crate | hand | const | macro | `include_lss!` adds | of which checks | of which the macro |
|---|---:|---:|---:|---:|---:|---:|
| tally (30 checks) | 536 ms (502–568) | 538 ms (491–635) | 544 ms (506–636) | +8 ms | +2 | +6 |
| showcase (58 checks) | 1,556 ms (1,497–1,615) | 1,602 ms (1,556–1,711) | 1,603 ms (1,566–1,638) | **+47 ms** | +46 | +0 |

**K2 holds** at +47 ms of 100, inside the M62-start reading's +60 and its
spread: the showcase's sheet has no compound, so the per-part loop adds
no assertion, and the order assert the expansion now carries
(`Stylesheet::new` over the emitted rules, once per `include_lss!`) is
not visible at this resolution. The co-occurrence check the design record
allowed if K2 had margin was not added: it needs a table walk per
compound in `const` evaluation, the showcase has no compound to price it
on, and `W1010` reports the case.

### The stack

`just stack`, `size` profile: every row identical to the baseline above
(cold frame 1,288 B ... partial update 2,200 / 2,312; the sweep 1,216 /
1,504 / 1,792 / 2,016). As the design record's §5 item 1 says, `fwq`'s
measured frames cascade no sheet, so this reading cannot move for T62.5;
T62.6 gives it one.

## M62/T62.6 — combinators (2026-11-23)

`docs/lss-selectors-decision.md` §2 is the design: option (a), the arena
cascade handed its owner's position. **LOADED** throughout (1-minute load
1.4 to 2.4 during the timing below, up to 11 around it).

### K62.2 — the descendant twin, against its simple sheet

`k62.2 Named10 111 descendant` is `k62.2 Named10 111 simple` with each of
its 34 matching rules behind a descendant step that holds on every node
it matched (`.block #name`, `Named10 #b0`, …); the two style `Named10`
identically (`the_descendant_twin_styles_as_the_simple_sheet`). Eight
invocations under `just bench-lock`, interleaved with T62.5's binary
(`8073ae84`), ns per cascade, min / median / max:

| row | T62.5 | T62.6 | median ratio |
|---|---:|---:|---:|
| `k62.1 Ten10 2 Kind` | 13,059.6 / 13,367.6 / 16,588.5 | 13,886.7 / 14,188.5 / 14,520.6 | 1.06 |
| `k62.1 Ten10 showcase-shaped` | 16,370.5 / 16,528.7 / 19,172.2 | 16,624.6 / 16,741.5 / 17,096.6 | 1.01 |
| `k62.1 Named10 6 simple` | 20,559.4 / 20,860.7 / 21,075.6 | 22,021.2 / 22,244.0 / 22,470.7 | 1.07 |
| `k62.2 Named10 111 simple` | 102,206.0 / 103,054.9 / 103,780.3 | 104,671.1 / 105,789.1 / 107,349.0 | 1.03 |
| `k62.2 Named10 111 descendant` | — | 179,288.3 / 180,276.4 / 182,103.6 | |

**K62.2 holds: ×1.70** (descendant over simple, same binary; per
invocation 1.68–1.72), against a bound of 2. The probe read ×1.42–1.49 on
its own tree.

**K62.1 still holds** against its baseline (T62.0's, read beside T62.5's
parent above): every simple row is under the parent's (×0.84, ×0.89,
×0.94, ×0.87). T62.6 itself costs the simple rows +1–7% over T62.5: the
matcher now takes the node's position, for a chain to walk up from.

**Three shapes were measured before this one**, because the first read
K62.2 near its bound (the first eight runs a side, the others two):

| shape | `111 simple` | `111 descendant` | ratio |
|---|---:|---:|---:|
| the position passed by value, the subject and walk in one call | 118.6 µs | 221.3 µs | 1.87 |
| by reference, the subject and walk in one call | 107.1–107.7 µs | 211.4 µs | 1.97 |
| by reference, one out-of-line call for subject and walk, the walk skipped for a chainless compound | 99.3 µs | 196.1–196.7 µs | 1.98 |
| by reference, the subject's test out of line and the walk a second call (shipped) | 106.4–107.4 µs | 180.7–181.7 µs | 1.70 |

The simple row moves by ±8% between these builds although none of them
changes a line it runs: code placement, the effect M26's Phase D found
between two call sites. The ratio is the reading; the table above is its
interleaved form.

### K4 — the firmwares

`just firmware-delta 8073ae84`, `size` profile, B:

| firmware | `.text` | `.rodata` |
|---|---:|---:|
| `firmware_interactive` | 35,300 → 35,760 (**+460**, bound 550) | +0 |
| `firmware_cascade` | 19,154 → 19,622 (+468) | +0 |
| the other four | +0 | +0 |

The probe predicted +224 B. The symbol table says where it went, and
none of it is the outliner's noise (`llvm-nm -S`, the two
`firmware_interactive` images): `steps_match` +144, `Pos::parent` +90,
`Pos::holds` +74, `matches` +56 net, the inlined cascade loop in `_start`
+84, `steps_from` +12; the outlined fragments net 0 and `Patch::apply_to`
and `needs` only moved between instances. The no-`alloc` firmwares have
no arenas, but the matcher cannot know an owner is never there, so the
walk's arm for one is linked.

### K2 — build time

`just bench-lock ./scripts/lss_build_cost.sh 8` at `868e9ccb`, twice,
LOADED (load 4.6 → 9.1, then 8.4 → 4.3):

| crate | run | hand | const | macro | `include_lss!` adds | checks | the macro |
|---|---|---:|---:|---:|---:|---:|---:|
| tally | 1 | 541 ms (478–610) | 526 ms (494–551) | 548 ms (497–649) | +6 ms | −16 | +22 |
| tally | 2 | 561 ms (531–632) | 582 ms (509–674) | 602 ms (516–642) | +42 ms | +22 | +20 |
| showcase | 1 | 1,566 ms (1,501–1,610) | 1,616 ms (1,561–1,660) | 1,658 ms (1,573–1,717) | **+92 ms** | +49 | +43 |
| showcase | 2 | 1,596 ms (1,484–1,685) | 1,658 ms (1,562–1,765) | 1,669 ms (1,607–1,782) | **+74 ms** | +62 | +11 |

**K2 holds, on a thinner margin than it reads.** Neither sheet has a
combinator, so T62.6 adds no assertion to either (the showcase's 58, the
tally's 30, as at T62.5), and the per-step loop in the macro walks empty
step lists. The difference from T62.5's +47 is the arm's spread under
load — the macro's own share moved 0 → 43 → 11 ms between three runs of
the same expansion — but two readings at +74 and +92 leave the bound
close enough that a quiet re-read is owed before T62.7 adds its
state-subject checks (§6 of the record).

### The stack

`fwq` now cascades the device tree by `DeviceUi * button` (two descendant
steps), and `just stack` holds `stack: cascade, a chain sheet` to the
budget: **616 B** of 4,096, the rule landing on the 2 buttons it should.
With a 512 B local injected into the walk it read 1,656 B (+1,040, two
levels of recursion), and the other rows did not move, which is why the
line was needed. Every other row is identical to the baseline.

## M62/T62.7a — input states (2026-11-23)

`docs/lss-selectors-decision.md` §3.3 is the design, as amended at
`a9682c4c` (`:hovered` is the hit node and every ancestor) and as its
"Built" paragraph records. **LOADED** throughout: the 1-minute load was
1.8 at the first reading below and 3 to 17 after it, other agents
building. Every timing is on the thread's CPU clock.

### K62.3 — the showcase's hover frame, on the real path

`mod k62_hover`'s second arm is no longer T62.0's proxy: the host's sheet
is the program's plus `#d_button_a:hovered` and `#d_button_b:hovered`
rules that recolour the button, every timed move leaves one and enters
the other, and the arm asserts the two re-cascaded roots per move and the
colour. µs per frame, the medians of three invocations under `just
bench-lock` (8 rounds of 200, interleaved; load 4.1):

| arm | 1 | 2 | 3 |
|---|---:|---:|---:|
| `hover-dim` | 2.26 | 2.24 | 2.25 |
| `:hovered` | 2.98 | 2.97 | 2.99 |
| ratio (bound 1.5) | **1.32** | **1.32** | **1.33** |

**K62.3 holds at ×1.32. It fired on the first build, at ×2.00**, which is
the proxy's ×1.97 again. A probe in the same binary (since removed) timed
`style::restyle_states` alone for one such move: 2,276 ns, against a
whole hover frame of 2,250. Three changes, each read on its own build,
ratio of the medians:

| build | `restyle_states` per move | `Stylesheet::new`, 132 rules | K62.3 |
|---|---:|---:|---:|
| first | 2,276 ns | 240 ns | 2.00 |
| `Patch::needs_repair` asked when the sheet is built, not on every cascade call | 1,804 ns (of which the sheet's walk, below) | 793 ns | 1.84 |
| the shell's sheet in a `SheetBuf`, so `Hooks::sheet` walks nothing | 1,127 ns | — | 1.51 |
| one preparation of the sheet shared by every root | 767–787 ns | — | 1.29–1.32 |

`cascade_range` had asked every rule `needs_repair` on every call — about
5 ns a rule, 0.7 µs of a one-node re-cascade on this sheet — and the host
re-built its `Stylesheet` (the order walk) each time the driver asked for
it. Both moved to when the sheet is set. The fallback (colour-only state
rules lowered to paint-time dims) was not taken.

**The debug cost, printed and not judged** (§3.3): the same arms in a
debug build read 19.5 µs (`hover-dim`) and 362.6 µs (`:hovered`), ×18.6 —
`restyle_states`' witness, a full cascade of the 293-node table under the
new interaction, on every move.

### K62.1 and K62.2 — `benches --bin cascade`, interleaved with the parent

The parent (`a099bc8d`, built from `git archive` in a scratch directory)
and the work tree, run in turn eight times each under `just bench-lock`
(load 3.2 to 10.2), ns per cascade, min / median / max of the eight
medians:

| row | parent | T62.7a | ratio |
|---|---:|---:|---:|
| `k62.1 Ten10 2 Kind` | 14,123.0 / 14,441.2 / 14,745.6 | 14,030.8 / 14,290.5 / 14,523.7 | 0.99 |
| `k62.1 Ten10 showcase-shaped` | 16,556.7 / 16,641.2 / 16,795.4 | 16,151.3 / 16,396.7 / 16,520.1 | 0.99 |
| `k62.1 Named10 6 simple` | 21,970.6 / 22,125.7 / 22,356.6 | 21,032.1 / 21,387.3 / 21,820.3 | 0.97 |
| `k62.2 Named10 111 simple` | 104,692.5 / 105,179.3 / 106,902.8 | 102,012.5 / 102,728.3 / 103,087.3 | 0.98 |
| `k62.2 Named10 111 descendant` | 180,175.4 / 180,956.4 / 181,736.3 | 182,234.9 / 183,903.2 / 184,627.0 | 1.02 |

**K62.1 holds**, every simple row at or under the parent's, and so under
T62.0's baseline. **K62.2 reads ×1.79** (descendant over simple, same
binary; T62.6 read ×1.70), against 2: the descendant row +2% and the
simple row −2%, the ±8% code placement T62.6 recorded between builds that
do not change a line either runs.

### K4 — the firmwares

`just firmware-delta a099bc8d`, `size` profile, B:

| firmware | `.text` | `.rodata` |
|---|---:|---:|
| `firmware_interactive` | 35,760 → 35,434 (**−326**, bound 550) | 14,100 → 14,128 (**+28**) |
| `firmware_cascade` | 19,622 → 19,268 (−354) | 12,280 → 12,308 (+28) |
| the other four | +0 | +0 |

By symbol (`llvm-nm -S`, the two `firmware_interactive` images, read on
the build before `Interaction` shrank): `_start` −460, the cascade's per-call repair walk gone now that
the `const` sheet answers at compile time; `compound_matches` +132, the
state arm. **`.rodata` is not +0**, which T62.5 and T62.6 were: that
build read +40 B, and shrinking `Interaction` from 28 B (three
`Option<u32>`) to 16 B (`u32::MAX` for none) took 12 of it, so 16 B is the
`Interaction::NONE` constant the firmware's `cascade_deep_with` is handed.
The other 12 B are not attributed. K1's parity is unaffected: both of its
sides call the same entry.

### K2 — build time

`just bench-lock ./scripts/lss_build_cost.sh 8`, before the change (at
`a099bc8d`, load 1.78 before, 6.14 after — the builds raise it) and after
it (load 6.3 → 7.7):

| crate | before | after |
|---|---:|---:|
| tally (30 checks) | +0 ms (checks +20, the macro −20) | +25 ms (checks −7, the macro +32) |
| showcase (58 checks) | +68 ms (checks +86, the macro −17) | **+78 ms** (checks +58, the macro +20) |

**K2 holds.** Neither sheet has a state rule, so T62.7a adds no assertion
to either (the counts are unchanged); the movement is the arm's spread,
which T62.6's two loaded runs put at +74 to +92.

### The stack

`just stack`, `size` profile: `stack: cascade, a chain sheet` 616 → **648
B** of 4,096 (the matcher's position carries the interaction, one pointer
more per level of the walk); every other row unchanged.

## M62/T62.7b — widget states (2026-11-23)

`docs/lss-selectors-decision.md` §3.3, "Built 2026-11-23 (T62.7b)", is the
design. **LOADED** throughout: the 1-minute load was 3.5 to 9.9, other
agents building. Parent `c87b652f`.

### K62.1 and K62.2 — `benches --bin cascade`, interleaved with the parent

The parent, built from `git archive c87b652f` in a scratch directory, and
the work tree, run in turn eight times each under `just bench-lock` (load
5.8 before, 9.6 after), ns per cascade, min / median / max of the eight
medians:

| row | parent | T62.7b | ratio |
|---|---:|---:|---:|
| `k62.1 Ten10 2 Kind` | 14,053.5 / 14,091.3 / 14,651.8 | 13,875.4 / 14,014.6 / 14,254.9 | 0.99 |
| `k62.1 Ten10 showcase-shaped` | 16,062.5 / 16,288.1 / 16,706.4 | 16,372.8 / 16,488.3 / 16,696.3 | 1.01 |
| `k62.1 Named10 6 simple` | 21,137.6 / 21,296.3 / 21,797.2 | 20,877.2 / 21,012.2 / 21,239.0 | 0.99 |
| `k62.2 Named10 111 simple` | 102,272.4 / 102,657.1 / 103,693.4 | 103,032.8 / 103,591.9 / 103,905.8 | 1.01 |
| `k62.2 Named10 111 descendant` | 183,662.0 / 184,187.9 / 184,870.2 | 180,698.7 / 181,193.8 / 182,039.8 | 0.98 |

**K62.1 holds**: every simple row's median is inside the parent's own
spread. The matcher's change is one branch in a state part's arm, which a
sheet with no state never reaches, and the `Interaction` it reads is
passed by reference. **K62.2 reads ×1.75** (descendant over simple, same
binary; T62.7a ×1.79), against 2.

### K4 — the firmwares

`just firmware-delta c87b652f`, `size` profile, B:

| firmware | `.text` | `.rodata` |
|---|---:|---:|
| `firmware_interactive` | 35,434 → 35,550 (**+116**, bound 550) | 14,128 → 14,180 (**+52**) |
| `firmware_cascade` | 19,268 → 19,344 (+76) | 12,308 → 12,316 (+8) |
| the other four | +0 | +0 |

**K4 holds.** The `.text` is the widget-state arm of `Interaction::holds`
(a binary search over the snapshot, which a firmware's is always empty);
16 B of `firmware_interactive`'s `.rodata` is `Interaction::NONE`, which
grew from 16 to 32 B with the snapshot's slice. The rest is not attributed:
`docs/lss-selectors-decision.md` §5 item 2 puts the outliner's noise at a
few hundred bytes. No firmware keeps a snapshot (they build without
`alloc`), and `Stylesheet::new` refuses a widget state there.

### K2 — build time

`just bench-lock ./scripts/lss_build_cost.sh 8`, before the change (load
4.1 → 8.0) and after it (load 9.9 → 7.1):

| crate | before | after |
|---|---:|---:|
| tally (30 checks) | +8 ms (checks +30, the macro −22) | −3 ms (checks +2, the macro −6) |
| showcase (58 checks) | +83 ms (checks +62, the macro +21) | **+46 ms** (checks +80, the macro −34) |

**K2 holds.** Neither sheet has a state rule, so the assertion counts are
unchanged and both movements are the arm's loaded spread (T62.6's two
loaded runs put the showcase at +74 to +92; this pair reads +83 and +46).

### The stack and the sizes

`just stack`, `size` profile: `stack: cascade, a chain sheet` 648 → **656
B** of 4,096; every row under its bound. `Style` 84 B and `NodeState` 88 B,
unchanged: the snapshot is the host's, not the node's.

### The counts the gates assert

What one change re-cascades, `Driver::last_widget_restyled`
(`fulgurite-shell/tests/state_rules.rs`, `Boundaries<16>`): a button
elsewhere checking a bound toggle, **1 root, 1 node**; a disclosure's
header opening it, **1 root, 3 nodes** (its subtree); an idle pump, 0.
With "re-cascade every watched node" injected, the core's count gate
(`tests/cascade_levels.rs`) fails on the first flip. The catalogue gate
(`fulgurite-widgets/tests/style_state_agrees.rs`) compares 133 emitted
nodes, 19 answering a widget state, 0 expanded as built and 13 opened (a
picker's trigger is the picker, so each picker counts twice).

**Not measured:** the per-pump cost of asking every watched node, which a
sheet with no widget state does not pay (the driver returns on
`Stylesheet::states`); no shipped sheet has one.

## M62 — the cascade firmware's delta, recovered (2026-11-23)

`just ci` at `a68e5181` failed `just firmware`: "cascade firmware: .text
19344 is 2366 B over the paint-only 16978, bound 2304 -- a stylesheet
costs more than the cascade (R12-F4)" (`scripts/check_text.sh`). Every task had run `just firmware-delta`, whose K4
bounds `firmware_interactive` only, and none ran this gate. The bytes are
recovered, not re-budgeted.

**Where they came from**, `firmware_cascade` `.text` on `size`, each
commit built by `scripts/firmware_delta.sh` (paint-only 16,978 B
throughout):

| commit | `.text` | delta (bound 2,304) |
|---|---:|---:|
| `194263d4` (M93's close, M62's base) | 19,072 | 2,094 |
| `0dee9abe` (T62.3) | 18,984 | 2,006 |
| `fb0e7b5c` (T62.5, compounds) | 19,154 | 2,176 |
| `3a25fb7b` (T62.6, combinators) | 19,622 | 2,644 |
| `f6d08701` (T62.7a, input states) | 19,268 | 2,290 |
| `a68e5181` (T62.7b, widget states) | 19,344 | **2,366** |
| after this change | **19,184** | **2,206** |

By symbol, `194263d4` against `a68e5181` (`nm -S`): the matcher's new
functions `compound_matches` +292, `steps_match` +136, `Pos::parent`
+104, `Pos::holds` +78, slice `contains` +54, the low-rule iterator +46,
`Selector::needs` +40, `matches` +50, `steps_from` +12, against `_start`
−592 (the one-walk cascade). T62.6 recorded that "the matcher cannot know
an owner is never there, so the walk's arm for one is linked"; T62.7b
that the snapshot's binary search is linked though a firmware's is always
empty.

**Two changes, each read on its own build:**

| change | `firmware_cascade` | `firmware_interactive` |
|---|---:|---:|
| the arena-owner hop in `Pos::parent` and the widget-state search in `Interaction::holds` compiled only with `alloc` (no arena and no snapshot exist below it; `Interaction::with_widgets` is `alloc`-only now, so nothing can lend one) | −96 | |
| `compound_matches` reads the node and its kind from the position it is handed, so `Pos::holds` is a call and not a second body | −64 | |
| both, `just firmware-delta f70290a6` | **−160** (19,344 → 19,184) | **−162** (35,550 → 35,388) |

The other four firmwares +0, `.rodata` +0 everywhere; K1's parity holds
(`check_lss_parity.sh`, every pair identical). `just stack`: `cascade, a
chain sheet` 656 → **608 B**.

**The kill rules, re-read** (LOADED: 1-minute load 3.5 → 2.9 over the
cascade runs, 4.7 over the hover runs). Only the second change reaches a
desktop build, and only a compound's arm. `benches --bin cascade`, the
parent `f70290a6` (built from `git archive`) and the work tree in turn,
eight times each under `just bench-lock`, ns per cascade, min / median /
max of the eight medians:

| row | parent | work | ratio |
|---|---:|---:|---:|
| `k62.1 Ten10 2 Kind` | 14,051.0 / 14,215.4 / 14,575.4 | 14,026.9 / 14,176.7 / 15,609.5 | 1.00 |
| `k62.1 Ten10 showcase-shaped` | 16,430.3 / 16,589.8 / 16,923.8 | 17,051.1 / 17,183.6 / 17,996.8 | 1.04 |
| `k62.1 Named10 6 simple` | 21,059.4 / 21,188.4 / 21,313.9 | 21,439.8 / 21,643.7 / 22,139.6 | 1.02 |
| `k62.2 Named10 111 simple` | 102,733.7 / 103,098.3 / 104,270.0 | 99,139.5 / 99,644.4 / 100,010.7 | 0.97 |
| `k62.2 Named10 111 descendant` | 179,772.6 / 181,212.9 / 182,463.5 | 183,251.1 / 183,692.1 / 189,336.0 | 1.01 |

**K62.1 holds** against its baseline (T62.0's, `7d58aad`: 15,620.4,
20,239.9 and 28,609.8): every simple row is under it. Two simple rows
moved +2% and +4% against the parent, and one −3%: a simple sheet never
calls `compound_matches`, so that is the code placement T62.6 put at
±8%. **K62.2 reads ×1.84** (T62.7b ×1.75), against 2. **K62.3 holds**,
`k62_3` three times: ×1.32, ×1.38, ×1.31 (T62.7a ×1.32), against 1.5.
