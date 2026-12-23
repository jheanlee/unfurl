/*
 * SPDX-License-Identifier: GPL-3.0-or-later
 * Copyright (c) 2026 Jhe-An Lee
 */

use crate::error::Error;
use crate::linux::edid::generate_edid;
use crate::linux::encoder::{H264Encoder, PixelFormat};
use crate::linux::ffi::evdi::{
    evdi_buffer, evdi_close, evdi_connect2, evdi_disconnect, evdi_event_context,
    evdi_get_event_ready, evdi_grab_pixels, evdi_handle_events, evdi_mode,
    evdi_open_attached_to_fixed, evdi_rect, evdi_register_buffer, evdi_request_update,
    evdi_unregister_buffer,
};
use bytes::Bytes;
use std::ffi::{c_int, c_void};
use std::ptr::NonNull;
use std::time::Duration;
use tokio::io::Interest;
use tokio::io::unix::AsyncFd;
use tokio::select;
use tokio::sync::mpsc::Sender;
use tokio::sync::mpsc::error::TrySendError;
use tokio::time::sleep;
use tokio_util::sync::CancellationToken;

pub struct DisplayMode {
    pub height: u32,
    pub width: u32,
    pub refresh_rate: u32,
}

#[derive(Default)]
struct Event {
    mode: Option<evdi_mode>,
    ready: Option<c_int>,
}

unsafe extern "C" fn on_mode_changed(mode: evdi_mode, data: *mut c_void) {
    unsafe { (*data.cast::<Event>()).mode = Some(mode) };
}

unsafe extern "C" fn on_update_ready(id: c_int, data: *mut c_void) {
    unsafe { (*data.cast::<Event>()).ready = Some(id) };
}

struct Buffer {
    handle: *mut c_void,
    id: c_int,
    pixels: Vec<u8>,
    pixel_format: PixelFormat,
    rects: Vec<evdi_rect>,
    encoder: H264Encoder,
}

impl Drop for Buffer {
    fn drop(&mut self) {
        unsafe { evdi_unregister_buffer(self.handle, self.id) };
    }
}

pub struct Display {
    cancellation_token: CancellationToken,
    handle: NonNull<c_void>,
    buffer: Option<Buffer>,
    sender: Sender<Bytes>,
}

impl Display {
    pub fn new(
        cancellation_token: CancellationToken,
        display_mode: DisplayMode,
        sender: Sender<Bytes>,
    ) -> Result<Self, Error> {
        let edid = generate_edid(&display_mode).ok_or(Error::UnsupportedDisplayMode)?;
        let handle = NonNull::new(unsafe { evdi_open_attached_to_fixed(std::ptr::null(), 0) })
            .ok_or(Error::EVDIError("cannot open EVDI"))?;
        unsafe { evdi_connect2(handle.as_ptr(), edid.as_ptr(), edid.len() as _, 0, 0) };
        Ok(Self {
            cancellation_token,
            handle,
            buffer: None,
            sender,
        })
    }

    fn resize(&mut self, mode: evdi_mode, id: c_int) -> Result<(), Error> {
        self.buffer = None;

        if mode.width <= 0 || mode.height <= 0 {
            // should not happen
            return Err(Error::UnsupportedDisplayMode);
        }

        let stride = mode.width * 4;

        let encoder = H264Encoder::new(
            mode.width as u32,
            mode.height as u32,
            mode.refresh_rate as u32,
            stride as u32,
        )?;

        let format = PixelFormat::try_from(mode.pixel_format)?;

        let mut buffer = Buffer {
            handle: self.handle.as_ptr(),
            id,
            pixels: vec![0; stride as usize * mode.height as usize],
            pixel_format: format,
            rects: vec![evdi_rect::default(); 16],
            encoder,
        };

        let raw = evdi_buffer {
            id,
            buffer: buffer.pixels.as_mut_ptr().cast(),
            width: mode.width,
            height: mode.height,
            stride,
            rects: buffer.rects.as_mut_ptr(),
            rect_count: 16,
        };

        unsafe { evdi_register_buffer(self.handle.as_ptr(), raw) };
        self.buffer = Some(buffer);
        Ok(())
    }

    fn grab(&mut self) -> Result<(), Error> {
        let Some(buffer) = &mut self.buffer else {
            return Ok(());
        };

        let mut count: c_int = 16;
        unsafe { evdi_grab_pixels(self.handle.as_ptr(), buffer.rects.as_mut_ptr(), &mut count) };

        if count > 0 {
            match self.sender.try_reserve() {
                Ok(permit) => {
                    let bytes = buffer
                        .encoder
                        .raw_to_h264(&buffer.pixels, buffer.pixel_format)?;

                    permit.send(bytes);
                }
                Err(TrySendError::Full(())) => {} // skip frame
                Err(TrySendError::Closed(())) => self.cancellation_token.cancel(),
            }
        }

        Ok(())
    }

    pub async fn run(&mut self) -> Result<(), Error> {
        let raw_fd = unsafe { evdi_get_event_ready(self.handle.as_ptr()) };
        let flags = unsafe { libc::fcntl(raw_fd, libc::F_GETFL) };
        if flags < 0 || unsafe { libc::fcntl(raw_fd, libc::F_SETFL, flags | libc::O_NONBLOCK) } < 0
        {
            return Err(std::io::Error::last_os_error().into());
        }

        let fd = unsafe {
            AsyncFd::register_with_interest(raw_fd, Interest::READABLE)
                .map_err(std::io::Error::from)?
        };

        let mut pending_update = false;
        let mut buffer_id = 0;

        loop {
            if !pending_update && let Some(buffer) = &self.buffer {
                if unsafe { evdi_request_update(self.handle.as_ptr(), buffer.id) } {
                    self.grab()?;
                } else {
                    pending_update = true;
                }
            }

            select! {
                biased;
                _ = self.cancellation_token.cancelled() => { break; }
                guard = fd.readable() => {
                    let mut guard = guard?;

                    let mut events = Event::default();
                    let mut context = evdi_event_context {
                        mode_changed_handler: Some(on_mode_changed),
                        update_ready_handler: Some(on_update_ready),
                        user_data: std::ptr::from_mut(&mut events).cast(),
                        ..Default::default()
                    };
                    unsafe { evdi_handle_events(self.handle.as_ptr(), &mut context) };
                    guard.clear_ready();

                    if let Some(id) = events.ready
                        && self.buffer.as_ref().is_some_and(|buffer| buffer.id == id) {
                            pending_update = false;
                            self.grab()?;
                        }

                    if let Some(mode) = events.mode {
                        pending_update = false;
                        self.resize(mode, buffer_id)?;
                        buffer_id += 1;
                    }
                }
                _ = sleep(Duration::from_millis(1)),
                    if !pending_update && self.buffer.is_some() => {}
            }
        }

        Ok(())
    }
}

impl Drop for Display {
    fn drop(&mut self) {
        self.buffer = None;
        unsafe {
            evdi_disconnect(self.handle.as_ptr());
            evdi_close(self.handle.as_ptr());
        }
    }
}
