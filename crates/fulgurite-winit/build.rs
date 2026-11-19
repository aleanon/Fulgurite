//! M92/T92.20: say which features are missing when a Linux build names no
//! display server.
//!
//! The window crate takes winit and softbuffer without their default
//! features, and its own `x11` and `wayland` forward their back ends. With
//! neither, softbuffer (when the `software` feature has it in the build at
//! all, M92/T92.22) fails first, on E0392 inside a macro of its own,
//! which says nothing a reader of their own manifest can act on, and winit
//! follows with "the platform you're compiling for is not supported". A
//! build script has no dependencies, so cargo runs it beside theirs and
//! this message is printed with those errors: first on a warm cache, and
//! possibly not at all on the very first build, when softbuffer can fail
//! before this script is compiled (cargo starts nothing new after a
//! failure). `scripts/check_backend_builds.sh` asks twice for that reason.
//! The targets are the ones winit's X11 and Wayland back
//! ends serve; every other target has one back end and no feature for it.
fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    let os = std::env::var("CARGO_CFG_TARGET_OS").unwrap_or_default();
    let free_unix = matches!(os.as_str(), "linux" | "freebsd" | "dragonfly" | "netbsd" | "openbsd");
    let has = |f: &str| std::env::var_os(format!("CARGO_FEATURE_{f}")).is_some();
    if free_unix && !has("X11") && !has("WAYLAND") {
        eprintln!(
            "\nfulgurite-winit: no windowing back end is enabled for target_os = \"{os}\".\n\
             Enable `x11`, `wayland` or both (the default features have both). With\n\
             `default-features = false`, name them:\n\n    \
             fulgurite-winit = {{ version = \"...\", default-features = false, features = [\"x11\"] }}\n"
        );
        std::process::exit(1);
    }
}
