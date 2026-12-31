// SPDX-License-Identifier: GPL-2.0-or-later
// OLED wiring test: bit-banged I2C on GP16/GP17, result on the Pico LED and as typed text
#include QMK_KEYBOARD_H
const uint16_t PROGMEM keymaps[][MATRIX_ROWS][MATRIX_COLS] = {[0] = LAYOUT(KC_NO, KC_NO, KC_NO, KC_NO, KC_NO, KC_NO, KC_NO, KC_NO, KC_NO, KC_NO)};
#define LED GP25
static pin_t sda, scl;
static bool swapped;
static uint8_t addr, code; // code 0 = answered
static void d(void) { wait_us(6); }
static void hi(pin_t p) { gpio_set_pin_input_high(p); d(); }
static void lo(pin_t p) { gpio_write_pin_low(p); gpio_set_pin_output(p); gpio_write_pin_low(p); d(); }
static void start(void) { hi(sda); hi(scl); lo(sda); lo(scl); }
static void stop(void) { lo(sda); hi(scl); hi(sda); }
static bool wr(uint8_t b) {
    for (uint8_t i = 0; i < 8; i++) { if (b & 0x80) hi(sda); else lo(sda); hi(scl); lo(scl); b <<= 1; }
    hi(sda); hi(scl); bool ack = !gpio_read_pin(sda); lo(scl);
    return ack;
}
static bool ping(uint8_t a) { start(); bool ok = wr(a << 1); stop(); return ok; }
static bool pulled_up(pin_t p) { gpio_set_pin_input_low(p); wait_us(300); bool h = gpio_read_pin(p); gpio_set_pin_input_high(p); return h; }
static bool stuck(pin_t p) { gpio_set_pin_input_high(p); wait_us(300); return !gpio_read_pin(p); }
static bool find(pin_t a, pin_t b) {
    sda = a; scl = b;
    for (uint8_t i = 0; i < 9; i++) { hi(sda); lo(scl); hi(scl); } // free a stuck slave
    stop();
    if (ping(0x3C)) { addr = 0x3C; return true; }
    if (ping(0x3D)) { addr = 0x3D; return true; }
    return false;
}
static void light_up(void) {
    static const uint8_t c[] = {0xAE, 0xD5, 0x80, 0xA8, 0x3F, 0xD3, 0x00, 0x40, 0x8D, 0x14, 0xDA, 0x12, 0x81, 0xCF, 0xD9, 0xF1, 0xDB, 0x40, 0xA5, 0xA6, 0xAF};
    start(); wr(addr << 1); wr(0x00);
    for (uint8_t i = 0; i < sizeof(c); i++) wr(c[i]);
    stop();
}
static void test(void) {
    addr = 0; swapped = false;
    if (stuck(GP16) || stuck(GP17)) { code = 5; return; }
    bool a = pulled_up(GP16), b = pulled_up(GP17);
    if (find(GP16, GP17)) { code = 0; light_up(); return; }
    if (find(GP17, GP16)) { code = 0; swapped = true; light_up(); return; }
    code = (!a && !b) ? 1 : !a ? 2 : !b ? 3 : 4;
}
void keyboard_post_init_user(void) { gpio_set_pin_output(LED); gpio_write_pin_low(LED); }
void housekeeping_task_user(void) {
    static uint32_t t; static uint8_t step;
    if (timer_elapsed32(t) < 250) return;
    t = timer_read32();
    if (step == 0) test();
    // solid = found, slow heartbeat gap = found but swapped, N blinks = fault code
    if (code == 0) { gpio_write_pin(LED, !(swapped && step < 2)); step = (step + 1) % 8; return; }
    gpio_write_pin(LED, step < code * 2 && !(step & 1));
    step = (step + 1) % (code * 2 + 6);
}
bool process_record_user(uint16_t kc, keyrecord_t *r) {
    if (r->event.pressed) {
        test();
        if (code == 0) { send_string("OLED OK 0x"); send_byte(addr); if (swapped) send_string(" SDA-SCK SWAPPED"); }
        else { send_string("OLED FAIL CODE "); send_byte(code); }
        send_string("\n");
    }
    return false;
}
