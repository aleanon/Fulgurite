# M95/T95.19 (R-i-close-8): fwq printed the device tree's cold-frame model
# beside its timer session, a whole session of another tree, which read
# above it while the gate stayed green. A line printed with a model must
# be one the script judges against that model.
CHECK='./scripts/check_stack.sh'
EXPECT='timer session is printed beside a model \(1496 B\) that is not judged against it'
plant() {
    replace fixtures/embedded/src/bin/fwq.rs '"stack: timer session {timer_stack} B / 4096 (budget only)"' '"stack: timer session {timer_stack} B / 4096 (model {model})"'
}
