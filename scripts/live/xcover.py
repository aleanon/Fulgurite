"""Cover a live window entirely, and take the cover away -- M92/T92.67.

An override-redirect window mapped over the whole of a mapped one: on a
display with no compositing manager (Xephyr, as `scripts/present_rate.sh`
and `scripts/idle_count.sh` run), the X server sends the covered window a
VisibilityNotify, fully obscured, which winit reports as
`WindowEvent::Occluded(true)`; taking the cover away sends the opposite
(R-g-close-7 probed both). Under a compositor the server reports no
obscuring at all, so a leg that covers must stay on a private display.

    cover = Cover(pid)   # the window whose _NET_WM_PID is pid
    cover.on(); ...; cover.off()
"""
from Xlib import X, display


class Cover:
    def __init__(self, pid):
        self.d = display.Display()
        self.root = self.d.screen().root
        self.atom = self.d.intern_atom("_NET_WM_PID")
        self.pid = pid
        self.win = self._find(self.root)
        if self.win is None:
            raise SystemExit(f"xcover: no mapped window with _NET_WM_PID {pid}")
        self.cover = None

    def _find(self, w):
        try:
            p = w.get_full_property(self.atom, X.AnyPropertyType)
            if p and p.value[0] == self.pid and w.get_attributes().map_state == X.IsViewable:
                return w
            for c in w.query_tree().children:
                r = self._find(c)
                if r:
                    return r
        except Exception:
            pass
        return None

    def on(self):
        """Map a black override-redirect window 8 px past every edge."""
        g = self.win.get_geometry()
        o = self.win.translate_coords(self.root, 0, 0)
        s = self.d.screen()
        self.cover = self.root.create_window(-o.x - 8, -o.y - 8, g.width + 16, g.height + 16, 0, s.root_depth,
                                             X.InputOutput, X.CopyFromParent, background_pixel=s.black_pixel,
                                             override_redirect=True)
        self.cover.map()
        self.d.sync()

    def off(self):
        if self.cover is not None:
            self.cover.destroy()
            self.d.sync()
            self.cover = None
