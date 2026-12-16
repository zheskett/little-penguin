use std::{
    sync::mpsc::{self, Receiver, RecvError},
    thread,
};

use ratatui::{
    DefaultTerminal, Frame,
    layout::{Constraint, Layout, Rect},
};

use crate::{
    board::{Board, Square},
    tui::{
        TUI_BOARD_SIZE, TUI_SQUARE_SIZE, TuiConfig,
        draw::{draw_board_bg, draw_rank_file, render_canvas},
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

    /// The Square Currently Being Hovered
    pub hover_square: Option<Square>,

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

pub const fn cell_to_xy(cell_x: u16, cell_y: u16, state: &AppState) -> (f64, f64) {
    let area_x = (cell_x as i16 - state.config.cell_area.left() as i16) as f64;
    let area_y = (cell_y as i16 - state.config.cell_area.top() as i16) as f64;
    let x = (area_x * 2.0 + 0.5) * state.config.octant_size;
    let y = TUI_BOARD_SIZE - (area_y * 4.0 + 2.5) * state.config.octant_size;
    (x, y)
}

pub fn xy_to_square(xy: (f64, f64)) -> Option<Square> {
    let (x, y) = xy;
    let file = (x / TUI_SQUARE_SIZE).floor() as i32;
    let rank = (y / TUI_SQUARE_SIZE).floor() as i32;
    if (0..8).contains(&file) && (0..8).contains(&rank) {
        return Some(Square::from_idx((file as u8, rank as u8)));
    }

    None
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

fn calc_canvas_config(area: Rect) -> (Rect, f64) {
    // Nearest multiple of 8
    let x_cells = (std::cmp::min(area.height, area.width / 2) * 2) & !7;
    let y_cells = x_cells / 2;

    let cell_area = Rect {
        x: area.x + (area.width - x_cells) / 2,
        y: area.y + (area.height - y_cells) / 2,
        width: x_cells,
        height: y_cells,
    };
    let octant_size = TUI_BOARD_SIZE / (x_cells as f64 * 2.0);

    (cell_area, octant_size)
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
