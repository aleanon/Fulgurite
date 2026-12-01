# M92/T92.97 (R-g-deps-4): an advisory reached only through a default-off
# feature is reported, because the graph is every feature of every member.
# Dropping its acceptance names it. The plant targeted gtk3's
# RUSTSEC-2024-0420 (the `dialogs` feature) until RustSec withdrew it
# (2026-08-14), after which dropping it stayed green; zvariant's
# RUSTSEC-2026-0370 arrives only through the window crate's default-off
# `a11y` and `tray`, the same shape. (The file keeps its name so the
# plant's history stays in one place.)
CHECK='./scripts/check_deny.sh'
EXPECT='RUSTSEC-2026-0370'
plant() {
    drop_lines deny.toml 'RUSTSEC-2026-0370'
}
