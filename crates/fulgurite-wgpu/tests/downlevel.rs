//! **A device without fragment storage buffers is refused, not a panic** —
//! M92/T92.55 (R-g-mob-10, R-g-gpu-1).
//!
//! The shapes pipeline reads gradient stops and glass materials from two
//! read-only storage buffers in its fragment stage. A GLES 3.0 or
//! WebGL2-class device has none (`Limits::downlevel_webgl2_defaults`:
//! `max_storage_buffers_per_shader_stage` 0), and until T92.55 the
//! adapter's acceptance looked only at its type, the device was asked for
//! the adapter's limits, and the bind group layout was made with no error
//! scope: on such a device wgpu's uncaptured-error handler panicked where
//! the window should have kept the software canvas.
//!
//! No such adapter is on this machine, so a device is **asked for** those
//! limits on whatever adapter there is (`Gpu::headless_limited`), twice:
//! with the acceptance check, which refuses it before a device is made,
//! and without it, where the pipeline's error scope is what answers. Both
//! must be `None`. The accept direction is the same constructor at the
//! adapter's own limits, which must draw.
//!
//! Skips without an adapter under a plain `cargo test`; `just gpu` sets
//! FULGURITE_REQUIRE_GPU=1, under which a missing adapter fails.

use fulgurite_wgpu::Gpu;

fn gpu_required() -> bool {
    std::env::var("FULGURITE_REQUIRE_GPU").is_ok_and(|v| v == "1")
}

/// The machine's adapter at its own limits, or `None` (a skip) without one.
fn adapter_limits() -> Option<wgpu::Limits> {
    match Gpu::headless(16, 16) {
        Some(g) => {
            eprintln!("gpu: {}", g.adapter());
            Some(g.device_limits())
        }
        None => {
            assert!(!gpu_required(), "FULGURITE_REQUIRE_GPU=1 but no adapter (FULGURITE_ALLOW_SKIP=1 on the recipe to skip)");
            eprintln!("gpu: no adapter — skipping (this is a supported configuration)");
            None
        }
    }
}

/// WebGL2's limits, which are GLES 3.0's: no storage buffer in any stage.
fn webgl2() -> wgpu::Limits {
    let l = wgpu::Limits::downlevel_webgl2_defaults();
    assert_eq!(l.max_storage_buffers_per_shader_stage, 0, "setup: WebGL2's limits have storage buffers");
    l
}

/// Refused by the acceptance check, before a device is made.
#[test]
fn a_webgl2_class_device_is_refused_before_a_device_is_made() {
    let Some(own) = adapter_limits() else { return };
    println!(
        "the adapter offers {} storage buffers per stage (the pipeline needs {})",
        own.max_storage_buffers_per_shader_stage,
        fulgurite_wgpu::STORAGE_BUFFERS_NEEDED
    );
    assert!(
        own.max_storage_buffers_per_shader_stage >= fulgurite_wgpu::STORAGE_BUFFERS_NEEDED,
        "setup: the adapter itself cannot run the shapes pipeline"
    );
    let got = Gpu::headless_limited(64, 64, webgl2(), true);
    println!("at WebGL2's limits, checked: {}", if got.is_some() { "a renderer" } else { "None" });
    assert!(got.is_none(), "a device with no fragment storage buffers was accepted");
}

/// With the check skipped, the device is made at those limits and the
/// pipeline's creation fails validation: the error scope turns that into
/// `None`. Before T92.55 this was the uncaptured-error handler's panic.
#[test]
fn without_the_check_the_error_scope_answers_none_not_a_panic() {
    let Some(_) = adapter_limits() else { return };
    let got = Gpu::headless_limited(64, 64, webgl2(), false);
    println!("at WebGL2's limits, unchecked: {}", if got.is_some() { "a renderer" } else { "None" });
    assert!(got.is_none(), "a pipeline the device cannot bind was made without an error");
}

/// The accept direction: the same constructor, at the adapter's own
/// limits, makes a renderer that draws.
#[test]
fn at_the_adapters_own_limits_the_same_constructor_draws() {
    use fulgurite::display::{Color, DisplayList, Renderer, Scene};
    let Some(own) = adapter_limits() else { return };
    let mut g = Gpu::headless_limited(64, 64, own, true).expect("the adapter's own limits were refused");
    let mut list = DisplayList::default();
    list.rect([8.0, 8.0, 40.0, 40.0], Color(200, 30, 30, 255));
    g.render_scene(Scene { page: Some(Color(255, 255, 255, 255)), ..Scene::whole(&list, 64, 64) });
    let px = g.read_rgba();
    let at = |x: usize, y: usize| &px[(y * 64 + x) * 4..(y * 64 + x) * 4 + 3];
    println!("inside the rect {:?}, outside {:?}", at(20, 20), at(50, 50));
    assert_eq!(at(20, 20), [200, 30, 30], "the renderer made at the adapter's limits did not draw");
    assert_eq!(at(50, 50), [255, 255, 255]);
}
