// SPDX-License-Identifier: GPL-2.0-or-later
// One, two or three quick presses of a key. Needs taps_down(), taps_up() and taps_tap(). No QMK calls, so it is tested on a PC.
// A key without a second and third meaning never comes here and has no delay.
#pragma once
#include <stdint.h>
#include <stdbool.h>
#define TAPS_TERM 230 // ms to wait for the next press
static void taps_down(uint16_t kc);
static void taps_up(uint16_t kc);
static void taps_tap(uint16_t kc);

static struct {
    uint8_t  key, count;
    bool     down;
    uint16_t kc[3], held;
    uint32_t t;
} tp;
static uint16_t taps_taken; // keys whose release belongs here, even if the layer has changed meanwhile

static void taps_let_go(void) {
    uint16_t h = tp.held;
    tp.held = 0;
    if (h) taps_up(h);
}
static void taps_fire(void) {
    uint8_t n = tp.count;
    if (!n) return;
    tp.count = 0; // first, because the calls below can come back here
    uint16_t kc = tp.kc[n - 1];
    if (!kc) { // no meaning of its own: just as many single presses
        for (uint8_t i = 0; i < n; i++) taps_tap(tp.kc[0]);
    } else if (tp.down) { // still pressed: hold it until the release
        tp.held = kc;
        taps_down(kc);
    } else taps_tap(kc);
}
static void taps_press(uint8_t key, uint16_t one, uint16_t two, uint16_t three, uint32_t now) {
    if (tp.count && tp.key != key) taps_fire();
    taps_let_go();
    if (!tp.count) { tp.key = key; tp.kc[0] = one; tp.kc[1] = two; tp.kc[2] = three; }
    tp.count++;
    tp.down = true;
    tp.t    = now;
    taps_taken |= 1 << key;
    if (tp.count >= (tp.kc[2] ? 3 : 2)) taps_fire();
}
// True when the press was taken by taps_press
static bool taps_release(uint8_t key) {
    if (!(taps_taken >> key & 1)) return false;
    taps_taken &= ~(1 << key);
    if (key == tp.key) { tp.down = false; taps_let_go(); }
    return true;
}
static void taps_task(uint32_t now) {
    if (tp.count && now - tp.t > TAPS_TERM) taps_fire();
}
