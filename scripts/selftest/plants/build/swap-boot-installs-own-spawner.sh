# M99/T99.15, R-n-reload-1 (tier: build, it builds the window libraries). A
# swap boot goes through `Program::host` again, which installs the
# program's own spawner and so spawns the boot's held jobs at once: a swap
# a later session's boot refuses has run them.
CHECK='./scripts/window_reload_demo.sh'
EXPECT="the program's own spawner: a refused swap ran the new build's boot job [1-9]"
plant() {
    replace crates/fulgurite-shell/src/session.rs \
        'let (host, own) = program.host_unspawned();' \
        'let (host, own) = (program.host(), None);'
}
