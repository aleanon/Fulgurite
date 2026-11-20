/* The interface between the scene and the two platforms that run it --
 * M92/T92.49. scene.c is the scene and the session; qemu.c and host.c
 * each supply the two functions below and print `scene_report`'s lines. */
#ifndef SCENE_H
#define SCENE_H

#include <stdint.h>

#define SCENE_STEPS 4

struct step {
    int index;
    uint32_t flushes; /* areas LVGL flushed */
    uint32_t px;      /* pixels sent to the panel */
    uint32_t stack;   /* stack the step used, in bytes (0 on the host) */
};

struct session {
    struct step steps[SCENE_STEPS];
    uint32_t start_stack; /* lv_init, the display and the tree */
    uint64_t fold;        /* FNV-1a over every row sent, with its place */
    uint32_t heap_total, heap_max_used, heap_used, line_bytes;
};

void scene_run(struct session *s);

/* The platform's: run `f(arg)` and say how much stack it used below the
 * caller, or 0 where nothing measures it. */
uint32_t scene_measure(void (*f)(void *), void *arg);
/* The platform's: a row of `w` RGB565 pixels sent to the panel at (x, y). */
void scene_panel(uint32_t x, uint32_t y, const uint8_t *px, uint32_t w);

/* The names of the steps, in order: fulgurite's PARTIAL_STEPS. */
extern const char *const scene_step_names[SCENE_STEPS];

#endif
