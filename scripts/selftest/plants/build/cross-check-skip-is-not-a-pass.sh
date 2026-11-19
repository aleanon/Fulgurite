# M92/T92.24: a build script that cannot run for the target. The row is
# a skip, the script exits 77, and the skip is refused because the row is
# not in scripts/cross-check.allow -- a configuration that could not be
# checked must not read as one that was.
CHECK='./scripts/cross_check.sh x86_64-pc-windows-msvc'
EXPECT='x86_64-pc-windows-msvc: fulgurite-winit, no default features: SKIP\(77\) -- a build script cannot run for this target'
plant() {
    replace crates/fulgurite-winit/build.rs \
        '    println!("cargo:rerun-if-changed=build.rs");' \
        '    println!("cargo:rerun-if-changed=build.rs");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        eprintln!("planted: this build script needs something the machine lacks");
        std::process::exit(1);
    }'
}
