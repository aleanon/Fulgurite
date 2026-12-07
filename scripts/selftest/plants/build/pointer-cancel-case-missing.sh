# M96/T96.4 (R-j-critic-2), moved to the index by M98/T98.13 (tier:
# build). A receiver that names a cancel has a behaviour case. Dropping
# DataGrid's marker must be refused by name. The marker moved to the
# event matrix with M98/T98.17's thumb cases.
CHECK='cargo test -q -p fulgurite-source-index --test pointer_cancel'
EXPECT='grid\.rs:[0-9]+ `DataGrid::on_event` names a cancel and no test under crates/\*/tests carries a `// cancel: DataGrid` case'
plant() {
    replace crates/fulgurite-widgets/tests/event_matrix.rs '// cancel: DataGrid' '// DataGrid'
}
