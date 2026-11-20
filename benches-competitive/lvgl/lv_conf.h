/* LVGL's configuration for the embedded comparison arm -- M92/T92.49
 * (docs/results-competitive.md §9, which owns every figure; run.sh is
 * the method).
 *
 * Only what differs from LVGL's own defaults (src/lv_conf_internal.h
 * supplies the rest), and each line for one of two reasons:
 *   - the device: RGB565, no OS, LVGL's own heap and string functions,
 *     so the image needs no libc allocator (fulgurite's firmware has
 *     none either);
 *   - the scene: the widgets fulgurite's `firmware_partial` tree holds
 *     (a label, a box, a one-line text field, two buttons, a check box,
 *     a radio, a switch, a bound label) and no others, one face, no
 *     theme. A widget left on by LVGL's default is linked only if
 *     something reaches it, but its class table and the theme that
 *     styles it would be, so the unused ones are off: the configuration
 *     a consumer sizing a firmware writes.
 * Kept at LVGL's default, deliberately: the draw unit's complex shapes
 * (rounded corners and the switch's knob need them), the observer (the
 * counterpart of `#[bind]`), flex layout (fulgurite lays the tree out at
 * run time too), argument checks, and every cache size. */
#ifndef LV_CONF_H
#define LV_CONF_H

#define LV_COLOR_FORMAT_DEFAULT LV_COLOR_FORMAT_RGB565
#define LV_USE_OS LV_OS_NONE
#define LV_USE_STDLIB_MALLOC LV_STDLIB_BUILTIN
#define LV_USE_STDLIB_STRING LV_STDLIB_BUILTIN
#define LV_USE_STDLIB_SPRINTF LV_STDLIB_BUILTIN
/* The pool LVGL allocates its objects from, in .bss. The figure the
 * arm reports is the pool's high-water mark (lv_mem_monitor), not this. */
#define LV_MEM_SIZE (32 * 1024)

/* Only the pixel format the panel takes. */
#define LV_DRAW_SW_SUPPORT_RGB565 1
#define LV_DRAW_SW_SUPPORT_RGB565_SWAPPED 0
#define LV_DRAW_SW_SUPPORT_RGB565A8 0
#define LV_DRAW_SW_SUPPORT_RGB888 0
#define LV_DRAW_SW_SUPPORT_XRGB8888 0
#define LV_DRAW_SW_SUPPORT_ARGB8888 0
#define LV_DRAW_SW_SUPPORT_ARGB8888_PREMULTIPLIED 0
#define LV_DRAW_SW_SUPPORT_L8 0
#define LV_DRAW_SW_SUPPORT_AL88 0
#define LV_DRAW_SW_SUPPORT_A8 0
#define LV_DRAW_SW_SUPPORT_I1 0

/* No theme: fulgurite's widgets carry their own look, and LVGL's default
 * theme adds shadows, transitions and a second palette the scene does
 * not draw. Every style the scene uses is set in scene.c. */
#define LV_USE_THEME_DEFAULT 0
#define LV_USE_THEME_SIMPLE 0
#define LV_USE_THEME_MONO 0
#define LV_USE_GRID 0

/* One face: fulgurite's baked DejaVu Sans 16 px, 8 bits a pixel,
 * converted by fixtures/embedded/tests/lvgl_face.rs (face.c). */
#define LV_FONT_MONTSERRAT_14 0
#define LV_FONT_CUSTOM_DECLARE LV_FONT_DECLARE(fulgurite_face)
#define LV_FONT_DEFAULT &fulgurite_face

/* The scene's widgets. */
#define LV_USE_LABEL 1
#define LV_USE_BUTTON 1
#define LV_USE_CHECKBOX 1
#define LV_USE_SWITCH 1
#define LV_USE_TEXTAREA 1
#define LV_USE_ANIMIMG 0
#define LV_USE_ARC 0
#define LV_USE_ARCLABEL 0
#define LV_USE_BAR 0
#define LV_USE_BUTTONMATRIX 0
#define LV_USE_CALENDAR 0
#define LV_USE_CANVAS 0
#define LV_USE_CHART 0
#define LV_USE_DROPDOWN 0
#define LV_USE_IMAGE 0
#define LV_USE_IMAGEBUTTON 0
#define LV_USE_KEYBOARD 0
#define LV_USE_LED 0
#define LV_USE_LINE 0
#define LV_USE_LIST 0
#define LV_USE_MENU 0
#define LV_USE_MSGBOX 0
#define LV_USE_ROLLER 0
#define LV_USE_SCALE 0
#define LV_USE_SLIDER 0
#define LV_USE_SPAN 0
#define LV_USE_SPINBOX 0
#define LV_USE_SPINNER 0
#define LV_USE_TABLE 0
#define LV_USE_TABVIEW 0
#define LV_USE_TILEVIEW 0
#define LV_USE_WIN 0

#define LV_BUILD_EXAMPLES 0
#define LV_BUILD_DEMOS 0

#endif
