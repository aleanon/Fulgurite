//! The window `just renderer-seam` drives: [`renderer_seam::program`],
//! whose frames a `Flat` draws (M92/T92.46).
//!
//! ```text
//! renderer-seam [count]             the window, opening at `count`
//! renderer-seam --shot f.ppm [n]    one headless frame at `n`, drawn by the same renderer
//! ```

use fulgurite_winit::Run;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.first().map(String::as_str) == Some("--shot") {
        let path = args.get(1).expect("renderer-seam --shot <file.ppm> [count]");
        let count = args.get(2).and_then(|a| a.parse().ok()).unwrap_or(0);
        let (w, h, rgba) = renderer_seam::headless(count);
        let mut out = format!("P6\n{w} {h}\n255\n").into_bytes();
        for px in rgba.chunks_exact(4) {
            out.extend_from_slice(&px[..3]);
        }
        std::fs::write(path, out).expect("renderer-seam --shot: write frame");
        return;
    }
    let count = args.first().and_then(|a| a.parse().ok()).unwrap_or(0);
    // The window has said why on stderr.
    if renderer_seam::program(count).run().is_err() {
        std::process::exit(1);
    }
}
