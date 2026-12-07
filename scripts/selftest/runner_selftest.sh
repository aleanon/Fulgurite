#!/usr/bin/env bash
# M99/T99.24 (R-n-gates-4): the self-test runner's own self-test.
#
# `scripts/selftest/run.sh` refuses a plant whose EXPECT a line of its
# check's GREEN output already matches (rule 17 of
# docs/plan-review-fixes-a78486f0.md): such an EXPECT cannot tell the red
# the plant meant from any other red that prints the line. That refusal is
# a gate, so it is shown both ways here, on canned plants in a scratch
# tier (`run.sh --plants DIR NAME`) against a canned check:
#
#   green  prints `lock ok: alpha`;
#   red    (the file `planted` exists) prints `lock STALE: alpha --`, exit 1.
#
#   matches-green  EXPECT `alpha`: matches the green line, so it must be
#                  refused as "EXPECT matches the green output", and the
#                  run must fail;
#   by-name        EXPECT `lock STALE: alpha --`: must be red as expected.
#
# Both plants are in one run, so the refusal is per plant and the control
# shows the runner still accepts a good EXPECT beside it.
set -uo pipefail
ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
tmp=$(mktemp -d); trap 'rm -rf "$tmp"' EXIT

check='if [ -f planted ]; then echo "lock STALE: alpha -- planted"; exit 1; fi; echo "lock ok: alpha"'
for p in matches-green:alpha 'by-name:lock STALE: alpha --'; do
    name=${p%%:*}; expect=${p#*:}
    cat > "$tmp/$name.sh" <<EOF
CHECK='$check'
EXPECT='$expect'
plant() { write planted 'planted'; }
EOF
done

out=$("$ROOT/scripts/selftest/run.sh" --plants "$tmp" runner-selftest 2>&1); rc=$?
printf '%s\n' "$out" | sed 's/^/    | /'
bad=0
if ! grep -q '^plant runner-selftest/matches-green: EXPECT matches the green output -- /alpha/ matched: lock ok: alpha' <<<"$out"; then
    echo "runner-selftest: an EXPECT matching the check's green output was not refused" >&2; bad=1
fi
if ! grep -q '^plant runner-selftest/by-name: red as expected -- lock STALE: alpha --' <<<"$out"; then
    echo "runner-selftest: the control plant (EXPECT only the red output matches) was not red as expected" >&2; bad=1
fi
if [ "$rc" -eq 0 ]; then
    echo "runner-selftest: the run passed with a refused plant in it (exit 0)" >&2; bad=1
fi
[ "$bad" -eq 0 ] && echo "runner-selftest: ok -- an EXPECT matching the green output refused, a by-name EXPECT red as expected, the run failed (exit $rc)"
exit "$bad"
