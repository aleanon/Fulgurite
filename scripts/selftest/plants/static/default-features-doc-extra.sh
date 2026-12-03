# M95/T95.19 (R-i-platform-5): the other direction -- a sentence naming a
# feature the manifest's `default` does not hold is named too.
CHECK='./scripts/check_default_features_doc.sh'
EXPECT='default-features: fulgurite-wgpu: .*not in the manifest: \[webgl\]'
plant() {
    replace crates/fulgurite-wgpu/src/lib.rs '`gles`, `metal` and `dx12`, all four' '`gles`, `metal`, `webgl` and `dx12`, all four'
}
