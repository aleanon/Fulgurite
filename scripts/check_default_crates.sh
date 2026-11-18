#!/usr/bin/env bash
# check_default_crates.sh [BASE] -- the default window's crate count does
# not move (docs/plan-iced-roadmap.md K2; M84/T84.0(c),
# docs/plan-images-in-motion.md).
#
# K2's exact command,
#   cargo tree -p fulgurite-winit -e normal --prefix none \
#     | sed 's/ (\*)$//' | sort -u | wc -l
# run on the work tree and on BASE, both printed, and the difference
# bounded at 0. Without the `sed` step a `(*)` repeat counts twice, which
# is not K2's count.
#
# **Two clauses since M92/T92.20**, because that task took sixteen crates
# OUT of the default set (both decoration rasterisers and KMS), and a
# count that must not move reads a removal as a leak:
#
# 1. the count does not GROW (delta bound: at most 0);
# 2. no crate NAME is in the work tree's default graph that BASE's lacks
#    (bound 0), whatever the count did. A removal beside a leak nets to a
#    smaller count, which clause 1 alone would pass; and before this a
#    swap of one crate for another read "delta 0". Names, not versions: a
#    lock update is not a leak.
#
# A removal is printed, and passes.
#
# Why a comparison and not a number: a default-off feature (M84's `image`
# first, whose decoder links 0 symbols on or off, so K2's `nm` half
# cannot see it -- the index's recorded exception) leaks into the default
# set through a manifest edit, and the only thing that moves is this
# count. A hard-coded expected count would be the bare claim
# scripts/check_ci_claims.sh refuses, and would go stale on every honest
# lock update; the parent commit's count is the bound.
#
# BASE defaults to **`git merge-base HEAD main`** -- every commit since the
# work left `main`, so a leak committed anywhere in a milestone is
# compared with a tree that lacks it (M91/T91.53, R-scripts-gates-5).
# Until then a clean tree compared HEAD with HEAD^ only, and a leak one
# commit before the tip read delta 0 against a parent that already had
# it; `scripts/selftest/plants/static/default-crates-leak-in-parent.sh`
# is that case. An explicit BASE (a milestone's recorded base) wins.
#
# Where the merge base is HEAD itself -- on `main`, or a commit `main`
# already contains -- or there is no `main`, the old rule stands: HEAD
# while the work tree's manifests or lock differ from it, else HEAD^. When
# no `Cargo.toml` and no `Cargo.lock` differs between BASE and the work
# tree, the two graphs are the same by construction (cargo tree reads the
# manifests and the lock and nothing else) and BASE is not extracted;
# otherwise BASE is extracted with `git archive` into
# target/default-crates/ and counted there.
#
# No compile: `cargo tree --locked --offline` only, so this runs in
# `just static`. A `cargo tree` that itself fails is reported as that,
# never as a pass. Only cargo's stdout is counted (see `count`): a
# lock-wait line on stderr is not a crate.
set -uo pipefail
cd "$(cd "$(dirname "$0")/.." && pwd)"
export LC_ALL=C

MANIFESTS=(':(glob)**/Cargo.toml' 'Cargo.toml' 'Cargo.lock')

why=
if [ $# -ge 1 ]; then
    BASE=$1
    why="given"
elif mb=$(git merge-base HEAD main 2>/dev/null) && [ "$mb" != "$(git rev-parse HEAD)" ]; then
    BASE=$mb
    why="the merge base with main"
elif git diff --quiet HEAD -- "${MANIFESTS[@]}" && git rev-parse --verify -q 'HEAD^' >/dev/null; then
    BASE=HEAD^
else
    # A clean tree whose HEAD has no parent -- the selftest harness's
    # scratch copy is a fresh one-commit repository (scripts/selftest/
    # run.sh) -- has nothing older to compare with, so HEAD is the base:
    # the graphs are then identical by construction and the delta is 0,
    # printed, rather than the script refusing its own baseline
    # (M84 fix, after `just ci 553ac3c`).
    git diff --quiet HEAD -- "${MANIFESTS[@]}" && echo "check_default_crates: HEAD has no parent; comparing the work tree with HEAD"
    BASE=HEAD
fi
SHA=$(git rev-parse --verify -q "$BASE^{commit}") || {
    echo "check_default_crates: '$BASE' is not a commit" >&2; exit 2; }

# count DIR -- K2's crate list for the winit crate's default build in DIR.
# Only cargo's STDOUT is counted: stderr carries cargo's progress lines,
# and "Blocking waiting for file lock on package cache" appears there
# whenever another cargo process holds the lock (a CI run beside this
# one) -- counted, it made 96 crates read 97 with nothing changed. stderr
# is kept for the error message when cargo fails.
# The package is named from DIR's own manifest, not spelled here: the
# project was renamed (lumen-static -> fulgurite, 2026-10-12), and a BASE
# from before it has no `fulgurite-winit` to ask for.
count() {
    local out err pkg
    pkg=$(sed -n 's/^name = "\(.*-winit\)"$/\1/p' "$1"/crates/*-winit/Cargo.toml | head -1)
    [ -n "$pkg" ] || { echo "check_default_crates: no crates/*-winit package in $2 -- not a pass" >&2; return 1; }
    err=$(mktemp) || return 1
    if ! out=$(cd "$1" && cargo tree -p "$pkg" -e normal --prefix none --locked --offline 2>"$err"); then
        echo "check_default_crates: cargo tree failed in $2 -- not a pass:" >&2
        tail -5 "$err" >&2
        rm -f "$err"
        return 1
    fi
    rm -f "$err"
    if [ -z "$out" ]; then
        echo "check_default_crates: cargo tree printed no crates in $2 -- not a pass" >&2
        return 1
    fi
    printf '%s\n' "$out" | sed 's/ (\*)$//' | sort -u
}
names() { sed -E 's/ v[0-9].*$//' | sort -u; }

now_list=$(count . "the work tree") || exit 1

if git diff --quiet "$SHA" -- "${MANIFESTS[@]}"; then
    base_list=$now_list
    how="manifests and lock identical to it"
else
    dir=target/default-crates/$SHA
    rm -rf "$dir" && mkdir -p "$dir"
    git archive "$SHA" | tar -x -C "$dir" || {
        echo "check_default_crates: cannot extract $SHA" >&2; rm -rf "$dir"; exit 1; }
    base_list=$(count "$dir" "$SHA") || { rm -rf "$dir"; exit 1; }
    rm -rf "$dir"
    how="counted at it"
fi

now=$(wc -l <<<"$now_list"); base=$(wc -l <<<"$base_list")
delta=$((now - base))
added=$(comm -13 <(names <<<"$base_list") <(names <<<"$now_list") | paste -sd' ')
removed=$(comm -23 <(names <<<"$base_list") <(names <<<"$now_list") | paste -sd' ')
n_added=$(wc -w <<<"$added"); n_removed=$(wc -w <<<"$removed")
short=$(git rev-parse --short "$SHA")
echo "check_default_crates: fulgurite-winit default build, $now crates (K2's command); $base at $short (${why:+$why; }$how); delta $delta, bound at most 0; $n_added crate names added, bound 0; $n_removed removed${removed:+ ($removed)}"
fail=0
if [ "$delta" -gt 0 ]; then
    echo "check_default_crates: the default window's crate count moved by $delta against $short -- a default-off feature leaked into the default set, or a default dependency was added (K2: bound 0)" >&2
    fail=1
fi
if [ "$n_added" -ne 0 ]; then
    echo "check_default_crates: the default window's graph names $n_added crates $short lacks: [$added] -- a default-off feature leaked into the default set, or a default dependency was added (K2: bound 0), whatever was removed beside it" >&2
    fail=1
fi
exit "$fail"
