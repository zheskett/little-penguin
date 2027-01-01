use std::sync::mpsc;

use crossterm::event::KeyModifiers;
use ratatui::layout::Position;

use crate::{
    board::Square,
    moves::Move,
    pieces::PieceType,
    tui::{
        app::{AppEvent, AppState, MOVE_TIMES, SCROLL_SPEED, cell_to_xy, xy_to_square},
        sound::AppSound,
        ui::{PopupType, PromoPopup},
    },
};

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
        crossterm::event::Event::Mouse(mouse_event) => handle_mouse_event(mouse_event, state),
        _ => (),
    }
}

fn handle_key_event(key_event: &crossterm::event::KeyEvent, state: &mut AppState) {
    if key_event.code.is_char('c')
        && key_event.modifiers.contains(KeyModifiers::CONTROL)
        && key_event.is_press()
    {
        state.should_close = true;
        return;
    }

    if !key_event.is_press() || !key_event.modifiers.is_empty() {
        return;
    }

    if key_event.code.is_up() {
        state.move_time_idx = (state.move_time_idx + 1).min(MOVE_TIMES.len() - 1);
        state
            .log_box
            .push(format!("TUI - Movetime = {}ms", MOVE_TIMES[state.move_time_idx]));
        return;
    }
    if key_event.code.is_down() {
        state.move_time_idx = state.move_time_idx.saturating_sub(1);
        state
            .log_box
            .push(format!("TUI - Movetime = {}ms", MOVE_TIMES[state.move_time_idx]));
        return;
    }

    if key_event.code.is_char('f') {
        state.flipped = !state.flipped;
        state.hover_square = None;
        state.select_square = None;
        state.click_square = None;
        state.move_squares.clear();
        state.capture_squares.clear();
        return;
    }

    if key_event.code.is_char('r') && !state.awaiting_penguin {
        state.popup = None;
        state.hover_square = None;
        state.select_square = None;
        state.click_square = None;
        state.move_squares.clear();
        state.capture_squares.clear();
        state.board.reset();
        return;
    }

    if key_event.code.is_char('u') && !state.awaiting_penguin && !state.popup.is_some() {
        state.select_square = None;
        state.click_square = None;
        state.move_squares.clear();
        state.capture_squares.clear();
        state.board.pop();
        return;
    }

    if key_event.code.is_char(' ') && !state.awaiting_penguin && !state.popup.is_some() {
        state.select_square = None;
        state.click_square = None;
        state.move_squares.clear();
        state.capture_squares.clear();

        _ = state.uci_handler.send(&state.board.get_full_uci());
        _ = state
            .uci_handler
            .send(&format!("go movetime {}", MOVE_TIMES[state.move_time_idx]));
        state.awaiting_penguin = true;
    }

    state.should_close |= key_event.code.is_char('q') && !state.awaiting_penguin;
}

fn handle_mouse_event(mouse_event: &crossterm::event::MouseEvent, state: &mut AppState) {
    let cell_x = mouse_event.column;
    let cell_y = mouse_event.row;
    if state.log_box.area.contains(Position {
        x: cell_x,
        y: cell_y,
    }) {
        if mouse_event.kind.is_scroll_up() {
            state.log_box.scroll = state.log_box.scroll.saturating_sub(SCROLL_SPEED);
            state.log_box.auto_scroll = false;
            return;
        }

        if mouse_event.kind.is_scroll_down() {
            state.log_box.scroll =
                (state.log_box.scroll + SCROLL_SPEED).min(state.log_box.max_scroll);
            if state.log_box.scroll == state.log_box.max_scroll {
                state.log_box.auto_scroll = true;
            }
            return;
        }
    }

    if state.popup.is_some() {
        handle_popup_input(mouse_event, state);
        return;
    }

    if mouse_event.kind.is_drag() {
        return;
    }

    state.hover_square = xy_to_square(cell_to_xy(cell_x, cell_y, state));

    if state.awaiting_penguin {
        return;
    }

    if mouse_event.kind.is_down() {
        state.click_square = xy_to_square(cell_to_xy(cell_x, cell_y, state));
        return;
    }

    if mouse_event.kind.is_up() {
        let prev_click = state.click_square;
        state.click_square = None;

        let candidate = xy_to_square(cell_to_xy(cell_x, cell_y, state));
        if candidate == prev_click
            && let Some(sq) = candidate.map(|sq| state.auto_flip(sq))
            && state.board.piece_on(sq).is_some()
            && sq.to_bb() & state.board.state.occupied[state.board.state.turn] != 0
        {
            state.select_square = candidate;
            state.move_squares.clear();
            state.capture_squares.clear();

            let valid_moves: Vec<Move> = state
                .board
                .moves()
                .iter()
                .cloned()
                .filter(|m| m.first() == sq)
                .collect();
            for m in valid_moves {
                if m.is_capture() {
                    state.capture_squares.push(state.auto_flip(m.second()));
                    continue;
                }

                state.move_squares.push(state.auto_flip(m.second()));
            }
            return;
        }

        if candidate == prev_click
            && let Some(sq) = candidate
            && (state.move_squares.contains(&sq) || state.capture_squares.contains(&sq))
        {
            let moves = state.board.moves().to_owned();
            let &m = moves
                .iter()
                .find(|m| {
                    state.auto_flip(m.first()) == state.select_square.unwrap()
                        && state.auto_flip(m.second()) == sq
                })
                .unwrap();

            if m.is_capture() {
                state.sound_handler.play_sound(AppSound::Move);
            } else {
                state.sound_handler.play_sound(AppSound::Capture);
            }

            if m.is_promo() {
                // state.board.push(Move::new(
                //     m.first(),
                //     m.second(),
                //     if m.is_capture() { Move::get_capture() } else { 0 },
                // ));
                state.hover_square = None;

                let promo_popup = PromoPopup {
                    moves: Vec::from_iter(moves.iter().copied().filter(|m| {
                        state.auto_flip(m.first()) == state.select_square.unwrap()
                            && state.auto_flip(m.second()) == sq
                    })),
                    turn: state.board.state.turn,
                    ..Default::default()
                };
                state.popup = Some(PopupType::Promo(promo_popup));
            } else {
                state.board.push(m);
            }
        }

        state.select_square = None;
        state.move_squares.clear();
        state.capture_squares.clear();
    }
}

fn handle_promo_popup(mouse_event: &crossterm::event::MouseEvent, state: &mut AppState) {
    let PopupType::Promo(popup) = state.popup.as_mut().unwrap() else { return };
    let cell_x = mouse_event.column;
    let cell_y = mouse_event.row;

    if mouse_event.kind.is_drag() {
        return;
    }

    popup.hover_square = popup.cell_to_square(cell_x, cell_y);
    if mouse_event.kind.is_down() {
        popup.click_square = popup.cell_to_square(cell_x, cell_y);
        return;
    }

    if mouse_event.kind.is_up() {
        let prev_click = popup.click_square;
        popup.click_square = None;

        let candidate = popup.cell_to_square(cell_x, cell_y);
        if candidate == prev_click
            && let Some(sq) = candidate
        {
            let promo = match sq {
                Square(0) => PieceType::Knight,
                Square(1) => PieceType::Bishop,
                Square(2) => PieceType::Rook,
                _ => PieceType::Queen,
            };
            let &m = popup
                .moves
                .iter()
                .find(|x| x.get_promo_piece() == Some(promo))
                .unwrap();
            // state.board.pop();
            state.board.push(m);
            state.hover_square = xy_to_square(cell_to_xy(cell_x, cell_y, state));
            state.popup = None;
        }
    }
}

fn handle_popup_input(mouse_event: &crossterm::event::MouseEvent, state: &mut AppState) {
    let Some(popup) = &mut state.popup else {
        return;
    };

    if let PopupType::Promo(_) = popup {
        handle_promo_popup(mouse_event, state);
    }
}
