/*
 * SPDX-License-Identifier: GPL-3.0-or-later
 * Copyright (c) 2026 Jhe-An Lee
 */
use crate::linux::display::{Display, DisplayMode};
use tokio::select;

mod error;
mod linux;

#[tokio::main]
async fn main() {
    // DEBUG: for testing
    let mut display = Display::new(DisplayMode {
        height: 1080,
        width: 1920,
        refresh_rate: 30,
    })
    .unwrap();
    select! {
        res = display.run() => {res.unwrap();}
        res = tokio::signal::ctrl_c() => {res.unwrap();}
    }
}
