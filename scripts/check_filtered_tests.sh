#!/usr/bin/env bash
# M94/T94.15 (R-h-gates-3): every `cargo test` line in the justfile and
# scripts/ that selects tests by name asserts that it ran some.
#
# A name filter that matches nothing is `0 passed; N filtered out` and
# exit 0 -- a renamed test or a cfg that compiles its module out turns the
# line into a gate that never runs, and `check_test_counts.sh` cannot see
# it, because the binary still lists its other tests. A filtered line is
# accepted when it runs under `scripts/tests_ran.sh` (at least one test,
# or `--passed N`), or when one of the next four lines greps its output
# for `test result: ok. N passed` (the older form, which holds an exact
# count).
#
# What counts as a name filter: a positional word after `cargo test`'s own
# options, or after `--` among the harness's (a `$variable` counts only
# there: before `--` it is the line's options). `--list` lines are
# queries, not runs. cargo-nextest is not checked: it exits 4 on "no tests
# to run" unless told otherwise (`--no-tests`), and the check refuses that
# flag on a filtered nextest line instead.
set -uo pipefail
cd "$(cd "$(dirname "$0")/.." && pwd)"

python3 - <<'PY'
import pathlib, re, shlex, sys

VAL = {"-p", "--package", "--features", "-F", "--test", "--bin", "--example", "--bench",
       "--target", "--profile", "--config", "-j", "--jobs", "--manifest-path", "--exclude",
       "--message-format", "--target-dir", "--color", "-Z", "-E", "--filterset"}
HVAL = {"--test-threads", "--skip", "--format", "--color", "-Z", "--logfile", "--shuffle-seed"}
COUNTED = re.compile(r"grep[^\n]*test result: ok\. ")

files = [pathlib.Path("justfile")] + sorted(
    p for p in pathlib.Path("scripts").rglob("*.sh")
    if "selftest" not in p.parts and p.name not in ("tests_ran.sh", "check_filtered_tests.sh"))

def logical(text):
    out, buf, start = [], "", None
    for i, raw in enumerate(text.split("\n"), 1):
        if start is None:
            start = i
        if raw.rstrip().endswith("\\"):
            buf += raw.rstrip()[:-1] + " "
            continue
        out.append((start, buf + raw))
        buf, start = "", None
    return out

def filters(seg):
    seg = re.split(r"\||;|&&|\)|\s\d*>|<", seg)[0]
    try:
        toks = shlex.split(seg)
    except ValueError:
        toks = seg.split()
    found, after, k = [], False, 0
    while k < len(toks):
        t = toks[k]
        if t == "--list":
            return None
        if t == "--":
            after = True
        elif (t in HVAL if after else t in VAL):
            k += 1
        elif t.startswith("-") or re.match(r"^[A-Z_][A-Z0-9_]*=", t):
            pass
        elif t.startswith("$") and not after:
            pass
        else:
            found.append(t)
        k += 1
    return found

n_lines = n_filtered = bad = 0
for f in files:
    lines = logical(f.read_text(errors="replace"))
    for idx, (no, line) in enumerate(lines):
        if line.lstrip().startswith("#"):
            continue
        for c in re.finditer(r"\s#\s", line):  # a trailing comment, outside quotes
            pre = line[:c.start()]
            if not (pre.count('"') % 2 or pre.count("'") % 2):
                line = pre
                break
        for m in re.finditer(r"cargo (test|nextest run)\b", line):
            before = line[:m.start()]
            if before.count('"') % 2 or before.count("'") % 2:
                continue  # inside a quoted message
            n_lines += 1
            fl = filters(line[m.end():])
            if not fl:
                continue
            n_filtered += 1
            if m.group(1) == "nextest run":
                if "--no-tests" in line:
                    print(f"filtered-tests: {f}:{no}: a name-filtered nextest line with --no-tests: "
                          f"nextest's own refusal of a run that matched nothing is the check")
                    bad += 1
                continue
            if "tests_ran.sh" in before:
                continue
            nxt = " ".join(l for _, l in lines[idx + 1: idx + 5])
            if COUNTED.search(nxt):
                continue
            print(f"filtered-tests: {f}:{no}: `cargo test` selects by name ({' '.join(fl)}) and nothing "
                  f"checks it ran a test -- run it under ./scripts/tests_ran.sh")
            bad += 1
print(f"filtered-tests: {n_lines} cargo test/nextest lines in {len(files)} files, {n_filtered} select by name, "
      f"{bad} with no check that a test ran (bound 0)")
# Positive control: the parse must find the filtered lines it exists for.
if n_filtered < 10:
    sys.exit(f"filtered-tests: found {n_filtered} name-filtered lines, expected at least 10 -- the parse is blind")
sys.exit(1 if bad else 0)
PY
