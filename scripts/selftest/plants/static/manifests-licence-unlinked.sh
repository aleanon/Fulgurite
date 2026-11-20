# M92/T92.97 (R-g-deps-9): a crate whose package carries no licence text
# must be named, file by file.
CHECK='./scripts/check_manifests.sh'
EXPECT='a package carries no licence text: fulgurite-lss:LICENSE-APACHE'
plant() {
    remove crates/fulgurite-lss/LICENSE-APACHE
}
