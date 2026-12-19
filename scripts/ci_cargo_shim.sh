#!/usr/bin/env bash
# `cargo`, first on PATH in a `scripts/ci.sh --measure` run (M103/T103.0,
# docs/plan-ci-time-m103.md): logs how long each invocation spends
# building apart from running, which `-q` hides from every step's log.
#
# For `test`, `bench`, `nextest run` and `run` it first runs the same
# command's build half alone (`--no-run`, `build` for `run`), output
# discarded, and times it as the build; then the command itself, whose
# build is then a fingerprint check, timed as the run. Every other
# subcommand is timed whole as a build. The command itself always runs, as
# given, and its exit code is the shim's: a build half that fails is
# logged `prebuild-failed` and
# changes nothing else.
#
# Writes one line per invocation to $CI_CARGO_LOG:
#   step  subcommand  build_s  run_s  exit  args
real=${CI_REAL_CARGO:?ci_cargo_shim: CI_REAL_CARGO unset}
log=${CI_CARGO_LOG:?ci_cargo_shim: CI_CARGO_LOG unset}
now() { date +%s.%N; }
sub=${1:-}
orig=("$@")
args_until_dashes() { local a; for a in "$@"; do [ "$a" = -- ] && break; printf '%s\0' "$a"; done; }
pre=()
case $sub in
    test|bench)
        # Already build-only: timed whole, as a build. A second `--no-run`
        # is an error, and the prebuild would fail (42 did, at 46f396a9).
        mapfile -d '' -t pre < <(args_until_dashes "$@")
        case " ${pre[*]} " in *" --no-run "*) pre=() ;; *) pre+=(--no-run) ;; esac ;;
    run) mapfile -d '' -t pre < <(args_until_dashes "${@:2}"); pre=(build "${pre[@]}") ;;
    nextest)
        if [ "${2:-}" = run ]; then
            # Only what decides the build: nextest refuses `--no-run` beside
            # its runner options (`--no-fail-fast`, `--retries`, ...). `--config`
            # decides the profile: dropped, the prebuild built another one
            # (shell-debug-assertions, +68 s at 46f396a9).
            pre=(nextest run --no-run)
            set -- "${@:3}"
            while [ "$#" -gt 0 ]; do
                case $1 in
                    --) break ;;
                    -p|--package|-F|--features|--test|--bin|--example|--bench|--target|--exclude|--cargo-profile|--manifest-path|-j|--jobs|--config|-Z|--target-dir)
                        pre+=("$1" "${2:-}"); shift 2; continue ;;
                    --workspace|--all|--lib|--bins|--tests|--examples|--benches|--all-targets|--release|--all-features|--no-default-features|--locked|--frozen|--offline|-q|--quiet|--package=*|--features=*|--test=*|--target=*|--exclude=*|--cargo-profile=*|--manifest-path=*|--config=*|--target-dir=*)
                        pre+=("$1") ;;
                esac
                shift
            done
        fi ;;
esac
note=""
t0=$(now)
if [ "${#pre[@]}" -gt 0 ]; then
    "$real" "${pre[@]}" >/dev/null 2>&1 || note=prebuild-failed
fi
t1=$(now)
"$real" "${orig[@]}"
rc=$?
t2=$(now)
if [ "${#pre[@]}" -gt 0 ]; then
    b=$(LC_ALL=C awk -v a="$t0" -v b="$t1" 'BEGIN{printf "%.2f", b-a}')
    r=$(LC_ALL=C awk -v a="$t1" -v b="$t2" 'BEGIN{printf "%.2f", b-a}')
else
    b=$(LC_ALL=C awk -v a="$t1" -v b="$t2" 'BEGIN{printf "%.2f", b-a}')
    r=0.00
fi
printf '%s\t%s\t%s\t%s\t%s\t%s\n' "${CI_STEP:-?}" "$sub${note:+:$note}" "$b" "$r" "$rc" "${orig[*]}" >> "$log"
exit "$rc"
