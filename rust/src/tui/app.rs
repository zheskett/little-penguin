use std::{
    sync::mpsc::{self, Receiver, RecvError},
    thread,
};

use ratatui::{
    DefaultTerminal, Frame,
    layout::{Constraint, Layout},
};

use crate::{
    board::Board,
    tui::{
        TuiConfig,
        draw::{calc_canvas_config, draw_board_bg, draw_rank_file, render_canvas},
        input::{handle_input, poll_input},
    },
};

pub enum AppEvent {
    Input(crossterm::event::Event),
}

#[derive(Debug, Default, Clone, PartialEq)]
pub struct AppState {
    pub board: Board,
    pub config: TuiConfig,
    pub flipped: bool,
    pub close: bool,
}

pub fn app(terminal: &mut DefaultTerminal) -> color_eyre::Result<()> {
    let mut state = AppState {
        board: Board::new(),
        flipped: false,
        ..Default::default()
    };
    let (sender, receiver) = mpsc::channel::<AppEvent>();

    thread::spawn(move || -> color_eyre::Result<()> { poll_input(&sender) });

    loop {
        terminal.draw(|frame| render(frame, &mut state))?;

        handle_events(&receiver, &mut state)?;

        if state.close {
            break Ok(());
        }
    }
}

fn handle_events(
    receiver: &Receiver<AppEvent>,
    state: &mut AppState,
) -> color_eyre::Result<(), RecvError> {
    match receiver.recv()? {
        AppEvent::Input(event) => handle_input(&event, state),
    }

    Ok(())
}

fn render(frame: &mut Frame, state: &mut AppState) {
    let vertical = Layout::vertical([Constraint::Fill(1)]).vertical_margin(1);
    let horizontal = Layout::horizontal([Constraint::Fill(1)]).horizontal_margin(2);
    let [main] = frame.area().layout(&vertical);
    let [area] = main.layout(&horizontal);

    let (cell_area, octant_size) = calc_canvas_config(area);
    state.config.cell_area = cell_area;
    state.config.octant_size = octant_size;

    render_canvas(frame, state);
    draw_rank_file(frame, state);
    draw_board_bg(frame.buffer_mut(), state);
}
