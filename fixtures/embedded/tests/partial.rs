//! **Partial update on a panel with no framebuffer** — M92/T92.43
//! (R-g-emb-4, R-g-close-16; `docs/results-embedded.md`, "Partial update,
//! assembled").
//!
//! `embedded::Partial::update` lays the device tree out, walks it once
//! into nothing under `Scaled(Recording(_, Streaming))` to learn what
//! changed, and once per band of each damaged region into a line buffer
//! of RGB565, sending only those rows. Here the panel's own memory is a
//! host array of all 76,800 pixels, written by what was sent and nothing
//! else, and after every step it must equal the frame painted whole.

use embedded::{partial_run, Partial, Sent, BAND_ROWS, PARTIAL_SLOTS, PARTIAL_STEPS, SURFACE};
use fulgurite_device::Rgb565;

const W: usize = SURFACE.0 as usize;
const H: usize = SURFACE.1 as usize;

fn write(gram: &mut [Rgb565], x: u32, y: u32, px: &[Rgb565]) {
    let at = y as usize * W + x as usize;
    gram[at..at + px.len()].copy_from_slice(px);
}

/// The frame `p` is on, painted whole into a buffer of the panel.
fn whole(p: &Partial) -> Vec<Rgb565> {
    let mut all = vec![Rgb565(0); W * H];
    let mut out = vec![Rgb565(0); W * H];
    p.repaint(&mut all, &mut |x, y, px| write(&mut out, x, y, px));
    out
}

fn differ(a: &[Rgb565], b: &[Rgb565]) -> usize {
    a.iter().zip(b).filter(|(a, b)| a != b).count()
}

/// After every step of the session the panel's memory, written only by
/// what was sent, is the frame painted whole; the label change sends at
/// most 10% of the panel; and the setup happened: the first frame was the
/// whole panel, the label change moved pixels, and the still frame sent
/// nothing.
///
/// *Injection:* `Partial::update` sends no band for a region that is not
/// the whole panel — "after the label change the panel is not the frame
/// painted whole: 93 px differ".
#[test]
fn the_panel_is_the_frame_after_every_partial_update() {
    let mut gram = vec![Rgb565(0x1234); W * H];
    let mut p = Partial::default();
    let mut line = vec![Rgb565(0); W * BAND_ROWS as usize];
    let panel = (W * H) as u32;
    let bound = panel / 10;
    p.start();
    let mut steps = [Sent::default(); 4];
    for (k, name) in PARTIAL_STEPS.iter().enumerate() {
        match k {
            1 => p.count(1),
            2 => p.caret(true),
            _ => {}
        }
        let before = gram.clone();
        steps[k] = p.update(&mut line, &mut |x, y, px| write(&mut gram, x, y, px));
        let moved = differ(&before, &gram);
        let stale = differ(&gram, &whole(&p));
        println!("{name}: {:?}, {moved} px changed on the panel, {stale} px differ from the frame painted whole", steps[k]);
        assert_eq!(stale, 0, "after the {name} the panel is not the frame painted whole: {stale} px differ");
        if k == 1 {
            assert!(moved > 0, "setup: the label change moved no pixel on the panel");
        }
    }
    let [first, label, caret, still] = steps;
    assert_eq!((first.damage, first.px, first.bands), (2, panel, SURFACE.1 / BAND_ROWS), "setup: the first frame is the whole panel");
    assert_eq!((still.damage, still.px, still.bands), (0, 0, 0), "a frame in which nothing changed sent pixels");
    assert_eq!((label.damage, label.regions), (1, 1), "the label change was not one region: {label:?}");
    println!("label change: {} px sent in {} bands, bound {bound} (10% of {panel})", label.px, label.bands);
    assert!(label.px <= bound, "the label change sent {} px, over 10% of the panel ({bound})", label.px);
    // The caret: a command more, which `Streaming` answered with `All`
    // until M92/T92.66 (R-g-close-48): 76,800 px for 19 px of caret. It
    // compares position by position now, and is held to the label's bound.
    println!("caret toggle: damage {}, {} px sent of {panel} in {} bands, bound {bound} (10%)", caret.damage, caret.px, caret.bands);
    assert_eq!(caret.damage, 1, "the caret's frame was not a set of regions: {caret:?}");
    assert!(caret.px <= bound, "the caret toggle sent {} px, over 10% of the panel ({bound})", caret.px);
    // Retention's slots hold the busiest frame, or it answers `All`.
    let busiest = steps.iter().map(|s| s.cmds).max().unwrap();
    println!("busiest frame {busiest} commands, {PARTIAL_SLOTS} slots");
    assert_eq!(busiest as usize, PARTIAL_SLOTS, "PARTIAL_SLOTS is not the busiest frame's {busiest}: re-size it");
    // And `partial_run`, which `fwq` runs under qemu, is this session.
    let run = partial_run();
    for k in 0..6 {
        println!("{}", run.line(k));
    }
    assert_eq!(run.steps, steps, "partial_run is not the session this test steps through");
    assert_eq!((run.full.px, run.full.bands), (panel, SURFACE.1 / BAND_ROWS));
}
