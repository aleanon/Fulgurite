# M97/T97.11 (R-k-gates-5): the last index as the first of a reversed range.
CHECK='./scripts/check_overlay_top.sh'
EXPECT='pass\.rs:[0-9]+: `planted_last` reads the last overlay entry \(rev\(\)\.next\(\)\)'
plant() {
    append crates/fulgurite/src/pass.rs 'pub fn planted_last<O: crate::overlay::OverlaySink>(ov: &O) -> Option<u32> {
    (0..ov.len()).rev().next().map(|k| ov.entry(k))
}'
}
