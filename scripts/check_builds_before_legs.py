#!/usr/bin/env python3
"""**Every live script builds before its first leg** -- M102/T102.13
(R-g-close-52; R-g-close-28 was idle-count's instance).

A build between legs compiles whatever the tree holds by then, so a
source edit made while the script runs fails a later leg (one T92.35 run
died that way). This holds every script under `scripts/` that runs a leg
(`launch.py ... --leg`) to: no `cargo build`/`rustc`/`run` executes
after the first leg, where a call to a shell function counts as what its
body does (a function that builds is a build; one that runs a leg is a
leg).

It reads the script's text, so it cannot see a build hidden behind
`eval`, a variable holding a command, or another script it sources; each
such script would say so beside its build. A script whose later builds are
the subject of the test (a hot window rebuilding its own copy) is exempt
by name in EXEMPT, with the reason, and must build from a snapshot taken
before its first leg.

Usage: check_builds_before_legs.py [--selftest] [script ...]
"""
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
# `leg_bin` is `scripts/live/leg_bins.sh`'s, a sourced build this reader
# cannot follow into.
BUILD = re.compile(r"\bcargo\s+(?:\+\S+\s+)?(?:build|rustc|run)\b|(?<![\w-])leg_bin(?![\w-])")
LEG = re.compile(r"--leg\b")
FUNC = re.compile(r"^\s*(?:function\s+)?([A-Za-z_][A-Za-z0-9_]*)\s*\(\)\s*\{")

# Scripts whose builds between legs are what they test, each with why.
EXEMPT = {
    "hot_window_drive.sh": "each leg edits and rebuilds a copy of the fixture, as the live window does; "
    "the copy and the framework it builds against are a snapshot taken before the first leg",
}


def strip(line):
    """The line without a trailing comment (a `#` after whitespace)."""
    out, q = [], None
    for i, c in enumerate(line):
        if q:
            if c == q:
                q = None
        elif c in "'\"":
            q = c
        elif c == "#" and (i == 0 or line[i - 1].isspace()):
            break
        out.append(c)
    return "".join(out)


def functions(lines):
    """{name: (first, last)} line ranges of top-level function bodies,
    closed by the first line that is `}` alone at the definition's indent."""
    out, i = {}, 0
    while i < len(lines):
        m = FUNC.match(lines[i])
        if m and lines[i].rstrip().endswith("}") and lines[i].count("{") == lines[i].count("}"):
            # A one-line function, `want() { [[ ... ]]; }`.
            out[m.group(1)] = (i, i)
        elif m:
            indent = len(lines[i]) - len(lines[i].lstrip())
            j = i + 1
            while j < len(lines) and not (lines[j].strip() == "}" and len(lines[j]) - len(lines[j].lstrip()) == indent):
                j += 1
            out[m.group(1)] = (i, j)
            i = j
        i += 1
    return out


def body(lines, s, e):
    """A function's body: the lines between its braces, or what follows
    the `{` of a one-line function."""
    if s == e:
        return lines[s].split("{", 1)[1]
    return "\n".join(lines[s + 1 : e])


def check(path):
    lines = [strip(l) for l in path.read_text().splitlines()]
    fns = functions(lines)
    inside = set()
    for a, b in fns.values():
        inside.update(range(a, b + 1))

    def does(text, seen=()):
        """(builds, legs) a line does, counting the functions it calls."""
        b, l = bool(BUILD.search(text)), bool(LEG.search(text))
        for name, (s, e) in fns.items():
            if name in seen or not re.search(r"(?<![\w-])" + re.escape(name) + r"(?![\w-])", text):
                continue
            bb, bl = does(body(lines, s, e), seen + (name,))
            b, l = b or bb, l or bl
        return b, l

    first, bad = None, []
    for n, text in enumerate(lines):
        if n in inside or not text.strip():
            continue
        b, l = does(text)
        if b and first is not None:
            bad.append((n + 1, text.strip()))
        if l and first is None:
            first = n + 1
    return first, bad


def selftest():
    import tempfile

    cases = {
        "red": ("cargo build -p a\n$L --leg one\ncargo build -p b\n$L --leg two\n", 1),
        "green": ("cargo build -p a\ncargo build -p b\n$L --leg one\n$L --leg two\n", 0),
        "red-fn": ("b() {\n    cargo build -p x\n}\nleg() {\n    $L --leg x\n}\nleg\nb\n", 1),
        "green-fn": ("b() {\n    cargo build -p x\n}\nb\nfor x in 1 2; do\n    $L --leg x\ndone\n", 0),
        "red-loop": ("for s in a b; do\n    cargo build -p $s\n    $L --leg $s\ndone\n", 1),
        "comment": ("$L --leg one\n# cargo build -p not-a-build\necho done\n", 0),
"one-line-fn": ("want() { [[ $1 ]]; }\nb() {\n    cargo build -p x\n}\nb\n$L --leg one\nwant x && $L --leg two\n", 0),
        "red-both": ("run() {\n    cargo build -p $1\n    $L --leg $1\n}\nrun a\nrun b\n", 1),
    }
    ok = True
    with tempfile.TemporaryDirectory() as d:
        for name, (src, want) in cases.items():
            p = Path(d) / (name + ".sh")
            p.write_text(src)
            got = len(violations(p)[1])
            mark = "ok" if got == want else "WRONG"
            ok &= got == want
            print(f"check_builds_before_legs selftest {name}: {got} build(s) after the first leg (want {want}) {mark}")
    return ok


def violations(path):
    """The first leg's line, and every build that can run after it: by
    line order, and inside a loop whose body also runs a leg (its second
    pass builds after its first leg, whatever the order inside it)."""
    first, bad = check(path)
    return first, sorted(set(bad) | set(loops_flag(path)))


def loops_flag(path):
    """Builds inside a `for`/`while` loop whose body also runs a leg: the
    second pass builds after the first leg, whatever the line order."""
    lines = [strip(l) for l in path.read_text().splitlines()]
    fns = functions(lines)
    out, stack = [], []
    for n, text in enumerate(lines):
        t = text.strip()
        if re.match(r"^(for|while|until)\b", t):
            stack.append((n, [], []))
        if stack:
            b = bool(BUILD.search(t)) or any(
                re.search(r"(?<![\w-])" + re.escape(f) + r"(?![\w-])", t) and BUILD.search(body(lines, s, e))
                for f, (s, e) in fns.items()
            )
            l = bool(LEG.search(t)) or any(
                re.search(r"(?<![\w-])" + re.escape(f) + r"(?![\w-])", t) and LEG.search(body(lines, s, e))
                for f, (s, e) in fns.items()
            )
            if b:
                stack[-1][1].append((n + 1, t))
            if l:
                stack[-1][2].append(n + 1)
        if re.match(r"^done\b", t) and stack:
            _, builds, legs = stack.pop()
            if builds and legs:
                out.extend(builds)
            elif stack:
                stack[-1][1].extend(builds)
                stack[-1][2].extend(legs)
    return out


def main(argv):
    if argv[:1] == ["--selftest"]:
        # The loop case is the loop reader's.
        cases_ok = selftest()
        return 0 if cases_ok else 1
    paths = [Path(a) for a in argv] or sorted(p for p in (ROOT / "scripts").glob("*.sh") if LEG.search(p.read_text()))
    fails = 0
    for p in paths:
        if p.name in EXEMPT:
            print(f"check_builds_before_legs: {p.name}: exempt ({EXEMPT[p.name]})")
            continue
        first, bad = violations(p)
        if bad:
            fails += 1
            for n, t in bad:
                print(f"check_builds_before_legs: {p.relative_to(ROOT) if p.is_absolute() else p}:{n}: builds after a leg (the first is line {first}): {t}")
    print(f"check_builds_before_legs: {'FAIL' if fails else 'ok'} -- {len(paths)} scripts with legs, {fails} building after their first leg")
    return 1 if fails else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
