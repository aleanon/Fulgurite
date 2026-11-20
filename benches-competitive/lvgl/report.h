/* The lines both platforms print -- M92/T92.49. The first five are the
 * session's and must be equal on the host and under qemu (run.sh holds
 * them so); the rest are the platform's own. Formatted with LVGL's own
 * lv_snprintf, so the image links no libc printf. */
#ifndef REPORT_H
#define REPORT_H

#include "lvgl.h"
#include "scene.h"

static inline void scene_report(const struct session *s, void (*say)(const char *))
{
    char b[160];
    for(int k = 0; k < SCENE_STEPS; k++) {
        lv_snprintf(b, sizeof b, "lvgl: %s: %u areas, %u px sent of 76800", scene_step_names[k],
                    (unsigned)s->steps[k].flushes, (unsigned)s->steps[k].px);
        say(b);
    }
    lv_snprintf(b, sizeof b, "lvgl: fold 0x%08x%08x", (unsigned)(s->fold >> 32), (unsigned)s->fold);
    say(b);
    lv_snprintf(b, sizeof b, "lvgl: heap %u B of %u used after the session, high water %u B; line buffer %u B",
                (unsigned)s->heap_used, (unsigned)s->heap_total, (unsigned)s->heap_max_used,
                (unsigned)s->line_bytes);
    say(b);
    lv_snprintf(b, sizeof b, "lvgl: stack: start %u B, first frame %u B, label change %u B, caret toggle %u B, still %u B",
                (unsigned)s->start_stack, (unsigned)s->steps[0].stack, (unsigned)s->steps[1].stack,
                (unsigned)s->steps[2].stack, (unsigned)s->steps[3].stack);
    say(b);
}

#endif
