//! Slint's frame arm for fulgurite's comparison -- M92/T92.1
//! (R-g-critic-1: "Slint, the closest competitor across all three tiers,
//! has no frame arm").
//!
//! The same workload and reporting shape as `gtk/frame.c`, `qt/frame.cpp`
//! and fulgurite's own arm: N rows in a column 400 px wide in a 400x800
//! window, row 0's text replaced each iteration (`point`) or every row's
//! (`churn`), the minimum of ITERS iterations after 20 warm-ups.
//!
//! # Where it stops, and why it is not in the matched table
//!
//! Slint is driven through its public headless path: a custom `Platform`
//! over `MinimalSoftwareWindow`, and `draw_if_needed`, which re-evaluates
//! the dirty bindings, lays out, and **rasterises the dirty region** with
//! Slint's software renderer into a buffer it reuses. Slint exposes no
//! stop between layout and pixels, so this arm cannot report a
//! "layout + display list" row. Its number belongs beside the rows that
//! also rasterise what changed: fulgurite's `+render (damage)` and Qt's
//! `natural update+paint`. It is not comparable with iced, masonry or
//! egui, which stop before any pixel.
//!
//! Slint does not lay out or draw rows outside the 800 px window any
//! differently from the others: the column is not virtualised, every row
//! is an element, and the renderer clips to the window.
//!
//! # What is asserted, so a frame in which nothing happened prints nothing
//!
//! - the column's natural height grows with N (every row has height);
//! - every timed iteration reported a redraw, and the idle ones did not;
//! - the buffer holds ink after the run.
use std::rc::Rc;
use std::time::{Duration, Instant};

use slint::platform::software_renderer::{MinimalSoftwareWindow, RepaintBufferType};
use slint::platform::{Platform, WindowAdapter};
use slint::{ComponentHandle, PhysicalSize, PlatformError, Rgb8Pixel};

slint::include_modules!();

const W: u32 = 400;
const H: u32 = 800;

struct Headless {
    window: Rc<MinimalSoftwareWindow>,
    start: Instant,
}

impl Platform for Headless {
    fn create_window_adapter(&self) -> Result<Rc<dyn WindowAdapter>, PlatformError> {
        Ok(self.window.clone())
    }
    fn duration_since_start(&self) -> Duration {
        self.start.elapsed()
    }
}

fn main() {
    let mut args = std::env::args().skip(1);
    let n: i32 = args.next().and_then(|s| s.parse().ok()).unwrap_or(3000);
    let iters: i32 = args.next().and_then(|s| s.parse().ok()).unwrap_or(200);
    let churn = args.next().as_deref() == Some("churn");

    let window = MinimalSoftwareWindow::new(RepaintBufferType::ReusedBuffer);
    slint::platform::set_platform(Box::new(Headless { window: window.clone(), start: Instant::now() }))
        .expect("the headless platform");
    let ui = Frame::new().expect("the component");
    ui.set_n(n);
    ui.set_churn(churn);
    window.set_size(PhysicalSize::new(W, H));
    ui.show().expect("show");

    let mut buf = vec![Rgb8Pixel::default(); (W * H) as usize];
    let frame = |buf: &mut Vec<Rgb8Pixel>| -> (f64, bool) {
        slint::platform::update_timers_and_animations();
        let t = Instant::now();
        let drew = window.draw_if_needed(|renderer| {
            renderer.render(buf.as_mut_slice(), W as usize);
        });
        (t.elapsed().as_secs_f64() * 1e6, drew)
    };

    for k in 0..20 {
        ui.set_bump(k);
        frame(&mut buf);
    }

    // The idle floor: nothing changed, so nothing may be drawn.
    let (mut floor, mut idle_drew) = (f64::INFINITY, 0);
    for _ in 0..iters {
        let (us, drew) = frame(&mut buf);
        floor = floor.min(us);
        idle_drew += drew as i32;
    }

    let (mut best, mut drew_n) = (f64::INFINITY, 0);
    for k in 0..iters {
        ui.set_bump(100 + k);
        let (us, drew) = frame(&mut buf);
        best = best.min(us);
        drew_n += drew as i32;
    }

    let content_h = ui.get_content_height();
    let ink = buf.iter().filter(|p| p.r < 128).count();
    assert!(
        content_h > n as f32 * 4.0,
        "the column is {content_h} px for {n} rows: the rows were not laid out, or have no height"
    );
    assert_eq!(idle_drew, 0, "an idle frame redrew on {idle_drew} of {iters} iterations");
    assert_eq!(drew_n, iters, "a changed frame redrew on {drew_n} of {iters} iterations: the write did not reach the frame");
    assert!(ink > 0, "the buffer holds no ink: no font, or nothing was rasterised");
    eprintln!("slint: column {content_h} px for {n} rows, {ink} dark pixels, redraws idle {idle_drew} / changed {drew_n} of {iters}");

    let what = if churn { "ALL rows: update+render" } else { "update+render (damage)" };
    println!("slint/{:<26} {floor:9.1} us   ({n} rows)", "idle (floor)");
    println!("slint/{what:<26} {best:9.1} us   ({n} rows)");
}
