use crate::pieces::{PieceType, Side};

mod app;
mod draw;

#[derive(Debug, Default, Clone, PartialEq)]
pub struct TuiPiece {
    pub class: PieceType,
    pub side: Side,
    pub coords: (f64, f64),
}

pub fn run() -> color_eyre::Result<()> {
    ratatui::run(app::app)?;
    Ok(())
}
