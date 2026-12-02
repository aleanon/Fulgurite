# M94, R-h-close-28: a `harness = false` main that answers `--list
# --ignored` with its test is counted ignored by cargo-nextest and never
# run, while a plain `--list` still reads one test. Planted as
# agent_transport stood from f8fcd626 to the fix.
CHECK='./scripts/check_test_counts.sh'
EXPECT='fulgurite-winit/agent_transport lists all 1 of its tests as ignored too'
plant() {
    replace crates/fulgurite-winit/tests/agent_transport.rs \
        '        if !args.iter().any(|a| a == "--ignored") {
            println!("agent_transport: test");
        }' \
        '        println!("agent_transport: test");'
}
