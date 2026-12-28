/*
 * SPDX-License-Identifier: GPL-3.0-or-later
 * Copyright (c) 2026 Jhe-An Lee
 *
 */

use iced::Element;
use iced::widget::{column, text};

#[derive(Default)]
pub struct Settings;

impl Settings {
    pub fn new() -> Self {
        Self
    }

    pub fn view<'a, Message: 'a>(&'a self) -> Element<'a, Message> {
        column![text("Settings")].into()
    }
}
