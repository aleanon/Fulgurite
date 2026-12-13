# M101/T101.3: scripts/check_consumer_sizes.sh holds `examples/minimal`'s
# release `.text` to the absolute ceiling in docs/results-consumers.md,
# "The size ceilings". Turning `a11y` on for the window crate links
# accesskit and its D-Bus stack into the smallest window (+2.85 MB of
# `.text` when T101.3 was shown red), so the gate must refuse it by name,
# with the amount over. It is the same plant as minimal-size-a11y.sh, so
# the selftest copy builds that binary once for both.
CHECK='./scripts/check_consumer_sizes.sh desktop'
EXPECT='consumer-sizes: FAIL -- the default desktop.s \.text \(examples/minimal, release, alone\) is [0-9]+ B over its ceiling in docs/results-consumers\.md'
plant() {
    replace examples/minimal/Cargo.toml \
        'fulgurite-winit = { path = "../../crates/fulgurite-winit", default-features = false, features = ["fonts"] }' \
        'fulgurite-winit = { path = "../../crates/fulgurite-winit", default-features = false, features = ["fonts", "a11y"] }'
}
