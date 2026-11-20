# M92/T92.97 (R-g-deps-4): an advisory reached only through a default-off
# feature (the gtk3 stack, through `dialogs`) is reported, because the
# graph is every feature of every member. Dropping its acceptance names it.
CHECK='./scripts/check_deny.sh'
EXPECT='RUSTSEC-2024-0420'
plant() {
    drop_lines deny.toml 'RUSTSEC-2024-0420'
}
