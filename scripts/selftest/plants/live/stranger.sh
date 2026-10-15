# R18-F1 (M42/T42.0, docs/plan-drive-identity.md §1.1): a leftover window
# holds the port. Both "strategy" legs of widget-drive used to fail to
# bind, drive that one stranger, and print `0 failed` with exit 0. Once
# fixed, the launcher refuses a port that already answers, before any
# build is driven. The stranger is started by run_check (the "edit" is a
# process, not a file), and it must be answering before the check runs.
# The port comes from scripts/selftest/live.sh, which keeps it out of the
# range the launcher picks from (M43/T43.13: `just ci` runs this inside a
# port range it was given).
PORT=${FULGURITE_SELFTEST_STRANGER_PORT:-7890}
CHECK="FULGURITE_LIVE_PORT=$PORT ./scripts/widget_drive.sh Switch"
EXPECT="port already answering on 127\.0\.0\.1:$PORT"
plant() { :; }
applied() {
    cargo build --release -q -p showcase --features agent || return 1
    [ -x target/release/showcase ]
}
run_check() {
    cp target/release/showcase target/selftest-stranger
    # Its output is kept: a stranger that never answers must say why
    # (exited, panicked, could not bind, or slow), or an intermittent red
    # here is undiagnosable. It went to /dev/null until M91's last close,
    # which met exactly that (ci 2274b76: "never answered", passing 3 of 3
    # alone).
    local slog=target/selftest-stranger.log
    FULGURITE_AGENT="127.0.0.1:$PORT" FULGURITE_AGENT_ADDR="127.0.0.1:$PORT" \
        target/selftest-stranger >"$slog" 2>&1 &
    local s=$!
    local up=0
    for _ in $(seq 100); do
        if (exec 3<>"/dev/tcp/127.0.0.1/$PORT") 2>/dev/null; then up=1; break; fi
        sleep 0.2
    done
    if [ "$up" -ne 1 ]; then
        echo "selftest: the stranger never answered on $PORT -- the plant did not apply"
        if kill -0 "$s" 2>/dev/null; then
            echo "selftest: the stranger (pid $s) is still running after 20 s"
        else
            wait "$s" 2>/dev/null; echo "selftest: the stranger exited with status $?"
        fi
        echo "selftest: its output ends:"; tail -n 15 "$slog" 2>/dev/null | sed 's/^/    | /'
        ss -ltnp 2>/dev/null | grep -E ":$PORT\\b" | sed 's/^/    port: /' || true
        kill "$s" 2>/dev/null; wait "$s" 2>/dev/null
        return 1
    fi
    echo "selftest: stranger pid $s answering on 127.0.0.1:$PORT"
    bash -c "$CHECK"
    local rc=$?
    kill "$s" 2>/dev/null; wait "$s" 2>/dev/null
    return "$rc"
}
