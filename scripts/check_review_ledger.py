#!/usr/bin/env python3
"""M91/T91.0: the review ledger names every finding exactly once.

`docs/plan-review-fixes-26ff183.md` ends with a ledger: one row per finding
of `docs/results-review-26ff183.md`, its task, and its status. A finding
that falls out of the ledger is a finding nobody fixes, and a ledger that
says `fixed` against a commit that does not exist is a claim nobody can
check. This script holds the two documents to each other.

WHAT IT READS
  * The plan: only the FIRST table between `<!-- ledger:start -->` and
    `<!-- ledger:end -->`. Its columns are
    `finding | severity | task | status | note`. A finding cell holds one
    id, or merged ids as `A / B`.
  * The results doc: the ids a finding is DEFINED under, in the sections
    that define findings -- `## 2. Surviving findings`, `### Critic's own
    finding`, any section whose heading starts `Follow-up` (T91.34's
    `R-wgpu-n`, T91.58's `R-l-n`), and `## 8. Found while closing`
    (`R-close-n`: defects found while closing a group, T91.80 onward). A definition is a bold line opening
    `**<ids>:` or a table row whose first cell is `<ids>`. Ids merely
    mentioned in prose, the refuted table (§4) and the fixed table (§7)
    define nothing.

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

PLAN = "docs/plan-review-fixes-26ff183.md"
RESULTS = "docs/results-review-26ff183.md"
STATUSES = {
    "open", "fixed", "fixed-unshown", "not-reproduced",
    "measured", "decided-against", "split",
}
ID = r"R-[a-z]+(?:-[a-z]+)*-[0-9]+"
IDS = re.compile(rf"^({ID}(?:\s*/\s*{ID})*)$")
SHA = re.compile(r"`([0-9a-f]{7,40})`")


def split_ids(cell):
    return [p.strip() for p in cell.split("/")]


def defined_ids(path):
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
                section = title.startswith(("Surviving findings", "Follow-up", "Found while closing"))
                live = section
            elif level == 3:
                live = section or title.startswith(("Critic's own finding", "Follow-up", "Found while closing"))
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
    ap.add_argument("--repo", default=".")
    a = ap.parse_args()

    defined = defined_ids(RESULTS)
    if len(defined) < 100:
        # The results doc defines 125 ids; a parser that finds a handful has
        # stopped reading, and would pass every ledger.
        sys.exit(f"check_review_ledger: {RESULTS}: only {len(defined)} finding ids defined "
                 "(bound >= 100) -- the section parser has lost the findings")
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
            print(f"check_review_ledger: {e}")
        print(f"check_review_ledger: FAIL -- {len(errs)} problem(s); "
              f"{len(defined)} ids defined, {len(rows)} rows")
        return 1
    print(f"check_review_ledger: ok -- {len(defined)} ids defined, each in exactly one of "
          f"{len(rows)} rows ({summary})")
    return 0


if __name__ == "__main__":
    sys.exit(main())
