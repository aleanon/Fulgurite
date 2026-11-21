//! `--bin gif_playback`: an animated image, decoded whole against played
//! by decoding on demand — M92/T92.71 (R-g-mem-9).
//!
//! The source: 120 frames of 480 × 270, each a full-screen frame of one
//! palette index with a moving band, encoded with `gif`'s own encoder.
//! Two figures for each way of playing it:
//!
//! - **held** — the bytes of decoded pixels kept between frames:
//!   `decode_gif`'s frames, summed (the finding's 62,208,000 B), against
//!   the on-demand player's canvas, one frame;
//! - **playback** — what stepping to the next frame costs: answering the
//!   store for frame `k` (`ImageSource::image`), against decoding frame
//!   `k` from the bytes and compositing it into the canvas. The on-demand
//!   row is a lower bound of a player's step: `decode_gif`'s whole decode,
//!   divided by its frames, with its per-frame copy subtracted.
//!
//! The rasteriser's blit of the frame is the same either way and is in
//! neither row. Run: `cargo run --release -p benches --features image
//! --bin gif_playback`.

use std::borrow::Cow;
use std::hint::black_box;
use std::time::Instant;

use fulgurite::display::{ImageId, ImageSource};
use fulgurite_shell::image::{decode_gif, ImageStore};

const W: u16 = 480;
const H: u16 = 270;
const FRAMES: usize = 120;
/// What this bench lets a decode hold: the frames and the canvas.
const LIMIT: usize = 256 << 20;

fn source() -> Vec<u8> {
    let palette: Vec<u8> = (0..16u8).flat_map(|i| [i * 16, 255 - i * 16, (i * 37) % 255]).collect();
    let mut out = Vec::new();
    {
        let mut enc = gif::Encoder::new(&mut out, W, H, &palette).expect("encoder");
        for k in 0..FRAMES {
            let mut idx = vec![(k % 16) as u8; W as usize * H as usize];
            let band = (k * 4) % H as usize;
            for y in band..(band + 12).min(H as usize) {
                idx[y * W as usize..(y + 1) * W as usize].fill(((k + 7) % 16) as u8);
            }
            let f = gif::Frame { width: W, height: H, delay: 4, buffer: Cow::Owned(idx), ..gif::Frame::default() };
            enc.write_frame(&f).expect("frame");
        }
    }
    out
}

fn median(v: &mut [f64]) -> f64 {
    v.sort_by(f64::total_cmp);
    v[v.len() / 2]
}

fn main() {
    let bytes = source();
    let img = decode_gif(&bytes, LIMIT).expect("decodes");
    assert_eq!(img.frames.len(), FRAMES, "setup: the GIF did not decode to {FRAMES} frames");
    let held: usize = img.frames.iter().map(|f| f.len()).sum();
    let one = img.frames[0].len();
    println!(
        "gif_playback: {FRAMES} frames of {W}x{H}, {} B encoded; decoded whole holds {held} B, a player one canvas of {one} B",
        bytes.len()
    );
    let mut store = ImageStore::new();
    assert!(store.insert_decoded(ImageId(1), img.clone()), "setup: the store refused the frames");

    // Playback from the store: answer frame k.
    let mut step = vec![];
    for _ in 0..21 {
        let t0 = Instant::now();
        let mut sum = 0usize;
        for k in 0..FRAMES as u32 {
            sum += store.image(ImageId(1), black_box(k)).map_or(0, |p| p.2.len());
        }
        black_box(sum);
        step.push(t0.elapsed().as_secs_f64() * 1e9 / FRAMES as f64);
    }
    // Playback by decoding: the whole decode per frame, less the copy of
    // each frame out that a player would not make.
    let mut dec = vec![];
    for _ in 0..21 {
        let t0 = Instant::now();
        let d = decode_gif(black_box(&bytes), LIMIT).expect("decodes");
        let whole = t0.elapsed().as_secs_f64();
        let t1 = Instant::now();
        let mut copies = Vec::with_capacity(FRAMES);
        for f in &d.frames {
            copies.push(black_box(f.clone()));
        }
        let copy = t1.elapsed().as_secs_f64();
        black_box(copies);
        dec.push((whole - copy).max(0.0) * 1e9 / FRAMES as f64);
    }
    let (smin, dmin) = (step.iter().copied().fold(f64::INFINITY, f64::min), dec.iter().copied().fold(f64::INFINITY, f64::min));
    println!("playback, decoded whole: median {:.1} ns  min {smin:.1} ns a frame", median(&mut step));
    println!("playback, decoded on demand (lower bound): median {:.1} ns  min {dmin:.1} ns a frame", median(&mut dec));
}
