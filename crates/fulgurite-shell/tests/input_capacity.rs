//! **The host's input queue is as large as the program makes it** —
//! M92/T92.99 (R-g-close-20, the half T92.91 left open).
//!
//! T92.36 made the deferred tables' capacities the application's and
//! T92.91 the request queue's, and took the default off
//! `InputQueue<CAP>`. The std host's own queue stayed a constant: 64, in
//! the shell's driver alias. An application that is fed bursts (a
//! barcode scanner, a replayed session, an agent typing a page) lost the
//! tail of each and could only count what it lost.
//!
//! The burst here is 200 key presses between two pumps. Keys neither
//! merge nor evict, so what does not fit is refused and counted.

use fulgurite::prelude::*;
use fulgurite::{Event, Key};
use fulgurite_shell::program::application;
use fulgurite_shell::Host;
use fulgurite_widgets::prelude::*;

#[derive(StaticTree, Default)]
#[widget(column, spacing = 0.0)]
struct Ui {
    a: Label,
}

#[derive(DeriveApp, Default)]
struct App {
    #[tree]
    ui: Ui,
}

const BURST: usize = 200;

fn burst(h: &mut Host<App>) -> u32 {
    let before = h.dropped_inputs();
    for k in 0..BURST {
        h.post(Event::Key { key: Key::Char((b'a' + (k % 26) as u8) as char), down: true });
    }
    let lost = h.dropped_inputs() - before;
    h.pump();
    lost
}

#[test]
fn a_program_sizes_its_hosts_input_queue() {
    // Unset: 64, the figure the constant had.
    let mut h: Host<App> = application(App::default).host();
    let lost = burst(&mut h);
    println!("unset: capacity {} (want 64), a burst of {BURST} lost {lost} (want {})", h.input_capacity(), BURST - 64);
    assert_eq!((h.input_capacity(), lost as usize), (64, BURST - 64));

    // The program asks for 256: the burst fits.
    let mut h: Host<App> = application(App::default).input_queue(256).host();
    let lost = burst(&mut h);
    println!("input_queue(256): capacity {} (want 256), a burst of {BURST} lost {lost} (want 0)", h.input_capacity());
    assert_eq!(h.input_capacity(), 256, "the program's capacity did not reach its host");
    assert_eq!(lost, 0, "a burst of {BURST} did not fit a queue of 256");

    // And a small one: a kiosk that wants 16 slots gets 16.
    let mut h: Host<App> = application(App::default).input_queue(16).host();
    let lost = burst(&mut h);
    println!("input_queue(16): capacity {} (want 16), lost {lost} (want {})", h.input_capacity(), BURST - 16);
    assert_eq!((h.input_capacity(), lost as usize), (16, BURST - 16));
}

/// Resizing keeps what is queued, in order, and the count of what was
/// lost before; shrinking below what is queued refuses the newest and
/// counts them.
#[test]
fn resizing_keeps_the_queued_events_and_the_count() {
    let mut h: Host<App> = Host::new(App::default(), 100, 100);
    for k in 0..70u8 {
        h.post(Event::Key { key: Key::Char((b'a' + k % 26) as char), down: true });
    }
    assert_eq!((h.dropped_inputs(), h.input_room()), (6, 0), "setup: 70 keys into 64 slots");

    h.set_input_capacity(128);
    println!("64 -> 128 with 64 queued: room {} (want 64), dropped {} (want 6)", h.input_room(), h.dropped_inputs());
    assert_eq!((h.input_capacity(), h.input_room(), h.dropped_inputs()), (128, 64, 6));

    h.set_input_capacity(10);
    println!("128 -> 10 with 64 queued: room {} (want 0), dropped {} (want 60)", h.input_room(), h.dropped_inputs());
    assert_eq!((h.input_capacity(), h.input_room(), h.dropped_inputs()), (10, 0, 60));
}
