// SPDX-License-Identifier: GPL-2.0-or-later
#pragma once
#include <stdint.h>
// Scale (0..256) that keeps the sum of all channel values within the budget
static inline uint16_t led_scale(uint32_t sum, uint32_t budget_ma, uint32_t channel_ma) {
    uint32_t max_sum = budget_ma * 255 / channel_ma;
    return sum <= max_sum ? 256 : (uint16_t)(max_sum * 256 / sum);
}
