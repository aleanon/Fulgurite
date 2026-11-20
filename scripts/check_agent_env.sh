#!/usr/bin/env bash
# M48/T48.11 (R13-F10): one environment variable names the agent's address.
#
# Launchers read `FULGURITE_AGENT` (showcase, tasks-demo, hot-window,
# panic-app) while counter-window, the client and the drive runner read
# `FULGURITE_AGENT_ADDR` -- so `FULGURITE_AGENT_ADDR=... showcase` bound one port
# while the client dialled another. The window reads `FULGURITE_AGENT_ADDR` in
# one place, `fulgurite-winit`'s `start`, and honours the old name for
# one release with a deprecation line (docs/plan-agent-truth.md §2.5).
#
# Fails on any code line outside crates/fulgurite-winit that names the
# bare `FULGURITE_AGENT` (not `FULGURITE_AGENT_ADDR`, `FULGURITE_AGENT_ALLOW_REMOTE`).
# **Positive control**: it must find the shim inside the winit crate, or
# it is blind and fails as such.
#
# M92/T92.95 (R-g-robust-2): and no example reaches the window crate's
# `agent` feature except through a feature of its own. Five named it on
# their `fulgurite-winit` dependency line, so the tally -- the example a
# consumer copies -- linked an unauthenticated endpoint into every release
# build, with no feature asked. An example's `agent` feature forwards it;
# the dependency line names none. **Positive control**: at least one
# example's own feature must forward `fulgurite-winit/agent`, or the parse
# is blind.
set -euo pipefail
cd "$(cd "$(dirname "$0")/.." && pwd)"

pat='FULGURITE_AGENT([^_A-Za-z0-9]|$)'
files=$(find crates examples fixtures scripts benches* -type f \( -name '*.rs' -o -name '*.py' -o -name '*.sh' \) \
    -not -path '*/target/*' -not -path 'scripts/check_agent_env.sh' -not -path 'scripts/selftest/*' 2>/dev/null | sort)
bad=0
shim=0
for f in $files justfile; do
    while IFS= read -r hit; do
        [ -z "$hit" ] && continue
        case "$f" in
            crates/fulgurite-winit/*) shim=$((shim + 1)) ;;
            *) echo "agent-env: $f:$hit"; bad=$((bad + 1)) ;;
        esac
    done < <(grep -nE "$pat" "$f" || true)
done
echo "agent-env: $bad reader(s) outside the window crate / bound 0; shim sites in the window crate: $shim (must be >= 1)"
if [ "$shim" -eq 0 ]; then
    echo "agent-env: found no FULGURITE_AGENT shim in crates/fulgurite-winit -- the check is blind" >&2
    exit 1
fi
if [ "$bad" -ne 0 ]; then
    echo "agent-env: read FULGURITE_AGENT_ADDR through fulgurite-winit (Program::agent is the default)" >&2
    exit 1
fi

python3 - <<'PY'
import glob, re, sys
bad, forwarded, seen = 0, 0, 0
for path in sorted(glob.glob("examples/*/Cargo.toml")):
    section = ""
    for n, line in enumerate(open(path, encoding="utf-8"), 1):
        code = line.split("#", 1)[0]
        m = re.match(r"\s*\[([^\]]+)\]", code)
        if m:
            section = m.group(1).strip()
            continue
        if re.match(r"\s*fulgurite-winit\s*=", code) and "dependencies" in section:
            seen += 1
            feats = re.search(r"features\s*=\s*\[([^\]]*)\]", code)
            if feats and re.search(r'"agent"', feats.group(1)):
                print(f"agent-env: {path}:{n}: the fulgurite-winit dependency turns on `agent` -- "
                      f"forward it from a feature of the example's own")
                bad += 1
        if section == "features" and re.search(r'"fulgurite-winit/agent"', code):
            forwarded += 1
print(f"agent-env: {seen} examples' fulgurite-winit dependencies, {bad} turning on `agent` / bound 0; "
      f"{forwarded} example feature(s) forwarding it (must be >= 1)")
if forwarded < 1:
    sys.exit("agent-env: no example forwards fulgurite-winit/agent from a feature -- the check is blind")
if bad:
    sys.exit("agent-env: an example must reach the agent endpoint only through a feature of its own (M92/T92.95)")
PY
