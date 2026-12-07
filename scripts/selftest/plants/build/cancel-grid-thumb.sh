# M98/T98.17, R-m-gates-1 (tier: build, it runs the matrix). `DataGrid`
# without its cancel arm: a thumb drag cancelled and never released keeps
# the grid's drag, and the third leg's press and move on a cell scroll the
# rows by the thumb's mapping. Green at 222 cases before the sweep pressed
# the thumb and pressed again; red on the grid's case now.
CHECK='cargo test -q -p fulgurite-widgets --test event_matrix -- --exact cancel'
EXPECT='datagrid #DataGrid .*a release after a cancel changed the frame'
plant() {
    replace crates/fulgurite-widgets/src/grid.rs \
        'Event::PointerUp { .. } | Event::PointerCancel { .. } if self.drag.is_some() => {' \
        'Event::PointerUp { .. } if self.drag.is_some() => {'
}
