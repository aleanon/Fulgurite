# M91, R-l-6: the only both-ways comparison of a sheet removed, in a file
# that still says `reload(` (`#[reload(keep)]`). The gate keyed coverage
# on the sheet's basename and on the substring `load(` anywhere in a
# file, so `#[reload(keep)]` and two other files' prose about `app.lss`
# kept hot-window's sheet "both ways" with no comparison left anywhere.
CHECK='./scripts/check_lss_coverage.sh'
EXPECT='fixtures/hot-window/app.lss: NOT compared'
plant() {
    drop_lines fixtures/hot-window/src/lib.rs 'fulgurite_shell::lss::load('
}
applied() {
    grep -q 'reload(' fixtures/hot-window/src/lib.rs
}
