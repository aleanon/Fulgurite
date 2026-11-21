# M92/T92.2 (R-g-mem-11): scripts/check_minimal_size.sh holds
# `examples/minimal`'s release `.text` to 2% of the headline row in
# docs/results-embedded.md. Turning `a11y` on for the window crate links
# accesskit and its D-Bus stack into the smallest window (M54 measured
# +4.12 MiB on the showcase), so the gate must refuse it by name, with
# the measured figure, the headline and the delta printed.
CHECK='./scripts/check_minimal_size.sh'
EXPECT='minimal-size: the release window.s \.text is [0-9.]+% off the headline in docs/results-embedded\.md, over the 2% tolerance'
plant() {
    replace examples/minimal/Cargo.toml \
        'fulgurite-winit = { path = "../../crates/fulgurite-winit", default-features = false, features = ["fonts"] }' \
        'fulgurite-winit = { path = "../../crates/fulgurite-winit", default-features = false, features = ["fonts", "a11y"] }'
}
