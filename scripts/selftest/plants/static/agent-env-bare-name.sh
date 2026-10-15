# M48/T48.11 (R13-F10): a launcher reading the bare FULGURITE_AGENT bound
# one port while the client dialled another. A reader outside the window
# crate must be named. (M91/T91.53, R-scripts-gates-9.)
CHECK='./scripts/check_agent_env.sh'
EXPECT='agent-env: examples/counter-window/src/main.rs:[0-9]+:.*FULGURITE_AGENT'
plant() {
    append examples/counter-window/src/main.rs \
        'fn planted_reader() -> Option<String> { std::env::var("FULGURITE_AGENT").ok() }'
}
