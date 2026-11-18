# M92/T92.31 (P-kill-5, P-show-9): the deferred-work tables moved out of
# `fulgurite::spawn`, and a pattern that still named that module would
# print "0 task symbols (bound 0)" for a firmware that links a timer. The
# count is by type now: a timer used by the bind-only firmware, which
# declares none, must fire it by name.
CHECK='./scripts/check_text.sh'
EXPECT='firmware_bind: [1-9][0-9]* deferred-work symbols linked'
plant() {
    replace fixtures/embedded/src/bin/firmware_bind.rs \
        '    SINK.store(folded, Ordering::Relaxed);' \
        '    let mut timers: fulgurite::deferred::Timers<1> = fulgurite::deferred::Timers::new();
    let mut outbox: fulgurite::deferred::Outbox<1> = fulgurite::deferred::Outbox::new();
    timers.every(1, 0, core::hint::black_box(120.0));
    let done = timers.advance(core::hint::black_box(500.0), &mut outbox);
    SINK.store(folded ^ done.delivered as u32 ^ outbox.len() as u32, Ordering::Relaxed);'
}
