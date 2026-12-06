use std::sync::mpsc::Sender;

use ratatui::Frame;
use ratatui::layout::{Constraint, Direction, Layout, Margin};
use ratatui::style::{Color, Style, Stylize};
use ratatui::text::{Line, Span, Text};
use ratatui::widgets::{
    Block, BorderType, Borders, HighlightSpacing, List, ListItem, ListState, Paragraph,
};

use crate::device::Device;
use crate::event::Event;
use crate::notification::Notification;
use anyhow::Result;
use yubikit::management::UsbInterface;
use yubikit::platform::device::list_devices;

#[non_exhaustive]
#[derive(PartialEq)]
pub enum Section {
    DeviceList,
    Device,
}

pub struct App {
    pub running: bool,
    pub notifications: Vec<Notification>,
    pub devices: Vec<Device>,
    pub section: Section,
    pub device_list_state: ListState,
    pub sender: Sender<Event>,
}

impl App {
    pub fn new(sender: Sender<Event>) -> Result<Self> {
        let interfaces = UsbInterface::CCID | UsbInterface::OTP | UsbInterface::FIDO;
        let yubikeys = list_devices(interfaces)?;

        let mut devices: Vec<Device> = Vec::new();

        for yubikey in yubikeys {
            devices.push(Device::new(yubikey));
        }

        let device_list_state = if !devices.is_empty() {
            ListState::default().with_selected(Some(0))
        } else {
            ListState::default()
        };

        Ok(App {
            running: true,
            notifications: Vec::new(),
            section: Section::DeviceList,
            devices,
            device_list_state,
            sender,
        })
    }

    pub fn has_active_popup(&self) -> bool {
        self.devices.iter().any(|device| device.has_active_popup())
    }

    pub fn render(&mut self, frame: &mut Frame) {
        let (main_block, help_block) = {
            let chunks = Layout::default()
                .direction(Direction::Vertical)
                .constraints([Constraint::Fill(1), Constraint::Length(3)])
                .margin(1)
                .split(frame.area());
            (chunks[0], chunks[1])
        };

        if !self.devices.is_empty() {
            let (device_list_block, device_block) = {
                let chunks = Layout::default()
                    .direction(Direction::Horizontal)
                    .constraints([Constraint::Length(25), Constraint::Fill(1)])
                    .margin(1)
                    .split(main_block);
                (chunks[0], chunks[1])
            };
            frame.render_widget(
                Block::new()
                    .borders(Borders::all())
                    .border_type(
                        if self.section == Section::DeviceList && !self.has_active_popup() {
                            BorderType::Thick
                        } else {
                            BorderType::Rounded
                        },
                    )
                    .title(" YubiKeys ")
                    .title_alignment(ratatui::layout::HorizontalAlignment::Center)
                    .border_style(Style::default().yellow()),
                device_list_block,
            );

            frame.render_widget(
                Block::new()
                    .borders(Borders::all())
                    .border_type(
                        if self.section == Section::Device && !self.has_active_popup() {
                            BorderType::Thick
                        } else {
                            BorderType::Rounded
                        },
                    )
                    .border_style(Style::default().yellow()),
                device_block,
            );

            let device_names = self.devices.iter().map(|device| {
                ListItem::new(vec![
                    Line::from(""),
                    Line::from(format!("  {}", device.name())),
                    Line::from(""),
                ])
            });

            let device_list = List::new(device_names)
                .highlight_style(Style::new().bg(Color::Yellow).black().bold())
                .highlight_spacing(HighlightSpacing::Always);

            frame.render_stateful_widget(
                device_list,
                device_list_block.inner(Margin {
                    horizontal: 1,
                    vertical: 1,
                }),
                &mut self.device_list_state,
            );

            if let Some(index) = self.device_list_state.selected()
                && let Some(device) = self.devices.get_mut(index)
            {
                device.render(frame, device_block);

                match self.section {
                    Section::DeviceList => {
                        let help = vec![Line::from(vec![
                            Span::from("k,↑").bold(),
                            Span::from("  Up"),
                            Span::from(" | "),
                            Span::from("j,↓").bold(),
                            Span::from("  Down"),
                            Span::from(" | "),
                            Span::from("⇄").bold(),
                            Span::from(" Nav"),
                        ])];

                        let help = Paragraph::new(help).centered().blue();
                        frame.render_widget(help, help_block);
                    }
                    Section::Device => {
                        device.render_help(frame, help_block);
                    }
                }
            }
        } else {
            let message = Text::from("no YubiKey found").centered();

            let block = Layout::default()
                .direction(Direction::Vertical)
                .constraints([
                    Constraint::Fill(1),
                    Constraint::Length(1),
                    Constraint::Fill(1),
                ])
                .margin(1)
                .split(main_block)[1];

            frame.render_widget(message, block);
            frame.render_widget(
                Block::new()
                    .borders(Borders::all())
                    .border_type(BorderType::Rounded)
                    .border_style(Style::default().yellow()),
                main_block,
            );
        }
    }

    pub fn refresh(&mut self) {
        let interfaces = UsbInterface::CCID | UsbInterface::OTP | UsbInterface::FIDO;
        if let Ok(yubikeys) = list_devices(interfaces) {
            if yubikeys.is_empty() {
                self.devices.clear();
                self.device_list_state = ListState::default();
            } else {
                let initial_len = self.devices.len();
                self.devices.retain(|device| {
                    yubikeys
                        .iter()
                        .any(|yubikey| device.yubikey.pid().unwrap() == yubikey.pid().unwrap())
                });
                for new_yubikey in yubikeys {
                    if self
                        .devices
                        .iter()
                        .all(|dev| dev.yubikey.pid().unwrap() != new_yubikey.pid().unwrap())
                    {
                        self.devices.push(Device::new(new_yubikey));
                    }
                }
                if self.devices.len() != initial_len && !self.devices.is_empty() {
                    self.device_list_state = ListState::default().with_selected(Some(0));
                }
            }
        }
    }

    pub fn tick(&mut self) {
        self.notifications.iter_mut().for_each(|n| n.ttl -= 1);
        self.notifications.retain(|n| n.ttl > 0);

        if let Some(index) = self.device_list_state.selected()
            && let Some(device) = self.devices.get_mut(index)
        {
            device.tick();
        }
    }

    pub fn quit(&mut self) {
        self.running = false;
    }
}
