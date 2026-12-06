//! `panic-app <site>`: arm one site and drive the frames that reach it,
//! headless. Exits 0 if nothing panicked. M36/T36.0.
use fulgurite::spawn::Immediate;
use fulgurite_shell::Host;
use panic_app::build;

fn main() {
    // `--window`: the guarded window, driven over the agent (M36/T36.3).
    #[cfg(feature = "window")]
    if std::env::args().nth(1).as_deref() == Some("--window") {
        use fulgurite_winit::{application, Run};
        // The endpoint is `FULGURITE_AGENT_ADDR`, read by the window (M48/T48.11).
        // M90/T90.6: a tray, so the window asks its `enabled` after every
        // frame (site 12); 540 px wide since then, so the twelfth arm button
        // is laid out inside the window (site 11's was not at 420 px), and
        // 600 since M98/T98.4's thirteenth.
        let program = application(panic_app::build_window).title("panic-app").size(600, 220).tray(panic_app::TRAY);
        // M55/T55.4: the strategy is this application's choice.
        #[cfg(feature = "everything")]
        let program = program.invalidation::<fulgurite::Everything>();
        // The window has said why on stderr: only a build without the
        // window crate's `software` feature can fail to open (M92/T92.22).
        if program.run().is_err() {
            std::process::exit(1);
        }
        return;
    }
    let site: u8 = std::env::args().nth(1).and_then(|s| s.parse().ok()).unwrap_or(0);
    let mut h: Host<panic_app::Fx> = Host::new(build(), 300, 200);
    h.set_spawner(Box::new(Immediate));
    h.set_tray(panic_app::TRAY);
    h.pump();
    h.pump();
    h.app.armed = site;
    let i = fulgurite::style::index_of_wid(<panic_app::Ui as fulgurite::Widget>::SUB_TABLE, panic_app::target(site))
        .unwrap();
    let s = h.states[i];
    let (x, y) = (s.pos.x + s.size.w / 2.0, s.pos.y + s.size.h / 2.0);
    // Site 13's pointer moves onto the bomb, which arms its hover intent.
    h.post(fulgurite::Event::PointerMove { x, y });
    h.click(x, y);
    for _ in 0..3 {
        h.tick(16.0);
        h.pump();
        // What a window asks after each frame (M80/T80.5): site 8; its
        // next deadline (M84/T84.3): site 9; and the store the renderer
        // reads (M84/T84.6): site 10.
        let _ = h.caret_rect();
        let _ = h.next_deadline_ms();
        let _ = fulgurite::event::App::images(&h.app).is_some();
        // And the requests a window answers after a frame (M88/T88.3):
        // site 11.
        for o in h.take_requests() {
            h.answer(o.request.tag().expect("every request here carries a tag"), fulgurite::request::Answer::Refused(fulgurite::request::Refusal::Unsupported));
        }
        // And the tray's enabled entries (M90/T90.6): site 12.
        let _ = h.tray_enabled();
        // And the pointer's shape over the bomb, once it has rested there
        // (M98/T98.4): site 13.
        h.rest_now();
        let _ = h.cursor();
    }
    println!("no panic");
}
