use std::sync::mpsc::Sender;

use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

use crate::{
    app::{App, Section},
    event::Event,
};

pub fn handle_key_events(key_event: KeyEvent, app: &mut App, sender: Sender<Event>) {
    match app.section {
        Section::DeviceList => match key_event.code {
            KeyCode::Char('q') => {
                app.quit();
            }

            KeyCode::Char('c') | KeyCode::Char('C')
                if key_event.modifiers == KeyModifiers::CONTROL =>
            {
                app.quit();
            }

            KeyCode::Char('j') | KeyCode::Down => {
                if let Some(index) = app.device_list_state.selected()
                    && index < app.devices.len() - 1
                {
                    app.device_list_state.select(Some(index + 1));
                }
            }
            KeyCode::Char('k') | KeyCode::Up => {
                if let Some(index) = app.device_list_state.selected() {
                    app.device_list_state.select(Some(index.saturating_sub(1)));
                }
            }

            KeyCode::Tab | KeyCode::BackTab => {
                app.section = Section::Device;
            }
            _ => {}
        },
        Section::Device => {
            if let Some(index) = app.device_list_state.selected()
                && let Some(device) = app.devices.get_mut(index)
            {
                if device.has_active_popup() {
                    device.handle_key_events(key_event, sender.clone());
                } else {
                    match key_event.code {
                        KeyCode::Char('q') => {
                            app.quit();
                        }

                        KeyCode::Char('c') | KeyCode::Char('C')
                            if key_event.modifiers == KeyModifiers::CONTROL =>
                        {
                            app.quit();
                        }

                        KeyCode::Tab | KeyCode::BackTab => {
                            app.section = Section::DeviceList;
                        }
                        _ => {
                            device.handle_key_events(key_event, sender.clone());
                        }
                    }
                }
            }
        }
    }
}
