/* The scene on the host -- M92/T92.49. Prints the session's lines, which
 * run.sh holds equal to qemu's, and writes the panel's memory after the
 * session as a PPM, which run.sh compares with fulgurite's frame. Built
 * with the host's compiler from the same sources as the device image; it
 * measures no stack, and its heap line has 64-bit pointers. */
#include <stdio.h>
#include <stdlib.h>

#include "report.h"

static uint16_t gram[320 * 240];

uint32_t scene_measure(void (*f)(void *), void *arg)
{
    f(arg);
    return 0;
}

void scene_panel(uint32_t x, uint32_t y, const uint8_t *px, uint32_t w)
{
    for(uint32_t i = 0; i < w; i++) gram[y * 320 + x + i] = (uint16_t)(px[2 * i] | (px[2 * i + 1] << 8));
}

static void say(const char *s) { puts(s); }

int main(int argc, char **argv)
{
    static struct session s;
    scene_run(&s);
    scene_report(&s, say);
    if(argc > 1) {
        FILE *f = fopen(argv[1], "wb");
        if(!f) return 1;
        fprintf(f, "P6\n320 240\n255\n");
        for(int i = 0; i < 320 * 240; i++) {
            uint16_t v = gram[i];
            unsigned char rgb[3] = {(unsigned char)(((v >> 11) & 31) * 255 / 31), (unsigned char)(((v >> 5) & 63) * 255 / 63),
                                    (unsigned char)((v & 31) * 255 / 31)};
            fwrite(rgb, 1, 3, f);
        }
        fclose(f);
    }
    return 0;
}
