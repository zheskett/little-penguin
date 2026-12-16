use std::sync::mpsc;

use crossterm::event::KeyModifiers;

use crate::tui::app::{AppEvent, AppState, cell_to_xy, xy_to_square};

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
    match event {
        crossterm::event::Event::Key(key_event) => handle_key_event(key_event, state),
        crossterm::event::Event::Mouse(mouse_event) => {
            handle_mouse_event(mouse_event, state)
        }
        _ => (),
    }
}

fn handle_key_event(key_event: &crossterm::event::KeyEvent, state: &mut AppState) {
    if key_event.code.is_char('c')
        && key_event.modifiers.contains(KeyModifiers::CONTROL)
        && key_event.is_press()
    {
        state.close = true;
        return;
    }

    if !key_event.is_press() || !key_event.modifiers.is_empty() {
        return;
    }

    state.close |= key_event.code.is_char('q');
    state.flipped ^= key_event.code.is_char('f');
}

fn handle_mouse_event(mouse_event: &crossterm::event::MouseEvent, state: &mut AppState) {
    if mouse_event.kind.is_moved() {
        let cell_x = mouse_event.column;
        let cell_y = mouse_event.row;
        state.hover_square = xy_to_square(cell_to_xy(cell_x, cell_y, state));
    }
}
