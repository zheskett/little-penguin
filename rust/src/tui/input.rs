use std::sync::mpsc;

use crossterm::event::KeyCode;

use crate::tui::app::{AppEvent, AppState};

pub fn poll_input(sender: &mpsc::Sender<AppEvent>) -> color_eyre::Result<()> {
    loop {
        let event = crossterm::event::read()?;

        let send = sender.send(AppEvent::Input(event));
        if send.is_err() {
            break Ok(());
        }
    }
}

pub fn handle_input(event: &crossterm::event::Event, state: &mut AppState) {
    if event.is_key_press() {
        let key_code = event.as_key_press_event().unwrap().code;
        state.close |= key_code == KeyCode::Char('q');
    }
}
