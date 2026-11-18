# M92/T92.21, row 10: a GPU back-end feature that turns a second back end
# on. A Vulkan-only build then links glow and khronos-egl (and, through
# wgpu-hal's GLES, wayland-sys).
CHECK='./scripts/check_backend_sets.sh'
EXPECT='10 Vulkan only: [1-9][0-9]* gles crates in fulgurite-wgpu .*bound 0'
plant() {
    replace crates/fulgurite-wgpu/Cargo.toml 'vulkan = ["wgpu/vulkan"]' 'vulkan = ["wgpu/vulkan", "wgpu/gles"]'
}
