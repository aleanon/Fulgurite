# M98/T98.8, R-m-gates-2 (tier: build, it compiles the index). A widget
# written with its trait's path qualified -- one of R7's spellings the
# line scan passed -- with no row in the catalogue's table must be named.
# The file is in no module tree: the index reads every .rs under src/.
CHECK='cargo test -q -p fulgurite-source-index --test catalogue_rows'
EXPECT='with no row in .*ROWS: \["PlantedQualified"\]'
plant() {
    write crates/fulgurite-widgets/src/planted_qualified.rs 'impl<W: Widget> fulgurite::widget::Node for PlantedQualified<W> {}'
}
