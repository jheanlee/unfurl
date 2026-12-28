/*
 * SPDX-License-Identifier: GPL-3.0-or-later
 * Copyright (c) 2026 Jhe-An Lee
 *
 */

use iced::widget::{Grid, button, column, container, row, scrollable, space, text, text_input};
use iced::{Element, Length};

struct Display {
    name: String,
    address: String,
    width: u32,
    height: u32,
    refresh_rate: u32,
    connected: bool,
}

struct EditForm {
    target: Option<usize>,
    title: String,
    name: String,
    address: String,
    width: String,
    height: String,
    refresh_rate: String,
    error: Option<&'static str>,
}

pub struct Dashboard {
    displays: Vec<Display>,
    form: Option<EditForm>,
}

#[derive(Debug, Clone)]
pub enum Message {
    AddDisplay,
    EditDisplay(usize),
    NameChanged(String),
    AddressChanged(String),
    WidthChanged(String),
    HeightChanged(String),
    RefreshRateChanged(String),
    Save,
    Cancel,
}

impl Dashboard {
    pub fn new() -> Self {
        Self {
            displays: Vec::new(),
            form: None,
        }
    }

    pub fn update(&mut self, message: Message) {
        match message {
            Message::AddDisplay => {
                self.form = Some(EditForm {
                    target: None,
                    title: "Add Display".to_string(),
                    name: format!("Display {}", self.displays.len() + 1),
                    address: String::new(),
                    width: "".to_string(),
                    height: "".to_string(),
                    refresh_rate: "".to_string(),
                    error: None,
                });
            }
            Message::EditDisplay(index) => {
                if let Some(display) = self.displays.get(index) {
                    self.form = Some(EditForm {
                        target: Some(index),
                        title: format!("Edit {}", display.name),
                        name: display.name.clone(),
                        address: display.address.clone(),
                        width: display.width.to_string(),
                        height: display.height.to_string(),
                        refresh_rate: display.refresh_rate.to_string(),
                        error: None,
                    });
                }
            }
            Message::NameChanged(value) => {
                if let Some(form) = &mut self.form {
                    form.name = value;
                    form.error = None;
                }
            }
            Message::AddressChanged(value) => {
                if let Some(form) = &mut self.form {
                    form.address = value;
                    form.error = None;
                }
            }
            Message::WidthChanged(value) => {
                if let Some(form) = &mut self.form {
                    form.width = value;
                    form.error = None;
                }
            }
            Message::HeightChanged(value) => {
                if let Some(form) = &mut self.form {
                    form.height = value;
                    form.error = None;
                }
            }
            Message::RefreshRateChanged(value) => {
                if let Some(form) = &mut self.form {
                    form.refresh_rate = value;
                    form.error = None;
                }
            }
            Message::Cancel => {
                self.form = None;
            }
            Message::Save => {
                let Some(form) = self.form.as_ref() else {
                    return;
                };

                match validate(form) {
                    Err(error) => {
                        if let Some(form) = &mut self.form {
                            form.error = Some(error);
                        }
                    }
                    Ok((name, address, width, height, refresh_rate)) => {
                        let target = form.target;

                        match target {
                            None => self.displays.push(Display {
                                name,
                                address,
                                width,
                                height,
                                refresh_rate,
                                connected: false,
                            }),
                            Some(index) => {
                                if let Some(display) = self.displays.get_mut(index) {
                                    display.name = name;
                                    display.address = address;
                                    display.width = width;
                                    display.height = height;
                                    display.refresh_rate = refresh_rate;
                                }
                            }
                        }

                        self.form = None;
                    }
                }
            }
        }
    }

    pub fn view(&self) -> Element<'_, Message> {
        let Some(form) = &self.form else {
            return self.list_view();
        };

        let name_row = row![
            container(text("Name")).width(Length::Fixed(120.0)),
            text_input("Display name", &form.name)
                .width(280.0)
                .on_input(Message::NameChanged),
        ]
        .spacing(8);

        let address_row = row![
            container(text("Address")).width(Length::Fixed(120.0)),
            text_input("host:port", &form.address)
                .width(280.0)
                .on_input(Message::AddressChanged),
        ]
        .spacing(8);

        let resolution_row = row![
            container(text("Resolution")).width(Length::Fixed(120.0)),
            text_input("Width", &form.width)
                .width(90.0)
                .on_input(Message::WidthChanged),
            text("x"),
            text_input("Height", &form.height)
                .width(90.0)
                .on_input(Message::HeightChanged),
            text("px"),
        ]
        .spacing(8);

        let refresh_row = row![
            container(text("Refresh rate")).width(Length::Fixed(120.0)),
            text_input("60", &form.refresh_rate)
                .width(90.0)
                .on_input(Message::RefreshRateChanged),
            text("hz"),
        ]
        .spacing(8);

        let mut content = column![
            text(&form.title).size(24),
            name_row,
            address_row,
            resolution_row,
            refresh_row,
        ]
        .spacing(16);

        if let Some(error) = form.error {
            content = content.push(text(error).style(text::danger));
        }

        content
            .push(
                row![
                    space().width(Length::Fill),
                    button("Cancel").on_press(Message::Cancel),
                    button("Save")
                        .on_press(Message::Save)
                        .style(button::primary),
                ]
                .spacing(8),
            )
            .into()
    }

    fn list_view(&self) -> Element<'_, Message> {
        let cards =
            Grid::with_children(self.displays.iter().enumerate().map(|(index, display)| {
                let connection = if display.connected {
                    "disconnect"
                } else {
                    "connect"
                };

                container(
                    column![
                        text(&display.name).size(18),
                        text(format!("Address: {}", display.address)),
                        text(format!(
                            "Resolution: {} x {} px",
                            display.width, display.height
                        )),
                        text(format!("Refresh rate: {} hz", display.refresh_rate)),
                        text(format!(
                            "Status: {}",
                            if display.connected {
                                "connected"
                            } else {
                                "disconnected"
                            }
                        )),
                        row![
                            button(connection),
                            button("edit").on_press(Message::EditDisplay(index)),
                        ]
                        .spacing(8),
                    ]
                    .spacing(8),
                )
                .padding(16)
                .width(Length::Fill)
                .style(container::bordered_box)
                .into()
            }))
            .fluid(360.0)
            .spacing(16)
            .height(Length::Shrink);

        column![
            row![
                text("Displays").size(24),
                space().width(Length::Fill),
                button("+ Add display").on_press(Message::AddDisplay),
            ],
            scrollable(cards).height(Length::Fill),
        ]
        .spacing(16)
        .into()
    }
}

fn validate(form: &EditForm) -> Result<(String, String, u32, u32, u32), &'static str> {
    let name = form.name.trim();
    if name.is_empty() {
        return Err("Name cannot be empty.");
    }

    let address = form.address.trim();
    if address.is_empty() {
        return Err("Address cannot be empty.");
    }

    let width = form
        .width
        .parse::<u32>()
        .ok()
        .filter(|width| width % 2 == 0 && (320..=4095).contains(width))
        .ok_or("Width must be an even number from 320 to 4095.")?;

    let height = form
        .height
        .parse::<u32>()
        .ok()
        .filter(|height| height % 2 == 0 && (200..=4095).contains(height))
        .ok_or("Height must be an even number from 200 to 4095.")?;

    let refresh_rate = form
        .refresh_rate
        .parse::<u32>()
        .ok()
        .filter(|refresh_rate| (24..=240).contains(refresh_rate))
        .ok_or("Refresh rate must be from 24 to 240 hz.")?;

    Ok((
        name.to_string(),
        address.to_string(),
        width,
        height,
        refresh_rate,
    ))
}
