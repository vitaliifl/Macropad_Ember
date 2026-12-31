// SPDX-License-Identifier: GPL-2.0-or-later
#pragma once
// OLED: SDA GP16, SCK GP17 (I2C0)
#define I2C_DRIVER I2CD0
#define I2C1_SDA_PIN GP16
#define I2C1_SCL_PIN GP17
#define OLED_DISPLAY_128X64
#define OLED_BRIGHTNESS 128
#define OLED_TIMEOUT 0 // handled in the keymap
#define RP2040_BOOTLOADER_DOUBLE_TAP_RESET
#define RP2040_BOOTLOADER_DOUBLE_TAP_RESET_TIMEOUT 500U
#define USB_MAX_POWER_CONSUMPTION 500
#define TAPPING_TERM 200
#define WS2812_LED_COUNT 15
// LED power budget. 20 mA per colour channel is a cautious figure for a 5050 LED.
#define LED_BUDGET_MA 430
#define LED_CHANNEL_MA 20
#define RGB_MATRIX_SPD_STEP 8
