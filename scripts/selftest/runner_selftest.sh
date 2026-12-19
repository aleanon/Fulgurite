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

# M103/T103.3: which baselines repeat a step `just ci` passed
# (passed_steps.py), on a canned justfile and steps.tsv, both ways. A check
# one argument away from a step's body must run; so must one whose step
# failed or skipped, or whose dependency failed, or whose body is shell.
mkdir -p "$tmp/ci" "$tmp/jf"
cat > "$tmp/jf/justfile" <<'EOF2'
stack:
    ./scripts/check_stack.sh
inl *args:
    ./scripts/inl.sh {{args}}
rel: base
    ./scripts/rel.sh
base:
    ./scripts/base.sh
broke:
    ./scripts/broke.sh
skipped:
    ./scripts/skipped.sh
piped:
    ./x.sh | grep y
EOF2
printf '%s\t%s\t%s\t%s\t%s\n' stack pass 0 1 '' inl pass 0 1 '' rel pass 0 1 '' base fail 1 1 '' \
    broke fail 1 1 '' skipped pass 0 1 'no adapter' piped pass 0 1 '' > "$tmp/ci/steps.tsv"
for st in stack inl rel base broke skipped piped; do echo "$st ok" > "$tmp/ci/$st.log"; done
cases=(
    './scripts/check_stack.sh|stack'
    './scripts/check_stack.sh --one|-'
    'just stack|stack'
    './scripts/inl.sh|inl'
    './scripts/inl.sh x|-'
    'just rel|-'
    'just --no-deps rel|rel'
    'just broke|-'
    './scripts/broke.sh|-'
    './scripts/skipped.sh|-'
    './x.sh | grep y|-'
)
mapfile -t got < <(for k in "${cases[@]}"; do printf '%s\0' "${k%|*}"; done \
    | python3 "$ROOT/scripts/selftest/passed_steps.py" "$tmp/jf/justfile" "$tmp/ci/steps.tsv" "$tmp/ci")
pbad=0
for i in "${!cases[@]}"; do
    want=${cases[$i]##*|}; g=${got[$i]:-<none>}; g=${g%%$'\t'*}
    if [ "$g" != "$want" ]; then
        echo "runner-selftest: passed_steps: \`${cases[$i]%|*}\` answered $g, want $want" >&2; pbad=1
    fi
done
[ "$pbad" -eq 0 ] && echo "runner-selftest: ok -- passed_steps matched ${#cases[@]} canned checks (4 steps reused, 7 must run; one argument more runs)"
[ "$pbad" -eq 0 ] || bad=1
exit "$bad"
