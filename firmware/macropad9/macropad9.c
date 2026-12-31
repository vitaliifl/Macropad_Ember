// SPDX-License-Identifier: GPL-2.0-or-later
// WS2812 driver with a current limiter: full brightness until the USB budget is reached
#include "quantum.h"
#include "ws2812.h"
#include "limiter.h"
#ifdef RGB_MATRIX_ENABLE
uint8_t light_goal = 255; // the keymap lowers it when nobody touches the pad
static uint8_t light_now = 255;
static uint8_t px[RGB_MATRIX_LED_COUNT][3];
static void set_color(int i, uint8_t r, uint8_t g, uint8_t b) {
    if (i < 0 || i >= RGB_MATRIX_LED_COUNT) return;
    px[i][0] = r; px[i][1] = g; px[i][2] = b;
}
static void set_color_all(uint8_t r, uint8_t g, uint8_t b) {
    for (int i = 0; i < RGB_MATRIX_LED_COUNT; i++) set_color(i, r, g, b);
}
static void flush(void) {
    uint32_t sum = 0;
    for (int i = 0; i < RGB_MATRIX_LED_COUNT; i++) sum += px[i][0] + px[i][1] + px[i][2];
    uint16_t k = led_scale(sum, LED_BUDGET_MA, LED_CHANNEL_MA);
    // Falls asleep slowly, wakes up at once
    if (light_now > light_goal) light_now--;
    else if (light_now < light_goal) light_now = light_goal - light_now > 24 ? light_now + 24 : light_goal;
    if (light_now < 255) k = (uint32_t)k * light_now / 255;
    for (int i = 0; i < RGB_MATRIX_LED_COUNT; i++) ws2812_set_color(i, (px[i][0] * k) >> 8, (px[i][1] * k) >> 8, (px[i][2] * k) >> 8);
    ws2812_flush();
}
const rgb_matrix_driver_t rgb_matrix_driver = {.init = ws2812_init, .flush = flush, .set_color = set_color, .set_color_all = set_color_all};
#endif
