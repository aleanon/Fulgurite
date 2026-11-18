# M92/T92.31: the timer firmware exists to price a timer and its delivery
# path, so its names build must hold at least one deferred-work symbol
# before its .text is read (the Toggle check's rule). With the session
# replaced by one frame it is a smaller, greener number and no timer.
CHECK='./scripts/check_text.sh'
EXPECT='firmware_timer: 0 deferred-work symbols in the release build, expected at least 1'
plant() {
    replace fixtures/embedded/src/bin/firmware_timer.rs \
        '    let run = clock_session(&mut clock, &mut st, &sty, &mut out, black_box(TICK_MS), black_box(3000.0));' \
        '    embedded::frame_changed(&mut clock.ui, &mut st, &sty, fulgurite::invalidate::Changed::ALL, &mut out);
    let run = embedded::ClockRun { hash: out.hash, ticks: black_box(0), ..Default::default() };'
}
