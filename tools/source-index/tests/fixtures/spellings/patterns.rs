// R7 §3 A: a release named inside a tuple, an `Option` and `matches!`.
fn feed_tuple(ev: Option<&Event>, down: bool) -> bool {
    match (ev, down) {
        (Some(Event::PointerUp { x, y, button: _ }), true) => x > y,
        _ => false,
    }
}

fn feed_option(ev: Option<&Event>) -> bool {
    if let Some(Event::PointerUp { .. }) = ev {
        return true;
    }
    false
}

fn on_event_matches(ev: &Event) -> bool {
    matches!(ev, Event::PointerUp { .. })
}

impl Driver {
    fn asserted(&mut self) {
        assert!(self.dispatch_now(p, ev, consumed), "a call inside a macro");
    }
}
