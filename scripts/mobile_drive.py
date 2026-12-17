#!/usr/bin/env python3
"""The drive half of `just mobile-drive` (M92/T92.50): `examples/mobile`
on an Android emulator, through the agent over `adb forward`.

scripts/mobile_drive.sh boots the emulator, installs and starts the
package and forwards the port; it runs this with FULGURITE_AGENT_ADDR at
the forwarded port and MOBILE_ADB / MOBILE_SERIAL / MOBILE_PACKAGE naming
the device. Each step prints the quantity beside what it must be.

1. identity: the endpoint reports os "android" and the pid
   `adb shell pidof` gives for the package;
2. the first frame: a frame was presented, with pixels, and the label
   reads its first value;
3. a real tap, `adb shell input tap` at the button's centre in physical
   pixels: the count moves by one (winit's touch, promoted by the host),
   and the button is not left hovered once the finger lifts (T92.51);
4. typing: the field focused through the agent, `adb shell input text
   hello` reads "hello", and one KEYCODE_DEL reads "hell". Text arrives as
   key events: winit's Android back end sends no composition.

Insets (T92.53): the top inset the window took from `content_rect()` is
above 0, and the first child's top is at or below it.

The lifecycle (T92.54): HOME, then the activity started again, tells the
session one Suspended and one Resumed, and a tap still counts after it.

The input method (T92.52) is read at launch (not allowed, the system log
names no `showSoftInput` and the keyboard is down), with the field
focused (allowed, and `dumpsys input_method` reads the keyboard up), and
after a tap moves focus to the button (not allowed, the keyboard down).
"""
from __future__ import annotations

import json
import os
import subprocess
import sys
import time

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__))))
from agent_client import AgentClient  # noqa: E402

ADB = os.environ["MOBILE_ADB"]
SERIAL = os.environ["MOBILE_SERIAL"]
PACKAGE = os.environ["MOBILE_PACKAGE"]
ADDR = os.environ["FULGURITE_AGENT_ADDR"]


def adb(*args: str) -> str:
    return subprocess.run([ADB, "-s", SERIAL, *args], check=True, capture_output=True, text=True, timeout=60).stdout


def fail(msg: str) -> None:
    print(f"mobile-drive: FAIL -- {msg}", file=sys.stderr)
    sys.exit(1)


def nodes(c: AgentClient) -> dict[str, dict]:
    tree = c.rpc("ui.getTree")
    return {n["wid"]: n for n in tree["nodes"] if "wid" in n}


def settle(c: AgentClient, want, read, what: str, timeout: float = 10.0):
    """Live actions do not auto-wait: re-query until `read` gives `want`."""
    deadline = time.time() + timeout
    got = None
    while time.time() < deadline:
        got = read()
        if got == want:
            return got
        time.sleep(0.2)
    fail(f"{what}: read {got!r}, want {want!r} after {timeout} s")


def keyboard_shown() -> bool:
    """Whether the system's input method window is up: `mInputShown` in
    `dumpsys input_method`."""
    return any("mInputShown=true" in l for l in adb("shell", "dumpsys", "input_method").splitlines())


def connect(timeout: float = 60.0) -> AgentClient:
    """The first answer, not the first connection: `adb forward` accepts a
    connection on the host whether or not anything listens on the device,
    so a port that accepts proves nothing. Every read is bounded (10 s), so
    a window that stops answering fails the leg instead of hanging it."""
    deadline = time.time() + timeout
    last = None
    while time.time() < deadline:
        try:
            c = AgentClient(ADDR)
            c.sock.settimeout(10.0)
            c.rpc("app.diagnostics")
            return c
        except (OSError, SystemExit, RuntimeError, ValueError) as e:
            last = e
            time.sleep(0.5)
    fail(f"no answer from the agent at {ADDR} within {timeout} s: {last}")
    raise AssertionError


def main() -> None:
    c = connect()

    # 1. identity
    proc = c.rpc("app.diagnostics")["process"]
    print(f"mobile-drive: endpoint os {proc.get('os')!r} (want 'android'), pid {proc.get('pid')}, "
          f"strategy {proc.get('strategy')}, features {proc.get('features')}, "
          f"font {proc.get('fonts', {}).get('face')}")
    if proc.get("os") != "android":
        fail("the endpoint is not the Android process")
    pid = adb("shell", "pidof", PACKAGE).strip()
    print(f"mobile-drive: adb pidof {PACKAGE}: {pid} (want the endpoint's {proc.get('pid')})")
    if str(proc.get("pid")) != pid:
        fail("the endpoint's pid is not the package's")

    # 2. the first frame
    perf = c.rpc("app.perf")
    px = perf["window"]["damaged_px"]
    print(f"mobile-drive: first frame: frame {perf['frame']}, {px['n']} frames sampled, "
          f"max {px['max']} px damaged (want >= 1 frame, > 0 px)")
    if perf["frame"] < 1 or px["n"] < 1 or px["max"] <= 0:
        fail("no frame was presented")
    label = nodes(c)["value"].get("value")
    print(f"mobile-drive: #value reads {label!r} (want 'tapped 0 times')")
    if label != "tapped 0 times":
        fail("the label is not the program's first value")

    # 2b. the input method at launch (M92/T92.52, R-g-mob-4): nothing is
    # focused, so the window has not asked for the soft keyboard. It asked
    # at open until T92.52 (`set_ime_allowed(true)`, which winit answers
    # on Android with `showSoftInput`), and Android logged declining it.
    allowed = c.rpc("app.diagnostics").get("ime_allowed")
    asked = adb("logcat", "-d").count("showSoftInput")
    shown = keyboard_shown()
    print(f"mobile-drive: at launch ime_allowed {allowed} (want False), the system log names showSoftInput "
          f"{asked} times (want 0), mInputShown {shown} (want False)")
    if allowed is not False:
        fail(f"the window allowed the input method with nothing focused: {allowed!r}")
    if asked or shown:
        fail("the window asked for the soft keyboard at launch")

    density = int(adb("shell", "wm", "density").split()[-1])
    scale = density / 160.0

    # 2c. insets (M92/T92.53, R-g-mob-5): the root is laid out below the
    # status bar. The window sets the edges `content_rect()` leaves it as
    # insets; the first child's top, in physical px, is at or below the
    # top one, which is above 0. Until T92.53 it was at 0, under the bar.
    def first_top():
        return nodes(c)["value"]["bounds"][1] * scale
    insets = settle(c, True, lambda: (c.rpc("app.diagnostics").get("insets") or [0, 0])[1] > 0,
                    "a top inset above 0 (content_rect().top)") and c.rpc("app.diagnostics")["insets"]
    top = first_top()
    print(f"mobile-drive: insets {insets} px (content_rect, want top > 0); #value's top {top:.1f} px "
          f"(want >= {insets[1]})")
    # The screen as the device shows it, for a person to look at.
    with open("target/mobile-drive-screen.png", "wb") as f:
        subprocess.run([ADB, "-s", SERIAL, "exec-out", "screencap", "-p"], stdout=f, check=True, timeout=60)
    # Half a pixel: the bound is in physical px, the bounds logical times a
    # non-integer density.
    if top < insets[1] - 0.5:
        fail(f"the first child is laid out under the status bar: its top {top:.1f} px is above the inset {insets[1]}")

    # 3. a real tap, through the platform's touch input
    before = c.rpc("app.perf")["frame"]
    x, y, r, b = nodes(c)["tap"]["bounds"]
    px_x, px_y = round((x + r) / 2 * scale), round((y + b) / 2 * scale)
    print(f"mobile-drive: tap #tap at ({px_x}, {px_y}) px, density {density} (scale {scale})")
    # **A tap, sent again when the system drops it.** **While the activity's opening transition
    # runs, the system drops a touch before the window ever sees it**, and
    # names the drop in its log in one of three ways: "Dropping untrusted
    # touch event" when the tap lands on a starting window above the app,
    # "No new touched window" when it finds no touchable window at all, and
    # "Not sending touch gesture to ... ActivityRecordInputSink ... because
    # it has config NO_INPUT_CHANNEL" when the activity's transition sink,
    # which has no input channel, is on top (seen only under load, where
    # the transition runs longest) (M102/T102.19, R-g-close-71). Focus is granted 100 to 300 ms before
    # that transition finishes, so a tap after focus can still be dropped,
    # in bursts. A tap the log says was dropped is sent again until it
    # counts, under one hang ceiling; one the log does not name must count.
    #
    # **R-g-close-71 was this drive's.** It knew only the first message, so
    # a tap dropped another way read as a tap the window lost: 15 of 40
    # runs on the emulator's Vulkan GPU, whose slow first frame after a
    # resume lengthens the transition. It was first placed below
    # fulgurite, in winit or android-activity, from a misread `dumpsys
    # input` (its recent queue lists what the dispatcher received, not
    # where it went). Probes in both, compared over a lost and a passing
    # run, showed the queue never read a lost tap, and the dispatcher's
    # log named every one (`docs/plan-cleanup-m102.md`, T102.19).
    #
    # **Waited for, not slept on**: each tap waits until the count moves
    # or the log names its drop, and prints how long the answer took.
    DROPS = ("Dropping untrusted touch event", "No new touched window",
             "ActivityRecordInputSink")
    SINK = "because it has config NO_INPUT_CHANNEL"
    HANG_S = 60.0

    def tap_until(want: str, what: str) -> None:
        """Tap #tap until #value reads `want`, sending again a tap the log
        says the system dropped, under one hang ceiling (above)."""
        start = time.time()
        attempt = 0
        while True:
            attempt += 1
            adb("logcat", "-c")
            f0 = c.rpc("app.perf")["frame"]
            adb("shell", "input", "tap", str(px_x), str(px_y))
            t0 = time.time()
            counted = dropped = None
            while time.time() - start < HANG_S:
                if nodes(c)["value"].get("value") == want:
                    counted = True
                    break
                log_now = adb("logcat", "-d")
                dropped = next((d for d in DROPS if d in log_now
                                and (d != "ActivityRecordInputSink" or SINK in log_now)), None)
                if dropped:
                    break
                time.sleep(0.1)
            took = time.time() - t0
            if counted:
                print(f"mobile-drive: {what}: tap {attempt} counted {took:.2f} s after it was sent "
                      f"({time.time() - start:.2f} s after the first; ceiling {HANG_S:.0f} s, a hang bound, not judged)")
                break
            if dropped and time.time() - start < HANG_S:
                print(f"mobile-drive: {what}: tap {attempt} dropped by the system during the "
                      f"transition ({dropped!r}); again")
                continue
            # Where it died: a window still running frames got the tap and
            # ignored it; one whose frame count stood still never ran the
            # frame that would have dispatched it.
            f1 = c.rpc("app.perf")["frame"]
            touch = [l for l in adb("logcat", "-d").splitlines() if "fulgurite" in l.lower()][-8:]
            print(f"mobile-drive: frame {f0} at the tap, {f1} after {took:.0f} s; the window's last log lines: {touch}")
            diag = c.rpc("app.diagnostics")
            print(f"mobile-drive: diagnostics after the lost tap: {json.dumps(diag)[:1500]}")
            logs = c.rpc("app.logs")
            print(f"mobile-drive: app.logs tail: {json.dumps(logs)[-1500:]}")
            disp = [l for l in adb("logcat", "-d").splitlines() if "InputDispatcher" in l or "Transition" in l][-20:]
            print("mobile-drive: the dispatcher's and the transitions' log lines:\n  " + "\n  ".join(disp))
            why = (f"the system kept dropping it ({dropped!r}) for {HANG_S:.0f} s" if dropped
                   else "the log names no dropped touch")
            fail(f"{what} did not count in {time.time() - start:.0f} s "
                 f"(attempt {attempt}; {why}; frames {f0} -> {f1})")

    # The first launch runs the same opening transition as the start after
    # HOME, so a drop there is sent again too. No first tap has been seen
    # dropped with a logged reason: 4 of 40 loaded runs failed here before
    # this went through `tap_until` with nothing captured, and 1 of 20
    # after it with the dispatcher silent and the window running frames
    # (open, M102/T102.19).
    tap_until("tapped 1 times", "the first tap on #tap")
    print("mobile-drive: #value reads 'tapped 1 times' after the tap")
    # The finger lifted: nothing is hovered (M92/T92.51, R-g-mob-8). A tap
    # used to leave the button in its hover shade until the next touch.
    def tap_state():
        return c.rpc("ui.getAppliedStyles", selector="#tap")["state"].get("hovered")
    settle(c, False, tap_state, "#tap's hovered state after the finger lifted")
    print("mobile-drive: #tap hovered False after the finger lifted (want False)")
    # What the tap's frames rasterised (M92/T92.55, R-g-mob-6): softbuffer
    # hands every buffer back at age 0 on Android, and until T92.66 the
    # raster followed that age, so every frame drew the whole screen. The
    # raster follows the frame's damage now; only the copy is whole.
    screen = px["max"]
    since = c.rpc("app.perf", since=before)["since"]
    drawn = since["damaged_px"] or 0
    backend = c.rpc("app.presents").get("backend")
    print(f"mobile-drive: the tap's {since['frames']} frames rasterised {drawn} px in all on {backend!r} "
          f"(bound: under one screen, {screen} px; each frame was a whole screen before T92.66)")
    if since["frames"] < 1 or drawn <= 0:
        fail("setup: the tap drew no frame")
    if drawn >= screen:
        fail(f"the tap's frames rasterised {drawn} px, a whole screen or more (R-g-mob-6)")

    # 4. typing, by the platform's key events
    r = c.rpc("input.invokeAction", selector="#field", action="focus")
    if not r.get("handled"):
        fail(f"focusing #field was not handled: {r}")
    # The field has focus: the window asks for the keyboard (T92.52).
    settle(c, True, lambda: c.rpc("app.diagnostics").get("ime_allowed"), "ime_allowed with #field focused")
    settle(c, True, keyboard_shown, "the soft keyboard (dumpsys input_method mInputShown) with #field focused")
    print("mobile-drive: #field focused: ime_allowed True (want True), mInputShown true (want true); "
          f"insets with the keyboard up {c.rpc('app.diagnostics').get('insets')} (a record)")
    adb("shell", "input", "text", "hello")
    settle(c, "hello", lambda: nodes(c)["field"].get("value"), "`input text hello` into #field")
    print("mobile-drive: #field reads 'hello' (want 'hello')")
    adb("shell", "input", "keyevent", "KEYCODE_DEL")
    settle(c, "hell", lambda: nodes(c)["field"].get("value"), "one KEYCODE_DEL in #field")
    print("mobile-drive: #field reads 'hell' after one delete (want 'hell')")
    # Focus leaves the field for the button: the window puts it away.
    adb("shell", "input", "tap", str(px_x), str(px_y))
    settle(c, "tapped 2 times", lambda: nodes(c)["value"].get("value"), "a second tap on #tap")
    settle(c, False, lambda: c.rpc("app.diagnostics").get("ime_allowed"), "ime_allowed after the tap moved focus to #tap")
    settle(c, False, keyboard_shown, "the soft keyboard (mInputShown) after focus left #field")
    print("mobile-drive: focus on #tap: ime_allowed False (want False), mInputShown false (want false)")

    # 5. the lifecycle (M92/T92.54, R-g-mob-9): HOME takes the window's
    # surface away and starting the activity again gives it back, without
    # relaunching the activity. The session is told one Suspended and one
    # Resumed, and nothing at launch; the window draws and answers after
    # it. The window told the session nothing until T92.54.
    life = c.rpc("app.diagnostics").get("lifecycle")
    print(f"mobile-drive: lifecycle before HOME {life} (want 0 suspended, 0 resumed)")
    if not life or life["suspended"] or life["resumed"]:
        fail(f"the session was told a lifecycle before any: {life}")
    adb("shell", "input", "keyevent", "KEYCODE_HOME")
    # With no window the session's methods are refused ("no window yet"):
    # wait for the refusal, which says the surface went.
    def suspended_now():
        try:
            c.rpc("app.diagnostics")
            return False
        except RuntimeError as e:
            return "no window" in str(e)
    settle(c, True, suspended_now, "the window's surface gone after HOME")
    adb("shell", "am", "start", "-W", "-n", f"{PACKAGE}/android.app.NativeActivity")
    def resumed():
        try:
            return c.rpc("app.diagnostics")["lifecycle"]["resumed"]
        except RuntimeError:
            return None
    settle(c, 1, resumed, "Resumed told after the activity came back")
    life = c.rpc("app.diagnostics")["lifecycle"]
    print(f"mobile-drive: lifecycle after HOME and a start {life} (want 1 suspended, 1 resumed)")
    if (life["suspended"], life["resumed"]) != (1, 1):
        fail(f"the round trip was told {life}")
    # A tap the system delivers before the window has focus again goes to
    # nobody (the first run's tap did): wait until it is the focused one.
    settle(c, True, lambda: any(PACKAGE in l for l in adb("shell", "dumpsys", "window").splitlines()
                                if "mCurrentFocus" in l), "the window focused again after the start")
    # And a tap after it counts: `tap_until` (defined with the first tap).
    tap_until("tapped 3 times", "a tap after the round trip")
    settle(c, "tapped 3 times", lambda: nodes(c)["value"].get("value"), "a tap after the round trip")
    perf = c.rpc("app.perf")
    print(f"mobile-drive: after the round trip a tap counts ('tapped 3 times'), frame {perf['frame']}")
    print("mobile-drive: drive: pass")


if __name__ == "__main__":
    main()
