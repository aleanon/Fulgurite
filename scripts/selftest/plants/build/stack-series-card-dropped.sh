# M100/T100.18 (R-o-embedded-docs-goals-1): fwq's series list was written
# by hand, and the two containers it lacked were the two priced wrong. The
# index finds every hand-written `impl Widget` whose `STACK` names another
# type's, and asks for a `series!` or a `// stack series:` reason. Dropping
# `Card`'s series must be named.
CHECK='cargo test -q -p fulgurite-source-index --test stack_series'
EXPECT='`Card` is a container \(its `STACK` names \["W"\]\) and fixtures/embedded/src/bin/fwq.rs has no `series!\("Card", ..\)`'
plant() {
    replace fixtures/embedded/src/bin/fwq.rs '    series!("Card", 1, card);
' ''
}
