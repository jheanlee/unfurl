/*
 * SPDX-License-Identifier: GPL-3.0-or-later
 * Copyright (c) 2026 Jhe-An Lee
 */

#![allow(non_camel_case_types)]

use std::ffi::{c_char, c_int, c_uchar, c_uint, c_void};

// FFI for EVDI (Extensible Virtual Display Interface)
// Based on libevdi 1.15.1
// https://github.com/DisplayLink/evdi/blob/33b7b3c9f7c77157c2b1b0c5a40cebe19b8ba110/library/evdi_lib.h

#[repr(C)]
#[derive(Default, Clone)]
pub struct evdi_rect {
    pub x1: c_int,
    pub y1: c_int,
    pub x2: c_int,
    pub y2: c_int,
}

#[repr(C)]
pub struct evdi_mode {
    pub width: c_int,
    pub height: c_int,
    pub refresh_rate: c_int,
    pub bits_per_pixel: c_int,
    pub pixel_format: c_uint,
}

#[repr(C)]
pub struct evdi_buffer {
    pub id: c_int,
    pub buffer: *mut c_void,
    pub width: c_int,
    pub height: c_int,
    pub stride: c_int,
    pub rects: *mut evdi_rect,
    pub rect_count: c_int,
}

#[repr(C)]
#[derive(Default)]
pub struct evdi_event_context {
    pub _dpms_handler: *const c_void,
    pub mode_changed_handler: Option<unsafe extern "C" fn(evdi_mode, *mut c_void)>,
    pub update_ready_handler: Option<unsafe extern "C" fn(c_int, *mut c_void)>,
    pub _crtc_state_handler: *const c_void,
    pub _cursor_set_handler: *const c_void,
    pub _cursor_move_handler: *const c_void,
    pub _ddcci_data_handler: *const c_void,
    pub user_data: *mut c_void,
}

#[link(name = "evdi")]
unsafe extern "C" {
    pub fn evdi_open_attached_to_fixed(parent: *const c_char, length: usize) -> *mut c_void;
    pub fn evdi_close(handle: *mut c_void);
    pub fn evdi_connect2(
        handle: *mut c_void,
        edid: *const c_uchar,
        length: c_uint,
        area: u32,
        rate: u32,
    );
    pub fn evdi_disconnect(handle: *mut c_void);
    pub fn evdi_grab_pixels(handle: *mut c_void, rects: *mut evdi_rect, count: *mut c_int);
    pub fn evdi_register_buffer(handle: *mut c_void, buffer: evdi_buffer);
    pub fn evdi_unregister_buffer(handle: *mut c_void, id: c_int);
    pub fn evdi_request_update(handle: *mut c_void, id: c_int) -> bool;
    pub fn evdi_handle_events(handle: *mut c_void, context: *mut evdi_event_context);
    pub fn evdi_get_event_ready(handle: *mut c_void) -> c_int;
}
