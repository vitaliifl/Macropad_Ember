// SPDX-License-Identifier: GPL-2.0-or-later
// One set of keys for Windows and macOS. Keys are stored as for Windows and turned into their Mac twins when they are sent:
// Ctrl and Cmd change places, and shortcuts that the two systems have in different spots are looked up below.
// Shortcuts with a right-hand modifier skip the table, so any Mac shortcut can be had. No QMK calls, so it is tested on a PC.
#pragma once
static bool os_mac;       // the computer is a Mac
static bool os_flip = true; // its "natural scrolling" turns the wheel round

static uint16_t os_swap(uint16_t kc) {
    if (kc >= QK_MODS && kc <= QK_MODS_MAX) {
        uint16_t c = kc & QK_LCTL, g = kc & QK_LGUI; // the bit for the right hand stays where it is
        kc &= ~(QK_LCTL | QK_LGUI);
        return kc | (c ? QK_LGUI : 0) | (g ? QK_LCTL : 0);
    }
    switch (kc) {
        case KC_LCTL: return KC_LGUI;
        case KC_LGUI: return KC_LCTL;
        case KC_RCTL: return KC_RGUI;
        case KC_RGUI: return KC_RCTL;
    }
    return kc;
}
static uint16_t os_key(uint16_t kc, bool browser) {
    if (!os_mac) return kc;
    switch (kc) {
        case G(KC_D): return KC_F11;                // show desktop
        case G(KC_L): return C(G(KC_Q));            // lock
        case G(KC_V): return G(KC_SPC);             // no clipboard history there: Spotlight
        case G(KC_E): return A(G(KC_SPC));          // Finder
        case LSG(KC_S): return LSG(C(KC_4));        // piece of the screen to the clipboard
        case C(KC_Y): return LSG(KC_Z);             // redo
        case C(KC_TAB):
        case C(S(KC_TAB)): return kc;               // the same on both
        case A(KC_LEFT): return G(KC_LBRC);         // back
        case A(KC_RGHT): return G(KC_RBRC);         // forward
        case KC_F5: return browser ? G(KC_R) : kc;  // reload
        case MS_WHLU: return os_flip ? MS_WHLD : kc;
        case MS_WHLD: return os_flip ? MS_WHLU : kc;
        case MS_WHLL: return os_flip ? MS_WHLR : kc;
        case MS_WHLR: return os_flip ? MS_WHLL : kc;
    }
    return os_swap(kc);
}
