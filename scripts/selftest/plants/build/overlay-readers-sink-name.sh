# M98/T98.14, R-m-gates-4 (tier: build, it compiles the index). R7's plant:
# `sink.entry(sink.len() - 1)` on a receiver named `sink`, which
# check_overlay_top.sh's receiver pattern (`ov`, `ovs`, `*overlay*`)
# never read. The parameter's declared type is the sink, whatever its name.
CHECK='cargo test -q -p fulgurite-source-index --test overlay_readers'
EXPECT='drag\.rs:[0-9]+ `plant_a` reads an overlay sink \(`sink\.(entry|len)\(\.\.\)`\) and is neither allowed nor given a `site: plant_a` case'
plant() {
    append crates/fulgurite/src/drag.rs 'pub fn plant_a(sink: &dyn crate::overlay::OverlaySink) -> u32 {
    sink.entry(sink.len() - 1).node
}'
}
