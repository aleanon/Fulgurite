# M97/T97.20 (R-k-gpu-3): examples/glasswall said the GPU atlased images
# into a 1024 px texture and refused anything larger, which M91/T91.66
# retired. The comment reconstructed, in the example the scan did not read
# before T97.20, must be refused by name.
CHECK='python3 scripts/check_retired_claims.py'
EXPECT='examples/glasswall/src/main\.rs:[0-9]+: "atlases images into a 1024" -- a retired mechanism'
plant() {
    append examples/glasswall/src/main.rs '/// The GPU backend atlases images into a 1024 px texture and *refuses*'
    append examples/glasswall/src/main.rs '/// anything larger.'
}
