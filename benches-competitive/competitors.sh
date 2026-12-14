#!/usr/bin/env bash
# One runner for every competitive arm behind `docs/results-competitive.md`.
#
# Restored 2026-09-08. The arms themselves are unchanged; this script only
# builds them, records whether each build SUCCEEDED, and runs one at a chosen
# N and workload with a parseable line per number. It exists because the
# 2026-09-05 run was assembled by hand from five different invocations across
# two repositories, and three of those invocations have a trap in them that a
# hand-run reproduces only if the person remembers it (see TRAPS below).
#
#   ./competitors.sh list                       what exists, and whether it built
#   ./competitors.sh build [arm ...]            build all arms, or the named ones
#   ./competitors.sh run <arm> <n> <workload>   one arm, one size, one workload
#   ./competitors.sh size <arm>                 distributable size (measure.sh)
#   ./competitors.sh rss  <arm>                 idle RSS       (measure.sh)
#   ./competitors.sh plan <n> <workload>        print the commands, run nothing
#   ./competitors.sh smoke                      build and run every arm once (below)
#
# WHERE THE ARMS COME FROM (M92/T92.1, R-g-critic-1). Until then every
# competitor was read out of a Lumen checkout beside this repository, so
# the comparison could not be run from a clone of this one. Now:
#
#   - `foreign/` holds the harness sources for GTK, Qt, iced, masonry,
#     egui, Xilem, Slint and GPUI (provenance and licences:
#     foreign/Cargo.toml). The toolkits themselves are pinned by its lock
#     files or are the system's packages. These arms need nothing outside
#     this repository. GPUI (M102/T102.17) is its own workspace,
#     `foreign/gpui/`, with its own lock and its own compiler
#     (`foreign/gpui/rust-toolchain.toml`: GPUI tracks the latest stable).
#   - The Lumen arms (`lumen`, `lumen-memoized`, `lumen-semantics`,
#     `lumen-app`) are Lumen itself and cannot be vendored. They are read
#     from $SIB. With no Lumen checkout there, `build` records them
#     SKIPPED-no-lumen, and `run`, `size` and `rss` print
#     `SKIP <arm>: no Lumen checkout ...` and exit 77.
#
# `smoke` is the harness's own gate (`just compare-smoke`, in
# `check-extra`): it builds every arm, runs each frame arm once at N=100
# and sizes each app, and fails unless every non-Lumen arm printed a
# number. A Lumen arm that skipped by name is the one allowed skip.
#
# Output of `run` is TSV, one row per number, so a sweep is `for n in ...`:
#
#   arm <TAB> workload <TAB> n <TAB> metric <TAB> value <TAB> unit
#
# `run` REFUSES an arm whose artifact is missing rather than skipping it: a
# sweep with a silently absent arm is exactly the failure the harness comments
# in the sibling repo were all written to prevent — an opponent that does
# nothing reports a flattering number and no error.
#
# SOURCING THIS FILE RUNS NOTHING. It defines functions and returns.
#
# ---------------------------------------------------------------------------
# TRAPS this script exists to mechanise
#
# 1. LOCALE. `harnesses/gtk/frame.c` never calls `setlocale(LC_ALL, "C")` —
#    unlike `harnesses/bench5/gtk.c` and both Qt harnesses, which do. On this
#    machine `LC_NUMERIC=nb_NO.UTF-8`, so it prints `32,4 us`, and the decimal
#    comma silently truncates under the `([\d.]+) us` regex in `run.sh`.
#    Every path here exports `LC_ALL=C`.
# 2. CARGO FEATURE UNIFICATION. `cargo build --release` over the whole
#    benches-competitive workspace unifies features across the selected
#    packages, and `fulgurite-lean` comes out byte-identical to
#    `fulgurite-app` (measured 2026-09-08: 2 842 560 vs 2 842 576 built
#    together; 2 843 024 vs 2 683 712 built one at a time). The 159 KB
#    clipboard delta in `docs/results-competitive.md` §4 only exists if each
#    is built alone. `build` uses one `cargo` invocation per size arm.
# 3. BINARY PATH COLLISION. The default and `--features observe` builds of
#    `fulgurite-frame` write the SAME path. `build` copies each out to
#    `build/` immediately, as `harnesses/bench5/run.sh` does for its two
#    Lumen binaries.
# 4. SKIP_RENDER_TESTS. `benches/vs_toolkits.rs` sets it in its own `main`, so
#    it cannot drift — exported here as well, and asserted by that file's own
#    `skip_render_tests_stops_before_the_gpu` test.
set -uo pipefail
export LC_ALL=C

HERE=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
BUILD=$HERE/build
# The vendored foreign harnesses, and the Lumen checkout the Lumen arms
# alone still need (its `benches-competitive/`).
FOREIGN=$HERE/foreign
SIB=${SIB:-/mnt/Utvikling-linux/Lumen/benches-competitive}
# **The Lumen checkout is read, never written.** Its arms build `--locked`
# into target directories under build/, so neither its lock files nor its
# own target/ change because a comparison ran here.
LUMEN_TARGET=$BUILD/lumen-target
LUMEN_APPS_TARGET=$BUILD/lumen-apps-target
STATUS=$BUILD/status.tsv
# Criterion sample count. 20 is what `docs/results-competitive.md` §1 used
# ("Criterion, 20 samples"); changing it changes comparability, not just noise.
SAMPLES=${SAMPLES:-20}
# Iteration count for the C/C++/fulgurite arms: min of 200 after 20
# warm-ups, the shape every harness in `harnesses/` was written to.
ITERS=${ITERS:-200}
# Extra criterion arguments. Empty for a measurement; `smoke` shortens the
# warm-up and the measurement, since it checks that a number comes out.
CRIT_ARGS=${CRIT_ARGS:-}

# arm -> artifact that must exist before `run` will touch it.
declare -A ARTIFACT=(
  [fulgurite]="$BUILD/fulgurite-frame"
  [fulgurite-observe]="$BUILD/fulgurite-frame-observe"
  [gtk]="$BUILD/gtk_frame"
  [qt]="$BUILD/qt-frame/qt_frame"
  [gtk-bench5]="$BUILD/gtk_bench5"
  [qt-bench5]="$BUILD/qt-bench5/bench5_qt"
  [iced]="$FOREIGN/target/release/deps/.vs_iced.stamp"
  [masonry]="$FOREIGN/target/release/deps/.vs_toolkits.stamp"
  [egui]="$FOREIGN/target/release/deps/.vs_egui.stamp"
  [masonry-raw]="$FOREIGN/target/release/masonry-raw-probe"
  [slint]="$FOREIGN/apps/target/release/slint-frame"
  [gpui]="$FOREIGN/gpui/target/release/gpui-frame"
  [lumen]="$LUMEN_TARGET/release/deps/.vs_iced.stamp"
  [lumen-memoized]="$LUMEN_TARGET/release/deps/.vs_iced.stamp"
  [lumen-semantics]="$LUMEN_TARGET/release/deps/.vs_toolkits.stamp"
  # size/RSS-only arms
  [fulgurite-app]="$BUILD/fulgurite-app"
  [fulgurite-lean]="$BUILD/fulgurite-lean"
  [gtk-app]="$BUILD/gtk_app"
  [qt-app]="$BUILD/qt-app/qt_app"
  [iced-app]="$FOREIGN/apps/target/release/iced-app"
  [xilem-app]="$FOREIGN/apps/target/release/xilem-app"
  [slint-app]="$FOREIGN/apps/target/release/slint-app"
  [gpui-app]="$FOREIGN/gpui/target/release/gpui-app"
  [lumen-app]="$LUMEN_APPS_TARGET/release/lumen-counter-app"
)

# arm -> which workloads it can actually run.
declare -A WORKLOADS=(
  [fulgurite]="point churn"        # one binary prints both
  [fulgurite-observe]="point churn"
  [gtk]="point"                       # harnesses/gtk/frame.c has no churn mode
  [qt]="point"                        # harnesses/qt/frame.cpp likewise
  [gtk-bench5]="point churn"
  [qt-bench5]="point churn"
  [iced]="point churn"
  [lumen]="point churn"
  [lumen-memoized]="point"
  [masonry]="point"                   # vs_toolkits has no churn group
  [lumen-semantics]="point"
  [egui]="point"
  [masonry-raw]="point"               # diagnostic: prints no time
  [slint]="point churn"               # rasterises the damage: its own table
  [gpui]="point churn"                # the matched point: Window::draw, no present
)

FRAME_ARMS="fulgurite fulgurite-observe gtk qt gtk-bench5 qt-bench5 iced lumen lumen-memoized masonry lumen-semantics egui masonry-raw slint gpui"
SIZE_ARMS="fulgurite-app fulgurite-lean gtk-app qt-app iced-app xilem-app slint-app gpui-app lumen-app"

LUMEN_ARMS="lumen lumen-memoized lumen-semantics lumen-app"

die() { echo "competitors.sh: $*" >&2; exit 2; }

is_lumen() { case " $LUMEN_ARMS " in *" $1 "*) return 0 ;; *) return 1 ;; esac; }
# A Lumen checkout is its harness manifest. An empty or missing directory
# is "no Lumen", which is the configuration a clone of this repository has.
have_lumen() { [ -f "$SIB/Cargo.toml" ]; }
# The one allowed skip, by name, with M43's skip status.
skip_lumen() {
  echo "SKIP $1: no Lumen checkout at $SIB (the Lumen arms are Lumen itself and are not vendored; set SIB=<Lumen>/benches-competitive to run them)" >&2
  exit 77
}

# --- build ----------------------------------------------------------------

record() { printf '%s\t%s\t%s\n' "$1" "$2" "$(date -Is)" >> "$STATUS"; }

build_fulgurite() {
  # Trap 3: same output path for both feature sets, so copy immediately.
  cargo build --locked --release -q --manifest-path "$HERE/Cargo.toml" -p fulgurite-frame \
    && cp "$HERE/target/release/fulgurite-frame" "$BUILD/fulgurite-frame" \
    && record fulgurite ok || { record fulgurite FAILED; return 1; }
  cargo build --locked --release -q --manifest-path "$HERE/Cargo.toml" -p fulgurite-frame --features observe \
    && cp "$HERE/target/release/fulgurite-frame" "$BUILD/fulgurite-frame-observe" \
    && record fulgurite-observe ok || { record fulgurite-observe FAILED; return 1; }
}

build_size_arms() {
  # Trap 2: ONE package per cargo invocation, or the lean arm is not lean.
  local ok=0
  for p in fulgurite-app fulgurite-lean; do
    rm -f "$HERE/target/release/$p"
    if cargo build --locked --release -q --manifest-path "$HERE/Cargo.toml" -p "$p"; then
      cp "$HERE/target/release/$p" "$BUILD/$p"; record "$p" ok
    else record "$p" FAILED; ok=1; fi
  done
  return $ok
}

build_c_arms() {
  local ok=0 cflags
  cflags=$(pkg-config --cflags --libs gtk4) || { record gtk FAILED-no-gtk4; return 1; }
  # foreign/gtk has no CMakeLists.txt or Makefile despite frame.c's header
  # comment claiming one; compiled directly instead.
  gcc -O2 -o "$BUILD/gtk_frame"  "$FOREIGN/gtk/frame.c"    $cflags && record gtk ok        || { record gtk FAILED; ok=1; }
  gcc -O2 -o "$BUILD/gtk_app"    "$FOREIGN/gtk/app.c"      $cflags && record gtk-app ok    || { record gtk-app FAILED; ok=1; }
  gcc -O2 -g -o "$BUILD/gtk_bench5" "$FOREIGN/bench5/gtk.c" $cflags && record gtk-bench5 ok || { record gtk-bench5 FAILED; ok=1; }
  cmake_arm qt        "$FOREIGN/qt"      "$BUILD/qt-frame"  Release        || ok=1
  cmake_arm qt-app    "$FOREIGN/qt-app"  "$BUILD/qt-app"    Release        || ok=1
  cmake_arm qt-bench5 "$FOREIGN/bench5"  "$BUILD/qt-bench5" RelWithDebInfo || ok=1
  return $ok
}

cmake_arm() {
  local arm=$1 src=$2 out=$3 type=$4
  # A cache configured for another source or build directory refuses to
  # reconfigure. build/ outlives a moved checkout and a moved harness, and
  # did: every Qt arm failed here after the sources were vendored.
  if [ -f "$out/CMakeCache.txt" ] && ! grep -qxF "CMAKE_HOME_DIRECTORY:INTERNAL=$src" "$out/CMakeCache.txt"; then
    rm -rf "$out"
  fi
  if [ -f "$out/CMakeCache.txt" ] && ! grep -qxF "CMAKE_CACHEFILE_DIR:INTERNAL=$out" "$out/CMakeCache.txt"; then
    rm -rf "$out"
  fi
  if cmake -S "$src" -B "$out" -DCMAKE_BUILD_TYPE="$type" >"$out.log" 2>&1 \
     && cmake --build "$out" -j"$(nproc)" >>"$out.log" 2>&1; then
    record "$arm" ok
  else
    record "$arm" FAILED; echo "  see $out.log" >&2; return 1
  fi
}

# stamp TARGET-DIR BENCH ARM: criterion bench binaries are hash-named;
# stamp the ones that built so `run` has something stable to require.
stamp() {
  if ls "$1"/release/deps/${2}-* >/dev/null 2>&1; then
    touch "$1/release/deps/.${2}.stamp"; record "$3" ok
  else record "$3" FAILED; return 1; fi
}

# iced, masonry and egui, from the vendored harness. `--locked`: its lock
# is the pin, and a build that rewrites it has measured other versions.
build_foreign_benches() {
  local ok=0
  ( cd "$FOREIGN" && cargo build --locked --release -q --benches ) \
    || { record iced FAILED; record masonry FAILED; record egui FAILED; return 1; }
  stamp "$FOREIGN/target" vs_iced iced        || ok=1
  stamp "$FOREIGN/target" vs_toolkits masonry || ok=1
  stamp "$FOREIGN/target" vs_egui egui        || ok=1
  # Diagnostic probe: masonry driven through the PUBLIC RenderRoot rather than
  # masonry_testing::TestHarness. Shares the foreign target dir so it reuses
  # the already-compiled masonry/vello.
  if ( cd "$HERE/probes/masonry-raw" && CARGO_TARGET_DIR="$FOREIGN/target" cargo build --locked --release -q ); then
    record masonry-raw ok
  else record masonry-raw FAILED; ok=1; fi
  return $ok
}

# The Lumen arms: Lumen's own bench binaries, from its checkout. Skipped
# by name, and not failed, when there is no checkout.
build_lumen_benches() {
  local ok=0
  if ! have_lumen; then
    for a in lumen lumen-memoized lumen-semantics; do record "$a" SKIPPED-no-lumen; done
    echo "SKIP lumen lumen-memoized lumen-semantics: no Lumen checkout at $SIB" >&2
    return 0
  fi
  ( cd "$SIB" && CARGO_TARGET_DIR="$LUMEN_TARGET" cargo build --locked --release -q --benches ) \
    || { record lumen FAILED; return 1; }
  stamp "$LUMEN_TARGET" vs_iced lumen               || ok=1
  stamp "$LUMEN_TARGET" vs_toolkits lumen-semantics || ok=1
  return $ok
}

# One cargo invocation PER PACKAGE (T16.1).
#
# Not a style preference. Building this workspace in one `cargo build`
# unifies features across every member, and the four differential Lumen arms
# came out **byte-identical at 17,593,576 bytes** -- with the supposedly
# accessibility-free one still containing accesskit and atspi strings. Every
# size or RSS row derived from that build was measuring one binary four
# times.
#
# Reproduced on our own side before fixing it: one workspace build puts
# fulgurite-app and -lean 16 bytes apart; one package per invocation puts
# them 159,312 apart, which is the arboard stack the lean arm drops.
#
# This is the trap fulgurite's own justfile documents at length. The
# benchmark walked into it anyway, which is why the warning lives in the code
# that would repeat it rather than only in a commit message.
build_foreign_apps() {
  local ok=0 pkg
  # `slint-frame` is the Slint FRAME arm (`run slint`), a member of the
  # apps workspace so it shares the compiled slint with `slint-app`.
  for pkg in iced-app xilem-app slint-app slint-frame; do
    if ( cd "$FOREIGN/apps" && cargo build --locked --release -q -p "$pkg" ); then
      record "${pkg/slint-frame/slint}" ok
    else
      record "${pkg/slint-frame/slint}" FAILED; ok=1
    fi
  done
  return $ok
}

# GPUI (M102/T102.17): its own workspace and lock under foreign/gpui, one
# package per invocation (trap 2: the frame arm turns on
# `gpui/test-support`, which the app must not carry). The compiler is
# that directory's `rust-toolchain.toml`; an inherited RUSTUP_TOOLCHAIN
# would override it and build GPUI with a compiler it refuses, so it is
# cleared for these two invocations only.
build_gpui() {
  local ok=0 pkg arm
  for pkg in gpui-frame gpui-app; do
    arm=${pkg/gpui-frame/gpui}
    if ( cd "$FOREIGN/gpui" && env -u RUSTUP_TOOLCHAIN cargo build --locked --release -q -p "$pkg" ); then
      record "$arm" ok
    else
      record "$arm" FAILED; ok=1
    fi
  done
  return $ok
}

build_lumen_apps() {
  local ok=0 pkg
  if ! have_lumen; then
    record lumen-app SKIPPED-no-lumen
    echo "SKIP lumen-app: no Lumen checkout at $SIB" >&2
    return 0
  fi
  for pkg in lumen-counter-app lumen-lean-app lumen-noa11y-app lumen-nodict-app; do
    if ( cd "$SIB/harnesses/apps" && CARGO_TARGET_DIR="$LUMEN_APPS_TARGET" cargo build --locked --release -q -p "$pkg" ); then
      record "app:$pkg" ok
    else
      record "app:$pkg" FAILED; ok=1
    fi
  done
  return $ok
}

cmd_build() {
  mkdir -p "$BUILD"; : > "$STATUS"
  local arms=("$@"); local rc=0
  if [ ${#arms[@]} -eq 0 ]; then
    build_fulgurite || rc=1
    build_size_arms    || rc=1
    build_c_arms       || rc=1
    build_foreign_benches || rc=1
    build_foreign_apps    || rc=1
    build_gpui            || rc=1
    build_lumen_benches   || rc=1
    build_lumen_apps      || rc=1
  else
    for a in "${arms[@]}"; do
      case $a in
        fulgurite|fulgurite-observe) build_fulgurite || rc=1 ;;
        fulgurite-app|fulgurite-lean) build_size_arms || rc=1 ;;
        gtk|qt|gtk-app|qt-app|gtk-bench5|qt-bench5) build_c_arms || rc=1 ;;
        iced|masonry|egui|masonry-raw) build_foreign_benches || rc=1 ;;
        lumen|lumen-memoized|lumen-semantics) build_lumen_benches || rc=1 ;;
        iced-app|xilem-app|slint-app|slint) build_foreign_apps || rc=1 ;;
        gpui|gpui-app) build_gpui || rc=1 ;;
        lumen-app) build_lumen_apps || rc=1 ;;
        *) die "unknown arm: $a" ;;
      esac
    done
  fi
  cmd_list
  return $rc
}

cmd_list() {
  printf '%-22s %-10s %s\n' ARM BUILT ARTIFACT
  for a in $FRAME_ARMS $SIZE_ARMS; do
    local p=${ARTIFACT[$a]:-}
    if is_lumen "$a" && ! have_lumen; then printf '%-22s %-10s %s\n' "$a" SKIP "no Lumen checkout at $SIB"
    elif [ -n "$p" ] && [ -e "$p" ]; then printf '%-22s %-10s %s\n' "$a" yes "$p"
    else printf '%-22s %-10s %s\n' "$a" NO "${p:-<none>}"; fi
  done
}

require_built() {
  # Two statements, not one: bash expands every word of a single `local`
  # before it assigns any of them, so `local a=$1 p=${ARTIFACT[$a]}` reads an
  # unset `a` and dies under `set -u`.
  local a=$1
  local p=${ARTIFACT[$a]:-}
  [ -n "$p" ] || die "unknown arm: $a"
  if is_lumen "$a" && ! have_lumen; then skip_lumen "$a"; fi
  [ -e "$p" ] || die "arm '$a' is not built ($p is missing). Run: $0 build $a
                     Refusing to run: a sweep that silently drops an arm is worse than one that stops."
}

require_workload() {
  local a=$1 w=$2
  case " ${WORKLOADS[$a]:-} " in
    *" $w "*) : ;;
    *) die "arm '$a' has no '$w' workload (it has: ${WORKLOADS[$a]:-none}).
            Do NOT substitute another arm's number for it." ;;
  esac
}

# --- run ------------------------------------------------------------------

row() { printf '%s\t%s\t%s\t%s\t%s\tus\n' "$1" "$2" "$3" "$4" "$5"; }

# Criterion prints "  time:   [lo mid hi]" under the bench id. Keep the MEDIAN
# (mid), which is what criterion reports as the point estimate.
crit() {
  local dir=$1 arm=$2 workload=$3 n=$4 bench=$5 filter=$6
  # THE knob on this side of the comparison. The sibling harness's Cargo.toml
  # sets `default = ["observability"]`, which turns on `lumen-widgets/
  # dev-observability` — a per-frame ambient audit plus per-node ink collection
  # compiled straight into `Headless::pump()`, the function these benches time.
  # Its own comment says that is "the right default for `cargo run`, and the
  # wrong thing to compare against GTK and Qt, which run no such pass", and
  # offers `--no-default-features` for the release profile. An unqualified
  # `cargo bench` takes the dev build, so LUMEN_OBS defaults to `on` here to
  # reproduce that; `LUMEN_OBS=off` is the fair-to-Lumen setting and the one
  # matching fulgurite's own arm, whose `observe` feature is default-OFF.
  # (The sibling's own BENCH5 table, harnesses/bench5/results-2026-08-30.tsv,
  # is where the size of that difference is already written down.)
  # The vendored foreign harness has no such feature and takes no flag.
  local feat=(--locked) target=$FOREIGN/target
  if [ "$dir" = "$SIB" ]; then
    target=$LUMEN_TARGET
    [ "${LUMEN_OBS:-on}" = off ] && feat+=(--no-default-features)
  fi
  # stderr is kept, not discarded (T16.3). The sibling's `sizes()` helper
  # *panics* on a malformed BENCH_SIZES, and `2>/dev/null` turned that into an
  # empty run with a zero exit. A benchmark that refused to start now says so.
  local log; log=$(mktemp)
  ( cd "$dir" && CARGO_TARGET_DIR=$target SKIP_RENDER_TESTS=1 BENCH_SIZES=$n BENCH_CHURN_SIZES=$n \
      cargo bench -q "${feat[@]}" --bench "$bench" -- --noplot --sample-size "$SAMPLES" $CRIT_ARGS "$filter" ) \
      >"$log" 2>&1
  local rc=$?
  if [ $rc -ne 0 ]; then
    echo "competitors: $arm: cargo bench exited $rc" >&2
    sed -n '/panicked\|^error/,+3p' "$log" >&2
    rm -f "$log"; return 1
  fi
  awk -v arm="$arm" -v wl="$workload" -v n="$n" -f "$HERE/crit.awk" <"$log"
  rc=$?
  rm -f "$log"
  return $rc
}

# GTK realizes a window, so its arms need a display. This used to default
# to `:0`, which opened the window on whoever was sitting at the machine.
need_display() {
  [ -n "${DISPLAY:-}" ] && return 0
  echo "SKIP $1: no DISPLAY (GTK realizes a window to be measured at all)" >&2
  exit 77
}

cmd_run() {
  local arm=${1:?arm} n=${2:?n} workload=${3:-point}
  require_built "$arm"; require_workload "$arm" "$workload"
  case $arm in
    fulgurite|fulgurite-observe)
      local bin=${ARTIFACT[$arm]}
      # One invocation prints BOTH workloads; select the rows asked for.
      "$bin" "$n" "$ITERS" | awk -v arm="$arm" -v wl="$workload" -v n="$n" '
        {
          line=$0
          sub(/[ \t]*\([0-9]+ rows\)[ \t]*$/,"",line)
          # "fulgurite/<metric>   <value> us"
          if (match(line, /^fulgurite\//)) {
            rest=substr(line, RLENGTH+1)
            if (match(rest, /[0-9.]+ us$/)) {
              val=substr(rest, RSTART); sub(/ us$/,"",val)
              metric=substr(rest, 1, RSTART-1); gsub(/[ \t]+$/,"",metric)
              isall = (metric ~ /^ALL rows: /)
              if (wl=="churn" && !isall) next
              if (wl=="point" && isall)  next
              sub(/^ALL rows: /,"",metric)
              printf "%s\t%s\t%s\t%s\t%s\tus\n", arm, wl, n, metric, val
            }
          }
        }' ;;
    gtk)
      need_display gtk
      "$BUILD/gtk_frame" "$n" "$ITERS" \
      | awk -v n="$n" '{ sub(/[ \t]*\([0-9]+ rows\)[ \t]*$/,"");
          if (match($0,/[0-9.]+ us$/)) { v=substr($0,RSTART); sub(/ us$/,"",v);
            m=substr($0,1,RSTART-1); sub(/^gtk\//,"",m); gsub(/[ \t]+$/,"",m);
            printf "gtk\tpoint\t%s\t%s\t%s\tus\n", n, m, v } }' ;;
    qt)
      "$BUILD/qt-frame/qt_frame" "$n" "$ITERS" 2>/dev/null \
      | awk -v n="$n" '{ if (match($0,/[0-9.]+ us$/)) { v=substr($0,RSTART); sub(/ us$/,"",v);
            m=substr($0,1,RSTART-1); sub(/^qt\//,"",m); gsub(/[ \t]+$/,"",m);
            printf "qt\tpoint\t%s\t%s\t%s\tus\n", n, m, v } }' ;;
    slint)
      # No display: a headless platform over Slint's software renderer.
      "${ARTIFACT[slint]}" "$n" "$ITERS" "$workload" 2>/dev/null \
      | awk -v n="$n" -v wl="$workload" '{ sub(/[ \t]*\([0-9]+ rows\)[ \t]*$/,"");
          if (match($0,/[0-9.]+ us$/)) { v=substr($0,RSTART); sub(/ us$/,"",v);
            m=substr($0,1,RSTART-1); sub(/^slint\//,"",m); gsub(/[ \t]+$/,"",m); sub(/^ALL rows: /,"",m);
            printf "slint\t%s\t%s\t%s\t%s\tus\n", wl, n, m, v } }' ;;
    gpui)
      # No display: GPUI's test platform window, with the real cosmic-text
      # system (foreign/gpui/gpui-frame says where it stops and what it
      # asserts). Its stderr line is the assertions' evidence, kept.
      "${ARTIFACT[gpui]}" "$n" "$ITERS" "$workload" \
      | awk -v n="$n" -v wl="$workload" '{ sub(/[ \t]*\([0-9]+ rows\)[ \t]*$/,"");
          if (match($0,/[0-9.]+ us$/)) { v=substr($0,RSTART); sub(/ us$/,"",v);
            m=substr($0,1,RSTART-1); sub(/^gpui\//,"",m); gsub(/[ \t]+$/,"",m); sub(/^ALL rows: /,"",m);
            printf "gpui\t%s\t%s\t%s\t%s\tus\n", wl, n, m, v } }' ;;
    gtk-bench5)
      need_display gtk-bench5
      "$BUILD/gtk_bench5" "$n" "$ITERS" "$workload" \
      | awk -F'\t' -v arm=gtk-bench5 -v n="$n" -v wl="$workload" -f "$HERE/bench5.awk" ;;
    qt-bench5)
      "$BUILD/qt-bench5/bench5_qt" "$n" "$ITERS" "$workload" 2>/dev/null \
      | awk -F'\t' -v arm=qt-bench5 -v n="$n" -v wl="$workload" -f "$HERE/bench5.awk" ;;
    iced)            crit "$FOREIGN" iced           "$workload" "$n" vs_iced     "$([ "$workload" = churn ] && echo churn_frame || echo build_frame)/iced/${n}_rows" ;;
    lumen)           crit "$SIB"     lumen          "$workload" "$n" vs_iced     "$([ "$workload" = churn ] && echo churn_frame || echo build_frame)/lumen/${n}_rows" ;;
    lumen-memoized)  crit "$SIB"     lumen-memoized point       "$n" vs_iced     "build_frame/lumen_memoized/${n}_rows" ;;
    masonry)         crit "$FOREIGN" masonry        point       "$n" vs_toolkits "frame/masonry/${n}_rows" ;;
    lumen-semantics) crit "$SIB"     lumen+semantics point      "$n" vs_toolkits 'frame/lumen\+semantics/'"${n}_rows" ;;
    egui)            crit "$FOREIGN" egui           point       "$n" vs_egui     "build_frame/egui/${n}_rows" ;;
    masonry-raw)
      # Diagnostic only: proves masonry runs headlessly WITHOUT TestHarness and
      # that its AccessKit pass is an opt-in (`WindowEvent::EnableAccessTree`).
      # Prints counts, never a time.
      "$FOREIGN/target/release/masonry-raw-probe" "$n" a11y
      "$FOREIGN/target/release/masonry-raw-probe" "$n" no-a11y ;;
  esac
}

# --- size / RSS -----------------------------------------------------------

cmd_size() { local a=${1:?arm}; require_built "$a"; printf '%s\tsize\t%s\n' "$a" "$("$FOREIGN/measure.sh" size "${ARTIFACT[$a]}")"; }
cmd_rss()  { local a=${1:?arm}; require_built "$a"; printf '%s\trss\t%s\n'  "$a" "$("$FOREIGN/measure.sh" rss  "${ARTIFACT[$a]}")"; }

# --- plan (prints, runs nothing) ------------------------------------------

cmd_plan() {
  local n=${1:?n} wl=${2:-point}
  echo "# N=$n workload=$wl  ITERS=$ITERS SAMPLES=$SAMPLES  (LC_ALL=C)"
  for a in $FRAME_ARMS; do
    case " ${WORKLOADS[$a]:-} " in *" $wl "*) echo "$0 run $a $n $wl" ;; *) echo "# $a: no '$wl' workload" ;; esac
  done
}

# --- smoke: the harness's own gate ------------------------------------------
#
# Builds every arm, runs each frame arm once at a small N and sizes each
# app. It proves each arm still builds and prints a number; it says nothing
# about what the number is. One line per arm, then a count.
#
# Exit 0: every non-Lumen arm ran, and each Lumen arm ran or skipped by
# name. Exit 1: an arm failed. Exit 77: a non-Lumen arm skipped (no
# DISPLAY for GTK), which is a skip the caller must allow, not a pass.
cmd_smoke() {
  local n=${SMOKE_N:-100} ran=0 skipped=0 failed=0 other_skip=0 a wl out rc
  export SAMPLES=10 ITERS=20 CRIT_ARGS="--warm-up-time 0.2 --measurement-time 0.5"
  # Per-arm status is judged below, arm by arm, so the build's own status
  # is not. Its log is kept; only the named skips are shown.
  # A clean checkout has no build directory yet, and the redirect below
  # is opened before `cmd_build` could make one.
  mkdir -p "$BUILD"
  cmd_build >/dev/null 2>"$BUILD/smoke-build.log" || true
  grep '^SKIP' "$BUILD/smoke-build.log" || true
  # An arm whose build failed is failed, whatever is lying in build/ from
  # an earlier run: a stale artifact would run and print a number.
  local unbuilt; unbuilt=" $(awk -F'\t' '$2 ~ /^FAILED/ { printf "%s ", $1 }' "$STATUS")"
  note() { printf 'smoke: %-18s %-7s %s\n' "$1" "$2" "$3"; }
  judge() { # ARM RC FIRST-LINE WANT-REGEX
    local arm=$1 rc=$2 line=$3 want=$4
    if [[ "$unbuilt" == *" $arm "* ]]; then
      failed=$((failed + 1)); note "$arm" FAILED "did not build (see $BUILD/smoke-build.log); an older artifact is not trusted"
    elif [ "$rc" -eq 77 ]; then
      if is_lumen "$arm"; then skipped=$((skipped + 1)); note "$arm" SKIP "no Lumen checkout (allowed)"
      else other_skip=$((other_skip + 1)); note "$arm" SKIP "$line"; fi
    elif [ "$rc" -eq 0 ] && grep -qE "$want" <<<"$line"; then
      ran=$((ran + 1)); note "$arm" ran "$line"
    else
      failed=$((failed + 1)); note "$arm" FAILED "exit $rc: ${line:-<no output>}"
    fi
  }
  for a in $FRAME_ARMS; do
    wl=${WORKLOADS[$a]%% *}
    out=$("$0" run "$a" "$n" "$wl" 2>&1); rc=$?
    if [ "$a" = masonry-raw ]; then
      # Prints counts and no time, by design.
      judge "$a" "$rc" "$(head -n1 <<<"$out")" '[0-9]'
    else
      # A row is `arm wl n metric value us`. The arm ran if some row's
      # value is a positive number: an idle floor may honestly round to 0.0.
      local pos=$'\t0*[1-9][0-9]*\\.[0-9]+\tus$|\t0\\.0*[1-9][0-9]*\tus$'
      judge "$a" "$rc" "$(grep -m1 -E "$pos" <<<"$out" || head -n1 <<<"$out")" "$pos"
    fi
  done
  for a in $SIZE_ARMS; do
    out=$("$0" size "$a" 2>&1); rc=$?
    judge "$a" "$rc" "$(head -n1 <<<"$out")" $'\tsize\t[0-9.]+ MB exe'
  done
  # The rasteriser arm (`just vello`, and compare.sh's `vello` rows) is not
  # in cmd_build's table: compare.sh builds it on its own. Built here with
  # compare.sh's features, or it rots unseen -- it did, from M63/T63.6's
  # `shadow` signature until T100.41 met it.
  if (cd "$HERE" && cargo build --locked --release -q -p vello-cpu-arm --features simd,threads) \
      >"$BUILD/smoke-vello.log" 2>&1; then
    ran=$((ran + 1)); note vello-cpu-arm ran "builds (--features simd,threads)"
  else
    failed=$((failed + 1)); note vello-cpu-arm FAILED "did not build (see $BUILD/smoke-vello.log)"
  fi
  echo "smoke: $ran arms ran, $skipped Lumen arms skipped by name, $other_skip other skips, $failed failed (SIB=$SIB)"
  [ "$failed" -eq 0 ] || return 1
  [ "$other_skip" -eq 0 ] || return 77
  [ "$ran" -gt 0 ] || { echo "smoke: nothing ran" >&2; return 1; }
}

usage() { sed -n '2,40p' "${BASH_SOURCE[0]}"; }

main() {
  local c=${1:-}; shift || true
  case $c in
    list)  cmd_list ;;
    build) cmd_build "$@" ;;
    run)   cmd_run "$@" ;;
    size)  cmd_size "$@" ;;
    rss)   cmd_rss "$@" ;;
    plan)  cmd_plan "$@" ;;
    smoke) cmd_smoke ;;
    ""|-h|--help|help) usage ;;
    *) die "unknown command: $c (try: list build run size rss plan smoke)" ;;
  esac
}

# Sourcing defines the functions and does nothing else. Running is deliberate.
if [ "${BASH_SOURCE[0]}" = "${0}" ]; then
  main "$@"
fi
