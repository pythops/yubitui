use std::sync::mpsc::Sender;

use ratatui::{
    Frame,
    crossterm::event::{KeyCode, KeyEvent},
    layout::{Constraint, Direction, Flex, Layout, Rect},
    style::{Style, Stylize},
    text::{Line, Span},
    widgets::{Cell, Paragraph, Row, Table, Tabs},
};
use yubikit::platform::{device::LocalYubiKeyDevice, pcsc::PcscSmartCardConnection};

use crate::{
    event::Event::{self, Notification},
    notification::{self, NotificationLevel},
    oath::Oath,
};

#[non_exhaustive]
#[derive(Debug, Default, Clone, Copy)]
enum Section {
    #[default]
    Overview,
    Oath,
}

pub struct Device {
    section: Section,
    pub yubikey: LocalYubiKeyDevice,
    oath: Option<Oath<PcscSmartCardConnection>>,
}

impl Device {
    pub fn new(yubikey: LocalYubiKeyDevice) -> Self {
        Self {
            section: Section::default(),
            yubikey,
            oath: None,
        }
    }
    pub fn name(&self) -> String {
        self.yubikey.name()
    }

    pub fn tick(&mut self) {
        if let Some(oath) = &mut self.oath {
            oath.tick();
        }
    }

    pub fn has_active_popup(&self) -> bool {
        match self.section {
            Section::Overview => false,
            Section::Oath => {
                if let Some(oath) = &self.oath {
                    oath.has_active_popup()
                } else {
                    false
                }
            }
        }
    }

    pub fn handle_key_events(&mut self, key_event: KeyEvent, sender: Sender<Event>) {
        match self.section {
            Section::Overview => match key_event.code {
                KeyCode::Char('l') | KeyCode::Right | KeyCode::Char('h') | KeyCode::Left => {
                    match self.yubikey.open_smartcard() {
                        Ok(smart_card_connection) => match Oath::new(smart_card_connection) {
                            Ok(oath) => {
                                self.oath = Some(oath);
                                self.section = Section::Oath;
                            }
                            Err(error) => {
                                let notif = notification::Notification::new(
                                    error,
                                    NotificationLevel::Error,
                                );
                                let _ = sender.send(Notification(notif));
                            }
                        },
                        Err(error) => {
                            let notif =
                                notification::Notification::new(error, NotificationLevel::Error);
                            let _ = sender.send(Notification(notif));
                        }
                    }
                }
                _ => {}
            },
            Section::Oath => {
                if let Some(oath) = &mut self.oath {
                    if oath.has_active_popup() {
                        oath.handle_key_events(key_event, sender.clone());
                    } else {
                        match key_event.code {
                            KeyCode::Char('l')
                            | KeyCode::Right
                            | KeyCode::Char('h')
                            | KeyCode::Left => {
                                self.oath = None;
                                self.section = Section::Overview;
                            }
                            _ => {
                                oath.handle_key_events(key_event, sender.clone());
                            }
                        }
                    }
                }
            }
        }
    }

    pub fn render(&mut self, frame: &mut Frame, block: Rect) {
        let (section_block, info_block) = {
            let chunks = Layout::default()
                .direction(Direction::Vertical)
                .constraints([Constraint::Length(3), Constraint::Fill(1)])
                .flex(Flex::SpaceBetween)
                .margin(1)
                .split(block);
            (chunks[0], chunks[1])
        };

        self.render_section_header(frame, section_block);

        match self.section {
            Section::Overview => {
                self.render_overview(frame, info_block);
            }
            Section::Oath => {
                if let Some(oath) = &mut self.oath {
                    oath.render(frame, info_block);
                }
            }
        }
    }

    fn render_section_header(&mut self, frame: &mut Frame, block: Rect) {
        let block = Layout::default()
            .direction(Direction::Horizontal)
            .constraints([
                Constraint::Fill(1),
                Constraint::Length(40),
                Constraint::Fill(1),
            ])
            .flex(Flex::Center)
            .split(block)[1];

        let tabs = Tabs::new(vec![" Overview ", " Oath "])
            .highlight_style(Style::default().black().on_yellow())
            .divider("  ")
            .select(self.section as usize);

        frame.render_widget(tabs, block);
    }

    fn render_overview(&mut self, frame: &mut Frame, block: Rect) {
        let block = Layout::default()
            .direction(Direction::Horizontal)
            .constraints([
                Constraint::Fill(1),
                Constraint::Length(40),
                Constraint::Fill(1),
            ])
            .flex(Flex::Center)
            .split(block)[1];
        let yubikey_info = self.yubikey.info();

        let rows = vec![
            Row::new(vec![
                Cell::from("Serial number").bold(),
                Cell::new(if let Some(serial) = yubikey_info.serial {
                    serial.to_string()
                } else {
                    "".to_string()
                }),
            ]),
            Row::new(vec![
                Cell::from("Firmware version").bold(),
                Cell::new(yubikey_info.version.to_string()),
            ]),
            Row::new(vec![
                Cell::from("Form factor").bold(),
                Cell::from(yubikey_info.form_factor.to_string()),
            ]),
        ];

        let widths = [Constraint::Length(20), Constraint::Fill(1)];

        let table = Table::new(rows, widths).column_spacing(2);

        frame.render_widget(table, block);
    }

    pub fn render_help(&mut self, frame: &mut Frame, block: Rect) {
        match self.section {
            Section::Overview => {
                let help = vec![Line::from(vec![
                    Span::from("h,←").bold(),
                    Span::from("  Left"),
                    Span::from(" | "),
                    Span::from("l,→").bold(),
                    Span::from("  Right"),
                    Span::from(" | "),
                    Span::from("⇄").bold(),
                    Span::from(" Nav"),
                ])];

                let help = Paragraph::new(help).centered().blue();
                frame.render_widget(help, block);
            }
            Section::Oath => {
                if let Some(oath) = &self.oath {
                    oath.render_help(frame, block);
                }
            }
        }
    }
}
