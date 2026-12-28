/*
 * SPDX-License-Identifier: GPL-3.0-or-later
 * Copyright (c) 2026 Jhe-An Lee
 */

use crate::display::{DisplayBackend, DisplayDispatch};
use tokio_util::sync::CancellationToken;

mod display;
mod error;
#[cfg(feature = "gui")]
mod gui;
#[cfg(target_os = "linux")]
mod linux;

#[cfg(feature = "gui")]
fn main() -> iced::Result {
    use crate::gui::app::App;

    let cancellation_token = CancellationToken::new();
    let dispatch = DisplayDispatch::new(DisplayBackend::Evdi, cancellation_token.clone());
    let dispatch_handle = dispatch.handle();
    let display_thread = std::thread::spawn(move || dispatch.run());

    let result = iced::application(move || App::boot(dispatch_handle), App::update, App::view)
        .title("Unfurl")
        .theme(iced::Theme::Dark)
        .run();

    cancellation_token.cancel();
    let _ = display_thread.join();
    result
}

#[cfg(not(feature = "gui"))]
fn main() {}
