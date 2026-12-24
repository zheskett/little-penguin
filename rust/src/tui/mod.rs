use std::io;

use crossterm::event::{DisableMouseCapture, EnableMouseCapture};
use ratatui::layout::Rect;

use crate::{
    board::{Board, Square},
    pieces::{PieceType, Side},
};

mod app;
mod draw;
mod input;
mod sound;
mod uci;
mod ui;

pub const TUI_SQUARE_SIZE: f64 = 13.0;
pub const TUI_PIECE_SIZE: f64 = 9.0;
pub const TUI_BOARD_SIZE: f64 = TUI_SQUARE_SIZE * 8.0;

pub type PointPair = ((f64, f64), (f64, f64));

#[derive(Debug, Default, Clone, PartialEq)]
pub struct TuiConfig {
    cell_area: Rect,
    octant_size: f64,
}

#[derive(Debug, Default, Clone, PartialEq)]
pub struct TuiPiece {
    pub class: PieceType,
    pub side: Side,
    pub square: Square,
    pub coords: (f64, f64),
}

impl Board {
    pub fn to_tui_pieces(&self, flipped: bool) -> Vec<TuiPiece> {
        let mut tui_piece_vec = vec![];
        for (side_n, side_bb) in self.state.occupied.iter().enumerate() {
            for (piece_n, piece_bb) in self.state.pieces.iter().enumerate() {
                let class: PieceType = piece_n.try_into().unwrap();
                let side = match side_n {
                    0 => Side::White,
                    _ => Side::Black,
                };

                for square in Square::from_bb(side_bb & piece_bb) {
                    let coords = match flipped {
                        false => square.to_coords().1,
                        true => Square::flip_coords(square.to_coords().1),
                    };
                    tui_piece_vec.push(TuiPiece {
                        class,
                        side,
                        square,
                        coords,
                    });
                }
            }
        }

        tui_piece_vec
    }
}

impl Square {
    /// (Square, Piece)
    pub const fn to_coords(self) -> PointPair {
        let (file, rank) = self.idx();

        let x = file as f64 * TUI_SQUARE_SIZE;
        let y = rank as f64 * TUI_SQUARE_SIZE;
        let diff = (TUI_SQUARE_SIZE - TUI_PIECE_SIZE) / 2.0;

        ((x, y), (x + diff, y + diff))
    }

    pub const fn flip_coords(xy: (f64, f64)) -> (f64, f64) {
        let file = (xy.0 / TUI_SQUARE_SIZE).floor();
        let rank = (xy.1 / TUI_SQUARE_SIZE).floor();

        let x_diff = xy.0 - file * TUI_SQUARE_SIZE;
        let y_diff = xy.1 - rank * TUI_SQUARE_SIZE;

        (
            (8.0 - file - 1.0) * TUI_SQUARE_SIZE + x_diff,
            (8.0 - rank - 1.0) * TUI_SQUARE_SIZE + y_diff,
        )
    }
}

pub fn run() -> color_eyre::Result<()> {
    let previous_hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        _ = crossterm::execute!(io::stdout(), DisableMouseCapture);
        previous_hook(info);
    }));

    ratatui::run(|terminal| {
        crossterm::execute!(io::stdout(), EnableMouseCapture)?;
        let res = app::app(terminal);
        crossterm::execute!(io::stdout(), DisableMouseCapture)?;
        res
    })
}
