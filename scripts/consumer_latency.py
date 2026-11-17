#!/usr/bin/env python3
"""One launch's input latency for `scripts/consumer_builds.sh latency`
(M92/T92.5): five clicks on `examples/minimal`'s button, `app.perf`'s
`last.input_latency_ns` after each, and the maximum printed as
`latency: max <ms> ms of [..] count <n>`.

It is `scripts/ui_check.py`'s `check_latency` quantity, read without that
check's budgets, because this is a record: the ceiling lives in
docs/results-consumers.md. Three things are asserted so a launch in which
nothing happened cannot print a figure: every click was handled, every
click produced a latency, and the counter the clicks drive reads 5.
"""
import sys
import time

from agent_client import AgentClient, DEFAULT_ADDR, wait_for_port

CLICKS = 5


def main() -> int:
    wait_for_port(DEFAULT_ADDR)
    c = AgentClient(DEFAULT_ADDR)
    lat = []
    for i in range(CLICKS):
        c.click("button")
        time.sleep(0.05)  # let the redraw the click requested present
        ns = c.rpc("app.perf")["last"]["input_latency_ns"]
        if ns is None:
            sys.exit(f"consumer-latency: click {i + 1} reported no input latency: nothing was presented for it")
        lat.append(ns / 1e6)
    value = c.rpc("ui.getTree")
    text = repr(value)
    want = f"clicked {CLICKS} times"
    if want not in text:
        sys.exit(f"consumer-latency: setup: the tree does not read '{want}', so the clicks did not land")
    print(f"latency: max {max(lat):.3f} ms of [{', '.join(f'{v:.3f}' for v in lat)}] count {CLICKS}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
