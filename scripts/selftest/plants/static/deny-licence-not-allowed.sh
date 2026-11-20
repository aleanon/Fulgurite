# M92/T92.97 (R-g-deps-4): a licence the allow-list does not name fails,
# naming the licence (fontdue's Zlib, among others).
CHECK='./scripts/check_deny.sh'
EXPECT='license = "Zlib"'
plant() {
    drop_lines deny.toml '"Zlib",'
}
