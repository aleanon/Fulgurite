#!/usr/bin/env python3
"""`just ci-verify [sha] [--allow-skip]`: is there a green `just ci` record
for this commit? (M43/T43.13, docs/plan-gate-hygiene.md §2.1.)

A milestone is not done until this passes for the commit that closed it
(docs/plan-m38-fixes.md §5). It reads `target/ci/<sha>.json`, which
scripts/ci.sh writes, and refuses, by name:

  * no record -- `no CI record for <sha>`;
  * a failed step, or a tree the run left changed (rule 5);
  * a skipped step -- even one FULGURITE_ALLOW_SKIP=1 accepted at run time --
    unless `--allow-skip` is given here too. A green record must never
    hide a skip, so accepting one is said twice: when it ran, and when it
    is cited. A step's `skips` (since M94/T94.14: what scripts/requirement.sh
    recorded it dropping) are named in the refusal, and printed on an
    accepted one; a record from before T94.14 has no such field;
  * **since M96/T96.7 (R-j-gates-1), a record the run itself did not call
    green, or a skip the run did not accept**: `--allow-skip` accepts only
    a skip FULGURITE_ALLOW_SKIP=1 let through when it ran. A `--fail-fast`
    run without it stops at its first skip and writes a record whose
    `green` is false; before T96.7 `--allow-skip` turned that record --
    two steps of thirty-eight -- into the one green line a close cites;
  * **a step set that is not the full one at that commit** (T96.7): the
    record's step names, in order, must be `probe`, then every recipe in
    the closure of `check` read from the justfile AT the commit, then the
    `CI_ONLY` steps of scripts/ci.sh AT the commit -- derived here, apart
    from the run, so a truncated run, or a driver that derived its list
    wrongly, is named;
  * **a run whose driver was not the commit's** (M96/T96.8, R-j-gates-3):
    the record's `driver`, the blob hash of the scripts/ci.sh that ran,
    must be `git rev-parse <sha>:scripts/ci.sh`, and the file must not have
    changed during the run (`driver_changed`). CI_ONLY, the clearing and
    the record's format are the driver's, so an older checkout's driver
    can drop a step a newer commit added and the record would not say so.
    "A run takes its driver from the commit it tests" was a rule written in
    AGENT.md after 6984df0, and nothing held a run to it. A record with no
    `driver` is refused when the driver at the commit writes one, and
    accepted, with a note, from before T96.8.

**`--close` (M103/T103.9)**: a milestone close cites a run that reused
nothing. It refuses, by name, a record in which any step was reused from an
earlier record, or any selftest unit was (a baseline that repeats a step the
same run passed, T103.3, is not a reuse). `just ci --no-reuse` makes one.

The variables `ci.sh` cleared from the shell it started in (T95.13) are
printed on a green record; a record from before it has none.

`<sha>.only.json` (an `--only` run) is never read: a partial run is not
a record of the gate set.

On success it prints the one line the closing commit's body carries.

`ci_verify.py --selftest` judges canned records both ways (`just static`),
and derives the step set at HEAD as a positive control on the derivation.
"""
from __future__ import annotations

import json
import re
import subprocess
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent


def git(*args: str) -> str:
    return subprocess.run(["git", *args], cwd=ROOT, check=True, capture_output=True, text=True).stdout


def expected_steps(sha: str) -> list[str]:
    """The step set scripts/ci.sh runs at `sha`: `probe`, the closure of
    `check` in the justfile at `sha` (recipes with a body, in just's
    order), then `CI_ONLY` from scripts/ci.sh at `sha`. Raises ValueError
    when either cannot be read."""
    try:
        justfile = git("show", f"{sha}:justfile")
        driver = git("show", f"{sha}:scripts/ci.sh")
    except subprocess.CalledProcessError as e:
        raise ValueError(f"cannot read the justfile or scripts/ci.sh at {sha[:12]}: {e.stderr.strip()}")
    with tempfile.TemporaryDirectory() as d:
        (Path(d) / "justfile").write_text(justfile)
        r = subprocess.run(["just", "--justfile", f"{d}/justfile", "--working-directory", d,
                            "--dump", "--dump-format", "json"], capture_output=True, text=True)
    if r.returncode != 0:
        raise ValueError(f"`just --dump` of the justfile at {sha[:12]} failed: {r.stderr.strip()[:200]}")
    recipes = json.loads(r.stdout)["recipes"]
    if "check" not in recipes:
        raise ValueError(f"the justfile at {sha[:12]} has no `check` recipe")
    seen: set[str] = set()
    out: list[str] = []

    def visit(n: str) -> None:
        for dep in recipes[n]["dependencies"]:
            if dep["recipe"] not in seen:
                seen.add(dep["recipe"])
                visit(dep["recipe"])
        if recipes[n]["body"]:
            out.append(n)

    visit("check")
    m = re.search(r"^CI_ONLY=\(([^)]*)\)", driver, re.M)
    if not m:
        raise ValueError(f"scripts/ci.sh at {sha[:12]} has no CI_ONLY=( ... ) list")
    return ["probe", *out, *m.group(1).split()]


RECORDS_DRIVER = '"driver": driver'


def driver_at(sha: str) -> tuple[str, bool]:
    """The blob hash of scripts/ci.sh at `sha`, and whether that driver
    records itself (T96.8) -- so a record with no `driver` is refused only
    when the commit's own driver would have written one."""
    blob = git("rev-parse", f"{sha}:scripts/ci.sh").strip()
    return blob, RECORDS_DRIVER in git("cat-file", "blob", blob)


def judge(rec: dict, sha: str, allow: bool, expected: list[str], driver: tuple[str, bool],
          close: bool = False) -> list[str]:
    """Every reason `rec` is not a green record of `sha`; empty when it is.
    `driver` is `driver_at(sha)`; `close`, a close's run that reused nothing."""
    bad = []
    if close:
        for s in rec.get("steps", []):
            if s.get("reused"):
                bad.append(f"step {s['name']} was reused from {str(s['reused'].get('from', '?'))[:12]}: a close cites "
                           f"a run that reused nothing (`just ci --no-reuse`)")
            units = [u for u in s.get("units", []) if not str(u.get("reused", {}).get("from", "step:")).startswith("step:")]
            if units:
                bad.append(f"step {s['name']} reused {len(units)} selftest unit(s) from an earlier record "
                           f"({units[0]['unit']}): a close cites a run that reused nothing (`just ci --no-reuse`)")
    if rec.get("sha") != sha or rec.get("only"):
        return [f"the record is not a full record of {sha}"]
    steps = rec.get("steps", [])
    ran_allow = bool(rec.get("allow_skip"))
    for s in steps:
        if s["status"] == "fail":
            bad.append(f"step {s['name']} failed (exit {s['exit']})")
        elif s["status"] == "skip":
            what = "; ".join(s.get("skips", []))
            what = ": " + what if what else ""
            if not ran_allow:
                # T96.7: accepting a skip is said twice. The run did not.
                bad.append(f"step {s['name']} skipped, and the run refused it (FULGURITE_ALLOW_SKIP was not 1)"
                           f"{what}; --allow-skip accepts only a skip the run accepted")
            elif not allow:
                bad.append(f"step {s['name']} skipped (accepted at run time by FULGURITE_ALLOW_SKIP=1)"
                           f"{what}; --allow-skip accepts it")
    if not rec.get("tree_clean", False):
        bad.append("tree changed during the run: " + " ".join(rec.get("tree_changes", [])))
    if not steps:
        bad.append("the record has no steps")
    if rec.get("green") is not True:
        bad.append(f"the run did not call itself green (green: {rec.get('green')!r})")
    names = [s["name"] for s in steps]
    if names != expected:
        missing = [n for n in expected if n not in names]
        extra = [n for n in names if n not in expected]
        why = []
        if missing:
            why.append(f"{len(missing)} missing ({' '.join(missing[:8])}{' ...' if len(missing) > 8 else ''})")
        if extra:
            why.append(f"{len(extra)} not in it ({' '.join(extra[:8])})")
        if not why:
            why.append("the same names in another order")
        bad.append(f"the record ran {len(names)} steps, not the {len(expected)} of the full step set at "
                   f"{sha[:12]}: " + "; ".join(why))
    blob, records = driver
    ran = rec.get("driver")
    if ran is None:
        if records:
            bad.append(f"the record names no driver, and scripts/ci.sh at {sha[:12]} writes one: the run's driver "
                       f"was not the commit's")
    elif ran != blob:
        bad.append(f"the run's driver was scripts/ci.sh {ran[:12]}, not the commit's {blob[:12]}: run "
                   f"`just ci {sha[:12]}` from a checkout at {sha[:12]}")
    if rec.get("driver_changed"):
        bad.append("scripts/ci.sh changed during the run")
    return bad


def selftest() -> int:
    sha = "f" * 40
    want = ["probe", "static", "firmware", "test-crates"]

    def step(name: str, status: str = "pass", code: int = 0) -> dict:
        return {"name": name, "status": status, "exit": code, "seconds": 1, "skips": []}

    blob = "d" * 40
    drv = (blob, True)

    def rec(steps: list[dict], allow: bool, green: bool, **kw) -> dict:
        r = {"sha": sha, "only": None, "allow_skip": allow, "green": green, "tree_clean": True,
             "tree_changes": [], "steps": steps, "driver": blob, "driver_changed": False}
        r.update(kw)
        return r

    full = [step(n) for n in want]
    skipped = [step("probe"), step("static", "skip", 77), step("firmware"), step("test-crates")]
    cases = [
        # name, record, --allow-skip, the refusal wanted (None: accepted)
        ("full green", rec(full, False, True), False, None),
        ("full green, --allow-skip", rec(full, False, True), True, None),
        ("accepted skip, not cited", rec(skipped, True, True), False, r"accepted at run time .* --allow-skip accepts it"),
        ("accepted skip, cited", rec(skipped, True, True), True, None),
        # R-j-gates-1's record: a --fail-fast run without FULGURITE_ALLOW_SKIP
        # that stopped at its first skip.
        ("fail-fast stop at a refused skip", rec(skipped[:2], False, False), True,
         r"the run refused it .* only a skip the run accepted"),
        ("a refused skip, every step run", rec(skipped, False, False), True, r"the run refused it"),
        ("truncated, all passing, skips allowed", rec(full[:2], True, True), True,
         r"ran 2 steps, not the 4 .*2 missing \(firmware test-crates\)"),
        ("a step the commit does not have", rec(full + [step("ghost")], False, True), False, r"1 not in it \(ghost\)"),
        ("reordered", rec([full[1], full[0], *full[2:]], False, True), False, r"another order"),
        ("green false and nothing else", rec(full, False, False), False, r"did not call itself green"),
        ("a failed step", rec([step("probe"), step("static", "fail", 1), *full[2:]], False, False), False,
         r"step static failed \(exit 1\)"),
        ("tree changed", rec(full, False, False, tree_clean=False, tree_changes=["Cargo.lock"]), False,
         r"tree changed during the run: Cargo.lock"),
        ("another commit's record", rec(full, False, True, sha="e" * 40), False, r"not a full record"),
        # R-j-gates-3: the driver that ran is the commit's, and held still.
        ("another checkout's driver", rec(full, False, True, driver="c" * 40), False,
         r"driver was scripts/ci.sh cccccccccccc, not the commit's dddddddddddd"),
        ("no driver, the commit's writes one", rec(full, False, True, driver=None), False, r"names no driver"),
        ("the driver edited under the run", rec(full, False, False, driver_changed=True), False,
         r"changed during the run"),
    ]
    # M103/T103.9: --close refuses a reused step or unit; a plain verify does not.
    reused_step = [step("probe"), dict(step("static"), reused={"from": "a" * 40}), *full[2:]]
    reused_unit = [step("probe"), step("static"), step("firmware"),
                   dict(step("test-crates"), units=[{"unit": "plant-x", "reused": {"from": "a" * 40}}])]
    same_run = [*full[:3], dict(step("test-crates"), units=[{"unit": "baseline-1", "reused": {"from": "step:gpu"}}])]
    close_cases = [
        ("--close, a reused step", rec(reused_step, False, True), r"step static was reused from aaaaaaaaaaaa"),
        ("--close, a reused unit", rec(reused_unit, False, True), r"reused 1 selftest unit\(s\) .*plant-x"),
        ("--close, a baseline this run's step passed", rec(same_run, False, True), None),
        ("--close, nothing reused", rec(full, False, True), None),
    ]
    bad = 0
    old = rec(full, False, True)
    del old["driver"], old["driver_changed"]
    for name, r, allow, refusal, d in [(*c, drv) for c in cases] + [
        # From before T96.8: its driver writes none, so none is wanted.
        ("no driver, from before T96.8", old, False, None, (blob, False)),
    ]:
        got = judge(r, sha, allow, want, d)
        if refusal is None:
            ok = not got
        else:
            ok = any(re.search(refusal, g) for g in got)
        print(f"ci-verify selftest: {name}{' (--allow-skip)' if allow else ''}: "
              f"{'ok' if ok else 'WRONG'} -- {'; '.join(got) or 'accepted'}")
        bad += not ok
    for name, r, refusal in close_cases:
        got = judge(r, sha, False, want, drv, close=True)
        ok = not got if refusal is None else any(re.search(refusal, g) for g in got)
        print(f"ci-verify selftest: {name}: {'ok' if ok else 'WRONG'} -- {'; '.join(got) or 'accepted'}")
        bad += not ok
    plain = judge(rec(reused_step, False, True), sha, False, want, drv)
    print(f"ci-verify selftest: a reused step without --close: {'ok' if not plain else 'WRONG'} -- "
          f"{'; '.join(plain) or 'accepted'}")
    bad += bool(plain)
    # Positive control on the derivation: the step set at HEAD.
    head = git("rev-parse", "HEAD").strip()
    try:
        real = expected_steps(head)
    except ValueError as e:
        print(f"ci-verify selftest: the step set at HEAD: WRONG -- {e}")
        return 1
    blind = len(real) < 20 or real[0] != "probe" or "static" not in real or "test-crates" not in real
    print(f"ci-verify selftest: the step set at HEAD has {len(real)} steps (probe, ..., {real[-1]})"
          f"{' -- WRONG, the derivation is blind' if blind else ''}")
    bad += blind
    # The working tree's driver, not HEAD's: this runs before a commit.
    records = RECORDS_DRIVER in (ROOT / "scripts" / "ci.sh").read_text()
    print(f"ci-verify selftest: scripts/ci.sh records its driver: {records}"
          f"{'' if records else ' -- WRONG, driver_at would accept a record that names none'}")
    bad += not records
    print(f"ci-verify selftest: {len(cases) + len(close_cases) + 2} canned records and two derivations, {bad} wrong (bound 0)")
    return 1 if bad else 0


def main() -> int:
    args = [a for a in sys.argv[1:] if a]
    if args == ["--selftest"]:
        return selftest()
    allow = "--allow-skip" in args
    close = "--close" in args
    rest = [a for a in args if a not in ("--allow-skip", "--close")]
    rev = rest[0] if rest else "HEAD"
    try:
        sha = git("rev-parse", "--verify", f"{rev}^{{commit}}").strip()
    except subprocess.CalledProcessError:
        print(f"ci-verify: no such commit: {rev}", file=sys.stderr)
        return 2
    path = ROOT / "target" / "ci" / f"{sha}.json"
    if not path.exists():
        print(f"ci-verify: no CI record for {sha} -- run `just ci {sha[:12]}`", file=sys.stderr)
        return 1
    rec = json.loads(path.read_text())
    short = sha[:12]
    try:
        expected = expected_steps(sha)
    except ValueError as e:
        print(f"ci-verify {short}: cannot derive the step set to compare with: {e}", file=sys.stderr)
        return 1
    driver = driver_at(sha)
    bad = judge(rec, sha, allow, expected, driver, close)
    if bad:
        for b in bad:
            print(f"ci-verify {short}: {b}", file=sys.stderr)
        return 1
    steps = rec["steps"]
    nskip = sum(s["status"] == "skip" for s in steps)
    for s in steps:
        if s["status"] == "skip":
            print(f"ci-verify {short}: accepted skip: {s['name']}"
                  + (": " + "; ".join(s["skips"]) if s.get("skips") else ""))
    # T95.13: what the run cleared from the shell it was started in. A record
    # from before it has no such field.
    if rec.get("cleared_env"):
        print(f"ci-verify {short}: the run cleared, and so did not narrow by: "
              + " ".join(rec["cleared_env"]))
    if rec.get("driver") is None:
        print(f"ci-verify {short}: the record is from before T96.8 and names no driver; its commit's does not either")
    nre = sum(bool(s.get("reused")) for s in steps)
    print(f"ci-verify {short}: green{' (--close: nothing reused)' if close else ''} -- {len(steps)} steps "
          f"(the full set at {short}{f', {nre} reused' if nre else ''}), 0 failed, {nskip} skipped, "
          f"tree clean, {rec.get('seconds', '?')} s on {rec.get('host', '?')} at {rec.get('date', '?')}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
