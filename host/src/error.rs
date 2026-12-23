/*
 * SPDX-License-Identifier: GPL-3.0-or-later
 * Copyright (c) 2026 Jhe-An Lee
 */

#[derive(Debug)]
pub enum Error {
    UnsupportedDisplayMode,
    EVDIError(&'static str),
    IoError(std::io::Error),
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::UnsupportedDisplayMode => write!(f, "unsupported display mode"),
            Self::EVDIError(s) => write!(f, "EVDI error: {s}"),
            Self::IoError(e) => write!(f, "IO error: {e}"),
        }
    }
}

impl std::error::Error for Error {}

impl From<std::io::Error> for Error {
    fn from(value: std::io::Error) -> Self {
        Self::IoError(value)
    }
}
