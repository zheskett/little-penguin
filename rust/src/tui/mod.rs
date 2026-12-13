use crate::{
    board::{Board, Square},
    pieces::{PieceType, Side},
};

mod app;
mod draw;

pub const TUI_SQUARE_SIZE: f64 = 13.0;
pub const TUI_PIECE_SIZE: f64 = 9.0;
pub const TUI_X_BOUNDS: f64 = 224.0;
pub const TUI_Y_BOUNDS: f64 = 112.0;
pub const TUI_BOARD_START: (f64, f64) = (
    (TUI_X_BOUNDS - 8.0 * TUI_SQUARE_SIZE) / 2.0,
    (TUI_Y_BOUNDS - 8.0 * TUI_SQUARE_SIZE) / 2.0 + 0.0,
);

#[derive(Debug, Default, Clone, PartialEq)]
pub struct TuiPiece {
    pub class: PieceType,
    pub side: Side,
    pub coords: (f64, f64),
}

impl Board {
    pub fn to_tui_pieces(self) -> Vec<TuiPiece> {
        let mut tui_piece_vec = vec![];
        for (side_n, side_bb) in self.occupied.iter().enumerate() {
            for (piece_n, piece_bb) in self.pieces.iter().enumerate() {
                let class: PieceType = (piece_n as i32).into();
                let side = match side_n {
                    0 => Side::White,
                    _ => Side::Black,
                };

                for sq in Square::from_bb(side_bb & piece_bb) {
                    tui_piece_vec.push(TuiPiece {
                        class,
                        side,
                        coords: sq.to_coords().1,
                    });
                }
            }
        }

        tui_piece_vec
    }
}

impl Square {
    /// (Square, Piece)
    pub const fn to_coords(self) -> ((f64, f64), (f64, f64)) {
        let (file, rank) = self.idx();

        let x = TUI_BOARD_START.0 + file as f64 * TUI_SQUARE_SIZE;
        let y = TUI_BOARD_START.1 + rank as f64 * TUI_SQUARE_SIZE;
        let diff = (TUI_SQUARE_SIZE - TUI_PIECE_SIZE) / 2.0;

        ((x, y), (x + diff, y + diff))
    }
}

pub fn run() -> color_eyre::Result<()> {
    ratatui::run(app::app)?;
    Ok(())
}
