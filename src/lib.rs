use tui_input::Input;

pub mod app;
pub mod device;
pub mod event;
pub mod handlers;
pub mod notification;
pub mod oath;
pub mod tui;
pub mod ui;

#[derive(Debug, Default)]
pub struct UserInputField {
    field: Input,
    error: Option<String>,
}
