# M97/T97.20 (R-k-gpu-3): the third spelling the scan holds, a verb before
# the size ("drops any image wider than N px"), in an example's code
# comment rather than its rustdoc.
CHECK='python3 scripts/check_retired_claims.py'
EXPECT='examples/glasswall/src/main\.rs:[0-9]+: "drops any image wider than 1024 px" -- a retired mechanism'
plant() {
    append examples/glasswall/src/main.rs '// The GPU drops any image wider than 1024 px, so the wallpaper stays narrow.'
}
