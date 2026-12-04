//! T15.7: dragging within an application.

use fulgurite::{Drag, DragPhase, Event, Point};

fn p(x: f32, y: f32) -> Point {
    Point { x, y }
}

/// **The threshold is what keeps a click a click.**
#[test]
fn a_press_is_not_a_drag_until_it_moves_far_enough() {
    let mut d: Drag<u32> = Drag::default();
    d.press(p(10.0, 10.0), 7);
    assert_eq!(d.phase(), DragPhase::Pending);
    assert_eq!(d.payload(), None, "nothing to drop yet");

    assert!(!d.feed(&Event::PointerMove { x: 12.0, y: 10.0 }), "2 px is a click");
    assert_eq!(d.phase(), DragPhase::Pending);

    assert!(d.feed(&Event::PointerMove { x: 20.0, y: 10.0 }), "10 px is a drag");
    assert_eq!(d.phase(), DragPhase::Active);
    assert_eq!(d.payload(), Some(&7));
}

#[test]
fn a_click_that_never_became_a_drag_drops_nothing() {
    let mut d: Drag<u32> = Drag::default();
    d.press(p(0.0, 0.0), 1);
    d.feed(&Event::PointerMove { x: 1.0, y: 0.0 });
    d.feed(&Event::up(1.0, 0.0));
    assert_eq!(d.take(), None, "a click must not drop anything");
    assert_eq!(d.phase(), DragPhase::Idle);
}

#[test]
fn taking_the_payload_ends_the_drag() {
    let mut d: Drag<&'static str> = Drag::default();
    d.press(p(0.0, 0.0), "row-3");
    d.feed(&Event::PointerMove { x: 40.0, y: 0.0 });
    assert_eq!(d.take(), Some("row-3"));
    assert_eq!(d.phase(), DragPhase::Idle);
    assert_eq!(d.take(), None, "and it cannot be dropped twice");
}

#[test]
fn a_release_ends_the_drag_but_does_not_drop() {
    // The drop is the caller's decision -- only it knows what is under
    // the pointer -- so a release ends the gesture and leaves the
    // choice open for exactly that frame.
    //
    // **And the choice can be taken** (M91/T91.16, R-critic-1): this test
    // asserted `Idle` after the release and never called `take()`, so it
    // could not see that a release left nothing to take. A reorder list
    // that fed the release and then asked `take()` never dropped.
    let mut d: Drag<u32> = Drag::default();
    d.press(p(0.0, 0.0), 5);
    d.feed(&Event::PointerMove { x: 40.0, y: 0.0 });
    assert_eq!(d.payload(), Some(&5), "setup: the drag is not in flight before the release");
    assert!(d.feed(&Event::up(40.0, 0.0)), "the release is worth a repaint");
    println!("after the release: phase {:?}, payload {:?}", d.phase(), d.payload());
    assert_eq!(d.phase(), DragPhase::Ended, "a released drag is Ended until the caller decides");
    assert_eq!(d.payload(), Some(&5), "an Ended drag still shows what it carries");
    let taken = d.take();
    println!("take() after the release: {taken:?} (want Some(5)); phase now {:?}", d.phase());
    assert_eq!(taken, Some(5), "take() after a release found nothing to drop");
    assert_eq!(d.phase(), DragPhase::Idle);
}

/// **An `Ended` nobody took lasts exactly that frame** (M91/T91.16, D6):
/// the next event of any kind makes it `Idle` and drops the payload, and
/// a move after the release neither moves `at` nor asks for a repaint.
/// A `press` or a `cancel` ends it too.
#[test]
fn an_ended_drag_nobody_took_is_idle_after_the_next_event() {
    let ended = || {
        let mut d: Drag<u32> = Drag::default();
        d.press(p(0.0, 0.0), 5);
        d.feed(&Event::PointerMove { x: 40.0, y: 0.0 });
        d.feed(&Event::up(40.0, 0.0));
        assert_eq!(d.phase(), DragPhase::Ended, "setup: the release did not leave the drag Ended");
        d
    };
    let mut d = ended();
    let repaint = d.feed(&Event::PointerMove { x: 90.0, y: 30.0 });
    println!("a move after an untaken release: repaint {repaint} (want false), at {:?} (want (40, 0)), phase {:?}", d.at(), d.phase());
    assert!(!repaint, "a move after the release asked for a repaint");
    assert_eq!(d.at(), p(40.0, 0.0), "a move after the release moved the drag");
    assert_eq!(d.phase(), DragPhase::Idle);
    assert_eq!(d.payload(), None, "the untaken payload outlived its frame");
    assert_eq!(d.take(), None, "the untaken payload could still be dropped");

    let mut d = ended();
    d.feed(&Event::Text { ch: 'a' });
    assert_eq!((d.phase(), d.take()), (DragPhase::Idle, None), "a non-pointer event did not end the frame");

    let mut d = ended();
    assert!(d.cancel(), "cancelling an Ended drag is a change");
    assert_eq!((d.phase(), d.take()), (DragPhase::Idle, None));

    let mut d = ended();
    d.press(p(1.0, 1.0), 9);
    assert_eq!(d.phase(), DragPhase::Pending, "a new press starts a new gesture");
    assert_eq!(d.take(), None, "a new press left the old payload droppable");
}

#[test]
fn cancel_gives_up_from_either_phase() {
    for far in [1.0, 40.0] {
        let mut d: Drag<u32> = Drag::default();
        d.press(p(0.0, 0.0), 1);
        d.feed(&Event::PointerMove { x: far, y: 0.0 });
        assert!(d.cancel());
        assert_eq!(d.phase(), DragPhase::Idle);
        assert_eq!(d.payload(), None);
        assert!(!d.cancel(), "cancelling nothing is not a change");
    }
}

#[test]
fn delta_tracks_the_pointer_for_a_drag_ghost() {
    let mut d: Drag<u32> = Drag::default();
    d.press(p(10.0, 10.0), 1);
    d.feed(&Event::PointerMove { x: 30.0, y: 25.0 });
    assert_eq!(d.delta(), p(20.0, 15.0));
    assert_eq!(d.at(), p(30.0, 25.0));
}

#[test]
fn events_that_are_not_pointer_events_are_ignored() {
    let mut d: Drag<u32> = Drag::default();
    d.press(p(0.0, 0.0), 1);
    assert!(!d.feed(&Event::Text { ch: 'a' }));
    assert_eq!(d.phase(), DragPhase::Pending, "typing does not drag");
}

#[test]
fn the_payload_is_in_the_type_not_boxed() {
    // The gating policy's second mechanism: the payload is a type
    // parameter, so `Drag<()>` costs the phase, two points, the threshold
    // and an empty `Option`, and there is no `Box<dyn Any>` and no
    // allocator anywhere near it. **Absolute as well as relative** since
    // M54/T54.9 (R15-F8): this test was named for "one byte" and asserted
    // `size_of::<Option<()>>() == 1`, a language fact, while `drag.rs` said
    // a `Drag<()>` was one byte. It is 24.
    let unit = core::mem::size_of::<Drag<()>>();
    let big = core::mem::size_of::<Drag<[u8; 64]>>();
    println!("Drag<()> = {unit} B (bound 24); Drag<[u8; 64]> = {big} B");
    assert!(unit < big, "the payload is in the type, so an unused one costs nothing");
    assert!(unit <= 24, "Drag<()> is {unit} B, over its 24 B bound");
    fn assert_copy<T: Copy>() {}
    assert_copy::<Drag<u32>>();
    assert_copy::<DragPhase>();
}

/// **A cancel gives the drag up** — M96/T96.4, R-j-critic-1. `feed` had
/// no arm for `PointerCancel`, so a touch the system took back left the
/// drag `Active` with its payload, and the next tap's release reported a
/// drop and handed the payload over at a point the user never released
/// on. Prints the phase and the payload after the cancel and after the
/// next tap.
// cancel: Drag (scripts/check_pointer_cancel.sh)
#[test]
fn a_cancel_ends_a_drag_and_drops_nothing() {
    let mut d: Drag<u32> = Drag::default();
    d.press(p(0.0, 0.0), 7);
    d.feed(&Event::PointerMove { x: 40.0, y: 0.0 });
    assert_eq!(d.phase(), DragPhase::Active, "setup: the drag is not in flight");
    let changed = d.feed(&Event::PointerCancel { x: 40.0, y: 0.0 });
    println!("after the cancel: phase {:?}, payload {:?}, changed {changed}", d.phase(), d.payload());
    assert_eq!(d.phase(), DragPhase::Idle, "a cancelled drag stayed in flight");
    assert_eq!(d.payload(), None, "a cancelled drag kept its payload");
    assert!(changed, "the cancel of a drag in flight is worth a repaint");
    // The next tap's release.
    let dropped = d.feed(&Event::up(90.0, 90.0));
    let taken = d.take();
    println!("the next tap's release: dropped {dropped}, take {taken:?}");
    assert!(!dropped && taken.is_none(), "the tap after a cancel dropped the cancelled payload");
    // Accept: a cancel of nothing is no change.
    assert!(!d.feed(&Event::PointerCancel { x: 0.0, y: 0.0 }), "a cancel with nothing dragging asked for a repaint");
}

/// **Only the primary button's release ends it** — M96/T96.4,
/// R-j-critic-1's second half, M90/T90.2's rule for a press: a right
/// release in the middle of a left drag ended it. Accept direction: the
/// left release still ends it.
#[test]
fn a_right_release_does_not_end_a_left_drag() {
    let mut d: Drag<u32> = Drag::default();
    d.press(p(0.0, 0.0), 3);
    d.feed(&Event::PointerMove { x: 40.0, y: 0.0 });
    let ended = d.feed(&Event::PointerUp { x: 40.0, y: 0.0, button: fulgurite::PointerButton::Right });
    println!("a right release: ended {ended}, phase {:?}", d.phase());
    assert!(!ended && d.phase() == DragPhase::Active, "a right release ended a left drag");
    assert!(d.feed(&Event::up(40.0, 0.0)), "accept: the left release did not end the drag");
    assert_eq!(d.take(), Some(3), "accept: the ended drag has nothing to drop");
}
