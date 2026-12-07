# M99/T99.6, R-n-agent-6 (tier: build, it runs `just scans`' methods
# scan). A method the agent's query router answers, added with no row in
# `METHODS`: a recording could not class it. The scan names it.
CHECK='cargo test -q -p fulgurite-source-index --test methods'
EXPECT='`app\.planted` is routed and has no row in METHODS'
plant() {
    replace crates/fulgurite-agent/src/lib.rs '            "app.perf" => self.perf(params),' '            "app.perf" => self.perf(params),
            "app.planted" => Ok(json!({})),'
}
