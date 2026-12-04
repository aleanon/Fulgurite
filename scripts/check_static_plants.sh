#!/usr/bin/env bash
# M91/T91.53 (R-scripts-gates-9): every check in `just static` has a
# planted-violation self-test in scripts/selftest/plants/, or is itself a
# self-test of canned input.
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

# The recipe's commands: indented lines from `static:` to the next recipe,
# comments stripped.
cmds=$(awk '/^static:/{on=1; next} on && /^[^[:space:]#]/{exit} on' justfile \
    | sed -E 's/[[:space:]]+#.*$//; s/^[[:space:]]+//; s/[[:space:]]+$//' | grep -v '^#' | grep . || true)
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
    echo "static-plants: \`$c\` is in \`just static\` with no plant in scripts/selftest/plants/"
    bad=$((bad + 1))
done <<<"$cmds"

echo "static-plants: $n checks in just static -- $planted planted, $self self-tests of canned input, $bad with neither"
# Positive control: a recipe parse that found nothing would pass the loop.
if [ "$n" -lt 20 ]; then
    echo "static-plants: read $n commands from the static recipe, expected at least 20 -- the parse is blind" >&2
    exit 1
fi
if [ "$bad" -ne 0 ]; then
    echo "static-plants: add a plant (scripts/selftest/plants/static/, see scripts/selftest/run.sh), or, for a check that judges canned input both ways itself, list it in SELF" >&2
    exit 1
fi
