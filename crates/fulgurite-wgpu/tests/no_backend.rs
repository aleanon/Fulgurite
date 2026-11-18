//! M92/T92.21: a build of this crate with no GPU back end for its
//! platform answers "no adapter"; it does not panic.
//!
//! The back ends are cargo features, so a dependent can name none of
//! them, or only ones its target lacks. `wgpu::Instance::new` panics in
//! such a build, and a window that asked for the GPU would die opening
//! it, where every other missing-adapter case falls back to the software
//! canvas.
//!
//! **This test proves something only in a build without a back end**:
//! `cargo test -p fulgurite-wgpu --no-default-features --test no_backend`,
//! which `scripts/check_backend_builds.sh` runs, requiring the line this
//! prints. In the default build it says so and checks the other
//! direction, that the flag reads true.
use fulgurite_wgpu::Gpu;

#[test]
fn a_build_with_no_back_end_finds_no_adapter_and_does_not_panic() {
    let any = cfg!(any(feature = "vulkan", feature = "gles", feature = "metal", feature = "dx12"));
    if fulgurite_wgpu::has_backend() {
        assert!(any, "has_backend is true in a build with no back-end feature");
        println!("no_backend: this build HAS a back end; nothing to refuse (run with --no-default-features)");
        return;
    }
    let adapters = fulgurite_wgpu::adapters();
    let gpu = Gpu::headless_accepting(64, 64, true);
    println!(
        "no_backend: no back end for this platform: adapters {} (want 0), headless {} (want none)",
        adapters.len(),
        if gpu.is_some() { "some" } else { "none" }
    );
    assert!(adapters.is_empty(), "adapters listed in a build with no back end: {adapters:?}");
    assert!(gpu.is_none(), "a GPU opened in a build with no back end");
}
