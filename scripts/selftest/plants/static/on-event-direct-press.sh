# M57/D2: a widget test that hands on_event a press and never pumps,
# with no `// on_event only:` reason, tests the arm and not the pass --
# the shape that hid A4, A7, A13 and the first Hover test.
# (M91/T91.53, R-scripts-gates-9.)
CHECK='./scripts/check_on_event_tests.sh'
EXPECT='planted_on_event\.rs: calls on_event with a press or key and never pumps'
plant() {
    write crates/fulgurite-widgets/tests/planted_on_event.rs \
        '#[test] fn planted() { let _ = "w.on_event(Event::PointerDown { x: 0.0, y: 0.0 })"; }'
}
