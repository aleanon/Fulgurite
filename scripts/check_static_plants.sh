#!/usr/bin/env bash
# M91/T91.53 (R-scripts-gates-9): every check in `just static` has a
# planted-violation self-test in scripts/selftest/plants/, or is itself a
# self-test of canned input. Since M98/T98.7, every scan in `just scans`
# too: the structural scans left `static` for the parsed source index, and
# their plants with them (into the `build` tier).
#
# AGENT.md said so from M43 on, and eight checks had no plant
# (check_one_agent_server, check_idle_citations, check_agent_env,
# check_agent_methods, check_observe, check_on_event_tests,
# check_fill_paint, check_tray_cost) -- a claim nothing held the recipe
# to. This reads the recipe, so a check added to it without a plant is
# named here.
#
# A command is planted when some plant's CHECK starts with it (the
# ledger's plants add `--repo ../../..`). SELF lists the commands that
# judge canned replies both ways and so need no plant of their own.
set -euo pipefail
cd "$(cd "$(dirname "$0")/.." && pwd)"

# The justfile read; `--selftest` points it at canned copies with
# `--justfile <file>` (an argument, not an environment knob, so nothing
# inherited can narrow `just static`).
JF=justfile
if [ "${1:-}" = "--justfile" ]; then JF="${2:?--justfile needs a file}"; shift 2; fi

# --selftest (M99/R-n-close-1): the accepting direction cannot be a plant
# (the runner scores a plant that stays green as a failure), so the check
# judges two canned justfiles itself, both made from the real one with
# `static:`'s dependency spelled on a continued line (`static: \`, then
# `    planted-dep`): one whose dependency runs a planted check must be
# accepted with one command more than the tree, and one whose dependency
# runs an unplanted check must be refused, naming that check and nothing
# else.
if [ "${1:-}" = "--selftest" ]; then
    tmp=$(mktemp -d); trap 'rm -rf "$tmp"' EXIT
    base=$("$0" | tail -n 1 | sed -nE 's/^static-plants: ([0-9]+) checks.*/\1/p')
    [ -n "$base" ] || { echo "static-plants selftest: the tree's own run printed no count" >&2; exit 1; }
    canned() { # $1 = the dependency's command
        python3 - "$1" > "$tmp/justfile" <<'PY'
import sys
s = open("justfile").read()
assert "\nstatic:\n" in s, "no `static:` header to rewrite"
s = s.replace("\nstatic:\n", "\nstatic: \\\n    planted-dep\n", 1)
print(s + "\nplanted-dep:\n    " + sys.argv[1])
PY
    }
    bad=0
    canned ./scripts/check_no_unsafe.sh
    out=$("$0" --justfile "$tmp/justfile" 2>&1) && rc=0 || rc=$?
    want="$((base + 1)) checks"
    if [ $rc -ne 0 ] || ! grep -q "$want.* 0 with neither" <<<"$out"; then
        echo "static-plants selftest: a planted check in a dependency on a continued line was refused (rc $rc, want \"$want ... 0 with neither\"):" >&2
        printf '%s\n' "$out" >&2; bad=1
    else
        echo "static-plants selftest: accepted, a planted check in a continued-line dependency -- $(tail -n 1 <<<"$out")"
    fi
    canned ./scripts/check_planted_in_a_dep.sh
    out=$("$0" --justfile "$tmp/justfile" 2>&1) && rc=0 || rc=$?
    named=$(grep -c 'with no plant' <<<"$out" || true)
    if [ $rc -eq 0 ] || ! grep -qF '`./scripts/check_planted_in_a_dep.sh` is in' <<<"$out" || [ "$named" -ne 1 ]; then
        echo "static-plants selftest: an unplanted check in a continued-line dependency was not refused by name alone (rc $rc, $named named):" >&2
        printf '%s\n' "$out" >&2; bad=1
    else
        echo "static-plants selftest: refused, an unplanted check in a continued-line dependency -- $(grep 'with no plant' <<<"$out")"
    fi
    exit $bad
fi

SELF='
python3 scripts/ui_check.py selftest
python3 scripts/agent_client.py selftest
python3 scripts/renderer_seam.py --selftest
./scripts/gpu_skip.sh --selftest
python3 scripts/ci_verify.py --selftest
python3 scripts/ci_cache.py --selftest
./scripts/check_static_plants.sh --selftest
python3 scripts/check_retired_claims.py --selftest
python3 scripts/drive/run.py --selftest-lint
python3 scripts/check_builds_before_legs.py --selftest
'

# The recipes' commands: the body lines of `static:` (and of `scans:`,
# M98/T98.7: the structural scans that moved onto the parsed index, whose
# plants are the `build` tier's -- rule 11 of
# docs/plan-review-fixes-f0cbf519.md), comments stripped, and of every
# recipe either one depends on, at any depth (`static: dep`): a
# dependency's checks run whenever the recipe does (`just --dry-run
# static`), so they need plants too. Both are read from `just --dump`'s
# graph, not the text: the header and the body as just parsed them, so a
# dependency spelled on a continued line is followed, and not read as a
# command (M99/R-n-close-1: the text parse took `    dep` after
# `static: \` for a body line and refused it as an unplanted check).
cmds_of() {
    just --justfile "$JF" --working-directory . --dump --dump-format json | python3 -c '
import json, re, sys
r = json.load(sys.stdin)["recipes"]
seen, todo = [], [sys.argv[1]]
while todo:
    n = todo.pop(0)
    if n in seen or n not in r:
        continue
    seen.append(n)
    todo += [d["recipe"] for d in r[n]["dependencies"]]
for n in seen:
    for line in r[n]["body"]:
        c = "".join(f if isinstance(f, str) else "{{...}}" for f in line)
        c = re.sub(r"\s+#.*$", "", c).strip()
        if c and not c.startswith("#"):
            print(c)' "$1"
}
static_cmds=$(cmds_of static)
scans_cmds=$(cmds_of scans)
cmds=$(printf '%s\n%s\n' "$static_cmds" "$scans_cmds" | grep . || true)
checks=$(sed -nE "s/^CHECK=(['\"])(.*)\\1\$/\\2/p" scripts/selftest/plants/*/*.sh)

n=0; planted=0; self=0; bad=0
while IFS= read -r c; do
    n=$((n + 1))
    if grep -qxF -- "$c" <<<"$SELF"; then
        self=$((self + 1)); continue
    fi
    if awk -v c="$c" 'index($0, c) == 1 { f = 1 } END { exit !f }' <<<"$checks"; then
        planted=$((planted + 1)); continue
    fi
    echo "static-plants: \`$c\` is in \`just static\` or \`just scans\` with no plant in scripts/selftest/plants/"
    bad=$((bad + 1))
done <<<"$cmds"

nscans=$(grep -c . <<<"$scans_cmds" || true)
echo "static-plants: $n checks in just static and just scans ($nscans in scans) -- $planted planted, $self self-tests of canned input, $bad with neither"
# Positive control: a recipe parse that found nothing would pass the loop.
if [ "$n" -lt 20 ]; then
    echo "static-plants: read $n commands from the static and scans recipes, expected at least 20 -- the parse is blind" >&2
    exit 1
fi
if [ "$nscans" -lt 1 ]; then
    echo "static-plants: read no command from the scans recipe -- the parse is blind to it" >&2
    exit 1
fi
if [ "$bad" -ne 0 ]; then
    echo "static-plants: add a plant (scripts/selftest/plants/static/, see scripts/selftest/run.sh), or, for a check that judges canned input both ways itself, list it in SELF" >&2
    exit 1
fi
