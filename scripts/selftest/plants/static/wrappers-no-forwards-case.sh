# M96/T96.2 (R-j-widgets-1): every container with a widget slot has a case
# pressing a probe in each slot. PaneGrid had none, and routed no handler.
# Dropping its case's marker must be refused by name.
CHECK='./scripts/check_wrappers.sh'
EXPECT='split\.rs: `PaneGrid` takes a widget slot and has no `forwards: PaneGrid` case'
plant() {
    replace crates/fulgurite-shell/tests/wrapper_contract.rs '// forwards: PaneGrid' '// PaneGrid'
}
