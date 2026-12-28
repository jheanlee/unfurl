/*
 * SPDX-License-Identifier: GPL-3.0-or-later
 * Copyright (c) 2026 Jhe-An Lee
 */

#[derive(Debug)]
pub enum Error {
    UnsupportedDisplayMode,
    EVDIError(&'static str),
    IoError(std::io::Error),
    Encode(String),
    DisplayNotFound(u32),
    DisplayClosed,
    DispatchClosed,
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::UnsupportedDisplayMode => write!(f, "unsupported display mode"),
            Self::EVDIError(s) => write!(f, "EVDI error: {s}"),
            Self::IoError(e) => write!(f, "IO error: {e}"),
            Self::Encode(s) => write!(f, "Encode error: {s}"),
            Self::DisplayNotFound(id) => write!(f, "display {id} not found"),
            Self::DisplayClosed => write!(f, "display is closed"),
            Self::DispatchClosed => write!(f, "display dispatch is closed"),
        }
    }
}

impl std::error::Error for Error {}

impl From<std::io::Error> for Error {
    fn from(value: std::io::Error) -> Self {
        Self::IoError(value)
    }
}

impl From<openh264::Error> for Error {
    fn from(value: openh264::Error) -> Self {
        Self::Encode(value.to_string())
    }
}

impl From<yuv::YuvError> for Error {
    fn from(value: yuv::YuvError) -> Self {
        Self::Encode(value.to_string())
    }
}
