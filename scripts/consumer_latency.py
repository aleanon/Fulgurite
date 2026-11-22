#!/usr/bin/env python3
"""One launch's input latency for `scripts/consumer_builds.sh latency`
(M92/T92.5): CONSUMERS_CLICKS clicks (default 10; T92.5 took five) on
`examples/minimal`'s button, `app.perf`'s `last.input_latency_ns` after
each, printed as `latency: max <ms> ms of [<every click, in order>] count <n>`.

**Every click is a sample.** Since 2026-11-22 the recipe keeps all the
clicks of all its launches and judges their median and 90th percentile;
the maximum is printed and not judged (docs/results-consumers.md, "The
timing rule"). The launch's maximum stays first on the line only so a log
taken before then reads the same.

It is `scripts/ui_check.py`'s `check_latency` quantity, read without that
check's budgets, because the ceilings live in docs/results-consumers.md.
Two things are asserted so a launch in which nothing happened cannot
print a figure: every click produced a latency, and the counter the
clicks drive reads the number of clicks.
"""
import os
import sys
import time

from agent_client import AgentClient, DEFAULT_ADDR, wait_for_port

CLICKS = int(os.environ.get("CONSUMERS_CLICKS", "10"))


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
