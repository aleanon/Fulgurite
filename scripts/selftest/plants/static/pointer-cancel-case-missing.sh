# M96/T96.4 (R-j-critic-2): a receiver that handles a cancel has a
# behaviour case. Dropping DataGrid's marker must be refused by name.
CHECK='./scripts/check_pointer_cancel.sh'
EXPECT='grid\.rs:[0-9]+ `DataGrid::on_event` handles a cancel and no test under crates/\*/tests carries a `// cancel: DataGrid` case'
plant() {
    replace crates/fulgurite-shell/tests/pointer_cancel.rs '// cancel: DataGrid' '// DataGrid'
}
