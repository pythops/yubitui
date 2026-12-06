use crate::UserInputField;

use ratatui::{
    Frame,
    crossterm::event::{
        KeyCode::{self},
        KeyEvent,
    },
    layout::{Constraint, Direction, Layout, Margin, Rect},
    style::{Style, Stylize},
    text::{Line, Span},
    widgets::{Block, BorderType, Borders, Cell, Clear, Paragraph, Row, Table},
};
use tui_input::{Input, backend::crossterm::EventHandler};
use yubikit::oath::{CredentialData, HashAlgorithm, OathType, parse_b32_key};

#[derive(Debug, Default, Clone, Copy, PartialEq)]
enum Section {
    #[default]
    Name,
    Secret,
    Type,
    Issuer,
    HashAlgo,
    Digits,
    Counter,
    Period,
    Touch,
}

#[derive(Debug)]
pub(super) struct CredentialBuilder {
    section: Section,
    name: UserInputField,
    secret: UserInputField,
    oath_type: OathType,
    issuer: UserInputField,
    hash_algorithm: HashAlgorithm,
    digits: u8,
    counter: UserInputField,
    period: UserInputField,
    touch_required: bool,
}

impl CredentialBuilder {
    pub(super) fn new() -> Self {
        Self {
            section: Section::default(),
            name: UserInputField::default(),
            secret: UserInputField::default(),
            issuer: UserInputField::default(),
            oath_type: OathType::Totp,
            hash_algorithm: HashAlgorithm::Sha1,
            digits: 6,
            counter: UserInputField {
                field: Input::from("0"),
                error: None,
            },
            period: UserInputField {
                field: Input::from("30"),
                error: None,
            },
            touch_required: false,
        }
    }

    pub(super) fn validate(&mut self) -> bool {
        let mut valid = true;

        self.name.error = None;
        self.secret.error = None;
        self.counter.error = None;
        self.period.error = None;

        if self.name.field.value().is_empty() {
            self.name.error = Some("Field required".into());
            valid = false;
        }

        let secret = self.secret.field.value();
        if secret.is_empty() {
            self.secret.error = Some("Field required".into());
            valid = false;
        } else {
            if parse_b32_key(secret).is_err() {
                self.secret.error = Some("Unvalid secret".into());
                valid = false;
            }
        }

        let counter = self.counter.field.value();
        if counter.is_empty() {
            self.counter.error = Some("Field required".into());
            valid = false;
        } else {
            if counter.parse::<u32>().is_err() {
                self.counter.error = Some("unvalid value".into());
                valid = false;
            }
        }

        let period = self.period.field.value();
        if period.is_empty() {
            self.period.error = Some("Field required".into());
            valid = false;
        } else {
            if period.parse::<u32>().is_err() {
                self.period.error = Some("unvalid value".into());
                valid = false;
            }
        }

        valid
    }

    pub(super) fn build(&mut self) -> (CredentialData, bool) {
        let issuer = if !self.issuer.field.value().is_empty() {
            Some(self.issuer.field.value().to_string())
        } else {
            None
        };

        (
            CredentialData {
                name: self.name.field.value().to_string(),
                oath_type: self.oath_type,
                hash_algorithm: self.hash_algorithm,
                secret: parse_b32_key(self.secret.field.value()).unwrap(),
                digits: 6,
                period: 30,
                counter: 0,
                issuer,
            },
            self.touch_required,
        )
    }

    pub(super) fn handle_key_events(&mut self, key_event: KeyEvent) {
        match self.section {
            Section::Name => match key_event.code {
                KeyCode::Tab => {
                    self.section = Section::Secret;
                }
                KeyCode::BackTab => {
                    self.section = Section::Touch;
                }
                _ => {
                    self.name
                        .field
                        .handle_event(&ratatui::crossterm::event::Event::Key(key_event));
                }
            },
            Section::Secret => match key_event.code {
                KeyCode::Tab => {
                    self.section = Section::Type;
                }
                KeyCode::BackTab => {
                    self.section = Section::Name;
                }
                _ => {
                    self.secret
                        .field
                        .handle_event(&ratatui::crossterm::event::Event::Key(key_event));
                }
            },
            Section::Type => match key_event.code {
                KeyCode::Tab => {
                    self.section = Section::Issuer;
                }
                KeyCode::BackTab => {
                    self.section = Section::Secret;
                }
                KeyCode::Char('h') | KeyCode::Left | KeyCode::Char('l') | KeyCode::Right => {
                    match self.oath_type {
                        OathType::Hotp => {
                            self.oath_type = OathType::Totp;
                        }
                        OathType::Totp => {
                            self.oath_type = OathType::Hotp;
                        }
                    }
                }
                _ => {}
            },
            Section::Issuer => match key_event.code {
                KeyCode::Tab => {
                    self.section = Section::HashAlgo;
                }
                KeyCode::BackTab => {
                    self.section = Section::Type;
                }
                _ => {
                    self.issuer
                        .field
                        .handle_event(&ratatui::crossterm::event::Event::Key(key_event));
                }
            },
            Section::HashAlgo => match key_event.code {
                KeyCode::Tab => {
                    self.section = Section::Digits;
                }
                KeyCode::BackTab => {
                    self.section = Section::Issuer;
                }
                KeyCode::Char('h') | KeyCode::Left => match self.hash_algorithm {
                    HashAlgorithm::Sha1 => {
                        self.hash_algorithm = HashAlgorithm::Sha256;
                    }
                    HashAlgorithm::Sha256 => {
                        self.hash_algorithm = HashAlgorithm::Sha512;
                    }
                    HashAlgorithm::Sha512 => {
                        self.hash_algorithm = HashAlgorithm::Sha1;
                    }
                    _ => {}
                },
                KeyCode::Char('l') | KeyCode::Right => match self.hash_algorithm {
                    HashAlgorithm::Sha1 => {
                        self.hash_algorithm = HashAlgorithm::Sha512;
                    }
                    HashAlgorithm::Sha256 => {
                        self.hash_algorithm = HashAlgorithm::Sha1;
                    }
                    HashAlgorithm::Sha512 => {
                        self.hash_algorithm = HashAlgorithm::Sha256;
                    }
                    _ => {}
                },
                _ => {}
            },
            Section::Digits => match key_event.code {
                KeyCode::Tab => {
                    self.section = Section::Counter;
                }
                KeyCode::BackTab => {
                    self.section = Section::HashAlgo;
                }
                KeyCode::Char('h') | KeyCode::Left => match self.digits {
                    6 => {
                        self.digits = 8;
                    }
                    7 => {
                        self.digits = 6;
                    }
                    8 => {
                        self.digits = 7;
                    }
                    _ => {}
                },
                KeyCode::Char('l') | KeyCode::Right => match self.digits {
                    6 => {
                        self.digits = 7;
                    }
                    7 => {
                        self.digits = 8;
                    }
                    8 => {
                        self.digits = 6;
                    }
                    _ => {}
                },
                _ => {}
            },
            Section::Counter => match key_event.code {
                KeyCode::Tab => {
                    self.section = Section::Period;
                }
                KeyCode::BackTab => {
                    self.section = Section::Digits;
                }
                _ => {
                    self.counter
                        .field
                        .handle_event(&ratatui::crossterm::event::Event::Key(key_event));
                }
            },
            Section::Period => match key_event.code {
                KeyCode::Tab => {
                    self.section = Section::Touch;
                }
                KeyCode::BackTab => {
                    self.section = Section::Counter;
                }
                _ => {
                    self.period
                        .field
                        .handle_event(&ratatui::crossterm::event::Event::Key(key_event));
                }
            },
            Section::Touch => match key_event.code {
                KeyCode::Tab => {
                    self.section = Section::Name;
                }
                KeyCode::BackTab => {
                    self.section = Section::Period;
                }
                KeyCode::Char('h') | KeyCode::Left | KeyCode::Char('l') | KeyCode::Right => {
                    self.touch_required = !self.touch_required;
                }
                _ => {}
            },
        }
    }

    pub(super) fn render(&self, frame: &mut Frame) {
        let area = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Fill(1),
                Constraint::Length(31),
                Constraint::Fill(1),
            ])
            .margin(1)
            .split(frame.area())[1];

        let area = Layout::default()
            .direction(Direction::Horizontal)
            .constraints([
                Constraint::Fill(1),
                Constraint::Length(60),
                Constraint::Fill(1),
            ])
            .margin(1)
            .split(area)[1];

        frame.render_widget(Clear, area);

        frame.render_widget(
            Block::new()
                .borders(Borders::all())
                .title(" New Credential ")
                .border_type(BorderType::Thick)
                .title_alignment(ratatui::layout::HorizontalAlignment::Center)
                .border_style(Style::default().yellow()),
            area,
        );

        let area = area.inner(Margin {
            horizontal: 2,
            vertical: 2,
        });

        let rows = vec![
            Row::new(vec![
                Cell::from(if self.section == Section::Name {
                    "> Name"
                } else {
                    "  Name"
                })
                .bold(),
                Cell::from(self.name.field.value()).black().on_gray(),
            ]),
            Row::new(vec![
                Cell::from(""),
                Cell::from(self.name.error.clone().unwrap_or_default()).red(),
            ]),
            Row::new(vec!["", ""]),
            Row::new(vec![
                Cell::from(if self.section == Section::Secret {
                    "> Secret"
                } else {
                    "  Secret"
                })
                .bold(),
                Cell::from(self.secret.field.value()).black().on_gray(),
            ]),
            Row::new(vec![
                Cell::from(""),
                Cell::from(self.secret.error.clone().unwrap_or_default()).red(),
            ]),
            Row::new(vec!["", ""]),
            Row::new(vec![
                Cell::from(if self.section == Section::Type {
                    "> Type"
                } else {
                    "  Type"
                })
                .bold(),
                Cell::from(match self.oath_type {
                    OathType::Totp => "< TOTP >",
                    OathType::Hotp => "< HOTP >",
                }),
            ]),
            Row::new(vec!["", ""]),
            Row::new(vec!["", ""]),
            Row::new(vec![
                Cell::from(if self.section == Section::Issuer {
                    "> Issuer"
                } else {
                    "  Issuer"
                })
                .bold(),
                Cell::from(self.issuer.field.value()).black().on_gray(),
            ]),
            Row::new(vec!["", ""]),
            Row::new(vec!["", ""]),
            Row::new(vec![
                Cell::from(if self.section == Section::HashAlgo {
                    "> Hash"
                } else {
                    "  Hash"
                })
                .bold(),
                Cell::from(match self.hash_algorithm {
                    HashAlgorithm::Sha1 => "< SHA1 >",
                    HashAlgorithm::Sha256 => "< Sha256 >",
                    HashAlgorithm::Sha512 => "< SHA512 >",
                    _ => "",
                }),
            ]),
            Row::new(vec!["", ""]),
            Row::new(vec!["", ""]),
            Row::new(vec![
                Cell::from(if self.section == Section::Digits {
                    "> Digits"
                } else {
                    "  Digits"
                })
                .bold(),
                Cell::from(format!("< {} >", self.digits)),
            ]),
            Row::new(vec!["", ""]),
            Row::new(vec!["", ""]),
            Row::new(vec![
                Cell::from(if self.section == Section::Counter {
                    "> Counter"
                } else {
                    "  Counter"
                })
                .bold(),
                Cell::from(self.counter.field.value()).black().on_gray(),
            ]),
            Row::new(vec![
                Cell::from(""),
                Cell::from(self.counter.error.clone().unwrap_or_default()).red(),
            ]),
            Row::new(vec!["", ""]),
            Row::new(vec![
                Cell::from(if self.section == Section::Period {
                    "> Period"
                } else {
                    "  Period"
                })
                .bold(),
                Cell::from(self.period.field.value()).black().on_gray(),
            ]),
            Row::new(vec![
                Cell::from(""),
                Cell::from(self.period.error.clone().unwrap_or_default()).red(),
            ]),
            Row::new(vec!["", ""]),
            Row::new(vec![
                Cell::from(if self.section == Section::Touch {
                    "> Touch"
                } else {
                    "  Touch"
                })
                .bold(),
                Cell::from(match self.touch_required {
                    true => "< Yes >",
                    false => "< No >",
                }),
            ]),
            Row::new(vec!["", ""]),
        ];
        let widths = [Constraint::Length(10), Constraint::Fill(1)];

        let table = Table::new(rows, widths);

        frame.render_widget(table, area);

        match self.section {
            Section::Name if self.name.field.visual_cursor() < 44 => {
                let x = area.x + self.name.field.visual_cursor() as u16 + 11;
                let y = area.y;
                frame.set_cursor_position((x, y));
            }
            Section::Secret if self.secret.field.visual_cursor() < 44 => {
                let x = area.x + self.secret.field.visual_cursor() as u16 + 11;
                let y = area.y + 3;
                frame.set_cursor_position((x, y));
            }
            Section::Issuer if self.issuer.field.visual_cursor() < 44 => {
                let x = area.x + self.issuer.field.visual_cursor() as u16 + 11;
                let y = area.y + 9;
                frame.set_cursor_position((x, y));
            }
            Section::Counter if self.counter.field.visual_cursor() < 44 => {
                let x = area.x + self.counter.field.visual_cursor() as u16 + 11;
                let y = area.y + 18;
                frame.set_cursor_position((x, y));
            }
            Section::Period if self.period.field.visual_cursor() < 44 => {
                let x = area.x + self.period.field.visual_cursor() as u16 + 11;
                let y = area.y + 21;
                frame.set_cursor_position((x, y));
            }
            _ => {}
        }
    }

    pub fn render_help(&self, frame: &mut Frame, block: Rect) {
        let help = vec![Line::from(vec![
            Span::from("⇄").bold(),
            Span::from(" Nav"),
            Span::from(" | "),
            Span::from("h,←").bold(),
            Span::from("  Left"),
            Span::from(" | "),
            Span::from("l,→").bold(),
            Span::from("  Right"),
            Span::from(" | "),
            Span::from("Esc").bold(),
            Span::from(" Cancel"),
            Span::from(" | "),
            Span::from("Enter").bold(),
            Span::from(" Confirm"),
        ])];

        let help = Paragraph::new(help).centered().blue();
        frame.render_widget(help, block);
    }
}
