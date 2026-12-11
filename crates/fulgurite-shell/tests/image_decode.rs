//! **PNG and GIF into RGBA8, and into a store** — M84/T84.1
//! (`docs/plan-images-in-motion.md`).
//!
//! Every input here is encoded by the test with the decoders' own crates
//! (`png`'s and `gif`'s encoders), so the expected pixels are the ones
//! written, not ones read back from a decode.
//!
//! **The size limit is held by the largest request, not by the answer**
//! (M91/T91.5, R-shell-raster-3): this binary's allocator records the
//! largest single request a decode makes on its own thread. A 14-byte GIF
//! naming a 65535 x 65535 screen asked for its 17 GB canvas before the
//! limit was checked; a request over [`MAX_DECODED_BYTES`] is refused by
//! freezing the decoding thread inside the allocator (an allocator may
//! not unwind, and null aborts the process), so the test names it and
//! the binary survives.
// A test target is its own crate root, so the library's Android allow of
// `missing_const_for_thread_local` does not reach it (R-g-close-62;
// the reason is at the library root's attribute, R-g-close-54).
#![cfg_attr(target_os = "android", allow(clippy::missing_const_for_thread_local))]

#[path = "support/patience.rs"]
mod patience;
use std::alloc::{GlobalAlloc, Layout, System};
use std::borrow::Cow;
use std::cell::Cell;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering::SeqCst};
use std::time::{Duration, Instant};

use fulgurite::display::{ImageId, ImageSource};
use fulgurite_shell::image::{decode_gif, decode_png, ImageError, ImageStore};

/// The limit every decode here is given: 256 MiB, the constant the
/// decoders held until M92/T92.71 made it the caller's.
const MAX_DECODED_BYTES: usize = 256 << 20;

/// A 7 × 5 RGBA pattern in which every channel of every pixel differs,
/// alpha included, so a dropped or reordered channel shows.
fn pattern() -> (u32, u32, Vec<u8>) {
    let (w, h) = (7u32, 5u32);
    let mut px = Vec::new();
    for y in 0..h {
        for x in 0..w {
            px.extend_from_slice(&[
                (x * 30) as u8,
                (y * 50) as u8,
                (x * 7 + y * 11) as u8,
                (40 + x * 20 + y * 3) as u8,
            ]);
        }
    }
    (w, h, px)
}

fn png_of(w: u32, h: u32, px: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    let mut enc = png::Encoder::new(&mut out, w, h);
    enc.set_color(png::ColorType::Rgba);
    enc.set_depth(png::BitDepth::Eight);
    let mut wr = enc.write_header().unwrap();
    wr.write_image_data(px).unwrap();
    wr.finish().unwrap();
    out
}

#[test]
fn a_png_round_trips_to_the_bytes_it_was_encoded_from() {
    let (w, h, px) = pattern();
    let d = decode_png(&png_of(w, h, &px), MAX_DECODED_BYTES).expect("a well-formed PNG decodes");
    let len = d.frames.first().map_or(0, Vec::len);
    println!(
        "png: {}x{} ({} frame), {len} bytes (want {w}x{h}, {} bytes)",
        d.w,
        d.h,
        d.frames.len(),
        px.len()
    );
    assert_eq!((d.w, d.h, d.frames.len()), (w, h, 1), "setup: size or frame count");
    assert_eq!(len, px.len(), "length: the decoded frame is not w x h x 4 bytes");
    let differ = d.frames[0].iter().zip(&px).filter(|(a, b)| a != b).count();
    println!("png: {differ} of {} bytes differ from the encoded pattern (bound 0)", px.len());
    assert_eq!(differ, 0, "the decoded bytes differ from the encoded pattern");
}

const SCREEN: u16 = 8;
const PALETTE: [u8; 12] = [
    200, 40, 40, // 0: red
    40, 160, 60, // 1: green
    40, 60, 220, // 2: blue
    0, 0, 0, // 3: transparent
];

/// Four frames over an 8 × 8 screen, 100 ms each: red, green, then a blue
/// 2 × 2 at the top-left only (disposal `Keep`), then red again.
fn four_frame_gif() -> Vec<u8> {
    let mut out = Vec::new();
    {
        let mut enc = gif::Encoder::new(&mut out, SCREEN, SCREEN, &PALETTE).unwrap();
        let full = |i: u8| vec![i; (SCREEN as usize).pow(2)];
        let frames: [(u16, u16, Vec<u8>); 4] = [
            (SCREEN, SCREEN, full(0)),
            (SCREEN, SCREEN, full(1)),
            (2, 2, vec![2; 4]),
            (SCREEN, SCREEN, full(0)),
        ];
        for (fw, fh, idx) in frames {
            let f = gif::Frame {
                width: fw,
                height: fh,
                delay: 10,
                dispose: gif::DisposalMethod::Keep,
                transparent: Some(3),
                buffer: Cow::Owned(idx),
                ..gif::Frame::default()
            };
            enc.write_frame(&f).unwrap();
        }
    }
    out
}

fn px(frame: &[u8], x: usize, y: usize) -> [u8; 4] {
    let i = (y * SCREEN as usize + x) * 4;
    frame[i..i + 4].try_into().unwrap()
}

#[test]
fn a_gif_frame_that_covers_part_of_the_screen_keeps_what_was_under_it() {
    let d = decode_gif(&four_frame_gif(), MAX_DECODED_BYTES).expect("a well-formed GIF decodes");
    println!(
        "gif: {}x{}, {} frames, delays {:?} (bound [100; 4])",
        d.w,
        d.h,
        d.frames.len(),
        d.delays_ms
    );
    assert_eq!((d.w, d.h, d.frames.len()), (8, 8, 4), "setup: screen size or frame count");
    assert!(d.frames.iter().all(|f| f.len() == 8 * 8 * 4), "setup: a frame is not the full screen");
    assert_eq!(d.delays_ms, [100; 4], "delays");
    let (corner, under, before) =
        (px(&d.frames[2], 0, 0), px(&d.frames[2], 4, 4), px(&d.frames[1], 4, 4));
    println!("gif: frame 2 at (0,0) {corner:?} (its own blue); at (4,4) {under:?}, frame 1's there {before:?}");
    assert_eq!(corner, [40, 60, 220, 255], "setup: frame 2 did not draw its own 2x2");
    assert_eq!(under, before, "frame 2 outside its 2x2 is not what frame 1 left (uncomposited?)");
    assert_eq!(under, [40, 160, 60, 255], "frame 1's green");
}

/// **The plan's gate is the GIF** (T84.1): every prefix answers an error.
/// The PNG is held to "never panics", and to "an answer from a prefix is
/// the whole picture": `png` accepts a file whose only missing bytes are
/// the end chunk's tail, after every pixel has been read, and decodes it
/// exactly — lenient, not wrong (`docs/plan-images-in-motion.md`, "What
/// building found").
#[test]
fn every_truncation_is_an_error_and_never_a_panic() {
    type Dec = fn(&[u8]) -> Result<Vec<Vec<u8>>, ImageError>;
    let gif = four_frame_gif();
    let (w, h, p) = pattern();
    let png = png_of(w, h, &p);
    let cases: [(&str, &[u8], Dec, bool); 2] = [
        ("gif", &gif, |b| decode_gif(b, MAX_DECODED_BYTES).map(|d| d.frames), true),
        ("png", &png, |b| decode_png(b, MAX_DECODED_BYTES).map(|d| d.frames), false),
    ];
    for (name, bytes, dec, strict) in cases {
        let whole = dec(bytes).expect("setup: the whole file does not decode");
        let mut panics = Vec::new();
        let mut oks = Vec::new();
        let mut wrong = Vec::new();
        for n in 0..bytes.len() {
            match std::panic::catch_unwind(|| dec(&bytes[..n])) {
                Err(_) => panics.push(n),
                Ok(Ok(f)) => {
                    oks.push(n);
                    if f != whole {
                        wrong.push(n);
                    }
                }
                Ok(Err(_)) => {}
            }
        }
        println!(
            "{name}: {} prefixes tried (0..{}), panics {} (bound 0), decoded anyway {oks:?} (bound {}), \
             of those not the whole picture {wrong:?} (bound 0)",
            bytes.len(),
            bytes.len(),
            panics.len(),
            if strict { "none" } else { "the end chunk's tail only" },
        );
        assert!(
            panics.is_empty(),
            "{name}: a truncated file panicked at prefix length(s) {panics:?}"
        );
        assert!(
            wrong.is_empty(),
            "{name}: a truncated file decoded to a different picture at {wrong:?}"
        );
        if strict {
            assert!(oks.is_empty(), "{name}: a truncated file decoded at prefix length(s) {oks:?}");
        } else {
            assert!(
                oks.iter().all(|&n| n + 12 > bytes.len()),
                "{name}: decoded before the end chunk at {oks:?}"
            );
        }
    }
}

#[test]
fn a_store_holds_what_it_was_given_and_answers_the_frame_asked_for() {
    let d = decode_gif(&four_frame_gif(), MAX_DECODED_BYTES).unwrap();
    let mut s = ImageStore::new();
    assert!(s.insert_decoded(ImageId(3), d.clone()).is_some(), "a decoded GIF is refused");
    let (w, h, first) = s.image(ImageId(3), 0).expect("the id is held");
    let held = s.frames(ImageId(3)).map_or(0, |(_, _, f)| f.len());
    println!("store: {w}x{h}, answers {} bytes, holds {held} frames", first.len());
    assert_eq!((w, h, first, held), (8, 8, &d.frames[0][..], 4));
    // M84/T84.2: `frames[frame % len]`. Frame 2 is its own picture (the
    // compositing test above keeps frames 1 and 2 distinct), and frame 5
    // wraps to 1.
    assert_ne!(d.frames[2], d.frames[0], "setup: frames 0 and 2 must differ for this to see anything");
    let at = |f: u32| s.image(ImageId(3), f).map(|(_, _, p)| p.to_vec());
    let which = |f: u32| (0..4).find(|&k| at(f).as_deref() == Some(&d.frames[k][..]));
    println!("store: frame 2 answers frame {:?}, frame 5 answers frame {:?} (want 2 and 1)", which(2), which(5));
    assert_eq!(at(2).as_deref(), Some(&d.frames[2][..]), "frame 2 did not answer the id's third frame");
    assert_eq!(at(5).as_deref(), Some(&d.frames[1][..]), "frame 5 did not wrap to frame 1 (5 % 4)");
    assert!(s.image(ImageId(4), 0).is_none(), "an id the store does not hold answered");
    // Refusals: a short frame, a zero side, no frames.
    assert!(s.insert(ImageId(5), 2, 2, vec![vec![0; 15]]).is_none(), "a short frame was stored");
    assert!(s.insert(ImageId(5), 0, 2, vec![vec![]]).is_none(), "a zero-width image was stored");
    assert!(s.insert(ImageId(5), 2, 2, vec![]).is_none(), "an image with no frames was stored");
    assert!(s.image(ImageId(5), 0).is_none(), "a refused insert left something behind");
    // A stream's next picture replaces in place, and answers the frame to
    // paint it at (M84/T84.6): 1, then 2, and a refused one moves nothing.
    assert_eq!(s.replace(ImageId(6), 1, 1, &[1, 2, 3, 4]), Some(1));
    assert_eq!(s.replace(ImageId(6), 1, 1, &[5, 6, 7, 8]), Some(2), "the second picture did not move the frame");
    assert_eq!(s.replace(ImageId(6), 1, 1, &[9, 9]), None, "a short stream frame was taken");
    assert_eq!(s.image(ImageId(6), 0), Some((1, 1, &[5u8, 6, 7, 8][..])));
    // A stream's counter is not an index: one frame answers at any count.
    assert_eq!(s.image(ImageId(6), 9), Some((1, 1, &[5u8, 6, 7, 8][..])), "a stream did not answer its latest at frame 9");
    assert_eq!(s.len(), 2);
}

// --- the largest request a decode makes ---------------------------------

/// The largest single request on an armed thread, and whether one went
/// over [`MAX_DECODED_BYTES`].
static LARGEST: AtomicUsize = AtomicUsize::new(0);
static REFUSED: AtomicBool = AtomicBool::new(false);

thread_local! {
    static ARMED: Cell<bool> = const { Cell::new(false) };
    /// Live and peak bytes this thread allocated while armed — M92/T92.71
    /// (R-g-robust-6): the peak a decode reaches, not only its largest
    /// request.
    static LIVE_T: Cell<isize> = const { Cell::new(0) };
    static PEAK_T: Cell<isize> = const { Cell::new(0) };
}

fn live(delta: isize) {
    if ARMED.try_with(Cell::get).unwrap_or(false) {
        let _ = LIVE_T.try_with(|l| {
            l.set(l.get() + delta);
            let _ = PEAK_T.try_with(|p| p.set(p.get().max(l.get())));
        });
    }
}

fn record(size: usize) {
    live(size as isize);
    if ARMED.try_with(Cell::get).unwrap_or(false) {
        LARGEST.fetch_max(size, SeqCst);
        if size > MAX_DECODED_BYTES {
            REFUSED.store(true, SeqCst);
            // `sleep` is a bare nanosleep: it allocates nothing.
            loop {
                std::thread::sleep(Duration::from_secs(3600));
            }
        }
    }
}

struct Largest;
unsafe impl GlobalAlloc for Largest {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        record(l.size());
        unsafe { System.alloc(l) }
    }
    unsafe fn alloc_zeroed(&self, l: Layout) -> *mut u8 {
        record(l.size());
        unsafe { System.alloc_zeroed(l) }
    }
    unsafe fn realloc(&self, p: *mut u8, l: Layout, new: usize) -> *mut u8 {
        record(new);
        live(-(l.size() as isize));
        unsafe { System.realloc(p, l, new) }
    }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
        live(-(l.size() as isize));
        unsafe { System.dealloc(p, l) }
    }
}
#[global_allocator]
static A: Largest = Largest;

/// A 65535 x 65535 logical screen holding one 1 x 1 frame: a few dozen
/// bytes, encoded with `gif`'s own encoder like every input here.
fn huge_screen_gif() -> Vec<u8> {
    let mut out = Vec::new();
    {
        let mut enc = gif::Encoder::new(&mut out, u16::MAX, u16::MAX, &[]).unwrap();
        let f = gif::Frame {
            width: 1,
            height: 1,
            palette: Some(vec![0, 0, 0, 255, 255, 255]),
            buffer: Cow::Owned(vec![1]),
            ..gif::Frame::default()
        };
        enc.write_frame(&f).unwrap();
    }
    out
}

#[test]
fn a_huge_screen_is_refused_before_its_canvas_is_allocated() {
    let bytes = huge_screen_gif();
    let (tx, rx) = std::sync::mpsc::channel();
    let input = bytes.clone();
    std::thread::spawn(move || {
        ARMED.with(|a| a.set(true));
        let r = decode_gif(&input, MAX_DECODED_BYTES);
        ARMED.with(|a| a.set(false));
        let _ = tx.send(r);
    });
    let t = Instant::now();
    let r = loop {
        if let Ok(r) = rx.try_recv() {
            break Some(r);
        }
        if REFUSED.load(SeqCst) || t.elapsed() > patience::HANG {
            break None;
        }
        std::thread::sleep(Duration::from_millis(1));
    };
    let largest = LARGEST.load(SeqCst);
    println!(
        "gif: {} bytes, a 65535x65535 screen of one 1x1 frame; largest request {largest} B (bound {MAX_DECODED_BYTES}); answer {r:?}",
        bytes.len()
    );
    assert!(
        !REFUSED.load(SeqCst),
        "the decoder asked for {largest} B, over the {MAX_DECODED_BYTES} B limit, before refusing"
    );
    let r = r.expect("the decode neither answered nor crossed the limit in 10 s");
    assert_eq!(r.err(), Some(ImageError::TooLarge { w: 65535, h: 65535, frames: 1, limit: MAX_DECODED_BYTES }), "the answer");
    assert!(largest <= MAX_DECODED_BYTES, "largest request {largest} B over the limit");
}

/// M91/R-l-39: **the decoder's own limit is the one that refuses, and it
/// says "too large".** `decode_gif` left `gif`'s per-frame memory limit
/// at its default of 50,000,000 bytes, a fifth of [`MAX_DECODED_BYTES`],
/// so a well-formed 3700 × 3700 frame (54.76 MB of RGBA) was refused as
/// `Malformed("Memory limit reached")`: under the documented ceiling, and
/// blaming the file.
#[test]
fn a_frame_between_the_gif_crates_default_limit_and_ours_decodes() {
    const SIDE: u16 = 3700;
    let rgba = SIDE as usize * SIDE as usize * 4;
    assert!(rgba > 50_000_000 && rgba < MAX_DECODED_BYTES, "setup: {rgba} B must sit between gif's default limit and ours");
    let mut bytes = Vec::new();
    {
        let mut enc = gif::Encoder::new(&mut bytes, SIDE, SIDE, &PALETTE).unwrap();
        let f = gif::Frame {
            width: SIDE,
            height: SIDE,
            buffer: Cow::Owned(vec![1; SIDE as usize * SIDE as usize]),
            ..gif::Frame::default()
        };
        enc.write_frame(&f).unwrap();
    }
    let r = decode_gif(&bytes, MAX_DECODED_BYTES);
    println!(
        "gif: {SIDE}x{SIDE}, one frame, {rgba} B of RGBA (gif's default limit 50000000, ours {MAX_DECODED_BYTES}); answer {:?}",
        r.as_ref().map(|d| (d.w, d.h, d.frames.len())).map_err(|e| e.to_string())
    );
    let d = r.expect("a well-formed frame under MAX_DECODED_BYTES must decode");
    assert_eq!((d.w, d.h, d.frames.len()), (SIDE as u32, SIDE as u32, 1));
    assert_eq!(d.frames[0].len(), rgba);
    assert_eq!(d.frames[0][rgba - 4..], [40, 160, 60, 255], "the last pixel is the palette's green");
}

/// The other side of R-l-39: a frame the decoder's limit *does* refuse
/// answers [`ImageError::TooLarge`] with the frame's own size, not
/// `Malformed`. The screen is 8 × 8, so the canvas check passes and the
/// refusal is the frame buffer's; the frame's data is a pre-encoded stub,
/// since the limit is consulted before any of it is read.
#[test]
fn a_frame_over_the_limit_is_too_large_not_malformed() {
    let mut bytes = Vec::new();
    {
        let mut enc = gif::Encoder::new(&mut bytes, SCREEN, SCREEN, &PALETTE).unwrap();
        let f = gif::Frame {
            width: u16::MAX,
            height: u16::MAX,
            // LZW minimum code size 2, then clear and end codes.
            buffer: Cow::Owned(vec![2, 0x4c, 0x01]),
            ..gif::Frame::default()
        };
        enc.write_lzw_pre_encoded_frame(&f).unwrap();
    }
    let r = decode_gif(&bytes, MAX_DECODED_BYTES);
    println!("gif: an 8x8 screen with one 65535x65535 frame, {} bytes; answer {:?}", bytes.len(), r.as_ref().map(|d| (d.w, d.h)));
    assert_eq!(
        r.err(),
        Some(ImageError::TooLarge { w: 65535, h: 65535, frames: 1, limit: MAX_DECODED_BYTES }),
        "a frame over the limit must answer TooLarge with the frame's size"
    );
}

/// **A decode's limit bounds its peak** — M92/T92.71 (R-g-robust-6). The
/// limit was a constant, `MAX_DECODED_BYTES`, and it bounded the frames a
/// decode answered: an 8192 × 8192 RGB PNG of one colour, a few hundred
/// KB on disk, held the decoder's RGB buffer and then built the RGBA one
/// beside it, about 448 MiB at the peak against a documented 256 MiB. The
/// peak this thread reaches is printed beside the limit.
#[test]
fn a_decodes_peak_is_held_to_its_limit() {
    const SIDE: u32 = 8192;
    let mut bytes = Vec::new();
    {
        let mut enc = png::Encoder::new(&mut bytes, SIDE, SIDE);
        enc.set_color(png::ColorType::Rgb);
        enc.set_depth(png::BitDepth::Eight);
        enc.set_compression(png::Compression::Fast);
        let mut w = enc.write_header().unwrap();
        w.write_image_data(&vec![90u8; (SIDE * SIDE * 3) as usize]).unwrap();
    }
    let limit = MAX_DECODED_BYTES;
    LIVE_T.with(|l| l.set(0));
    PEAK_T.with(|p| p.set(0));
    ARMED.with(|a| a.set(true));
    let r = decode_png(&bytes, MAX_DECODED_BYTES);
    ARMED.with(|a| a.set(false));
    let peak = PEAK_T.with(Cell::get) as usize;
    let rgba = (SIDE * SIDE * 4) as usize;
    println!(
        "png: {SIDE}x{SIDE} RGB, {} B encoded; peak {peak} B ({:.0} MiB) against the limit {limit} B ({} MiB); answer {:?}",
        bytes.len(),
        peak as f64 / (1 << 20) as f64,
        limit >> 20,
        r.as_ref().map(|d| (d.w, d.h, d.frames[0].len())).map_err(|e| e.to_string())
    );
    let d = r.expect("an image exactly at the limit decodes");
    assert_eq!(d.frames[0].len(), rgba, "setup: the frame is not {SIDE}x{SIDE} RGBA");
    assert_eq!(d.frames[0][rgba - 4..], [90, 90, 90, 255], "the last pixel");
    // The decoder's own working memory (its zlib window and rows) is
    // allowed beside the limit: 1 MiB.
    assert!(peak <= limit + (1 << 20), "the decode's peak {peak} B is over its {limit} B limit");
    // And the other direction: a byte less is refused, before the frame's
    // buffer is asked for.
    let (peak, r) = peak_of(|| decode_png(&bytes, rgba - 1).map(|_| ()));
    println!("png: the same at a limit of {} B: peak {peak} B; answer {r:?}", rgba - 1);
    assert_eq!(r.err(), Some(ImageError::TooLarge { w: SIDE, h: SIDE, frames: 1, limit: rgba - 1 }));
    assert!(peak < 1 << 20, "a refused decode held {peak} B");
}

/// The peak this thread reaches running `f`, and its answer.
fn peak_of<T>(f: impl FnOnce() -> T) -> (usize, T) {
    LIVE_T.with(|l| l.set(0));
    PEAK_T.with(|p| p.set(0));
    ARMED.with(|a| a.set(true));
    let r = f();
    ARMED.with(|a| a.set(false));
    (PEAK_T.with(Cell::get) as usize, r)
}

/// The same for a GIF — M92/T92.71: three 4096 × 4096 frames are 192 MiB
/// of answer, under 256 MiB, which is all the old check counted; held
/// with the canvas, the decoder's frame buffer and its index buffer they
/// peak at 336 MiB.
/// At 256 MiB that is refused now, and at a limit that holds the peak it
/// decodes with its peak inside it.
#[test]
fn a_gifs_peak_is_held_to_its_limit() {
    const SIDE: u16 = 4096;
    let mut bytes = Vec::new();
    {
        let mut enc = gif::Encoder::new(&mut bytes, SIDE, SIDE, &PALETTE).unwrap();
        for k in 0..3u8 {
            let f = gif::Frame {
                width: SIDE,
                height: SIDE,
                buffer: Cow::Owned(vec![k; SIDE as usize * SIDE as usize]),
                ..gif::Frame::default()
            };
            enc.write_frame(&f).unwrap();
        }
    }
    let frame = SIDE as usize * SIDE as usize * 4;
    let (peak, r) = peak_of(|| decode_gif(&bytes, MAX_DECODED_BYTES).map(|d| d.frames.len()));
    println!("gif: 3 frames of {SIDE}x{SIDE} ({} MiB of answer) at {} MiB: peak {peak} B; answer {r:?}", (3 * frame) >> 20, MAX_DECODED_BYTES >> 20);
    assert!(matches!(r, Err(ImageError::TooLarge { .. })), "a GIF whose peak is over the limit decoded: {r:?}");
    assert!(peak <= MAX_DECODED_BYTES + GIF_TABLES, "the refused decode peaked at {peak} B");
    // The frames' vectors are charged too (M99/T99.25): four entries of
    // each, the capacity three pushes grow them to.
    let room = 5 * frame + frame / 4 + 4 * (core::mem::size_of::<Vec<u8>>() + 4);
    let (peak, r) = peak_of(|| decode_gif(&bytes, room).map(|d| d.frames.len()));
    println!("gif: the same at {} MiB: peak {peak} B ({} MiB); answer {r:?}", room >> 20, peak >> 20);
    assert_eq!(r, Ok(3), "a GIF inside its limit did not decode");
    // The decoder's tables beside the limit, not the 1 MiB this allowed
    // until M100/T100.27 (more than a 512² frame).
    assert!(peak <= room + GIF_TABLES, "the decode's peak {peak} B is over its {room} B limit by {} B", peak.saturating_sub(room));
}

/// `frames` 1 × 1 frames over a 1 × 1 screen: 23 B a frame on disk.
fn tiny_frames_gif(frames: usize) -> Vec<u8> {
    let mut out = Vec::new();
    {
        let mut enc = gif::Encoder::new(&mut out, 1, 1, &PALETTE).unwrap();
        for k in 0..frames {
            let f = gif::Frame { width: 1, height: 1, buffer: Cow::Owned(vec![(k % 3) as u8]), ..gif::Frame::default() };
            enc.write_frame(&f).unwrap();
        }
    }
    out
}

/// **A GIF of many tiny frames is held to its limit** — M99/T99.25,
/// R-n-shell-2 (Q8 (a)). The charge counted pixel bytes only, so each
/// frame's vector header, its delay and the vectors' doublings went
/// uncounted: a 1 × 1 GIF at 23 B a frame peaked at 1.99× a 16 MiB limit
/// in requested bytes. The charge is computed from the vectors' capacities
/// now, plus a per-allocation minimum per frame ([`fulgurite_shell::image::ALLOC_MIN`]).
///
/// At a 64 KiB limit: a file far past it is refused naming the frame it
/// stopped at, with the requested bytes it reached at most the limit plus
/// what a one-frame decode of the same screen holds (the decoder's own
/// tables, measured beside it and printed); the largest file the charge
/// accepts decodes inside the same bound, and one frame more is refused.
#[test]
fn a_gif_of_many_tiny_frames_is_held_to_its_limit() {
    const LIMIT: usize = 64 << 10;
    let one_bytes = tiny_frames_gif(1);
    let (floor, one) = peak_of(|| decode_gif(&one_bytes, LIMIT).map(|d| d.frames.len()));
    assert_eq!(one, Ok(1), "setup: one tiny frame decodes");
    assert!(floor < LIMIT, "setup: a one-frame decode holds {floor} B, as much as the {LIMIT} B limit -- the bound would be vacuous");
    let bytes = tiny_frames_gif(40_000);
    let (peak, r) = peak_of(|| decode_gif(&bytes, LIMIT).map(|d| d.frames.len()));
    println!(
        "gif: 40,000 1x1 frames ({} B encoded) at a {LIMIT} B limit: requested peak {peak} B, bound {} B (the limit, plus {floor} B a one-frame decode holds); answer {r:?}",
        bytes.len(),
        LIMIT + floor
    );
    let Err(ImageError::TooLarge { frames: stop, .. }) = r else { panic!("40,000 tiny frames decoded at a {LIMIT} B limit: {r:?}") };
    assert!(peak <= LIMIT + floor, "the refused decode's requested peak {peak} B is over {LIMIT} + {floor} B");
    let fits = stop - 1;
    let fit_bytes = tiny_frames_gif(fits);
    let (peak, r) = peak_of(|| decode_gif(&fit_bytes, LIMIT).map(|d| d.frames.len()));
    println!("gif: {fits} frames, the most the charge accepts: requested peak {peak} B; answer {r:?}");
    assert_eq!(r, Ok(fits), "the largest file the charge accepts");
    assert!(peak <= LIMIT + floor, "an accepted decode's requested peak {peak} B is over {LIMIT} + {floor} B");
    let r = decode_gif(&tiny_frames_gif(fits + 1), LIMIT).map(|d| d.frames.len());
    println!("gif: {} frames: answer {r:?}", fits + 1);
    assert!(matches!(r, Err(ImageError::TooLarge { frames, .. }) if frames == fits + 1), "one frame over the charge: {r:?}");
}

/// A GIF over a `side` × `side` screen whose frames are `sizes`, each at
/// the top-left corner, frame `k` filled with palette index `k % 3`.
fn gif_of(side: u16, sizes: &[(u16, u16)]) -> Vec<u8> {
    let mut out = Vec::new();
    {
        let mut enc = gif::Encoder::new(&mut out, side, side, &PALETTE).unwrap();
        for (k, &(w, h)) in sizes.iter().enumerate() {
            let f = gif::Frame {
                width: w,
                height: h,
                buffer: Cow::Owned(vec![(k % 3) as u8; w as usize * h as usize]),
                ..gif::Frame::default()
            };
            enc.write_frame(&f).unwrap();
        }
    }
    out
}

/// **The smallest limit `decode_gif` accepts `bytes` at**, by bisection —
/// M100/T100.27 (R-o-shell-1, rule 25). Acceptance is monotone in the
/// limit: every charge is compared with it, and none depends on it.
fn smallest_limit(bytes: &[u8]) -> usize {
    let (mut lo, mut hi) = (0usize, 1usize << 34);
    assert!(decode_gif(bytes, hi).is_ok(), "setup: the GIF does not decode at {hi} B");
    while hi - lo > 1 {
        let mid = lo + (hi - lo) / 2;
        if decode_gif(bytes, mid).is_ok() {
            hi = mid;
        } else {
            lo = mid;
        }
    }
    hi
}

/// **K100.27: what a GIF of uniform frames is charged** — M100/T100.27
/// (R-o-shell-1), pinned at the base (e0ecf5ce's charge) before the fix
/// for mixed frame sizes: the smallest limit each decodes at, an exact
/// count. A rise means uniform files are over-charged, which the fix must
/// not do; each is printed beside its pin.
#[test]
fn the_smallest_limit_a_uniform_gif_decodes_at_is_pinned() {
    type Case = (&'static str, u16, &'static [(u16, u16)], usize);
    let cases: [Case; 4] = [
        ("512², 1 frame", 512, &[(512, 512)], 3_407_984),
        ("512², 3 frames", 512, &[(512, 512); 3], 5_505_136),
        ("1024², 2 frames", 1024, &[(1024, 1024); 2], 17_825_904),
        ("1², 5 frames", 1, &[(1, 1); 5], 505),
    ];
    let mut moved = Vec::new();
    for (name, side, sizes, pin) in cases {
        let got = smallest_limit(&gif_of(side, sizes));
        println!("uniform {name}: smallest accepted limit {got} B (pinned {pin} B)");
        if got != pin {
            moved.push(format!("{name}: {got} B against {pin} B"));
        }
    }
    assert!(moved.is_empty(), "a uniform GIF's charge moved: {}", moved.join("; "));
}

/// What `decode_gif`'s own tables add beside its limit (the LZW decoder's
/// code table and the reader's buffers, about 37 KB), stated once for
/// every GIF peak gate here — M100/T100.27, in place of the 1 MiB slack
/// those gates allowed (`a_gifs_peak_is_held_to_its_limit`'s), which was
/// larger than a whole 512² frame.
const GIF_TABLES: usize = 48 << 10;

/// **A GIF's peak is held to its limit whatever the order of its frames** —
/// M100/T100.27 (R-o-shell-1). The charge counted only the frame being
/// read, while `scratch` keeps the capacity of the largest frame read so
/// far and the decoder keeps its index buffer the same way: a full-screen
/// frame and then a 1 × 1 one decoded at the full frame's own smallest
/// limit and held about 1.31× it. Each shape is decoded at its own
/// smallest accepted limit ([`smallest_limit`]) and its peak held to that
/// limit plus [`GIF_TABLES`], printed beside the bound; the uniform shapes
/// are the control. Injection: the current-frame charge restored (red,
/// 1.31×).
#[test]
fn a_gifs_peak_is_held_to_its_limit_in_any_frame_order() {
    const S: u16 = 1024;
    let (f, t) = ((S, S), (1, 1));
    let cases: [(&str, Vec<(u16, u16)>); 7] = [
        ("full", vec![f]),
        ("full, full", vec![f, f]),
        ("full, then 1 tiny", vec![f, t]),
        ("full, then 2 tiny", vec![f, t, t]),
        ("full, then 4 tiny", vec![f, t, t, t, t]),
        ("tiny, then full", vec![t, f]),
        ("alternating", vec![f, t, f, t]),
    ];
    let mut over = Vec::new();
    for (name, sizes) in &cases {
        let bytes = gif_of(S, sizes);
        let limit = smallest_limit(&bytes);
        let (peak, r) = peak_of(|| decode_gif(&bytes, limit).map(|d| d.frames.len()));
        println!(
            "gif {S}², {name}: smallest accepted limit {limit} B, peak {peak} B ({:.3}x; bound the limit + {GIF_TABLES} B)",
            peak as f64 / limit as f64
        );
        assert_eq!(r, Ok(sizes.len()), "setup: {name} did not decode at its own smallest limit");
        if peak > limit + GIF_TABLES {
            over.push(format!("{name}: {peak} B over {limit} + {GIF_TABLES} B ({:.3}x)", peak as f64 / limit as f64));
        }
    }
    assert!(over.is_empty(), "a GIF's peak is over its limit: {}", over.join("; "));
}
