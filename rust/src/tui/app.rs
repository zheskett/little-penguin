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
        draw::{draw_board_bg, render_canvas},
        input::{handle_input, poll_input},
        sound::SoundHandler,
        uci::UciHandler,
        ui::{
            LEFT_INFO_BLOCK_SIZE, LogBox, OverPopup, Popup, PopupType, RIGHT_DEBUG_BLOCK_SIZE,
            draw_info_blocks, draw_rank_file,
        },
    },
};

pub static MOVE_TIMES: [usize; 10] = [50, 100, 200, 500, 1000, 2000, 3000, 5000, 10_000, 30_000];
pub const SCROLL_SPEED: u16 = 3;

pub enum AppEvent {
    Input(crossterm::event::Event),
    Uci(String),
    EngineLog(String),
}

#[derive(Debug, Default)]
pub struct AppState {
    pub board: Board,
    pub config: TuiConfig,
    pub flipped: bool,

    pub hover_square: Option<Square>,
    pub click_square: Option<Square>,
    pub select_square: Option<Square>,
    pub move_squares: Vec<Square>,
    pub capture_squares: Vec<Square>,

    pub sound_handler: SoundHandler,
    pub uci_handler: UciHandler,

    pub log_box: LogBox,
    pub popup: Option<PopupType>,
    pub move_time_idx: usize,
    pub awaiting_penguin: bool,
    pub should_close: bool,
}

impl AppState {
    pub fn auto_flip(&self, sq: Square) -> Square {
        if self.flipped {
            let (file, rank) = sq.idx();
            return Square::from_idx((7 - file, 7 - rank));
        }

        sq
    }
}

pub fn app(terminal: &mut DefaultTerminal) -> color_eyre::Result<()> {
    let mut state = AppState {
        board: Board::from_fen("rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1")?,
        move_time_idx: 3,
        ..Default::default()
    };
    state.log_box.auto_scroll = true;

    let (sender, receiver) = mpsc::channel::<AppEvent>();

    state.uci_handler.init(sender.clone())?;
    thread::spawn(move || -> color_eyre::Result<()> { poll_input(&sender) });

    loop {
        if state.board.is_over() {
            state.popup = Some(PopupType::Over(OverPopup {
                turn: state.board.state.turn,
                flag: state.board.state.game_flag.unwrap(),
            }));
        }
        terminal.draw(|frame| render(frame, &mut state))?;

        handle_events(&receiver, &mut state)?;

        if state.should_close {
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
        AppEvent::Uci(m_enc) => {
            state.awaiting_penguin = false;
            _ = state.board.push_encoded(&m_enc);
        }
        AppEvent::EngineLog(log) => {
            state.log_box.push(log);
        }
    }

    Ok(())
}

fn render(frame: &mut Frame, state: &mut AppState) {
    let log_width = RIGHT_DEBUG_BLOCK_SIZE.max((frame.area().width * 30) / 100);
    let vertical = Layout::vertical([Constraint::Fill(1)]).vertical_margin(1);
    let horizontal = Layout::horizontal([
        Constraint::Length(LEFT_INFO_BLOCK_SIZE + 2),
        Constraint::Fill(1),
        Constraint::Length(log_width),
    ]);

    let [main] = frame.area().layout(&vertical);
    let [_, area, debug_area] = main.layout(&horizontal);
    state.log_box.area = debug_area;

    let (cell_area, octant_size) = calc_canvas_config(area, frame.area().width);
    state.config.cell_area = cell_area;
    state.config.octant_size = octant_size;

    render_canvas(frame, state);
    draw_board_bg(frame.buffer_mut(), state);
    draw_rank_file(frame, state);
    draw_info_blocks(frame, state);
    state.log_box.render(frame);

    state.popup.draw(frame, state.config.cell_area);
}

fn calc_canvas_config(area: Rect, full_width: u16) -> (Rect, f64) {
    // Nearest multiple of 8
    let x_cells = (std::cmp::min(area.height, area.width / 2) * 2) & !7;
    let y_cells = x_cells / 2;

    let cell_area = Rect {
        x: std::cmp::min(
            area.width + area.x - x_cells - 1,
            std::cmp::max(area.x, (full_width - x_cells) / 2),
        ),
        y: area.y + (area.height - y_cells) / 2,
        width: x_cells,
        height: y_cells,
    };
    let octant_size = TUI_BOARD_SIZE / (x_cells as f64 * 2.0);

    (cell_area, octant_size)
}
