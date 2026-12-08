# M99/T99.15, R-n-reload-1 (tier: build, it builds the window libraries). A
# swap boot installs the pool again, as `Local::unlent` did for every
# session: the jobs its boot returned run before the swap is known to go
# ahead, so a swap a later session's boot refuses has run them.
CHECK='./scripts/window_reload_demo.sh'
EXPECT="the pool: a refused swap ran the new build's boot job [1-9]"
plant() {
    replace crates/fulgurite-shell/src/session.rs \
        's.owed = Some(own.unwrap_or_else(|| Box::new(s.host.pool())));' \
        's.owed = own; s.install_pool();'
}
