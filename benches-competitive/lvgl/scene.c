/* The scene and the session of the embedded comparison arm -- M92/T92.49
 * (docs/results-competitive.md §9; run.sh is the method).
 *
 * fulgurite's `firmware_partial` (fixtures/embedded/src/lib.rs, `Partial`
 * and `partial_session`) written in LVGL 9.6: the same 320x240 RGB565
 * panel with no framebuffer, the same eight-row line buffer, the same
 * tree, the same face, and the same four steps:
 *
 *   1. the first frame;
 *   2. the bound label changed from 0 to 1;
 *   3. the field's caret shown (focus on the field);
 *   4. a frame in which nothing changed.
 *
 * The tree is fulgurite's `DeviceUi`: a column with 6 px between rows of
 * a title label, a 24x8 black box, a one-line text field, a row of two
 * buttons pushed to its ends, a check box, a radio, a switch and the
 * bound label. Each widget's size and colour is the one fulgurite's
 * default style gives it, set here because LVGL has no such default
 * without a theme (lv_conf.h says why there is none). The layout is
 * LVGL's flex, run at run time as fulgurite's is. The binding is LVGL's
 * observer (`lv_label_bind_text`), the counterpart of `#[bind]`.
 *
 * Platform-neutral: qemu.c runs it on the board `fwq` runs on, host.c on
 * the host, and the two print the same lines (run.sh compares them). */
#include "scene.h"

#include "lvgl.h"

#define W 320
#define H 240
#define BAND_ROWS 8

const char *const scene_step_names[SCENE_STEPS] = {"first frame", "label change", "caret toggle", "still"};

/* The line buffer, as fulgurite's: eight rows of RGB565. */
static uint8_t line[W * BAND_ROWS * 2] __attribute__((aligned(4)));

static uint32_t now_ms;
static uint32_t tick(void) { return now_ms; }

static struct step *cur;
static uint64_t fold = 0xcbf29ce484222325ull;
static void eat(uint8_t b) { fold = (fold ^ b) * 0x00000100000001b3ull; }

/* What a panel driver does with a flushed area: sets its window and
 * streams the rows. Folded as fulgurite's `fold_row` folds a sent row:
 * x and y little-endian, then the row's pixels. */
static void flush(lv_display_t *d, const lv_area_t *a, uint8_t *px)
{
    int32_t w = a->x2 - a->x1 + 1;
    for(int32_t y = a->y1; y <= a->y2; y++) {
        const uint8_t *row = px + (size_t)(y - a->y1) * (size_t)w * 2;
        uint32_t x = (uint32_t)a->x1, yy = (uint32_t)y;
        for(int i = 0; i < 4; i++) eat((uint8_t)(x >> (8 * i)));
        for(int i = 0; i < 4; i++) eat((uint8_t)(yy >> (8 * i)));
        for(int32_t i = 0; i < w * 2; i++) eat(row[i]);
        scene_panel((uint32_t)a->x1, (uint32_t)y, row, (uint32_t)w);
    }
    if(cur) {
        cur->flushes++;
        cur->px += (uint32_t)(w * (a->y2 - a->y1 + 1));
    }
    lv_display_flush_ready(d);
}

static lv_subject_t *clicks;
static lv_obj_t *field;

static lv_color_t rgb(uint32_t c) { return lv_color_hex(c); }

static lv_obj_t *box(lv_obj_t *parent)
{
    lv_obj_t *o = lv_obj_create(parent);
    lv_obj_set_scrollable(o, false);
    return o;
}

static void button(lv_obj_t *row, const char *text)
{
    lv_obj_t *b = lv_button_create(row);
    lv_obj_set_style_bg_color(b, rgb(0xE2E8F0), 0);
    lv_obj_set_style_bg_opa(b, LV_OPA_COVER, 0);
    lv_obj_set_style_radius(b, 8, 0);
    lv_obj_set_style_pad_hor(b, 14, 0);
    lv_obj_set_style_pad_ver(b, 9, 0);
    lv_obj_t *l = lv_label_create(b);
    lv_label_set_text_static(l, text);
}

/* A check box with no text, its marker 24x24 at the face's 19 px line:
 * fulgurite's CheckBox (radius 5) and Radio (a circle). */
static void toggle(lv_obj_t *parent, int32_t radius)
{
    lv_obj_t *c = lv_checkbox_create(parent);
    lv_checkbox_set_text_static(c, "");
    lv_obj_set_style_radius(c, radius, LV_PART_INDICATOR);
    lv_obj_set_style_bg_color(c, rgb(0x8A94A6), LV_PART_INDICATOR);
    lv_obj_set_style_bg_opa(c, LV_OPA_COVER, LV_PART_INDICATOR);
    lv_obj_set_style_pad_left(c, 2, LV_PART_INDICATOR);
    lv_obj_set_style_pad_right(c, 3, LV_PART_INDICATOR);
    lv_obj_set_style_pad_top(c, 2, LV_PART_INDICATOR);
    lv_obj_set_style_pad_bottom(c, 3, LV_PART_INDICATOR);
}

static void build(void)
{
    lv_obj_t *scr = lv_screen_active();
    lv_obj_set_style_bg_color(scr, rgb(0xFFFFFF), 0);
    lv_obj_set_style_bg_opa(scr, LV_OPA_COVER, 0);
    lv_obj_set_style_text_color(scr, rgb(0x0F172A), 0);
    lv_obj_set_scrollable(scr, false);
    lv_obj_set_flex_flow(scr, LV_FLEX_FLOW_COLUMN);
    lv_obj_set_style_pad_row(scr, 6, 0);

    lv_obj_t *title = lv_label_create(scr);
    lv_label_set_text_static(title, "embedded");

    lv_obj_t *badge = box(scr);
    lv_obj_set_size(badge, 24, 8);
    lv_obj_set_style_bg_color(badge, rgb(0x000000), 0);
    lv_obj_set_style_bg_opa(badge, LV_OPA_COVER, 0);

    /* fulgurite's TextInput: empty, 8 px either side and 6 above and
     * below, no fill; its caret a 1 px bar the line's height, drawn only
     * while it has focus. */
    field = lv_textarea_create(scr);
    lv_textarea_set_one_line(field, true);
    lv_obj_set_width(field, 16);
    lv_obj_set_style_pad_hor(field, 8, 0);
    lv_obj_set_style_pad_ver(field, 6, 0);
    lv_obj_set_style_anim_duration(field, 0, LV_PART_CURSOR);
    lv_obj_set_style_border_side(field, LV_BORDER_SIDE_LEFT, LV_PART_CURSOR | LV_STATE_FOCUSED);
    lv_obj_set_style_border_width(field, 1, LV_PART_CURSOR | LV_STATE_FOCUSED);
    lv_obj_set_style_border_color(field, rgb(0x0F172A), LV_PART_CURSOR | LV_STATE_FOCUSED);

    lv_obj_t *row = box(scr);
    lv_obj_set_size(row, LV_PCT(100), LV_SIZE_CONTENT);
    lv_obj_set_flex_flow(row, LV_FLEX_FLOW_ROW);
    lv_obj_set_flex_align(row, LV_FLEX_ALIGN_SPACE_BETWEEN, LV_FLEX_ALIGN_START, LV_FLEX_ALIGN_START);
    button(row, "-");
    button(row, "+");

    toggle(scr, 5);
    toggle(scr, LV_RADIUS_CIRCLE);

    lv_obj_t *sw = lv_switch_create(scr);
    lv_obj_set_size(sw, 40, 24);
    lv_obj_set_style_bg_color(sw, rgb(0x8A94A6), 0);
    lv_obj_set_style_bg_opa(sw, LV_OPA_COVER, 0);
    lv_obj_set_style_radius(sw, LV_RADIUS_CIRCLE, 0);
    lv_obj_set_style_bg_color(sw, rgb(0xFFFFFF), LV_PART_KNOB);
    lv_obj_set_style_bg_opa(sw, LV_OPA_COVER, LV_PART_KNOB);
    lv_obj_set_style_radius(sw, LV_RADIUS_CIRCLE, LV_PART_KNOB);
    lv_obj_set_style_pad_all(sw, -2, LV_PART_KNOB);

    lv_obj_t *readout = lv_label_create(scr);
    clicks = lv_subject_create(LV_SUBJECT_TYPE_INT);
    lv_subject_set_int(clicks, 0);
    lv_label_bind_text(readout, clicks, "%d");
}

static void start(void *arg)
{
    (void)arg;
    lv_init();
    lv_tick_set_cb(tick);
    lv_display_t *d = lv_display_create(W, H);
    lv_display_set_color_format(d, LV_COLOR_FORMAT_RGB565);
    lv_display_set_buffers(d, line, NULL, sizeof line, LV_DISPLAY_RENDER_MODE_PARTIAL);
    lv_display_set_flush_cb(d, flush);
    build();
}

/* One step: its change, then one refresh, which is LVGL's layout, its
 * invalidated areas rendered a line buffer at a time, and their flush. */
static void step(void *arg)
{
    struct step *st = arg;
    switch(st->index) {
        case 1: lv_subject_set_int(clicks, 1); break;
        case 2: lv_obj_add_state(field, LV_STATE_FOCUSED); break;
        default: break;
    }
    cur = st;
    lv_refr_now(NULL);
    cur = NULL;
    now_ms += 33;
}

void scene_run(struct session *s)
{
    s->start_stack = scene_measure(start, NULL);
    for(int k = 0; k < SCENE_STEPS; k++) {
        s->steps[k].index = k;
        s->steps[k].stack = scene_measure(step, &s->steps[k]);
    }
    s->fold = fold;

    lv_mem_monitor_t m;
    lv_mem_monitor(&m);
    s->heap_total = (uint32_t)m.total_size;
    s->heap_max_used = (uint32_t)m.max_used;
    s->heap_used = (uint32_t)(m.total_size - m.free_size);
    s->line_bytes = sizeof line;
}
