use ratatui::{
    Frame,
    crossterm::event::{KeyCode, KeyEvent},
    layout::{Constraint, Direction, HorizontalAlignment, Layout, Margin, Rect},
    style::{Style, Stylize},
    text::{Line, Span},
    widgets::{Block, BorderType, Borders, Cell, Clear, Paragraph, Row, Table},
};
use tui_input::{Input, backend::crossterm::EventHandler};
use yubikit::oath::Credential;

use crate::UserInputField;

#[derive(Debug, Default, Clone, Copy, PartialEq)]
enum Section {
    #[default]
    Name,
    Issuer,
}

#[derive(Debug)]
pub(super) struct EditCredential {
    section: Section,
    name: UserInputField,
    issuer: UserInputField,
}

impl EditCredential {
    pub(super) fn new(credential: &Credential) -> Self {
        Self {
            section: Section::default(),
            name: UserInputField {
                field: Input::from(credential.name.as_str()),
                error: None,
            },
            issuer: UserInputField {
                field: Input::from(credential.issuer.as_deref().unwrap_or_default()),
                error: None,
            },
        }
    }

    pub(super) fn validate(&mut self) -> bool {
        let mut valid = true;

        if self.name.field.value().is_empty() {
            self.name.error = Some("Field required".into());
            valid = false;
        }

        valid
    }

    pub(super) fn build(&self) -> (String, Option<String>) {
        let name = self.name.field.value().to_string();
        let issuer = if !self.issuer.field.value().is_empty() {
            Some(self.issuer.field.value().to_string())
        } else {
            None
        };
        (name, issuer)
    }

    pub fn handle_key_events(&mut self, key_event: KeyEvent) {
        match self.section {
            Section::Name => match key_event.code {
                KeyCode::Tab | KeyCode::BackTab => {
                    self.section = Section::Issuer;
                }
                _ => {
                    self.name
                        .field
                        .handle_event(&ratatui::crossterm::event::Event::Key(key_event));
                }
            },
            Section::Issuer => match key_event.code {
                KeyCode::Tab | KeyCode::BackTab => {
                    self.section = Section::Name;
                }
                _ => {
                    self.issuer
                        .field
                        .handle_event(&ratatui::crossterm::event::Event::Key(key_event));
                }
            },
        }
    }

    pub fn render(&self, frame: &mut Frame) {
        let area = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Fill(1),
                Constraint::Length(10),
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
            Block::default()
                .title(" Edit Credential ")
                .title_alignment(HorizontalAlignment::Center)
                .borders(Borders::ALL)
                .border_type(BorderType::Thick)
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
                Cell::from(if self.section == Section::Issuer {
                    "> Issuer"
                } else {
                    "  Issuer"
                })
                .bold(),
                Cell::from(self.issuer.field.value()).black().on_gray(),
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
            Section::Issuer if self.issuer.field.visual_cursor() < 44 => {
                let x = area.x + self.issuer.field.visual_cursor() as u16 + 11;
                let y = area.y + 3;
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
