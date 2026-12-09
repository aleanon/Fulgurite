#!/usr/bin/env python3
"""M91/T91.0, M92/T92.0: a review's ledger names every finding exactly once.

A fix plan ends with a ledger: one row per finding of the review's results
doc, its task, and its status. A finding that falls out of the ledger is a
finding nobody fixes, and a ledger that says `fixed` against a commit that
does not exist is a claim nobody can check. This script holds one plan and
one results doc to each other.

    check_review_ledger.py <pair> [--repo DIR]

WHICH DOCUMENTS
  PAIRS, below, is the table of reviews: for each name its plan, its results
  doc, the headings its findings are defined under, and the fewest ids the
  results doc may define. The pair's name is required, and `just static`
  runs the script once per pair. A new review is a new entry in PAIRS, a
  line in `just static`, and plants of its own under
  `scripts/selftest/plants/static/`.

WHAT IT READS
  * The plan: only the FIRST table between `<!-- ledger:start -->` and
    `<!-- ledger:end -->`. Its columns are
    `finding | severity | task | status | note`. A finding cell holds one
    id, or merged ids as `A / B`.
  * The results doc: the ids a finding is DEFINED under, in the sections
    that define findings. A `##` heading whose title (its number dropped)
    starts with one of the pair's `sections` opens such a section, down to
    the next `##`. Outside one, a `###` heading whose title starts with one
    of the pair's `sections` or `subsections` opens one, down to the next
    heading of either level. A definition is a bold line opening `**<ids>:`
    or a table row whose first cell is `<ids>`. Ids merely mentioned in
    prose, or listed under any other heading (M91's refuted and fixed
    tables, M92's "Set aside by the verifiers"), define nothing.
  * The floor: a results doc that defines fewer ids than the pair's `floor`
    is refused, with the count. A parser that finds a handful has stopped
    reading, and would pass every ledger.

WHAT IT CHECKS
  1. Every defined id appears in exactly one ledger row.
  2. Every id in a ledger row is defined (no row for a finding that does
     not exist, or for a typo of one).
  3. The status cell is one word from STATUSES.
  4. `fixed` and `fixed-unshown` carry a backticked commit SHA in the
     note, and it resolves (`git cat-file -e <sha>^{commit}`).
  5. `split` names its halves: the note is `;`-separated, at least two
     parts, each naming a status word; a half that says `fixed` carries a
     SHA that resolves.

  `open` needs nothing: a fixing commit cannot cite its own SHA, so the
  status is filled by the next ledger commit (T91.0, "Sequencing").

  --repo DIR resolves SHAs in DIR's repository instead of the current one.
  The selftest copy (`scripts/selftest/run.sh`) is a one-commit repository
  of its own, so it passes the real tree with `--repo ../../..`.

Every refusal names the row it refused, as `line N (<finding cell>)`, N its line in the plan.
"""

import argparse
import os
import re
import subprocess
import sys

# One entry per review. `sections` are heading prefixes read at `##` and at
# `###`; `subsections` are read at `###` only. `floor` is the fewest ids the
# results doc may define: the review's own count when the pair was added, so
# ids filed later ("Found while closing") only raise the count above it.
PAIRS = {
    # M91: the review at 26ff183. `## 2. Surviving findings`, `### Critic's
    # own finding`, the `Follow-up` sections (T91.34's `R-wgpu-n`, T91.58's
    # `R-l-n`), and `## 8. Found while closing` (`R-close-n`, T91.80 onward).
    "m91": {
        "plan": "docs/plan-review-fixes-26ff183.md",
        "results": "docs/results-review-26ff183.md",
        "sections": ("Surviving findings", "Follow-up", "Found while closing"),
        "subsections": ("Critic's own finding",),
        "floor": 100,
    },
    # M92: the goal review at d06e7bec. `## 4. Findings by area` (146 with
    # the three of `## 5. The critic`), and `## 7. Found while closing`
    # (`R-g-close-n`).
    "m92": {
        "plan": "docs/plan-goal-fixes-d06e7bec.md",
        "results": "docs/results-review-d06e7bec.md",
        "sections": ("Findings by area", "The critic", "Found while closing"),
        "subsections": (),
        "floor": 146,
    },
    # M94: the review at 282f4ac4. `## 4. Findings by area` (45, as
    # `R-h-<area>-<n>`), and `## 7. Found while closing` (`R-h-close-n`).
    "m94": {
        "plan": "docs/plan-review-fixes-282f4ac4.md",
        "results": "docs/results-review-282f4ac4.md",
        "sections": ("Findings by area", "Found while closing"),
        "subsections": (),
        "floor": 45,
    },
    # M95: the review at 7536906f ("R4"). `## 4. Findings by area` (49, as
    # `R-i-<area>-<n>`), `## 5. The critic` (R-i-critic-1), and `## 7.
    # Found while closing` (`R-i-close-n`).
    "m95": {
        "plan": "docs/plan-review-fixes-7536906f.md",
        "results": "docs/results-review-7536906f.md",
        "sections": ("Findings by area", "The critic", "Found while closing"),
        "subsections": (),
        "floor": 50,
    },
    # M96: the review at c2108d4e ("R5"). `## 4. Findings by area` (35, as
    # `R-j-<area>-<n>`), `## 5. The critic` (R-j-critic-1 and -2), and `## 7.
    # Found while closing` (`R-j-close-n`).
    "m96": {
        "plan": "docs/plan-review-fixes-c2108d4e.md",
        "results": "docs/results-review-c2108d4e.md",
        "sections": ("Findings by area", "The critic", "Found while closing"),
        "subsections": (),
        "floor": 37,
    },
    # M97: the review at a24949d4 ("R6"). `## 4. Findings by area` (41, as
    # `R-k-<area>-<n>`), `## 5. The critic` (R-k-critic-1), and `## 7.
    # Found while closing` (`R-k-close-n`).
    "m97": {
        "plan": "docs/plan-review-fixes-a24949d4.md",
        "results": "docs/results-review-a24949d4.md",
        "sections": ("Findings by area", "The critic", "Found while closing"),
        "subsections": (),
        "floor": 42,
    },
    # M98: the review at f0cbf519 ("R7"). `## 4. Findings by area` (41, as
    # `R-m-<area>-<n>`), `## 5. The critic` (R-m-critic-1 and -2), and `## 7.
    # Found while closing` (`R-m-close-n`).
    "m98": {
        "plan": "docs/plan-review-fixes-f0cbf519.md",
        "results": "docs/results-review-f0cbf519.md",
        "sections": ("Findings by area", "The critic", "Found while closing"),
        "subsections": (),
        "floor": 43,
    },
    # M99: the targeted round at a78486f0 ("R8"). `## 4. Findings by area`
    # (27, as `R-n-<area>-<n>`), `## 5. Reopened` (R-i-platform-3, which
    # M95's ledger also rows), and `## 8. Found while closing`
    # (`R-n-close-n`) once it exists.
    "m99": {
        "plan": "docs/plan-review-fixes-a78486f0.md",
        "results": "docs/results-review-a78486f0.md",
        "sections": ("Findings by area", "Reopened", "Found while closing"),
        "subsections": (),
        "floor": 28,
    },
    # M100: the review at fc924cb5 ("R9"). `## 4. Findings by area` (38, as
    # `R-o-<area>-<n>`), `## 5. The critic` (R-o-critic-1), and `## 7.
    # Found while closing` (`R-o-close-n`). T98.30's option C, carried from
    # M98 with no R9 id, sits in a second table this script does not read.
    "m100": {
        "plan": "docs/plan-review-fixes-fc924cb5.md",
        "results": "docs/results-review-fc924cb5.md",
        "sections": ("Findings by area", "The critic", "Found while closing"),
        "subsections": (),
        "floor": 39,
    },
}
STATUSES = {
    "open", "fixed", "fixed-unshown", "not-reproduced",
    "measured", "decided-against", "split",
}
ID = r"R-[a-z]+(?:-[a-z]+)*-[0-9]+"
IDS = re.compile(rf"^({ID}(?:\s*/\s*{ID})*)$")
SHA = re.compile(r"`([0-9a-f]{7,40})`")


def split_ids(cell):
    return [p.strip() for p in cell.split("/")]


def defined_ids(path, sections, subsections):
    """Ids defined in the findings sections, with the line defining each."""
    out = {}
    live = False      # the current heading defines findings
    section = False   # the current `##` section does, as a whole
    for n, line in enumerate(open(path, encoding="utf-8"), 1):
        h = re.match(r"^(#+)\s+(.*)$", line)
        if h:
            level = len(h.group(1))
            title = re.sub(r"^[0-9.]+\s*", "", h.group(2).strip())
            if level <= 2:
                section = title.startswith(sections)
                live = section
            elif level == 3:
                live = section or title.startswith(sections + subsections)
            continue
        if not live:
            continue
        cell = None
        b = re.match(r"^\*\*([^:*]+):", line)
        if b:
            cell = b.group(1).strip()
        else:
            t = re.match(r"^\|\s*([^|]+?)\s*\|", line)
            if t:
                cell = t.group(1)
        if cell and IDS.match(cell):
            for i in split_ids(cell):
                out.setdefault(i, n)
    return out


def ledger_rows(path):
    """(line number, cells) for each data row of the ledger's first table."""
    lines = open(path, encoding="utf-8").read().split("\n")
    try:
        start = next(i for i, l in enumerate(lines) if l.strip() == "<!-- ledger:start -->")
        end = next(i for i, l in enumerate(lines) if l.strip() == "<!-- ledger:end -->")
    except StopIteration:
        sys.exit(f"check_review_ledger: {path}: no ledger markers")
    rows, in_table, header = [], False, None
    for i in range(start + 1, end):
        l = lines[i].strip()
        if l.startswith("|"):
            in_table = True
            cells = [c.strip() for c in l.strip("|").split("|")]
            if header is None:
                header = cells
                continue
            if all(re.fullmatch(r":?-+:?", c) for c in cells):
                continue
            rows.append((i + 1, cells))
        elif in_table:
            break  # only the first table
    if header != ["finding", "severity", "task", "status", "note"]:
        sys.exit(f"check_review_ledger: {path}: the ledger's first table has header {header}, "
                 "expected finding | severity | task | status | note")
    return rows


def resolves(repo, sha):
    r = subprocess.run(["git", "-C", repo, "cat-file", "-e", f"{sha}^{{commit}}"],
                       stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    return r.returncode == 0


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("pair", choices=sorted(PAIRS),
                    help="which review's plan and results doc to hold to each other")
    ap.add_argument("--repo", default=".")
    a = ap.parse_args()
    pair = PAIRS[a.pair]
    PLAN, RESULTS = pair["plan"], pair["results"]
    tag = f"check_review_ledger {a.pair}"

    defined = defined_ids(RESULTS, pair["sections"], pair["subsections"])
    if len(defined) < pair["floor"]:
        sys.exit(f"{tag}: {RESULTS}: only {len(defined)} finding ids defined "
                 f"(bound >= {pair['floor']}) under headings starting "
                 f"{list(pair['sections'] + pair['subsections'])} -- the section parser "
                 "has lost the findings")
    rows = ledger_rows(PLAN)

    errs = []
    seen = {}
    for ln, cells in rows:
        where = f"line {ln} ({cells[0]})"
        if len(cells) != 5:
            errs.append(f"{where}: {len(cells)} cells, expected 5")
            continue
        finding, _sev, _task, status, note = cells
        if not IDS.match(finding):
            errs.append(f"{where}: finding cell is not an id or `A / B` ids")
            continue
        for i in split_ids(finding):
            if i not in defined:
                errs.append(f"{where}: {i} is not a finding in {RESULTS}")
            if i in seen:
                errs.append(f"{where}: {i} is listed twice (also line {seen[i]})")
            else:
                seen[i] = ln
        if status not in STATUSES:
            errs.append(f"{where}: status `{status}` is not one of {sorted(STATUSES)}")
            continue
        if status in ("fixed", "fixed-unshown"):
            shas = SHA.findall(note)
            if not shas:
                errs.append(f"{where}: `{status}` without a backticked commit SHA in the note")
            for s in shas:
                if not resolves(a.repo, s):
                    errs.append(f"{where}: SHA `{s}` does not resolve to a commit")
        if status == "split":
            halves = [h.strip() for h in note.split(";") if h.strip()]
            if len(halves) < 2:
                errs.append(f"{where}: `split` names {len(halves)} half; a split names "
                            "each half, `;`-separated")
            for h in halves:
                words = set(re.findall(r"[a-z]+(?:-[a-z]+)*", h)) & (STATUSES - {"split"})
                if not words:
                    errs.append(f"{where}: split half `{h}` names no status")
                if "fixed" in words or "fixed-unshown" in words:
                    shas = SHA.findall(h)
                    if not shas:
                        errs.append(f"{where}: split half `{h}` says fixed without a SHA")
                    for s in shas:
                        if not resolves(a.repo, s):
                            errs.append(f"{where}: SHA `{s}` does not resolve to a commit")

    for i, ln in sorted(defined.items(), key=lambda kv: kv[1]):
        if i not in seen:
            errs.append(f"{i} (defined at {RESULTS}:{ln}) is in no ledger row")

    counts = {}
    for _ln, cells in rows:
        if len(cells) == 5:
            counts[cells[3]] = counts.get(cells[3], 0) + 1
    summary = ", ".join(f"{k} {v}" for k, v in sorted(counts.items()))
    if errs:
        for e in errs:
            print(f"{tag}: {PLAN}: {e}")
        print(f"{tag}: FAIL -- {len(errs)} problem(s); {len(defined)} ids defined in "
              f"{RESULTS} (floor {pair['floor']}), {len(rows)} rows in {PLAN}")
        return 1
    print(f"{tag}: ok -- {len(defined)} ids defined in {RESULTS} (floor {pair['floor']}), "
          f"each in exactly one of {len(rows)} rows of {PLAN} ({summary})")
    return 0


if __name__ == "__main__":
    sys.exit(main())
