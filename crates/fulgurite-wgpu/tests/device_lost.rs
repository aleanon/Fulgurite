//! **A lost device is an answer, not a panic** — M92/T92.80 (R-g-gpu-2).
//!
//! A driver reset, a GPU unplugged or switched, or memory exhausted ends
//! the device under a running renderer. `wgpu::Device::destroy` is what
//! that looks like to wgpu: the lost callback fires and every object on the
//! device becomes invalid. The renderer's fault switch
//! (`Gpu::lose_after`, `FULGURITE_GPU_LOSE_AFTER` in a debug window)
//! destroys it after a given number of presents, and this test then asks
//! the renderer what a window would: resize, draw, present, read back.
//!
//! **Red before T92.80**, with only the switch added: the draw and the
//! headless present answered as if nothing had happened (`true`), and the
//! readback panicked in wgpu's default uncaptured-error handler, "In
//! Buffer::map_async / Buffer with 'readback' label is invalid". Nothing
//! said the device was gone, so a window kept presenting a dead target.
//!
//! Skips without an adapter under a plain `cargo test`; `just gpu` sets
//! FULGURITE_REQUIRE_GPU=1, under which a missing adapter fails.

use fulgurite::display::{Color, DisplayList};
use fulgurite_wgpu::Gpu;

fn gpu(w: u32, h: u32) -> Option<Gpu> {
    let g = Gpu::headless(w, h);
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

const WHITE: Color = Color(255, 255, 255, 255);
const RED: Color = Color(220, 40, 40, 255);

fn frame() -> DisplayList {
    let mut list = DisplayList::new();
    list.rect([8.0, 8.0, 40.0, 40.0], RED);
    list
}

#[test]
fn after_the_device_is_destroyed_drawing_presenting_and_reading_answer_and_do_not_panic() {
    let Some(mut g) = gpu(64, 64) else { return };
    let list = frame();

    // Setup: the renderer draws and reads back before the loss.
    g.draw(&list, None, Some((WHITE, [0.0, 0.0, 64.0, 64.0])));
    let first = g.present();
    let px = g.read_rgba();
    let red = px.chunks(4).filter(|p| p[0] > 200 && p[1] < 80).count();
    println!("before the loss: present {first:?}, {} bytes read, {red} red px, lost {:?}", px.len(), g.lost());
    assert_eq!(first, Ok(true), "setup: a headless present before the loss did not answer Ok(true)");
    assert_eq!(px.len(), 64 * 64 * 4, "setup: the readback before the loss was short");
    assert!(red > 900, "setup: the frame before the loss drew {red} red px, not the 32x32 square");
    assert!(g.lost().is_none(), "setup: the device was lost before the switch fired");

    // The switch: the device is destroyed on this present.
    g.lose_after(1);
    let destroying = g.present();
    let lost = g.lost();
    println!("the present that destroyed the device: {destroying:?}; lost now: {lost:?}");
    let Some(lost) = lost else {
        panic!("the device was destroyed and the renderer does not say it is lost: the lost callback set nothing")
    };
    assert!(!lost.reason.is_empty(), "the loss carries no reason");

    // What a window does next: resize, draw, present, read back.
    g.resize(80, 72);
    g.draw(&list, None, Some((WHITE, [0.0, 0.0, 80.0, 72.0])));
    let next = g.present();
    let after = g.read_rgba();
    println!("after the loss: present {next:?}, {} bytes read (want 0, not a panic)", after.len());
    assert_eq!(next, Err(lost.clone()), "a present on a lost device did not answer the loss");
    assert!(after.is_empty(), "a readback on a lost device answered {} bytes", after.len());
    // And again: a retry does not turn into a success.
    assert!(g.present().is_err(), "a second present on a lost device answered Ok");
}
