# M92/T92.24: an allow-list entry for a row that type-checks. An entry
# that outlives its reason would excuse the row the day it does break.
CHECK='./scripts/cross_check.sh x86_64-pc-windows-msvc'
EXPECT="'x86_64-pc-windows-msvc: fulgurite' is in scripts/cross-check.allow and it builds: the entry is stale"
plant() {
    append scripts/cross-check.allow 'x86_64-pc-windows-msvc: fulgurite: planted, it has no build script that could fail'
}
