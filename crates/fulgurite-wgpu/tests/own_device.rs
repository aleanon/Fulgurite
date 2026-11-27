//! **A program that owns its device draws a display list into its own
//! texture** — M92/T92.81 (R-g-gpu-3).
//!
//! Every constructor here made its own instance, adapter and device, and
//! the only places a frame could go were the renderer's own swapchain and
//! a readback. A program with a wgpu scene of its own (a game, a viewer, a
//! tool with a 3D view) could not put a fulgurite UI into it.
//!
//! This test is that program: it makes the instance, the adapter, the
//! device and the queue itself, builds a context on them
//! (`GpuContext::from_device`), a renderer on that (`Gpu::on_context`),
//! draws a display list, and blits the frame into a texture **it** made
//! (`Gpu::blit_to`), then reads that texture back with its own code and
//! compares it with the renderer's readback, pixel for pixel. The device's
//! uncaptured-error handler is wgpu's default, which panics: a texture of
//! another device, or any validation error, fails the test by itself.
//!
//! **Red before T92.81**: it does not compile, "no function or associated
//! item named `from_device` found for struct `GpuContext`".
//!
//! Skips without an adapter under a plain `cargo test`; `just gpu` sets
//! FULGURITE_REQUIRE_GPU=1, under which a missing adapter fails.

use fulgurite::display::{Color, DisplayList};
use fulgurite_wgpu::{Gpu, GpuContext};

/// The caller's own device: what any wgpu program already has.
fn own_device() -> Option<(wgpu::Instance, wgpu::Adapter, wgpu::Device, wgpu::Queue)> {
    let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle());
    let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions::default())).ok();
    let Some(adapter) = adapter else {
        assert!(
            !std::env::var("FULGURITE_REQUIRE_GPU").is_ok_and(|v| v == "1"),
            "FULGURITE_REQUIRE_GPU=1 but no adapter (FULGURITE_ALLOW_SKIP=1 on the recipe to skip)"
        );
        eprintln!("gpu: no adapter — skipping (this is a supported configuration)");
        return None;
    };
    let (device, queue) = pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor {
        label: Some("the caller's device"),
        required_limits: adapter.limits(),
        ..Default::default()
    }))
    .expect("the caller's device");
    eprintln!("gpu: {:?}", adapter.get_info().name);
    Some((instance, adapter, device, queue))
}

/// The caller's texture read back with the caller's code.
fn read(device: &wgpu::Device, queue: &wgpu::Queue, tex: &wgpu::Texture, w: u32, h: u32) -> Vec<u8> {
    let padded = (w * 4).div_ceil(wgpu::COPY_BYTES_PER_ROW_ALIGNMENT) * wgpu::COPY_BYTES_PER_ROW_ALIGNMENT;
    let buf = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("the caller's readback"),
        size: (padded * h) as u64,
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });
    let mut enc = device.create_command_encoder(&wgpu::CommandEncoderDescriptor::default());
    enc.copy_texture_to_buffer(
        tex.as_image_copy(),
        wgpu::TexelCopyBufferInfo {
            buffer: &buf,
            layout: wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(padded), rows_per_image: Some(h) },
        },
        wgpu::Extent3d { width: w, height: h, depth_or_array_layers: 1 },
    );
    queue.submit([enc.finish()]);
    buf.slice(..).map_async(wgpu::MapMode::Read, |r| r.expect("map"));
    device.poll(wgpu::PollType::wait_indefinitely()).expect("poll");
    let data = buf.slice(..).get_mapped_range().expect("mapped");
    let mut out = Vec::with_capacity((w * h * 4) as usize);
    for row in 0..h as usize {
        out.extend_from_slice(&data[row * padded as usize..row * padded as usize + w as usize * 4]);
    }
    out
}

#[test]
fn a_display_list_drawn_on_the_callers_device_lands_in_the_callers_texture() {
    let Some((instance, adapter, device, queue)) = own_device() else { return };
    let (w, h) = (96u32, 64u32);

    let ctx = GpuContext::from_device(&instance, &adapter, &device, &queue).expect("a context on the caller's device");
    let mut gpu = Gpu::on_context(&ctx, w, h).expect("a renderer on the caller's context");
    println!("the renderer is on {}", gpu.adapter());

    let mut list = DisplayList::new();
    list.rect([8.0, 8.0, 40.0, 40.0], Color(220, 40, 40, 255));
    list.rect([48.0, 16.0, 88.0, 56.0], Color(30, 90, 200, 255));
    gpu.draw(&list, None, Some((Color(250, 250, 250, 255), [0.0, 0.0, w as f32, h as f32])));

    // The caller's texture, in the caller's format, on the caller's device.
    let format = wgpu::TextureFormat::Rgba8Unorm;
    let tex = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("the caller's texture"),
        size: wgpu::Extent3d { width: w, height: h, depth_or_array_layers: 1 },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
        view_formats: &[],
    });
    gpu.blit_to(&tex.create_view(&wgpu::TextureViewDescriptor::default()), format);
    let theirs = read(&device, &queue, &tex, w, h);
    let ours = gpu.read_rgba();
    assert_eq!(ours.len(), theirs.len(), "setup: the renderer's readback is {} bytes", ours.len());

    let red = theirs.chunks(4).filter(|p| p[0] > 200 && p[1] < 80 && p[2] < 80).count();
    let blue = theirs.chunks(4).filter(|p| p[2] > 180 && p[0] < 60).count();
    let differ = ours.chunks(4).zip(theirs.chunks(4)).filter(|(a, b)| a != b).count();
    println!(
        "the caller's texture: {red} red px (want 1,024), {blue} blue px (want 1,600); \
         {differ} px differ from the renderer's own readback (bound 0)"
    );
    assert_eq!(red, 32 * 32, "the caller's texture does not hold the red square");
    assert_eq!(blue, 40 * 40, "the caller's texture does not hold the blue square");
    assert_eq!(differ, 0, "the caller's texture differs from what the renderer drew");
}

/// **`GpuOptions::apis` is what the device is opened on** — M92/T92.81
/// (R-g-gpu-5). Each API this build compiled in, asked for alone, gives an
/// adapter of that API and no other; one it did not compile in gives none.
/// The accept direction and the refusal in one test, so a conversion that
/// ignored the set (every API, whatever was asked) fails by name.
///
/// **Not on NVIDIA's EGL** (R-g-close-80): wgpu 30 asks it for a GL 3.3
/// core context, whose GLSL 330 has no storage buffers, so no GL device
/// there runs this renderer and the GL case finds none. `just gpu` runs
/// this test under Mesa's EGL where NVIDIA's is installed.
#[test]
fn the_options_choose_the_graphics_api() {
    use fulgurite_shell::program::{GpuApis, GpuOptions};
    if own_device().is_none() {
        return;
    }
    let cases = [
        (GpuApis::VULKAN, "Vulkan", cfg!(feature = "vulkan")),
        (GpuApis::GLES, "Gl", cfg!(feature = "gles")),
    ];
    for (apis, word, built) in cases {
        let got = Gpu::headless_with(16, 16, &GpuOptions { apis, ..GpuOptions::DEFAULT });
        let name = got.as_ref().map(|g| g.adapter().to_string());
        println!("apis {apis:?} (compiled in: {built}): {name:?}");
        if built {
            let name = name.unwrap_or_else(|| panic!(
                    "no adapter for {apis:?}, which this build compiled in \
                     (on NVIDIA's EGL, R-g-close-80's known limit: run it under Mesa's EGL)"
                ));
            assert!(name.contains(&format!("({word},")), "asked for {apis:?} alone and got {name}");
            // **And the device draws** (R-g-close-80): a name is what an
            // adapter answers before its pipelines are built, and on
            // NVIDIA's GL 3.3 context a device opened with indirect-call
            // validation off answered one and then lost itself on the
            // shapes shader, so a name-only check passed on a device that
            // could draw nothing.
            let mut g = got.expect("the adapter named above");
            let mut list = DisplayList::new();
            list.rect([4.0, 4.0, 12.0, 12.0], Color(220, 40, 40, 255));
            g.draw(&list, None, Some((Color(250, 250, 250, 255), [0.0, 0.0, 16.0, 16.0])));
            let px = g.read_rgba();
            let red = px.chunks(4).filter(|p| p[0] > 180 && p[1] < 80 && p[2] < 80).count();
            println!("apis {apis:?}: {red} red px drawn (want 64), {} bytes read", px.len());
            assert_eq!(red, 64, "asked for {apis:?} alone: {name} opened and drew {red} of 64 red px");
        } else {
            assert!(name.is_none(), "asked for {apis:?}, which this build did not compile in, and got {name:?}");
        }
    }
}
