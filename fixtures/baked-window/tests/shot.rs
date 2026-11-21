//! **The window draws the baked face, with no font library linked** —
//! M92/T92.26 (R-g-gpu-11).
//!
//! The binary is the window crate without its `fonts`. Its shot
//! (`FULGURITE_SHOT`, the window's own headless frame, built from the
//! program the window runs and the fonts object the window would lend) is
//! compared with the same program drawn here by the shell's canvas over
//! the baked face: 0 bytes may differ. And with the block stand-in, which
//! is what a window with no lender and no `fonts` draws: that must differ,
//! or the comparison could not tell a face from blocks.
//!
//! *Injection:* the window ignoring the program's lender (`fonts_for`
//! answering the default) draws the stand-in, and the first assertion
//! fires.
use fulgurite::display::Color;
use fulgurite_shell::fonts::Fonts;
use fulgurite_shell::software::Canvas;

fn headless(fonts: Option<&dyn Fonts>) -> Vec<u8> {
    let (w, h) = baked_window::SIZE;
    let mut host = baked_window::program().host::<fulgurite_winit::DefaultRetain, fulgurite_winit::DefaultInval>();
    let mut canvas = match fonts {
        Some(f) => Canvas::with_font(w, h, f),
        None => Canvas::new(w, h),
    };
    let mut measure: Box<dyn fulgurite::TextMeasure> = match fonts {
        Some(f) => f.measurer(1.0),
        None => Box::new(fulgurite::cx::BlockMetrics),
    };
    for _ in 0..2 {
        host.pump_with(&mut *measure);
    }
    canvas.clear(host.page().unwrap_or(Color(255, 255, 255, 255)));
    host.render(&mut canvas);
    canvas.to_ppm()
}

#[test]
fn the_window_without_fonts_draws_the_baked_face() {
    let dir = std::env::temp_dir().join(format!("baked-window-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("shot.ppm");
    let out = std::process::Command::new(env!("CARGO_BIN_EXE_baked-window"))
        .env("FULGURITE_SHOT", &path)
        .output()
        .expect("run the window's shot");
    assert!(out.status.success(), "the shot failed: {}", String::from_utf8_lossy(&out.stderr));
    let shot = std::fs::read(&path).expect("the shot wrote no frame");
    let baked = headless(Some(&*baked_window::fonts()));
    let blocks = headless(None);
    let differ = |a: &[u8], b: &[u8]| a.iter().zip(b).filter(|(x, y)| x != y).count() + a.len().abs_diff(b.len());
    let ink = baked.iter().filter(|&&b| b < 128).count();
    println!(
        "shot {} B: {} bytes differ from the baked face's frame (bound 0), {} from the block stand-in's (want > 0); \
         {ink} dark bytes in the baked frame",
        shot.len(),
        differ(&shot, &baked),
        differ(&shot, &blocks)
    );
    assert!(ink > 0, "setup: the baked frame drew no text");
    assert!(differ(&baked, &blocks) > 0, "setup: the baked face and the stand-in drew the same frame");
    assert_eq!(differ(&shot, &baked), 0, "the window's frame is not the baked face's");
    let _ = std::fs::remove_dir_all(&dir);
}
