# M39/T39.1 (R14-F1): a second agent server -- the socket loop copied
# into an example, as counter-window once had it -- must be named, by
# the count and the site. (M91/T91.53, R-scripts-gates-9: this check had
# no standing plant.)
CHECK='./scripts/check_one_agent_server.sh'
EXPECT='expected exactly one listener bind, in crates/fulgurite-agent/src/transport.rs; found 2'
plant() {
    append examples/counter-window/src/main.rs \
        'fn planted_second_server() { let _ = std::net::TcpListener::bind("127.0.0.1:0"); }'
}
