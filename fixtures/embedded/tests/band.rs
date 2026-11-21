//! **The interactive tree, as pixels, with no allocator** — M92/T92.41
//! (`docs/seams-decision.md` §6).
//!
//! `embedded::band_run` paints the fixture's device tree through
//! `fulgurite-device` into an 8-row line buffer of RGB565, thirty times.
//! This package asks the core and the device crate for no feature, so
//! `cargo test -p embedded` builds both without `std` and without
//! `alloc` (`just thumb` runs it), and `fwq` runs the same function
//! under qemu, where `scripts/check_stack.sh` holds its fold equal to
//! the host's.

use embedded::{band_frame, band_run, BandRun, BAND_ROWS, SURFACE};
use fulgurite_device::Rgb565;

/// A frame is thirty bands, the whole panel, with ink in it, and nothing
/// the canvas could not draw.
///
/// *Injection:* `band_walk` gives each 8-row band a `y0` one row low:
/// "thirty bands are not the frame one band draws". The count of inked
/// pixels stays what it was, every band being off alike, which is why the
/// fold is what is compared. *And, for the labels:* `Band::run_baked`
/// returns before placing: "only 0 px of the frame are the labels'".
#[test]
fn the_device_tree_is_painted_band_by_band() {
    let run = band_run();
    println!("{run}");
    assert_eq!(run.bands, SURFACE.1 / BAND_ROWS);
    assert_eq!(run.px, SURFACE.0 * SURFACE.1, "the whole panel is sent");
    assert!(run.inked > 2000, "setup: only {} px were inked", run.inked);
    // The labels are drawn (M92/T92.42): the frame inks pixels that the
    // same frame with no text painter does not.
    assert!(run.text > 300, "only {} px of the frame are the labels': the baked face did not draw", run.text);
    assert_eq!(run.uncarried, 0, "the fixture's tree uses a command this build of the canvas does not carry");
    // The frame as one band of every row: the same pixels in the same
    // order, so the same fold. A band that drew at the wrong rows, or
    // depended on its height, would not agree.
    let whole = one_band();
    println!("{whole}");
    assert_eq!((run.rows, whole.rows), (BAND_ROWS, SURFACE.1));
    assert_eq!((run.fold, run.inked), (whole.fold, whole.inked), "thirty bands are not the frame one band draws");
}

/// The same frame painted once into a buffer of the whole panel: a host
/// can afford 150 KB, which is the point of the comparison and not
/// something a device does.
fn one_band() -> BandRun {
    let mut all = vec![Rgb565(0); (SURFACE.0 * SURFACE.1) as usize];
    let run = band_frame(&mut all);
    assert_eq!(run.bands, 1, "setup: the whole panel is one band");
    run
}

/// **The driver's second sink** (rule 4; `docs/seams-decision.md` §6).
/// One frame through `fulgurite::driver::Driver` into the sink this
/// fixture's host always used, the checksum; then `Driver::replay` of
/// that frame into a band, thirty times, eight rows each, and once into
/// the whole panel. The device canvas is a `Painter`, which is all a
/// replay asks, and the two must be one frame.
///
/// *Injection:* `Band::new` puts every band but the first a row low:
/// "a replay into thirty bands is not the frame a replay into one
/// draws". (Two weaker injections stayed green and were not the test's
/// fault: this tree has no container that culls on `clip_bounds`, and
/// one column dropped from the band at row 16 changes nothing where that
/// band holds only the page.)
#[test]
fn the_drivers_replay_paints_bands() {
    use embedded::{Checksum, Device, BAND_PAGE, DEVICE_NODES};
    use fulgurite::driver::Parts;
    use fulgurite::event::InputState;
    use fulgurite::{pass, NodeState, Style};
    use fulgurite_device::Band;

    let mut dev = Device::new();
    let mut st = [NodeState::default(); DEVICE_NODES];
    let mut sty = [Style::default(); DEVICE_NODES];
    let mut out = Checksum::default();
    let mut input = InputState::default();
    let mut drv = embedded::DeviceDriver::default();
    let mut hooks: embedded::Quiet<Checksum> = Default::default();
    let mut face = embedded::face::FACE;
    let mut palette = fulgurite::style::Palette::LIGHT;
    pass::default_styles_into(&dev.ui, &mut sty);
    macro_rules! parts {
        () => {
            Parts {
                app: &mut dev,
                styles: &mut sty,
                states: &mut st,
                input: &mut input,
                palette: &mut palette,
                size: SURFACE,
                scale: 1.0,
                insets: [0; 4],
            }
        };
    }
    drv.frame(parts!(), &mut hooks, 0.0, &mut face, &mut out);
    assert!(out.cmds > 10, "setup: the driver's frame painted {} commands into its first sink", out.cmds);

    let mut folds = [(0u64, 0u32); 2];
    for (k, rows) in [BAND_ROWS, SURFACE.1].into_iter().enumerate() {
        let mut line = vec![Rgb565(0); (SURFACE.0 * rows) as usize];
        let (mut fold, mut inked) = (0xCBF2_9CE4_8422_2325u64, 0u32);
        let page = <Rgb565 as fulgurite_device::Pixel>::from_rgb(BAND_PAGE.0, BAND_PAGE.1, BAND_PAGE.2);
        let mut y0 = 0;
        while y0 < SURFACE.1 {
            let mut band = Band::baked(&mut line, SURFACE.0, y0, embedded::face::FACE);
            band.clear(BAND_PAGE);
            drv.replay(parts!(), &mut band);
            assert_eq!(band.uncarried(), 0);
            for p in &line {
                for b in p.0.to_le_bytes() {
                    fold = (fold ^ b as u64).wrapping_mul(0x0000_0100_0000_01B3);
                }
                inked += u32::from(*p != page);
            }
            y0 += rows;
        }
        folds[k] = (fold, inked);
    }
    let direct = band_run();
    println!(
        "the driver's frame: {} commands into the checksum; replayed into bands of {BAND_ROWS} rows: fold {:#018x}, {} inked; into one band: fold {:#018x}, {} inked; `pass::paint` into bands: fold {:#018x}, {} inked",
        out.cmds, folds[0].0, folds[0].1, folds[1].0, folds[1].1, direct.fold, direct.inked
    );
    assert!(folds[1].1 > 2000, "setup: the replay inked {} px", folds[1].1);
    assert_eq!(folds[0], folds[1], "a replay into thirty bands is not the frame a replay into one draws");
}
