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
use fulgurite_wgpu::{BlitError, Gpu, GpuContext};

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
    gpu.blit_to(&tex).expect("blit");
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

/// **An sRGB texture receives the frame's bytes, not their encoding** —
/// M96/T96.17 (R-j-gpu-1, Q8). The target holds sRGB-encoded bytes in an
/// `Rgba8Unorm` texture; a blit pass writing an `*Srgb` view applies the
/// hardware's linear-to-sRGB encode on top, so every colour washed out
/// (the review's probe: `Color(128, 64, 200)` landed as `[188, 137, 229]`).
/// `Bgra8UnormSrgb` is a wgpu program's commonest first surface format.
///
/// The family is every sRGB colour format a caller can render to, each
/// made with its non-sRGB view format allowed: each must hold exactly
/// what the renderer's own readback holds.
#[test]
fn an_srgb_texture_receives_the_frames_bytes_unencoded() {
    let Some((instance, adapter, device, queue)) = own_device() else { return };
    let (w, h) = (32u32, 16u32);
    let ctx = GpuContext::from_device(&instance, &adapter, &device, &queue).expect("a context");
    let mut gpu = Gpu::on_context(&ctx, w, h).expect("a renderer");
    let mut list = DisplayList::new();
    list.rect([0.0, 0.0, 16.0, 16.0], Color(128, 64, 200, 255));
    list.rect([16.0, 0.0, 32.0, 16.0], Color(30, 200, 90, 255));
    for format in SRGB_FORMATS {
        gpu.draw(&list, None, Some((Color(250, 250, 250, 255), [0.0, 0.0, w as f32, h as f32])));
        let tex = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("the caller's sRGB texture"),
            size: wgpu::Extent3d { width: w, height: h, depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[format.remove_srgb_suffix()],
        });
        gpu.blit_to(&tex).expect("blit");
        let mut theirs = read(&device, &queue, &tex, w, h);
        if format.remove_srgb_suffix() == wgpu::TextureFormat::Bgra8Unorm {
            theirs.chunks_mut(4).for_each(|p| p.swap(0, 2));
        }
        let ours = gpu.read_rgba();
        assert_eq!(ours.len(), theirs.len(), "setup: the renderer's readback is {} bytes", ours.len());
        assert_eq!(&ours[..4], &[128, 64, 200, 255], "setup: the renderer drew the colour");
        let differ = ours.chunks(4).zip(theirs.chunks(4)).filter(|(a, b)| a != b).count();
        println!("{format:?}: first px {:?} against {:?}; {differ} px differ (bound 0)", &theirs[..4], &ours[..4]);
        assert_eq!(differ, 0, "{format:?}: the caller's texture holds {:?} where the renderer drew {:?}", &theirs[..4], &ours[..4]);
    }
}

/// Every sRGB colour format a blit can render to (8-bit RGBA and BGRA are
/// the two a surface or a scene offers).
const SRGB_FORMATS: [wgpu::TextureFormat; 2] =
    [wgpu::TextureFormat::Rgba8UnormSrgb, wgpu::TextureFormat::Bgra8UnormSrgb];

/// **And refuses, typed, where there is no such view** — M96/T96.17
/// (Q8). An sRGB texture made without its non-sRGB view format has no view
/// that takes the target's bytes as they are; a texture without
/// `RENDER_ATTACHMENT` has no pass that writes it. Each is a `BlitError`,
/// not a validation panic from the caller's device (its handler is wgpu's
/// default, which panics) and not washed-out colours.
#[test]
fn a_texture_no_view_can_write_unencoded_is_refused_by_type() {
    let Some((instance, adapter, device, queue)) = own_device() else { return };
    let ctx = GpuContext::from_device(&instance, &adapter, &device, &queue).expect("a context");
    let mut gpu = Gpu::on_context(&ctx, 8, 8).expect("a renderer");
    let make = |format, usage, view_formats: &[wgpu::TextureFormat]| {
        device.create_texture(&wgpu::TextureDescriptor {
            label: Some("a texture blit_to refuses"),
            size: wgpu::Extent3d { width: 8, height: 8, depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format,
            usage,
            view_formats,
        })
    };
    let target = wgpu::TextureUsages::RENDER_ATTACHMENT;
    for format in SRGB_FORMATS {
        gpu.draw(&DisplayList::new(), None, None);
        let got = gpu.blit_to(&make(format, target, &[]));
        println!("{format:?} without its view format: {got:?}");
        assert_eq!(
            got,
            Err(BlitError::SrgbWithoutLinearView { format, needs: format.remove_srgb_suffix() }),
            "{format:?} without its view format"
        );
    }
    let got = gpu.blit_to(&make(wgpu::TextureFormat::Rgba8Unorm, wgpu::TextureUsages::COPY_SRC, &[]));
    println!("Rgba8Unorm without RENDER_ATTACHMENT: {got:?}");
    assert_eq!(got, Err(BlitError::NotRenderTarget { format: wgpu::TextureFormat::Rgba8Unorm }));
    // The accept direction on the same renderer: a plain texture still takes the frame.
    assert_eq!(gpu.blit_to(&make(wgpu::TextureFormat::Rgba8Unorm, target, &[])), Ok(()));
}

/// **Every texture `blit_to` cannot write is a `BlitError`** — M97/T97.18
/// (R-k-gpu-2, decision Q6 of `docs/plan-review-fixes-a24949d4.md`). The
/// blit's shader writes a float colour into one single-sampled image, so
/// a texture whose format is not a float colour (an integer or a depth
/// format) or that is multisampled cannot be its target. Each was a panic
/// from the caller's device (wgpu's default handler) before T97.18: in
/// `create_render_pipeline`, or at the frame encoder's finish. So was a
/// texture whose default view is not one 2D image -- more than one mip
/// level or layer, or 3D (R-k-close-17, found by this test's first draft). Each case runs on a fresh renderer under
/// `catch_unwind`, so one panic does not hide the next, and the accepting
/// case runs in the same session.
#[test]
fn every_texture_class_the_blit_cannot_write_is_refused_by_type() {
    use std::panic::{catch_unwind, AssertUnwindSafe};
    let Some((instance, adapter, device, queue)) = own_device() else { return };
    let ctx = GpuContext::from_device(&instance, &adapter, &device, &queue).expect("a context");
    struct Case {
        name: &'static str,
        format: wgpu::TextureFormat,
        samples: u32,
        mips: u32,
        layers: u32,
        dimension: wgpu::TextureDimension,
    }
    let d2 = wgpu::TextureDimension::D2;
    let case = |name, format, samples, mips, layers, dimension| Case { name, format, samples, mips, layers, dimension };
    let refused = [
        case("an integer format", wgpu::TextureFormat::Rgba8Uint, 1, 1, 1, d2),
        case("a signed integer format", wgpu::TextureFormat::R32Sint, 1, 1, 1, d2),
        case("four samples", wgpu::TextureFormat::Rgba8Unorm, 4, 1, 1, d2),
        case("a depth format", wgpu::TextureFormat::Depth32Float, 1, 1, 1, d2),
        case("a depth-stencil format", wgpu::TextureFormat::Depth24PlusStencil8, 1, 1, 1, d2),
        case("two mip levels", wgpu::TextureFormat::Rgba8Unorm, 1, 2, 1, d2),
        case("two layers", wgpu::TextureFormat::Rgba8Unorm, 1, 1, 2, d2),
        case("a 3D texture", wgpu::TextureFormat::Rgba8Unorm, 1, 1, 2, wgpu::TextureDimension::D3),
    ];
    let accepted = [
        case("plain Rgba8Unorm", wgpu::TextureFormat::Rgba8Unorm, 1, 1, 1, d2),
        case("a float format", wgpu::TextureFormat::Rgba16Float, 1, 1, 1, d2),
    ];
    let run = |c: &Case| {
        let tex = device.create_texture(&wgpu::TextureDescriptor {
            label: Some(c.name),
            size: wgpu::Extent3d { width: 8, height: 8, depth_or_array_layers: c.layers },
            mip_level_count: c.mips,
            sample_count: c.samples,
            dimension: c.dimension,
            format: c.format,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            view_formats: &[],
        });
        let mut gpu = Gpu::on_context(&ctx, 8, 8).expect("a renderer");
        gpu.draw(&DisplayList::new(), None, None);
        let got = catch_unwind(AssertUnwindSafe(|| {
            let r = gpu.blit_to(&tex);
            // The pass is submitted with the frame: finish it here, so a
            // refusal the device would raise on submission raises now.
            device.poll(wgpu::PollType::wait_indefinitely()).expect("poll");
            r
        }));
        match got {
            Ok(r) => format!("{r:?}"),
            Err(_) => "panicked".to_string(),
        }
    };
    let mut wrong = Vec::new();
    for c in &refused {
        let got = run(c);
        println!("{} ({:?}, {} samples, {} mips, {} layers, {:?}): {got}", c.name, c.format, c.samples, c.mips, c.layers, c.dimension);
        if !got.starts_with("Err(") {
            wrong.push(format!("{}: {got}", c.name));
        }
    }
    for c in &accepted {
        let got = run(c);
        println!("{} ({:?}): {got} (want Ok)", c.name, c.format);
        if got != "Ok(())" {
            wrong.push(format!("{}: {got}, want Ok", c.name));
        }
    }
    println!("{} of {} refusals and accepts wrong (bound 0)", wrong.len(), refused.len() + accepted.len());
    assert!(wrong.is_empty(), "blit_to answered wrongly: {wrong:?}");
}
