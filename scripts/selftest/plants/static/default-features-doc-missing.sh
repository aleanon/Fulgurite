# M95/T95.19 (R-i-platform-5): the window crate's doc listed a default set
# missing `fonts` and `wayland-csd-adwaita`. A sentence that drops a
# default feature is named.
CHECK='./scripts/check_default_features_doc.sh'
EXPECT='default-features: fulgurite-winit: .*missing from the doc: \[fonts\]'
plant() {
    replace crates/fulgurite-winit/src/lib.rs 'are `clipboard`, `fonts`, `software`' 'are `clipboard`, `software`'
}
