# M94/T94.23 (R-h-embedded-4): the book's tier block printed
# `std = ["alloc"]` while the manifest's `std` also turns on `rich-style`.
# Printing it so again must be named, with what the manifest says.
CHECK='./scripts/check_book_tiers.sh'
EXPECT='prints std = \[.alloc.\]; the manifest says \[.alloc., .rich-style.\]'
plant() {
    replace book/src/embedded.md 'std     = ["alloc", "rich-style"]' 'std     = ["alloc"]'
}
