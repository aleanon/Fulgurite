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

SELF='
python3 scripts/ui_check.py selftest
python3 scripts/agent_client.py selftest
python3 scripts/renderer_seam.py --selftest
./scripts/gpu_skip.sh --selftest
python3 scripts/ci_verify.py --selftest
'

# The recipes' commands: indented lines from `static:` (and from `scans:`,
# M98/T98.7: the structural scans that moved onto the parsed index, whose
# plants are the `build` tier's -- rule 11 of
# docs/plan-review-fixes-f0cbf519.md) to the next recipe, comments stripped.
recipe() {
    awk -v r="^$1:" '$0 ~ r {on=1; next} on && /^[^[:space:]#]/{exit} on' justfile \
        | sed -E 's/[[:space:]]+#.*$//; s/^[[:space:]]+//; s/[[:space:]]+$//' | grep -v '^#' | grep . || true
}
# And every recipe either one depends on, at any depth (`static: dep`): a
# dependency's checks run whenever the recipe does (`just --dry-run
# static`), so they need plants too. Read from `just --dump`'s graph, not
# the text, so a dependency spelled on a continued line is not missed.
closure() {
    just --dump --dump-format json | python3 -c '
import json, sys
r = json.load(sys.stdin)["recipes"]
seen, todo = [], [sys.argv[1]]
while todo:
    n = todo.pop(0)
    if n in seen or n not in r:
        continue
    seen.append(n)
    todo += [d["recipe"] for d in r[n]["dependencies"]]
print("\n".join(seen))' "$1"
}
cmds_of() {
    local n out=""
    for n in $(closure "$1"); do
        out="$out$(recipe "$n")"$'\n'
    done
    printf '%s' "$out" | grep . || true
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
