# M92/T92.49: `arm-none-eabi` is exempt by name, as the GNU C toolchain's
# prefix. The exemption must not swallow a Rust target of the same shape:
# a script building for `armv7a-none-eabi` beside the compiler's name is
# still refused, by the target's name.
CHECK='./scripts/check_toolchain_targets.sh'
EXPECT='target armv7a-none-eabi is used but not declared'
plant() {
    append scripts/probe.sh '# arm-none-eabi-gcc, and cargo build --target armv7a-none-eabi'
}
