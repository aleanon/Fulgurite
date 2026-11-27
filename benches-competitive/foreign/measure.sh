#!/usr/bin/env bash
# Distributable size + idle RSS, one method for every framework in the
# comparison so the rows are actually comparable.
#
# size: the executable, plus the sum of the UNIQUE shared objects `ldd` resolves
#       for it, excluding the C runtime that every binary on the system already
#       has (libc, libm, libdl, libpthread, librt, ld-linux). A statically
#       linked Rust binary therefore reports its own size and nothing else,
#       while GTK/Qt report what they actually drag in — which is the honest
#       comparison, and the reason BENCH3 wrote GTK as "14 KB + 30.8 MB".
# rss:  median of 3 launches, VmRSS from /proc/<pid>/status, 4 s after launch.
#       With MEASURE_ON_CARD=1 each launch is also looked for in the
#       reference GPU's process list (`nvidia-smi pmon` and
#       `--query-compute-apps`, while it is up), and a second field says
#       how many of the three were on the card: "97.5 MB<TAB>on-card 0/3".
#       That is the only evidence a GL or wgpu arm drew on the card: the
#       driver answering, or its libraries being mapped, is not
#       (R-g-close-81 -- GTK maps NVIDIA's libraries on Xephyr and draws
#       with Mesa's). $NVIDIA_SMI overrides the command, for a canned test.
set -uo pipefail
export LC_ALL=C   # printf %f is locale-sensitive; a comma decimal breaks it

size_of() {
  local exe="$1" total=0 self
  self=$(stat -c%s "$exe")
  local libs
  libs=$(ldd "$exe" 2>/dev/null | awk '{for(i=1;i<=NF;i++) if($i ~ /^\//) print $i}' | sort -u \
         | grep -vE '/(libc|libm|libdl|libpthread|librt|ld-linux[^/]*)\.so' || true)
  local n=0
  while read -r l; do
    [ -z "$l" ] && continue
    total=$((total + $(stat -Lc%s "$l" 2>/dev/null || echo 0)))
    n=$((n+1))
  done <<< "$libs"
  printf "%.1f MB exe + %.1f MB in %d shared libs" \
    "$(echo "scale=4; $self/1048576" | bc)" "$(echo "scale=4; $total/1048576" | bc)" "$n"
}

# The pids the reference GPU's driver lists as drawing or computing on
# it, one a line. Graphics clients (type G) appear in `pmon` and in the
# process table, not in `--query-compute-apps`, so both are asked.
card_pids() {
  local smi=${NVIDIA_SMI:-nvidia-smi}
  { $smi pmon -c 1 2>/dev/null | awk '$1 !~ /^#/ && $2 ~ /^[0-9]+$/ {print $2}'
    $smi --query-compute-apps=pid --format=csv,noheader 2>/dev/null | tr -d ' '
  } | sort -u
}

rss_of() {
  local exe="$1"; shift
  local vals=() on=0
  for _ in 1 2 3; do
    "$exe" "$@" >/dev/null 2>&1 &
    local pid=$!
    sleep 4
    local v
    v=$(awk '/^VmRSS:/{print $2}' /proc/$pid/status 2>/dev/null || echo 0)
    vals+=("$v")
    if [ "${MEASURE_ON_CARD:-0}" = 1 ] && card_pids | grep -qx "$pid"; then on=$((on + 1)); fi
    kill $pid 2>/dev/null; wait $pid 2>/dev/null
  done
  printf '%s\n' "${vals[@]}" | sort -n | awk 'NR==2{printf "%.1f MB", $1/1024}'
  [ "${MEASURE_ON_CARD:-0}" = 1 ] && printf '\ton-card %d/3' "$on"
  return 0
}

case "${1:-}" in
  size) size_of "$2" ;;
  rss)  shift; rss_of "$@" ;;
  *) echo "usage: measure.sh size <exe> | measure.sh rss <exe> [args]" >&2; exit 2 ;;
esac
