# M96/T96.2 (R-j-widgets-1), moved to the index by M98/T98.9 (tier:
# build): every type with a widget slot has a case pressing a probe in
# each slot. PaneGrid had none, and routed no handler. Dropping its
# case's marker must be named.
CHECK='cargo test -q -p fulgurite-source-index --test containers'
EXPECT='`PaneGrid` takes a widget slot and has no `forwards: PaneGrid` case'
plant() {
    replace crates/fulgurite-shell/tests/wrapper_contract.rs '// forwards: PaneGrid' '// PaneGrid'
}
