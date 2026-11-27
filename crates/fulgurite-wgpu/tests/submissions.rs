//! **A frame and what consumes it are one submission** — M92/T92.82
//! (R-g-gpu-10).
//!
//! Every presented frame was two encoders and two `queue.submit`s: the
//! shapes passes in `draw`'s, then the blit in `present`'s. `draw` now
//! leaves its encoder pending, and the blit, a caller's blit and a
//! readback record into it. A headless renderer has no surface to present
//! to, so the blit is [`Gpu::blit_to`], the same pass into a caller's
//! texture, and the readback is [`Gpu::read_rgba`].
//!
//! These are **counts** ([`Gpu::submissions`]), so no timing is judged
//! here; `examples/gpu_costs.rs blit` times what the merge saves.
//!
//! The second test is the rule that keeps a pending frame correct: a
//! second draw before anything consumed the first must submit the first
//! before it writes its own instances, or the first frame's passes run
//! with the second frame's buffers (or are dropped). Both frames' pixels
//! are read back.
//!
//! Skips without an adapter under a plain `cargo test`; `just gpu` sets
//! FULGURITE_REQUIRE_GPU=1, under which a missing adapter fails.

use fulgurite::display::{Color, DisplayList};
use fulgurite_wgpu::{Gpu, GpuContext};

const W: u32 = 64;
const H: u32 = 48;

fn gpu() -> Option<Gpu> {
    let g = Gpu::headless(W, H);
    match &g {
        Some(g) => eprintln!("gpu: {}", g.adapter()),
        None => {
            assert!(
                !std::env::var("FULGURITE_REQUIRE_GPU").is_ok_and(|v| v == "1"),
                "FULGURITE_REQUIRE_GPU=1 but no adapter (FULGURITE_ALLOW_SKIP=1 on the recipe to skip)"
            );
            eprintln!("gpu: no adapter — skipping (this is a supported configuration)");
        }
    }
    g
}

fn page() -> Option<(Color, [f32; 4])> {
    Some((Color(250, 250, 250, 255), [0.0, 0.0, W as f32, H as f32]))
}

fn count(px: &[u8], f: impl Fn(&[u8]) -> bool) -> usize {
    px.chunks(4).filter(|p| f(p)).count()
}

/// A device of the test's own, for the caller's texture `blit_to` needs.
fn own() -> Option<(wgpu::Device, Gpu)> {
    gpu()?;
    let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle());
    let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions::default())).ok()?;
    let (device, queue) = pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor {
        required_limits: adapter.limits(),
        ..Default::default()
    }))
    .ok()?;
    let ctx = GpuContext::from_device(&instance, &adapter, &device, &queue)?;
    let g = Gpu::on_context(&ctx, W, H)?;
    Some((device, g))
}

#[test]
fn a_drawn_frame_and_its_blit_or_readback_are_one_submission() {
    let Some((device, mut g)) = own() else { return };
    let format = wgpu::TextureFormat::Rgba8Unorm;
    let tex = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("the caller's texture"),
        size: wgpu::Extent3d { width: W, height: H, depth_or_array_layers: 1 },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
        view_formats: &[],
    });
    let view = tex.create_view(&wgpu::TextureViewDescriptor::default());
    let mut list = DisplayList::new();
    list.rect([8.0, 8.0, 24.0, 24.0], Color(220, 40, 40, 255));

    let s0 = g.submissions();
    g.draw(&list, None, page());
    let drawn = g.submissions() - s0;
    g.blit_to(&view, format);
    let with_blit = g.submissions() - s0;

    let s1 = g.submissions();
    g.draw(&list, Some([8.0, 8.0, 24.0, 24.0]), page());
    let px = g.read_rgba();
    let with_read = g.submissions() - s1;

    let s2 = g.submissions();
    g.draw(&list, Some([8.0, 8.0, 24.0, 24.0]), page());
    let _ = g.present();
    let with_present = g.submissions() - s2;

    println!(
        "submissions: a draw alone {drawn} (want 0, pending), draw + blit_to {with_blit} (want 1), \
         draw + read_rgba {with_read} (want 1), draw + present (headless) {with_present} (want 1)"
    );
    // The setup drew: a readback of 16x16 red, so the counts are of a
    // frame that happened.
    let red = count(&px, |p| p[0] > 180 && p[1] < 80 && p[2] < 80);
    assert_eq!(red, 16 * 16, "setup: the frame drew {red} of 256 red px");
    assert_eq!(drawn, 0, "a draw submitted on its own, before anything consumed it");
    assert_eq!(with_blit, 1, "a draw and its blit took {with_blit} submissions");
    assert_eq!(with_read, 1, "a draw and its readback took {with_read} submissions");
    assert_eq!(with_present, 1, "a headless draw and present took {with_present} submissions");
}

#[test]
fn a_second_draw_submits_the_first_before_writing_its_own() {
    let Some(mut g) = gpu() else { return };
    // Frame one: red over the left half. Frame two, under a damage on the
    // right half only: blue there. Nothing consumes frame one between the
    // draws, so it is still pending when frame two writes its instances.
    let mut one = DisplayList::new();
    one.rect([0.0, 0.0, 32.0, 48.0], Color(220, 40, 40, 255));
    let mut two = DisplayList::new();
    two.rect([32.0, 0.0, 64.0, 48.0], Color(30, 90, 200, 255));
    let s0 = g.submissions();
    g.draw(&one, None, page());
    g.draw(&two, Some([32.0, 0.0, 64.0, 48.0]), page());
    let px = g.read_rgba();
    let n = g.submissions() - s0;
    let red = count(&px, |p| p[0] > 180 && p[1] < 80 && p[2] < 80);
    let blue = count(&px, |p| p[2] > 180 && p[0] < 60);
    println!("two draws then a readback: {red} red px (want 1,536), {blue} blue px (want 1,536), {n} submissions (want 2)");
    assert_eq!(red, 32 * 48, "the first frame's pixels are missing: it was dropped or drawn with the second's buffers");
    assert_eq!(blue, 32 * 48, "the second frame's pixels are missing");
    assert_eq!(n, 2, "two draws and a readback took {n} submissions");
}
