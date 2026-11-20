/* The scene on the device -- M92/T92.49: `qemu-system-arm -M mps2-an386`,
 * the Cortex-M4F board fixtures/embedded/src/bin/fwq.rs runs on, linked
 * with fwq's own memory map (fixtures/embedded/fwq.ld), so the two images
 * have the same flash, RAM and stack regions.
 *
 * The stack is measured fwq's way: paint every word from the stack's
 * bottom to a margin below the caller's frame, make the call, and scan up
 * for the first word the call overwrote. Calibrated first, as fwq is: a
 * function with a known 2,000 B local must read 2,000 to 2,100 B, or the
 * run fails. Lines go out over semihosting, and the exit status is qemu's. */
#include <stdint.h>

#include "report.h"

extern uint32_t _stack_bottom;

static uint32_t semihost(uint32_t op, const void *arg)
{
    register uint32_t r0 __asm__("r0") = op;
    register const void *r1 __asm__("r1") = arg;
    __asm__ volatile("bkpt #0xab" : "+r"(r0) : "r"(r1) : "memory");
    return r0;
}

static void __attribute__((noreturn)) quit(int ok)
{
    semihost(0x18, (const void *)(ok ? 0x20026u : 0x20023u));
    for(;;) {}
}

static void say(const char *s)
{
    char b[164];
    int n = 0;
    while(s[n] && n < 160) {
        b[n] = s[n];
        n++;
    }
    b[n] = '\n';
    b[n + 1] = 0;
    semihost(0x04, b);
}

#define PAINT 0xC5C5C5C5u

static inline uintptr_t sp(void)
{
    uintptr_t v;
    __asm__ volatile("mov %0, sp" : "=r"(v));
    return v;
}

static __attribute__((noinline)) uintptr_t paint(void)
{
    uintptr_t top = sp() - 64;
    for(volatile uint32_t *p = &_stack_bottom; (uintptr_t)p < top; p++) *p = PAINT;
    return top;
}

static __attribute__((noinline)) uintptr_t low_water(uintptr_t top)
{
    volatile uint32_t *p = &_stack_bottom;
    while((uintptr_t)p < top && *p == PAINT) p++;
    return (uintptr_t)p;
}

uint32_t __attribute__((noinline)) scene_measure(void (*f)(void *), void *arg)
{
    uintptr_t top = paint();
    uintptr_t at = sp();
    f(arg);
    return (uint32_t)(at - low_water(top));
}

static void __attribute__((noinline)) calibrate(void *arg)
{
    (void)arg;
    uint8_t buf[2000];
    for(int i = 0; i < 2000; i++) buf[i] = (uint8_t)i;
    __asm__ volatile("" : : "r"(buf) : "memory"); /* kept alive, as fwq's black_box */
}

void scene_panel(uint32_t x, uint32_t y, const uint8_t *px, uint32_t w)
{
    (void)x;
    (void)y;
    (void)px;
    (void)w;
}

static struct session s;

static void __attribute__((noreturn, noinline)) run(void)
{
    char b[96];
    uint32_t cal = scene_measure(calibrate, 0);
    lv_snprintf(b, sizeof b, "calibrate: %u B (known local 2000 B)", (unsigned)cal);
    say(b);
    scene_run(&s);
    scene_report(&s, say);
    say("lvgl: done");
    quit(cal >= 2000 && cal <= 2100 && s.steps[1].px > 0);
}

void __attribute__((noreturn)) reset(void);
void __attribute__((noreturn)) reset(void)
{
    /* CP10 and CP11 full access: this is a hard-float image. */
    volatile uint32_t *cpacr = (volatile uint32_t *)0xE000ED88u;
    *cpacr |= 0xFu << 20;
    __asm__ volatile("dsb\n isb");
    run();
}

static void __attribute__((noreturn)) fault(void)
{
    say("lvgl: fault -- an exception was taken");
    quit(0);
}

/* fwq.ld's two sections: the reset vector after the initial SP it
 * writes, and NMI through SysTick, every one a fault. */
__attribute__((section(".vector_table.reset"), used)) void (*const RESET)(void) = reset;
__attribute__((section(".vector_table.exceptions"), used)) void (*const EXCEPTIONS[14])(void) = {
    fault, fault, fault, fault, fault, fault, fault, fault, fault, fault, fault, fault, fault, fault,
};
