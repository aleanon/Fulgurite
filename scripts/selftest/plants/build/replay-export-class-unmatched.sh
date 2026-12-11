# M100/T100.36, R-o-agent-reload-macros-4, rule 22 (tier: build). The
# compiler holds the family: `session::on_host` maps every `MethodClass`
# to what replay and export do with a recorded step, matched without `_`,
# and both call it. A new class is a compile error there until decided.
CHECK='cargo check -q -p fulgurite-agent'
EXPECT='`Some\(MethodClass::Planted\)` not covered'
plant() {
    replace crates/fulgurite-agent/src/lib.rs '    WindowStep,
}' '    WindowStep,
    Planted,
}'
}
