# M92/T92.24 (R-g-deps-5, R-g-desk-12): a `compile_error!` under
# `#[cfg(windows)]` in the window crate. Until `just cross-check` no
# recipe compiled a Windows arm, so this left the whole gate green.
CHECK='./scripts/cross_check.sh x86_64-pc-windows-msvc'
EXPECT='x86_64-pc-windows-msvc: fulgurite-winit, no default features: FAILED'
plant() {
    append crates/fulgurite-winit/src/lib.rs '#[cfg(windows)] compile_error!("planted: an arm only Windows compiles");'
}
