/*
 * SPDX-License-Identifier: GPL-3.0-or-later
 * Copyright (c) 2026 Jhe-An Lee
 */

use crate::linux::display::DisplayMode;

// Generates an EDID 1.4 block
pub fn generate_edid(mode: &DisplayMode) -> Option<[u8; 128]> {
    let (width, height) = (mode.width & !1, mode.height & !1);

    if !(320..=4095).contains(&width)
        || !(200..=4095).contains(&height)
        || mode.refresh_rate < 24
        || mode.refresh_rate > 240
    {
        return None;
    }

    let mut buffer = [0u8; 128];

    // buffer[..8] header
    // buffer[8..10] vendor placeholder: "NUL"
    buffer[..10].copy_from_slice(&[0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x00, 0x3A, 0xAC]);

    // buffer[17] manufacture date placeholder: 2026
    // buffer[18..20] EDID version 1.4
    // buffer[20] digital 8-bit; interface placeholder: DisplayPort
    buffer[17..21].copy_from_slice(&[36, 0x01, 0x04, 0xA5]);

    // buffer[21..23] physical screen size: undefined
    // buffer[23] gamma; LLM generated magic number
    // buffer[24] feature flags: sRGB, timing mode specified
    // buffer[25..35] sRGB
    buffer[23..35].copy_from_slice(&[
        120, 0x06, 0xEE, 0x91, 0xA3, 0x54, 0x4C, 0x99, 0x26, 0x0F, 0x50, 0x54,
    ]);

    // unused standard timing information
    buffer[38..54].fill(0x01);

    // detailed timing descriptor
    let line_us = (1e6 / mode.refresh_rate as f64 - 460.0) / height as f64;
    let v_blank = ((460.0 / line_us) as u32 + 1).max(19);
    let clock = (width + 160) as u64 * (height + v_blank) as u64 * mode.refresh_rate as u64;
    let clock = (clock + 5_000) / 10_000;
    let [clock_low, clock_high] = u16::try_from(clock).ok()?.to_le_bytes();
    buffer[54..72].copy_from_slice(&[
        clock_low,
        clock_high,
        width as u8,
        160,
        ((width >> 8) << 4) as u8,
        height as u8,
        v_blank as u8,
        (((height >> 8) << 4) | (v_blank >> 8)) as u8,
        48,
        32,
        0x3A,
        0,
        0,
        0,
        0,
        0,
        0,
        0x1A,
    ]);

    // name
    buffer[72..77].copy_from_slice(&[0x00, 0x00, 0x00, 0xFC, 0x00]);
    buffer[77..89].copy_from_slice(b"Unfurl Virt\n");

    // dummy descriptors
    buffer[93] = 0x10;
    buffer[111] = 0x10;

    // checksum
    buffer[127] = buffer
        .iter()
        .fold(0u8, |sum, &byte| sum.wrapping_add(byte))
        .wrapping_neg();

    Some(buffer)
}
