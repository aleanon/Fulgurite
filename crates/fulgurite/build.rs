//! M83/T83.3 (docs/plan-gpu-extension.md, "Feature placement"): tell the
//! crates that depend on this one whether `Cmd::Shader` exists.
//!
//! A crate outside the core cannot write `cfg(feature = "shader")` for an
//! arm over `Cmd`: that tests *its own* feature, and under Cargo's feature
//! unification the core's can be on while its own is off, so the arm would
//! be dropped while the variant exists (E0004). With `links =
//! "fulgurite"`, the `cargo:shader=1` printed here reaches every direct
//! dependent's build script as `DEP_FULGURITE_SHADER`, which each turns
//! into `cfg(fulgurite_shader)`. Runs on the host, for the firmware's
//! `thumbv7em-none-eabihf` build too, and has no dependencies.
//!
//! `cargo:observe=1` the same way, since M98/T98.4's index half: a test
//! outside the core that overrides `Node::probe` or `Node::stats` (behind
//! the core's `observe`) needs the core's feature, not its own.
fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-env-changed=CARGO_FEATURE_SHADER");
    if std::env::var_os("CARGO_FEATURE_SHADER").is_some() {
        println!("cargo:shader=1");
    }
    println!("cargo:rerun-if-env-changed=CARGO_FEATURE_OBSERVE");
    if std::env::var_os("CARGO_FEATURE_OBSERVE").is_some() {
        println!("cargo:observe=1");
    }
}
