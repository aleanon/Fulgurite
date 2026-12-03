# Costs with kill rules — M95d (T95.22–T95.27)

> **Each section's arm, bound and kill rule was committed before its fix
> was built**, from `docs/plan-review-fixes-7536906f.md` §2 (M95d) and the
> findings in `docs/results-review-7536906f.md` §4. The verdict is appended
> under each, with its figures. T95.21 (the GPU precision fixes) is not
> here: it waits for the reference GPU's driver.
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
