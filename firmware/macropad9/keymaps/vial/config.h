#pragma once
#define VIAL_KEYBOARD_UID {0x9D, 0x4B, 0x17, 0xE2, 0x5C, 0xA8, 0x36, 0xF1}
// Unlock in Vial: first and last key
#define VIAL_UNLOCK_COMBO_ROWS { 0, 2 }
#define VIAL_UNLOCK_COMBO_COLS { 0, 2 }
#define DYNAMIC_KEYMAP_LAYER_COUNT 8
// Second and third press of every key: 20 bytes of settings and 8 layers x 10 keys x 2 codes
#define EECONFIG_USER_DATA_SIZE 340
