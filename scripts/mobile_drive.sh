#!/usr/bin/env bash
# `just mobile-drive`: the window on Android, on an emulator (M92/T92.50,
# R-g-mob-1, and R-g-mob-4's typing half; docs/plan-goal-fixes-d06e7bec.md).
#
# Packages `examples/mobile` with `cargo apk` for the emulator's ABI
# (`x86_64-linux-android`), boots an emulator of its own headless, installs
# and starts the package, forwards the agent's port and drives it with
# scripts/mobile_drive.py: identity, the first frame, a real tap, and text
# typed by the platform's input. Exit code is the verdict.
#
# WHAT IT NEEDS, AND THE SKIP. It resolves the SDK itself -- ANDROID_HOME,
# then ANDROID_SDK_ROOT, then ~/Android/Sdk -- and sets ANDROID_HOME and
# ANDROID_NDK_ROOT for cargo-apk (the newest NDK
# under the SDK unless ANDROID_NDK_ROOT names one), because none of them
# is on this machine's path (R-g-close-11). It exits 77 -- a skip, which
# `just live` counts as a failure unless FULGURITE_ALLOW_SKIP=1 -- when
# any of these is missing: the SDK's adb, emulator or avdmanager; the
# system image; an NDK; a usable /dev/kvm; cargo-apk; the Rust target.
# Never 0: "no emulator" and "the window works on Android" must not read
# the same.
#
# WHAT IT OWNS. An AVD of its own (`fulgurite-mobile-drive`, created from
# the image when missing; no other AVD is touched), an adb server on a
# port of its own (so it neither uses nor stops another one), and an
# emulator on console port 5580, refused if that port is taken. Both are
# stopped on every exit, the emulator by its exact pid. Each step has a
# timeout, and the boot wait is bounded (BOOT_TIMEOUT, 240 s).
#
# IDENTITY (M42's rule, through a forwarded port, where the live
# launcher's socket-owner check cannot reach): the endpoint must report
# `os` "android" and the pid `adb shell pidof` gives for the package, so
# it cannot be a desktop window left holding the port.
#
# THE SWITCH. An APK has no environment, so FULGURITE_AGENT_ADDR cannot be
# set for it; the window reads a property named for its own package
# instead (`fulgurite_winit::agent_property`:
# debug.fulgurite.agent.dev.fulgurite.mobile), and this sets it to
# `default`, the program's own 127.0.0.1:9230, and CLEARS it on every
# exit, so no later launch serves (R-g-close-56). The manifest carries
# INTERNET, which a socket needs even on loopback.
#
# AND THE OTHER DIRECTION. After the drive the switch is cleared, and the
# package is started again with the property of ANOTHER package, and the
# old device-wide name, both set: it must open no listener and say "agent:
# not served" (R-g-close-56's two showings, the second the old defect).
set -uo pipefail
cd "$(cd "$(dirname "$0")/.." && pwd)"

AVD=fulgurite-mobile-drive
IMAGE="system-images;android-34;google_apis;x86_64"
TARGET=x86_64-linux-android
PACKAGE=dev.fulgurite.mobile
CONSOLE=5580
SERIAL=emulator-$CONSOLE
BOOT_TIMEOUT=${BOOT_TIMEOUT:-240}
STEP_TIMEOUT=${STEP_TIMEOUT:-600}

skip() { echo "mobile-drive: skip -- $*"; exit 77; }
fail() { echo "mobile-drive: FAIL -- $*" >&2; exit 1; }

# --- the SDK, resolved here --------------------------------------------
SDK=${ANDROID_HOME:-${ANDROID_SDK_ROOT:-$HOME/Android/Sdk}}
[ -d "$SDK" ] || skip "no Android SDK at $SDK (ANDROID_HOME, else ANDROID_SDK_ROOT, else ~/Android/Sdk)"
ADB=$SDK/platform-tools/adb
EMULATOR=$SDK/emulator/emulator
AVDMANAGER=$(ls -d "$SDK"/cmdline-tools/*/bin/avdmanager 2>/dev/null | head -1)
[ -x "$ADB" ] || skip "no adb under $SDK/platform-tools"
[ -x "$EMULATOR" ] || skip "no emulator under $SDK/emulator"
[ -n "$AVDMANAGER" ] || skip "no avdmanager under $SDK/cmdline-tools"
img_dir=$SDK/$(echo "$IMAGE" | tr ';' '/')
[ -f "$img_dir/system.img" ] || skip "no system image $IMAGE under $SDK"
NDK=${ANDROID_NDK_ROOT:-$(ls -d "$SDK"/ndk/*/ 2>/dev/null | sort -V | tail -1)}
NDK=${NDK%/}
[ -n "$NDK" ] && [ -d "$NDK" ] || skip "no NDK under $SDK/ndk"
[ -r /dev/kvm ] && [ -w /dev/kvm ] || skip "/dev/kvm is missing or not usable by this user"
cargo apk --help >/dev/null 2>&1 || skip "no cargo-apk (cargo install cargo-apk)"
rustup target list --installed 2>/dev/null | grep -qx "$TARGET" || skip "the Rust target $TARGET is not installed"
unset ANDROID_SDK_ROOT  # deprecated; cargo-apk warns when it is set
export ANDROID_HOME=$SDK ANDROID_NDK_ROOT=$NDK
echo "mobile-drive: SDK $SDK, NDK $(basename "$NDK"), image $IMAGE, AVD $AVD"

# --- build first, so a later edit cannot fail a later step (R-g-close-52)
apk=target/debug/apk/mobile.apk
# MOBILE_GPU=1 packages the GPU renderer, Vulkan and GLES, preferred on
# any adapter (M92/T92.55): the emulator's is its own software GPU, and
# wgpu takes its Vulkan adapter (M92/T92.82). `vulkan` was a separate
# value until M102 folded `gpu-vulkan` into `gpu`; any other value fails
# rather than silently packaging the software canvas.
features=agent
case "${MOBILE_GPU:-}" in
    "") ;;
    1) features=agent,gpu ;;
    *) fail "MOBILE_GPU=${MOBILE_GPU}: want unset or 1 (\`vulkan\` is in \`gpu\` since M102)" ;;
esac
timeout "$STEP_TIMEOUT" cargo apk build -q -p mobile --lib --features "$features" --target "$TARGET" >target/mobile-drive-build.log 2>&1 \
    || { tail -20 target/mobile-drive-build.log >&2; fail "cargo apk build"; }
[ -f "$apk" ] || fail "cargo apk build wrote no $apk"
echo "mobile-drive: packaged $apk ($(stat -c %s "$apk") B)"

# --- the emulator, its adb server, and their teardown -----------------
export ANDROID_ADB_SERVER_PORT=${MOBILE_ADB_PORT:-5157}
adb() { timeout 120 "$ADB" -s "$SERIAL" "$@"; }
if (exec 3<>"/dev/tcp/127.0.0.1/$CONSOLE") 2>/dev/null; then
    fail "console port $CONSOLE is in use: another emulator is running there, and this leg will not drive it"
fi
if ! "$EMULATOR" -list-avds 2>/dev/null | grep -qx "$AVD"; then
    echo "mobile-drive: creating AVD $AVD from $IMAGE"
    echo no | timeout 300 "$AVDMANAGER" create avd -n "$AVD" -k "$IMAGE" -d pixel_6 >/dev/null \
        || fail "avdmanager could not create $AVD"
fi
log=target/mobile-drive-emulator.log
emu_pid=""
PROP=debug.fulgurite.agent.$PACKAGE
OTHER_PROP=debug.fulgurite.agent.dev.fulgurite.other
LEGACY_PROP=debug.fulgurite.agent
cleanup() {
    if [ -n "$emu_pid" ] && kill -0 "$emu_pid" 2>/dev/null; then
        for p in "$PROP" "$OTHER_PROP" "$LEGACY_PROP"; do
            timeout 20 "$ADB" -s "$SERIAL" shell setprop "$p" "''" >/dev/null 2>&1 || true
        done
    fi
    if [ -n "$emu_pid" ] && kill -0 "$emu_pid" 2>/dev/null; then
        kids=$(pgrep -P "$emu_pid" 2>/dev/null || true)
        timeout 20 "$ADB" -s "$SERIAL" emu kill >/dev/null 2>&1 || true
        for _ in $(seq 1 40); do kill -0 "$emu_pid" 2>/dev/null || break; sleep 0.25; done
        kill -0 "$emu_pid" 2>/dev/null && kill "$emu_pid" 2>/dev/null
        for k in $kids; do kill "$k" 2>/dev/null || true; done
        echo "mobile-drive: emulator $emu_pid stopped"
    fi
    timeout 20 "$ADB" kill-server >/dev/null 2>&1 || true
}
trap cleanup EXIT
"$EMULATOR" -avd "$AVD" -port "$CONSOLE" -no-window -no-audio -no-snapshot -no-boot-anim \
    -gpu swiftshader_indirect -no-metrics >"$log" 2>&1 &
emu_pid=$!
echo "mobile-drive: emulator pid $emu_pid on $SERIAL"
timeout 30 "$ADB" start-server >/dev/null 2>&1 || fail "adb could not start its server on port $ANDROID_ADB_SERVER_PORT"
booted=""
for i in $(seq 1 "$BOOT_TIMEOUT"); do
    kill -0 "$emu_pid" 2>/dev/null || { tail -5 "$log" >&2; fail "the emulator exited while booting"; }
    [ "$(timeout 5 "$ADB" -s "$SERIAL" shell getprop sys.boot_completed 2>/dev/null | tr -d '\r')" = 1 ] && { booted=$i; break; }
    sleep 1
done
[ -n "$booted" ] || { tail -5 "$log" >&2; fail "not booted after ${BOOT_TIMEOUT} s"; }
echo "mobile-drive: booted in about ${booted} s"

# --- settled: no configuration change for SETTLE s ---------------------
# A fresh boot applies overlays for some seconds after boot_completed, and
# each relaunches the foreground activity. **A relaunch hangs this window
# today** (R-g-close-55): onDestroy waits for `android_main` to return,
# and winit 0.30 drops the destroy without telling the application, so
# the activity is not responding until the system kills it. So the
# package starts once the system has stopped changing configuration, and
# a relaunch of it during the drive fails the leg by that name below.
SETTLE=${SETTLE:-6}
last=-1; quiet=0
for _ in $(seq 1 120); do
    n=$(timeout 10 "$ADB" -s "$SERIAL" logcat -d -b events 2>/dev/null | grep -c 'configuration_changed')
    if [ "$n" = "$last" ]; then quiet=$((quiet + 1)); else quiet=0; last=$n; fi
    [ "$quiet" -ge "$SETTLE" ] && break
    sleep 1
done
[ "$quiet" -ge "$SETTLE" ] || fail "the system was still changing configuration 120 s after boot"
echo "mobile-drive: settled ($last configuration changes, then none for ${SETTLE} s)"

# --- install, switch the endpoint on, start ----------------------------
adb install --no-incremental -r "$apk" >/dev/null || fail "adb install"
adb shell setprop "$PROP" default || fail "setprop"
adb logcat -c
adb shell am start -W -n "$PACKAGE/android.app.NativeActivity" >/dev/null || fail "am start"
port=$(python3 -c 'import socket; s=socket.socket(); s.bind(("127.0.0.1", 0)); print(s.getsockname()[1])')
adb forward "tcp:$port" tcp:9230 >/dev/null || fail "adb forward"

FULGURITE_AGENT_ADDR=127.0.0.1:$port MOBILE_ADB="$ADB" MOBILE_SERIAL=$SERIAL MOBILE_PACKAGE=$PACKAGE \
    timeout "$STEP_TIMEOUT" python3 scripts/mobile_drive.py
rc=$?
adb logcat -d >target/mobile-drive-logcat.log 2>/dev/null
adb logcat -d -b events >target/mobile-drive-events.log 2>/dev/null
panics=$(grep -c 'RustPanic' target/mobile-drive-logcat.log)
anrs=$(grep -c "ANR in $PACKAGE" target/mobile-drive-logcat.log)
relaunched=$(grep -c "wm_relaunch.*$PACKAGE" target/mobile-drive-events.log)
echo "mobile-drive: app log: $panics panics, $anrs ANRs, $relaunched relaunches (target/mobile-drive-logcat.log, -events.log)"
# Which renderer the window opened on, and why not the GPU when it asked
# (M92/T92.55): the emulator's GLES translator has no fragment storage
# buffers, so a `gpu` build is refused and draws with the software canvas.
grep -E 'RustStdoutStderr: (fulgurite: (not using|gpu|software)|no usable GPU)' target/mobile-drive-logcat.log \
    | sed -E 's/.*RustStdoutStderr: /mobile-drive: window: /' | head -3
adb shell am force-stop "$PACKAGE" || true

# --- the other direction: no listener without the package's own switch
adb shell setprop "$PROP" "''" || fail "setprop (clear)"
adb shell setprop "$OTHER_PROP" default || fail "setprop (other)"
adb shell setprop "$LEGACY_PROP" default || fail "setprop (legacy)"
echo "mobile-drive: switch cleared: $PROP='$(adb shell getprop "$PROP" | tr -d '\r')'; set: $OTHER_PROP, $LEGACY_PROP"
adb logcat -c
adb shell am start -W -n "$PACKAGE/android.app.NativeActivity" >/dev/null || fail "am start (second launch)"
drawn=""
for _ in $(seq 1 30); do
    adb logcat -d | grep -Eq 'RustStdoutStderr: fulgurite: (software|gpu)' && { drawn=1; break; }
    sleep 0.5
done
[ -n "$drawn" ] || fail "setup: the second launch never opened its window"
listening=$(adb shell cat /proc/net/tcp /proc/net/tcp6 | awk '$4 == "0A" && $2 ~ /:240E$/' | wc -l)
said=$(adb logcat -d | grep -c 'agent: not served')
echo "mobile-drive: second launch, switch cleared and another package's set: $listening listeners on 9230 (want 0), 'agent: not served' $said times (want 1)"
adb shell am force-stop "$PACKAGE" || true
[ "$listening" -eq 0 ] || fail "the endpoint opened without its package's switch (R-g-close-56)"
[ "$said" -ge 1 ] || fail "setup: the second launch did not say why it serves nothing"

[ "$relaunched" -eq 0 ] || fail "the activity was relaunched during the drive, which hangs the window (R-g-close-55)"
[ "$rc" -eq 0 ] || fail "the drive failed (exit $rc)"
[ "$panics" -eq 0 ] || fail "the application panicked"
[ "$anrs" -eq 0 ] || fail "the application stopped responding"
echo "mobile-drive: pass"
