#!/usr/bin/env python3
"""Which selftest baselines repeat a step `just ci` already passed (M103/T103.3).

    passed_steps.py JUSTFILE STEPS_TSV LOGS_DIR < checks

`checks` is the baseline commands, NUL-separated. For each, in order, one
line goes to stdout: `<step>\t<log>` when the check repeats a step this run
passed, or `-` when it must run. STEPS_TSV is `scripts/ci.sh`'s own
`steps.tsv` (name, status, exit, seconds, skips) and LOGS_DIR holds
`<step>.log`.

A check repeats step S in two shapes only, compared as argument lists
(`shlex`), so one argument more or less is never a match:

- `just S` or `just --no-deps S`, with no arguments. S has a body, S
  passed, and (without `--no-deps`) every recipe S depends on, at any
  depth, passed too: `ci.sh` runs each step `--no-deps`, so `just S` is S
  after its dependencies, each its own step.
- S's whole body, when S takes no argument it is not given (a `*args`
  parameter is empty, a defaulted one takes its default): one line, not a
  shebang recipe, no attribute, every interpolation a parameter, and
  nothing a shell would read differently (`just` runs it under `sh -cu`
  with the justfile's exports; the baseline under `bash -c` without them).
  The justfile exports nothing; if it ever does, this shape matches
  nothing.

A step counts as passed only with status `pass`, exit 0 and no skip, and
only with its log present: the log is the baseline's green output, which
the runner matches each EXPECT against (rule 17).
"""
import json
import os
import re
import shlex
import subprocess
import sys

PLAIN = re.compile(r"^[A-Za-z0-9_./=:,+@%-]+( +[A-Za-z0-9_./=:,+@%-]+)*$")


def main():
    justfile, steps_tsv, logs = sys.argv[1:4]
    checks = [c for c in sys.stdin.buffer.read().decode().split("\0") if c]
    passed = {}
    for line in open(steps_tsv):
        f = line.rstrip("\n").split("\t")
        if len(f) >= 5 and f[1] == "pass" and f[2] == "0" and f[4] == "":
            log = os.path.join(logs, f[0] + ".log")
            if os.path.isfile(log):
                passed[f[0]] = log
    dump = json.loads(subprocess.run(
        ["just", "--justfile", justfile, "--working-directory", os.path.dirname(os.path.abspath(justfile)),
         "--dump", "--dump-format", "json"],
        check=True, capture_output=True, text=True).stdout)
    recipes = dump["recipes"]
    s = dump["settings"]
    exports = s.get("export") or s.get("dotenv_load") or any(
        a.get("export") for a in dump["assignments"].values())

    def closure_passed(name, seen):
        for d in recipes[name]["dependencies"]:
            dep = d["recipe"]
            if dep in seen:
                continue
            seen.add(dep)
            if d["arguments"]:
                return False
            if recipes[dep]["body"] and dep not in passed:
                return False
            if not closure_passed(dep, seen):
                return False
        return True

    def body_line(r):
        if r["shebang"] or r["attributes"] or len(r["body"]) != 1 or exports:
            return None
        params = {}
        for p in r["parameters"]:
            if p["kind"] == "star":
                params[p["name"]] = ""
            elif isinstance(p["default"], str):
                params[p["name"]] = p["default"]
            else:
                return None
        out = ""
        for frag in r["body"][0]:
            if isinstance(frag, str):
                out += frag
            elif len(frag) == 1 and isinstance(frag[0], list) and frag[0][0] == "variable" \
                    and frag[0][1] in params:
                out += params[frag[0][1]]
            else:
                return None
        out = out.strip()
        if out.startswith("@"):
            out = out[1:]
        if out.startswith("-") or not PLAIN.match(out):
            return None
        return shlex.split(out)

    by_body = {}
    for name in passed:
        r = recipes.get(name)
        if r is None:
            continue
        b = body_line(r)
        if b:
            by_body.setdefault(tuple(b), name)

    for c in checks:
        try:
            t = shlex.split(c)
        except ValueError:
            t = None
        hit = None
        if t and t[0] == "just":
            rest = t[1:]
            nodeps = rest[:1] == ["--no-deps"]
            if nodeps:
                rest = rest[1:]
            if len(rest) == 1 and rest[0] in recipes and rest[0] in passed \
                    and recipes[rest[0]]["body"] \
                    and (nodeps or closure_passed(rest[0], {rest[0]})):
                hit = rest[0]
        elif t:
            hit = by_body.get(tuple(t))
        print(f"{hit}\t{passed[hit]}" if hit else "-")


if __name__ == "__main__":
    main()
