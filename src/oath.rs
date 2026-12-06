mod builder;
mod confirmation;
mod edit;

use arboard::Clipboard;
use builder::CredentialBuilder;
use confirmation::DeleteCredentialConfirmation;
use edit::EditCredential;

use std::{
    collections::HashMap,
    sync::mpsc::Sender,
    thread,
    time::{Duration, SystemTime, UNIX_EPOCH},
};

use anyhow::Result;
use ratatui::{
    Frame,
    crossterm::event::{KeyCode, KeyEvent},
    layout::{Constraint, Direction, Flex, Layout, Rect},
    style::{Style, Stylize},
    text::{Line, Span},
    widgets::{Cell, Paragraph, Row, Table, TableState},
};
use yubikit::{
    oath::{Code, Credential, OathSession, OathType},
    smartcard::SmartCardConnection,
};

use crate::{
    event::Event::{self, Notification},
    notification::{self, NotificationLevel},
};

pub struct Oath<C: SmartCardConnection> {
    session: OathSession<C>,
    state: TableState,
    codes: HashMap<Credential, Code>,
    credentials: Vec<Credential>,
    credential_builder: Option<CredentialBuilder>,
    delete_confirmation: Option<DeleteCredentialConfirmation>,
    edit_credential: Option<EditCredential>,
}

impl<C: SmartCardConnection> Oath<C> {
    pub fn new(connection: C) -> Result<Self> {
        let mut session = OathSession::new(connection)
            .map_err(|(err, _)| anyhow::anyhow!("Failed to initialize OATH session: {err}"))?;

        let credentials = session.list_credentials()?;

        let state = if !credentials.is_empty() {
            TableState::default().with_selected(Some(0))
        } else {
            TableState::default()
        };

        let codes = HashMap::new();

        Ok(Self {
            session,
            state,
            codes,
            credentials,
            credential_builder: None,
            delete_confirmation: None,
            edit_credential: None,
        })
    }

    fn refresh(&mut self) {
        if let Ok(credentials) = self.session.list_credentials() {
            let state = if !credentials.is_empty() {
                TableState::default().with_selected(Some(0))
            } else {
                TableState::default()
            };

            self.state = state;
            self.credentials = credentials;
        }
    }

    fn now_timestamp() -> u64 {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs()
    }

    pub fn tick(&mut self) {
        self.codes
            .retain(|_, code| code.valid_to >= Self::now_timestamp());
    }

    pub fn has_active_popup(&self) -> bool {
        self.credential_builder.is_some()
            | self.delete_confirmation.is_some()
            | self.edit_credential.is_some()
    }

    pub fn handle_key_events(&mut self, key_event: KeyEvent, sender: Sender<Event>) {
        if let Some(credential_builder) = &mut self.credential_builder {
            match key_event.code {
                KeyCode::Esc => {
                    self.credential_builder = None;
                }
                KeyCode::Enter => {
                    if credential_builder.validate() {
                        let (credential_data, touch_required) = credential_builder.build();

                        match self
                            .session
                            .put_credential(&credential_data, touch_required)
                        {
                            Ok(_) => {
                                self.credential_builder = None;
                                self.refresh();
                            }
                            Err(error) => {
                                let notif = notification::Notification::new(
                                    error,
                                    NotificationLevel::Error,
                                );
                                let _ = sender.send(Notification(notif));
                            }
                        }
                    }
                }

                _ => {
                    credential_builder.handle_key_events(key_event);
                }
            }

            return;
        }

        if let Some(confirmation) = &mut self.delete_confirmation {
            match key_event.code {
                KeyCode::Esc => {
                    self.delete_confirmation = None;
                }
                KeyCode::Enter => {
                    if let Some(index) = self.state.selected()
                        && let Some(credential) = &self.credentials.get_mut(index)
                    {
                        match self.session.delete_credential(&credential.id) {
                            Ok(_) => {
                                self.delete_confirmation = None;
                                self.refresh();
                            }
                            Err(error) => {
                                let notif = notification::Notification::new(
                                    error,
                                    NotificationLevel::Error,
                                );
                                let _ = sender.send(Notification(notif));
                            }
                        }
                    }
                }
                _ => confirmation.handle_key_events(key_event),
            }

            return;
        }

        if let Some(edit) = &mut self.edit_credential {
            match key_event.code {
                KeyCode::Esc => {
                    self.edit_credential = None;
                }
                KeyCode::Enter => {
                    if let Some(index) = self.state.selected()
                        && let Some(credential) = &self.credentials.get_mut(index)
                        && edit.validate()
                    {
                        let (new_name, new_issuer) = edit.build();

                        match self.session.rename_credential(
                            &credential.id,
                            new_name.as_ref(),
                            new_issuer.as_deref(),
                        ) {
                            Ok(_) => {
                                self.edit_credential = None;
                                self.refresh();
                            }
                            Err(error) => {
                                let notif = notification::Notification::new(
                                    error,
                                    NotificationLevel::Error,
                                );
                                let _ = sender.send(Notification(notif));
                            }
                        }
                    }
                }
                _ => edit.handle_key_events(key_event),
            }

            return;
        }
        match key_event.code {
            KeyCode::Char('k') | KeyCode::Up => {
                if let Some(index) = self.state.selected() {
                    self.state.select(Some(index.saturating_sub(1)));
                }
            }
            KeyCode::Char('j') | KeyCode::Down => {
                if let Some(index) = self.state.selected()
                    && let Ok(credentials) = self.session.list_credentials()
                    && index < credentials.len() - 1
                {
                    self.state.select(Some(index.saturating_add(1)));
                }
            }

            KeyCode::Char(' ') => {
                if let Some(index) = self.state.selected()
                    && let Some(credential) = self.credentials.get(index)
                    && let Ok(code) = self
                        .session
                        .calculate_code(credential, Self::now_timestamp())
                {
                    self.codes.insert(credential.clone(), code);
                }
            }
            KeyCode::Char('n') => {
                self.credential_builder = Some(CredentialBuilder::new());
            }
            KeyCode::Char('d') => {
                self.delete_confirmation = Some(DeleteCredentialConfirmation::default());
            }
            KeyCode::Char('e') => {
                if let Some(index) = self.state.selected()
                    && let Some(credential) = self.credentials.get(index)
                {
                    self.edit_credential = Some(EditCredential::new(credential));
                }
            }
            KeyCode::Char('y') => {
                if let Some(index) = self.state.selected()
                    && let Some(credential) = self.credentials.get(index)
                    && let Some(code) = self.codes.get(credential)
                {
                    match Clipboard::new() {
                        Ok(mut clipboard) => match clipboard.set_text(code.value.clone()) {
                            Ok(_) => {
                                let notif = notification::Notification::new(
                                    "Code coppied to the clipboard",
                                    NotificationLevel::Info,
                                );
                                let _ = sender.send(Notification(notif));
                                thread::sleep(Duration::from_millis(200));
                            }
                            Err(_) => {
                                let notif = notification::Notification::new(
                                    "Can not copy the code to the clipboard",
                                    NotificationLevel::Error,
                                );
                                let _ = sender.send(Notification(notif));
                            }
                        },
                        Err(_) => {
                            let notif = notification::Notification::new(
                                "Can not copy the code to the clipboard",
                                NotificationLevel::Error,
                            );
                            let _ = sender.send(Notification(notif));
                        }
                    }
                }
            }
            _ => {}
        }
    }

    pub fn render(&mut self, frame: &mut Frame, block: Rect) {
        let block = Layout::default()
            .direction(Direction::Horizontal)
            .constraints([
                Constraint::Fill(1),
                Constraint::Length(60),
                Constraint::Fill(1),
            ])
            .flex(Flex::Center)
            .split(block)[1];

        let rows = self.credentials.iter().map(|credential| {
            Row::new(vec![
                Cell::from(credential.issuer.clone().unwrap_or_default()),
                Cell::from(credential.name.clone()),
                Cell::from(match credential.oath_type {
                    OathType::Hotp => "HOTP",
                    OathType::Totp => "TOTP",
                }),
                Cell::from(if let Some(code) = self.codes.get(credential) {
                    &code.value
                } else {
                    ""
                }),
            ])
        });

        let widths = [
            Constraint::Length(10),
            Constraint::Length(10),
            Constraint::Length(5),
            Constraint::Length(6),
        ];

        let table = Table::new(rows, widths)
            .header(
                Row::new(vec!["Issuer", "Name", "Type", "Code"])
                    .style(Style::new().bold())
                    .bottom_margin(1),
            )
            .row_highlight_style(Style::new().on_dark_gray())
            .flex(Flex::SpaceAround)
            .column_spacing(2);

        frame.render_stateful_widget(table, block, &mut self.state);

        if let Some(credential_builder) = &self.credential_builder {
            credential_builder.render(frame);
        }
        if let Some(confirmation) = &self.delete_confirmation {
            confirmation.render(frame);
        }
        if let Some(edit) = &self.edit_credential {
            edit.render(frame);
        }
    }

    pub fn render_help(&self, frame: &mut Frame, block: Rect) {
        if let Some(builder) = &self.credential_builder {
            builder.render_help(frame, block);
        } else if let Some(delete) = &self.delete_confirmation {
            delete.render_help(frame, block);
        } else if let Some(edit) = &self.edit_credential {
            edit.render_help(frame, block);
        } else {
            let help = vec![Line::from(vec![
                Span::from("k,↑").bold(),
                Span::from("  Up"),
                Span::from(" | "),
                Span::from("j,↓").bold(),
                Span::from("  Down"),
                Span::from(" | "),
                Span::from("h,←").bold(),
                Span::from("  Left"),
                Span::from(" | "),
                Span::from("l,→").bold(),
                Span::from("  Right"),
                Span::from(" | "),
                Span::from("n").bold(),
                Span::from(" New"),
                Span::from(" | "),
                Span::from("d").bold(),
                Span::from(" Delete"),
                Span::from(" | "),
                Span::from("e").bold(),
                Span::from(" edit"),
                Span::from(" | "),
                Span::from("Space").bold(),
                Span::from(" Generate"),
                Span::from(" | "),
                Span::from("y").bold(),
                Span::from(" Copy"),
                Span::from(" | "),
                Span::from("⇄").bold(),
                Span::from(" Nav"),
            ])];

            let help = Paragraph::new(help).centered().blue();
            frame.render_widget(help, block);
        }
    }
}
