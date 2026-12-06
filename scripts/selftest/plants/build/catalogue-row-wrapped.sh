# M98/T98.8, R-m-gates-2 (tier: build, it compiles the index). A widget
# whose impl header rustfmt wrapped onto two lines -- one of R7's
# spellings the line scan passed -- with no row in the catalogue's table
# must be named.
CHECK='cargo test -q -p fulgurite-source-index --test catalogue_rows'
EXPECT='with no row in .*ROWS: \["PlantedWrapped"\]'
plant() {
    write crates/fulgurite-widgets/src/planted_wrapped.rs 'impl<const N: usize, W: Widget + Default>
    Node for PlantedWrapped<N, W>
{
}'
}
