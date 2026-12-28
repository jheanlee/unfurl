/*
 * SPDX-License-Identifier: GPL-3.0-or-later
 * Copyright (c) 2026 Jhe-An Lee
 *
 */

use crate::display::DisplayDispatchHandle;
use crate::gui::pages::{dashboard, settings};
use bytes::Bytes;
use iced::widget::{button, column, container, row, rule};
use iced::{Element, Length, Task};
use std::time::Duration;
use tokio::sync::mpsc;

const SIDEBAR_WIDTH: f32 = 200.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Page {
    Dashboard,
    Settings,
}

impl Page {
    const ALL: [Page; 2] = [Page::Dashboard, Page::Settings];

    fn label(self) -> &'static str {
        match self {
            Page::Dashboard => "Dashboard",
            Page::Settings => "Settings",
        }
    }
}

pub struct App {
    page: Page,
    dashboard: dashboard::Dashboard,
    settings: settings::Settings,
}

#[derive(Debug, Clone)]
pub enum Message {
    Navigate(Page),
    Dashboard(dashboard::Message),
    DisplayCreated,
}

impl App {
    pub fn boot(dispatch: DisplayDispatchHandle) -> (Self, Task<Message>) {
        (
            Self {
                page: if std::env::var("UNFURL_GUI_PREVIEW").as_deref() == Ok("settings") {
                    Page::Settings
                } else {
                    Page::Dashboard
                },
                dashboard: dashboard::Dashboard::new(),
                settings: settings::Settings::new(),
            },
            Task::none(),
        )
    }

    pub fn view(&self) -> Element<'_, Message> {
        let content: Element<'_, Message> = match self.page {
            Page::Dashboard => self.dashboard.view().map(Message::Dashboard),
            Page::Settings => self.settings.view(),
        };

        row![
            sidebar(self.page),
            rule::vertical(1),
            container(content)
                .padding(20)
                .width(Length::Fill)
                .height(Length::Fill),
        ]
        .height(Length::Fill)
        .into()
    }

    pub fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::Navigate(page) => {
                self.page = page;

                Task::none()
            }
            Message::Dashboard(message) => {
                self.dashboard.update(message);
                Task::none()
            }
            Message::DisplayCreated => Task::none(),
        }
    }
}

async fn drain_for(rx: &mut mpsc::Receiver<Bytes>, duration: Duration) {
    let sleep = tokio::time::sleep(duration);
    tokio::pin!(sleep);
    loop {
        tokio::select! {
            _ = &mut sleep => break,
            frame = rx.recv() => {
                if frame.is_none() {
                    break;
                }
            }
        }
    }
}

fn sidebar(active: Page) -> Element<'static, Message> {
    let entries = Page::ALL.map(|page| {
        let button = button(page.label())
            .on_press(Message::Navigate(page))
            .width(Length::Fill)
            .padding([8, 12])
            .style(move |theme, status| {
                if page == active {
                    button::primary(theme, status)
                } else {
                    button::text(theme, status)
                }
            });

        Element::from(button)
    });

    container(column(entries).spacing(4))
        .width(SIDEBAR_WIDTH)
        .height(Length::Fill)
        .padding(12)
        .into()
}
