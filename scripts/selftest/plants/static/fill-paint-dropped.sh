# M82/T82.3: a border drawn with no `ops::fill` before it leaves
# Style.background_fill honoured nowhere, and nothing fails to compile.
# Chart's paint has exactly one fill call. (M91/T91.53,
# R-scripts-gates-9.)
CHECK='./scripts/check_fill_paint.sh'
EXPECT='chart\.rs:[0-9]+: `Chart` draws a border with no `fill\(` before it'
plant() {
    drop_lines crates/fulgurite-widgets/src/chart.rs 'fulgurite::ops::fill(st, i, out);'
}
