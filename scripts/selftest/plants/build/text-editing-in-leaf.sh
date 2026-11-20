# M92/T92.44 (R-g-emb-7): a text field's word movement, select-all,
# multiple clicks and clipboard are `fulgurite-widgets`' `editing`
# feature, which the leaf tier does not take, so the firmwares with a
# `TextInput` must link none of the word functions. Asking for the
# feature on the fixture's widgets line brings them back.
CHECK='./scripts/check_text.sh'
EXPECT='firmware_interactive: [0-9]+ edit::word_at symbols linked, bound 0'
plant() {
    replace fixtures/embedded/Cargo.toml \
        'fulgurite-widgets = { path = "../../crates/fulgurite-widgets", default-features = false }' \
        'fulgurite-widgets = { path = "../../crates/fulgurite-widgets", default-features = false, features = ["editing"] }'
}
