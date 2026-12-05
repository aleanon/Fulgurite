# M97/T97.20 (R-k-gpu-3): the same retired claim, hand-written in another
# spelling (R-k-close-13: a plant that reconstructs old code must also
# cover hand-written variants), in a fixture, broken across two lines.
CHECK='python3 scripts/check_retired_claims.py'
EXPECT='fixtures/hot-window/src/lib\.rs:[0-9]+: "taller than the GPU.s atlas is not drawn" -- a retired mechanism'
plant() {
    append fixtures/hot-window/src/lib.rs '// Keep the picture short: an image taller than the GPU'"'"'s atlas is not'
    append fixtures/hot-window/src/lib.rs '// drawn there.'
}
