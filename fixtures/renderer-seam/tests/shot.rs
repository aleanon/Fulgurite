//! **A shot is the window's frame when a program names its renderer** —
//! R-g-close-40, fixed by M92/T92.56.
//!
//! `FULGURITE_SHOT` draws one headless frame from the program's `host()`
//! and exits. It drew with the shell's canvas whatever renderer the
//! program named (`Program::renderer_with`), so a program drawn by its own
//! renderer got a shot of a frame its window never shows. Here the
//! fixture's binary, whose program is drawn by a `Flat`, is run with the
//! variable set, and its file is held to `renderer_seam::headless`, the
//! same frame drawn whole by a `Flat`. Both read the program's font source
//! the same way, so they agree with a face or without one.
//!
//! *Injection:* the shot handed no factory (`renderer.as_mut()` replaced
//! by `None` in the window crate's `start`): the canvas draws, and the
//! file differs from the renderer's frame by the pixels the two
//! renderers draw differently.

use std::process::Command;

#[test]
fn a_shot_draws_with_the_programs_renderer() {
    let dir = std::env::temp_dir().join(format!("renderer-seam-shot-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("a temporary directory");
    let path = dir.join("frame.ppm");
    let out = Command::new(env!("CARGO_BIN_EXE_renderer-seam"))
        .env("FULGURITE_SHOT", &path)
        .env_remove("FULGURITE_AGENT_ADDR")
        .output()
        .expect("run the fixture's binary");
    assert!(out.status.success(), "the shot exited {:?}: {}", out.status, String::from_utf8_lossy(&out.stderr));
    let file = std::fs::read(&path).expect("the shot wrote no file");
    let (w, h, rgba) = renderer_seam::headless(0);
    let header = format!("P6\n{w} {h}\n255\n");
    assert!(file.starts_with(header.as_bytes()), "setup: the shot is not a {w} x {h} PPM");
    let shot = &file[header.len()..];
    let want: Vec<u8> = rgba.chunks_exact(4).flat_map(|p| p[..3].to_vec()).collect();
    assert_eq!(shot.len(), want.len(), "setup: the shot and the frame differ in size");
    let differ = shot.chunks_exact(3).zip(want.chunks_exact(3)).filter(|(a, b)| a != b).count();
    println!("FULGURITE_SHOT against the program's renderer drawn whole: {differ} of {} px differ (bound 0)", w * h);
    let _ = std::fs::remove_dir_all(&dir);
    assert_eq!(differ, 0, "the shot is not the frame the program's renderer draws: {differ} px differ");
}
