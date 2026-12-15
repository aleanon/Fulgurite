#!/usr/bin/env bash
# M91/T91.1 (R-scripts-gates-1 / R-tests-vacuous-3): the font tests, run
# with the machine's fonts HIDDEN.
#
# Twenty tests asked `FontStack::system()` for a face and, finding none,
# printed "no system font; skipping" and passed -- or fell back to block
# glyphs without a word. On a machine without fonts they measured nothing
# and reported green. `FontStack::system()` probes fixed paths under
# /usr/share/fonts and never asks fontconfig, so fonts are hidden the way
# scripts/selftest/plants/build/fonts-hidden.sh hides them: a user
# namespace (`unshare -rm`) with an empty tmpfs over /usr/share/fonts.
# The emptiness is asserted in the same namespace, and printed.
#
# Two legs, both masked:
#
#   pinned   the tests moved to the committed face (tests/fonts/). Not one
#            may print a skip, and each command must run as many tests as
#            it lists: "<n> listed, <n> passed, skip lines 0 (bound 0)".
#   system   the tests that are ABOUT the system's faces, or need a bold
#            one the committed face lacks, under FULGURITE_REQUIRE_FONTS=1.
#            Each must FAIL, by name, on the requirement's message -- the
#            hard failure that replaced their silent return.
#
# Without unprivileged user namespaces nothing can be hidden, and a
# fontconfig trick would hide nothing from fixed-path probes: the script
# exits 77, which fails unless FULGURITE_ALLOW_SKIP=1 (M43, a skip is not a
# pass).
set -uo pipefail
cd "$(cd "$(dirname "$0")/.." && pwd)"

if ! unshare -rm true 2>/dev/null; then
    echo "fonts-masked: skipped -- no unprivileged user namespaces, so the fonts cannot be hidden (exit 77; a skip is not a pass)"
    ./scripts/requirement.sh --skipped fonts-masked "the masked-font legs (no user namespaces)" || exit $?
    exit 0
fi

# FULGURITE_FONTS_MASKED=1 tells a test the mask is on, so it can assert
# it found no system face (tests/font_source.rs, M92/T92.10) rather than
# take the machine's word.
masked() {
    unshare -rm bash -c 'mount -t tmpfs none /usr/share/fonts || exit 98; n=$(ls -A /usr/share/fonts | wc -l); echo "fonts-masked: /usr/share/fonts entries: $n (bound 0)"; [ "$n" = 0 ] || exit 99; env -u FULGURITE_ALLOW_SKIP FULGURITE_FONTS_MASKED=1 "$@"' _ "$@"
}

# The pinned leg: "cargo args" -- "test filter args". The x-height bullet
# test is in the system leg (BULLET_DROP is a constant for Noto Sans).
PINNED=(
    "-p fulgurite-shell --features fonts --test avatar_centre --test markdown_bullet --test text_input_b15 --test search_field --test scaled_popup_damage --test banded --test partial_text_edge --test damage_scale|--skip a_bullet_is_centred_on_the_x_height"
    # The showcase's tests are its library's since M102/T102.16 (`--bin`
    # listed 0 and failed this leg at M102's close).
    "-p showcase --lib|label_demos a_popup_repaints_partially_to_the_same_pixels_at_scale_2"
    # M92/T92.10: a program's own face reaches its session and its canvas,
    # and a session with none says so through the agent. Masked, the only
    # alternative to the supplied face is block metrics on every machine:
    # the pinned face is also a system candidate. And `FULGURITE_FONT`
    # names a face on a machine that has none.
    "-p fulgurite-shell --features fonts,agent --test font_source --test font_env|"
    # M92/T92.12: a fallback face is asked from its character map and not
    # parsed to be asked -- the map against the parse over every codepoint,
    # and what a question costs, on the committed face. Their system arms
    # are in the system leg.
    "-p fulgurite-shell --features fonts --test font_coverage --test font_heap|--skip the_systems_maps_answer_as_their_parsed_faces_do --skip a_cjk_label_parses_only_the_faces_that_draw_it"
)
# The system leg: cargo args, and the tests that must fail on the requirement.
SYSTEM_ARGS=(
    "-p fulgurite-shell --features fonts,shaping,agent --test font_discovery --test font_fallback --test program --test scale_memo --test agent_audit_face --test markdown_bullet --test font_sharing --test font_coverage --test font_heap --test paste_measurer"
    "-p fulgurite-widgets --test markdown_m69"
)
SYSTEM_TESTS=(
    a_system_face_is_found_and_measures
    cjk_and_hebrew_are_drawn_from_a_face_that_has_them
    a_run_split_across_faces_reports_the_callers_offsets
    latin_is_unchanged_by_the_fallback_faces
    complex::a_complex_program_is_measured_and_drawn_shaped
    complex::a_basic_program_is_drawn_as_before
    a_complex_session_dragged_to_2x_re_measures_its_shaped_labels
    ui_lint_measures_with_the_sessions_face
    ui_lint_shapes_with_the_sessions_stack
    a_bullet_is_centred_on_the_x_height
    append_matches_full_parse
    # M91/T91.29: a collection's face at its own index, from the system's
    # Noto Sans CJK .ttc. No committed face is a collection.
    a_bold_at_a_collection_index_is_that_face
    a_collection_fallback_is_shaped_at_its_own_index
    # M92/T92.11: two windows over the system's faces. Its pinned arms, in
    # the same binary, pass with the fonts hidden.
    a_second_window_shares_the_systems_faces
    # M92/T92.12: the system's fallback faces, each asked from its
    # character map against its parse, and the label that parses only the
    # faces that draw it.
    the_systems_maps_answer_as_their_parsed_faces_do
    coverage::a_cjk_label_parses_only_the_faces_that_draw_it
    # M94/T94.23 (R-h-close-32): a session lent the system's face, which
    # with none measures with the stand-in on both sides. Its `Host` arms,
    # in the same binary, pass with the fonts hidden.
    a_session_paste_measures_with_the_sessions_face
)

fail=0
log=$(mktemp)
trap 'rm -f "$log"' EXIT

# Build unmasked (the build reads no fonts; this keeps cargo's output out
# of the counts).
for row in "${PINNED[@]}" "${SYSTEM_ARGS[@]}"; do
    # shellcheck disable=SC2086
    cargo test -q ${row%%|*} --no-run 2>"$log" || { echo "fonts-masked: FAIL -- build: cargo test ${row%%|*}"; tail -5 "$log"; exit 1; }
done

for row in "${PINNED[@]}"; do
    args=${row%%|*}; filt=${row#*|}
    # shellcheck disable=SC2086
    listed=$(cargo test -q $args -- --list $filt 2>/dev/null | grep -c ': test$')
    # shellcheck disable=SC2086
    masked ./scripts/tests_ran.sh cargo test -q $args -- --nocapture --test-threads 1 $filt >"$log" 2>&1
    rc=$?
    grep '^fonts-masked:' "$log"
    passed=$(grep -oE 'test result: [a-zA-Z]+\. [0-9]+ passed' "$log" | awk '{s+=$4} END {print s+0}')
    # Not tests_ran.sh's count line, which repeats the command and its
    # `--skip` arguments (M94/T94.15); `-q`'s dots can precede it on a line.
    skips=$(grep -v 'tests-ran: ' "$log" | grep -ciE 'skip')
    echo "fonts-masked: pinned: cargo test $args $filt -- $listed listed, $passed passed, skip lines $skips (bound 0), exit $rc"
    if [ "$rc" -ne 0 ] || [ "$skips" -ne 0 ] || [ "$listed" -eq 0 ] || [ "$passed" -ne "$listed" ]; then
        grep -iE 'skip|FAILED|panicked' "$log" | head -10 | sed 's/^/    | /'
        fail=1
    fi
done

failed=""
for args in "${SYSTEM_ARGS[@]}"; do
    # shellcheck disable=SC2086
    masked env FULGURITE_REQUIRE_FONTS=1 cargo test -q $args --no-fail-fast -- --test-threads 1 >"$log" 2>&1
    grep '^fonts-masked:' "$log"
    failed+=$(grep -oE '^[A-Za-z0-9_:]+ --- FAILED' "$log" | sed 's/ --- FAILED//')$'\n'
    nreq=$(grep -c 'FULGURITE_REQUIRE_FONTS=1 but' "$log")
    nfail=$(grep -c ' --- FAILED' "$log")
    echo "fonts-masked: system: cargo test $args -- $nfail failed, $nreq on the requirement's message"
    [ "$nreq" -eq "$nfail" ] || { echo "fonts-masked: FAIL -- a system-face test failed for another reason"; grep -E 'panicked|FAILED' "$log" | head -10 | sed 's/^/    | /'; fail=1; }
done
for t in "${SYSTEM_TESTS[@]}"; do
    if ! printf '%s' "$failed" | grep -qxF -- "$t"; then
        echo "fonts-masked: FAIL -- $t passed (or did not run) with no font under FULGURITE_REQUIRE_FONTS=1"
        fail=1
    fi
done
extra=$(printf '%s' "$failed" | grep -v '^$' | grep -vxF -f <(printf '%s\n' "${SYSTEM_TESTS[@]}"))
[ -z "$extra" ] || { echo "fonts-masked: FAIL -- failed and not in the system list: $extra"; fail=1; }
echo "fonts-masked: system: $(printf '%s' "$failed" | grep -c .) of ${#SYSTEM_TESTS[@]} named tests failed on the requirement"

if [ "$fail" -ne 0 ]; then
    echo "fonts-masked: FAIL"
    exit 1
fi
echo "fonts-masked: ok"
