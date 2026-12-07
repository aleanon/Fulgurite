# M98/T98.16, R-m-gpu-1 (tier: slow, it needs an adapter): a store only
# glass feeds, keeping 1 KB a glass draw and never evicting. The churn's
# frames drew no glass before T98.16 and passed it (0.970x); glass every
# 32nd frame reads it at about 32 B a frame.
CHECK='cargo test -q -p fulgurite-wgpu --test churn'
EXPECT='CPU heap grew [0-9.]+ B a frame \(bound 16\)'
plant() {
    replace crates/fulgurite-wgpu/src/lib.rs \
        '                Cmd::Glass { rect, radius, material } => {' \
        '                Cmd::Glass { rect, radius, material } => {
                    // PLANTED: a glass-fed store that never evicts.
                    { static KEPT: std::sync::Mutex<Vec<Box<[u8; 1024]>>> = std::sync::Mutex::new(Vec::new()); KEPT.lock().unwrap().push(Box::new([7; 1024])); }'
}
