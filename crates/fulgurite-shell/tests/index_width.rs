//! **Pixel-index arithmetic that wraps** — M92/T92.48 (R-g-robust-7).
//!
//! A byte length is `w × h × 4`. Computed in `usize` it wraps on a 32-bit
//! target at 2³⁰ pixels, and computed in `u32`, as the canvas's
//! constructor did, it wraps on every target. A wrapped length is a small
//! number that passes a length check, so the store held an image of
//! 65,536 × 65,536 with no bytes, and the rasteriser's guard let a short
//! slice through to be indexed.
//!
//! `just index32` runs this on `i686-unknown-linux-musl`, in debug and in
//! release, and counts the `usize 32 bits` lines: the wraps in `usize`
//! exist only there, and a 64-bit run of the same tests is green whether
//! or not the checks are present. The lines are printed so the recipe can
//! tell which machine answered.
//!
//! **A canvas is at most `u32::MAX` bytes**, on every target: that is
//! what makes the raster's own `u32` index products
//! (`(row * width + x) * 4`) unable to wrap, so the constructor refuses
//! by name rather than each product being widened.

use fulgurite::display::{Color, DisplayList, ImageId, ImageSource, Scene};
use fulgurite::Renderer;
use fulgurite_shell::image::ImageStore;
use fulgurite_shell::software::Canvas;

const WHITE: Color = Color(255, 255, 255, 255);

fn bits() -> u32 {
    let b = usize::BITS;
    println!("usize {b} bits");
    b
}

/// 65,536 × 65,536 × 4 is 2³⁴: 0 in a 32-bit `usize`, which is the length
/// of an empty frame.
///
/// *Injection:* `ImageStore::insert` and `replace` multiply without
/// `checked_mul`. On a 32-bit `usize` both then accept: "the store holds
/// a 65536 x 65536 image of 0 bytes".
#[test]
fn the_image_store_refuses_a_size_whose_byte_length_wraps() {
    let b = bits();
    let mut store = ImageStore::new();
    let id = ImageId(1);
    let took = store.insert(id, 65_536, 65_536, vec![vec![]]);
    println!("insert(65536, 65536, one frame of 0 bytes) -> {took:?} on a {b}-bit usize (want None)");
    assert!(took.is_none(), "the store holds a 65536 x 65536 image of 0 bytes");
    assert!(store.is_empty(), "setup: a refused insert stores nothing");
    let version = store.replace(id, 65_536, 65_536, &[]);
    println!("replace(65536, 65536, 0 bytes) -> {version:?} (want None)");
    assert!(version.is_none(), "the store replaced an image with a 65536 x 65536 one of 0 bytes");
    // The gate accepts good input: the same call with a size that fits.
    assert_eq!(store.insert(id, 2, 2, vec![vec![0; 16]]), Some(0), "a 2 x 2 image of 16 bytes was refused");
    assert_eq!(store.replace(id, 2, 2, &[7; 16]), Some(1), "a 2 x 2 replacement was refused");
}

/// An image source that answers a size and four bytes.
struct Short(u32, u32);

impl ImageSource for Short {
    fn image(&self, _id: ImageId, _frame: u32) -> Option<(u32, u32, &[u8])> {
        Some((self.0, self.1, &[200, 10, 10, 255]))
    }
}

/// The rasteriser's own guard: a source may answer any size with any
/// slice, and a slice shorter than `w × h × 4` draws nothing. On a 32-bit
/// `usize` the product wrapped to 0, four bytes were "enough", and the
/// first sample past the slice panicked.
///
/// *Injection:* the guard in `Surface::render`'s `Cmd::Image` arm
/// multiplies without `checked_mul`: on 32 bits the draw panics, "range
/// end index … out of range for slice of length 4".
#[test]
fn a_short_image_draws_nothing_at_a_size_whose_byte_length_wraps() {
    bits();
    let mut l = DisplayList::new();
    l.image([0.0, 0.0, 8.0, 8.0], ImageId(1), WHITE, 0);
    let src = Short(65_536, 65_536);
    let mut c = Canvas::new(8, 8);
    c.clear(WHITE);
    c.render_scene(Scene { images: Some(&src), ..Scene::whole(&l, 8, 8) });
    let ink = c.pixels.chunks_exact(4).filter(|p| p[..3] != [255, 255, 255]).count();
    println!("a 65536 x 65536 image of 4 bytes drew {ink} px (bound 0)");
    assert_eq!(ink, 0, "a short image was sampled");
    // And a whole image is drawn: the guard does not refuse everything.
    let mut c = Canvas::new(8, 8);
    c.clear(WHITE);
    c.render_scene(Scene { images: Some(&Short(1, 1)), ..Scene::whole(&l, 8, 8) });
    let ink = c.pixels.chunks_exact(4).filter(|p| p[..3] == [200, 10, 10]).count();
    assert_eq!(ink, 64, "setup: a 1 x 1 image stretched over 8 x 8 was to fill it");
}

/// An image past 2³⁰ pixels, which only a 64-bit target can hold.
#[cfg(target_pointer_width = "64")]
struct Huge(u32, u32, Vec<u8>);

#[cfg(target_pointer_width = "64")]
impl ImageSource for Huge {
    fn image(&self, _id: ImageId, _frame: u32) -> Option<(u32, u32, &[u8])> {
        Some((self.0, self.1, &self.2))
    }
}

/// The sample's offset is `(v × iw + u) × 4`, and it was computed in
/// `u32`: past 2³⁰ pixels it wrapped, so the last rows of a very large
/// image were drawn from its first ones (release) or took the frame down
/// (debug). The image here is 65,536 × 16,385, one row past the wrap,
/// zeroed and so never resident but for the page its last pixel is on;
/// it is drawn 1:1 with its bottom right corner on a 2 × 2 canvas.
///
/// *Injection:* `blit_image` computes the offset as
/// `((v as u32 * iw + u as u32) * 4) as usize`. Debug: "attempt to
/// multiply with overflow". Release: 0 of 1 marked pixels drawn.
#[cfg(target_pointer_width = "64")]
#[test]
fn the_last_pixel_of_an_image_past_a_gigapixel_is_its_own() {
    let (iw, ih) = (65_536u32, 16_385u32);
    let n = iw as usize * ih as usize * 4;
    let mut px = vec![0u8; n];
    px[n - 4..].copy_from_slice(&[10, 200, 10, 255]);
    let src = Huge(iw, ih, px);
    let mut l = DisplayList::new();
    l.image([2.0 - iw as f32, 2.0 - ih as f32, 2.0, 2.0], ImageId(1), WHITE, 0);
    let mut c = Canvas::new(2, 2);
    c.clear(WHITE);
    c.render_scene(Scene { images: Some(&src), ..Scene::whole(&l, 2, 2) });
    let marked = c.pixels.chunks_exact(4).filter(|p| p[..3] == [10, 200, 10]).count();
    println!("{iw} x {ih} ({n} bytes): the last pixel's offset is {} (u32::MAX is {}); {marked} of 1 marked pixels drawn", n - 4, u32::MAX);
    assert!(n - 4 > u32::MAX as usize, "setup: the last offset was to be past u32");
    assert_eq!(&c.pixels[12..15], &[10, 200, 10], "the image's last pixel was not drawn at the canvas's");
    assert_eq!(marked, 1, "the marked pixel was drawn {marked} times");
}

/// 65,536 × 16,384 × 4 is 2³²: 0 in `u32`, which is how the constructor
/// multiplied. In release that was a canvas of 65,536 × 16,384 with no
/// pixels, on every target; in debug, an arithmetic overflow with no
/// name. Refused by name, before anything is allocated.
///
/// *Injection:* `Canvas::new` computes `(width * height * 4) as usize`
/// again. In release the test fails "did not panic"; in debug it panics
/// with "attempt to multiply with overflow", which is not the message.
#[test]
#[should_panic(expected = "over the 4,294,967,295 bytes a canvas can index")]
fn a_canvas_whose_byte_length_wraps_is_refused_by_name() {
    bits();
    let c = Canvas::new(65_536, 16_384);
    println!("Canvas::new(65536, 16384) holds {} bytes", c.pixels.len());
}

/// `resize` multiplied in `usize`: 32,768 × 32,768 × 4 is 2³², 0 on a
/// 32-bit target, where the canvas kept its new size and no pixels. The
/// same refusal, and the canvas is left as it was.
///
/// *Injection:* `Canvas::resize` computes its length unchecked. On 32
/// bits the test fails "did not panic"; on 64 it would allocate 4 GiB,
/// which is why the bound is the canvas's and not the target's.
#[test]
#[should_panic(expected = "over the 4,294,967,295 bytes a canvas can index")]
fn a_resize_whose_byte_length_wraps_is_refused_by_name() {
    bits();
    let mut c = Canvas::new(4, 4);
    c.resize(32_768, 32_768);
    println!("resize(32768, 32768) holds {} bytes", c.pixels.len());
}

/// The largest canvas is not refused: the bound is `u32::MAX` bytes, and
/// the check is on the product, not on a side. (Nothing is allocated
/// here: the length is asked, not the canvas.)
#[test]
fn a_canvas_that_fits_is_not_refused() {
    assert_eq!(Canvas::byte_len(3840, 2160), Some(33_177_600));
    assert_eq!(Canvas::byte_len(65_535, 16_384), Some(4_294_901_760), "the largest size under the bound was refused");
    assert_eq!(Canvas::byte_len(65_536, 16_384), None);
    assert_eq!(Canvas::byte_len(u32::MAX, u32::MAX), None);
    assert_eq!(Canvas::byte_len(0, 9), Some(0));
}
