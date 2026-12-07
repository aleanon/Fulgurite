# M99/T99.5, R-n-close-4 (tier: build, it runs the reveal sweep). A
# repeater's reveal arm made never to match, so it declines as it did
# before: a row half past its box stays there, and the sweep names it.
CHECK='cargo test -q -p fulgurite-shell --features agent,session --test reveal_axes'
EXPECT='fixture: #list > %[0-9]+ \(vertical\): .*"reachable":false'
plant() {
    replace crates/fulgurite/src/repeat.rs '            Event::Reveal { h, .. } => {' '            Event::Reveal { h, .. } if false => {'
}
