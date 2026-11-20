/* The LVGL image whose flash the comparison reads -- M92/T92.49, the
 * counterpart of fixtures/embedded/src/bin/firmware_partial.rs.
 *
 * The scene's session and nothing else: no semihosting, no report, no
 * stack painting, so its sections are LVGL's, the scene's and the face's,
 * as firmware_partial's are fulgurite's, the tree's and the face's. Every
 * row sent is folded (scene.c) and the fold stored where the optimiser
 * cannot drop it, as firmware_partial stores its own in `SINK`. It links
 * with fwq's memory map like qemu.c, and is never run: qemu.c runs the
 * same session. */
#include "scene.h"

volatile uint32_t SINK;

uint32_t scene_measure(void (*f)(void *), void *arg)
{
    f(arg);
    return 0;
}

void scene_panel(uint32_t x, uint32_t y, const uint8_t *px, uint32_t w)
{
    (void)x;
    (void)y;
    (void)px;
    (void)w;
}

static struct session s;

void __attribute__((noreturn)) reset(void);
void __attribute__((noreturn)) reset(void)
{
    volatile uint32_t *cpacr = (volatile uint32_t *)0xE000ED88u;
    *cpacr |= 0xFu << 20;
    __asm__ volatile("dsb\n isb");
    scene_run(&s);
    SINK = (uint32_t)(s.fold ^ (s.fold >> 32)) ^ s.steps[1].px ^ (s.steps[2].px << 8);
    for(;;) {}
}

static void __attribute__((noreturn)) fault(void)
{
    for(;;) {}
}

__attribute__((section(".vector_table.reset"), used)) void (*const RESET)(void) = reset;
__attribute__((section(".vector_table.exceptions"), used)) void (*const EXCEPTIONS[14])(void) = {
    fault, fault, fault, fault, fault, fault, fault, fault, fault, fault, fault, fault, fault, fault,
};
