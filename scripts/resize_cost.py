"""M95/T95.23 and T95.24's arm -- `docs/results-costs-m95d.md`.

Two counts a window's own X connection shows, on the display it is run
on (the reference is the private Xephyr `:73`):

- **X roundtrips per frame** (T95.24, R-i-platform-4). `proxy` is an X11
  protocol pass-through on a display number of its own: the window
  connects through it (launched with `DISPLAY` set to it alone), and it
  counts the window's requests by opcode. `GetGeometry` (opcode 14) is
  what `Window::inner_size` costs on winit 0.30's X11 back end, a
  blocking roundtrip. The drive moves the pointer over the window with
  XTest, on the display itself (its own connection is not counted), and
  divides the `GetGeometry` requests by the frames `app.presents` says
  ran (`presents` + `skipped`): `GetGeometry per frame N (bound 0.05)`.
- **Presents per resize** (T95.23, R-i-platform-2). Twenty configures of
  the window's size through Xlib, alternately larger and smaller, each
  waited for: the window's journal must report the new size, then the
  present count must stand still for a settle period, with a hang
  ceiling. `presents per resize N (bound 1.00 + lone Exposes L/20 = B)`:
  one present for the resize, and one more for each Expose the server
  sent the window **alone** -- in a read of the server's stream that
  holds no ConfigureNotify for that window (the owner's Q12,
  `docs/plan-review-fixes-7536906f.md` §4). Such an Expose is the
  platform's own redraw, which winit 0.30 cannot tell from a real one
  (`docs/results-costs-m95d.md` T95.23). Only the proxy sees the stream,
  so the direct leg prints its count and does not judge it. And every
  resize must present at least once (a blank or stale frame is the kill), checked by
  the surface's own size in `ui.screenshot` matching the configure, and
  the session's canvas (what it laid out and drew at) matching it too.
  Run at the scale the leg forces, which the drive checks first.

Counts, not clocks: the settle period only decides when to read, and a
late present can only raise the count. A measurement, not a gate in
`just ci`: it runs a window, on the display given.

The proxy also counts the server's events by type, so each resize's
present count is printed beside the Expose events it brought, and counts
per window the Exposes that arrived alone (above).

Usage:
  resize_cost.py proxy LISTEN_N TARGET_N CTRL_PATH
  resize_cost.py drive PORT CTRL_PATH SCALE   (CTRL_PATH `-`: no proxy,
                                               presents only)
  resize_cost.py panic PORT                   (R-i-close-17: a resize under
                                               M36's panic screen)
"""
import json, os, select, socket, struct, sys, threading, time


def proxy(listen_n, target_n, ctrl):
    path = f"/tmp/.X11-unix/X{listen_n}"
    counts = {}  # opcode -> requests, every client connection summed
    events = {}  # event type -> events the server sent, summed the same way
    # window -> Exposes that arrived in a read of the server's stream with
    # no ConfigureNotify for that window (M95/T95.23, Q12): the platform's
    # own redraw, apart from the resize's.
    lone = {}
    lock = threading.Lock()

    def pump_client(c, s, shared):
        buf = b""
        order = None
        setup = True
        while True:
            try:
                data = c.recv(65536)
            except OSError:
                data = b""
            if not data:
                break
            s.sendall(data)
            buf += data
            while True:
                if setup:
                    if len(buf) < 12:
                        break
                    order = "<" if buf[0:1] == b"l" else ">"
                    shared[0] = order
                    n_name, n_data = struct.unpack(order + "HH", buf[6:10])
                    need = 12 + (n_name + 3) // 4 * 4 + (n_data + 3) // 4 * 4
                    if len(buf) < need:
                        break
                    buf = buf[need:]
                    setup = False
                    continue
                if len(buf) < 4:
                    break
                op = buf[0]
                (length,) = struct.unpack(order + "H", buf[2:4])
                if length == 0:  # BIG-REQUESTS: a 32-bit length follows
                    if len(buf) < 8:
                        break
                    (length,) = struct.unpack(order + "I", buf[4:8])
                size = length * 4
                if size < 4 or len(buf) < size:
                    break
                with lock:
                    counts[op] = counts.get(op, 0) + 1
                buf = buf[size:]
        for x in (c, s):
            try:
                x.shutdown(socket.SHUT_RDWR)
            except OSError:
                pass

    def pump_server(s, c, order):
        # Replies, errors and events, after the setup reply: an error is 32
        # bytes, a reply and a GenericEvent 32 plus 4 x their length, every
        # other event 32.
        buf, setup = b"", True
        while True:
            try:
                data = s.recv(65536)
            except OSError:
                data = b""
            if not data:
                break
            try:
                c.sendall(data)
            except OSError:
                break
            buf += data
            exposed, configured = {}, set()  # this read's, by window
            while True:
                if setup:
                    if len(buf) < 8 or not order[0]:
                        break
                    (n,) = struct.unpack(order[0] + "H", buf[6:8])
                    if len(buf) < 8 + 4 * n:
                        break
                    buf, setup = buf[8 + 4 * n:], False
                    continue
                if len(buf) < 32:
                    break
                kind = buf[0] & 0x7F
                size = 32
                if kind == 1 or kind == 35:
                    (n,) = struct.unpack(order[0] + "I", buf[4:8])
                    size += 4 * n
                if len(buf) < size:
                    break
                if kind > 1:
                    with lock:
                        events[kind] = events.get(kind, 0) + 1
                if kind == EXPOSE:
                    (w,) = struct.unpack(order[0] + "I", buf[4:8])
                    exposed[w] = exposed.get(w, 0) + 1
                elif kind == CONFIGURE:
                    (w,) = struct.unpack(order[0] + "I", buf[8:12])
                    configured.add(w)
                buf = buf[size:]
            with lock:
                for w, k in exposed.items():
                    if w not in configured:
                        lone[w] = lone.get(w, 0) + k

    def serve(c):
        s = socket.socket(socket.AF_UNIX)
        s.connect(f"/tmp/.X11-unix/X{target_n}")
        shared = [None]  # the byte order, from the client's setup
        threading.Thread(target=pump_client, args=(c, s, shared), daemon=True).start()
        threading.Thread(target=pump_server, args=(s, c, shared), daemon=True).start()

    for p in (path, ctrl):
        if os.path.exists(p):
            os.unlink(p)
    lx = socket.socket(socket.AF_UNIX)
    lx.bind(path)
    lx.listen(8)
    lc = socket.socket(socket.AF_UNIX)
    lc.bind(ctrl)
    lc.listen(8)
    print(f"resize-cost: proxy :{listen_n} -> :{target_n}", flush=True)
    try:
        while True:
            r, _, _ = select.select([lx, lc], [], [])
            if lx in r:
                c, _ = lx.accept()
                serve(c)
            if lc in r:
                c, _ = lc.accept()
                with lock:
                    c.sendall(json.dumps({"requests": {str(k): v for k, v in counts.items()},
                                          "events": {str(k): v for k, v in events.items()},
                                          "lone_exposes": {str(k): v for k, v in lone.items()}}).encode())
                c.close()
    finally:
        for p in (path, ctrl):
            if os.path.exists(p):
                os.unlink(p)


GET_GEOMETRY = 14
EXPOSE, CONFIGURE = 12, 22  # core event codes: Expose, ConfigureNotify


def drive(port, ctrl, want_scale):
    from Xlib import X, display
    from Xlib.ext import xtest

    pid = int(os.environ["FULGURITE_LIVE_PID"])
    sk = socket.create_connection(("127.0.0.1", port), timeout=30)
    f = sk.makefile("rwb")
    n = [0]

    def call(method, params=None):
        n[0] += 1
        f.write((json.dumps({"jsonrpc": "2.0", "id": n[0], "method": method, "params": params or {}}) + "\n").encode())
        f.flush()
        r = json.loads(f.readline())
        if "result" not in r:
            sys.exit(f"resize-cost: {method} failed: {r}")
        return r["result"]

    direct = ctrl == "-"

    def requests():
        if direct:
            return {}
        c = socket.socket(socket.AF_UNIX)
        c.connect(ctrl)
        data = b""
        while True:
            d = c.recv(65536)
            if not d:
                break
            data += d
        got = json.loads(data)
        return {int(k): v for k, v in got["requests"].items()}

    def events():
        if direct:
            return {}
        c = socket.socket(socket.AF_UNIX)
        c.connect(ctrl)
        data = b""
        while True:
            d = c.recv(65536)
            if not d:
                break
            data += d
        return {int(k): v for k, v in json.loads(data)["events"].items()}

    def lone_exposes():
        """The Exposes the server sent the window alone, so far."""
        if direct:
            return 0
        c = socket.socket(socket.AF_UNIX)
        c.connect(ctrl)
        data = b""
        while True:
            d = c.recv(65536)
            if not d:
                break
            data += d
        return json.loads(data)["lone_exposes"].get(str(win.id), 0)

    def frames():
        r = call("app.presents")
        return r["presents"], r["skipped"]

    def settle(ceiling=60.0, still=0.5):
        """Until the present count stands still for `still` s (a hang
        ceiling of `ceiling` s): a late present only raises a count."""
        t0 = time.monotonic()
        last, since = frames(), time.monotonic()
        while time.monotonic() - t0 < ceiling:
            time.sleep(0.05)
            now = frames()
            if now != last:
                last, since = now, time.monotonic()
            elif time.monotonic() - since >= still:
                return now
        sys.exit("resize-cost: the window never stood still (hang ceiling)")

    d = display.Display(os.environ["FULGURITE_REAL_DISPLAY"])
    root = d.screen().root
    PID = d.intern_atom("_NET_WM_PID")

    def find(w):
        try:
            p = w.get_full_property(PID, X.AnyPropertyType)
            if p and p.value[0] == pid and w.get_attributes().map_state == X.IsViewable:
                return w
            for c in w.query_tree().children:
                r = find(c)
                if r:
                    return r
        except Exception:
            pass
        return None

    win = None
    t0 = time.monotonic()
    while win is None and time.monotonic() - t0 < 60:
        win = find(root)
        time.sleep(0.1)
    if win is None:
        sys.exit(f"resize-cost: no mapped window with _NET_WM_PID {pid}")
    settle()
    scale = call("ui.screenshot", {}).get("scale")
    print(f"resize-cost: the window's scale {scale} (the leg's {want_scale})", flush=True)
    if scale is None or abs(scale - want_scale) > 1e-6:
        sys.exit(f"resize-cost: FAIL -- setup: the window runs at scale {scale}, not the leg's {want_scale}")

    # 1. GetGeometry per frame, over pointer motions inside the window.
    g = win.get_geometry()
    o = win.translate_coords(root, 0, 0)
    ox, oy = -o.x, -o.y
    q0, f0 = requests(), frames()
    for i in range(200):
        x = ox + 10 + (i % 40) * max(1, (g.width - 20) // 40)
        y = oy + 10 + (i // 40) * max(1, (g.height - 20) // 5)
        xtest.fake_input(d, X.MotionNotify, x=x, y=y)
        d.sync()
        time.sleep(0.004)
    f1 = settle()
    q1 = requests()
    ran = (f1[0] - f0[0]) + (f1[1] - f0[1])
    geo = q1.get(GET_GEOMETRY, 0) - q0.get(GET_GEOMETRY, 0)
    total = sum(q1.values()) - sum(q0.values())
    per = geo / ran if ran else float("inf")
    if not direct:
        print(f"resize-cost: GetGeometry per frame {per:.2f} (bound 0.05): {geo} GetGeometry, "
              f"{total} requests in all, over {ran} frames ({f1[0] - f0[0]} presented, {f1[1] - f0[1]} not)", flush=True)
    ok = True
    if direct:
        print("resize-cost: direct on the display, no proxy: requests and events not counted", flush=True)
    elif ran < 5:
        print(f"resize-cost: FAIL -- setup: only {ran} frames for 200 motions; the motions did not reach the window")
        ok = False
    elif per > 0.05:
        print(f"resize-cost: FAIL -- {per:.2f} GetGeometry per frame (bound 0.05)")
        ok = False

    # 2. Presents per resize.
    N = 20
    g = win.get_geometry()
    base = (g.width, g.height)
    p0 = settle()
    short, each = [], []
    e0, l0 = events(), lone_exposes()
    for k in range(N):
        ev0, lv0 = events(), lone_exposes()
        size = (base[0] + 10 + (k % 2) * 20, base[1] + 10 + (k % 2) * 6)
        before = frames()
        win.configure(width=size[0], height=size[1])
        d.sync()
        # The resize landed: the window presented at least once, and the
        # surface it reads back is the configured size.
        t1 = time.monotonic()
        while frames()[0] == before[0] and time.monotonic() - t1 < 60:
            time.sleep(0.02)
        settle()
        shot = call("ui.screenshot", {"source": "surface"})
        got = (shot.get("width"), shot.get("height"))
        # And the session's own canvas: what it laid out and drew at.
        canvas = call("ui.screenshot", {})
        drew = (canvas.get("width"), canvas.get("height"))
        ev1 = events()
        exposes = ev1.get(EXPOSE, 0) - ev0.get(EXPOSE, 0)
        alone = lone_exposes() - lv0
        each.append(frames()[0] - before[0] if not exposes
                    else f"{frames()[0] - before[0]}(+{exposes} expose, {alone} alone)")
        if frames()[0] == before[0] or got != size or drew != size:
            short.append((k, size, got, drew, frames()[0] - before[0]))
    p1 = settle()
    e1, l1 = events(), lone_exposes()
    alone = l1 - l0
    if not direct:
        print(f"resize-cost: over the resizes the server sent {e1.get(CONFIGURE, 0) - e0.get(CONFIGURE, 0)} ConfigureNotify "
              f"and {e1.get(EXPOSE, 0) - e0.get(EXPOSE, 0)} Expose, {alone} of them alone", flush=True)
    per = (p1[0] - p0[0]) / N
    # The decided bound (Q12): one present a resize, and one for each
    # Expose that arrived alone.
    bound = 1.0 + alone / N
    if direct:
        print(f"resize-cost: presents per resize {per:.2f} (not judged: no proxy, so the lone Exposes are not counted): "
              f"{p1[0] - p0[0]} presents over {N} resizes, {p1[1] - p0[1]} redraws that presented nothing; each {each}",
              flush=True)
    else:
        print(f"resize-cost: presents per resize {per:.2f} (bound 1.00 + lone Exposes {alone}/{N} = {bound:.2f}): "
              f"{p1[0] - p0[0]} presents over {N} resizes, {p1[1] - p0[1]} redraws that presented nothing; each {each}",
              flush=True)
    if short:
        print(f"resize-cost: FAIL -- {len(short)} resize(s) left the surface unpresented or at another size: {short[:4]}")
        ok = False
    if not direct and per > bound + 1e-9:
        print(f"resize-cost: FAIL -- {per:.2f} presents per resize (bound 1.00 + lone Exposes {alone}/{N} = {bound:.2f})")
        ok = False
    sys.exit(0 if ok else 1)


def panic(port):
    """R-i-close-17's leg: a resize under M36's panic screen. panic-app
    --window, site 1 armed and fired; the window configured larger under
    the screen; then `app.retry`. The surface and the session's canvas must
    be the configured size under the screen and after the retry."""
    from Xlib import X, display

    pid = int(os.environ["FULGURITE_LIVE_PID"])
    sk = socket.create_connection(("127.0.0.1", port), timeout=30)
    f = sk.makefile("rwb")
    n = [0]

    def call(method, params=None):
        n[0] += 1
        f.write((json.dumps({"jsonrpc": "2.0", "id": n[0], "method": method, "params": params or {}}) + "\n").encode())
        f.flush()
        r = json.loads(f.readline())
        if "result" not in r:
            sys.exit(f"resize-cost [panic]: {method} failed: {r}")
        return r["result"]

    d = display.Display()
    root = d.screen().root
    PID = d.intern_atom("_NET_WM_PID")

    def find(w):
        p = w.get_full_property(PID, X.AnyPropertyType)
        if p and p.value[0] == pid and w.get_attributes().map_state == X.IsViewable:
            return w
        for c in w.query_tree().children:
            r = find(c)
            if r:
                return r
        return None

    win, t0 = None, time.monotonic()
    while win is None and time.monotonic() - t0 < 60:
        win = find(root)
        time.sleep(0.1)
    if win is None:
        sys.exit(f"resize-cost [panic]: no mapped window with _NET_WM_PID {pid}")

    def sizes():
        a, b = call("ui.screenshot", {"source": "surface"}), call("ui.screenshot", {})
        return (a["width"], a["height"]), (b["width"], b["height"])

    def until(cond, what):
        t = time.monotonic()
        while not cond():
            if time.monotonic() - t > 60:
                sys.exit(f"resize-cost [panic]: {what} (hang ceiling)")
            time.sleep(0.02)

    call("input.click", {"selector": "#arm1"})
    call("input.click", {"selector": "#go"})
    until(lambda: call("app.failure")["failure"], "the armed site never failed")
    g = win.get_geometry()
    want = (g.width + 40, g.height + 30)
    p0 = call("app.presents")["presents"]
    win.configure(width=want[0], height=want[1])
    d.sync()
    until(lambda: call("app.presents")["presents"] > p0, "the resize under the screen never presented")
    under = sizes()

    def shown():
        # Frames the loop presented and frames a request presented itself
        # (`in_requests`, M93/T93.0): `app.retry` draws its first frame in
        # the request.
        r = call("app.presents")
        return r["presents"] + r.get("in_requests", 0)

    p1 = shown()
    call("app.retry")
    until(lambda: not call("app.failure")["failure"], "the retry did not clear the failure")
    # The retry's first frame: the application's, at whatever size it reads.
    until(lambda: shown() > p1, "the retried application never presented")
    after = sizes()
    print(f"resize-cost [panic]: configured {want} under the screen; surface and canvas {under} under it, "
          f"{after} after the retry (want {want} at each)", flush=True)
    sys.exit(0 if under == (want, want) and after == (want, want) else 1)


if __name__ == "__main__":
    if sys.argv[1] == "proxy":
        proxy(int(sys.argv[2]), int(sys.argv[3]), sys.argv[4])
    elif sys.argv[1] == "panic":
        panic(int(sys.argv[2]))
    elif sys.argv[1] == "drive":
        drive(int(sys.argv[2]), sys.argv[3], float(sys.argv[4]))
    else:
        sys.exit(__doc__)
