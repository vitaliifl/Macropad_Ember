// SPDX-License-Identifier: GPL-2.0-or-later
// 128x64 screens of the macropad. No QMK calls, so it also builds on a PC for previews.
#pragma once
#include <stdint.h>
#include <stdbool.h>
#include <string.h>
#ifndef PROGMEM
#    define PROGMEM
#endif
#include "fonts.h"

typedef enum { UI_GRID, UI_BAR, UI_VOLUME, UI_ZOOM, UI_FACE, UI_SLEEP, UI_HELLO, UI_TRACK, UI_APP } ui_screen_t;
typedef struct {
    ui_screen_t screen;
    const char *title;
    uint8_t     layer;      // 0..7, 3 is the setup layer and has no dot
    char        label[9][20];
    uint16_t    pressed;    // bit per key
    uint16_t    multi;      // keys that do more on two or three presses
    int8_t      selected;   // outlined cell or -1
    const char *bar_title;
    uint8_t     percent;
    int8_t      dir;        // last knob direction
    uint8_t     turns;
    uint32_t    ms;
    const char *track;      // NULL or "" when nothing is playing
    int16_t     volume;     // percent from the PC or -1
    bool        muted;
    bool        roam;       // the face has been here for long
} ui_t;

static uint8_t fb[1024];
static bool    ui_uk; // Ukrainian instead of English
#define T(en, uk) (ui_uk ? (uk) : (en))

static void px(int x, int y, bool on) {
    if (x < 0 || y < 0 || x > 127 || y > 63) return;
    if (on) fb[x + (y >> 3) * 128] |= 1 << (y & 7);
    else fb[x + (y >> 3) * 128] &= ~(1 << (y & 7));
}
// Row inset of a rounded corner
static int inset(int d, int r) {
    if (d >= r) return 0;
    int k = r - d, i = 0;
    while ((r - i) * (r - i) + k * k > r * r + r) i++;
    return i;
}
static void rfill(int x, int y, int w, int h, int r, bool on) {
    for (int j = 0; j < h; j++) {
        int d = j < h - 1 - j ? j : h - 1 - j, s = inset(d, r);
        for (int i = s; i < w - s; i++) px(x + i, y + j, on);
    }
}
static void rframe(int x, int y, int w, int h, int r) {
    rfill(x, y, w, h, r, false);
    for (int j = 0; j < h; j++) {
        int d = j < h - 1 - j ? j : h - 1 - j, k = inset(d, r), e = d ? inset(d - 1, r) - 1 : w / 2;
        if (e < k) e = k;
        for (int i = k; i <= e; i++) { px(x + i, y + j, true); px(x + w - 1 - i, y + j, true); }
    }
}
static int  glyph(const char **s) {
    uint8_t c = (uint8_t)*(*s)++;
    if (c < 0x80) return c >= 0x20 ? c - 0x20 : 0;
    uint16_t cp = ((c & 0x1F) << 6) | ((uint8_t)*(*s)++ & 0x3F);
    return cp >= 0x400 && cp < 0x460 ? cp - 0x400 + 0x60 : '?' - 0x20;
}
static int  tlen(const char *s) { int n = 0; while (*s) { glyph(&s); n++; } return n; }
static void text_s(int x, int y, const char *s, bool on) {
    while (*s) { int g = glyph(&s); for (int i = 0; i < 5; i++) for (int j = 0; j < 8; j++) if (font_s[g][i] >> j & 1) px(x + i, y + j, on); x += 5; }
}
static void text_m(int x, int y, const char *s, bool on) {
    while (*s) { int g = glyph(&s); for (int i = 0; i < 6; i++) for (int j = 0; j < 10; j++) if (font_m[g][i] >> j & 1) px(x + i, y + j, on); x += 6; }
}
static void center_m(int cx, int y, const char *s, bool on) { text_m(cx - tlen(s) * 3, y, s, on); }

// Black text on the title bar, cut at a character edge
static void text_clip(int x, int y, int w, const char *s) {
    while (*s && w >= 6) { int g = glyph(&s); for (int i = 0; i < 6; i++) for (int j = 0; j < 10; j++) if (font_m[g][i] >> j & 1) px(x + i, y + j, false); x += 6; w -= 6; }
}
// One line that scrolls when it is wider than the frame
static void marquee(int y, const char *s, uint32_t ms) {
    int w = tlen(s) * 6;
    if (w <= 116) { center_m(64, y, s, true); return; }
    int span = w + 30, off = (int)(ms / 28 % span);
    text_m(6 - off, y, s, true); text_m(6 - off + span, y, s, true);
    for (int j = y; j < y + 10; j++) { for (int x = 0; x < 5; x++) { px(x, j, x == 0); px(127 - x, j, x == 0); } }
}
static void note(int x, int y) {
    rfill(x, y + 13, 7, 5, 2, true); rfill(x + 11, y + 10, 7, 5, 2, true);
    rfill(x + 5, y + 2, 2, 13, 0, true); rfill(x + 16, y - 1, 2, 13, 0, true);
    for (int i = 0; i < 13; i++) for (int j = 0; j < 4; j++) px(x + 5 + i, y + 2 - i / 4 + j, true);
}
static void eye(int cx, int cy, int w, int h) { rfill(cx - w / 2, cy - h / 2, w, h, h < 8 ? h / 2 : 5, true); }
static void smile(int cx, int y, int half) {
    for (int i = -half; i <= half; i++) {
        int d = ((half * half - i * i) * 6 / (half * half) + 1) / 2;
        px(cx + i, y + d, true); px(cx + i, y + d + 1, true);
    }
}
static void face(int cx, int cy, uint32_t ms, bool asleep) {
    static const int8_t look[8] = {0, 0, 5, 5, 0, 0, -5, -5};
    int dx = asleep ? 0 : look[ms / 1100 % 8], h = 20;
    uint32_t b = ms % 3700;
    if (b < 60 || (b >= 120 && b < 180)) h = 10; else if (b >= 60 && b < 120) h = 3;
    if (asleep) h = 3;
    eye(cx - 17 + dx, cy, 15, h);
    eye(cx + 17 + dx, cy, 15, h);
    smile(cx + dx, cy + 15, asleep ? 5 : 8);
}
static void frame(const ui_t *u) {
    rframe(0, 0, 128, 64, 6);
    rfill(2, 2, 124, 12, 4, true);
    text_clip(7, 3, 72, u->title);
    for (int i = 0; i < 7; i++) { // layers 0-2 and 4-7
        int x = 81 + i * 6, l = i < 3 ? i : i + 1;
        if (l == u->layer) rfill(x, 5, 5, 6, 2, false);
        else rfill(x + 1, 7, 2, 2, 0, false);
    }
}
static void grid(const ui_t *u) {
    frame(u);
    for (int i = 0; i < 9; i++) {
        int x = 3 + (i % 3) * 41, y = 15 + (i / 3) * 16, w = 40, h = 15;
        bool down = u->pressed >> i & 1;
        if (down) rfill(x, y, w, h, 4, true);
        else if (i == u->selected) rframe(x, y, w, h, 4);
        text_s(x + (w - tlen(u->label[i]) * 5) / 2 + 1, y + 4, u->label[i], !down);
        if (u->multi >> i & 1) { rfill(x + w - 8, y + 1, 2, 2, 0, !down); rfill(x + w - 5, y + 1, 2, 2, 0, !down); }
    }
    // Light dotted grid keeps the cells apart without shouting
    for (int y = 17; y < 61; y += 3) { px(43, y, true); px(84, y, true); }
    for (int x = 6; x < 123; x += 3) { px(x, 30, true); px(x, 46, true); }
}
static void bar(const ui_t *u) {
    char p[6]; uint8_t v = u->percent, n = 0;
    rframe(0, 0, 128, 64, 6);
    center_m(64, 8, u->bar_title, true);
    rframe(10, 24, 108, 14, 6);
    rfill(12, 26, 10 + v * 94 / 100, 10, 4, true);
    if (v >= 100) p[n++] = '1';
    if (v >= 10) p[n++] = '0' + v / 10 % 10;
    p[n++] = '0' + v % 10; p[n++] = '%'; p[n] = 0;
    center_m(64, 45, p, true);
}
static void arc(int cx, int cy, int r) {
    for (int y = -r; y <= r; y++) for (int x = 0; x <= r + 1; x++) {
        int d = x * x + y * y;
        if (d >= r * r - r && d <= r * r + r && x * 3 >= (y < 0 ? -y : y) * 2) px(cx + x, cy + y, true);
    }
}
static void volume(const ui_t *u) {
    rframe(0, 0, 128, 64, 6);
    rfill(14, 25, 8, 14, 1, true);
    for (int i = 0; i < 11; i++) for (int y = -6 - i; y <= 6 + i; y++) px(21 + i, 32 + y, true);
    if (u->volume >= 0) { // the companion knows the real level
        char p[6]; uint8_t v = u->volume, n = 0;
        if (u->muted) { for (int i = 0; i < 14; i++) for (int k = 0; k < 2; k++) { px(38 + i + k, 25 + i, true); px(38 + i + k, 38 - i, true); } }
        else for (int i = 0; i < (v + 33) / 34; i++) { arc(33, 32, 7 + i * 6); arc(33, 32, 8 + i * 6); }
        if (v >= 100) p[n++] = '1';
        if (v >= 10) p[n++] = '0' + v / 10 % 10;
        p[n++] = '0' + v % 10; p[n++] = '%'; p[n] = 0;
        text_m(66, 16, u->muted ? T("Muted", "Без звуку") : T("Volume", "Гучність"), true);
        text_m(66, 28, p, true);
        rframe(66, 42, 54, 9, 4);
        if (v) rfill(68, 44, 5 + v * 45 / 100, 5, 2, true);
        return;
    }
    int waves = u->dir > 0 ? 1 + u->turns % 3 : 3 - u->turns % 3;
    for (int i = 0; i < waves; i++) { arc(33, 32, 7 + i * 6); arc(33, 32, 8 + i * 6); }
    text_m(66, 20, u->dir > 0 ? T("Louder", "Гучніше") : T("Quieter", "Тихіше"), true);
    rfill(66, 40, 18, 4, 1, true);
    if (u->dir > 0) rfill(73, 33, 4, 18, 1, true);
}
static void zoom(const ui_t *u) {
    rframe(0, 0, 128, 64, 6);
    rfill(16, 11, 31, 31, 15, true); rfill(19, 14, 25, 25, 12, false);
    for (int i = 0; i < 13; i++) rfill(40 + i, 35 + i, 5, 5, 2, true);
    rfill(24, 25, 15, 3, 1, true);
    if (u->dir > 0) rfill(30, 19, 3, 15, 1, true);
    text_m(66, 27, u->dir > 0 ? T("Closer", "Ближче") : T("Farther", "Далі"), true);
}
// https://github.com/vitaliifl/Macropad_Ember
static const uint32_t PROGMEM qr[29] = {0x1fc6787f,0x10454641,0x1750905d,0x1743115d,0x175f635d,0x10507841,0x1fd5557f,0x44c00,0x30bcae3,0xdaed2b7,0x105c5c1,0x239d2a9,0x10c91ad3,0x19dfa2a3,0x734df79,0x15898b21,0x6abeb46,0x1dcd9601,0x1308caef,0x54951d,0x1dfaf055,0x316c500,0x759dd7f,0x191c4f41,0xbfd945d,0x163fd65d,0xffbb45d,0x16c05541,0x5c8157f};
static void app_hint(void) {
    rfill(0, 0, 64, 64, 0, true);
    for (int y = 0; y < 58; y++) for (int x = 0; x < 58; x++) if (qr[y / 2] >> (x / 2) & 1) px(x + 3, y + 3, false);
    text_m(70, 10, T("Get the", "Візьміть"), true);
    text_m(70, 22, T("app", "програму"), true);
    text_s(70, 42, T("scan me", "наведіть"), true);
    text_s(70, 51, T("", "камеру"), true);
}
// There and back again, one pixel at a time
static int sway(uint32_t step, int half) { int n = step % (4 * half); return n < 2 * half ? n - half : 3 * half - n; }
static void ui_draw(const ui_t *u) {
    memset(fb, 0, sizeof fb);
    int dx = u->roam ? sway(u->ms / 5000, 26) : 0, dy = u->roam ? sway(u->ms / 13000, 7) : 0;
    switch (u->screen) {
        case UI_GRID: grid(u); break;
        case UI_BAR: bar(u); break;
        case UI_VOLUME: volume(u); break;
        case UI_ZOOM: zoom(u); break;
        case UI_FACE:
            if (!u->roam) rframe(0, 0, 128, 64, 6);
            if (u->track && *u->track) { face(64 + dx, 17, u->ms, false); marquee(48, u->track, u->ms); }
            else face(64 + dx, 25 + dy, u->ms, false);
            break;
        case UI_APP: app_hint(); break;
        case UI_TRACK:
            rframe(0, 0, 128, 64, 6);
            note(55, 11);
            marquee(41, u->track, u->ms);
            break;
        case UI_SLEEP: {
            if (!u->roam) rframe(0, 0, 128, 64, 6);
            if (dx > 14) dx = 14; // room for the letters
            face(56 + dx, 30 + dy, u->ms, true);
            int s = u->ms / 700 % 4;
            if (s > 0) text_s(92 + dx, 24 + dy, "z", true);
            if (s > 1) text_m(99 + dx, 15 + dy, "z", true);
            if (s > 2) text_m(107 + dx, 6 + (dy > -6 ? dy : -6), "Z", true);
            break;
        }
        case UI_HELLO: rframe(0, 0, 128, 64, 6); face(64, 19, 700, false); center_m(64, 47, T("Hello!", "Привіт!"), true); break;
    }
}
