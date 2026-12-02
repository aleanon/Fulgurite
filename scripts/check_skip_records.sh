#!/usr/bin/env bash
# M94/T94.14 (R-h-gates-2): FULGURITE_ALLOW_SKIP is read in one place,
# scripts/requirement.sh, so every skip it lets through is recorded.
#
# `just ci` learns that a step accepted a skip from the step's skip record
# (FULGURITE_SKIP_RECORD), which only requirement.sh writes. A gate that
# reads FULGURITE_ALLOW_SKIP itself and drops a requirement is recorded as
# a pass: `shell-debug-assertions` and `dev-shape` did exactly that, and an
# allow-skip `just ci` called both green. This refuses any other reader in
# the justfile, scripts/ (shell and Python) and the Rust sources, by
# file:line. Exempt, each for its reason:
#
#   scripts/requirement.sh   the one reader
#   scripts/ci.sh            the consumer: it records the variable's value
#   scripts/selftest/        the harness unsets it for a planted run, and
#                            a plant's text quotes the violation it plants
#
# A comment that names the variable is not a read; only a `$` expansion
# (shell), an `environ`/`getenv` (Python) or an `env::var` (Rust) is.
set -uo pipefail
cd "$(cd "$(dirname "$0")/.." && pwd)"

python3 - <<'PY'
import pathlib, re, sys

EXEMPT = ("scripts/requirement.sh", "scripts/ci.sh")
SH = re.compile(r"\$\{?FULGURITE_ALLOW_SKIP\b")
PY_ = re.compile(r"(environ|getenv)\b[^\n]*FULGURITE_ALLOW_SKIP")
RS = re.compile(r"env::var(_os)?\(\s*\"FULGURITE_ALLOW_SKIP\"")

files = [pathlib.Path("justfile")]
files += sorted(pathlib.Path("scripts").rglob("*.sh")) + sorted(pathlib.Path("scripts").rglob("*.py"))
for top in ("crates", "examples", "fixtures", "benches"):
    files += sorted(p for p in pathlib.Path(top).rglob("*.rs") if "target" not in p.parts)

bad = n = 0
for f in files:
    s = str(f)
    if s in EXEMPT or s.startswith("scripts/selftest/"):
        continue
    n += 1
    pat = RS if s.endswith(".rs") else PY_ if s.endswith(".py") else SH
    for i, line in enumerate(f.read_text(errors="replace").splitlines(), 1):
        if line.lstrip().startswith(("#", "//")):
            continue
        if pat.search(line):
            print(f"skip-records: {s}:{i} reads FULGURITE_ALLOW_SKIP itself -- go through "
                  f"scripts/requirement.sh, or `just ci` records the skip as a pass: {line.strip()[:120]}")
            bad += 1
print(f"skip-records: {n} files read, {bad} direct reader(s) of FULGURITE_ALLOW_SKIP outside scripts/requirement.sh (bound 0)")
# Positive control: a walk that found nothing would pass.
if n < 100:
    sys.exit(f"skip-records: read {n} files, expected at least 100 -- the walk is blind")
sys.exit(1 if bad else 0)
PY
