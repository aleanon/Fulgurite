#!/usr/bin/env bash
# `just profile-sizes`: what each profile a consumer could ship costs --
# M92/T92.2 (R-g-mem-5, R-g-emb-9, R-g-deps-2). A record, not a gate: it
# prints the rows docs/results-embedded.md ("The profile a consumer
# ships") states, and fails only when a build or a read fails.
#
# Three profiles, each built for real:
#   release  Cargo's default release (opt-level 3, no LTO, 16 codegen
#            units), which every firmware gate judged through M92's
#            group 0;
#   size     the root manifest's `[profile.size]`, which they judge
#            since D15 (docs/plan-goal-fixes-d06e7bec.md §4);
#   speed    the root manifest's `[profile.speed]`.
#
# Per profile:
#   * the four firmwares' `.text` and `.rodata` (scripts/lib/firmware.sh,
#     through FULGURITE_FIRMWARE_PROFILE);
#   * in `firmware_interactive`, the three panic-formatting symbols T92.40
#     forbids and `Formatter::pad`, by count and bytes, since LTO may
#     change what that task is worth;
#   * `fixtures/binsize` and `examples/minimal`, each built ALONE (`-p`),
#     so no other package's features are unified into it: `.text`, and the
#     file after `strip`.
#
# The named profiles set `strip = true`; it is turned off here because the
# symbol rows need symbols. The stripped column is `strip` on a copy.
#
#   scripts/profile_sizes.sh              all three profiles
#   scripts/profile_sizes.sh size         one
set -uo pipefail
cd "$(cd "$(dirname "$0")/.." && pwd)"
export LC_ALL=C

# shellcheck source=lib/firmware.sh
source scripts/lib/firmware.sh

PROFILES=${*:-release size speed}
tmp=$(mktemp -d); trap 'rm -rf "$tmp"' EXIT
rc=0

sec() { size -A "$1" | awk -v s="$2" '$1 == s {print $2}'; }

# host_build PROFILE PACKAGE BIN -> the executable cargo reports
host_build() {
    local prof
    prof=$(FULGURITE_FIRMWARE_PROFILE=$1 firmware_profile_args) || return 1
    # shellcheck disable=SC2086
    cargo build $prof -q -p "$2" --message-format=json | python3 -c '
import json, sys
exe = None
for line in sys.stdin:
    try:
        m = json.loads(line)
    except ValueError:
        continue
    if m.get("reason") == "compiler-artifact" and m.get("target", {}).get("name") == sys.argv[1] \
            and m.get("executable"):
        exe = m["executable"]
if not exe:
    sys.exit("profile-sizes: cargo reported no executable for " + sys.argv[1])
print(exe)
' "$3"
}

# sym BIN REGEX -> "<count> <bytes>" over defined code symbols
sym() {
    nm -C -S --radix=d "$1" | awk -v re="$2" '$3 ~ /^[TtWw]$/ && $0 ~ re {n++; s += $2} END {print n + 0, s + 0}'
}

for p in $PROFILES; do
    FULGURITE_FIRMWARE_PROFILE=$p firmware_build || { echo "profile-sizes: $p: firmware build failed" >&2; rc=1; continue; }
    for name in $FIRMWARE_BINS; do
        bin=$(firmware_path "$name")
        echo "profile-sizes: $p: $name .text $(sec "$bin" .text) B, .rodata $(sec "$bin" .rodata) B"
    done
    bin=$(firmware_path firmware_interactive)
    for pat in 'core::str::slice_error_fail' 'core::unicode::printable::is_printable' 'char::.*escape_debug_ext' 'core::fmt::Formatter::pad$'; do
        read -r n b <<<"$(sym "$bin" "$pat")"
        echo "profile-sizes: $p: firmware_interactive: /$pat/ $n symbols, $b B"
    done
    for pair in binsize:binsize minimal:minimal; do
        pkg=${pair%%:*}; b=${pair##*:}
        exe=$(host_build "$p" "$pkg" "$b") || { echo "profile-sizes: $p: $pkg build failed" >&2; rc=1; continue; }
        cp "$exe" "$tmp/$b" && strip "$tmp/$b"
        echo "profile-sizes: $p: $pkg .text $(sec "$exe" .text) B, stripped file $(stat -c %s "$tmp/$b") B"
    done
done
exit "$rc"
