# M94/T94.23 (R-h-embedded-4): the tier table said the lower tiers lose
# only the escape hatches, and never named `rich-style`, which `std`
# turns on. A table that names it nowhere must be refused by name.
CHECK='./scripts/check_book_tiers.sh'
EXPECT='a tier turns on `rich-style` and the tier table never names it'
plant() {
    replace book/src/embedded.md 'what `rich-style` applies' 'nothing more'
    replace book/src/embedded.md ', and `rich-style` |' ' |'
}
