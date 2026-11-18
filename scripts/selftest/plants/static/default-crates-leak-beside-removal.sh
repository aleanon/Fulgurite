# M92/T92.20: K2's second clause. A leak beside a removal nets to a
# SMALLER count, which "the count did not grow" passes: here the default
# set loses the clipboard (arboard and its four) and gains a default
# dependency (serde_json resolves --locked --offline). The check must name
# the added crate, whatever the count did.
CHECK='./scripts/check_default_crates.sh'
EXPECT='graph names [1-9][0-9]* crates [0-9a-f]+ lacks: \[.*serde_json'
plant() {
    replace crates/fulgurite-winit/Cargo.toml 'default = ["clipboard", ' 'default = [' &&
    replace crates/fulgurite-winit/Cargo.toml \
        '[dependencies]' $'[dependencies]\nplanted-leak = { package = "serde_json", version = "1" }'
}
