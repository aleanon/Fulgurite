//! **The GPU-time arms of M92/T92.82** — R-g-gpu-4, R-g-gpu-9,
//! R-g-gpu-10 and R-g-gpu-13 (`docs/plan-goal-fixes-d06e7bec.md`).
//!
//! Each arm but `precision` is a frame's wall time **with the device waited for**
//! ([`Gpu::wait`]; without it every row times the queue submission, as the
//! first table of the glass example did), headless. Two sides are interleaved run
//! by run, eight runs a side, each run the median of `FRAMES` frames: the
//! plan's §1 rule 1. A cost whose candidate side lies inside the other
//! side's spread closes its finding as `measured`; one outside it is a
//! cost worth a fix. The figures are a reference-GPU measurement: on a CPU
//! rasteriser (lavapipe) they are printed and not recorded (§1, K83a's
//! ruling). `docs/results-gpu.md` ("The GPU-time arms on the reference GPU") owns them.
//!
//! ```text
//! cargo run --release -p fulgurite-wgpu --example gpu_costs [reset|adapt|blit|instance|hints|precision|runs|glass|images]...
//! ```
//!
//! - `reset` (R-g-gpu-4): the `tests/atlas_churn.rs` scene, 60 moving
//!   frames on a fresh renderer per run. The frames on which the path
//!   atlas reset against the ones on which it did not.
//! - `adapt` (R-g-gpu-9): the glass example's LIQUID panel with
//!   `adapt` 190 (the preset's) against 0, full screen at 1080p and a
//!   400×200 panel at 720p.
//! - `blit` (R-g-gpu-10): a 1080p frame drawn under a one-line damage,
//!   then the same with [`Gpu::blit_to`] after it, which is what
//!   [`Gpu::present`] adds to every presented frame. `GPU_COSTS_BLITS=n`
//!   puts n of them on that side, the arm's injection. The second
//!   submission alone (an empty one after the draw) is the ceiling of
//!   merging; the last row is the merge itself, the draw and the blit as
//!   two submissions ([`Gpu::flush`] between them, the parent's frame)
//!   against one.
//! - `instance` (R-g-gpu-13): a full 1080p page of text, its `draw` alone
//!   (instance building and upload, returned at the submit) and with the
//!   wait; then the upload the 96 B instance costs against a 64 B one,
//!   the same count of bytes written to a buffer on the same device and
//!   waited for, which is the most a smaller instance saves; and the same
//!   count of instances as plain rects, which splits the CPU half between
//!   placing glyphs and walking and uploading instances; the placed-run
//!   cache off against on (`Gpu::set_run_cache`, R-g-gpu-13's fix); and
//!   the painter's `place` alone for the page's runs.
//! - `hints` (R-g-gpu-5, T92.81's measurement): the same frames on a
//!   device opened with `GpuMemory::Performance` and with
//!   `GpuMemory::MemoryUsage`, since a default changes only if it saves
//!   memory with the frame unmoved.
//! - `precision` (R-i-gpu-1, -2; M95/T95.21's kill rule K95.21b): a 1080p
//!   frame of every fragment kind, its **GPU time from timestamps** written
//!   before and after the frame's submission, not the wall clock. One build
//!   is one side (the shader is compiled in), so `GPU_COSTS_RUNS=1` lets a
//!   script interleave builds a run at a time
//!   (`docs/results-costs-m95d.md`, T95.21).
//! - `runs` (R-j-gpu-2, M96/T96.11's arm): the placed-run cache's bytes
//!   ([`fulgurite_wgpu::AtlasStats::run_bytes`]). First a 2,000-character
//!   run whose text changes every frame, 4,100 frames at 800×600, its peak
//!   beside the 1080p page's; then a 1080p page of 180 *distinct* runs, the
//!   steady working set the budget is taken from (Q3); then that page
//!   unchanged, its draw to the submit on the **thread's CPU clock**, not
//!   the wall clock. `GPU_COSTS_RUNS=1` prints one run, so a script
//!   interleaves builds a run at a time (`docs/results-gpu.md`, "The
//!   placed-run cache's bytes").
//! - `glass` (R-m-gpu-3, M98/T98.27's arm): a 1080p frame of one
//!   `Material::FROSTED` panel, 800 × 500, its blur at the display scale 1,
//!   2 and 3 and at σ 40, drawn whole every frame; its draw to the submit on
//!   the **thread's CPU clock**, which is where `collect`'s window search
//!   runs. `GPU_COSTS_RUNS=1` prints one run a row, so a script interleaves
//!   builds (`docs/results-costs-m98c.md`, T98.27).
//! - `images` (R-o-gpu-4, R-o-gpu-5; M100/T100.25's and T100.26's arm,
//!   built before either fix): one near-square image of 600², 1100² and
//!   2100² on a 1920 × 1080 renderer, drawn whole for `FRAMES` frames,
//!   then in five rounds of 121 partial draws over a corner away from it
//!   and one partial draw that reaches it (R9's image-quiet probe). Each
//!   row prints its uploads (an exact count) and upload bytes over the
//!   row, the image atlas's shrinks and its edge, and the frame's wall
//!   time with the device waited for (median of the row's frames).
//!   `GPU_COSTS_RUNS=1` prints one run a row, so a script interleaves
//!   builds (`docs/results-costs-m100.md`, K100.25 and K100.26).

use fulgurite::display::{
    Color, DisplayList, ImageId, Material, PathEl, PathPaint, Renderer, Scene, AFFINE_IDENTITY,
};
use fulgurite::Point;
use fulgurite_shell::text::FontStack;
use fulgurite_wgpu::{Gpu, GpuContext};
use std::time::Instant;

const RUNS: usize = 8;
const FRAMES: usize = 21;

fn median(v: &mut [f64]) -> f64 {
    v.sort_by(f64::total_cmp);
    let n = v.len();
    if n % 2 == 1 {
        v[n / 2]
    } else {
        (v[n / 2 - 1] + v[n / 2]) / 2.0
    }
}

/// The milliseconds `f` takes.
fn ms(f: impl FnOnce()) -> f64 {
    let t = Instant::now();
    f();
    t.elapsed().as_secs_f64() * 1e3
}

/// Two sides' eight run medians: the medians, the spreads, and whether
/// `b` lies outside `a`'s spread (rule 1's test, slower side named).
fn judge(name: &str, a_name: &str, a: &mut [f64], b_name: &str, b: &mut [f64]) {
    let (ma, mb) = (median(&mut a.to_vec()), median(&mut b.to_vec()));
    a.sort_by(f64::total_cmp);
    b.sort_by(f64::total_cmp);
    let (a0, a1, b0, b1) = (a[0], a[a.len() - 1], b[0], b[b.len() - 1]);
    let verdict = if b0 > a1 {
        format!("{b_name} slower: its minimum {b0:.3} over {a_name}'s maximum {a1:.3} -- OUTSIDE the spread")
    } else if b1 < a0 {
        format!("{b_name} faster: its maximum {b1:.3} under {a_name}'s minimum {a0:.3} -- OUTSIDE the spread")
    } else {
        "the spreads overlap -- INSIDE the spread".to_string()
    };
    println!(
        "{name}: {a_name} {ma:.3} ms ({a0:.3}..{a1:.3}), {b_name} {mb:.3} ms ({b0:.3}..{b1:.3}), \
         difference {:+.3} ms ({:+.1}%); {verdict}",
        mb - ma,
        (mb - ma) / ma * 100.0
    );
}

fn font() -> FontStack {
    let face: &'static [u8] = include_bytes!("../../fulgurite-shell/tests/fonts/DejaVuSans.ttf");
    FontStack::from_static(face, None).expect("the pinned face parses")
}

// ---- reset (R-g-gpu-4) -----------------------------------------------------

const IMAGE: ImageId = ImageId(7);
struct Store(Vec<u8>);
impl fulgurite::ImageSource for Store {
    fn image(&self, id: ImageId, _frame: u32) -> Option<(u32, u32, &[u8])> {
        (id == IMAGE).then_some((64, 64, &self.0[..]))
    }
}

/// `tests/atlas_churn.rs`'s frame `t`.
fn churn(t: u32) -> DisplayList {
    let mut l = DisplayList::new();
    l.text(
        [10.0, 10.0, 330.0, 40.0],
        "Throughput, last minute: 12,345 req/s",
        18.0,
        Color(0, 0, 0, 255),
    );
    l.image([10.0, 50.0, 74.0, 114.0], IMAGE, Color(255, 255, 255, 255), 0);
    let p = |x: f32, y: f32| Point { x, y };
    let (x0, y0) = (300.0f32, 150.0f32);
    let mut els = vec![PathEl::Move(p(x0, y0 + 200.0))];
    for i in 0..=30 {
        let x = x0 + i as f32 * 10.0;
        let y = y0 + 100.0 + 80.0 * ((i as f32 * 0.4) + t as f32 * 0.21).sin();
        els.push(PathEl::Line(p(x, y)));
    }
    els.push(PathEl::Line(p(x0 + 300.0, y0 + 200.0)));
    els.push(PathEl::Close);
    l.path(
        &els,
        AFFINE_IDENTITY,
        PathPaint { fill: Color(60, 140, 220, 255), stroke: Color(20, 30, 60, 255), width: 2.0 },
    );
    l
}

fn reset() {
    let (w, h) = (640u32, 400u32);
    let font = font();
    let (mut moving, mut resets, mut idle) = (Vec::new(), Vec::new(), Vec::new());
    let mut adapter = String::new();
    for _ in 0..RUNS {
        let Some(mut g) = Gpu::headless(w, h) else { return println!("reset: no adapter") };
        adapter = g.adapter().to_string();
        g.set_font(Some(&font));
        g.set_images(Box::new(Store(vec![200; 64 * 64 * 4])));
        g.render_scene(Scene::whole(&churn(0), w, h));
        g.wait();
        for t in 1..=60 {
            let l = churn(t);
            let before = g.atlas_stats().path_resets;
            let took = ms(|| {
                g.render_scene(Scene::whole(&l, w, h));
                g.wait();
            });
            if g.atlas_stats().path_resets > before {
                resets.push(took);
            } else {
                moving.push(took);
            }
        }
        let still = churn(60);
        for _ in 0..10 {
            idle.push(ms(|| {
                g.render_scene(Scene::whole(&still, w, h));
                g.wait();
            }));
        }
    }
    let n = resets.len();
    let worst = resets.iter().copied().fold(0.0, f64::max);
    println!("reset: {adapter}, {w}x{h}, {RUNS} fresh renderers x 60 moving frames");
    println!(
        "reset: a moving frame {:.3} ms median of {} (max {:.3}); a path-atlas reset frame {:.3} ms median of {n} (max {worst:.3}); \
         an unchanged frame {:.3} ms median of {}",
        median(&mut moving.clone()),
        moving.len(),
        moving.iter().copied().fold(0.0, f64::max),
        median(&mut resets.clone()),
        median(&mut idle.clone()),
        idle.len()
    );
}

// ---- adapt (R-g-gpu-9) -----------------------------------------------------

fn glass(w: u32, h: u32, panel: [f32; 4], adapt: u8) -> DisplayList {
    let mut l = DisplayList::new();
    l.rect([0.0, 0.0, w as f32, h as f32], Color(0x20, 0x40, 0x90, 0xff));
    l.rect([0.0, h as f32 / 2.0, w as f32, h as f32], Color(0xf0, 0xc0, 0x30, 0xff));
    l.glass(panel, 28.0, Material { adapt, ..Material::LIQUID });
    l
}

fn adapt() {
    for (w, h, panel) in
        [(1920u32, 1080u32, [0.0f32, 0.0, 1920.0, 1080.0]), (1280, 720, [40.0, 40.0, 440.0, 240.0])]
    {
        let Some(mut g) = Gpu::headless(w, h) else { return println!("adapt: no adapter") };
        let (on, off) = (glass(w, h, panel, 190), glass(w, h, panel, 0));
        for l in [&on, &off] {
            g.render_scene(Scene::whole(l, w, h));
            g.wait();
        }
        let frame = |g: &mut Gpu, l: &DisplayList| {
            let mut v: Vec<f64> = (0..FRAMES)
                .map(|_| {
                    ms(|| {
                        g.render_scene(Scene::whole(l, w, h));
                        g.wait();
                    })
                })
                .collect();
            median(&mut v)
        };
        let (mut a, mut b) = (Vec::new(), Vec::new());
        for _ in 0..RUNS {
            a.push(frame(&mut g, &off));
            b.push(frame(&mut g, &on));
        }
        let name = format!(
            "adapt {}x{} @{w}x{h} on {}",
            panel[2] - panel[0],
            panel[3] - panel[1],
            g.adapter()
        );
        judge(&name, "adapt 0", &mut a, "adapt 190", &mut b);
    }
}

// ---- blit (R-g-gpu-10) -----------------------------------------------------

/// A device of the caller's, so the arm can make the texture a blit lands
/// in (`tests/own_device.rs`'s shape).
fn own() -> Option<(wgpu::Instance, wgpu::Adapter, wgpu::Device, wgpu::Queue)> {
    let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle());
    let adapter =
        pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions::default()))
            .ok()?;
    let (device, queue) = pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor {
        label: Some("gpu_costs"),
        required_limits: adapter.limits(),
        ..Default::default()
    }))
    .ok()?;
    Some((instance, adapter, device, queue))
}

/// A settings page: a column of labelled rows, at 1080p.
fn page(w: u32, h: u32) -> DisplayList {
    let mut l = DisplayList::new();
    l.rect([0.0, 0.0, w as f32, h as f32], Color(245, 245, 247, 255));
    for r in 0..40 {
        let y = 10.0 + r as f32 * 26.0;
        l.rounded_rect([20.0, y, 900.0, y + 22.0], Color(255, 255, 255, 255), 4.0);
        l.text(
            [28.0, y + 2.0, 600.0, y + 20.0],
            "A setting with a label of ordinary length",
            14.0,
            Color(20, 20, 24, 255),
        );
    }
    l
}

fn blit() {
    let (w, h) = (1920u32, 1080u32);
    let Some((instance, adapter, device, queue)) = own() else {
        return println!("blit: no adapter");
    };
    let Some(ctx) = GpuContext::from_device(&instance, &adapter, &device, &queue) else {
        return println!("blit: the context refused the device");
    };
    let Some(mut g) = Gpu::on_context(&ctx, w, h) else { return println!("blit: no renderer") };
    let font = font();
    g.set_font(Some(&font));
    let format = wgpu::TextureFormat::Bgra8Unorm;
    let tex = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("a surface's stand-in"),
        size: wgpu::Extent3d { width: w, height: h, depth_or_array_layers: 1 },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
        view_formats: &[],
    });
    let list = page(w, h);
    g.render_scene(Scene::whole(&list, w, h));
    g.blit_to(&tex).expect("blit");
    g.wait();
    // The arm's own injection: `GPU_COSTS_BLITS=n` puts n blits, each in
    // its own submission, on the second side, to show the arm resolves a
    // cost of that size.
    let blits: usize =
        std::env::var("GPU_COSTS_BLITS").ok().and_then(|v| v.parse().ok()).unwrap_or(1);
    // One row's label, as a caret blink or a toggled value damages.
    let damage = [28.0f32, 10.0, 600.0, 32.0];
    let frame = |g: &mut Gpu, with_blit: bool| {
        let mut v: Vec<f64> = (0..FRAMES)
            .map(|_| {
                ms(|| {
                    g.draw(&list, Some(damage), None);
                    if with_blit {
                        for _ in 0..blits {
                            g.blit_to(&tex).expect("blit");
                        }
                    }
                    g.wait();
                })
            })
            .collect();
        median(&mut v)
    };
    let (mut a, mut b) = (Vec::new(), Vec::new());
    for _ in 0..RUNS {
        a.push(frame(&mut g, false));
        b.push(frame(&mut g, true));
    }
    judge(
        &format!(
            "blit {w}x{h}, a {}x{} damage, on {}",
            damage[2] - damage[0],
            damage[3] - damage[1],
            g.adapter()
        ),
        "draw",
        &mut a,
        &format!("draw + {blits} blit_to (the first in the draw's submission, any more each its own)"),
        &mut b,
    );
    // **The fix's own arm** (R-g-gpu-10): the frame and its blit as two
    // submissions, as every presented frame was (`Gpu::flush` between
    // them), against one (the draw left pending, the blit recorded into
    // it), interleaved.
    let consumed = |g: &mut Gpu, split: bool| {
        let mut v: Vec<f64> = (0..FRAMES)
            .map(|_| {
                ms(|| {
                    g.draw(&list, Some(damage), None);
                    if split {
                        g.flush();
                    }
                    g.blit_to(&tex).expect("blit");
                    g.wait();
                })
            })
            .collect();
        median(&mut v)
    };
    let (mut split, mut merged) = (Vec::new(), Vec::new());
    for _ in 0..RUNS {
        split.push(consumed(&mut g, true));
        merged.push(consumed(&mut g, false));
    }
    judge(
        "blit: the merge",
        "draw + blit_to, two submissions",
        &mut split,
        "one submission",
        &mut merged,
    );
    // **What merging the two submissions saves** is the second one, not
    // the blit, which a merged command buffer still encodes: an empty
    // encoder's submission after the draw, on the same queue.
    let submit_empty = |g: &mut Gpu| {
        let mut v: Vec<f64> = (0..FRAMES)
            .map(|_| {
                ms(|| {
                    g.draw(&list, Some(damage), None);
                    let enc = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
                        label: Some("empty"),
                    });
                    queue.submit([enc.finish()]);
                    g.wait();
                })
            })
            .collect();
        median(&mut v)
    };
    let (mut a, mut c) = (Vec::new(), Vec::new());
    for _ in 0..RUNS {
        a.push(frame(&mut g, false));
        c.push(submit_empty(&mut g));
    }
    judge(
        "blit: the second submission alone",
        "draw",
        &mut a,
        "draw + an empty encoder's submission",
        &mut c,
    );
}

// ---- instance (R-g-gpu-13) -------------------------------------------------

fn text_page(w: u32, h: u32) -> (DisplayList, usize) {
    let line =
        "The quick brown fox jumps over the lazy dog, then reads a long paragraph of body text.";
    let mut l = DisplayList::new();
    l.rect([0.0, 0.0, w as f32, h as f32], Color(255, 255, 255, 255));
    let mut glyphs = 1;
    for r in 0..60 {
        let y = 4.0 + r as f32 * 17.5;
        for c in 0..3 {
            let x = 8.0 + c as f32 * 636.0;
            l.text([x, y, x + 630.0, y + 17.0], line, 12.0, Color(20, 20, 24, 255));
            glyphs += line.chars().filter(|c| !c.is_whitespace()).count();
        }
    }
    (l, glyphs)
}

fn instance() {
    let (w, h) = (1920u32, 1080u32);
    let Some((instance, adapter, device, queue)) = own() else {
        return println!("instance: no adapter");
    };
    let Some(ctx) = GpuContext::from_device(&instance, &adapter, &device, &queue) else {
        return println!("instance: the context refused the device");
    };
    let Some(mut g) = Gpu::on_context(&ctx, w, h) else { return println!("instance: no renderer") };
    let font = font();
    g.set_font(Some(&font));
    let (list, quads) = text_page(w, h);
    g.render_scene(Scene::whole(&list, w, h));
    g.wait();
    let (mut cpu, mut whole) = (Vec::new(), Vec::new());
    for _ in 0..RUNS {
        let mut c = Vec::new();
        let mut t = Vec::new();
        for _ in 0..FRAMES {
            let mut submitted = 0.0;
            t.push(ms(|| {
                submitted = ms(|| g.render_scene(Scene::whole(&list, w, h)));
                g.wait();
            }));
            c.push(submitted);
        }
        cpu.push(median(&mut c));
        whole.push(median(&mut t));
    }
    println!(
        "instance: {} -- a full {w}x{h} page of about {quads} instances: draw to the submit {:.3} ms ({:.3}..{:.3}), \
         with the wait {:.3} ms ({:.3}..{:.3})",
        g.adapter(),
        median(&mut cpu.clone()),
        cpu.iter().copied().fold(f64::MAX, f64::min),
        cpu.iter().copied().fold(0.0, f64::max),
        median(&mut whole.clone()),
        whole.iter().copied().fold(f64::MAX, f64::min),
        whole.iter().copied().fold(0.0, f64::max),
    );
    // The upload alone: the same bytes, written and waited for.
    let buf = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("an instance buffer's stand-in"),
        size: (quads * 96) as u64,
        usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    });
    let bytes96 = vec![7u8; quads * 96];
    let bytes64 = vec![7u8; quads * 64];
    let upload = |b: &[u8]| {
        let mut v: Vec<f64> = (0..FRAMES)
            .map(|_| {
                ms(|| {
                    queue.write_buffer(&buf, 0, b);
                    queue.submit([]);
                    let _ = device.poll(wgpu::PollType::wait_indefinitely());
                })
            })
            .collect();
        median(&mut v)
    };
    let (mut a, mut b) = (Vec::new(), Vec::new());
    for _ in 0..RUNS {
        a.push(upload(&bytes64));
        b.push(upload(&bytes96));
    }
    judge(
        &format!("instance upload, {quads} instances ({} B against {} B)", quads * 96, quads * 64),
        "64 B",
        &mut a,
        "96 B",
        &mut b,
    );
    // **The finding's arm is the frame, not the upload**: the most a 64 B
    // instance saves is the upload's difference, read against the frame's
    // own spread (rule 1).
    let saving = median(&mut b.clone()) - median(&mut a.clone());
    let lo = whole.iter().copied().fold(f64::MAX, f64::min);
    let hi = whole.iter().copied().fold(0.0, f64::max);
    let mid = median(&mut whole.clone());
    println!(
        "instance: the most a 64 B instance saves, {saving:.3} ms, is {:.1}% of the frame's {mid:.3} ms; \
         the frame's run medians span {lo:.3}..{hi:.3} ({:.3} ms) -- {}",
        saving / mid * 100.0,
        hi - lo,
        if saving < hi - lo { "INSIDE the frame's spread" } else { "OUTSIDE the frame's spread" }
    );
    // **Where the CPU half goes**, for the finding's "profile first": the
    // same count of instances as plain rects, which walks and uploads
    // them but places no glyph.
    let mut rects = DisplayList::new();
    rects.rect([0.0, 0.0, w as f32, h as f32], Color(255, 255, 255, 255));
    for i in 1..quads {
        let (x, y) = ((i % 240) as f32 * 8.0, (i / 240) as f32 * 17.5);
        rects.rect([x, y, x + 6.0, y + 12.0], Color(20, 20, 24, 255));
    }
    g.render_scene(Scene::whole(&rects, w, h));
    g.wait();
    let submit = |g: &mut Gpu, l: &DisplayList| {
        let mut v: Vec<f64> = (0..FRAMES)
            .map(|_| {
                let t = ms(|| g.render_scene(Scene::whole(l, w, h)));
                g.wait();
                t
            })
            .collect();
        median(&mut v)
    };
    let (mut a, mut b) = (Vec::new(), Vec::new());
    for _ in 0..RUNS {
        a.push(submit(&mut g, &rects));
        b.push(submit(&mut g, &list));
    }
    judge(
        &format!("instance: draw to the submit, {quads} instances"),
        "as rects (no glyph placed)",
        &mut a,
        "as text",
        &mut b,
    );
    // **The placed-run cache** (R-g-gpu-13, built 2026-11-28): the same
    // page, draw to the submit, with every run asked of the painter (the
    // cache off, the parent's frame) against the runs kept. The rule-2
    // kill: outside the spread, or the cache is reverted.
    let cached = |g: &mut Gpu, on: bool| {
        g.set_run_cache(on);
        // One frame to fill it, not timed.
        g.render_scene(Scene::whole(&list, w, h));
        g.wait();
        let mut v: Vec<f64> = (0..FRAMES)
            .map(|_| {
                let t = ms(|| g.render_scene(Scene::whole(&list, w, h)));
                g.wait();
                t
            })
            .collect();
        median(&mut v)
    };
    let (mut a, mut b) = (Vec::new(), Vec::new());
    for _ in 0..RUNS {
        a.push(cached(&mut g, false));
        b.push(cached(&mut g, true));
    }
    judge(
        &format!("instance: the placed-run cache, a page of {quads} instances, draw to the submit"),
        "every run placed",
        &mut a,
        "runs kept",
        &mut b,
    );
    // **The placer alone** (R-g-gpu-13's design note): the page's runs
    // asked of the painter `Gpu::set_font` makes, as the GPU path asks
    // them, without the per-glyph atlas walk. What a placed-run cache
    // could save at most is this; the rest of "as text" is the walk.
    use fulgurite_shell::fonts::Fonts;
    let mut painter = font.painter();
    let runs: Vec<(&str, f32, f32)> = list
        .cmds
        .iter()
        .filter_map(|c| match c {
            fulgurite::display::Cmd::Text { rect, text, size, .. } => {
                Some((list.str_of(*text), *size, rect[2] - rect[0]))
            }
            _ => None,
        })
        .collect();
    let place = |p: &mut Box<dyn fulgurite::text::TextPaint + Send + Sync>| {
        let mut v: Vec<f64> = (0..FRAMES)
            .map(|_| {
                ms(|| {
                    for &(t, size, w) in &runs {
                        std::hint::black_box(p.place(t, size, 400.0, 0, Default::default(), w).0.len());
                    }
                })
            })
            .collect();
        median(&mut v)
    };
    let mut c: Vec<f64> = (0..RUNS).map(|_| place(&mut painter)).collect();
    let mut cs = c.clone();
    cs.sort_by(f64::total_cmp);
    println!(
        "instance: placing alone, {} runs through the painter: {:.3} ms ({:.3}..{:.3})",
        runs.len(),
        median(&mut c),
        cs[0],
        cs[cs.len() - 1]
    );
}

// ---- runs (R-j-gpu-2, M96/T96.11) -------------------------------------------

#[path = "../../fulgurite-shell/tests/support/patience.rs"]
mod patience;

/// A 1080p page of 180 runs, each distinct (its row and column in it).
fn distinct_page(w: u32, h: u32) -> DisplayList {
    let line = "The quick brown fox jumps over the lazy dog, then reads a long paragraph";
    let mut l = DisplayList::new();
    l.rect([0.0, 0.0, w as f32, h as f32], Color(255, 255, 255, 255));
    for r in 0..60 {
        let y = 4.0 + r as f32 * 17.5;
        for c in 0..3 {
            let x = 8.0 + c as f32 * 636.0;
            l.text([x, y, x + 630.0, y + 17.0], &format!("{line} {r}.{c}"), 12.0, Color(20, 20, 24, 255));
        }
    }
    l
}

fn runs() {
    let one = std::env::var("GPU_COSTS_RUNS").is_ok_and(|v| v == "1");
    let font = font();
    // The changing run: one 2,000-character run, its suffix the frame.
    if !one {
        let (w, h) = (800u32, 600u32);
        let Some(mut g) = Gpu::headless(w, h) else { return println!("runs: no adapter") };
        g.set_font(Some(&font));
        let body: String = "abcdefghij klmnopqrst ".chars().cycle().take(1990).collect();
        let mut peak = 0u64;
        let mut at = Vec::new();
        for f in 0..4100u32 {
            let mut l = DisplayList::new();
            l.rect([0.0, 0.0, w as f32, h as f32], Color(255, 255, 255, 255));
            l.text([4.0, 4.0, w as f32 - 4.0, h as f32 - 4.0], &format!("{body}{f:>10}"), 12.0, Color(0, 0, 0, 255));
            g.render_scene(Scene::whole(&l, w, h));
            let s = g.atlas_stats();
            peak = peak.max(s.run_bytes);
            if f % 1000 == 999 {
                at.push(format!("{}: {} B", f + 1, s.run_bytes));
                g.wait();
            }
        }
        g.wait();
        println!(
            "runs: {} -- a 2,000-character run changed each frame, 4,100 frames: peak {peak} B ({:.1} MB), {}; runs placed {}",
            g.adapter(),
            peak as f64 / 1e6,
            at.join(", "),
            g.atlas_stats().runs_placed
        );
    }
    // The steady page: its working set, then its draw on the CPU clock.
    let (w, h) = (1920u32, 1080u32);
    let Some(mut g) = Gpu::headless(w, h) else { return println!("runs: no adapter") };
    g.set_font(Some(&font));
    let list = distinct_page(w, h);
    g.render_scene(Scene::whole(&list, w, h));
    g.wait();
    let placed = g.atlas_stats().runs_placed;
    if !one {
        println!(
            "runs: a 1080p page of 180 distinct runs keeps {} B ({:.3} MB), {placed} runs placed",
            g.atlas_stats().run_bytes,
            g.atlas_stats().run_bytes as f64 / 1e6
        );
    }
    let mut med = Vec::new();
    for _ in 0..if one { 1 } else { RUNS } {
        let mut v: Vec<f64> = (0..FRAMES)
            .map(|_| {
                let t0 = patience::cpu();
                g.render_scene(Scene::whole(&list, w, h));
                let t = (patience::cpu() - t0).as_secs_f64() * 1e3;
                g.wait();
                t
            })
            .collect();
        med.push(median(&mut v));
    }
    let again = g.atlas_stats().runs_placed - placed;
    let mut sorted = med.clone();
    sorted.sort_by(f64::total_cmp);
    println!(
        "runs: the steady page unchanged, draw to the submit on the thread's CPU clock: {:.4} ms ({:.4}..{:.4}) over {} run(s); {again} runs placed again (bound 0); load {}",
        median(&mut med),
        sorted[0],
        sorted[sorted.len() - 1],
        sorted.len(),
        patience::load()
    );
    assert_eq!(again, 0, "an unchanged page placed {again} runs again");
}

// ---- glass (R-m-gpu-3, M98/T98.27) -----------------------------------------

fn glass_search() {
    let one = std::env::var("GPU_COSTS_RUNS").is_ok_and(|v| v == "1");
    let (w, h) = (1920u32, 1080u32);
    let frosted = Material::FROSTED.blur;
    for (label, blur) in [("FROSTED x1", frosted), ("FROSTED x2", frosted * 2.0), ("FROSTED x3", frosted * 3.0), ("sigma 40", 40.0)] {
        let Some(mut g) = Gpu::headless(w, h) else { return println!("glass: no adapter") };
        let mut l = DisplayList::new();
        l.rect([0.0, 0.0, w as f32, h as f32], Color(0x20, 0x40, 0x90, 0xff));
        l.rect([0.0, h as f32 / 2.0, w as f32, h as f32], Color(0xf0, 0xc0, 0x30, 0xff));
        l.glass([560.0, 290.0, 1360.0, 790.0], 28.0, Material { blur, ..Material::FROSTED });
        g.render_scene(Scene::whole(&l, w, h));
        g.wait();
        let mut med = Vec::new();
        for _ in 0..if one { 1 } else { RUNS } {
            let mut v: Vec<f64> = (0..FRAMES)
                .map(|_| {
                    let t0 = patience::cpu();
                    g.render_scene(Scene::whole(&l, w, h));
                    let t = (patience::cpu() - t0).as_secs_f64() * 1e6;
                    g.wait();
                    t
                })
                .collect();
            med.push(median(&mut v));
        }
        let mut sorted = med.clone();
        sorted.sort_by(f64::total_cmp);
        println!(
            "glass {label}: blur {blur}, draw to the submit on the thread's CPU clock {:.2} us ({:.2}..{:.2}) over {} run(s); load {}",
            median(&mut med),
            sorted[0],
            sorted[sorted.len() - 1],
            sorted.len(),
            patience::load()
        );
    }
}

// ---- images (R-o-gpu-4, R-o-gpu-5; M100/T100.25, T100.26) -------------------

/// One image of `w` x `h`, whatever id is asked.
struct Photo(u32, u32, Vec<u8>);
impl fulgurite::ImageSource for Photo {
    fn image(&self, _: ImageId, _: u32) -> Option<(u32, u32, &[u8])> {
        Some((self.0, self.1, &self.2))
    }
}

/// K100.25's and K100.26's arm: whole draws, then partial draws that
/// mostly miss the image.
fn images() {
    let one = std::env::var("GPU_COSTS_RUNS").is_ok_and(|v| v == "1");
    let (w, h) = (1920u32, 1080u32);
    let shapes: Vec<(u32, u32)> = match std::env::var("GPU_COSTS_IMAGES") {
        Ok(v) if v == "strips" => vec![(1100, 60), (300, 2100)],
        _ => vec![(600, 600), (1100, 1100), (2100, 2100)],
    };
    for (iw, ih) in shapes {
        let mut whole_t = Vec::new();
        let mut part_t = Vec::new();
        let (mut whole_up, mut part_up) = ((0, 0), (0, 0));
        let mut last = fulgurite_wgpu::AtlasStats::default();
        for _ in 0..if one { 1 } else { RUNS } {
            let Some(mut g) = Gpu::headless(w, h) else { return println!("images: no adapter") };
            g.set_images(Box::new(Photo(iw, ih, vec![90u8; (iw * ih * 4) as usize])));
            let mut l = DisplayList::new();
            l.image([0.0, 0.0, 1000.0, 1000.0 * ih as f32 / iw as f32], ImageId(1), Color(255, 255, 255, 255), 0);
            l.rect([1800.0, 1000.0, 1810.0, 1020.0], Color(0, 0, 0, 255));
            let page = Some(Color(255, 255, 255, 255));
            let all = [0.0, 0.0, w as f32, h as f32];
            g.draw_regions(&l, &[all], page);
            g.wait();
            let s0 = g.atlas_stats();
            let mut v: Vec<f64> = (0..FRAMES).map(|_| ms(|| {
                g.draw_regions(&l, &[all], page);
                g.wait();
            })).collect();
            whole_t.push(median(&mut v));
            let s1 = g.atlas_stats();
            whole_up = (s1.image_uploads - s0.image_uploads, s1.image_upload_bytes - s0.image_upload_bytes);
            let caret = [1795.0, 995.0, 1815.0, 1025.0];
            let mut v = Vec::new();
            for _ in 0..5 {
                for _ in 0..121 {
                    v.push(ms(|| {
                        g.draw_regions(&l, &[caret], page);
                        g.wait();
                    }));
                }
                v.push(ms(|| {
                    g.draw_regions(&l, &[[0.0, 0.0, 20.0, 20.0]], page);
                    g.wait();
                }));
            }
            part_t.push(median(&mut v));
            last = g.atlas_stats();
            part_up = (last.image_uploads - s1.image_uploads, last.image_upload_bytes - s1.image_upload_bytes);
        }
        let row = |name: &str, t: &mut Vec<f64>, up: (u64, u64)| {
            let mut sorted = t.clone();
            sorted.sort_by(f64::total_cmp);
            println!(
                "images {iw}x{ih} {name}: {} uploads, {} bytes; frame with the wait {:.4} ms ({:.4}..{:.4}) over {} run(s)",
                up.0,
                up.1,
                median(t),
                sorted[0],
                sorted[sorted.len() - 1],
                sorted.len()
            );
        };
        row("whole", &mut whole_t, whole_up);
        row("partial", &mut part_t, part_up);
        println!("images {iw}x{ih}: image atlas {}², {} shrinks, {} growths", last.image_size, last.image_shrinks, last.growths);
    }
}

// ---- hints (R-g-gpu-5's measurement, M92/T92.81) ---------------------------

/// `GpuOptions::memory` changes a default only if it saves memory with
/// the frame unmoved: the same frames on a device opened with each hint,
/// interleaved.
fn hints() {
    use fulgurite_shell::program::{GpuMemory, GpuOptions};
    let (w, h) = (1920u32, 1080u32);
    let open = |memory| Gpu::headless_with(w, h, &GpuOptions { memory, ..GpuOptions::DEFAULT });
    let (Some(mut perf), Some(mut small)) =
        (open(GpuMemory::Performance), open(GpuMemory::MemoryUsage))
    else {
        return println!("hints: no adapter");
    };
    let font = font();
    perf.set_font(Some(&font));
    small.set_font(Some(&font));
    let (text, _) = text_page(w, h);
    let glass = glass(w, h, [0.0, 0.0, w as f32, h as f32], 190);
    for (name, l) in [("a page of text", &text), ("full-screen LIQUID glass", &glass)] {
        for g in [&mut perf, &mut small] {
            g.render_scene(Scene::whole(l, w, h));
            g.wait();
        }
        let frame = |g: &mut Gpu| {
            let mut v: Vec<f64> = (0..FRAMES)
                .map(|_| {
                    ms(|| {
                        g.render_scene(Scene::whole(l, w, h));
                        g.wait();
                    })
                })
                .collect();
            median(&mut v)
        };
        let (mut a, mut b) = (Vec::new(), Vec::new());
        for _ in 0..RUNS {
            a.push(frame(&mut perf));
            b.push(frame(&mut small));
        }
        judge(
            &format!("hints {w}x{h}, {name}, on {}", perf.adapter()),
            "Performance",
            &mut a,
            "MemoryUsage",
            &mut b,
        );
    }
}

// ---- precision (R-i-gpu-1, -2; M95/T95.21) ---------------------------------

/// T95.21's frame: every fragment kind the shapes pipeline has, at 1080p,
/// so a change to the fragment stage's position or to the image arm shows
/// in the GPU time of the frame that runs it. 12 x 8 cells, each a rounded
/// rect, a shadow, a border, a gradient, a line, an image at a fractional
/// origin (the findings' case) and a text run; one LIQUID panel over the
/// middle.
fn precision_frame(w: u32, h: u32) -> DisplayList {
    use fulgurite::display::{GradShape, Stops};
    let mut l = DisplayList::new();
    l.rect([0.0, 0.0, w as f32, h as f32], Color(236, 238, 242, 255));
    for r in 0..8 {
        for c in 0..12 {
            let (x, y) = (8.0 + c as f32 * 159.5, 8.0 + r as f32 * 133.5);
            l.shadow([x + 4.0, y + 4.0, x + 150.0, y + 124.0], 8.0, 10.0, None, fulgurite::display::SHADOW_COLOR);
            l.rounded_rect([x + 4.0, y + 4.0, x + 150.0, y + 124.0], Color(255, 255, 255, 255), 8.0);
            l.stroked_rect([x + 6.0, y + 6.0, x + 148.0, y + 122.0], Color(60, 90, 200, 255), 6.0, 1.5);
            l.gradient(
                [x + 10.0, y + 10.0, x + 70.0, y + 40.0],
                Stops::two(Color(255, 200, 0, 255), Color(200, 0, 120, 255)),
                GradShape::Linear { angle: 0.0 },
                4.0,
            );
            l.line(Point { x: x + 10.0, y: y + 118.0 }, Point { x: x + 140.0, y: y + 96.0 }, 2.0, Color(20, 160, 90, 255));
            l.image([x + 76.5005, y + 10.25, x + 140.5005, y + 58.25], IMAGE, Color(255, 255, 255, 255), 0);
            l.text([x + 10.0, y + 64.0, x + 146.0, y + 82.0], "Fractional 10.5005", 12.0, Color(20, 20, 24, 255));
        }
    }
    l.glass([560.0, 300.0, 1360.0, 780.0], 28.0, Material::LIQUID);
    l
}

/// **The fragment stage's GPU time on T95.21's frame**, read from GPU
/// timestamps written before and after the frame's submission on the
/// same queue, so the figure is the device's and does not move with the
/// CPU's load. Each run is the median of `FRAMES` frames; `RUNS` runs
/// (`GPU_COSTS_RUNS` overrides, so a script can interleave builds one run
/// at a time). One line per run: `precision: run <i> <median us>`.
fn precision() {
    let (w, h) = (1920u32, 1080u32);
    let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle());
    let Ok(adapter) = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions::default())) else {
        return println!("precision: no adapter");
    };
    let need = wgpu::Features::TIMESTAMP_QUERY | wgpu::Features::TIMESTAMP_QUERY_INSIDE_ENCODERS;
    if !adapter.features().contains(need) {
        return println!("precision: {} has no timestamp queries inside encoders", adapter.get_info().name);
    }
    let Ok((device, queue)) = pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor {
        label: Some("gpu_costs precision"),
        required_limits: adapter.limits(),
        required_features: need,
        ..Default::default()
    })) else {
        return println!("precision: no device");
    };
    let Some(ctx) = GpuContext::from_device(&instance, &adapter, &device, &queue) else {
        return println!("precision: the context refused the device");
    };
    let Some(mut g) = Gpu::on_context(&ctx, w, h) else { return println!("precision: no renderer") };
    let font = font();
    g.set_font(Some(&font));
    g.set_images(Box::new(Store((0..64 * 64 * 4).map(|i| (i * 7 % 251) as u8).collect())));
    let l = precision_frame(w, h);
    let qs = device.create_query_set(&wgpu::QuerySetDescriptor {
        label: Some("precision"),
        ty: wgpu::QueryType::Timestamp,
        count: 2,
    });
    let resolve = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("precision resolve"),
        size: 16,
        usage: wgpu::BufferUsages::QUERY_RESOLVE | wgpu::BufferUsages::COPY_SRC,
        mapped_at_creation: false,
    });
    let read = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("precision read"),
        size: 16,
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });
    let period = queue.get_timestamp_period() as f64;
    let mut frame = || -> f64 {
        let mut a = device.create_command_encoder(&wgpu::CommandEncoderDescriptor::default());
        a.write_timestamp(&qs, 0);
        queue.submit([a.finish()]);
        g.render_scene(Scene::whole(&l, w, h));
        g.flush();
        let mut b = device.create_command_encoder(&wgpu::CommandEncoderDescriptor::default());
        b.write_timestamp(&qs, 1);
        b.resolve_query_set(&qs, 0..2, &resolve, 0);
        b.copy_buffer_to_buffer(&resolve, 0, &read, 0, 16);
        queue.submit([b.finish()]);
        read.slice(..).map_async(wgpu::MapMode::Read, |r| r.expect("map"));
        device.poll(wgpu::PollType::wait_indefinitely()).expect("poll");
        let t = {
            let d = read.slice(..).get_mapped_range().expect("mapped");
            let t0 = u64::from_le_bytes(d[0..8].try_into().unwrap());
            let t1 = u64::from_le_bytes(d[8..16].try_into().unwrap());
            t1.wrapping_sub(t0) as f64 * period / 1e3
        };
        read.unmap();
        t
    };
    for _ in 0..5 {
        frame();
    }
    let runs = std::env::var("GPU_COSTS_RUNS").ok().and_then(|v| v.parse().ok()).unwrap_or(RUNS);
    println!("precision: {} ({w}x{h}, {} commands), GPU timestamps, median of {FRAMES} frames a run", adapter.get_info().name, l.cmds.len());
    for i in 0..runs {
        let mut v: Vec<f64> = (0..FRAMES).map(|_| frame()).collect();
        println!("precision: run {i} {:.2} us", median(&mut v));
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let all = ["reset", "adapt", "blit", "instance", "hints", "precision", "runs", "glass", "images"];
    let which: Vec<&str> =
        if args.is_empty() { all.to_vec() } else { args.iter().map(String::as_str).collect() };
    for w in which {
        match w {
            "reset" => reset(),
            "adapt" => adapt(),
            "blit" => blit(),
            "instance" => instance(),
            "hints" => hints(),
            "precision" => precision(),
            "runs" => runs(),
            "glass" => glass_search(),
            "images" => images(),
            other => eprintln!("gpu_costs: unknown arm {other} (reset adapt blit instance hints precision runs glass images)"),
        }
    }
}
