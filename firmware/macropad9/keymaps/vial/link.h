// SPDX-License-Identifier: GPL-2.0-or-later
// Link with the PC companion over the same raw HID channel that Vial uses.
// PC -> pad, 32 bytes: [0xD9, command, ...]. The pad answers every one. Pad -> PC event: [0xD9, 0x81, action].
#pragma once
#define LINK_ID 0xD9
#define LINK_PROTOCOL 2
#define LINK_FIRMWARE 7 // goes up with every release
enum link_cmd {
    LINK_HELLO = 0x01,  // -> [2] protocol, [3] layer count, [4] current layer, [5] effect count, [6..10] mode, h, s, v, speed, [11] light on, [12] firmware number, [13] Ukrainian, [14] works as for a Mac, [15] chosen system
    LINK_LAYER = 0x02,  // [2] layer
    LINK_VOLUME = 0x03, // [2] percent, [3] muted
    LINK_TRACK = 0x04,  // [2] offset, [3] length, [4] total length, [5..] UTF-8
    LINK_LABEL = 0x05,  // [2] layer, [3] key 0..8, [4..] UTF-8, zero-terminated. Empty = automatic
    LINK_TITLE = 0x06,  // [2] layer, [3..] UTF-8, zero-terminated. Empty = automatic
    LINK_LIGHT = 0x07,  // [2] effect, h, s, v, speed: until LINK_LIGHT_SAVED
    LINK_LIGHT_SAVED = 0x08,
    LINK_LIGHT_STORE = 0x09, // like LINK_LIGHT, but kept after power-off
    LINK_BYE = 0x0A,
    LINK_ENC_GET = 0x0B, // [2] layer -> [4..5] left, [6..7] right keycode, high byte first
    LINK_ENC_SET = 0x0C, // [2] layer, [3] 0 left / 1 right, [4..5] keycode
    LINK_TAPS_GET = 0x0D, // [2] layer, [3] first key -> [4..27] six keys: codes of two and three presses
    LINK_TAPS_SET = 0x0E, // [2] layer, [3] key 0..9 (9 = knob), [4] 0 two / 1 three presses, [5..6] code
    LINK_LANGUAGE = 0x0F,   // [2] 0 English, 1 Ukrainian
    LINK_BOOTLOADER = 0x10, // [2..5] "BOOT": restart as the RPI-RP2 drive
    LINK_IDLE_GET = 0x11,   // -> struct idle from [2], numbers with the high byte first
    LINK_IDLE_SET = 0x12,   // the same, kept after power-off
    LINK_HOST = 0x13,       // [2] the companion runs on: 1 Windows, 2 macOS, [3] natural scrolling. Until it says goodbye
    LINK_SYSTEM = 0x14,     // [2] 0 find out by itself, 1 Windows, 2 macOS. Kept after power-off
    LINK_EVENT_ACTION = 0x81,
    LINK_EVENT_OPEN = 0x82, // [2] 0 calculator, 1 files, 2 mail, 3 browser: keys that macOS doesn't know
};
#define LINK_TIMEOUT 6000 // ms without a message: the companion is gone
