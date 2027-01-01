// SPDX-License-Identifier: GPL-2.0-or-later
#include QMK_KEYBOARD_H
#include "ui.h"
#include "link.h"
#include "taps.h"
#include "vial.h"
#include "raw_hid.h"
#include "via.h"
#include "dynamic_keymap.h"
#include "os_detection.h"
#include "osmap.h"

enum custom { ADJ_BRI = QK_KB_0, ADJ_MODE, ADJ_HUE, ADJ_SPD, ADJ_SAT, ADJ_UP, ADJ_DN, ACT_1, ACT_LAST = ACT_1 + 23 }; // ACT_n: the companion runs action n

enum layers { L_MEDIA, L_FUSION, L_FREE, L_SETUP, L_SLICER, L_WEB, L_USER1, L_USER2 };
#define ENC_KEY LT(L_SETUP, KC_MPLY) // one press: play or pause, two: next, three: previous, hold: setup layer
#define PICO_LED GP25
#define RING_FIRST 9
#define RING_COUNT 6
#define SETTINGS_V 0x4D503630

const uint16_t PROGMEM keymaps[][MATRIX_ROWS][MATRIX_COLS] = {
    [L_MEDIA] = LAYOUT(ENC_KEY,
        KC_MUTE, G(KC_D), G(KC_V),
        C(KC_C), C(KC_V), C(KC_Z),
        G(KC_L), LSG(KC_S), KC_CALC),
    [L_FUSION] = LAYOUT(ENC_KEY,
        KC_C, KC_L, KC_R,
        KC_D, KC_T, KC_E,
        KC_F, C(KC_Z), KC_Q),
    [L_FREE] = LAYOUT(ENC_KEY,
        KC_F13, KC_F14, KC_F15,
        KC_F16, KC_F17, KC_F18,
        KC_F19, KC_F20, KC_F21),
    [L_SETUP] = LAYOUT(_______,
        TO(L_MEDIA), TO(L_FUSION), TO(L_FREE),
        RM_TOGG, ADJ_MODE, ADJ_HUE,
        ADJ_SPD, ADJ_SAT, ADJ_BRI),
    [L_SLICER] = LAYOUT(ENC_KEY,
        C(KC_I), KC_A, C(KC_R),
        KC_M, KC_R, KC_S,
        KC_TAB, C(KC_Z), C(KC_G)),
    [L_WEB] = LAYOUT(ENC_KEY,
        A(KC_LEFT), KC_F5, A(KC_RGHT),
        C(KC_T), C(KC_W), C(S(KC_T)),
        C(S(KC_TAB)), C(KC_L), C(KC_TAB)),
    [L_USER1] = LAYOUT(ENC_KEY,
        KC_NO, KC_NO, KC_NO,
        KC_NO, KC_NO, KC_NO,
        KC_NO, KC_NO, KC_NO),
    [L_USER2] = LAYOUT(ENC_KEY,
        KC_NO, KC_NO, KC_NO,
        KC_NO, KC_NO, KC_NO,
        KC_NO, KC_NO, KC_NO),
};

const uint16_t PROGMEM encoder_map[][NUM_ENCODERS][NUM_DIRECTIONS] = {
    [L_MEDIA]  = {ENCODER_CCW_CW(KC_VOLD, KC_VOLU)},
    [L_FUSION] = {ENCODER_CCW_CW(MS_WHLD, MS_WHLU)},
    [L_FREE]   = {ENCODER_CCW_CW(KC_F22, KC_F23)},
    [L_SETUP]  = {ENCODER_CCW_CW(ADJ_DN, ADJ_UP)},
    [L_SLICER] = {ENCODER_CCW_CW(MS_WHLD, MS_WHLU)},
    [L_WEB]    = {ENCODER_CCW_CW(MS_WHLU, MS_WHLD)},
    [L_USER1]  = {ENCODER_CCW_CW(KC_VOLD, KC_VOLU)},
    [L_USER2]  = {ENCODER_CCW_CW(KC_VOLD, KC_VOLU)},
};

static const char *const layer_names[2][DYNAMIC_KEYMAP_LAYER_COUNT] = {
    {"Media", "Fusion 360", "F13-F21", "Settings", "Slicer", "Browser", "Layer 6", "Layer 7"},
    {"Медіа", "Fusion 360", "F13-F21", "Налаштування", "Слайсер", "Браузер", "Шар 6", "Шар 7"},
};
static uint32_t ring_timer, overlay_timer;
static uint8_t  ring_goal, ring_hue; // the shown hue glides towards the goal
static bool     ring_on, overlay_on;
static uint16_t adjust = ADJ_BRI;
extern uint8_t  light_goal; // macropad9.c
static ui_t     ui = {.volume = -1};

// Sent by the companion, kept in RAM only
static char     pc_label[DYNAMIC_KEYMAP_LAYER_COUNT][9][20];
static char     pc_title[DYNAMIC_KEYMAP_LAYER_COUNT][28];
static char     track[121], track_new[121];
static uint32_t link_timer;
static bool     link_on, light_borrowed;
static uint8_t  link_host; // system of the companion, 0 = not told
static uint32_t boot_at; // when the companion asked for the bootloader

static void overlay(ui_screen_t s) {
    ui.screen     = s;
    overlay_on    = true;
    overlay_timer = timer_read32();
}
static uint8_t pct(uint8_t v) { return (uint16_t)v * 100 / 255; }
static void adjust_show(void) {
    switch (adjust) {
        case ADJ_MODE: ui.bar_title = T("Light effect", "Режим світла"); ui.percent = (uint16_t)rgb_matrix_get_mode() * 100 / (RGB_MATRIX_EFFECT_MAX - 1); break;
        case ADJ_HUE: ui.bar_title = T("Color", "Колір"); ui.percent = pct(rgb_matrix_get_hue()); break;
        case ADJ_SPD: ui.bar_title = T("Speed", "Швидкість"); ui.percent = pct(rgb_matrix_get_speed()); break;
        case ADJ_SAT: ui.bar_title = T("Saturation", "Насиченість"); ui.percent = pct(rgb_matrix_get_sat()); break;
        default: ui.bar_title = T("Brightness", "Яскравість"); ui.percent = pct(rgb_matrix_get_val());
    }
    overlay(UI_BAR);
}
static void adjust_step(bool up) {
    switch (adjust) {
        case ADJ_MODE: if (up) rgb_matrix_step(); else rgb_matrix_step_reverse(); break;
        case ADJ_HUE: if (up) rgb_matrix_increase_hue(); else rgb_matrix_decrease_hue(); break;
        case ADJ_SPD: if (up) rgb_matrix_increase_speed(); else rgb_matrix_decrease_speed(); break;
        case ADJ_SAT: if (up) rgb_matrix_increase_sat(); else rgb_matrix_decrease_sat(); break;
        default: if (up) rgb_matrix_increase_val(); else rgb_matrix_decrease_val();
    }
}

enum { IDLE_FACE, IDLE_SLEEP, IDLE_DARK, IDLE_DIM, IDLE_LIGHT_OFF, IDLE_TIMES };
static const uint16_t idle_default[IDLE_TIMES] = {25, 120, 300, 0, 0};
static struct {
    uint32_t magic;
    uint8_t  ukrainian;
    uint8_t  app_seen; // the hint with the QR code is not needed any more
    uint8_t  system;   // 0 find out, 1 Windows, 2 macOS
    uint8_t  spare;
    // Seconds without a touch, 0 = never: eyes look around, eyes close, screen goes dark, light dims, light goes out. Then percent of the dimmed light.
    uint16_t idle[IDLE_TIMES];
    uint16_t dim;
    uint16_t taps[DYNAMIC_KEYMAP_LAYER_COUNT][10][2];
} saved;
_Static_assert(sizeof saved == EECONFIG_USER_DATA_SIZE, "EECONFIG_USER_DATA_SIZE");

static void saved_defaults(void) {
    memset(&saved, 0, sizeof saved);
    saved.magic = SETTINGS_V;
    memcpy(saved.idle, idle_default, sizeof saved.idle);
    saved.dim = 25;
    for (uint8_t l = 0; l < DYNAMIC_KEYMAP_LAYER_COUNT; l++) {
        if (l == L_SETUP) continue;
        saved.taps[l][9][0] = KC_MNXT;
        saved.taps[l][9][1] = KC_MPRV;
    }
    eeconfig_update_user_datablock(&saved, 0, sizeof saved);
}
static void saved_byte(uint8_t *b, uint8_t v) {
    if (*b == v) return;
    *b = v;
    eeconfig_update_user_datablock(b, b - (uint8_t *)&saved, 1);
}
// How long nobody touched the pad, against one of the times above
static bool idle_for(uint8_t what) { return saved.idle[what] && last_input_activity_elapsed() > saved.idle[what] * 1000UL; }
static bool mac_key(uint16_t keycode, bool pressed);
static void taps_down(uint16_t kc) { if (!mac_key(kc, true)) vial_keycode_down(kc); }
static void taps_up(uint16_t kc) { if (!mac_key(kc, false)) vial_keycode_up(kc); }
static void taps_tap(uint16_t kc) {
    if (!mac_key(kc, true)) { vial_keycode_tap(kc); return; }
    wait_ms(10);
    mac_key(kc, false);
}

static void copy_text(char *dst, uint8_t size, const uint8_t *src, uint8_t len) {
    uint8_t n = 0;
    while (n < size - 1 && n < len && src[n]) { dst[n] = src[n]; n++; }
    // Never leave half of a two-byte letter at the end
    if (n && ((uint8_t)dst[n - 1] & 0xC0) == 0xC0) n--;
    dst[n] = 0;
}
static void light_from(const uint8_t *d) {
    if (d[0] > 0 && d[0] < RGB_MATRIX_EFFECT_MAX) rgb_matrix_mode_noeeprom(d[0]);
    rgb_matrix_sethsv_noeeprom(d[1], d[2], d[3]);
    rgb_matrix_set_speed_noeeprom(d[4]);
}
static void light_restore(void) {
    if (light_borrowed) rgb_matrix_reload_from_eeprom();
    light_borrowed = false;
}
static void link_lost(void) {
    link_on   = false;
    link_host = 0;
    os_flip   = true;
    ui.volume = -1;
    track[0]  = 0;
    light_restore();
}

// VIA passes every command that it doesn't know here, and sends the buffer back afterwards
void raw_hid_receive_kb(uint8_t *data, uint8_t length) {
    if (data[0] != LINK_ID || length < 32) { data[0] = id_unhandled; return; }
    link_on    = true;
    link_timer = timer_read32();
    switch (data[1]) {
        case LINK_HELLO:
            data[2]  = LINK_PROTOCOL;
            data[3]  = DYNAMIC_KEYMAP_LAYER_COUNT;
            data[4]  = get_highest_layer(layer_state);
            data[5]  = RGB_MATRIX_EFFECT_MAX;
            data[6]  = rgb_matrix_get_mode();
            data[7]  = rgb_matrix_get_hue();
            data[8]  = rgb_matrix_get_sat();
            data[9]  = rgb_matrix_get_val();
            data[10] = rgb_matrix_get_speed();
            data[11] = rgb_matrix_is_enabled();
            data[12] = LINK_FIRMWARE;
            data[13] = saved.ukrainian;
            data[14] = os_mac;
            data[15] = saved.system;
            saved_byte(&saved.app_seen, 1);
            break;
        case LINK_LAYER:
            // Not while the setup layer is held down
            if (data[2] < DYNAMIC_KEYMAP_LAYER_COUNT && data[2] != L_SETUP && !layer_state_is(L_SETUP)) layer_move(data[2]);
            data[4] = get_highest_layer(layer_state);
            break;
        case LINK_VOLUME: {
            uint8_t v = data[2] > 100 ? 100 : data[2];
            bool    m = data[3];
            bool changed = ui.volume >= 0 && (ui.volume != v || ui.muted != m);
            ui.volume = v;
            ui.muted  = m;
            if (changed) overlay(UI_VOLUME);
            break;
        }
        case LINK_TRACK: {
            uint8_t off = data[2], len = data[3], total = data[4];
            if (len > 27 || total > 120 || off + len > total) break;
            memcpy(track_new + off, data + 5, len);
            if (off + len == total) {
                track_new[total] = 0;
                bool changed = strcmp(track, track_new) != 0;
                strcpy(track, track_new);
                if (changed && total) overlay(UI_TRACK);
            }
            break;
        }
        case LINK_LABEL:
            if (data[2] < DYNAMIC_KEYMAP_LAYER_COUNT && data[3] < 9) copy_text(pc_label[data[2]][data[3]], 20, data + 4, 28);
            break;
        case LINK_TITLE:
            if (data[2] < DYNAMIC_KEYMAP_LAYER_COUNT) copy_text(pc_title[data[2]], 28, data + 3, 29);
            break;
        case LINK_LIGHT:
            light_borrowed = true;
            light_from(data + 2);
            break;
        case LINK_LIGHT_SAVED: light_restore(); break;
        case LINK_LIGHT_STORE:
            light_borrowed = false;
            if (data[2] > 0 && data[2] < RGB_MATRIX_EFFECT_MAX) rgb_matrix_mode(data[2]);
            rgb_matrix_sethsv(data[3], data[4], data[5]);
            rgb_matrix_set_speed(data[6]);
            break;
        case LINK_ENC_GET:
            if (data[2] >= DYNAMIC_KEYMAP_LAYER_COUNT) break;
            for (uint8_t cw = 0; cw < 2; cw++) {
                uint16_t kc = dynamic_keymap_get_encoder(data[2], 0, cw);
                data[4 + cw * 2] = kc >> 8;
                data[5 + cw * 2] = kc & 0xFF;
            }
            break;
        case LINK_ENC_SET:
            if (data[2] < DYNAMIC_KEYMAP_LAYER_COUNT && data[3] < 2) dynamic_keymap_set_encoder(data[2], 0, data[3], (data[4] << 8) | data[5]);
            break;
        case LINK_TAPS_GET:
            for (uint8_t i = 0; i < 6; i++) {
                for (uint8_t t = 0; t < 2; t++) {
                    uint16_t kc = data[2] < DYNAMIC_KEYMAP_LAYER_COUNT && data[3] + i < 10 ? saved.taps[data[2]][data[3] + i][t] : 0;
                    data[4 + i * 4 + t * 2] = kc >> 8;
                    data[5 + i * 4 + t * 2] = kc & 0xFF;
                }
            }
            break;
        case LINK_TAPS_SET:
            if (data[2] < DYNAMIC_KEYMAP_LAYER_COUNT && data[3] < 10 && data[4] < 2) {
                uint16_t *t = &saved.taps[data[2]][data[3]][data[4]];
                *t = (data[5] << 8) | data[6];
                eeconfig_update_user_datablock(t, (uint8_t *)t - (uint8_t *)&saved, sizeof *t);
            }
            break;
        case LINK_LANGUAGE:
            saved_byte(&saved.ukrainian, data[2] ? 1 : 0);
            ui_uk = saved.ukrainian;
            break;
        case LINK_BOOTLOADER:
            // The four letters keep a stray message from doing this
            if (!memcmp(data + 2, "BOOT", 4)) boot_at = timer_read32() | 1;
            else data[0] = id_unhandled;
            break;
        case LINK_IDLE_GET:
            for (uint8_t i = 0; i < IDLE_TIMES; i++) { data[2 + i * 2] = saved.idle[i] >> 8; data[3 + i * 2] = saved.idle[i] & 0xFF; }
            data[12] = saved.dim;
            break;
        case LINK_IDLE_SET:
            for (uint8_t i = 0; i < IDLE_TIMES; i++) saved.idle[i] = (data[2 + i * 2] << 8) | data[3 + i * 2];
            saved.dim = data[12] > 100 ? 100 : data[12];
            eeconfig_update_user_datablock(saved.idle, (uint8_t *)saved.idle - (uint8_t *)&saved, sizeof saved.idle + sizeof saved.dim);
            break;
        case LINK_HOST:
            link_host = data[2];
            os_flip   = data[3];
            break;
        case LINK_SYSTEM:
            if (data[2] <= 2) saved_byte(&saved.system, data[2]);
            break;
        case LINK_BYE: link_lost(); break;
        default: data[0] = id_unhandled;
    }
}

layer_state_t layer_state_set_user(layer_state_t state) {
    if (!layer_state_cmp(state, L_SETUP)) adjust = ADJ_BRI; // the knob starts with brightness every time
    return state;
}

void keyboard_post_init_user(void) {
    gpio_set_pin_output(PICO_LED);
    gpio_write_pin_low(PICO_LED);
    if (eeconfig_is_user_datablock_valid()) eeconfig_read_user_datablock(&saved, 0, sizeof saved);
    if (saved.magic != SETTINGS_V) saved_defaults();
    ui_uk = saved.ukrainian;
}

// Two and three presses. True when the event is used up here.
static bool several_presses(uint16_t keycode, keyrecord_t *record) {
    keypos_t pos = record->event.key;
    if (IS_ENCODEREVENT(record->event) || pos.row >= MATRIX_ROWS || pos.col >= MATRIX_COLS) return false; // a turn, or a code sent by taps_fire
    uint8_t key = pos.row * MATRIX_COLS + pos.col;
    if (!record->event.pressed) return taps_release(key);
    if (IS_QK_LAYER_TAP(keycode)) {
        if (!record->tap.count) { taps_fire(); return false; } // held
        keycode = QK_LAYER_TAP_GET_TAP_KEYCODE(keycode);
    }
    uint8_t   layer = layer_switch_get_layer(pos);
    uint16_t *t     = saved.taps[layer < DYNAMIC_KEYMAP_LAYER_COUNT ? layer : 0][key < 10 ? key : 0];
    if (!t[0] && !t[1]) { taps_fire(); return false; }
    taps_press(key, keycode, t[0], t[1], timer_read32());
    return true;
}

// Keys that go out as something else on a Mac. Remembered, so that the release fits even if the layer or the system has changed.
static bool mac_key(uint16_t keycode, bool pressed) {
    static struct { uint16_t kc, sent; } held[6];
    if (!pressed) {
        for (uint8_t i = 0; i < ARRAY_SIZE(held); i++) {
            if (!held[i].sent || held[i].kc != keycode) continue;
            unregister_code16(held[i].sent);
            held[i].sent = 0;
            return true;
        }
        return false;
    }
    if (os_mac && link_on) {
        int8_t open = keycode == KC_CALC ? 0 : keycode == KC_MYCM ? 1 : keycode == KC_MAIL ? 2 : keycode == KC_WHOM ? 3 : -1;
        if (open >= 0) {
            uint8_t msg[32] = {LINK_ID, LINK_EVENT_OPEN, open};
            raw_hid_send(msg, sizeof msg);
            return true;
        }
    }
    uint16_t sent = os_key(keycode, IS_LAYER_ON(L_WEB));
    if (sent == keycode) return false;
    for (uint8_t i = 0; i < ARRAY_SIZE(held); i++) {
        if (held[i].sent) continue;
        held[i].kc   = keycode;
        held[i].sent = sent;
        register_code16(sent);
        return true;
    }
    tap_code16(sent);
    return true;
}

bool process_record_user(uint16_t keycode, keyrecord_t *record) {
    if (IS_ENCODEREVENT(record->event)) {
        if (record->event.pressed) {
            ring_goal += record->event.type == ENCODER_CW_EVENT ? 10 : -10;
            ring_timer = timer_read32();
            ring_on    = true;
            ui.dir     = record->event.type == ENCODER_CW_EVENT ? 1 : -1;
            ui.turns++;
            if (keycode == KC_VOLU || keycode == KC_VOLD) { ui.dir = keycode == KC_VOLU ? 1 : -1; overlay(UI_VOLUME); }
            if ((keycode == MS_WHLU || keycode == MS_WHLD) && !IS_LAYER_ON(L_WEB)) { ui.dir = keycode == MS_WHLU ? 1 : -1; overlay(UI_ZOOM); }
        }
    } else if (record->event.pressed) {
        overlay_on = false;
    }
    if (several_presses(keycode, record)) return false;
    if (keycode >= ACT_1 && keycode <= ACT_LAST) {
        if (record->event.pressed) {
            uint8_t msg[32] = {LINK_ID, LINK_EVENT_ACTION, keycode - ACT_1};
            raw_hid_send(msg, sizeof msg);
        }
        return false;
    }
    if (keycode >= ADJ_BRI && keycode <= ADJ_DN) {
        // A light set by the companion for one program is not what the knob should save
        if (record->event.pressed) light_restore();
        if (record->event.pressed) {
            if (keycode == ADJ_UP || keycode == ADJ_DN) adjust_step(keycode == ADJ_UP);
            else adjust = keycode;
            adjust_show();
        }
        return false;
    }
    return !mac_key(keycode, record->event.pressed);
}

// Bare-board test: the green LED on the Pico is on while any key is held
void housekeeping_task_user(void) {
    taps_task(timer_read32());
    if (boot_at && timer_elapsed32(boot_at) > 150) reset_keyboard(); // the answer has left by now
    if (link_on && timer_elapsed32(link_timer) > LINK_TIMEOUT) link_lost();
    // The choice in the settings, or what the companion says, or how the computer greeted the pad
    uint8_t os = saved.system ? saved.system : link_host ? link_host : detected_host_os() == OS_MACOS || detected_host_os() == OS_IOS ? 2 : 1;
    os_mac = os == 2;
    light_goal = idle_for(IDLE_LIGHT_OFF) ? 0 : idle_for(IDLE_DIM) ? saved.dim * 255 / 100 : 255;
    bool any = false;
    for (uint8_t r = 0; r < MATRIX_ROWS; r++) any |= matrix_get_row(r) != 0;
    gpio_write_pin(PICO_LED, any);
}

// The driver in macropad9.c limits the total current
bool rgb_matrix_indicators_advanced_user(uint8_t led_min, uint8_t led_max) {
    const uint8_t v = RGB_MATRIX_MAXIMUM_BRIGHTNESS;
    if (!rgb_matrix_is_enabled()) return false;
    for (uint8_t r = 0; r < 3; r++) {
        for (uint8_t c = 0; c < MATRIX_COLS; c++) {
            if (matrix_get_row(r) & ((matrix_row_t)1 << c)) {
                RGB_MATRIX_INDICATOR_SET_COLOR(g_led_config.matrix_co[r][c], v, v, v);
            }
        }
    }
    // Whole ring in one colour that glides round the colour wheel with the knob
    if (ring_on && timer_elapsed32(ring_timer) > 2000) ring_on = false;
    if (ring_on) {
        int8_t diff = ring_goal - ring_hue;
        if (led_min == 0 && diff) ring_hue += diff / 6 ? diff / 6 : (diff > 0 ? 1 : -1);
        rgb_t c = hsv_to_rgb((hsv_t){ring_hue, 255, rgb_matrix_get_val()});
        for (uint8_t i = 0; i < RING_COUNT; i++) RGB_MATRIX_INDICATOR_SET_COLOR(RING_FIRST + i, c.r, c.g, c.b);
    }
    return false;
}

// Short name of whatever is assigned right now, so Vial changes show up too
static void key_label(uint16_t kc, uint8_t layer, char *out) {
    static const struct { uint16_t kc; const char *en, *uk; } cad[] = {
        {KC_C, "Circle", "Коло"}, {KC_L, "Line", "Лінія"}, {KC_R, "Rect", "Прямок"}, {KC_D, "Dim", "Розмір"}, {KC_T, "Trim", "Обріз"}, {KC_E, "Extrude", "Видавл"}, {KC_F, "Fillet", "Скругл"}, {KC_Q, "Pull", "Тягни"},
    };
    static const struct { uint16_t kc; const char *en, *uk; } names[] = {
        {KC_MPRV, "Prev", "Назад"}, {KC_MPLY, "Play", "Пауза"}, {KC_MNXT, "Next", "Далі"}, {KC_MUTE, "Mute", "Тиша"}, {KC_MSTP, "Stop", "Стоп"},
        {KC_VOLU, "Vol+", "Гучн+"}, {KC_VOLD, "Vol-", "Гучн-"}, {KC_CALC, "Calc", "Кальк"}, {KC_ENT, "Enter", "Enter"}, {KC_ESC, "Esc", "Esc"},
        {KC_SPC, "Space", "Пробіл"}, {KC_TAB, "Tab", "Tab"}, {KC_BSPC, "Bksp", "Стерти"}, {KC_DEL, "Del", "Del"}, {KC_PSCR, "PrtSc", "PrtSc"},
        {C(KC_C), "Copy", "Копія"}, {C(KC_V), "Paste", "Вставка"}, {C(KC_X), "Cut", "Виріз"}, {C(KC_Z), "Undo", "Відміна"}, {C(KC_Y), "Redo", "Повтор"}, {C(KC_S), "Save", "Зберег"}, {C(KC_A), "All", "Все"},
        {G(KC_L), "Lock", "Замок"}, {G(KC_D), "Desktop", "Стіл"}, {G(KC_V), "Clipbrd", "Буфер"}, {G(KC_E), "Files", "Теки"}, {LSG(KC_S), "Snip", "Знімок"},
        {TO(0), "Media", "Медіа"}, {TO(1), "Fusion", "Fusion"}, {TO(2), "F-keys", "F-кл"},
        {RM_TOGG, "Light", "Світло"}, {RM_NEXT, "Effect+", "Режим+"}, {RM_PREV, "Effect-", "Режим-"}, {RM_SPDU, "Speed+", "Швид+"}, {RM_SPDD, "Speed-", "Швид-"},
        {ADJ_BRI, "Bright", "Яскр"}, {ADJ_MODE, "Effect", "Режим"}, {ADJ_HUE, "Color", "Колір"}, {ADJ_SPD, "Speed", "Швидк"}, {ADJ_SAT, "Satur", "Насич"},
        {A(KC_LEFT), "Back", "Назад"}, {A(KC_RGHT), "Forward", "Вперед"}, {KC_F5, "Reload", "Онови"}, {C(KC_T), "New tab", "Нова"}, {C(KC_W), "Close", "Закрий"}, {C(S(KC_T)), "Reopen", "Поверни"},
        {C(S(KC_TAB)), "Tab <", "Вкл <"}, {C(KC_TAB), "Tab >", "Вкл >"}, {C(KC_L), "Address", "Адреса"}, {C(KC_F), "Find", "Пошук"},
        {KC_NO, "-", "-"}, {KC_TRNS, "-", "-"},
    };
    static const struct { uint16_t kc; const char *en, *uk; } slicer[] = {
        {C(KC_I), "Import", "Імпорт"}, {KC_A, "Arrange", "Розклад"}, {C(KC_R), "Slice", "Нарізка"}, {KC_M, "Move", "Рух"}, {KC_R, "Rotate", "Поворот"}, {KC_S, "Scale", "Масштаб"}, {KC_TAB, "View", "Вигляд"}, {C(KC_G), "G-code", "G-код"},
    };
    if (layer == L_SLICER) for (uint8_t i = 0; i < ARRAY_SIZE(slicer); i++) if (slicer[i].kc == kc) { strcpy(out, T(slicer[i].en, slicer[i].uk)); return; }
    if (layer == L_FUSION) for (uint8_t i = 0; i < ARRAY_SIZE(cad); i++) if (cad[i].kc == kc) { strcpy(out, T(cad[i].en, cad[i].uk)); return; }
    if (os_mac && kc == G(KC_V)) { strcpy(out, T("Search", "Пошук")); return; }
    for (uint8_t i = 0; i < ARRAY_SIZE(names); i++) if (names[i].kc == kc) { strcpy(out, T(names[i].en, names[i].uk)); return; }
    if (os_mac) kc = os_key(kc, layer == L_WEB);
    char *p = out;
    if (kc >= QK_MODS && kc <= QK_MODS_MAX) {
        uint8_t m = QK_MODS_GET_MODS(kc);
        if (m & 1) *p++ = os_mac ? '^' : 'C';
        if (m & 2) *p++ = 'S';
        if (m & 4) *p++ = os_mac ? 'O' : 'A'; // Option
        if (m & 8) *p++ = os_mac ? 'C' : 'G'; // Cmd
        *p++ = '+';
        kc = QK_MODS_GET_BASIC_KEYCODE(kc);
    }
    if (kc >= KC_A && kc <= KC_Z) *p++ = 'A' + (kc - KC_A);
    else if (kc >= KC_1 && kc <= KC_0) *p++ = kc == KC_0 ? '0' : '1' + (kc - KC_1);
    else if ((kc >= KC_F1 && kc <= KC_F12) || (kc >= KC_F13 && kc <= KC_F24)) {
        uint8_t n = kc <= KC_F12 ? kc - KC_F1 + 1 : kc - KC_F13 + 13;
        *p++ = 'F';
        if (n >= 10) *p++ = '0' + n / 10;
        *p++ = '0' + n % 10;
    } else if (kc >= ACT_1 && kc <= ACT_LAST) { strcpy(p, T("Action", "Дія")); return; }
    else *p++ = '*';
    *p = 0;
}

bool oled_task_user(void) {
    uint32_t idle  = last_input_activity_elapsed();
    uint8_t  layer = get_highest_layer(layer_state);
    if (idle_for(IDLE_DARK)) { // any input wakes it
        if (is_oled_on()) oled_off();
        return false;
    }
    if (overlay_on && timer_elapsed32(overlay_timer) > (ui.screen == UI_TRACK ? 5000 : 1200)) overlay_on = false;
    ui.ms    = timer_read32();
    ui.track = track;
    if (overlay_on && ui.screen == UI_TRACK) ui.ms = timer_elapsed32(overlay_timer) < 900 ? 0 : timer_elapsed32(overlay_timer) - 900;
    if (!overlay_on) {
        if (ui.ms < 2200) ui.screen = UI_HELLO;
        else if (!saved.app_seen && idle > 6000 && layer != L_SETUP) ui.screen = UI_APP;
        else if (idle_for(IDLE_SLEEP)) ui.screen = UI_SLEEP;
        else if (idle_for(IDLE_FACE) && layer != L_SETUP) ui.screen = UI_FACE;
        else ui.screen = UI_GRID;
    }
    if (ui.screen == UI_GRID) {
        ui.title    = pc_title[layer][0] ? pc_title[layer] : layer_names[ui_uk][layer];
        if (layer == L_SETUP && os_mac && !pc_title[layer][0]) ui.title = T("Settings Mac", "Налаштування Mac");
        ui.layer    = layer;
        ui.pressed  = 0;
        ui.multi    = 0;
        ui.selected = -1;
        for (uint8_t i = 0; i < 9; i++) {
            uint16_t kc = keymap_key_to_keycode(layer, (keypos_t){.row = i / 3, .col = i % 3});
            if (pc_label[layer][i][0]) strcpy(ui.label[i], pc_label[layer][i]);
            else key_label(kc, layer, ui.label[i]);
            if (matrix_get_row(i / 3) >> (i % 3) & 1) ui.pressed |= 1 << i;
            if (saved.taps[layer][i][0] || saved.taps[layer][i][1]) ui.multi |= 1 << i;
            if (layer == L_SETUP && kc == adjust) ui.selected = i;
        }
    }
    // A picture that stays for hours would burn into the screen: it gets darker, loses its frame and wanders
    bool resting = ui.screen == UI_FACE || ui.screen == UI_SLEEP;
    ui.roam = resting && idle > 300000;
    oled_set_brightness(resting ? 40 : OLED_BRIGHTNESS);
    ui_draw(&ui);
    if (!is_oled_on()) oled_on();
    oled_set_cursor(0, 0);
    oled_write_raw((const char *)fb, sizeof fb);
    return false;
}
