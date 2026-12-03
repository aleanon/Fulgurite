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
