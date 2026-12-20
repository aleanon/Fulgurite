#!/usr/bin/env python3
"""The `just ci` cache: a step or selftest unit whose inputs did not change
is reused, not run (M103/T103.7-T103.11, docs/plan-ci-time-m103.md).

    ci_cache.py fingerprint PROBE_LOG CLEARED_ENV DRIVER     > fp.json
    ci_cache.py key READS REPO REV                           > key.json
    ci_cache.py lookup-step STEP REPO REV FP_JSON RECORDS LOGS_OUT
    ci_cache.py lookup-units TIER REPO REV FP_JSON RECORDS  < units  > answers
    ci_cache.py seal RECORD          (writes the record's own hash)
    ci_cache.py check-includes [ROOT]
    ci_cache.py --selftest

**The key** of a step (or unit) has four parts, all of which must match:

- `code`: one digest of every tracked file at REV that a compile could
  read -- every path but `docs/`, `book/`, `.github/`, the licences and any
  `*.md` (`compiled()`). A warm cargo build opens no source it does not
  recompile, so a step's recorded reads cannot say which sources it
  depends on; every step is keyed on all of them. `check-includes` (in
  `just static`) refuses a compile-time include of an excluded path, which
  would make that exclusion unsound.
- `files`: each excluded file the step opened (scripts/ci_reads.py), as its
  blob id at REV, or null if absent there.
- `dirs`: each directory the step listed, as a digest of its entries' names
  and types at REV, so a file added or removed there changes it.
- `env`: the run's fingerprint (`fingerprint`): toolchain and tool
  versions, the probe's capabilities, the cleared variables, the fonts, the
  GPU driver, the Vulkan loader, the Android SDK, Xephyr, the driver's
  blob, and the kept knobs.

A read set the recorder overflowed on is `complete: false` and never
reused. So the cache skips what a docs-only commit cannot change, and
nothing else: any change outside the excluded paths re-runs every step.

**Lookup** (`lookup-step`): the newest record (by date) in RECORDS that is
green, sealed and unedited (`hash`), whose STEP *ran* and passed (status
`pass`, no `reused`) with a complete key and a log whose sha256 matches;
the key is recomputed over that candidate's own paths at REV and compared
part by part. A reused result is never a candidate, so there are no chains.
Every refused candidate is printed with its reason, by name. On a hit the
candidate's log is copied to LOGS_OUT/STEP.log and the answer is one JSON
line; on a miss it exits 1.

`lookup-units` does the same per selftest unit (T103.11), reading
`unit\\twhat` lines (`baseline-<n>` with its check, `plant-<file>` with its
name), keyed by `what`, from the same tier step's `units` in each
candidate. A baseline hit returns its stored green output.
"""
import hashlib
import json
import os
import re
import shutil
import subprocess
import sys
import tempfile

EXCLUDED_DIRS = ("docs/", "book/", ".github/")


def compiled(path):
    """Could a compile read this tracked path? Everything but prose."""
    base = os.path.basename(path)
    return not (path.startswith(EXCLUDED_DIRS) or path.endswith(".md") or base.startswith("LICENSE"))


def sha256(data):
    return hashlib.sha256(data if isinstance(data, bytes) else data.encode()).hexdigest()


def file_sha(path):
    try:
        with open(path, "rb") as f:
            return sha256(f.read())
    except OSError:
        return None


class Tree:
    """REV's tracked paths: blobs, and each directory's entries."""

    def __init__(self, repo, rev):
        out = subprocess.run(["git", "-C", repo, "ls-tree", "-r", "-t", "-z", "--full-tree", rev],
                             capture_output=True, check=True).stdout.decode("utf-8", "surrogateescape")
        self.blobs, self.children = {}, {}
        for ent in out.split("\0"):
            if not ent:
                continue
            meta, path = ent.split("\t", 1)
            mode, kind, oid = meta.split()
            parent = os.path.dirname(path) or "."
            self.children.setdefault(parent, []).append(f"{kind} {os.path.basename(path)}")
            if kind == "blob":
                self.blobs[path] = f"{mode} {oid}"
            elif kind == "tree":
                self.children.setdefault(path, [])
        self.children.setdefault(".", [])
        self.code = sha256("\n".join(f"{v} {p}" for p, v in sorted(self.blobs.items()) if compiled(p)))

    def blob(self, path):
        return self.blobs.get(path)

    def listing(self, d):
        c = self.children.get(os.path.normpath(d))
        return None if c is None else sha256("\n".join(sorted(c)))


def load_reads(path):
    files, dirs, complete = set(), set(), True
    with open(path) as f:
        for line in f.read().splitlines():
            if line.startswith("! "):
                complete = False
            elif line.startswith("f "):
                files.add(line[2:])
            elif line.startswith("d "):
                dirs.add(os.path.normpath(line[2:]))
    return files, dirs, complete


def make_key(files, dirs, complete, tree, fp_hash):
    return {
        "code": tree.code,
        "files": {p: tree.blob(p) for p in sorted(files) if not compiled(p)},
        "dirs": {d: tree.listing(d) for d in sorted(dirs)},
        "env": fp_hash,
        "complete": complete,
    }


def differs(old, tree, fp_hash):
    """Why OLD no longer holds at TREE, or None. The first reason, by name."""
    if not old.get("complete"):
        return "its read set was incomplete (the recorder overflowed)"
    if old.get("env") != fp_hash:
        return "the environment fingerprint differs"
    if old.get("code") != tree.code:
        return "a file a compile could read changed (the code digest)"
    for p, v in old.get("files", {}).items():
        now = tree.blob(p)
        if now != v:
            return f"a file it read changed: {p}" + (" (deleted)" if now is None else (" (added)" if v is None else ""))
    for d, v in old.get("dirs", {}).items():
        if tree.listing(d) != v:
            return f"a directory it listed changed: {d}"
    return None


# --- the fingerprint ---------------------------------------------------------------


def run(cmd):
    try:
        r = subprocess.run(cmd, capture_output=True, text=True, timeout=60)
        return (r.stdout + r.stderr).strip()
    except (OSError, subprocess.TimeoutExpired) as e:
        return f"<{type(e).__name__}>"


def read(path):
    try:
        with open(path, errors="replace") as f:
            return f.read().strip()
    except OSError:
        return "<absent>"


def android():
    sdk = os.environ.get("ANDROID_HOME") or os.environ.get("ANDROID_SDK_ROOT") or os.path.expanduser("~/Android/Sdk")
    props = []
    for sub in ("ndk", "system-images", "platforms", "build-tools", "emulator", "platform-tools"):
        top = os.path.join(sdk, sub)
        for dirpath, _, names in os.walk(top):
            if "source.properties" in names:
                props.append(os.path.relpath(dirpath, sdk) + ":" + sha256(read(os.path.join(dirpath, "source.properties"))))
    return sorted(props) or ["<no sdk>"]


KEPT = ("FULGURITE_ALLOW_SKIP", "FULGURITE_LIVE_PORT_RANGE", "CI_STEP_TIMEOUT", "FULGURITE_LIVE_LANES")


def fingerprint(probe_log, cleared, driver):
    fp = {
        "rustc": run(["rustc", "-vV"]),
        "cargo": run(["cargo", "-V"]),
        "just": run(["just", "--version"]),
        "nextest": run(["cargo", "nextest", "--version"]),
        "python": run([sys.executable, "--version"]),
        "kernel": run(["uname", "-r"]),
        "probe": read(probe_log),
        "cleared": read(cleared),
        "fonts": sha256(run(["fc-list"])),
        "gpu_driver": read("/proc/driver/nvidia/version"),
        "vulkan_loader": run(["dpkg-query", "-W", "-f", "${Version}", "libvulkan1"]),
        "mesa": run(["dpkg-query", "-W", "-f", "${Version}", "mesa-vulkan-drivers"]),
        "android": android(),
        "xephyr": run(["dpkg-query", "-W", "-f", "${Version}", "xserver-xephyr"]),
        "driver": driver,
        "kept": {k: os.environ.get(k) for k in KEPT},
    }
    fp["hash"] = sha256(json.dumps({k: v for k, v in fp.items() if k != "hash"}, sort_keys=True))
    return fp


# --- records -----------------------------------------------------------------------


def store(base, path):
    """Keep PATH's bytes as BASE/cache/<sha256>, which no run wipes (a run
    clears its own commit's log directory first); answers the hash."""
    h = file_sha(path)
    if h:
        dst = os.path.join(base, "cache", h)
        if not os.path.exists(dst):
            os.makedirs(os.path.dirname(dst), exist_ok=True)
            shutil.copyfile(path, dst + ".tmp")
            os.replace(dst + ".tmp", dst)
    return h


def stored(base, h):
    """The stored bytes' path, if they are still there and still those."""
    p = os.path.join(base, "cache", h or "-")
    return p if h and file_sha(p) == h else None


def record_hash(rec):
    return sha256(json.dumps({k: v for k, v in rec.items() if k != "hash"}, sort_keys=True))


def seal(path):
    rec = json.load(open(path))
    rec["hash"] = record_hash(rec)
    json.dump(rec, open(path, "w"), indent=1)


def candidates(records_dir, say):
    """Every run's record (RECORDS/runs/, which ci.sh keeps apart from the
    `<sha>.json` a later run at the commit replaces), newest first, with the
    refusals that hold for every step."""
    recs = []
    runs = os.path.join(records_dir, "runs")
    for name in (os.listdir(runs) if os.path.isdir(runs) else []):
        if not name.endswith(".json"):
            continue
        path = os.path.join(runs, name)
        try:
            rec = json.load(open(path))
        except (OSError, ValueError):
            continue
        if not isinstance(rec, dict) or "steps" not in rec:
            continue
        recs.append((rec.get("date", ""), name, path, rec))
    recs.sort(key=lambda r: (r[0], r[1]), reverse=True)
    out = []
    for _, name, path, rec in recs:
        if "hash" not in rec:
            continue  # before the cache: no keys either
        if rec["hash"] != record_hash(rec):
            say(f"{name}: refused -- the record was edited after its run (its hash does not match)")
            continue
        if not rec.get("green"):
            say(f"{name}: refused -- the record is not green")
            continue
        out.append((name, path, rec))
    return out


def lookup_step(step, repo, rev, fp_hash, records_dir, logs_out, say=print):
    tree = Tree(repo, rev)
    base = records_dir
    for name, path, rec in candidates(records_dir, say):
        ent = next((s for s in rec["steps"] if s.get("name") == step), None)
        if ent is None:
            continue
        if ent.get("reused"):
            say(f"{name}: refused for {step} -- its {step} was itself reused (no chains)")
            continue
        if ent.get("status") != "pass" or ent.get("exit") != 0 or ent.get("skips"):
            say(f"{name}: refused for {step} -- its {step} did not pass ({ent.get('status')})")
            continue
        key = ent.get("key")
        if not key:
            say(f"{name}: refused for {step} -- no key recorded")
            continue
        why = differs(key, tree, fp_hash)
        if why:
            say(f"{name}: refused for {step} -- {why}")
            continue
        log = stored(base, ent.get("log_sha256"))
        if not log:
            say(f"{name}: refused for {step} -- its log is gone or changed (cache/{ent.get('log_sha256')})")
            continue
        if logs_out:
            # Verbatim: T103.3 reads a passed step's log as a baseline's green
            # output; where it came from is in the record and in cache.txt.
            shutil.copyfile(log, os.path.join(logs_out, f"{step}.log"))
        return {"from": rec["sha"], "record": name, "date": rec.get("date"), "key_hash": sha256(json.dumps(key, sort_keys=True))}
    return None


TIER_STEP = {"static": "selftest", "build": "selftest-build", "slow": "selftest-slow"}


def lookup_units(tier, repo, rev, fp_hash, records_dir, units, say=print):
    """UNITS is [(unit, what)]; answers one entry per unit: None or a hit."""
    tree = Tree(repo, rev)
    step = TIER_STEP[tier]
    cands = []
    for name, path, rec in candidates(records_dir, lambda m: None):
        ent = next((s for s in rec["steps"] if s.get("name") == step), None)
        if ent and not ent.get("reused") and ent.get("status") == "pass" and ent.get("units"):
            cands.append((name, rec, {(u["kind"], u["what"]): u for u in ent["units"]}))
    out = []
    for unit, what in units:
        kind = "baseline" if unit.startswith("baseline-") else "plant"
        hit = None
        for name, rec, byw in cands:
            u = byw.get((kind, what))
            if u is None:
                continue
            if u.get("reused"):
                continue  # never a source
            if u.get("outcome") != "ok" or not u.get("key"):
                continue
            why = differs(u["key"], tree, fp_hash)
            if why:
                say(f"{unit} ({what}): {name} refused -- {why}")
                continue
            if kind == "baseline":
                outp = stored(records_dir, u.get("out_sha256"))
                if not outp:
                    say(f"{unit} ({what}): {name} refused -- its stored green output is gone or changed")
                    continue
                hit = {"from": rec["sha"], "out": outp}
            else:
                hit = {"from": rec["sha"]}
            break
        out.append(hit)
    return out


# --- the include guard ----------------------------------------------------------------

RAW = re.compile(r'\br(#+)"(.*?)"\1', re.S)


def blank_raw(text):
    """A raw string's contents are data (a scan's fixture), not an include:
    blanked, newlines kept so line numbers hold."""
    return RAW.sub(lambda m: re.sub(r"[^\n]", " ", m.group(0)), text)


INCLUDE = re.compile(r'(?:include(?:_str|_bytes)?!|include_lss!\s*\(\s*[A-Za-z_][\w:]*\s*,)\s*\(?\s*"([^"]+)"|#\[path\s*=\s*"([^"]+)"\]')


def check_includes(root):
    """Every compile-time include in a tracked `.rs` file must name a path
    `compiled()` keeps: one into docs/, book/ or a `.md` would be a source
    the cache's code digest cannot see."""
    files = subprocess.run(["git", "-C", root, "ls-files", "-z", "*.rs"], capture_output=True, check=True).stdout.decode().split("\0")
    bad, n = [], 0
    for f in files:
        if not f:
            continue
        try:
            text = blank_raw(open(os.path.join(root, f), errors="replace").read())
        except OSError:
            continue
        for m in INCLUDE.finditer(text):
            target = m.group(1) or m.group(2)
            n += 1
            rel = os.path.normpath(os.path.join(os.path.dirname(f), target))
            if not compiled(rel):
                line = text.count("\n", 0, m.start()) + 1
                bad.append(f"{f}:{line}: includes {target} ({rel}), which the cache's code digest does not cover")
    for b in bad:
        print(b)
    print(f"ci-cache includes: {n} compile-time includes, {len(bad)} outside the code digest")
    return 1 if bad else 0


# --- self-test -------------------------------------------------------------------------


def selftest():
    """Every way a key can go stale, on canned records in a scratch repo; each
    must refuse BY NAME, and the accepting case must reuse (T103.10)."""
    ok = True
    tmp = tempfile.mkdtemp(prefix="ci-cache-selftest-")
    try:
        repo = os.path.join(tmp, "repo")
        recs = os.path.join(tmp, "ci")
        os.makedirs(os.path.join(repo, "docs"))
        os.makedirs(os.path.join(repo, "crates/a/src"))
        os.makedirs(recs)

        def git(*a):
            return subprocess.run(["git", "-C", repo, *a], capture_output=True, text=True, check=True).stdout.strip()

        def write(p, t):
            os.makedirs(os.path.dirname(os.path.join(repo, p)), exist_ok=True)
            open(os.path.join(repo, p), "w").write(t)

        git("init", "-q")
        git("config", "user.email", "t@t")
        git("config", "user.name", "t")
        write("docs/plan.md", "v1\n")
        write("docs/other.md", "v1\n")
        write("crates/a/src/lib.rs", "// 1\n")
        git("add", "-A")
        git("commit", "-qm", "base")
        base = git("rev-parse", "HEAD")
        fp = {"hash": "fp1"}

        def reads(*lines):
            p = os.path.join(tmp, "r.reads")
            open(p, "w").write("".join(l + "\n" for l in lines))
            return p

        def record(sha, steps, green=True, date="2026-12-20T00:00:00", edit=None):
            rec = {"sha": sha, "date": date, "green": green, "steps": steps}
            rec["hash"] = record_hash(rec)
            if edit:
                edit(rec)
            for s in steps:
                lp = os.path.join(tmp, f"{s['name']}.log")
                open(lp, "w").write(f"{s['name']} ok\n")
                store(recs, lp)
            os.makedirs(os.path.join(recs, "runs"), exist_ok=True)
            json.dump(rec, open(os.path.join(recs, "runs", f"{sha}.{date}.json"), "w"))

        def step(name, rd, status="pass", **kw):
            files, dirs, complete = load_reads(rd)
            k = make_key(files, dirs, complete, Tree(repo, base), fp["hash"])
            e = {"name": name, "status": status, "exit": 0 if status == "pass" else 1, "skips": [], "key": k,
                 "log_sha256": sha256(f"{name} ok\n")}
            e.update(kw)
            return e

        static = step("static", reads("f docs/plan.md", "f scripts/x.sh", "d docs"))
        thumb = step("thumb", reads("f crates/a/src/lib.rs", "d crates/a/src"))

        def case(name, rev_edit, step_name, want, setup=None, fp_now="fp1"):
            nonlocal ok
            shutil.rmtree(recs)
            os.makedirs(recs)
            if setup:
                setup()
            else:
                record(base, [static, thumb])
            git("checkout", "-q", "--detach", base)
            if rev_edit:
                rev_edit()
                git("add", "-A")
                git("commit", "-qm", name)
            rev = git("rev-parse", "HEAD")
            said = []
            hit = lookup_step(step_name, repo, rev, fp_now, recs, None, say=said.append)
            got = "reused" if hit else "; ".join(said) or "no candidate"
            good = (hit is not None) if want == "reused" else (hit is None and re.search(want, got) is not None)
            ok &= good
            print(f"ci-cache selftest: {name}: {'ok' if good else 'WRONG'} -- {step_name}: {got}")

        case("nothing changed", None, "static", "reused")
        case("a docs-only commit the step did not read", lambda: write("docs/other.md", "v2\n"), "thumb", "reused")
        case("the accepting case: a plan edit re-runs static", lambda: write("docs/plan.md", "v2\n"), "static",
             r"a file it read changed: docs/plan\.md")
        case("the accepting case: a plan edit reuses thumb", lambda: write("docs/plan.md", "v2\n"), "thumb", "reused")
        case("a file the step read, edited", lambda: write("docs/plan.md", "v3\n"), "static", r"a file it read changed: docs/plan\.md$")
        case("a file added to a directory the step listed", lambda: write("docs/new.md", "x\n"), "static",
             r"a directory it listed changed: docs$")
        case("a file the step read, deleted", lambda: os.remove(os.path.join(repo, "docs/plan.md")), "static",
             r"a file it read changed: docs/plan\.md \(deleted\)")
        case("a source changed (warm build saw none of it)", lambda: write("crates/a/src/lib.rs", "// 2\n"), "thumb",
             r"a file a compile could read changed")
        case("the fingerprint changed", None, "thumb", r"the environment fingerprint differs", fp_now="fp2")
        case("the candidate record not green", None, "thumb", r"the record is not green",
             setup=lambda: record(base, [static, thumb], green=False))
        case("the candidate's step failed", None, "thumb", r"did not pass \(fail\)",
             setup=lambda: record(base, [static, step("thumb", reads("f crates/a/src/lib.rs"), status="fail")]))
        case("the candidate's step skipped", None, "thumb", r"did not pass \(skip\)",
             setup=lambda: record(base, [static, step("thumb", reads("f crates/a/src/lib.rs"), status="skip")]))
        case("the candidate's step was itself reused", None, "thumb", r"was itself reused \(no chains\)",
             setup=lambda: record(base, [static, dict(thumb, reused={"from": "x"})]))
        case("a later run at the commit reused it: the run that ran is still found", None, "thumb", "reused",
             setup=lambda: (record(base, [static, thumb], date="2026-12-20T00:00:00"),
                            record(base, [static, dict(thumb, reused={"from": base})], date="2026-12-20T01:00:00")))
        case("the record edited after the run", None, "thumb", r"edited after its run",
             setup=lambda: record(base, [static, thumb], edit=lambda r: r.update(green=True, seconds=1)))
        case("the recorder overflowed", None, "static", r"incomplete",
             setup=lambda: record(base, [step("static", reads("! overflow", "f docs/plan.md"))]))
        case("the candidate's log is gone", None, "thumb", r"its log is gone",
             setup=lambda: (record(base, [static, thumb]), os.remove(os.path.join(recs, "cache", sha256("thumb ok\n")))))

        # The fingerprint reads the tools on PATH: a fake `rustc -vV` first.
        fake = os.path.join(tmp, "bin")
        os.makedirs(fake)
        open(os.path.join(fake, "rustc"), "w").write("#!/bin/sh\necho 'rustc 0.0.0-fake'\n")
        os.chmod(os.path.join(fake, "rustc"), 0o755)
        a = fingerprint("/dev/null", "/dev/null", "d")
        old = os.environ["PATH"]
        os.environ["PATH"] = fake + os.pathsep + old
        try:
            b = fingerprint("/dev/null", "/dev/null", "d")
        finally:
            os.environ["PATH"] = old
        good = a["hash"] != b["hash"] and b["rustc"] == "rustc 0.0.0-fake"
        ok &= good
        print(f"ci-cache selftest: a fake rustc first on PATH changes the fingerprint: {'ok' if good else 'WRONG'} "
              f"-- {a['rustc'].splitlines()[0] if a['rustc'] else '?'} -> {b['rustc']}")

        # Units (T103.11): the same rules at the plant's level.
        shutil.rmtree(recs)
        os.makedirs(recs)
        rd = reads("f docs/plan.md")
        files, dirs, complete = load_reads(rd)
        k = make_key(files, dirs, complete, Tree(repo, base), "fp1")
        outp = os.path.join(tmp, "baseline-1.out")
        open(outp, "w").write("green\n")
        store(recs, outp)
        units = [
            {"unit": "baseline-1", "kind": "baseline", "what": "./check.sh", "outcome": "ok", "key": k,
             "out_sha256": sha256("green\n")},
            {"unit": "plant-p", "kind": "plant", "what": "static/p", "outcome": "ok", "key": k},
            {"unit": "plant-q", "kind": "plant", "what": "static/q", "outcome": "ok", "key": k, "reused": {"from": "x"}},
            {"unit": "plant-r", "kind": "plant", "what": "static/r", "outcome": "bad", "key": k},
        ]
        record(base, [{"name": "selftest", "status": "pass", "exit": 0, "skips": [], "units": units}])
        ask = [("baseline-1", "./check.sh"), ("plant-p", "static/p"), ("plant-q", "static/q"), ("plant-r", "static/r")]
        got = lookup_units("static", repo, base, "fp1", recs, ask, say=lambda m: None)
        want = [True, True, False, False]
        good = [g is not None for g in got] == want and open(got[0]["out"]).read() == "green\n"
        ok &= good
        print(f"ci-cache selftest: units unchanged: baseline and plant reused, a reused or red unit never a source: "
              f"{'ok' if good else 'WRONG'} -- {[g is not None for g in got]}")
        git("checkout", "-q", "--detach", base)
        write("docs/plan.md", "v9\n")
        git("commit", "-qam", "u")
        said = []
        got = lookup_units("static", repo, git("rev-parse", "HEAD"), "fp1", recs, ask[:2], say=said.append)
        good = got == [None, None] and any("a file it read changed: docs/plan.md" in s for s in said)
        ok &= good
        print(f"ci-cache selftest: a unit's read file edited re-runs it by name: {'ok' if good else 'WRONG'} -- {said[:1]}")
        os.remove(os.path.join(recs, "cache", sha256("green\n")))
        said = []
        got = lookup_units("static", repo, base, "fp1", recs, ask[:1], say=said.append)
        good = got == [None] and any("stored green output is gone" in s for s in said)
        ok &= good
        print(f"ci-cache selftest: a baseline whose stored output is gone re-runs: {'ok' if good else 'WRONG'} -- {said[:1]}")
    finally:
        shutil.rmtree(tmp, ignore_errors=True)
    print(f"ci-cache selftest: {'all cases as expected' if ok else 'a case went WRONG'}")
    return 0 if ok else 1


def main():
    a = sys.argv[1:]
    if a == ["--selftest"]:
        return selftest()
    cmd = a[0] if a else ""
    if cmd == "fingerprint":
        json.dump(fingerprint(*a[1:4]), sys.stdout, indent=1)
        return 0
    if cmd == "key":
        rd, repo, rev, fp_hash = a[1:5]
        files, dirs, complete = load_reads(rd)
        json.dump(make_key(files, dirs, complete, Tree(repo, rev), fp_hash), sys.stdout)
        return 0
    if cmd == "lookup-step":
        step, repo, rev, fpj, recs, logs_out = a[1:7]
        hit = lookup_step(step, repo, rev, json.load(open(fpj))["hash"], recs, logs_out,
                          say=lambda m: print(f"ci-cache: {m}", file=sys.stderr))
        if hit:
            print(json.dumps(hit))
            return 0
        return 1
    if cmd == "lookup-units":
        tier, repo, rev, fpj, recs = a[1:6]
        units = [tuple(l.rstrip("\n").split("\t", 1)) for l in sys.stdin if l.strip()]
        got = lookup_units(tier, repo, rev, json.load(open(fpj))["hash"], recs, units,
                           say=lambda m: print(f"ci-cache: {m}", file=sys.stderr))
        for h in got:
            print("-" if h is None else f"hit\t{h['from']}\t{h.get('out', '')}")
        return 0
    if cmd == "seal":
        seal(a[1])
        return 0
    if cmd == "check-includes":
        return check_includes(a[1] if len(a) > 1 else ".")
    print(__doc__, file=sys.stderr)
    return 2


if __name__ == "__main__":
    sys.exit(main())
